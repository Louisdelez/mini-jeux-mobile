//! La partie : les pompons, leurs besoins, ce qu'ils deviennent, le garde-manger, le jardin — et sa
//! sauvegarde en texte. Rien ici ne punit : un besoin ne descend jamais à zéro, personne ne tombe malade
//! ni ne s'en va.

use std::fmt::Write;

use crate::decor::Decoration;
use crate::maths::{Hasard, hache};
use crate::meubles::{PAPIERS, SOLS, TAPIS};
use crate::objets::{FRAISE, GRAINES, PLATS};
use crate::pompon::{Allure, CHAPEAUX, FORMES, Forme, RARE, Stade, TEINTES};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Besoin {
    Ventre,
    Propre,
    Joie,
    Repos,
    Calin,
}

pub const BESOINS: [Besoin; 5] = [Besoin::Ventre, Besoin::Propre, Besoin::Joie, Besoin::Repos, Besoin::Calin];

/// Ce qu'on fait le plus souvent avec lui : de quoi décider ce qu'il deviendra.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Habitude {
    Calins,
    Repas,
    Bains,
    Dodos,
    Jeux,
    Jardin,
    Veillees,
}

/// Un « petit creux », jamais plus : les besoins s'arrêtent là.
pub const PLANCHER: f32 = 0.25;
/// Ce que perd chaque besoin en une heure.
const USURE: [f32; 5] = [0.13, 0.06, 0.10, 0.08, 0.09];
/// Croissance à atteindre pour passer du bébé au petit, puis du petit au grand.
pub const SEUILS: [f32; 2] = [13.0, 70.0];
/// Une fois grand, l'amitié continue : un cœur de plus tous les… et un œuf arrive au premier.
pub const COEUR: f32 = 35.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Pompon {
    pub nom: String,
    pub stade: Stade,
    pub forme: Forme,
    pub teinte: u8,
    pub chapeau: u8,
    pub besoins: [f32; 5],
    pub croissance: f32,
    pub habitudes: [f32; 7],
    /// Son goûter préféré, et si on l'a découvert.
    pub prefere: u8,
    pub devine: bool,
    /// Chaleur de l'œuf, de 0 à 1.
    pub chaleur: f32,
    /// Jour de naissance (depuis 1970).
    pub ne_le: i64,
}

impl Pompon {
    pub fn oeuf(teinte: u8, h: &mut Hasard) -> Pompon {
        Pompon {
            nom: String::new(),
            stade: Stade::Oeuf,
            forme: Forme::Lapin,
            teinte,
            chapeau: 0,
            besoins: [0.45, 0.62, 0.50, 0.70, 0.50],
            croissance: 0.0,
            habitudes: [0.0; 7],
            prefere: 1 + h.entier(PLATS.len() - 1) as u8,
            devine: false,
            chaleur: 0.0,
            ne_le: 0,
        }
    }

    pub fn allure(&self) -> Allure {
        Allure { stade: self.stade, forme: self.forme, teinte: self.teinte, chapeau: self.chapeau }
    }

    pub fn besoin(&self, b: Besoin) -> f32 {
        self.besoins[b as usize]
    }

    /// Le temps passe ; endormi, il se repose et le reste descend trois fois moins vite.
    pub fn passer(&mut self, heures: f32, dort: bool) {
        if self.stade == Stade::Oeuf {
            return;
        }
        for (n, b) in self.besoins.iter_mut().enumerate() {
            if dort && n == Besoin::Repos as usize {
                *b = (*b + heures * 0.5).min(1.0);
            } else if *b > PLANCHER {
                *b = (*b - USURE[n] * heures * if dort { 0.33 } else { 1.0 }).max(PLANCHER);
            }
        }
        // Il grandit aussi tout seul, un peu, même quand on n'est pas là.
        self.croissance += heures.min(24.0) * 0.4;
    }

