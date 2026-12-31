//! La vie sur l'île : le joueur, ce qu'il touche, ce qui pousse, ce qui nage et ce qui volette.
//! Rien ici ne connaît le navigateur : le monde raconte ce qui se passe par des `Evenement`.

use std::collections::VecDeque;

use crate::chemin::{chercher, droit, proche};
use crate::ile::{BOITE, COTE, Element, FEU, Ile, MAISONS, MARE, PHARE, ROULOTTE, mat};
use crate::maths::{Hasard, hache};
use crate::meubles::{Genre, MEUBLES, Usage};
use crate::objets::{Coin, Eau, INSECTES, Objet, insecte_au_hasard, poisson_au_hasard};
use crate::partie::{FLORAISON, FRUIT, Partie, Place, Plante};
use crate::persos::Vue;
use crate::pieces::{self, CASE, Piece};
use crate::temps::{Instant, Meteo};
use crate::voisins::{Voisinage, nouveau_voisinage};

/// Vitesse de marche (pixels d'art par seconde).
pub const PAS: f32 = 74.0;
/// Temps pour fermer la vue en passant une porte, puis pour la rouvrir.
const PORTE: f32 = 0.32;
/// Longueur de la ligne de pêche.
const LIGNE: f32 = 62.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lieu {
    Dehors,
    /// 0 : chez le joueur ; 1 à 7 : chez un voisin.
    Chez(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Butin {
    Objet(Objet),
    Boutons(u32),
}

/// Quelque chose est posé par terre, ou y tombe.
#[derive(Clone, Copy, Debug)]
pub struct AuSol {
    pub butin: Butin,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    vx: f32,
    vz: f32,
    pub age: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// La ligne vole vers l'eau.
    Lance,
    Attend,
    /// Le flotteur tremble : pas encore.
    Tremble(u8),
    /// Il plonge : maintenant !
    Plonge,
}

#[derive(Clone, Copy, Debug)]
pub struct Peche {
    pub phase: Phase,
    /// Temps restant dans cette phase, et depuis le début.
    pub t: f32,
    pub age: f32,
    pub flotteur: (f32, f32),
    pub espece: u8,
    /// Le poisson qui s'approche.
    pub ombre: Option<u32>,
}

#[derive(Clone, Copy, Debug)]
pub enum Etat {
    Libre,
    Secoue(f32),
    Filet(f32),
    Peche(Peche),
    /// Montre fièrement sa trouvaille.
    Montre(Objet, f32),
    /// Assis ou couché ; on se relève là d'où l'on vient.
    Assis { haut: i32, retour: (f32, f32) },
    Dort { retour: (f32, f32) },
    Arrose(f32),
    Croque(Objet, f32),
    Salue(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Intention {
    Parler(usize),
    Boutique,
    Secouer(usize),
    Taper(usize),
    Plante(usize),
    Ramasser,
    Laisse(usize),
    Bouteille,
    Attraper(u32),
    Pecher(f32, f32),
    Entrer(usize),
    Phare,
    Courrier,
    Meuble(usize),
    Sortir,
}

pub struct Joueur {
    pub x: f32,
    pub y: f32,
    pub vue: Vue,
    pub gauche: bool,
    /// Distance parcourue : fait bouger les jambes. Négative à l'arrêt.
    pub marche: f32,
    pub etat: Etat,
    pub chemin: VecDeque<(f32, f32)>,
    pub intention: Option<Intention>,
    /// Direction donnée par le doigt ou le clavier.
    pub pousse: (f32, f32),
    dernier_pas: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Bestiole {
    pub id: u32,
    pub espece: u8,
    pub x: f32,
    pub y: f32,
    /// Hauteur au-dessus du sol.
    pub z: f32,
    pub age: f32,
    but: (f32, f32),
    pause: f32,
    /// Arbre où elle se tient.
    pub arbre: Option<usize>,
}

/// L'ombre d'un poisson sous l'eau.
#[derive(Clone, Copy, Debug)]
pub struct Ombre {
    pub id: u32,
    pub espece: u8,
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub taille: i32,
    pub age: f32,
    but: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Grain {
    Feuille(u8),
    Poussiere,
    Goutte,
    Etincelle,
    Coeur,
    Note,
    Eclat(u32),
    Rond,
    /// Là où l'on a demandé d'aller.
    Cible,
}

#[derive(Clone, Copy, Debug)]
pub struct Particule {
    pub genre: Grain,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub age: f32,
    pub vie: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Evenement {
    Pas(u8),
    Secoue,
    Tombe,
    Ramasse(Butin, bool),
    /// Le carnet vient de s'enrichir.
    Prise(Objet, bool),
    Lance,
    Plouf,
    Tremble,
    Plonge,
    Rate,
    Filet,
    Parler(usize),
    Boutique,
    Courrier,
    Bouteille,
    Phare,
    Entre(usize),
    Sorti,
    Assis,
    Dort,
    Croque(Objet),
    Arrose,
    Plante,
    Lampe(bool),
    Musique,
    Toc,
    Salue,
    Coeur(usize),
    /// Un feu d'artifice s'ouvre.
    Boum,
}

pub struct Monde {
    pub ile: Ile,
    pub partie: Partie,
    pub instant: Instant,
    pub meteo: Meteo,
    /// Date en secondes, pour ce qui pousse.
    pub maintenant: f64,
    /// Temps écoulé depuis l'ouverture.
    pub t: f32,
    pub lieu: Lieu,
    pub piece: Option<Piece>,
    pub joueur: Joueur,
    pub voisins: Voisinage,
    pub au_sol: Vec<AuSol>,
    pub bestioles: Vec<Bestiole>,
    pub ombres: Vec<Ombre>,
    pub grains: Vec<Particule>,
    pub traces: VecDeque<(f32, f32, f32)>,
    /// Arbre secoué (rang, temps restant).
    pub secousse: Option<(usize, f32)>,
    pub evenements: Vec<Evenement>,
    /// Porte que l'on passe : où l'on va, et le temps écoulé.
    pub passage: Option<(Option<usize>, f32)>,
    /// On est en train de décorer : le reste attend.
    pub decore: bool,
    pub hasard: Hasard,
    suivant: u32,
    prochaine_bete: f32,
    prochain_feu: f32,
    dehors: (f32, f32),
}

fn rect(m: &Place) -> (f32, f32, f32, f32) {
    let g = &MEUBLES[m.meuble as usize];
    ((m.x * CASE) as f32, (m.y * CASE) as f32, (g.l * CASE) as f32, (g.h * CASE) as f32)
}

impl Monde {
    pub fn new(ile: Ile, partie: Partie, instant: Instant, maintenant: f64, graine: u64) -> Monde {
        let depart = (MAISONS[0].x as f32, MAISONS[0].y as f32 + 14.0);
        let mut m = Monde {
            voisins: nouveau_voisinage(),
            ile,
            partie,
            meteo: instant.meteo(),
            instant,
            maintenant,
            t: 0.0,
            lieu: Lieu::Dehors,
            piece: None,
            joueur: Joueur {
                x: depart.0,
                y: depart.1,
                vue: Vue::Face,
                gauche: false,
                marche: -1.0,
                etat: Etat::Libre,
                chemin: VecDeque::new(),
                intention: None,
                pousse: (0.0, 0.0),
                dernier_pas: 0.0,
            },
            au_sol: Vec::new(),
            bestioles: Vec::new(),
            ombres: Vec::new(),
            grains: Vec::new(),
            traces: VecDeque::new(),
            secousse: None,
            evenements: Vec::new(),
            passage: None,
            decore: false,
            hasard: Hasard::new(graine),
            suivant: 1,
            prochaine_bete: 0.0,
            prochain_feu: 2.0,
            dehors: depart,
        };
        m.degager();
        m.nouveau_jour();
        m.placer_voisins();
        for _ in 0..5 {
            m.faire_naitre();
        }
        m
    }

    // ---------- Terrain ----------

    /// Reporte les meubles du jardin sur la carte des passages.
    pub fn degager(&mut self) {
        let poses: Vec<_> = self
            .partie
            .jardin
            .iter()
            .filter(|p| MEUBLES[p.meuble as usize].genre == Genre::Sol)
            .map(|p| {
                let (x, y, l, h) = rect(p);
                (x as i32 + 1, y as i32 + 3, l as i32 - 2, h as i32 - 3)
            })
            .collect();
        self.ile.encombrer(&poses);
    }

    pub fn libre(&self, x: f32, y: f32) -> bool {
        match &self.piece {
            Some(p) => p.libre(x, y),
            None => self.ile.libre(x, y),
        }
    }

    pub fn taille(&self) -> (i32, i32) {
        self.piece.as_ref().map_or((COTE, COTE), |p| p.taille())
    }

    pub fn places(&self) -> &Vec<Place> {
        match (&self.piece, self.lieu) {
            (Some(p), Lieu::Chez(_)) => &p.places,
            _ => &self.partie.jardin,
        }
    }

    pub fn zone(x: f32, y: f32, ile: &Ile) -> Eau {
        if ile.matiere(x as i32, y as i32) == mat::MER {
            Eau::Mer
        } else if ((x - MARE.0) / (MARE.2 + 14.0)).hypot((y - MARE.1) / (MARE.3 + 14.0)) < 1.0 {
            Eau::Mare
        } else {
            Eau::Riviere
        }
    }

    // ---------- Le jour qui passe ----------

    /// À appeler quand l'heure change.
    pub fn regler_heure(&mut self, instant: Instant, maintenant: f64) {
        let jour = self.instant.jour;
        self.instant = instant;
        self.meteo = instant.meteo();
        self.maintenant = maintenant;
        if instant.jour != jour || self.partie.jour != instant.jour {
            self.nouveau_jour();
        }
    }

    fn nouveau_jour(&mut self) {
        let jour = self.instant.jour;
        if self.partie.jour == jour {
            return;
        }
        self.partie.jour = jour;
        self.partie.visites += 1;
        // Les fleurs sauvages repoussent, une sur deux.
        let mut h = Hasard::new(hache(jour as u64, 5));
        for f in self.ile.fleurs.clone() {
            let prise = self.partie.plantes.iter().any(|p| (p.x - f.0).abs() < 10 && (p.y - f.1).abs() < 8);
            if !prise && self.partie.plantes.len() < 140 && h.chance(0.5) && self.au_jardin(f.0, f.1).is_none() {
                self.partie.plantes.push(Plante { x: f.0, y: f.1, espece: f.2, mure: 0.0, arrosee: false });
            }
        }
    }

    /// Une marée dure six heures ; chacune laisse de nouveaux coquillages.
    fn maree(&self) -> i64 {
        self.instant.jour * 4 + (self.instant.heure / 6.0) as i64
    }

    /// Ce que la mer a déposé : place et coquillage, sans ce qui est déjà ramassé.
    pub fn laisses(&self) -> Vec<(usize, i32, i32, u8)> {
        let m = self.maree();
        let pris = if self.partie.plage.0 == m { self.partie.plage.1 } else { 0 };
        let mut h = Hasard::new(hache(m as u64, 9));
        (0..12)
            .map(|n| {
                let (x, y) = *h.choix(&self.ile.laisses);
                (n, x, y, h.poids(&[10.0, 7.0, 3.0, 2.2, 2.6, 4.5]) as u8)
            })
            .filter(|l| pris & 1 << l.0 == 0)
            .collect()
    }

    pub fn bouteille(&self) -> Option<(i32, i32)> {
        let jour = self.instant.jour;
        (self.partie.bouteille != jour).then(|| *Hasard::new(hache(jour as u64, 13)).choix(&self.ile.laisses))
    }

    pub fn arrosable(&self, p: &Plante) -> bool {
        !p.arrosee && p.age(self.maintenant) < 2
    }

    fn au_jardin(&self, x: i32, y: i32) -> Option<usize> {
        self.partie.jardin.iter().position(|p| {
            let (a, b, l, h) = rect(p);
            (a..a + l).contains(&(x as f32)) && (b..b + h).contains(&(y as f32))
        })
    }

    // ---------- Commandes du joueur ----------

    /// Le doigt ou le clavier poussent le personnage dans une direction (longueur 0 à 1).
    pub fn pousser(&mut self, dx: f32, dy: f32) {
        if (dx, dy) != (0.0, 0.0) {
            self.se_lever();
            if self.passage.is_some() || !matches!(self.joueur.etat, Etat::Libre) {
                return;
            }
            self.joueur.chemin.clear();
            self.joueur.intention = None;
        }
        self.joueur.pousse = (dx, dy);
    }

    pub fn occupe(&self) -> bool {
        self.passage.is_some() || !matches!(self.joueur.etat, Etat::Libre | Etat::Assis { .. } | Etat::Dort { .. } | Etat::Salue(_))
    }

    /// Se relève s'il est assis. Vrai s'il l'était.
    pub fn se_lever(&mut self) -> bool {
        match self.joueur.etat {
            Etat::Assis { retour, .. } | Etat::Dort { retour } => {
                (self.joueur.x, self.joueur.y) = retour;
                self.joueur.etat = Etat::Libre;
                true
            }
            Etat::Salue(_) => {
                self.joueur.etat = Etat::Libre;
                false
            }
            _ => false,
        }
    }

    /// Le joueur touche le monde en (x, y).
    pub fn toucher(&mut self, x: f32, y: f32) {
        if let Etat::Peche(p) = self.joueur.etat {
            return self.tirer(p);
        }
        if self.occupe() {
            return;
        }
        let assis = self.se_lever();
        let vise = self.viser(x, y);
        if assis && vise.is_none() && (x - self.joueur.x).hypot(y - self.joueur.y) < 30.0 {
            return;
        }
        if vise.is_none() && (x - self.joueur.x).abs() < 10.0 && (-34.0..5.0).contains(&(y - self.joueur.y)) {
            self.joueur.etat = Etat::Salue(1.3);
            (self.joueur.vue, self.joueur.gauche) = (Vue::Face, false);
            self.joueur.chemin.clear();
            self.evenements.push(Evenement::Salue);
            self.voisins.repondre(self.joueur.x, self.joueur.y);
            return;
        }
        match vise {
            Some(i) => self.vouloir(i),
            None => {
                self.joueur.intention = None;
                if self.aller(x, y, 60.0) {
                    if let Some(but) = self.joueur.chemin.back().copied() {
                        self.semer(Grain::Cible, but.0, but.1, 0.0, 0.0, 0.5);
                    }
                }
            }
        }
    }

    /// Se met en route vers un point, ou au plus près.
    fn aller(&mut self, x: f32, y: f32, rayon: f32) -> bool {
        let libre = |a: f32, b: f32| self.libre(a, b);
        let Some(but) = proche((x, y), rayon, &libre) else { return false };
        let chemin = chercher((self.joueur.x, self.joueur.y), but, self.taille(), &libre);
        self.joueur.chemin = chemin.into();
        self.joueur.pousse = (0.0, 0.0);
        true
    }

    /// Ce qui se trouve sous le doigt.
    pub fn viser(&self, x: f32, y: f32) -> Option<Intention> {
        let boite = |cx: f32, cy: f32, l: f32, haut: f32, bas: f32| (x - cx).abs() < l && y > cy - haut && y < cy + bas;
        if let Lieu::Chez(_) = self.lieu {
            let piece = self.piece.as_ref()?;
            if y > (piece.h * CASE - 1) as f32 {
                return Some(Intention::Sortir);
            }
            if let Some(v) = self.voisins.touche(x, y, self.lieu) {
                return Some(Intention::Parler(v));
            }
            return self.meuble_sous(x, y).map(Intention::Meuble);
        }
        let bete = self.bestioles.iter().filter(|b| (b.x - x).hypot(b.y - b.z - y) < 15.0).min_by(|a, b| (a.x - x).hypot(a.y - a.z - y).total_cmp(&(b.x - x).hypot(b.y - b.z - y)));
        if let Some(b) = bete {
            return Some(Intention::Attraper(b.id));
        }
        if self.au_sol.iter().any(|o| (o.x - x).hypot(o.y - 3.0 - y) < 11.0) {
            return Some(Intention::Ramasser);
        }
        if let Some((bx, by)) = self.bouteille() {
            if boite(bx as f32, by as f32, 11.0, 15.0, 6.0) {
                return Some(Intention::Bouteille);
            }
        }
        if let Some(l) = self.laisses().iter().find(|l| boite(l.1 as f32, l.2 as f32, 10.0, 14.0, 6.0)) {
            return Some(Intention::Laisse(l.0));
        }
        // Parmi ce qui se dresse, c'est le plus en avant qui prend.
        let mut vus: Vec<(f32, Intention)> = Vec::new();
        if let Some(v) = self.voisins.touche(x, y, self.lieu) {
            vus.push((self.voisins.gens[v].y + 1.0, Intention::Parler(v)));
        }
        for (n, a) in self.ile.arbres.iter().enumerate() {
            let (ax, ay) = (a.x as f32, a.y as f32);
            if boite(ax, ay, 7.0, 26.0, 5.0) || ((x - ax) / 20.0).hypot((y - ay + 36.0) / 21.0) < 1.0 {
                vus.push((ay, Intention::Secouer(n)));
            }
        }
        for (n, d) in self.ile.decors.iter().enumerate() {
            if d.quoi == Element::Rocher && boite(d.x as f32, d.y as f32, 13.0, 20.0, 5.0) {
                vus.push((d.y as f32, Intention::Taper(n)));
            }
        }
        for (n, p) in self.partie.plantes.iter().enumerate() {
            if boite(p.x as f32, p.y as f32, 8.0, 17.0, 4.0) {
                vus.push((p.y as f32, Intention::Plante(n)));
            }
        }
        for (n, m) in MAISONS.iter().enumerate() {
            let (l, h) = if n == PHARE { (19.0, 118.0) } else { (31.0, 68.0) };
            if boite(m.x as f32, m.y as f32, l, h, 4.0) {
                vus.push((m.y as f32, match n {
                    ROULOTTE => Intention::Boutique,
                    PHARE => Intention::Phare,
                    _ => Intention::Entrer(n),
                }));
            }
        }
        if boite(BOITE.0 as f32, BOITE.1 as f32, 9.0, 26.0, 5.0) {
            vus.push((BOITE.1 as f32, Intention::Courrier));
        }
        if let Some(n) = self.meuble_sous(x, y) {
            let (_, b, _, h) = rect(&self.partie.jardin[n]);
            vus.push((b + h, Intention::Meuble(n)));
        }
        if let Some(v) = vus.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)) {
            return Some(v.1);
        }
        self.ile.est_eau(x as i32, y as i32).then_some(Intention::Pecher(x, y))
    }

    /// Meuble utilisable sous le doigt.
    fn meuble_sous(&self, x: f32, y: f32) -> Option<usize> {
        self.places()
            .iter()
            .enumerate()
            .filter(|(_, p)| MEUBLES[p.meuble as usize].usage != Usage::Rien)
            .filter(|(_, p)| {
                let (a, b, l, h) = rect(p);
                x > a - 1.0 && x < a + l + 1.0 && y > b - 14.0 && y < b + h + 1.0
            })
            .max_by_key(|(_, p)| p.y)
            .map(|(i, _)| i)
    }

    fn vouloir(&mut self, i: Intention) {
        let ok = match i {
            Intention::Parler(v) => {
                let (x, y) = (self.voisins.gens[v].x, self.voisins.gens[v].y);
                self.voisins.attendre(v);
                if self.joueur_pres(x, y, 24.0) {
                    self.joueur.chemin.clear();
                    true
                } else {
                    let cote = if self.joueur.x < x { -22.0 } else { 22.0 };
                    self.aller(x + cote, y + 1.0, 32.0)
                }
            }
            Intention::Boutique => self.aller(MAISONS[ROULOTTE].x as f32, MAISONS[ROULOTTE].y as f32 + 7.0, 20.0),
            Intention::Phare => self.aller(MAISONS[PHARE].x as f32, MAISONS[PHARE].y as f32 + 7.0, 20.0),
            Intention::Entrer(n) => self.aller(MAISONS[n].x as f32, MAISONS[n].y as f32 + 4.0, 20.0),
            Intention::Secouer(n) => {
                let a = self.ile.arbres[n];
                let cote = if self.joueur.x < a.x as f32 { -11.0 } else { 11.0 };
                self.aller(a.x as f32 + cote, a.y as f32 + 3.0, 26.0)
            }
            Intention::Taper(n) => {
                let d = self.ile.decors[n];
                let cote = if self.joueur.x < d.x as f32 { -15.0 } else { 15.0 };
                self.aller(d.x as f32 + cote, d.y as f32, 26.0)
            }
            Intention::Plante(n) => {
                let p = self.partie.plantes[n];
                let cote = if self.joueur.x < p.x as f32 { -9.0 } else { 9.0 };
                self.aller(p.x as f32 + cote, p.y as f32 + 1.0, 24.0)
            }
            Intention::Ramasser => {
                let j = (self.joueur.x, self.joueur.y);
                let o = self.au_sol.iter().min_by(|a, b| (a.x - j.0).hypot(a.y - j.1).total_cmp(&(b.x - j.0).hypot(b.y - j.1)));
                let Some((x, y)) = o.map(|o| (o.x, o.y)) else { return };
                self.aller(x, y, 24.0)
            }
            Intention::Laisse(n) => {
                let Some(l) = self.laisses().into_iter().find(|l| l.0 == n) else { return };
                self.aller(l.1 as f32, l.2 as f32 + 2.0, 24.0)
            }
            Intention::Bouteille => {
                let Some((x, y)) = self.bouteille() else { return };
                self.aller(x as f32, y as f32 + 3.0, 24.0)
            }
            Intention::Courrier => self.aller(BOITE.0 as f32, BOITE.1 as f32 + 8.0, 20.0),
            Intention::Attraper(id) => {
                let Some(b) = self.bestioles.iter().find(|b| b.id == id).copied() else { return };
                self.aller(b.x, b.y + 4.0, 40.0)
            }
            Intention::Pecher(x, y) => self.aller_au_bord(x, y),
            Intention::Meuble(n) => {
                let Some(p) = self.places().get(n).copied() else { return };
                let (a, b, l, h) = rect(&p);
                let mur = MEUBLES[p.meuble as usize].genre == Genre::Mur;
                self.aller(a + l / 2.0, if mur { 10.0 } else { b + h + 5.0 }, 40.0)
            }
            Intention::Sortir => {
                let e = self.piece.as_ref().map_or((0.0, 0.0), Piece::entree);
                self.aller(e.0, e.1 + 10.0, 10.0)
            }
        };
        self.joueur.intention = ok.then_some(i);
    }

    fn joueur_pres(&self, x: f32, y: f32, d: f32) -> bool {
        (self.joueur.x - x).hypot(self.joueur.y - y) < d
    }

    /// Cherche d'où lancer la ligne pour atteindre (x, y).
    fn aller_au_bord(&mut self, x: f32, y: f32) -> bool {
        if self.joueur_pres(x, y, LIGNE) {
            self.joueur.chemin.clear();
            return true;
        }
        let libre = |a: f32, b: f32| self.libre(a, b);
        // La rive la plus proche du doigt, mais du bon côté : celui que l'on peut atteindre.
        let depart = (self.joueur.x, self.joueur.y);
        let mut essais: Vec<(f32, (f32, f32))> = Vec::new();
        for n in 0..28 {
            let a = n as f32 * std::f32::consts::TAU / 28.0;
            for d in 2..26 {
                let q = (x + a.cos() * d as f32 * 6.0, y + a.sin() * d as f32 * 6.0);
                if libre(q.0, q.1) {
                    essais.push((d as f32 * 6.0 + (q.0 - depart.0).hypot(q.1 - depart.1) * 0.4, q));
                    break;
                }
            }
        }
        essais.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, q) in essais.into_iter().take(3) {
            let chemin = chercher(depart, q, self.taille(), &libre);
            if chemin.last().is_some_and(|f| (f.0 - q.0).hypot(f.1 - q.1) < 8.0) {
                self.joueur.chemin = chemin.into();
                self.joueur.pousse = (0.0, 0.0);
                return true;
            }
        }
        false
    }

    /// Le bouton d'action du clavier : ce qui est tout près, devant soi.
    pub fn agir(&mut self) {
        if let Etat::Peche(p) = self.joueur.etat {
            return self.tirer(p);
        }
        if self.occupe() || self.se_lever() {
            return;
        }
        let (dx, dy) = self.devant();
        let (x, y) = (self.joueur.x, self.joueur.y);
        for d in [10.0, 18.0, 28.0, 40.0] {
            for (a, b) in [(0.0, 0.0), (0.0, -8.0), (dy * 9.0, dx * 9.0), (-dy * 9.0, -dx * 9.0)] {
                if let Some(i) = self.viser(x + dx * d + a, y + dy * d + b - 2.0) {
                    return self.vouloir(i);
                }
            }
        }
        self.joueur.etat = Etat::Salue(1.3);
        (self.joueur.vue, self.joueur.gauche) = (Vue::Face, false);
        self.evenements.push(Evenement::Salue);
        self.voisins.repondre(x, y);
    }

    fn devant(&self) -> (f32, f32) {
        match (self.joueur.vue, self.joueur.gauche) {
            (Vue::Face, _) => (0.0, 1.0),
            (Vue::Dos, _) => (0.0, -1.0),
            (Vue::Cote, false) => (1.0, 0.0),
            (Vue::Cote, true) => (-1.0, 0.0),
        }
    }

    /// On se parle face à face, sans se marcher sur les pieds.
    fn garder_distance(&mut self, dt: f32) {
        let Some(v) = self.voisins.parle else { return };
        let g = &self.voisins.gens[v];
        let (dx, dy) = (self.joueur.x - g.x, self.joueur.y - g.y);
        if dx.abs() < 21.0 && dy.abs() < 12.0 && !g.dort {
            let x = self.joueur.x + if dx < 0.0 { -dt } else { dt } * 40.0;
            if self.libre(x, self.joueur.y) {
                self.joueur.x = x;
            }
        }
    }

    pub fn regarder(&mut self, x: f32, y: f32) {
        (self.joueur.vue, self.joueur.gauche) = orienter(x - self.joueur.x, y - self.joueur.y);
    }

    // ---------- Actions, une fois sur place ----------

    fn accomplir(&mut self, i: Intention) {
        match i {
            Intention::Parler(v) => {
                let (x, y) = (self.voisins.gens[v].x, self.voisins.gens[v].y);
                if self.joueur_pres(x, y, 34.0) {
                    self.regarder(x, y);
                    self.voisins.ecouter(v, self.joueur.x, self.joueur.y);
                    self.evenements.push(Evenement::Parler(v));
                } else if self.joueur_pres(x, y, 120.0) {
                    self.vouloir(i);
                }
            }
            Intention::Boutique => {
                self.joueur.vue = Vue::Dos;
                self.evenements.push(Evenement::Boutique);
            }
            Intention::Phare => {
                self.joueur.vue = Vue::Dos;
                self.evenements.push(Evenement::Phare);
            }
            Intention::Entrer(n) => {
                if self.joueur_pres(MAISONS[n].x as f32, MAISONS[n].y as f32 + 4.0, 24.0) {
                    self.passer(Some(n));
                }
            }
            Intention::Sortir => self.passer(None),
            Intention::Secouer(n) => self.secouer(n),
            Intention::Taper(n) => self.taper(n),
            Intention::Plante(n) => self.toucher_plante(n),
            Intention::Ramasser => {}
            Intention::Laisse(n) => {
                let Some(l) = self.laisses().into_iter().find(|l| l.0 == n && self.joueur_pres(l.1 as f32, l.2 as f32, 26.0)) else { return };
                let m = self.maree();
                if self.partie.plage.0 != m {
                    self.partie.plage = (m, 0);
                }
                self.partie.plage.1 |= 1 << n;
                self.recevoir(Objet::Coquillage(l.3));
            }
            Intention::Bouteille => {
                if self.bouteille().is_some_and(|b| self.joueur_pres(b.0 as f32, b.1 as f32, 28.0)) {
                    self.partie.bouteille = self.instant.jour;
                    self.evenements.push(Evenement::Bouteille);
                }
            }
            Intention::Courrier => {
                self.joueur.vue = Vue::Dos;
                self.evenements.push(Evenement::Courrier);
            }
            Intention::Attraper(id) => {
                let Some(b) = self.bestioles.iter().find(|b| b.id == id).copied() else { return };
                if self.joueur_pres(b.x, b.y, 24.0) {
                    self.regarder(b.x, b.y);
                    self.joueur.etat = Etat::Filet(0.0);
                    self.joueur.intention = Some(i);
                    self.evenements.push(Evenement::Filet);
                } else {
                    self.vouloir(i);
                }
            }
            Intention::Pecher(x, y) => self.lancer(x, y),
            Intention::Meuble(n) => self.utiliser(n),
        }
    }

    /// Reçoit un objet trouvé : une nouveauté mérite qu'on la montre.
    fn recevoir(&mut self, o: Objet) {
        let neuf = self.partie.ajouter(o, 1);
        if neuf {
            self.montrer(o);
            self.evenements.push(Evenement::Prise(o, true));
        } else {
            self.evenements.push(Evenement::Ramasse(Butin::Objet(o), false));
        }
    }

    fn montrer(&mut self, o: Objet) {
        self.joueur.etat = Etat::Montre(o, 2.0);
        (self.joueur.vue, self.joueur.gauche) = (Vue::Face, false);
        for n in 0..10 {
            let a = n as f32 * std::f32::consts::TAU / 10.0;
            self.semer(Grain::Etincelle, self.joueur.x + a.cos() * 9.0, self.joueur.y - 42.0 + a.sin() * 9.0, a.cos() * 16.0, a.sin() * 16.0, 0.8);
        }
    }

    pub fn semer(&mut self, genre: Grain, x: f32, y: f32, vx: f32, vy: f32, vie: f32) {
        if self.grains.len() < 420 {
            self.grains.push(Particule { genre, x, y, vx, vy, age: 0.0, vie });
        }
    }

    fn secouer(&mut self, n: usize) {
        let a = self.ile.arbres[n];
        if !self.joueur_pres(a.x as f32, a.y as f32, 34.0) {
            return;
        }
        self.regarder(a.x as f32, self.joueur.y);
        self.joueur.etat = Etat::Secoue(0.0);
        self.secousse = Some((n, 0.7));
        self.evenements.push(Evenement::Secoue);
        let teinte = a.essence as u8;
        for _ in 0..9 {
            let (x, y) = (a.x as f32 + self.hasard.entre(-20.0, 20.0), a.y as f32 - self.hasard.entre(24.0, 52.0));
            let vx = self.hasard.entre(-7.0, 7.0);
            self.semer(Grain::Feuille(teinte), x, y, vx, 13.0, 2.2);
        }
        if self.partie.fruits(n, self.maintenant) {
            self.partie.arbres.insert(n as u16, self.maintenant + FRUIT);
            for (k, (dx, dy)) in [(-12.0, -34.0), (10.0, -36.0), (-1.0, -28.0)].into_iter().enumerate() {
                let y = a.y as f32 + 5.0 + k as f32 * 2.0;
                let vx = self.hasard.entre(-9.0, 9.0) + dx * 0.4;
                self.au_sol.push(AuSol { butin: Butin::Objet(Objet::Fruit(a.essence as u8)), x: a.x as f32 + dx, y, z: -dy, vx, vz: 0.0, age: 0.0 });
            }
        } else if self.hasard.chance(0.10) {
            let v = 5 + self.hasard.entier(4) as u32 * 5;
            self.au_sol.push(AuSol { butin: Butin::Boutons(v), x: a.x as f32 + 4.0, y: a.y as f32 + 7.0, z: 34.0, vx: 6.0, vz: 0.0, age: 0.0 });
        }
        // Une petite bête accrochée au tronc s'envole un peu plus loin.
        for b in &mut self.bestioles {
            if b.arbre == Some(n) {
                b.arbre = None;
                b.but = (b.x + 30.0, b.y + 12.0);
            }
        }
    }

    fn taper(&mut self, n: usize) {
        let d = self.ile.decors[n];
        if !self.joueur_pres(d.x as f32, d.y as f32, 34.0) {
            return;
        }
        self.regarder(d.x as f32, d.y as f32);
        self.joueur.etat = Etat::Secoue(0.0);
        self.evenements.push(Evenement::Toc);
        for _ in 0..5 {
            let (vx, vy) = (self.hasard.entre(-14.0, 14.0), self.hasard.entre(-16.0, -4.0));
            self.semer(Grain::Poussiere, d.x as f32, d.y as f32 - 12.0, vx, vy, 0.6);
        }
        let jour = self.instant.jour;
        if self.partie.rochers.get(&(n as u16)) == Some(&jour) {
            return;
        }
        self.partie.rochers.insert(n as u16, jour);
        for k in 0..4 {
            let v = 5 + self.hasard.entier(3) as u32 * 5;
            let vx = (k as f32 - 1.5) * 16.0;
            self.au_sol.push(AuSol { butin: Butin::Boutons(v), x: d.x as f32, y: d.y as f32 + 6.0 + (k % 2) as f32 * 4.0, z: 14.0, vx, vz: 52.0, age: 0.0 });
        }
    }

    fn toucher_plante(&mut self, n: usize) {
        let Some(p) = self.partie.plantes.get(n).copied() else { return };
        if !self.joueur_pres(p.x as f32, p.y as f32, 30.0) {
            return;
        }
        self.regarder(p.x as f32, p.y as f32);
        if p.age(self.maintenant) == 2 {
            self.partie.plantes.remove(n);
            self.recevoir(Objet::Fleur(p.espece));
            return;
        }
        self.joueur.etat = Etat::Arrose(0.0);
        self.evenements.push(Evenement::Arrose);
        if self.arrosable(&p) {
            let reste = p.mure - self.maintenant;
            let q = &mut self.partie.plantes[n];
            q.mure = self.maintenant + reste * 0.5;
            q.arrosee = true;
        }
    }

    /// Plante une graine ou une fleur, là, devant soi. Faux si le sol ne veut pas.
    pub fn planter(&mut self, o: Objet) -> bool {
        let (espece, mure) = match o {
            Objet::Graine(n) => (n, self.maintenant + FLORAISON),
            Objet::Fleur(n) => (n, 0.0),
            _ => return false,
        };
        if self.lieu != Lieu::Dehors {
            return false;
        }
        self.se_lever();
        let (jx, jy) = (self.joueur.x as i32, self.joueur.y as i32);
        let (dx, dy) = self.devant();
        let mut places: Vec<(i32, i32)> = vec![(jx + (dx * 14.0) as i32, jy + (dy * 11.0) as i32), (jx - 14, jy), (jx + 14, jy), (jx, jy + 12), (jx, jy - 9), (jx - 13, jy + 11), (jx + 13, jy + 11)];
        places.retain(|(x, y)| {
            self.ile.est_herbe(*x, *y)
                && self.ile.est_herbe(x - 4, *y)
                && self.ile.est_herbe(x + 4, *y)
                && self.ile.libre(*x as f32, *y as f32)
                && self.partie.plantes.iter().all(|p| (p.x - x).abs() > 9 || (p.y - y).abs() > 7)
                && self.au_jardin(*x, *y).is_none()
        });
        let Some((x, y)) = places.first().copied() else { return false };
        if self.partie.plantes.len() >= 200 || !self.partie.retirer(o) {
            return false;
        }
        self.partie.plantes.push(Plante { x, y, espece, mure, arrosee: false });
        self.regarder(x as f32, y as f32);
        for _ in 0..5 {
            let vx = self.hasard.entre(-10.0, 10.0);
            self.semer(Grain::Poussiere, x as f32, y as f32, vx, -8.0, 0.5);
        }
        self.evenements.push(Evenement::Plante);
        true
    }

    pub fn croquer(&mut self, o: Objet) {
        if self.occupe() || !self.partie.retirer(o) {
            return;
        }
        self.se_lever();
        self.joueur.etat = Etat::Croque(o, 0.0);
        (self.joueur.vue, self.joueur.gauche) = (Vue::Face, false);
        self.joueur.chemin.clear();
        self.evenements.push(Evenement::Croque(o));
    }

    // ---------- Pêche ----------

    fn lancer(&mut self, x: f32, y: f32) {
        let (jx, jy) = (self.joueur.x, self.joueur.y);
        // Le flotteur tombe là où l'on a touché, ou au plus loin de la ligne dans cette direction.
        let d = (x - jx).hypot(y - jy).max(1.0);
        let portee = d.min(LIGNE);
        let mut flotteur = None;
        for k in 0..12 {
            let l = portee - k as f32 * 4.0;
            let q = (jx + (x - jx) / d * l, jy + (y - jy) / d * l);
            if l > 8.0 && self.ile.est_eau(q.0 as i32, q.1 as i32) && self.ile.est_eau(q.0 as i32, q.1 as i32 - 3) {
                flotteur = Some(q);
                break;
            }
        }
        let Some(flotteur) = flotteur else { return };
        self.regarder(x, y);
        // Une ombre toute proche mordra ; sinon, quelqu'un viendra bien.
        let ombre = self.ombres.iter().filter(|o| (o.x - flotteur.0).hypot(o.y - flotteur.1) < 58.0).min_by(|a, b| {
            (a.x - flotteur.0).hypot(a.y - flotteur.1).total_cmp(&(b.x - flotteur.0).hypot(b.y - flotteur.1))
        });
        let (espece, id) = match ombre {
            Some(o) => (o.espece, Some(o.id)),
            None => (poisson_au_hasard(Monde::zone(flotteur.0, flotteur.1, &self.ile), &self.instant, &mut self.hasard), None),
        };
        self.joueur.etat = Etat::Peche(Peche { phase: Phase::Lance, t: 0.45, age: 0.0, flotteur, espece, ombre: id });
        self.evenements.push(Evenement::Lance);
    }

    fn pecher(&mut self, mut p: Peche, dt: f32) {
        p.t -= dt;
        p.age += dt;
        if p.t <= 0.0 {
            match p.phase {
                Phase::Lance => {
                    p.phase = Phase::Attend;
                    p.t = self.hasard.entre(1.6, 4.2);
                    if p.ombre.is_none() {
                        // Une ombre arrive du large, sans se presser.
                        let a = self.hasard.entre(0.0, std::f32::consts::TAU);
                        for k in 0..12 {
                            let b = a + k as f32 * 0.52;
                            let q = (p.flotteur.0 + b.cos() * 34.0, p.flotteur.1 + b.sin() * 30.0);
                            if self.ile.est_eau(q.0 as i32, q.1 as i32) {
                                p.ombre = Some(self.nouvelle_ombre(p.espece, q.0, q.1));
                                break;
                            }
                        }
                    }
                    self.ronds(p.flotteur, 2);
                    self.evenements.push(Evenement::Plouf);
                }
                Phase::Attend => {
                    p.phase = Phase::Tremble(self.hasard.entier(3) as u8);
                    p.t = self.hasard.entre(0.5, 1.0);
                    self.ronds(p.flotteur, 1);
                    self.evenements.push(Evenement::Tremble);
                }
                Phase::Tremble(0) => {
                    p.phase = Phase::Plonge;
                    p.t = 1.7;
                    self.ronds(p.flotteur, 3);
                    self.evenements.push(Evenement::Plonge);
                }
                Phase::Tremble(n) => {
                    p.phase = Phase::Tremble(n - 1);
                    p.t = self.hasard.entre(0.6, 1.2);
                    self.ronds(p.flotteur, 1);
                    self.evenements.push(Evenement::Tremble);
                }
                Phase::Plonge => {
                    // Il est reparti. La ligne reste à l'eau : un autre viendra.
                    self.evenements.push(Evenement::Rate);
                    self.ombres.retain(|o| Some(o.id) != p.ombre);
                    p.phase = Phase::Attend;
                    p.t = self.hasard.entre(1.8, 3.6);
                    p.espece = poisson_au_hasard(Monde::zone(p.flotteur.0, p.flotteur.1, &self.ile), &self.instant, &mut self.hasard);
                    p.ombre = Some(self.nouvelle_ombre(p.espece, p.flotteur.0 + 20.0, p.flotteur.1 + 14.0));
                }
            }
        }
        // Le poisson nage vers le flotteur.
        if let Some(o) = p.ombre.and_then(|id| self.ombres.iter_mut().find(|o| o.id == id)) {
            let (dx, dy) = (p.flotteur.0 - o.x, p.flotteur.1 + 3.0 - o.y);
            let d = dx.hypot(dy);
            o.age = o.age.min(20.0);
            if d > 7.0 {
                o.angle = dy.atan2(dx);
                let v = (d / p.t.max(0.3)).clamp(6.0, 30.0) * dt;
                (o.x, o.y) = (o.x + dx / d * v, o.y + dy / d * v);
            }
        }
        self.joueur.etat = Etat::Peche(p);
    }

    /// Le joueur touche l'écran pendant qu'il pêche.
    fn tirer(&mut self, p: Peche) {
        match p.phase {
            Phase::Plonge => {
                self.ombres.retain(|o| Some(o.id) != p.ombre);
                for _ in 0..12 {
                    let (vx, vy) = (self.hasard.entre(-26.0, 26.0), self.hasard.entre(-52.0, -20.0));
                    self.semer(Grain::Goutte, p.flotteur.0, p.flotteur.1, vx, vy, 0.8);
                }
                self.ronds(p.flotteur, 3);
                let o = Objet::Poisson(p.espece);
                let neuf = self.partie.ajouter(o, 1);
                self.montrer(o);
                self.evenements.push(Evenement::Prise(o, neuf));
            }
            // Trop tôt, mais le poisson pardonne : il hésite encore un peu.
            Phase::Tremble(_) | Phase::Lance => {}
            Phase::Attend => {
                self.joueur.etat = Etat::Libre;
                self.evenements.push(Evenement::Plouf);
            }
        }
    }

    pub fn ronds(&mut self, (x, y): (f32, f32), n: usize) {
        for k in 0..n {
            self.grains.push(Particule { genre: Grain::Rond, x, y: y + 2.0, vx: 0.0, vy: 0.0, age: -0.16 * k as f32, vie: 0.9 });
        }
    }

    fn nouvelle_ombre(&mut self, espece: u8, x: f32, y: f32) -> u32 {
        let id = self.suivant;
        self.suivant += 1;
        let taille = crate::objets::POISSONS[espece as usize].1;
        let angle = self.hasard.entre(0.0, 6.2);
        self.ombres.push(Ombre { id, espece, x, y, angle, taille, age: 0.0, but: angle });
        id
    }

    // ---------- Meubles et maisons ----------

    fn utiliser(&mut self, n: usize) {
        let Some(p) = self.places().get(n).copied() else { return };
        let m = &MEUBLES[p.meuble as usize];
        let (a, b, l, h) = rect(&p);
        let retour = (self.joueur.x, self.joueur.y);
        if (retour.0 - a - l / 2.0).hypot(retour.1 - b - h / 2.0) > l.max(h) / 2.0 + 44.0 {
            return;
        }
        match m.usage {
            Usage::Assise(haut) => {
                // Sur un siège large, on s'assied du côté où l'on arrive.
                let x = if m.l > 1 { (retour.0).clamp(a + 9.0, a + l - 9.0) } else { a + l / 2.0 };
                (self.joueur.x, self.joueur.y) = (x, b + h);
                (self.joueur.vue, self.joueur.gauche) = (Vue::Face, false);
                self.joueur.etat = Etat::Assis { haut, retour };
                self.evenements.push(Evenement::Assis);
            }
            Usage::Dormir => {
                (self.joueur.x, self.joueur.y) = (a + l / 2.0 - 6.0, b + h);
                (self.joueur.vue, self.joueur.gauche) = (Vue::Face, false);
                self.joueur.etat = Etat::Dort { retour };
                self.evenements.push(Evenement::Dort);
            }
            Usage::Lampe(_) | Usage::Musique => {
                self.joueur.vue = Vue::Dos;
                let allume = !p.allume;
                if let (Some(piece), Lieu::Chez(_)) = (&mut self.piece, self.lieu) {
                    piece.places[n].allume = allume;
                }
                match self.lieu {
                    Lieu::Chez(0) => self.partie.chez_moi[n].allume = allume,
                    Lieu::Dehors => self.partie.jardin[n].allume = allume,
                    _ => {}
                }
                self.evenements.push(if m.usage == Usage::Musique { Evenement::Musique } else { Evenement::Lampe(allume) });
            }
            Usage::Rien => {}
        }
    }

    /// Passe une porte : la vue se ferme, puis se rouvre de l'autre côté.
    fn passer(&mut self, vers: Option<usize>) {
        if self.passage.is_none() {
            self.passage = Some((vers, 0.0));
            self.joueur.chemin.clear();
            self.joueur.pousse = (0.0, 0.0);
            self.joueur.marche = -1.0;
        }
    }

    /// Ouverture de la vue, de 0 (fermée) à 1.
    pub fn ouverture(&self) -> f32 {
        self.passage.map_or(1.0, |(_, t)| ((t - PORTE).abs() / PORTE).min(1.0))
    }

    pub fn entrer(&mut self, n: usize) {
        let piece = if n == 0 { pieces::chez_moi(&self.partie) } else { pieces::chez(n - 1) };
        self.dehors = (MAISONS[n].x as f32, MAISONS[n].y as f32 + 9.0);
        (self.joueur.x, self.joueur.y) = piece.entree();
        self.piece = Some(piece);
        self.lieu = Lieu::Chez(n);
        self.arriver(Vue::Dos);
        if n > 0 {
            self.voisins.recevoir(n - 1, &self.instant);
        }
        self.evenements.push(Evenement::Entre(n));
    }

    pub fn sortir(&mut self) {
        if let Lieu::Chez(n) = self.lieu {
            if n > 0 {
                self.voisins.au_revoir(n - 1);
            }
        }
        self.piece = None;
        self.lieu = Lieu::Dehors;
        (self.joueur.x, self.joueur.y) = self.dehors;
        self.arriver(Vue::Face);
        self.evenements.push(Evenement::Sorti);
    }

    fn arriver(&mut self, vue: Vue) {
        (self.joueur.vue, self.joueur.gauche) = (vue, false);
        self.joueur.etat = Etat::Libre;
        self.joueur.chemin.clear();
        self.joueur.intention = None;
        self.joueur.pousse = (0.0, 0.0);
        self.au_sol.retain(|_| false);
        self.grains.clear();
        self.traces.clear();
    }

    /// Relit la pièce du joueur après un changement (meuble, papier, agrandissement).
    pub fn refaire_piece(&mut self) {
        if self.lieu == Lieu::Chez(0) {
            self.piece = Some(pieces::chez_moi(&self.partie));
        }
    }

    // ---------- Décorer ----------

    /// Ce meuble peut-il aller là ? `sauf` : le meuble que l'on déplace.
    pub fn accueille(&self, q: &Place, sauf: Option<usize>) -> bool {
        if let Some(p) = &self.piece {
            return self.lieu == Lieu::Chez(0) && p.accueille(q, sauf);
        }
        let m = &MEUBLES[q.meuble as usize];
        if m.genre == Genre::Mur || self.partie.jardin.iter().enumerate().any(|(i, o)| Some(i) != sauf && pieces::se_touchent(q, o)) {
            return false;
        }
        let (a, b, l, h) = rect(q);
        // Assez de place autour des portes, des arbres et des fleurs.
        let porte = MAISONS.iter().any(|m| (m.x as f32) > a - 16.0 && (m.x as f32) < a + l + 16.0 && (m.y as f32) > b - 22.0 && (m.y as f32) < b + h + 2.0);
        let plante = m.genre == Genre::Sol && self.partie.plantes.iter().any(|p| (p.x as f32) > a - 2.0 && (p.x as f32) < a + l + 2.0 && (p.y as f32) > b && (p.y as f32) < b + h + 2.0);
        let deja = sauf.map(|i| rect(&self.partie.jardin[i]));
        let libre = |x: f32, y: f32| self.ile.libre(x, y) || deja.is_some_and(|(p, q, r, s)| x > p - 4.0 && x < p + r + 4.0 && y > q - 2.0 && y < q + s + 4.0);
        // Ni sur un pont, ni en travers d'un escalier.
        let passage = |x: i32, y: i32| (mat::BOIS..mat::BOIS + 4).contains(&self.ile.matiere(x, y)) || ((300..384).contains(&y) && crate::ile::ESCALIERS.iter().any(|e| (x - e).abs() < 20));
        let terrain = (0..=(l / 4.0) as i32).all(|i| {
            (0..=(h / 4.0) as i32).all(|j| {
                let (x, y) = ((a + i as f32 * 4.0).clamp(a + 4.0, a + l - 4.0), (b + j as f32 * 4.0).clamp(b + 4.0, b + h - 2.0));
                libre(x, y) && !passage(x as i32, y as i32)
            })
        });
        !porte && !plante && terrain
    }

    fn mes_places(&mut self) -> &mut Vec<Place> {
        if self.lieu == Lieu::Dehors { &mut self.partie.jardin } else { &mut self.partie.chez_moi }
    }

    /// Sort un meuble du sac et le pose au plus près. Renvoie son rang.
    pub fn poser(&mut self, meuble: u8) -> Option<usize> {
        let m = &MEUBLES[meuble as usize];
        if self.lieu == Lieu::Dehors && self.partie.jardin.len() >= 120 {
            return None;
        }
        let (cx, cy) = ((self.joueur.x / CASE as f32) as i32, (self.joueur.y / CASE as f32) as i32);
        let mut places: Vec<(i32, Place)> = Vec::new();
        for dy in -9..=9 {
            for dx in -11..=11 {
                let q = Place { meuble, x: cx + dx - m.l / 2, y: if m.genre == Genre::Mur { -1 } else { cy + dy }, miroir: false, allume: true };
                // Devant soi plutôt que derrière, et sans se faire marcher dessus.
                let (a, b, l, h) = rect(&q);
                let dessus = m.genre == Genre::Sol && self.joueur.x > a - 4.0 && self.joueur.x < a + l + 4.0 && self.joueur.y > b && self.joueur.y < b + h + 2.0;
                if !dessus && self.accueille(&q, None) {
                    places.push((dx * dx + dy * dy + (dy > 0) as i32, q));
                }
            }
        }
        let q = places.into_iter().min_by_key(|p| p.0)?.1;
        if !self.partie.retirer(Objet::Meuble(meuble)) {
            return None;
        }
        self.mes_places().push(q);
        self.apres_decor();
        Some(self.places().len() - 1)
    }

    pub fn deplacer(&mut self, n: usize, x: i32, y: i32) -> bool {
        let Some(mut q) = self.places().get(n).copied() else { return false };
        let mur = MEUBLES[q.meuble as usize].genre == Genre::Mur;
        (q.x, q.y) = (x, if mur { -1 } else { y });
        let ok = self.accueille(&q, Some(n));
        if ok {
            self.mes_places()[n] = q;
            self.apres_decor();
        }
        ok
    }

    pub fn retourner(&mut self, n: usize) {
        if let Some(p) = self.mes_places().get_mut(n) {
            p.miroir = !p.miroir;
            self.apres_decor();
        }
    }

    pub fn ranger(&mut self, n: usize) {
        if n < self.places().len() {
            let p = self.mes_places().remove(n);
            self.partie.ajouter(Objet::Meuble(p.meuble), 1);
            self.apres_decor();
        }
    }

    fn apres_decor(&mut self) {
        self.refaire_piece();
        if self.lieu == Lieu::Dehors {
            self.degager();
        }
        // Un meuble posé sur nos pieds nous pousse gentiment.
        if !self.libre(self.joueur.x, self.joueur.y) {
            if let Some(q) = proche((self.joueur.x, self.joueur.y), 60.0, &|x, y| self.libre(x, y)) {
                (self.joueur.x, self.joueur.y) = q;
            }
        }
    }

    /// Meuble sous le doigt, pour décorer : le plus en avant, les tapis en dernier.
    pub fn saisir(&self, x: f32, y: f32) -> Option<usize> {
        self.places()
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                let (a, b, l, h) = rect(p);
                let haut = match MEUBLES[p.meuble as usize].genre {
                    Genre::Sol => 14.0,
                    Genre::Tapis => 0.0,
                    Genre::Mur => 16.0,
                };
                x >= a - 2.0 && x <= a + l + 2.0 && y >= b - haut && y <= b + h + 2.0
            })
            .max_by_key(|(_, p)| (MEUBLES[p.meuble as usize].genre != Genre::Tapis, p.y + MEUBLES[p.meuble as usize].h))
            .map(|(i, _)| i)
    }

    // ---------- Une image de plus ----------

    pub fn avancer(&mut self, dt: f32) {
        self.t += dt;
        if let Some((vers, avant)) = self.passage {
            let apres = avant + dt;
            if avant < PORTE && apres >= PORTE {
                match vers {
                    Some(n) => self.entrer(n),
                    None => self.sortir(),
                }
            }
            self.passage = (apres < 2.0 * PORTE).then_some((vers, apres));
        } else {
            self.avancer_joueur(dt);
            self.garder_distance(dt);
        }
        self.avancer_sol(dt);
        self.avancer_betes(dt);
        self.avancer_ombres(dt);
        for g in &mut self.grains {
            g.age += dt;
            if g.age < 0.0 {
                continue;
            }
            g.x += g.vx * dt;
            g.y += g.vy * dt;
            match g.genre {
                Grain::Goutte => g.vy += 130.0 * dt,
                Grain::Eclat(_) => {
                    g.vy += 14.0 * dt;
                    g.vx *= 1.0 - 1.3 * dt;
                    g.vy *= 1.0 - 1.3 * dt;
                }
                Grain::Feuille(_) => g.vx += (g.age * 5.0).sin() * 26.0 * dt,
                _ => {}
            }
        }
        self.grains.retain(|g| g.age < g.vie);
        for t in &mut self.traces {
            t.2 += dt;
        }
        while self.traces.front().is_some_and(|t| t.2 > 9.0) || self.traces.len() > 90 {
            self.traces.pop_front();
        }
        if let Some((n, t)) = self.secousse {
            self.secousse = (t > dt).then_some((n, t - dt));
        }
        if self.instant.reveillon() && self.lieu == Lieu::Dehors {
            self.prochain_feu -= dt;
            if self.prochain_feu <= 0.0 {
                self.prochain_feu = self.hasard.entre(0.8, 2.8);
                self.artifice();
            }
        }
        let mut voisins = std::mem::take(&mut self.voisins);
        voisins.avancer(self, dt);
        self.voisins = voisins;
    }

    /// Une fleur de lumière s'ouvre au-dessus de l'île.
    fn artifice(&mut self) {
        let (x, y) = (self.joueur.x + self.hasard.entre(-80.0, 80.0), self.joueur.y - self.hasard.entre(70.0, 165.0));
        let teintes = [0xFFB3C8, 0xFFE08A, 0xA8E6CF, 0xB9C6FF, 0xE3B9FF, 0xFFC79A];
        let (a, b) = (*self.hasard.choix(&teintes), *self.hasard.choix(&teintes));
        let (n, v) = (18 + self.hasard.entier(3) * 4, self.hasard.entre(46.0, 74.0));
        for k in 0..n * 2 {
            let angle = k as f32 * std::f32::consts::TAU / n as f32;
            let (v, c) = if k < n { (v, a) } else { (v * 0.55, b) };
            self.semer(Grain::Eclat(c), x, y, angle.cos() * v, angle.sin() * v, 1.9);
        }
        self.evenements.push(Evenement::Boum);
    }

    fn placer_voisins(&mut self) {
        let mut voisins = std::mem::take(&mut self.voisins);
        voisins.installer(self);
        self.voisins = voisins;
    }

    fn avancer_joueur(&mut self, dt: f32) {
        match self.joueur.etat {
            Etat::Libre => {}
            Etat::Peche(p) => return self.pecher(p, dt),
            Etat::Secoue(t) => {
                self.joueur.etat = if t > 0.6 { Etat::Libre } else { Etat::Secoue(t + dt) };
                return;
            }
            Etat::Arrose(t) => {
                if t < 0.9 && (t * 12.0) as i32 != ((t + dt) * 12.0) as i32 {
                    let (dx, dy) = self.devant();
                    let (x, y) = (self.joueur.x + dx * 13.0 + self.hasard.entre(-2.0, 2.0), self.joueur.y + dy * 6.0 - 9.0);
                    self.semer(Grain::Goutte, x, y, 0.0, 0.0, 0.35);
                }
                self.joueur.etat = if t > 1.1 { Etat::Libre } else { Etat::Arrose(t + dt) };
                return;
            }
            Etat::Filet(t) => {
                if t < 0.18 && t + dt >= 0.18 {
                    if let Some(Intention::Attraper(id)) = self.joueur.intention.take() {
                        if let Some(n) = self.bestioles.iter().position(|b| b.id == id && (b.x - self.joueur.x).hypot(b.y - self.joueur.y) < 34.0) {
                            let b = self.bestioles.remove(n);
                            let o = Objet::Insecte(b.espece);
                            let neuf = self.partie.ajouter(o, 1);
                            self.montrer(o);
                            self.evenements.push(Evenement::Prise(o, neuf));
                            return;
                        }
                    }
                }
                self.joueur.etat = if t > 0.45 { Etat::Libre } else { Etat::Filet(t + dt) };
                return;
            }
            Etat::Montre(o, t) => {
                self.joueur.etat = if t <= dt { Etat::Libre } else { Etat::Montre(o, t - dt) };
                return;
            }
            Etat::Croque(o, t) => {
                if t < 1.0 && t + dt >= 1.0 {
                    for k in 0..4 {
                        self.semer(Grain::Coeur, self.joueur.x + (k as f32 - 1.5) * 6.0, self.joueur.y - 34.0, 0.0, -11.0, 1.1);
                    }
                }
                self.joueur.etat = if t > 1.5 { Etat::Libre } else { Etat::Croque(o, t + dt) };
                return;
            }
            Etat::Salue(t) => {
                self.joueur.etat = if t <= dt { Etat::Libre } else { Etat::Salue(t - dt) };
                if self.joueur.chemin.is_empty() {
                    return;
                }
            }
            Etat::Assis { .. } | Etat::Dort { .. } => return,
        }
        let j = &self.joueur;
        let (dx, dy) = if j.pousse != (0.0, 0.0) {
            j.pousse
        } else if let Some(b) = j.chemin.front() {
            let (dx, dy) = (b.0 - j.x, b.1 - j.y);
            let d = dx.hypot(dy);
            if d < PAS * dt + 0.5 {
                (self.joueur.x, self.joueur.y) = *b;
                self.joueur.chemin.pop_front();
                if self.joueur.chemin.is_empty() {
                    self.joueur.marche = -1.0;
                    if let Some(i) = self.joueur.intention.take() {
                        self.accomplir(i);
                    }
                }
                return;
            }
            (dx / d, dy / d)
        } else {
            self.joueur.marche = -1.0;
            if let Some(i) = self.joueur.intention.take() {
                self.accomplir(i);
            }
            return;
        };
        // Une petite bête qui s'éloigne se suit.
        if let Some(Intention::Attraper(id)) = self.joueur.intention {
            match self.bestioles.iter().find(|b| b.id == id).copied() {
                Some(b) if self.joueur_pres(b.x, b.y, 17.0) => {
                    self.joueur.chemin.clear();
                    return;
                }
                Some(b) => {
                    let loin = self.joueur.chemin.back().is_some_and(|f| (f.0 - b.x).hypot(f.1 - b.y) > 26.0);
                    if loin && droit((self.joueur.x, self.joueur.y), (b.x, b.y), &|x, y| self.libre(x, y)) {
                        self.joueur.chemin = [(b.x, b.y)].into();
                    }
                }
                None => {
                    self.joueur.intention = None;
                }
            }
        }
        (self.joueur.vue, self.joueur.gauche) = orienter_vers(dx, dy, self.joueur.vue, self.joueur.gauche);
        let v = PAS * dt;
        let (x, y) = (self.joueur.x, self.joueur.y);
        // On glisse le long des obstacles au lieu de s'y arrêter.
        let pas = [(dx, dy), (dx, 0.0), (0.0, dy)];
        let suite = pas.iter().map(|(a, b)| (x + a * v, y + b * v)).find(|q| *q != (x, y) && (self.libre(q.0, q.1) || !self.libre(x, y)));
        match suite {
            Some(q) => {
                (self.joueur.x, self.joueur.y) = q;
                self.joueur.marche = self.joueur.marche.max(0.0) + v * dx.hypot(dy);
                self.joueur.dernier_pas += v;
                if self.joueur.dernier_pas > 15.0 {
                    self.joueur.dernier_pas = 0.0;
                    self.poser_pied();
                }
            }
            None => {
                self.joueur.marche = -1.0;
                if self.joueur.pousse == (0.0, 0.0) {
                    self.joueur.chemin.clear();
                }
            }
        }
        // Par la porte.
        if let Some(p) = &self.piece {
            if self.joueur.y > (p.h * CASE + 3) as f32 && self.joueur.intention != Some(Intention::Sortir) {
                self.passer(None);
            }
        }
    }

    fn poser_pied(&mut self) {
        let (x, y) = (self.joueur.x, self.joueur.y);
        let m = if self.piece.is_some() { mat::BOIS } else { self.ile.matiere(x as i32, y as i32) };
        self.evenements.push(Evenement::Pas(m));
        let sable = (mat::SABLE..=mat::MOUILLE).contains(&m);
        let neige = self.instant.saison == crate::couleurs::Saison::Hiver && self.piece.is_none() && self.ile.est_herbe(x as i32, y as i32);
        if sable || neige {
            let cote = if self.traces.len() % 2 == 0 { 2.0 } else { -2.0 };
            let travers = self.joueur.vue != Vue::Cote;
            self.traces.push_back((x + if travers { cote } else { 0.0 }, y + if travers { 0.0 } else { cote * 0.5 }, 0.0));
        }
        if self.hasard.chance(0.4) && self.piece.is_none() {
            self.semer(Grain::Poussiere, x, y, 0.0, -5.0, 0.35);
        }
    }

    fn avancer_sol(&mut self, dt: f32) {
        let mut tombes = 0;
        for o in &mut self.au_sol {
            o.age += dt;
            if o.z > 0.0 || o.vz != 0.0 {
                o.vz -= 190.0 * dt;
                o.z += o.vz * dt;
                let (x, y) = (o.x + o.vx * dt, o.y);
                if self.ile.libre(x, y) || o.z > 6.0 {
                    o.x = x;
                }
                if o.z <= 0.0 {
                    o.z = 0.0;
                    if o.vz < -40.0 {
                        o.vz *= -0.34;
                        o.vx *= 0.5;
                        tombes += 1;
                    } else {
                        o.vz = 0.0;
                    }
                }
            }
        }
        for _ in 0..tombes.min(2) {
            self.evenements.push(Evenement::Tombe);
        }
        // Passer dessus suffit pour ramasser. Ce qui est tombé dans l'eau revient tout seul.
        let j = (self.joueur.x, self.joueur.y);
        let marche = matches!(self.joueur.etat, Etat::Libre);
        let mut i = 0;
        while i < self.au_sol.len() {
            let o = self.au_sol[i];
            let pose = o.z == 0.0 && o.age > 0.5;
            let perdu = pose && o.age > 1.2 && !self.ile.pied.get(crate::ile::rang(o.x as i32, o.y as i32)).copied().unwrap_or(false);
            if pose && marche && ((o.x - j.0).hypot((o.y - j.1) * 1.2) < 12.0 || (perdu && (o.x - j.0).hypot(o.y - j.1) < 40.0)) {
                self.au_sol.remove(i);
                match o.butin {
                    Butin::Objet(b) => {
                        self.recevoir(b);
                        if !matches!(self.joueur.etat, Etat::Libre) {
                            break;
                        }
                    }
                    Butin::Boutons(n) => {
                        self.partie.boutons += n;
                        self.evenements.push(Evenement::Ramasse(o.butin, false));
                    }
                }
            } else {
                i += 1;
            }
        }
    }

    // ---------- Petites bêtes et poissons ----------

    /// Fait naître une petite bête et un poisson pas trop loin du joueur.
    fn faire_naitre(&mut self) {
        let (jx, jy) = if self.lieu == Lieu::Dehors { (self.joueur.x, self.joueur.y) } else { self.dehors };
        if self.ombres.len() < 9 {
            for _ in 0..30 {
                let (x, y) = (jx + self.hasard.entre(-230.0, 230.0), jy + self.hasard.entre(-300.0, 300.0));
                let (ix, iy) = (x as i32, y as i32);
                if self.ile.est_eau(ix, iy) && self.ile.dist[crate::ile::rang(ix.clamp(0, COTE - 1), iy.clamp(0, COTE - 1))] > 6 && self.ile.dist[crate::ile::rang(ix.clamp(0, COTE - 1), iy.clamp(0, COTE - 1))] < 60 {
                    let e = poisson_au_hasard(Monde::zone(x, y, &self.ile), &self.instant, &mut self.hasard);
                    self.nouvelle_ombre(e, x, y);
                    break;
                }
            }
        }
        if self.bestioles.len() >= 9 {
            return;
        }
        let Some(e) = insecte_au_hasard(&self.instant, self.meteo, &mut self.hasard) else { return };
        let pres = |x: f32, y: f32| (x - jx).abs() < 260.0 && (y - jy).abs() < 340.0;
        let (mut z, mut arbre) = (0.0, None);
        let place = match INSECTES[e as usize].0 {
            Coin::Fleurs => {
                let maintenant = self.maintenant;
                let f: Vec<_> = self.partie.plantes.iter().filter(|p| p.age(maintenant) == 2 && pres(p.x as f32, p.y as f32)).collect();
                z = if e == 3 { 11.0 } else { 15.0 };
                (!f.is_empty()).then(|| {
                    let p = f[self.hasard.entier(f.len())];
                    (p.x as f32, p.y as f32 + 1.0)
                })
            }
            Coin::Arbre => {
                let a: Vec<usize> = (0..self.ile.arbres.len()).filter(|n| pres(self.ile.arbres[*n].x as f32, self.ile.arbres[*n].y as f32)).collect();
                z = 13.0;
                (!a.is_empty()).then(|| {
                    let n = a[self.hasard.entier(a.len())];
                    arbre = Some(n);
                    (self.ile.arbres[n].x as f32, self.ile.arbres[n].y as f32 + 1.0)
                })
            }
            Coin::Plage => {
                let l: Vec<_> = self.ile.laisses.iter().filter(|l| pres(l.0 as f32, l.1 as f32)).collect();
                (!l.is_empty()).then(|| {
                    let p = l[self.hasard.entier(l.len())];
                    (p.0 as f32, p.1 as f32)
                })
            }
            Coin::Lampes => {
                z = 26.0;
                let mut l: Vec<(f32, f32)> = self.partie.jardin.iter().filter(|p| matches!(MEUBLES[p.meuble as usize].usage, Usage::Lampe(_))).map(|p| (p.x as f32 * 16.0 + 8.0, p.y as f32 * 16.0 + 19.0)).collect();
                l.push((FEU.0 as f32 + 14.0, FEU.1 as f32 + 12.0));
                l.extend(MAISONS.iter().map(|m| (m.x as f32 + 16.0, m.y as f32 + 9.0)));
                l.retain(|p| pres(p.0, p.1));
                (!l.is_empty()).then(|| l[self.hasard.entier(l.len())])
            }
            coin => {
                let mut trouve = None;
                for _ in 0..60 {
                    let (x, y) = (jx + self.hasard.entre(-230.0, 230.0), jy + self.hasard.entre(-300.0, 300.0));
                    let bord = coin != Coin::Rive || [(18, 0), (-18, 0), (0, 18), (0, -18)].iter().any(|d| self.ile.matiere(x as i32 + d.0, y as i32 + d.1) == mat::RIVIERE);
                    if bord && self.ile.est_herbe(x as i32, y as i32) && self.ile.libre(x, y) {
                        trouve = Some((x, y));
                        break;
                    }
                }
                if coin == Coin::Rive || e == 9 {
                    z = 16.0;
                }
                trouve
            }
        };
        if let Some((x, y)) = place {
            let id = self.suivant;
            self.suivant += 1;
            let pause = self.hasard.entre(0.5, 3.0);
            self.bestioles.push(Bestiole { id, espece: e, x, y, z, age: 0.0, but: (x, y), pause, arbre });
        }
    }

    fn avancer_betes(&mut self, dt: f32) {
        self.prochaine_bete -= dt;
        if self.prochaine_bete <= 0.0 {
            self.prochaine_bete = self.hasard.entre(3.0, 8.0);
            self.faire_naitre();
        }
        let (jx, jy) = (self.joueur.x, self.joueur.y);
        let dehors = self.lieu == Lieu::Dehors;
        let vise = match self.joueur.intention {
            Some(Intention::Attraper(id)) => Some(id),
            _ => None,
        };
        let (q, meteo) = (self.instant, self.meteo);
        for b in &mut self.bestioles {
            b.age += dt;
            if b.arbre.is_some() || b.espece == 3 {
                continue;
            }
            b.pause -= dt;
            let (vite, saut, repos): (f32, f32, (f32, f32)) = match b.espece {
                6 => (2.5, 0.0, (0.5, 2.0)),
                8 => (60.0, 14.0, (1.2, 3.4)),
                11 => (9.0, 0.0, (0.8, 3.0)),
                12 => (3.0, 0.0, (0.5, 2.0)),
                5 => (46.0, 0.0, (0.6, 1.8)),
                9 | 10 => (11.0, 0.0, (0.1, 0.6)),
                _ => (19.0, 0.0, (0.2, 1.4)),
            };
            let (dx, dy) = (b.but.0 - b.x, b.but.1 - b.y);
            let d = dx.hypot(dy);
            if d < 1.5 || b.pause < -4.0 {
                if b.pause < 0.0 {
                    let r = if saut > 0.0 { 22.0 } else { 30.0 };
                    let but = (b.x + self.hasard.entre(-r, r), b.y + self.hasard.entre(-r, r) * 0.7);
                    let vole = b.z > 4.0;
                    if (vole && self.ile.matiere(but.0 as i32, but.1 as i32) != mat::MER) || self.ile.libre(but.0, but.1) {
                        b.but = but;
                    }
                    b.pause = self.hasard.entre(repos.0, repos.1);
                }
            } else if b.pause < 0.0 || saut == 0.0 {
                // Celle que l'on poursuit ralentit : on finit toujours par la rejoindre.
                let v = vite * dt * if vise == Some(b.id) { 0.35 } else { 1.0 };
                let v = v.min(d);
                b.x += dx / d * v;
                b.y += dy / d * v;
                if b.espece == 8 {
                    b.z = ((d % 22.0) / 22.0 * std::f32::consts::PI).sin() * 9.0;
                }
            } else if b.espece == 8 {
                b.z = 0.0;
            }
        }
        // Celles qui ont fini leur journée, ou trop loin, s'en vont.
        self.bestioles.retain(|b| {
            let loin = dehors && ((b.x - jx).abs() > 330.0 || (b.y - jy).abs() > 420.0);
            let rentree = b.age > 30.0 && (!INSECTES[b.espece as usize].1.sortie(&q) || (meteo == Meteo::Pluie && !matches!(b.espece, 6 | 11)));
            !(loin || rentree || b.age > 240.0)
        });
    }

    fn avancer_ombres(&mut self, dt: f32) {
        let (jx, jy) = (self.joueur.x, self.joueur.y);
        let dehors = self.lieu == Lieu::Dehors;
        let prise = match self.joueur.etat {
            Etat::Peche(p) => p.ombre,
            _ => None,
        };
        for o in &mut self.ombres {
            o.age += dt;
            if Some(o.id) == prise {
                continue;
            }
            if self.hasard.chance(dt * 0.5) {
                o.but = o.angle + self.hasard.entre(-1.6, 1.6);
            }
            o.angle += (o.but - o.angle) * dt * 1.4;
            let v = (4.0 + 5.0 * (o.age * 0.9).sin().max(0.0)) * dt;
            let (x, y) = (o.x + o.angle.cos() * v, o.y + o.angle.sin() * v);
            let devant = (x + o.angle.cos() * 9.0, y + o.angle.sin() * 9.0);
            if self.ile.est_eau(devant.0 as i32, devant.1 as i32) && self.ile.est_eau(x as i32, y as i32) {
                (o.x, o.y) = (x, y);
            } else {
                o.but = o.angle + 2.4;
                o.angle += dt * 2.6;
            }
        }
        self.ombres.retain(|o| Some(o.id) == prise || !(dehors && ((o.x - jx).abs() > 340.0 || (o.y - jy).abs() > 430.0)) && o.age < 120.0);
    }
}

/// Vue et côté pour regarder dans la direction (dx, dy).
pub fn orienter(dx: f32, dy: f32) -> (Vue, bool) {
    if dx.abs() > dy.abs() * 0.9 {
        (Vue::Cote, dx < 0.0)
    } else if dy < 0.0 {
        (Vue::Dos, false)
    } else {
        (Vue::Face, false)
    }
}

/// Le même, mais en diagonale on garde sa vue : le personnage ne papillote pas.
pub fn orienter_vers(dx: f32, dy: f32, vue: Vue, gauche: bool) -> (Vue, bool) {
    let (a, b) = (dx.abs(), dy.abs());
    if (a - b).abs() < 0.22 {
        match vue {
            Vue::Cote if a > 0.1 => return (Vue::Cote, dx < 0.0),
            Vue::Face if dy > 0.1 => return (vue, gauche),
            Vue::Dos if dy < -0.1 => return (vue, gauche),
            _ => {}
        }
    }
    orienter(dx, dy)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::couleurs::Saison;

    fn monde(heure: f32) -> Monde {
        let ile = Ile::new();
        let partie = Partie::new(&ile);
        Monde::new(ile, partie, Instant { jour: 20_630, heure, saison: Saison::Ete, date: (26, 6) }, 1.78e9, 5)
    }

    fn passer(m: &mut Monde, s: f32) -> Vec<Evenement> {
        let mut e = Vec::new();
        for _ in 0..(s * 30.0) as i32 {
            m.avancer(1.0 / 30.0);
            e.append(&mut m.evenements);
        }
        e
    }

    #[test]
    fn cueillir_des_fruits() {
        let mut m = monde(14.0);
        let n = (0..m.ile.arbres.len())
            .filter(|n| (m.ile.arbres[*n].essence as u8) < 4)
            .min_by_key(|n| (m.ile.arbres[*n].x - 282).abs() + (m.ile.arbres[*n].y - 476).abs())
            .unwrap();
        let a = m.ile.arbres[n];
        m.toucher(a.x as f32, a.y as f32 - 30.0);
        assert_eq!(m.joueur.intention, Some(Intention::Secouer(n)));
        let e = passer(&mut m, 14.0);
        assert!(e.contains(&Evenement::Secoue));
        assert!(!m.partie.fruits(n, m.maintenant));
        // Les fruits sont par terre, tout près : on passe dessus.
        for _ in 0..6 {
            if let Some(o) = m.au_sol.first().copied() {
                m.toucher(o.x, o.y - 3.0);
                passer(&mut m, 4.0);
            }
        }
        assert_eq!(m.partie.combien(Objet::Fruit(a.essence as u8)), 3, "{:?}", m.au_sol);
    }

    #[test]
    fn pecher_un_poisson() {
        let mut m = monde(14.0);
        // Depuis la maison, jusqu'à la mare.
        m.toucher(MARE.0, MARE.1);
        assert!(matches!(m.joueur.intention, Some(Intention::Pecher(..))));
        let mut pris = 0;
        for _ in 0..90 * 30 {
            m.avancer(1.0 / 30.0);
            if let Etat::Peche(p) = m.joueur.etat {
                if p.phase == Phase::Plonge {
                    m.toucher(0.0, 0.0);
                }
            }
            for e in m.evenements.drain(..) {
                if let Evenement::Prise(Objet::Poisson(n), neuf) = e {
                    assert!(neuf);
                    assert_eq!(crate::objets::POISSONS[n as usize].0, Eau::Mare);
                    pris += 1;
                }
            }
        }
        assert_eq!(pris, 1);
        assert!(matches!(m.joueur.etat, Etat::Libre));
    }

    #[test]
    fn attraper_une_bestiole() {
        let mut m = monde(12.0);
        m.meteo = Meteo::Soleil;
        let mut pris = 0;
        for _ in 0..12 {
            let j = (m.joueur.x, m.joueur.y);
            let Some(b) = m.bestioles.iter().filter(|b| m.ile.libre(b.x, b.y + 4.0)).min_by(|a, b| (a.x - j.0).hypot(a.y - j.1).total_cmp(&(b.x - j.0).hypot(b.y - j.1))).copied() else {
                passer(&mut m, 5.0);
                continue;
            };
            m.toucher(b.x, b.y - b.z);
            pris += passer(&mut m, 12.0).iter().filter(|e| matches!(e, Evenement::Prise(Objet::Insecte(_), _))).count();
        }
        assert!(pris >= 5, "seulement {pris} prises en douze essais");
    }

    #[test]
    fn entrer_et_sortir() {
        let mut m = monde(10.0);
        for n in 0..8 {
            (m.joueur.x, m.joueur.y) = (MAISONS[n].x as f32, MAISONS[n].y as f32 + 12.0);
            m.toucher(MAISONS[n].x as f32, MAISONS[n].y as f32 - 10.0);
            assert!(passer(&mut m, 3.0).contains(&Evenement::Entre(n)), "maison {n}");
            assert_eq!(m.lieu, Lieu::Chez(n));
            if n > 0 {
                let g = &m.voisins.gens[n - 1];
                let (x, y) = (g.x, g.y - 10.0);
                m.toucher(x, y);
                assert!(passer(&mut m, 6.0).contains(&Evenement::Parler(n - 1)), "chez {n}");
                m.voisins.finir();
            }
            let p = m.piece.as_ref().unwrap();
            m.toucher(p.entree().0, p.entree().1 + 10.0);
            assert!(passer(&mut m, 5.0).contains(&Evenement::Sorti), "sortie {n}");
            assert!(m.ile.libre(m.joueur.x, m.joueur.y), "sortie {n}");
        }
    }

    #[test]
    fn semer_arroser_cueillir() {
        let mut m = monde(10.0);
        let avant = m.partie.plantes.len();
        (m.joueur.x, m.joueur.y) = (300.0, 520.0);
        assert!(m.planter(Objet::Graine(0)));
        assert_eq!(m.partie.plantes.len(), avant + 1);
        let p = m.partie.plantes[avant];
        assert_eq!(p.age(m.maintenant), 0);
        m.toucher(p.x as f32, p.y as f32 - 3.0);
        assert!(passer(&mut m, 3.0).contains(&Evenement::Arrose));
        let q = m.partie.plantes[avant];
        assert!(q.arrosee && q.mure < p.mure);
        m.maintenant += 3600.0;
        m.toucher(p.x as f32, p.y as f32 - 3.0);
        assert!(passer(&mut m, 3.0).contains(&Evenement::Prise(Objet::Fleur(0), true)));
    }

    #[test]
    fn decorer_dedans_et_dehors() {
        let mut m = monde(10.0);
        m.partie.ajouter(Objet::Meuble(9), 1);
        let n = m.poser(9).expect("de la place au jardin");
        let q = m.places()[n];
        assert!(!m.ile.libre((q.x * 16 + 8) as f32, (q.y * 16 + 10) as f32));
        m.ranger(n);
        assert!(m.ile.libre((q.x * 16 + 8) as f32, (q.y * 16 + 10) as f32));
        m.entrer(0);
        let n = m.poser(9).expect("de la place dans la chambre");
        assert_eq!(m.partie.combien(Objet::Meuble(9)), 0);
        assert!(!m.deplacer(n, 0, 0), "le lit est déjà là");
        assert!(m.poser(9).is_none());
        m.ranger(n);
        assert_eq!(m.partie.combien(Objet::Meuble(9)), 1);
    }

    #[test]
    fn la_vie_continue() {
        // Une journée entière, quart d'heure par quart d'heure : personne ne se perd.
        let mut m = monde(0.0);
        for n in 0..96 {
            let heure = n as f32 / 4.0;
            m.regler_heure(Instant { heure, ..m.instant }, 1.78e9 + n as f64 * 900.0);
            passer(&mut m, 12.0);
            for (v, g) in m.voisins.gens.iter().enumerate() {
                if g.lieu == Lieu::Dehors {
                    assert!(m.ile.libre(g.x, g.y), "{} s'est perdu en ({}, {}) à {heure} h", crate::paroles::VOISINS[v].nom, g.x, g.y);
                }
            }
            for o in &m.ombres {
                assert!(m.ile.est_eau(o.x as i32, o.y as i32));
            }
        }
    }
}
