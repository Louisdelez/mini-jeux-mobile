//! Entraînement en solo : des figures à répéter, notées de une à trois étoiles.

use crate::physique::{Bille, Compte, LARGEUR, LIGNE_CASSE, NB, Table, V2, v2};
use crate::regles::Rng;

/// Ce que demande un exercice en un seul coup, en plus de rentrer la bille.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Regle {
    Rentrer,
    /// La blanche s'arrête dans le cercle (x, y, rayon).
    Zone(f64, f64, f64),
    /// La bille touche une bande avant de tomber.
    BilleParBande,
    /// La blanche touche une bande avant la bille.
    BlancheParBande,
    /// La bille est poussée par une autre.
    Combinaison,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Genre {
    /// Un seul coup, à réussir plusieurs fois de suite.
    Coup(Regle),
    /// Vider la table en ratant le moins possible.
    Suite { ordre: bool },
    /// Table complète, sans règle.
    Libre,
}

pub struct Exercice {
    /// Nom dans la sauvegarde : ne pas le changer.
    pub code: &'static str,
    pub nom: &'static str,
    pub but: &'static str,
    blanche: (f64, f64),
    /// Billes posées ; celles de `cibles` sont à rentrer, les autres gênent ou servent de relais.
    billes: &'static [(usize, f64, f64)],
    cibles: &'static [usize],
    pub genre: Genre,
}

/// Nombre de réussites de suite pour une, deux et trois étoiles.
pub const PALIERS: [u32; 3] = [1, 3, 5];

pub const EXERCICES: [Exercice; 15] = [
    Exercice {
        code: "droit",
        nom: "Tout droit",
        but: "Rentre la bille dans le coin.",
        blanche: (0.65, 0.65),
        billes: &[(1, 0.3, 0.3)],
        cibles: &[1],
        genre: Genre::Coup(Regle::Rentrer),
    },
    Exercice {
        code: "coupe",
        nom: "La coupe",
        but: "Touche la bille sur le côté pour l'envoyer dans le coin.",
        blanche: (0.36, 0.95),
        billes: &[(2, 0.3, 0.35)],
        cibles: &[2],
        genre: Genre::Coup(Regle::Rentrer),
    },
    Exercice {
        code: "milieu",
        nom: "Poche du milieu",
        but: "Rentre la bille dans la poche du milieu, sans taper trop fort.",
        blanche: (0.25, 1.4),
        billes: &[(3, 0.7, 1.1)],
        cibles: &[3],
        genre: Genre::Coup(Regle::Rentrer),
    },
    Exercice {
        code: "loin",
        nom: "De loin",
        but: "Rentre la bille d'un bout à l'autre de la table.",
        blanche: (0.7, 1.6),
        billes: &[(4, 0.25, 0.567)],
        cibles: &[4],
        genre: Genre::Coup(Regle::Rentrer),
    },
    Exercice {
        code: "fine",
        nom: "Coupe fine",
        but: "Effleure à peine la bille pour l'envoyer dans le coin.",
        blanche: (0.1, 0.92),
        billes: &[(5, 0.3, 0.35)],
        cibles: &[5],
        genre: Genre::Coup(Regle::Rentrer),
    },
    Exercice {
        code: "arret",
        nom: "L'arrêt",
        but: "Rentre la bille et laisse la blanche dans le cercle. Frappe‑la un peu sous le centre.",
        blanche: (0.58, 0.58),
        billes: &[(6, 0.3, 0.3)],
        cibles: &[6],
        genre: Genre::Coup(Regle::Zone(0.344, 0.344, 0.09)),
    },
    Exercice {
        code: "coule",
        nom: "Le coulé",
        but: "Rentre la bille et fais suivre la blanche jusqu'au cercle. Frappe‑la en haut.",
        blanche: (0.74, 0.74),
        billes: &[(7, 0.5, 0.5)],
        cibles: &[7],
        genre: Genre::Coup(Regle::Zone(0.27, 0.27, 0.12)),
    },
    Exercice {
        code: "retro",
        nom: "Le rétro",
        but: "Rentre la bille et fais revenir la blanche dans le cercle. Frappe‑la en bas.",
        blanche: (0.48, 0.48),
        billes: &[(1, 0.3, 0.3)],
        cibles: &[1],
        genre: Genre::Coup(Regle::Zone(0.64, 0.64, 0.13)),
    },
    Exercice {
        code: "relais",
        nom: "La combinaison",
        but: "Rentre la 2 en la poussant avec la 1.",
        blanche: (0.62, 0.68),
        billes: &[(1, 0.32, 0.32), (2, 0.2, 0.2)],
        cibles: &[2],
        genre: Genre::Coup(Regle::Combinaison),
    },
    Exercice {
        code: "bande",
        nom: "Par la bande",
        but: "Fais rebondir la bille sur la bande d'en face pour la rentrer au milieu.",
        blanche: (0.25, 0.6),
        billes: &[(3, 0.7, 0.75)],
        cibles: &[3],
        genre: Genre::Coup(Regle::BilleParBande),
    },
    Exercice {
        code: "detour",
        nom: "Le détour",
        but: "Le passage est bouché : fais rebondir la blanche sur une bande pour rentrer la 4.",
        blanche: (0.45, 1.2),
        billes: &[(4, 0.07, 0.07), (8, 0.31, 0.78), (13, 0.24, 0.84), (11, 0.38, 0.72)],
        cibles: &[4],
        genre: Genre::Coup(Regle::BlancheParBande),
    },
    Exercice {
        code: "ligne",
        nom: "La ligne",
        but: "Rentre les quatre billes, dans l'ordre que tu veux. Place d'abord la blanche.",
        blanche: (0.3, 1.1),
        billes: &[(1, 0.5, 0.4), (2, 0.5, 0.58), (3, 0.5, 0.76), (4, 0.5, 0.94)],
        cibles: &[1, 2, 3, 4],
        genre: Genre::Suite { ordre: false },
    },
    Exercice {
        code: "cercle",
        nom: "Le cercle",
        but: "La blanche part du centre : rentre les six billes, dans l'ordre que tu veux.",
        blanche: (0.5, 0.55),
        billes: &[(1, 0.5, 0.29), (2, 0.725, 0.42), (3, 0.725, 0.68), (4, 0.5, 0.81), (5, 0.275, 0.68), (6, 0.275, 0.42)],
        cibles: &[1, 2, 3, 4, 5, 6],
        genre: Genre::Suite { ordre: false },
    },
    Exercice {
        code: "l",
        nom: "Le L",
        but: "Rentre les billes dans l'ordre, de la 1 à la 5. Prépare toujours le coup d'après !",
        blanche: (0.45, 0.8),
        billes: &[(1, 0.22, 0.66), (2, 0.22, 0.48), (3, 0.22, 0.3), (4, 0.4, 0.3), (5, 0.58, 0.3)],
        cibles: &[1, 2, 3, 4, 5],
        genre: Genre::Suite { ordre: true },
    },
    Exercice {
        code: "libre",
        nom: "Table libre",
        but: "Aucune règle : joue comme tu veux et déplace la blanche quand tu veux.",
        blanche: (0.5, LIGNE_CASSE + 0.05),
        billes: &[],
        cibles: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        genre: Genre::Libre,
    },
];