    /// Prend soin de lui. Renvoie ce que le besoin a vraiment gagné.
    pub fn soigner(&mut self, b: Besoin, gain: f32, h: Habitude, veillee: bool) -> f32 {
        let avant = self.besoins[b as usize];
        let apres = (avant + gain).min(1.0);
        self.besoins[b as usize] = apres;
        let vrai = (apres - avant).max(0.0);
        // Un peu d'attention de trop fait toujours plaisir.
        let compte = vrai + (gain - vrai).max(0.0) * 0.12;
        self.croissance += compte * 5.0;
        self.habitudes[h as usize] += compte;
        if veillee {
            self.habitudes[Habitude::Veillees as usize] += compte * 0.7;
        }
        vrai
    }

    /// Prêt à grandir ?
    pub fn mur(&self) -> bool {
        match self.stade {
            Stade::Bebe => self.croissance >= SEUILS[0],
            Stade::Petit => self.croissance >= SEUILS[1],
            _ => false,
        }
    }

    /// Part du chemin jusqu'au prochain âge (ou au prochain cœur), de 0 à 1.
    pub fn chemin(&self) -> f32 {
        let (a, b) = match self.stade {
            Stade::Oeuf => return self.chaleur,
            Stade::Bebe => (0.0, SEUILS[0]),
            Stade::Petit => (SEUILS[0], SEUILS[1]),
            Stade::Grand => {
                let n = ((self.croissance - SEUILS[1]) / COEUR).floor().max(0.0);
                (SEUILS[1] + n * COEUR, SEUILS[1] + (n + 1.0) * COEUR)
            }
        };
        ((self.croissance - a) / (b - a)).clamp(0.0, 1.0)
    }

    /// Cœurs d'amitié d'un grand, sur cinq.
    pub fn coeurs(&self) -> usize {
        if self.stade != Stade::Grand { 0 } else { (((self.croissance - SEUILS[1]) / COEUR) as usize).min(5) }
    }

    /// Ce qu'il va devenir : la plus forte des habitudes, ou le petit dragon si tout s'équilibre.
    /// Une forme qu'on n'a jamais rencontrée a un petit coup de pouce.
    pub fn destin(&self, vues: u32) -> Forme {
        // Certaines attentions reviennent plus souvent que d'autres : on les ramène à la même échelle.
        const POIDS: [f32; 7] = [1.0, 0.85, 1.35, 1.10, 0.95, 1.6, 0.75];
        const DEVIENT: [Forme; 7] = [Forme::Lapin, Forme::Ours, Forme::Axolotl, Forme::Mouton, Forme::Renard, Forme::Grenouille, Forme::Chat];
        let vu = |f: Forme| vues >> FORMES.iter().position(|x| *x == f).unwrap_or(0) & 1 == 1;
        let brut: Vec<f32> = (0..7).map(|n| self.habitudes[n] * POIDS[n]).collect();
        let soins = &brut[..5];
        let (haut, somme) = (soins.iter().fold(0.0f32, |a, b| a.max(*b)), soins.iter().sum::<f32>());
        if somme > 0.0 && haut / somme < if vu(Forme::Dragon) { 0.25 } else { 0.27 } && brut[5] < haut && brut[6] < haut {
            return Forme::Dragon;
        }
        let mut choix = (0, -1.0);
        for n in 0..7 {
            let v = brut[n] * if vu(DEVIENT[n]) { 1.0 } else { 1.35 };
            if v > choix.1 {
                choix = (n, v);
            }
        }
        DEVIENT[choix.0]
    }

    /// Le besoin le plus pressant, s'il y en a un.
    pub fn envie(&self) -> Option<Besoin> {
        let (n, v) = self.besoins.iter().enumerate().min_by(|a, b| a.1.total_cmp(b.1))?;
        (*v < 0.45).then_some(BESOINS[n])
    }
}

/// Un pot du jardin.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pot {
    pub graine: Option<u8>,
    /// De 0 à 1.
    pub pousse: f32,
    /// La terre est humide jusqu'à cet instant (secondes) ; tout pousse alors deux fois plus vite.
    pub humide: f64,
}

/// Durée d'un arrosage, en secondes.
const HUMIDE: f64 = 1800.0;

