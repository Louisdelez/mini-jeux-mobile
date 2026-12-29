//! Règles du jeu de la 8 (version « entre amis ») : pures, sans navigateur.

use crate::physique::{Bille, Compte, LIGNE_CASSE, MOUCHE, NB, Table, V2, v2};

/// Générateur pseudo-aléatoire (splitmix64).
pub struct Rng(u64);

impl Rng {
    pub fn new(graine: u64) -> Self {
        Self(graine ^ 0x9E37_79B9_7F4A_7C15)
    }

    fn suivant(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Entier dans [0, n).
    pub fn entier(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.suivant() % n as u64) as usize }
    }

    /// Réel dans [0, 1).
    pub fn reel(&mut self) -> f64 {
        (self.suivant() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Écart aléatoire « en cloche », d'écart-type 1.
    pub fn cloche(&mut self) -> f64 {
        (-2.0 * (1.0 - self.reel()).ln()).sqrt() * (self.reel() * std::f64::consts::TAU).cos()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Groupe {
    Pleines,
    Rayees,
}

impl Groupe {
    /// Groupe d'une bille (aucun pour la blanche et la 8).
    pub fn de(bille: usize) -> Option<Groupe> {
        match bille {
            1..=7 => Some(Groupe::Pleines),
            9..=15 => Some(Groupe::Rayees),
            _ => None,
        }
    }

    pub fn autre(self) -> Groupe {
        match self {
            Groupe::Pleines => Groupe::Rayees,
            Groupe::Rayees => Groupe::Pleines,
        }
    }
}

/// Où le joueur peut-il poser la blanche avant de tirer ?
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Main {
    Non,
    /// Derrière la ligne de casse.
    Casse,
    Partout,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Faute {
    BlancheTombee,
    AucuneTouchee,
    /// La première bille touchée n'est pas à lui.
    MauvaiseBille(usize),
}

/// Décision de l'arbitre après un coup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    pub joueur: usize,
    pub faute: Option<Faute>,
    /// Groupe que le joueur vient de gagner.
    pub groupe: Option<Groupe>,
    pub rejoue: bool,
    /// La 8 tombée à la casse a été remise sur la mouche.
    pub huit_remise: bool,
    pub gagnant: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct Partie {
    pub table: Table,
    /// Joueur au tir : 0 ou 1.
    pub joueur: usize,
    /// Groupe du joueur 0 (table ouverte tant qu'il n'y en a pas).
    pub groupe0: Option<Groupe>,
    pub casse: bool,
    pub main: Main,
    pub gagnant: Option<usize>,
}

impl Partie {
    pub fn nouvelle(rng: &mut Rng, joueur: usize) -> Self {
        Self { table: Table::nouvelle(|n| rng.entier(n)), joueur, groupe0: None, casse: true, main: Main::Casse, gagnant: None }
    }

    pub fn groupe(&self, joueur: usize) -> Option<Groupe> {
        self.groupe0.map(|g| if joueur == 0 { g } else { g.autre() })
    }

    /// Billes que `joueur` doit toucher en premier, parmi celles de `presente`.
    fn cibles_parmi(&self, joueur: usize, presente: impl Fn(usize) -> bool) -> Vec<usize> {
        let toutes = (1..NB).filter(|&b| presente(b));
        match self.groupe(joueur) {
            _ if self.casse => toutes.collect(),
            None => toutes.filter(|&b| b != 8).collect(),
            Some(g) => {
                let siennes: Vec<usize> = toutes.filter(|&b| Groupe::de(b) == Some(g)).collect();
                if siennes.is_empty() { vec![8] } else { siennes }
            }
        }
    }

    /// Billes que le joueur au tir a le droit de viser.
    pub fn cibles(&self) -> Vec<usize> {
        self.cibles_parmi(self.joueur, |b| self.table.billes[b].en_jeu)
    }

    /// Billes du groupe de `joueur` encore sur la table (la 8 s'il a fini les autres).
    pub fn restantes(&self, joueur: usize) -> Vec<usize> {
        if self.groupe0.is_none() {
            return Vec::new();
        }
        self.cibles_parmi(joueur, |b| self.table.billes[b].en_jeu)
    }

    /// Applique les règles une fois les billes arrêtées.
    pub fn conclure(&mut self, compte: &Compte) -> Verdict {
        let joueur = self.joueur;
        let tombee = |b: usize| compte.empochees.contains(&b);
        let cibles = self.cibles_parmi(joueur, |b| self.table.billes[b].en_jeu || tombee(b));
        let faute = match compte.premiere {
            _ if tombee(0) => Some(Faute::BlancheTombee),
            None => Some(Faute::AucuneTouchee),
            Some(b) if !cibles.contains(&b) => Some(Faute::MauvaiseBille(b)),
            _ => None,
        };
        let mut v = Verdict { joueur, faute, groupe: None, rejoue: false, huit_remise: false, gagnant: None };

        if tombee(0) {
            self.table.reposer(0, v2(0.5, LIGNE_CASSE));
        }
        if tombee(8) {
            if self.casse {
                self.table.reposer(8, MOUCHE);
                v.huit_remise = true;
            } else {
                let gagne = faute.is_none() && cibles == [8];
                v.gagnant = Some(if gagne { joueur } else { 1 - joueur });
                self.gagnant = v.gagnant;
                return v;
            }
        }
        if faute.is_none() && !self.casse && self.groupe0.is_none() {
            // La première bille tombée décide du groupe.
            v.groupe = compte.empochees.iter().find_map(|&b| Groupe::de(b));
            if let Some(g) = v.groupe {
                self.groupe0 = Some(if joueur == 0 { g } else { g.autre() });
            }
        }
        let sien = self.groupe(joueur);
        let bonne = compte.empochees.iter().any(|&b| match (Groupe::de(b), sien) {
            (Some(g), Some(s)) => g == s,
            (Some(_), None) => true,
            _ => false,
        });
        v.rejoue = faute.is_none() && bonne;
        self.casse = false;
        self.main = if faute.is_some() { Main::Partout } else { Main::Non };
        if !v.rejoue {
            self.joueur = 1 - joueur;
        }
        v
    }

    /// Texte de sauvegarde (billes à l'arrêt).
    pub fn ecrire(&self) -> String {
        let groupe = match self.groupe0 {
            None => 0,
            Some(Groupe::Pleines) => 1,
            Some(Groupe::Rayees) => 2,
        };
        let main = match self.main {
            Main::Non => 0,
            Main::Casse => 1,
            Main::Partout => 2,
        };
        let billes: Vec<String> = self
            .table
            .billes
            .iter()
            .map(|b| if b.en_jeu { format!("{:.5},{:.5}", b.p.x, b.p.y) } else { "-".into() })
            .collect();
        format!("{}|{groupe}|{main}|{}|{}", self.joueur, self.casse as u8, billes.join(";"))
    }

    pub fn lire(texte: &str) -> Option<Self> {
        let champs: Vec<&str> = texte.split('|').collect();
        let [joueur, groupe, main, casse, billes] = champs[..] else { return None };
        let mut table = Table { billes: [Bille::default(); NB] };
        let places: Vec<&str> = billes.split(';').collect();
        if places.len() != NB {
            return None;
        }
        for (b, place) in table.billes.iter_mut().zip(places) {
            if place != "-" {
                let (x, y) = place.split_once(',')?;
                let p: V2 = v2(x.parse().ok()?, y.parse().ok()?);
                if !(-0.2..2.2).contains(&p.x) || !(-0.2..2.2).contains(&p.y) {
                    return None;
                }
                *b = Bille { p, en_jeu: true, ..Bille::default() };
            }
        }
        // Sans la blanche ou la 8, il n'y a plus de partie.
        if !table.billes[0].en_jeu || !table.billes[8].en_jeu {
            return None;
        }
        Some(Self {
            table,
            joueur: joueur.parse().ok().filter(|&j| j < 2)?,
            groupe0: match groupe {
                "0" => None,
                "1" => Some(Groupe::Pleines),
                "2" => Some(Groupe::Rayees),
                _ => return None,
            },
            casse: casse == "1",
            main: match main {
                "0" => Main::Non,
                "1" => Main::Casse,
                "2" => Main::Partout,
                _ => return None,
            },
            gagnant: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Partie en cours (après la casse) où `tombees` ne sont déjà plus sur la table.
    fn partie(groupe0: Option<Groupe>, tombees: &[usize]) -> Partie {
        let mut p = Partie::nouvelle(&mut Rng::new(1), 0);
        p.casse = false;
        p.main = Main::Non;
        p.groupe0 = groupe0;
        for &b in tombees {
            p.table.billes[b].en_jeu = false;
        }
        p
    }

    fn coup(p: &mut Partie, premiere: Option<usize>, empochees: &[usize]) -> Verdict {
        for &b in empochees {
            p.table.billes[b].en_jeu = false;
        }
        p.conclure(&Compte { premiere, empochees: empochees.to_vec(), ..Compte::default() })
    }

    #[test]
    fn casse_table_ouverte() {
        let mut p = Partie::nouvelle(&mut Rng::new(1), 0);
        let v = coup(&mut p, Some(1), &[3]);
        assert!(v.rejoue && v.groupe.is_none() && p.groupe0.is_none());
        // Le groupe se gagne au coup suivant.
        let v = coup(&mut p, Some(9), &[9, 2]);
        assert_eq!(v.groupe, Some(Groupe::Rayees));
        assert_eq!((p.joueur, p.groupe(0), p.groupe(1)), (0, Some(Groupe::Rayees), Some(Groupe::Pleines)));
    }

    #[test]
    fn huit_a_la_casse_remise() {
        let mut p = Partie::nouvelle(&mut Rng::new(1), 0);
        let v = coup(&mut p, Some(1), &[8]);
        assert!(v.huit_remise && v.gagnant.is_none() && p.table.billes[8].en_jeu);
        assert_eq!(p.joueur, 1);
    }

    #[test]
    fn fautes() {
        for (premiere, empochees, faute) in [
            (Some(1), vec![0], Faute::BlancheTombee),
            (None, vec![], Faute::AucuneTouchee),
            (Some(9), vec![9], Faute::MauvaiseBille(9)),
            (Some(8), vec![], Faute::MauvaiseBille(8)),
        ] {
            let mut p = partie(Some(Groupe::Pleines), &[]);
            let v = coup(&mut p, premiere, &empochees);
            assert_eq!(v.faute, Some(faute));
            assert_eq!((p.joueur, p.main), (1, Main::Partout));
            assert!(p.table.billes[0].en_jeu, "la blanche est reposée");
        }
    }

    #[test]
    fn main_passee_sans_bille() {
        let mut p = partie(Some(Groupe::Pleines), &[]);
        assert!(!coup(&mut p, Some(1), &[]).rejoue);
        assert_eq!((p.joueur, p.main), (1, Main::Non));
        // Empocher seulement une bille adverse passe aussi la main.
        let mut p = partie(Some(Groupe::Pleines), &[]);
        assert!(!coup(&mut p, Some(1), &[12]).rejoue);
    }

    #[test]
    fn fin_sur_la_huit() {
        let pleines = [1, 2, 3, 4, 5, 6, 7];
        let mut p = partie(Some(Groupe::Pleines), &pleines);
        assert_eq!(p.cibles(), vec![8]);
        assert_eq!(coup(&mut p, Some(8), &[8]).gagnant, Some(0));
        // Avec la blanche, c'est perdu.
        let mut p = partie(Some(Groupe::Pleines), &pleines);
        assert_eq!(coup(&mut p, Some(8), &[8, 0]).gagnant, Some(1));
        // Trop tôt aussi, même en même temps que la dernière bille.
        let mut p = partie(Some(Groupe::Pleines), &pleines[..6]);
        assert_eq!(coup(&mut p, Some(7), &[7, 8]).gagnant, Some(1));
    }

    #[test]
    fn sauvegarde_fidele() {
        let mut p = partie(Some(Groupe::Rayees), &[2, 9, 15]);
        p.joueur = 1;
        let q = Partie::lire(&p.ecrire()).expect("relecture");
        assert_eq!(p.ecrire(), q.ecrire());
        assert_eq!((q.joueur, q.groupe0, q.casse, q.main), (1, Some(Groupe::Rayees), false, Main::Non));
        for faux in ["", "0|0|0|0", "0|0|0|0|1,1", "abc|1|2|3|4"] {
            assert!(Partie::lire(faux).is_none());
        }
    }
}