/// Résultat d'un coup d'entraînement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Issue {
    /// La figure continue ; `Some` dit pourquoi le coup compte comme raté.
    Continue(Option<&'static str>),
    /// Exercice réussi, avec les étoiles qu'il vaut.
    Reussi(u32),
    /// Coup unique raté : on le rejoue à l'identique.
    Rate(&'static str),
}

pub struct Seance {
    pub n: usize,
    /// Réussites de suite (coup unique).
    pub serie: u32,
    /// Coups ratés dans la figure en cours (suite).
    pub rates: u32,
    miroir: bool,
    depart: Table,
}

impl Seance {
    pub fn nouvelle(n: usize, rng: &mut Rng) -> Self {
        let mut s = Self { n, serie: 0, rates: 0, miroir: false, depart: Table { billes: [Bille::default(); NB] } };
        s.varier(rng);
        s
    }

    pub fn exercice(&self) -> &'static Exercice {
        &EXERCICES[self.n]
    }

    fn placer(&self, x: f64, y: f64) -> V2 {
        v2(if self.miroir { LARGEUR - x } else { x }, y)
    }

    /// Nouvelle version de la figure : côté tiré au sort et blanche un peu
    /// décalée, pour ne pas réussir en répétant le même geste les yeux fermés.
    pub fn varier(&mut self, rng: &mut Rng) {
        let e = self.exercice();
        self.rates = 0;
        self.miroir = rng.entier(2) == 1;
        if e.genre == Genre::Libre {
            self.depart = Table::nouvelle(|n| rng.entier(n));
            return;
        }
        let mut ecart = || (rng.reel() - 0.5) * 0.04;
        let (dx, dy) = (ecart(), ecart());
        self.depart.billes = [Bille::default(); NB];
        self.depart.billes[0] = Bille::posee(self.placer(e.blanche.0 + dx, e.blanche.1 + dy));
        for &(b, x, y) in e.billes {
            self.depart.billes[b] = Bille::posee(self.placer(x, y));
        }
    }

    pub fn table(&self) -> Table {
        self.depart.clone()
    }

    /// La blanche peut-elle être déplacée avant ce coup ?
    pub fn en_main(&self, debut: bool) -> bool {
        match self.exercice().genre {
            Genre::Coup(_) => false,
            Genre::Suite { .. } => debut,
            Genre::Libre => true,
        }
    }

    pub fn zone(&self) -> Option<(V2, f64)> {
        match self.exercice().genre {
            Genre::Coup(Regle::Zone(x, y, r)) => Some((self.placer(x, y), r)),
            _ => None,
        }
    }

    /// Billes à rentrer maintenant (la plus petite seulement si l'ordre compte).
    pub fn a_rentrer(&self, table: &Table) -> Vec<usize> {
        let restantes = self.exercice().cibles.iter().copied().filter(|&b| table.billes[b].en_jeu);
        match self.exercice().genre {
            Genre::Suite { ordre: true } => restantes.take(1).collect(),
            _ => restantes.collect(),
        }
    }

    /// La blanche a-t-elle le droit de toucher cette bille en premier ?
    pub fn permise(&self, table: &Table, bille: usize) -> bool {
        match self.exercice().genre {
            Genre::Suite { ordre: true } => self.a_rentrer(table).contains(&bille),
            Genre::Coup(Regle::Combinaison) => !self.exercice().cibles.contains(&bille),
            _ => true,
        }
    }

    /// Juge le coup, table à l'arrêt, et repose ce qui doit l'être.
    pub fn juger(&mut self, table: &mut Table, compte: &Compte) -> Issue {
        let e = self.exercice();
        let tombee = |b: usize| compte.empochees.contains(&b);
        match e.genre {
            Genre::Coup(regle) => {
                let bille = e.cibles[0];
                let blanche = table.billes[0].p;
                let rate = if tombee(0) {
                    Some("la blanche est tombée.")
                } else if !tombee(bille) {
                    Some("la bille n'est pas rentrée.")
                } else {
                    match regle {
                        Regle::Combinaison if compte.premiere == Some(bille) => Some("il fallait pousser la 2 avec la 1."),
                        Regle::BilleParBande if !compte.bandes[bille] => Some("la bille devait toucher une bande."),
                        Regle::BlancheParBande if !compte.bande_avant => Some("la blanche devait d'abord toucher une bande."),
                        Regle::Zone(..) if self.zone().is_some_and(|(c, r)| (blanche - c).norme() > r) => {
                            Some("la blanche s'est arrêtée hors du cercle.")
                        }
                        _ => None,
                    }
                };
                if let Some(raison) = rate {
                    self.serie = 0;
                    return Issue::Rate(raison);
                }
                self.serie += 1;
                Issue::Reussi(PALIERS.iter().filter(|&&p| self.serie >= p).count() as u32)
            }
            Genre::Suite { ordre } => {
                let mut raison = None;
                if ordre {
                    // La bille du moment : la plus petite encore là avant le coup.
                    let due = e.cibles.iter().copied().find(|&b| table.billes[b].en_jeu || tombee(b));
                    let juste = compte.premiere == due;
                    for &b in compte.empochees.iter().filter(|&&b| b != 0 && !(juste && Some(b) == due)) {
                        table.reposer(b, self.depart.billes[b].p);
                        raison = Some("il faut les rentrer dans l'ordre.");
                    }
                }
                if tombee(0) {
                    table.reposer(0, v2(0.5, 1.2));
                    raison = Some("la blanche est tombée.");
                } else if compte.empochees.is_empty() {
                    raison = Some("aucune bille rentrée.");
                }
                self.rates += raison.is_some() as u32;
                if self.a_rentrer(table).is_empty() {
                    return Issue::Reussi(3 - self.rates.min(2));
                }
                Issue::Continue(raison)
            }
            Genre::Libre => {
                if tombee(0) {
                    table.reposer(0, v2(0.5, LIGNE_CASSE));
                }
                Issue::Continue(None)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physique::{RAYON, Tir};

    /// Plus grande erreur de visée permise (en degrés), pour la meilleure force
    /// et le meilleur effet. Zéro : la figure est infaisable.
    fn tolerance(s: &Seance) -> (f64, Tir) {
        let Genre::Coup(regle) = s.exercice().genre else { panic!("coup unique seulement") };
        let table = s.table();
        let blanche = table.billes[0].p;
        let premiere = s.exercice().billes[0].0;
        let vers = table.billes[premiere].p - blanche;
        let (centre, demi) = match regle {
            Regle::BlancheParBande => (0.0, std::f64::consts::PI),
            _ => (vers.angle(), (2.0 * RAYON / vers.norme()).min(1.0).asin()),
        };
        let effets: &[f64] = if matches!(regle, Regle::Zone(..)) { &[-1.0, -0.7, -0.4, 0.0, 0.5, 1.0] } else { &[0.0] };
        // Le détour se cherche tout autour de la table, mais sa marge est large.
        let degres = if regle == Regle::BlancheParBande { 0.25 } else { 0.1 };
        let pas = f64::to_radians(degres);
        let mut mieux = (0.0, Tir::default());
        for vitesse in [0.9, 1.2, 1.6, 2.1, 2.8, 3.8] {
            for &y in effets {
                let (mut suite, n) = (0, (2.0 * demi / pas) as usize);
                for k in 0..=n {
                    let tir = Tir { angle: centre - demi + k as f64 * pas, vitesse, effet: v2(0.0, y) };
                    let mut t = table.clone();
                    let compte = t.simuler(&tir);
                    let mut essai = Seance { n: s.n, serie: 0, rates: 0, miroir: s.miroir, depart: table.clone() };
                    let bon = matches!(essai.juger(&mut t, &compte), Issue::Reussi(_));
                    suite = if bon { suite + 1 } else { 0 };
                    if suite as f64 * degres > mieux.0 {
                        mieux = (suite as f64 * degres, tir);
                    }
                }
            }
        }
        mieux
    }

    /// Chaque coup d'entraînement est faisable, dans ses différentes versions.
    #[test]
    fn exercices_faisables() {
        let coups = (0..EXERCICES.len()).filter(|&n| matches!(EXERCICES[n].genre, Genre::Coup(_)));
        std::thread::scope(|sc| {
            let fils: Vec<_> = coups
                .map(|n| {
                    sc.spawn(move || {
                        let mut rng = Rng::new(n as u64);
                        [0; 3].map(|_| tolerance(&Seance::nouvelle(n, &mut rng)))
                    })
                })
                .collect();
            for (n, f) in fils.into_iter().enumerate() {
                let r = f.join().expect("exercice");
                println!("{:<16} {}", EXERCICES[n].nom, r.map(|(d, t)| format!("{d:.2}° à {:.1} m/s, effet {:+.1}", t.vitesse, t.effet.y)).join(" | "));
                assert!(r.iter().all(|x| x.0 >= 0.25), "{} est trop difficile", EXERCICES[n].nom);
            }
        });
    }

    #[test]
    fn figures_bien_posees() {
        let mut rng = Rng::new(3);
        for n in 0..EXERCICES.len() {
            for _ in 0..20 {
                let s = Seance::nouvelle(n, &mut rng);
                let t = s.table();
                for (i, b) in t.billes.iter().enumerate().filter(|(_, b)| b.en_jeu) {
                    assert!(t.place_valable(i, b.p, false), "{} : bille {i}", EXERCICES[n].nom);
                }
                assert!(s.exercice().cibles.iter().all(|&b| t.billes[b].en_jeu));
            }
        }
        let codes: std::collections::HashSet<_> = EXERCICES.iter().map(|e| e.code).collect();
        assert_eq!(codes.len(), EXERCICES.len(), "un code par exercice");
    }

    fn seance(code: &str) -> (Seance, Table) {
        let n = EXERCICES.iter().position(|e| e.code == code).expect("code");
        let s = Seance::nouvelle(n, &mut Rng::new(1));
        let t = s.table();
        (s, t)
    }

    fn jouer(s: &mut Seance, t: &mut Table, premiere: usize, empochees: &[usize]) -> Issue {
        for &b in empochees {
            t.billes[b].en_jeu = false;
        }
        s.juger(t, &Compte { premiere: Some(premiere), empochees: empochees.to_vec(), ..Compte::default() })
    }

    #[test]
    fn etoiles_par_series() {
        let (mut s, t) = seance("droit");
        let etoiles: Vec<Issue> = (0..5).map(|_| jouer(&mut s, &mut t.clone(), 1, &[1])).collect();
        assert_eq!(etoiles, [1, 1, 2, 2, 3].map(Issue::Reussi));
        assert!(matches!(jouer(&mut s, &mut t.clone(), 1, &[]), Issue::Rate(_)));
        assert_eq!(s.serie, 0);
    }

    #[test]
    fn suite_dans_l_ordre() {
        let (mut s, mut t) = seance("l");
        assert_eq!(jouer(&mut s, &mut t, 1, &[1]), Issue::Continue(None));
        // La 4 tombe trop tôt : elle revient à sa place et le coup est raté.
        assert!(matches!(jouer(&mut s, &mut t, 2, &[4]), Issue::Continue(Some(_))));
        assert!(t.billes[4].en_jeu);
        for b in 2..5 {
            assert_eq!(jouer(&mut s, &mut t, b, &[b]), Issue::Continue(None));
        }
        assert_eq!(jouer(&mut s, &mut t, 5, &[5]), Issue::Reussi(2));
    }
}