impl Pot {
    fn pousser(&mut self, de: f64, a: f64) {
        if let Some(g) = self.graine.and_then(|g| GRAINES.get(g as usize)) {
            let mouille = (self.humide.min(a) - de).clamp(0.0, a - de);
            let temps = (a - de) + mouille;
            self.pousse = (self.pousse + (temps / 60.0) as f32 / g.minutes).min(1.0);
        }
    }

    pub fn mur(&self) -> bool {
        self.graine.is_some() && self.pousse >= 1.0
    }

    pub fn arroser(&mut self, maintenant: f64) {
        self.humide = maintenant + HUMIDE;
        // Un coup de pouce visible tout de suite.
        if self.graine.is_some() {
            self.pousse = (self.pousse + 0.06).min(1.0);
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Partie {
    pub pompons: Vec<Pompon>,
    /// Celui qui vit à la maison ; les autres sont au jardin.
    pub ici: usize,
    pub etoiles: u32,
    pub garde_manger: [u32; PLATS.len()],
    pub chapeaux: u32,
    pub papiers: u32,
    pub sols: u32,
    pub tapis: u32,
    pub deco: Decoration,
    pub pots: [Pot; 3],
    /// Formes déjà rencontrées.
    pub formes: u32,
    /// Teinte de l'œuf qui attend dans le nid.
    pub oeuf: Option<u8>,
    /// Le pompon de la maison dort, lampe éteinte.
    pub dort: bool,
    /// Dernier jour où l'on a ouvert le courrier.
    pub courrier: i64,
    pub conseils: u32,
    /// Meilleurs scores des petits jeux.
    pub records: [u32; 3],
    /// Dernière fois qu'on l'a vu (secondes).
    pub vu: f64,
    pub graine: u64,
}

/// Bits des articles offerts au départ : ceux qui ne coûtent rien.
fn offerts(prix: impl Iterator<Item = u32>) -> u32 {
    prix.enumerate().filter(|(_, p)| *p == 0).fold(0, |a, (n, _)| a | 1 << n)
}

impl Partie {
    pub fn new(graine: u64, maintenant: f64) -> Partie {
        let mut h = Hasard::new(graine);
        let teinte = h.entier(TEINTES.len() - 1) as u8;
        let mut garde_manger = [0; PLATS.len()];
        garde_manger[5] = 2;
        garde_manger[6] = 1;
        Partie {
            pompons: vec![Pompon::oeuf(teinte, &mut h)],
            ici: 0,
            etoiles: 20,
            garde_manger,
            chapeaux: offerts(CHAPEAUX.iter().map(|c| c.prix)),
            papiers: offerts(PAPIERS.iter().map(|c| c.prix)),
            sols: offerts(SOLS.iter().map(|c| c.prix)),
            tapis: offerts(TAPIS.iter().map(|c| c.prix)),
            deco: Decoration::DEPART,
            pots: [Pot::default(); 3],
            formes: 0,
            oeuf: None,
            dort: false,
            courrier: 0,
            conseils: 0,
            records: [0; 3],
            vu: maintenant,
            graine,
        }
    }

    pub fn moi(&self) -> &Pompon {
        &self.pompons[self.ici]
    }

    pub fn moi_mut(&mut self) -> &mut Pompon {
        &mut self.pompons[self.ici]
    }

    /// Le temps a passé. Au-delà d'un quart d'heure d'absence, il s'est mis en boule et a dormi.
    pub fn passer(&mut self, maintenant: f64) {
        let ecoule = (maintenant - self.vu).clamp(0.0, 40.0 * 86_400.0);
        let (heures, absent) = ((ecoule / 3600.0) as f32, ecoule > 900.0);
        let dort = self.dort || absent;
        let ici = self.ici;
        for (n, p) in self.pompons.iter_mut().enumerate() {
            if n == ici {
                p.passer(heures, dort);
            } else {
                // Au jardin, la vie est belle : ils ne manquent de rien.
                p.besoins = p.besoins.map(|b| b.max(0.8));
            }
        }
        for p in &mut self.pots {
            p.pousser(maintenant - ecoule, maintenant);
        }
        self.vu = maintenant;
    }

    /// Combien il reste de ce goûter ; la fraise ne s'épuise pas.
    pub fn reste(&self, plat: u8) -> Option<u32> {
        (plat != FRAISE).then(|| self.garde_manger[plat as usize])
    }

    /// Les goûters sur le plan de travail : la fraise, puis ce qu'on a.
    pub fn etal(&self) -> Vec<u8> {
        (0..PLATS.len() as u8).filter(|p| self.reste(*p).is_none_or(|n| n > 0)).collect()
    }

    pub fn payer(&mut self, prix: u32) -> bool {
        let assez = self.etoiles >= prix;
        if assez {
            self.etoiles -= prix;
        }
        assez
    }

    /// Un œuf se pose dans le nid quand le pompon de la maison est grand et bien attaché.
    pub fn couver(&mut self, h: &mut Hasard) -> bool {
        let pret = self.oeuf.is_none() && self.pompons.len() < 24 && self.pompons.iter().all(|p| p.stade == Stade::Grand) && self.pompons.iter().map(|p| p.coeurs()).sum::<usize>() >= self.pompons.len();
        if pret {
            let deja = |t: u8| self.pompons.iter().any(|p| p.teinte == t);
            let neuves: Vec<u8> = (0..RARE).filter(|t| !deja(*t)).collect();
            self.oeuf = Some(if h.chance(0.14) || neuves.is_empty() && !deja(RARE) {
                RARE
            } else if neuves.is_empty() {
                h.entier(RARE as usize) as u8
            } else {
                *h.choix(&neuves)
            });
        }
        pret
    }

    /// Ramène l'œuf à la maison ; celui qui y vivait part au jardin.
    pub fn adopter(&mut self) -> bool {
        let Some(t) = self.oeuf.take() else { return false };
        let mut h = Hasard::new(hache(self.graine, self.pompons.len() as u64));
        self.pompons.push(Pompon::oeuf(t, &mut h));
        self.ici = self.pompons.len() - 1;
        self.dort = false;
        true
    }

    // ---------- Sauvegarde ----------

    pub fn ecrire(&self) -> String {
        let mut s = String::from("pompon 1\n");
        let l = |v: &[u32]| v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" ");
        let o = |v: &[u8]| v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" ");
        let _ = writeln!(s, "ici {}\netoiles {}\nplats {}", self.ici, self.etoiles, l(&self.garde_manger));
        let _ = writeln!(s, "acquis {} {} {} {}", self.chapeaux, self.papiers, self.sols, self.tapis);
        let _ = writeln!(s, "deco {} {} {}", o(&self.deco.papiers), o(&self.deco.sols), o(&self.deco.tapis));
        for p in &self.pots {
            let _ = writeln!(s, "pot {} {:.4} {:.0}", p.graine.map_or(-1, |g| g as i32), p.pousse, p.humide);
        }
        let _ = writeln!(s, "formes {}\noeuf {}\ndort {}", self.formes, self.oeuf.map_or(-1, |t| t as i32), self.dort as u8);
        let _ = writeln!(s, "courrier {}\nconseils {}\nrecords {}\nvu {:.0}\ngraine {}", self.courrier, self.conseils, l(&self.records), self.vu, self.graine);
        for p in &self.pompons {
            let r = |v: &[f32]| v.iter().map(|n| format!("{n:.4}")).collect::<Vec<_>>().join(" ");
            let forme = FORMES.iter().position(|f| *f == p.forme).unwrap_or(0);
            let _ = writeln!(
                s,
                "pompon {} {} {} {} {:.4} {} {} {:.4} {} {} {} {}",
                p.stade as u8, forme, p.teinte, p.chapeau, p.croissance, p.prefere, p.devine as u8, p.chaleur, p.ne_le, r(&p.besoins), r(&p.habitudes), p.nom
            );
        }
        s
    }

    /// Relit une partie. Ce qui manque ou déborde reprend une valeur sage.
    pub fn lire(texte: &str) -> Option<Partie> {
        let mut lignes = texte.lines();
        if lignes.next()? != "pompon 1" {
            return None;
        }
        let mut p = Partie::new(1, 0.0);
        p.pompons.clear();
        let mut pot = 0;
        for ligne in lignes {
            let (cle, reste) = ligne.split_once(' ').unwrap_or((ligne, ""));
            let mots: Vec<&str> = reste.split_whitespace().collect();
            let n = |i: usize| mots.get(i).and_then(|m| m.parse::<f64>().ok()).filter(|v| v.is_finite()).unwrap_or(0.0);
            let borne = |i: usize, max: usize| (n(i).max(0.0) as usize).min(max - 1) as u8;
            match cle {
                "ici" => p.ici = n(0).max(0.0) as usize,
                "etoiles" => p.etoiles = n(0) as u32,
                "plats" => p.garde_manger = std::array::from_fn(|i| n(i) as u32),
                "acquis" => {
                    p.chapeaux |= n(0) as u32;
                    p.papiers |= n(1) as u32;
                    p.sols |= n(2) as u32;
                    p.tapis |= n(3) as u32;
                }
                "deco" => {
                    p.deco = Decoration {
                        papiers: std::array::from_fn(|i| borne(i, PAPIERS.len())),
                        sols: std::array::from_fn(|i| borne(4 + i, SOLS.len())),
                        tapis: std::array::from_fn(|i| borne(8 + i, TAPIS.len())),
                    }
                }
                "pot" if pot < 3 => {
                    p.pots[pot] = Pot { graine: (0.0..GRAINES.len() as f64).contains(&n(0)).then(|| n(0) as u8), pousse: (n(1) as f32).clamp(0.0, 1.0), humide: n(2) };
                    pot += 1;
                }
                "formes" => p.formes = n(0) as u32,
                "oeuf" => p.oeuf = (0.0..TEINTES.len() as f64).contains(&n(0)).then(|| n(0) as u8),
                "dort" => p.dort = n(0) > 0.0,
                "courrier" => p.courrier = n(0) as i64,
                "conseils" => p.conseils = n(0) as u32,
                "records" => p.records = std::array::from_fn(|i| n(i) as u32),
                "vu" => p.vu = n(0),
                "graine" => p.graine = mots.first().and_then(|m| m.parse().ok()).unwrap_or(1),
                "pompon" => p.pompons.push(Pompon {
                    stade: [Stade::Oeuf, Stade::Bebe, Stade::Petit, Stade::Grand][borne(0, 4) as usize],
                    forme: FORMES[borne(1, FORMES.len()) as usize],
                    teinte: borne(2, TEINTES.len()),
                    chapeau: borne(3, CHAPEAUX.len()),
                    croissance: n(4).max(0.0) as f32,
                    prefere: borne(5, PLATS.len()),
                    devine: n(6) > 0.0,
                    chaleur: (n(7) as f32).clamp(0.0, 1.0),
                    ne_le: n(8) as i64,
                    besoins: std::array::from_fn(|i| (n(9 + i) as f32).clamp(PLANCHER, 1.0)),
                    habitudes: std::array::from_fn(|i| n(14 + i).max(0.0) as f32),
                    nom: mots.get(21..).unwrap_or(&[]).join(" "),
                }),
                _ => {}
            }
        }
        if p.pompons.is_empty() {
            return None;
        }
        p.ici = p.ici.min(p.pompons.len() - 1);
        Some(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ne(p: &mut Partie) {
        p.moi_mut().stade = Stade::Bebe;
        p.moi_mut().nom = "Petit Mochi".into();
    }

    #[test]
    fn rien_ne_punit() {
        let mut p = Partie::new(3, 0.0);
        ne(&mut p);
        // Trente jours sans venir : un petit creux, bien reposé, et toujours là.
        p.passer(30.0 * 86_400.0);
        assert!(p.moi().besoins.iter().all(|b| *b >= PLANCHER));
        assert_eq!(p.moi().besoin(Besoin::Repos), 1.0);
        assert_eq!(p.pompons.len(), 1);
        // L'horloge qui recule ne casse rien.
        p.passer(5.0);
        assert!(p.moi().besoins.iter().all(|b| (PLANCHER..=1.0).contains(b)));
    }

    #[test]
    fn sauvegarde_fidele() {
        let mut p = Partie::new(8, 1000.0);
        ne(&mut p);
        p.moi_mut().soigner(Besoin::Ventre, 0.3, Habitude::Repas, true);
        p.pots[1] = Pot { graine: Some(2), pousse: 0.25, humide: 1500.0 };
        p.oeuf = Some(RARE);
        p.deco.papiers[2] = 7;
        p.garde_manger[4] = 9;
        let q = Partie::lire(&p.ecrire()).unwrap();
        assert_eq!(q.moi().nom, "Petit Mochi");
        assert_eq!(q.ecrire(), p.ecrire());
        for abime in ["", "pompon 1", "pompon 1\nici 7\npompon 9 99 99 99 nan", "autre"] {
            if let Some(q) = Partie::lire(abime) {
                assert!(q.ici < q.pompons.len() && q.moi().besoins.iter().all(|b| b.is_finite()));
            }
        }
    }

    #[test]
    fn chaque_habitude_a_sa_forme() {
        let essai = |h: &[(Habitude, Besoin, f32)]| {
            let mut p = Partie::new(1, 0.0);
            ne(&mut p);
            for _ in 0..20 {
                for (h, b, g) in h {
                    p.moi_mut().besoins = [0.3; 5];
                    p.moi_mut().soigner(*b, *g, *h, false);
                }
            }
            p.moi().destin(0)
        };
        use Besoin::*;
        use Habitude::*;
        assert_eq!(essai(&[(Calins, Calin, 0.5), (Repas, Ventre, 0.2)]), Forme::Lapin);
        assert_eq!(essai(&[(Repas, Ventre, 0.5), (Calins, Calin, 0.2)]), Forme::Ours);
        assert_eq!(essai(&[(Bains, Propre, 0.5), (Calins, Calin, 0.3)]), Forme::Axolotl);
        assert_eq!(essai(&[(Dodos, Repos, 0.5), (Calins, Calin, 0.3)]), Forme::Mouton);
        assert_eq!(essai(&[(Jeux, Joie, 0.5), (Calins, Calin, 0.3)]), Forme::Renard);
        assert_eq!(essai(&[(Jardin, Joie, 0.5), (Calins, Calin, 0.3)]), Forme::Grenouille);
        assert_eq!(essai(&[(Calins, Calin, 0.5), (Repas, Ventre, 0.58), (Bains, Propre, 0.38), (Dodos, Repos, 0.46), (Jeux, Joie, 0.52)]), Forme::Dragon);
    }

    #[test]
    fn le_jardin_pousse() {
        let mut p = Partie::new(1, 0.0);
        p.pots[0].graine = Some(0);
        p.passer(90.0);
        assert!((p.pots[0].pousse - 0.5).abs() < 0.01, "{}", p.pots[0].pousse);
        p.pots[0].arroser(90.0);
        p.passer(90.0 + 45.0);
        assert!(p.pots[0].mur(), "arrosé, il pousse deux fois plus vite");
    }

    #[test]
    fn la_famille_s_agrandit() {
        let mut h = Hasard::new(2);
        let mut p = Partie::new(1, 0.0);
        ne(&mut p);
        assert!(!p.couver(&mut h));
        p.moi_mut().stade = Stade::Grand;
        p.moi_mut().croissance = SEUILS[1] + COEUR + 1.0;
        assert!(p.couver(&mut h) && !p.couver(&mut h));
        assert_ne!(p.oeuf, Some(p.moi().teinte));
        assert!(p.adopter());
        assert_eq!((p.pompons.len(), p.ici, p.moi().stade), (2, 1, Stade::Oeuf));
        assert!(!p.adopter());
    }
}
