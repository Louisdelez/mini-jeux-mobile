//! La partie : ce que le joueur possède, et sa sauvegarde en texte (une ligne par sujet).

use std::collections::BTreeMap;

use crate::ile::Ile;
use crate::objets::{CHAPEAUX, Objet, TENUES, TENUES_OFFERTES};
use crate::persos::{CHEVEUX, Humain, NB_COIFFURES, PEAUX, Tenue};

pub const NB_VOISINS: usize = 7;
/// Points d'amitié à atteindre pour chaque cœur.
pub const COEURS: [u16; 5] = [3, 9, 18, 30, 45];
/// Taille de la maison (cases) et prix pour y arriver.
pub const MAISON: [(i32, i32, u32); 3] = [(8, 6, 0), (10, 7, 1500), (11, 9, 4000)];
/// Un fruit repousse en trois heures, une fleur s'ouvre en une (deux fois plus vite arrosée).
pub const FRUIT: f64 = 3.0 * 3600.0;
pub const FLORAISON: f64 = 3600.0;

/// Un meuble posé. `x`, `y` : case en haut à gauche.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub meuble: u8,
    pub x: i32,
    pub y: i32,
    pub miroir: bool,
    pub allume: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plante {
    pub x: i32,
    pub y: i32,
    pub espece: u8,
    /// Date (secondes) où elle s'épanouit ; 0 : fleur sauvage déjà ouverte.
    pub mure: f64,
    pub arrosee: bool,
}

impl Plante {
    /// Pousse (0), bouton (1), fleur (2).
    pub fn age(&self, maintenant: f64) -> u8 {
        let reste = self.mure - maintenant;
        if reste <= 0.0 { 2 } else if reste < FLORAISON * 0.5 { 1 } else { 0 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Amitie {
    pub points: u16,
    /// Dernier jour où l'on s'est parlé, et où l'on a offert quelque chose.
    pub bavarde: i64,
    pub offert: i64,
    /// Ce que l'on nous a demandé.
    pub demande: Option<Objet>,
    pub demande_jour: i64,
}

impl Amitie {
    pub fn coeurs(&self) -> usize {
        COEURS.iter().filter(|c| self.points >= **c).count()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lettre {
    pub de: u8,
    /// Rang du texte chez cet expéditeur.
    pub texte: u8,
    pub cadeau: Option<Objet>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Partie {
    pub nom: String,
    pub corps: Humain,
    pub tenue: u8,
    pub chapeau: u8,
    pub tenues: u32,
    pub chapeaux: u32,
    pub boutons: u32,
    pub sac: BTreeMap<Objet, u16>,
    pub maison: u8,
    pub toit: u8,
    pub papier: u8,
    pub parquet: u8,
    pub chez_moi: Vec<Place>,
    pub jardin: Vec<Place>,
    pub amities: [Amitie; NB_VOISINS],
    /// Date où les fruits d'un arbre sont revenus.
    pub arbres: BTreeMap<u16, f64>,
    pub plantes: Vec<Plante>,
    /// Dernier jour où chaque rocher a donné ses boutons.
    pub rochers: BTreeMap<u16, i64>,
    /// Coquillages de cette marée déjà ramassés.
    pub plage: (i64, u32),
    /// Jour de la dernière bouteille ouverte.
    pub bouteille: i64,
    pub carnet: BTreeMap<Objet, u16>,
    pub courrier: Vec<Lettre>,
    pub conseils: u32,
    pub jour: i64,
    pub visites: u32,
}

impl Partie {
    pub fn new(ile: &Ile) -> Partie {
        let place = |meuble, x, y| Place { meuble, x, y, miroir: false, allume: true };
        let mut p = Partie {
            nom: String::new(),
            corps: Humain { peau: 1, coiffure: 0, cheveux: 0 },
            tenue: 0,
            chapeau: 0,
            tenues: TENUES_OFFERTES,
            chapeaux: 1,
            boutons: 100,
            sac: BTreeMap::new(),
            maison: 0,
            toit: 0,
            papier: 0,
            parquet: 0,
            chez_moi: vec![place(0, 0, 0), place(5, 2, 0), place(26, 4, 2), place(31, 5, -1)],
            jardin: vec![place(34, 24, 30), place(34, 29, 30), place(33, 23, 28), place(33, 31, 28)],
            amities: Default::default(),
            arbres: BTreeMap::new(),
            plantes: ile.fleurs.iter().map(|f| Plante { x: f.0, y: f.1, espece: f.2, mure: 0.0, arrosee: false }).collect(),
            rochers: BTreeMap::new(),
            plage: (0, 0),
            bouteille: 0,
            carnet: BTreeMap::new(),
            courrier: Vec::new(),
            conseils: 0,
            jour: 0,
            visites: 0,
        };
        p.ajouter(Objet::Graine(0), 2);
        p.ajouter(Objet::Graine(1), 1);
        p
    }

    /// Range un objet dans le sac. Vrai si le carnet ne le connaissait pas.
    pub fn ajouter(&mut self, o: Objet, n: u16) -> bool {
        match o {
            Objet::Tenue(k) => {
                self.tenues |= 1 << k;
                return false;
            }
            Objet::Chapeau(k) => {
                self.chapeaux |= 1 << k;
                return false;
            }
            _ => {}
        }
        let e = self.sac.entry(o).or_insert(0);
        *e = e.saturating_add(n);
        if !o.trouvaille() {
            return false;
        }
        let vu = self.carnet.entry(o).or_insert(0);
        *vu = vu.saturating_add(n);
        *vu == n
    }

    pub fn combien(&self, o: Objet) -> u16 {
        self.sac.get(&o).copied().unwrap_or(0)
    }

    pub fn retirer(&mut self, o: Objet) -> bool {
        match self.sac.get_mut(&o) {
            Some(1) => {
                self.sac.remove(&o);
                true
            }
            Some(n) if *n > 1 => {
                *n -= 1;
                true
            }
            _ => false,
        }
    }

    /// Possède déjà ce vêtement ?
    pub fn porte(&self, o: Objet) -> bool {
        match o {
            Objet::Tenue(k) => self.tenues & 1 << k != 0,
            Objet::Chapeau(k) => self.chapeaux & 1 << k != 0,
            _ => false,
        }
    }

    pub fn payer(&mut self, prix: u32) -> bool {
        let oui = self.boutons >= prix;
        if oui {
            self.boutons -= prix;
        }
        oui
    }

    pub fn habits(&self) -> Tenue {
        let t = &TENUES[self.tenue as usize];
        Tenue { coupe: t.coupe, couleur: t.couleur, seconde: t.seconde, chapeau: CHAPEAUX[self.chapeau as usize].1 }
    }

    pub fn fruits(&self, arbre: usize, maintenant: f64) -> bool {
        self.arbres.get(&(arbre as u16)).is_none_or(|t| maintenant >= *t)
    }

    // ---------- Sauvegarde ----------

    pub fn ecrire(&self) -> String {
        let objet = |o: Option<Objet>| o.map_or("-".into(), Objet::code);
        let liste = |v: Vec<String>| v.join(" ");
        let places = |v: &[Place]| {
            liste(v.iter().map(|p| format!("{},{},{},{}", p.meuble, p.x, p.y, p.miroir as u8 | (p.allume as u8) << 1)).collect())
        };
        let objets = |m: &BTreeMap<Objet, u16>| liste(m.iter().map(|(o, n)| format!("{},{n}", o.code())).collect());
        let lignes = [
            ("version", "1".to_string()),
            ("nom", self.nom.replace('\n', " ")),
            ("corps", format!("{} {} {}", self.corps.peau, self.corps.coiffure, self.corps.cheveux)),
            ("habits", format!("{} {} {} {}", self.tenue, self.chapeau, self.tenues, self.chapeaux)),
            ("boutons", self.boutons.to_string()),
            ("sac", objets(&self.sac)),
            ("maison", format!("{} {} {} {}", self.maison, self.toit, self.papier, self.parquet)),
            ("chezmoi", places(&self.chez_moi)),
            ("jardin", places(&self.jardin)),
            (
                "amities",
                liste(self.amities.iter().map(|a| format!("{},{},{},{},{}", a.points, a.bavarde, a.offert, objet(a.demande), a.demande_jour)).collect()),
            ),
            ("arbres", liste(self.arbres.iter().map(|(n, t)| format!("{n},{t:.0}")).collect())),
            (
                "plantes",
                liste(self.plantes.iter().map(|p| format!("{},{},{},{:.0},{}", p.x, p.y, p.espece, p.mure, p.arrosee as u8)).collect()),
            ),
            ("rochers", liste(self.rochers.iter().map(|(n, t)| format!("{n},{t}")).collect())),
            ("plage", format!("{} {}", self.plage.0, self.plage.1)),
            ("carnet", objets(&self.carnet)),
            ("courrier", liste(self.courrier.iter().map(|l| format!("{},{},{}", l.de, l.texte, objet(l.cadeau))).collect())),
            ("divers", format!("{} {} {} {}", self.conseils, self.jour, self.visites, self.bouteille)),
        ];
        lignes.iter().map(|(c, v)| format!("{c}={v}\n")).collect()
    }

    /// Relit une sauvegarde. Ce qui manque ou ne se comprend pas garde sa valeur de départ.
    pub fn lire(texte: &str, ile: &Ile) -> Option<Partie> {
        let mut p = Partie::new(ile);
        let mut connue = false;
        for ligne in texte.lines() {
            let Some((cle, v)) = ligne.split_once('=') else { continue };
            let n = |i: usize| v.split_whitespace().nth(i).and_then(|x| x.parse::<i64>().ok());
            let nombres = |s: &str| -> Vec<f64> { s.split(',').map(|x| x.parse().unwrap_or(0.0)).collect() };
            let objets = || -> BTreeMap<Objet, u16> {
                v.split_whitespace().filter_map(|m| m.split_once(',')).filter_map(|(o, n)| Some((Objet::lire(o)?, n.parse().ok()?))).filter(|(_, n)| *n > 0).collect()
            };
            let places = || -> Vec<Place> {
                v.split_whitespace()
                    .map(nombres)
                    .filter(|q| q.len() == 4 && q[0] >= 0.0 && (q[0] as usize) < crate::meubles::MEUBLES.len())
                    .map(|q| Place { meuble: q[0] as u8, x: q[1] as i32, y: q[2] as i32, miroir: q[3] as u8 & 1 != 0, allume: q[3] as u8 & 2 != 0 })
                    .collect()
            };
            match cle {
                "version" => connue = v == "1",
                "nom" => p.nom = v.chars().take(12).collect(),
                "corps" => {
                    p.corps = Humain {
                        peau: (n(0)? as u8) % PEAUX.len() as u8,
                        coiffure: (n(1)? as u8) % NB_COIFFURES,
                        cheveux: (n(2)? as u8) % CHEVEUX.len() as u8,
                    }
                }
                "habits" => {
                    p.tenue = (n(0)? as u8).min(TENUES.len() as u8 - 1);
                    p.chapeau = (n(1)? as u8).min(CHAPEAUX.len() as u8 - 1);
                    p.tenues = n(2)? as u32 | TENUES_OFFERTES;
                    p.chapeaux = n(3)? as u32 | 1;
                }
                "boutons" => p.boutons = n(0)?.clamp(0, 9_999_999) as u32,
                "sac" => p.sac = objets(),
                "maison" => {
                    p.maison = (n(0)? as u8).min(MAISON.len() as u8 - 1);
                    p.toit = n(1)? as u8 % crate::maisons::TOITS.len() as u8;
                    p.papier = n(2)? as u8 % crate::meubles::NB_PAPIERS as u8;
                    p.parquet = n(3)? as u8 % crate::meubles::NB_PARQUETS as u8;
                }
                "chezmoi" => p.chez_moi = places(),
                "jardin" => p.jardin = places(),
                "amities" => {
                    for (a, m) in p.amities.iter_mut().zip(v.split_whitespace()) {
                        let c: Vec<&str> = m.split(',').collect();
                        if c.len() == 5 {
                            let e = |i: usize| c[i].parse::<i64>().unwrap_or(0);
                            *a = Amitie { points: e(0) as u16, bavarde: e(1), offert: e(2), demande: Objet::lire(c[3]), demande_jour: e(4) };
                        }
                    }
                }
                "arbres" => p.arbres = v.split_whitespace().map(nombres).filter(|q| q.len() == 2).map(|q| (q[0] as u16, q[1])).collect(),
                "plantes" => {
                    p.plantes = v
                        .split_whitespace()
                        .map(nombres)
                        .filter(|q| q.len() == 5 && (0.0..crate::nature::NB_FLEURS as f64).contains(&q[2]))
                        .map(|q| Plante { x: q[0] as i32, y: q[1] as i32, espece: q[2] as u8, mure: q[3], arrosee: q[4] != 0.0 })
                        .collect()
                }
                "rochers" => p.rochers = v.split_whitespace().map(nombres).filter(|q| q.len() == 2).map(|q| (q[0] as u16, q[1] as i64)).collect(),
                "plage" => p.plage = (n(0)?, n(1)? as u32),
                "carnet" => p.carnet = objets(),
                "courrier" => {
                    p.courrier = v
                        .split_whitespace()
                        .filter_map(|m| {
                            let mut c = m.split(',');
                            let de = c.next()?.parse::<u8>().ok().filter(|d| (*d as usize) <= NB_VOISINS)?;
                            Some(Lettre { de, texte: c.next()?.parse().ok()?, cadeau: Objet::lire(c.next()?) })
                        })
                        .collect()
                }
                "divers" => (p.conseils, p.jour, p.visites, p.bouteille) = (n(0)? as u32, n(1)?, n(2)? as u32, n(3)?),
                _ => {}
            }
        }
        connue.then_some(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sauvegarde_aller_retour() {
        let ile = Ile::new();
        let mut p = Partie::new(&ile);
        p.nom = "Loïc = été".into();
        p.corps = Humain { peau: 3, coiffure: 7, cheveux: 9 };
        assert!(p.ajouter(Objet::Poisson(3), 1));
        assert!(!p.ajouter(Objet::Poisson(3), 1));
        p.ajouter(Objet::Tenue(6), 1);
        p.ajouter(Objet::Chapeau(4), 1);
        (p.tenue, p.chapeau) = (6, 4);
        p.amities[2] = Amitie { points: 19, bavarde: 20_800, offert: 20_799, demande: Some(Objet::Fruit(2)), demande_jour: 20_798 };
        p.arbres.insert(12, 1_798_000_000.0);
        p.plantes.push(Plante { x: 300, y: 500, espece: 4, mure: 1_798_000_500.0, arrosee: true });
        p.rochers.insert(1, 20_800);
        p.plage = (20_800, 0b1011);
        p.courrier.push(Lettre { de: 7, texte: 2, cadeau: Some(Objet::Meuble(9)) });
        p.courrier.push(Lettre { de: 1, texte: 0, cadeau: None });
        p.chez_moi.push(Place { meuble: 3, x: 5, y: 4, miroir: true, allume: false });
        (p.conseils, p.jour, p.visites) = (255, 20_800, 9);
        assert_eq!(Partie::lire(&p.ecrire(), &ile), Some(p.clone()));
        assert_eq!((p.amities[2].coeurs(), p.combien(Objet::Poisson(3))), (3, 2));
        assert!(p.retirer(Objet::Poisson(3)) && p.retirer(Objet::Poisson(3)) && !p.retirer(Objet::Poisson(3)));
    }

    #[test]
    fn sauvegarde_abimee() {
        let ile = Ile::new();
        assert_eq!(Partie::lire("", &ile), None);
        assert_eq!(Partie::lire("bonjour", &ile), None);
        // Des valeurs folles ne font rien planter.
        let p = Partie::lire("version=1\nsac=f0,2 zz,9 p99,1 f1\nchezmoi=200,1,1,0 3,2,2,1\nplantes=1,2,99,0,0 5\nmaison=9 90 90 90\nhabits=99 99 0 0\n", &ile).unwrap();
        assert_eq!((p.sac.len(), p.chez_moi.len(), p.plantes.len(), p.maison), (1, 1, 0, 2));
        p.habits();
    }
}
