//! Physique du billard : pure (aucun lien avec le navigateur) et déterministe,
//! pour que l'ordinateur puisse simuler un coup avant de le jouer.
//!
//! Unités : mètres et secondes. L'aire de jeu va de (0, 0) à (LARGEUR, LONGUEUR),
//! mesurée au nez des bandes ; y descend, comme à l'écran.
//!
//! Chaque bille a une vitesse `v` et une rotation, notée par la vitesse qu'elle
//! donne à la surface : `r` pour le roulement (r == v quand la bille roule sans
//! glisser) et `s` pour l'effet latéral. Le tapis freine le glissement `v - r` :
//! c'est ce qui produit le coulé, le rétro et l'arrêt net sans cas particulier.

use std::ops::{Add, AddAssign, Mul, Sub, SubAssign};
use std::sync::LazyLock;

pub const LARGEUR: f64 = 1.0;
pub const LONGUEUR: f64 = 2.0;
pub const RAYON: f64 = 0.031;
/// Billes sur la table : la blanche (0) et les billes 1 à 15.
pub const NB: usize = 16;
/// Du nez de la bande au bois.
pub const EPAISSEUR_BANDE: f64 = 0.045;
/// La casse se joue sous cette ligne ; la mouche est le sommet du triangle.
pub const LIGNE_CASSE: f64 = 1.5;
pub const MOUCHE: V2 = v2(0.5, 0.5);

const DIAMETRE: f64 = 2.0 * RAYON;
const G: f64 = 9.81;
const FROTTEMENT_GLISSE: f64 = 0.20;
/// Un peu plus qu'un vrai tapis : les billes s'arrêtent sans se faire attendre.
const FROTTEMENT_ROULE: f64 = 0.021;
/// Perte d'effet latéral (m/s par seconde, à la surface de la bille).
const FREIN_EFFET: f64 = 0.7;
const REBOND_BILLES: f64 = 0.95;
const FROTTEMENT_BANDE: f64 = 0.18;

/// Retrait des bandes de part et d'autre des poches (coins, milieux).
const COIN: f64 = 0.1;
const MILIEU: f64 = 0.078;
pub const RAYON_POCHE_COIN: f64 = 0.068;
pub const RAYON_POCHE_MILIEU: f64 = 0.062;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V2 {
    pub x: f64,
    pub y: f64,
}

pub const fn v2(x: f64, y: f64) -> V2 {
    V2 { x, y }
}

impl V2 {
    pub fn depuis_angle(a: f64) -> V2 {
        v2(a.cos(), a.sin())
    }
    pub fn angle(self) -> f64 {
        self.y.atan2(self.x)
    }
    pub fn dot(self, o: V2) -> f64 {
        self.x * o.x + self.y * o.y
    }
    pub fn norme(self) -> f64 {
        self.x.hypot(self.y)
    }
    /// Vecteur unitaire ; (1, 0) pour un vecteur nul.
    pub fn unite(self) -> V2 {
        let n = self.norme();
        if n > 1e-12 { self * (1.0 / n) } else { v2(1.0, 0.0) }
    }
    pub fn perp(self) -> V2 {
        v2(-self.y, self.x)
    }
}

impl Add for V2 {
    type Output = V2;
    fn add(self, o: V2) -> V2 {
        v2(self.x + o.x, self.y + o.y)
    }
}
impl Sub for V2 {
    type Output = V2;
    fn sub(self, o: V2) -> V2 {
        v2(self.x - o.x, self.y - o.y)
    }
}
impl Mul<f64> for V2 {
    type Output = V2;
    fn mul(self, k: f64) -> V2 {
        v2(self.x * k, self.y * k)
    }
}
impl AddAssign for V2 {
    fn add_assign(&mut self, o: V2) {
        *self = *self + o;
    }
}
impl SubAssign for V2 {
    fn sub_assign(&mut self, o: V2) {
        *self = *self - o;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Segment {
    pub a: V2,
    pub b: V2,
}

impl Segment {
    fn plus_proche(&self, p: V2) -> V2 {
        let ab = self.b - self.a;
        let t = ((p - self.a).dot(ab) / ab.dot(ab)).clamp(0.0, 1.0);
        self.a + ab * t
    }
}

/// Une bande : son nez (a → b) et le fond de ses deux mâchoires.
#[derive(Clone, Copy, Debug)]
pub struct Bande {
    pub a: V2,
    pub b: V2,
    pub fond_a: V2,
    pub fond_b: V2,
}

/// Les six bandes. Les mâchoires se resserrent un peu vers la poche
/// (142° aux coins, 104° au milieu), comme sur une vraie table.
pub static BANDES: LazyLock<[Bande; 6]> = LazyLock::new(|| {
    let e = EPAISSEUR_BANDE;
    let coin = e / (38.0_f64).to_radians().tan();
    let milieu = e * (14.0_f64).to_radians().tan();
    let (l, h) = (LARGEUR, LONGUEUR);
    let haut = Bande { a: v2(COIN, 0.0), b: v2(l - COIN, 0.0), fond_a: v2(COIN - coin, -e), fond_b: v2(l - COIN + coin, -e) };
    let gauche = Bande {
        a: v2(0.0, COIN),
        b: v2(0.0, h / 2.0 - MILIEU),
        fond_a: v2(-e, COIN - coin),
        fond_b: v2(-e, h / 2.0 - MILIEU + milieu),
    };
    let miroir = |s: Bande, f: fn(V2) -> V2| Bande { a: f(s.a), b: f(s.b), fond_a: f(s.fond_a), fond_b: f(s.fond_b) };
    let mx: fn(V2) -> V2 = |p| v2(LARGEUR - p.x, p.y);
    let my: fn(V2) -> V2 = |p| v2(p.x, LONGUEUR - p.y);
    let gauche_bas = miroir(gauche, my);
    [haut, miroir(haut, my), gauche, gauche_bas, miroir(gauche, mx), miroir(gauche_bas, mx)]
});

static SEGMENTS: LazyLock<Vec<Segment>> = LazyLock::new(|| {
    BANDES
        .iter()
        .flat_map(|b| [Segment { a: b.a, b: b.b }, Segment { a: b.a, b: b.fond_a }, Segment { a: b.b, b: b.fond_b }])
        .collect()
});

/// Centre et rayon des poches : 0 à 3 aux coins, 4 et 5 au milieu.
pub const POCHES: [(V2, f64); 6] = {
    let c = 0.022;
    let m = 0.045;
    let (l, h) = (LARGEUR, LONGUEUR);
    [
        (v2(-c, -c), RAYON_POCHE_COIN),
        (v2(l + c, -c), RAYON_POCHE_COIN),
        (v2(-c, h + c), RAYON_POCHE_COIN),
        (v2(l + c, h + c), RAYON_POCHE_COIN),
        (v2(-m, h / 2.0), RAYON_POCHE_MILIEU),
        (v2(l + m, h / 2.0), RAYON_POCHE_MILIEU),
    ]
};

#[derive(Clone, Copy, Debug, Default)]
pub struct Bille {
    pub p: V2,
    pub v: V2,
    pub r: V2,
    pub s: f64,
    pub en_jeu: bool,
}

impl Bille {
    pub fn posee(p: V2) -> Self {
        Self { p, en_jeu: true, ..Self::default() }
    }
    fn bouge(&self) -> bool {
        self.v != V2::default() || self.r != V2::default()
    }
}

/// Un coup de queue : direction, vitesse donnée à la blanche (m/s) et effet
/// (-1 à 1 : x vers la droite du tireur, y vers le haut de la bille).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tir {
    pub angle: f64,
    pub vitesse: f64,
    pub effet: V2,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Evenement {
    Choc { a: usize, b: usize, force: f64 },
    /// `franche` : loin des poches (une mâchoire ne compte pas comme une bande).
    Bande { bille: usize, force: f64, franche: bool },
    Empochee { bille: usize, poche: usize, p: V2, v: V2 },
}

/// Ce que l'arbitre retient d'un coup.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Compte {
    pub premiere: Option<usize>,
    pub empochees: Vec<usize>,
    /// Billes qui ont touché franchement une bande.
    pub bandes: [bool; NB],
    /// La blanche a touché une bande avant toute bille.
    pub bande_avant: bool,
}

impl Compte {
    pub fn noter(&mut self, e: &Evenement) {
        match *e {
            Evenement::Choc { a: 0, b, .. } if self.premiere.is_none() => self.premiere = Some(b),
            Evenement::Empochee { bille, .. } => self.empochees.push(bille),
            Evenement::Bande { bille, franche: true, .. } => {
                self.bandes[bille] = true;
                self.bande_avant |= bille == 0 && self.premiere.is_none();
            }
            _ => {}
        }
    }
}

/// Résultat du lancer de rayon le long de la ligne de visée.
#[derive(Clone, Copy, Debug)]
pub struct Visee {
    /// Centre de la blanche au moment du premier contact.
    pub arrivee: V2,
    pub bille: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct Table {
    pub billes: [Bille; NB],
}

impl Table {
    /// Billes en triangle, la 8 au centre, une pleine et une rayée aux coins.
    /// `hasard(n)` rend un entier de 0 à n-1.
    pub fn nouvelle(mut hasard: impl FnMut(usize) -> usize) -> Self {
        let mut pleines: Vec<usize> = (1..=7).collect();
        let mut rayees: Vec<usize> = (9..=15).collect();
        let mut tirer = |v: &mut Vec<usize>| v.swap_remove(hasard(v.len()));
        let coins = [tirer(&mut pleines), tirer(&mut rayees)];
        let mut autres: Vec<usize> = pleines.into_iter().chain(rayees).collect();
        let mut ordre = Vec::with_capacity(15);
        for place in 0..15 {
            ordre.push(match place {
                4 => 8,
                10 => coins[0],
                14 => coins[1],
                _ => tirer(&mut autres),
            });
        }
        if hasard(2) == 1 {
            ordre.swap(10, 14);
        }
        let mut billes = [Bille::default(); NB];
        billes[0] = Bille::posee(v2(LARGEUR / 2.0, LIGNE_CASSE + 0.05));
        let mut k = 0;
        // Un cheveu d'écart entre les billes : chaque casse est différente.
        let ecart = DIAMETRE + 0.0006;
        for rang in 0..5 {
            for i in 0..=rang {
                let alea = |n: usize| (n as f64 / 1000.0 - 0.5) * 0.0005;
                let x = MOUCHE.x + (i as f64 - rang as f64 / 2.0) * ecart + alea(hasard(1000));
                let y = MOUCHE.y - rang as f64 * ecart * 0.866_025_4 + alea(hasard(1000));
                billes[ordre[k]] = Bille::posee(v2(x, y));
                k += 1;
            }
        }
        Self { billes }
    }

    pub fn en_mouvement(&self) -> bool {
        self.billes.iter().any(|b| b.en_jeu && b.bouge())
    }

    /// La bille `i` peut-elle être posée en `p` ? (`casse` : seulement sous la ligne.)
    pub fn place_valable(&self, i: usize, p: V2, casse: bool) -> bool {
        let haut = if casse { LIGNE_CASSE } else { RAYON };
        (RAYON..=LARGEUR - RAYON).contains(&p.x)
            && (haut..=LONGUEUR - RAYON).contains(&p.y)
            && self.billes.iter().enumerate().all(|(j, b)| j == i || !b.en_jeu || (b.p - p).norme() >= DIAMETRE)
    }

    /// Repose la bille `i` à la place libre la plus proche de `p`.
    pub fn reposer(&mut self, i: usize, p: V2) {
        let mut place = p;
        'recherche: for anneau in 0..120 {
            let d = anneau as f64 * RAYON * 0.25;
            for k in 0..24 {
                let essai = p + V2::depuis_angle(k as f64 * std::f64::consts::TAU / 24.0) * d;
                if self.place_valable(i, essai, false) {
                    place = essai;
                    break 'recherche;
                }
            }
        }
        self.billes[i] = Bille::posee(place);
    }

    pub fn frapper(&mut self, tir: &Tir) {
        let dir = V2::depuis_angle(tir.angle);
        let b = &mut self.billes[0];
        b.v = dir * tir.vitesse;
        b.r = dir * (tir.vitesse * 1.25 * tir.effet.y);
        b.s = -1.25 * tir.vitesse * tir.effet.x;
    }

    /// Avance d'un pas, d'autant plus court que les billes vont vite, et rend sa durée.
    pub fn pas(&mut self, evts: &mut Vec<Evenement>) -> f64 {
        let vmax = self.billes.iter().filter(|b| b.en_jeu).map(|b| b.v.dot(b.v)).fold(0.0, f64::max).sqrt();
        let dt = (0.25 * RAYON / vmax.max(1e-6)).clamp(0.0004, 0.004);
        for b in self.billes.iter_mut().filter(|b| b.en_jeu && b.bouge()) {
            rouler(b, dt);
            b.p += b.v * dt;
        }
        self.chocs(dt, evts);
        for (i, b) in self.billes.iter_mut().enumerate().filter(|(_, b)| b.en_jeu && b.bouge()) {
            let p = b.p;
            let bord = p.x < RAYON || p.x > LARGEUR - RAYON || p.y < RAYON || p.y > LONGUEUR - RAYON;
            if !bord {
                continue;
            }
            for seg in SEGMENTS.iter() {
                rebondir(i, b, seg, dt, evts);
            }
            let sortie = b.p.x < -0.12 || b.p.x > LARGEUR + 0.12 || b.p.y < -0.12 || b.p.y > LONGUEUR + 0.12;
            let proche = (0..POCHES.len())
                .map(|k| (k, (b.p - POCHES[k].0).norme() - POCHES[k].1))
                .min_by(|x, y| x.1.total_cmp(&y.1));
            if let Some((poche, d)) = proche {
                if d < 0.0 || sortie {
                    evts.push(Evenement::Empochee { bille: i, poche, p: b.p, v: b.v });
                    *b = Bille::default();
                }
            }
        }
        dt
    }

    fn chocs(&mut self, dt: f64, evts: &mut Vec<Evenement>) {
        for i in 0..NB {
            if !self.billes[i].en_jeu {
                continue;
            }
            for j in i + 1..NB {
                let (mut a, mut b) = (self.billes[i], self.billes[j]);
                if !b.en_jeu || !(a.bouge() || b.bouge()) {
                    continue;
                }
                let d = b.p - a.p;
                let c = d.dot(d) - DIAMETRE * DIAMETRE;
                if c >= 0.0 {
                    continue;
                }
                let dv = b.v - a.v;
                let approche = d.dot(dv);
                if approche < 0.0 {
                    // Retour à l'instant exact du contact : sans cela, l'angle de
                    // départ des billes dépendrait du découpage du temps.
                    let vv = dv.dot(dv);
                    let tau = ((approche + (approche * approche - vv * c).sqrt()) / vv).min(dt);
                    a.p -= a.v * tau;
                    b.p -= b.v * tau;
                    let n = (b.p - a.p).unite();
                    let vn = (b.v - a.v).dot(n);
                    if vn < 0.0 {
                        let choc = n * (-vn * (1.0 + REBOND_BILLES) / 2.0);
                        a.v -= choc;
                        b.v += choc;
                        evts.push(Evenement::Choc { a: i, b: j, force: -vn });
                    }
                    a.p += a.v * tau;
                    b.p += b.v * tau;
                }
                let d = b.p - a.p;
                let reste = DIAMETRE - d.norme();
                if reste > 0.0 {
                    let n = d.unite() * (reste / 2.0);
                    a.p -= n;
                    b.p += n;
                }
                self.billes[i] = a;
                self.billes[j] = b;
            }
        }
    }

    /// Joue le coup jusqu'à l'arrêt des billes.
    pub fn simuler(&mut self, tir: &Tir) -> Compte {
        let mut compte = Compte::default();
        let mut evts = Vec::new();
        let mut t = 0.0;
        self.frapper(tir);
        while self.en_mouvement() && t < 30.0 {
            t += self.pas(&mut evts);
            evts.drain(..).for_each(|e| compte.noter(&e));
        }
        self.arreter();
        compte
    }

    /// Fige toutes les billes (fin d'un coup).
    pub fn arreter(&mut self) {
        for b in &mut self.billes {
            (b.v, b.r, b.s) = (V2::default(), V2::default(), 0.0);
        }
    }

    /// Que rencontre la blanche si elle part dans la direction `dir` ?
    pub fn viser(&self, dir: V2) -> Visee {
        let p = self.billes[0].p;
        let mut t = LARGEUR + LONGUEUR;
        let mut bille = None;
        for (i, b) in self.billes.iter().enumerate().skip(1).filter(|(_, b)| b.en_jeu) {
            if let Some(ti) = rayon_cercle(p, dir, b.p, DIAMETRE).filter(|&ti| ti < t) {
                t = ti;
                bille = Some(i);
            }
        }
        let bandes = SEGMENTS.iter().filter_map(|s| rayon_segment(p, dir, s));
        let poches = POCHES.iter().filter_map(|&(c, r)| rayon_cercle(p, dir, c, r));
        for ti in bandes.chain(poches) {
            if ti < t {
                t = ti;
                bille = None;
            }
        }
        Visee { arrivee: p + dir * t, bille }
    }

    /// Une bille peut-elle aller de `a` à `b` sans en toucher une autre ?
    pub fn passage_libre(&self, a: V2, b: V2, ignorees: [usize; 2]) -> bool {
        let trajet = Segment { a, b };
        self.billes.iter().enumerate().all(|(i, o)| {
            !o.en_jeu || ignorees.contains(&i) || (trajet.plus_proche(o.p) - o.p).norme() >= DIAMETRE * 1.01
        })
    }
}

/// Frottement du tapis : glissement jusqu'au roulement, puis roulement jusqu'à l'arrêt.
fn rouler(b: &mut Bille, dt: f64) {
    let glisse = b.v - b.r;
    let g = glisse.norme();
    let a = FROTTEMENT_GLISSE * G * dt;
    if g > 3.5 * a {
        let u = glisse * (1.0 / g);
        b.v -= u * a;
        b.r += u * (2.5 * a);
    } else {
        b.v -= glisse * (2.0 / 7.0);
        let vitesse = b.v.norme();
        let perte = FROTTEMENT_ROULE * G * dt;
        if vitesse <= perte {
            (b.v, b.r, b.s) = (V2::default(), V2::default(), 0.0);
            return;
        }
        b.v = b.v * (1.0 - perte / vitesse);
        b.r = b.v;
    }
    b.s -= b.s.clamp(-FREIN_EFFET * dt, FREIN_EFFET * dt);
}

fn rebondir(i: usize, b: &mut Bille, seg: &Segment, dt: f64, evts: &mut Vec<Evenement>) {
    let d = b.p - seg.plus_proche(b.p);
    let dist = d.norme();
    if dist >= RAYON {
        return;
    }
    let n = d.unite();
    let vn = b.v.dot(n);
    if vn < 0.0 {
        let tau = ((RAYON - dist) / -vn).min(dt);
        b.p -= b.v * tau;
        let rebond = (0.82 - 0.03 * -vn).max(0.6);
        // L'effet latéral accroche la bande et dévie la bille.
        let t = v2(n.y, -n.x);
        let limite = FROTTEMENT_BANDE * (1.0 + rebond) * -vn;
        let accroche = -((b.v.dot(t) + b.s) * (2.0 / 7.0)).clamp(-limite, limite);
        b.v += t * accroche - n * (vn * (1.0 + rebond));
        b.s += 2.5 * accroche;
        // La bande retourne une partie du roulement.
        let retour = b.v.dot(n) * 0.5 - b.r.dot(n);
        b.r += n * retour;
        b.p += b.v * tau;
        let contact = b.p - n * RAYON;
        let franche = (contact - seg.a).norme().min((contact - seg.b).norme()) > 0.05;
        evts.push(Evenement::Bande { bille: i, force: -vn, franche });
    }
    let d = b.p - seg.plus_proche(b.p);
    let reste = RAYON - d.norme();
    if reste > 0.0 {
        b.p += d.unite() * reste;
    }
}

/// Distance jusqu'au cercle le long du rayon (0 si l'on est déjà dedans et qu'on s'y enfonce).
fn rayon_cercle(p: V2, dir: V2, c: V2, r: f64) -> Option<f64> {
    let d = c - p;
    let le_long = d.dot(dir);
    let ecart2 = d.dot(d) - le_long * le_long;
    if le_long <= 0.0 || ecart2 >= r * r {
        return None;
    }
    Some((le_long - (r * r - ecart2).sqrt()).max(0.0))
}

/// Distance jusqu'au contact d'une bille avec une bande (nez et bouts arrondis).
fn rayon_segment(p: V2, dir: V2, s: &Segment) -> Option<f64> {
    let ab = (s.b - s.a).unite();
    let mut n = ab.perp();
    if (p - s.a).dot(n) < 0.0 {
        n = n * -1.0;
    }
    let vn = dir.dot(n);
    if vn < -1e-9 {
        let t = (RAYON - (p - s.a).dot(n)) / vn;
        let le_long = (p + dir * t - s.a).dot(ab);
        if t >= 0.0 && (0.0..=(s.b - s.a).norme()).contains(&le_long) {
            return Some(t);
        }
    }
    let bouts = [rayon_cercle(p, dir, s.a, RAYON), rayon_cercle(p, dir, s.b, RAYON)];
    bouts.into_iter().flatten().min_by(f64::total_cmp)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_PI_2, PI};

    fn vide() -> Table {
        let mut t = Table { billes: [Bille::default(); NB] };
        t.billes[0] = Bille::posee(v2(0.5, 1.5));
        t
    }

    fn tir(angle: f64, vitesse: f64, x: f64, y: f64) -> Tir {
        Tir { angle, vitesse, effet: v2(x, y) }
    }

    fn sans_chevauchement(t: &Table) -> bool {
        (0..NB).all(|i| (i + 1..NB).all(|j| {
            let (a, b) = (t.billes[i], t.billes[j]);
            !a.en_jeu || !b.en_jeu || (a.p - b.p).norme() > DIAMETRE - 1e-4
        }))
    }

    #[test]
    fn triangle_de_depart() {
        let mut n = 0;
        let t = Table::nouvelle(|k| { n += 7; n % k });
        assert!(sans_chevauchement(&t));
        assert!(t.billes.iter().all(|b| b.en_jeu));
        assert!((t.billes[8].p.x - 0.5).abs() < 0.001, "la 8 est au centre");
        assert!(!t.en_mouvement());
    }

    #[test]
    fn la_bille_roule_puis_s_arrete() {
        let mut t = vide();
        t.simuler(&tir(-FRAC_PI_2, 0.6, 0.0, 0.0));
        assert!(!t.en_mouvement());
        assert!((t.billes[0].p.x - 0.5).abs() < 1e-9);
        assert!((0.1..1.2).contains(&t.billes[0].p.y), "{:?}", t.billes[0].p);
    }

    /// Plein milieu : coulé, arrêt et rétro selon la hauteur du coup.
    #[test]
    fn coule_arret_retro() {
        let arrivee = |y: f64| {
            let mut t = vide();
            t.billes[1] = Bille::posee(v2(0.5, 1.2));
            t.simuler(&tir(-FRAC_PI_2, 1.5, 0.0, y));
            t.billes[0].p.y
        };
        let contact = 1.2 + DIAMETRE;
        assert!(arrivee(0.8) < contact - 0.1, "coulé : la blanche suit");
        // Frappée un peu bas, elle arrive sans rotation sur la bille : arrêt net.
        assert!((arrivee(-0.42) - contact).abs() < 0.03, "arrêt : la blanche reste ({})", arrivee(-0.42));
        assert!(arrivee(-1.0) > contact + 0.1, "rétro : la blanche revient");
    }

    /// L'effet latéral dévie le rebond du bon côté.
    #[test]
    fn effet_lateral() {
        let derive = |x: f64| {
            let mut t = vide();
            t.billes[0].p = v2(0.5, 0.6);
            t.simuler(&tir(-FRAC_PI_2, 1.2, x, 0.0));
            t.billes[0].p.x - 0.5
        };
        assert!(derive(1.0) > 0.03, "à droite : {}", derive(1.0));
        assert!(derive(-1.0) < -0.03);
        assert!(derive(0.0).abs() < 1e-9);
    }

    /// La bille visée part bien dans la direction annoncée par la visée.
    #[test]
    fn la_visee_dit_vrai() {
        for k in -9..=9 {
            let angle = -FRAC_PI_2 + k as f64 * 0.012;
            for vitesse in [0.8, 2.0, 6.0] {
                let mut t = vide();
                t.billes[3] = Bille::posee(v2(0.5, 1.1));
                let visee = t.viser(V2::depuis_angle(angle));
                assert_eq!(visee.bille, Some(3));
                let prevu = (t.billes[3].p - visee.arrivee).angle();
                t.frapper(&tir(angle, vitesse, 0.0, 0.0));
                let mut evts = Vec::new();
                while !evts.iter().any(|e| matches!(e, Evenement::Choc { .. })) {
                    t.pas(&mut evts);
                }
                let obtenu = t.billes[3].v.angle();
                assert!((obtenu - prevu).abs() < 0.004, "{k} {vitesse} : {obtenu} au lieu de {prevu}");
            }
        }
    }

    #[test]
    fn droit_dans_chaque_poche() {
        for (k, &(c, _)) in POCHES.iter().enumerate() {
            let mut t = vide();
            t.billes[0].p = v2(0.5, 1.0);
            let compte = t.simuler(&tir((c - t.billes[0].p).angle(), 1.5, 0.0, 0.0));
            assert_eq!(compte.empochees, vec![0], "poche {k}");
        }
        // Une bille qui longe la bande tombe aussi dans le coin.
        let mut t = vide();
        t.billes[0].p = v2(RAYON, 0.8);
        assert_eq!(t.simuler(&tir(-FRAC_PI_2, 1.5, 0.0, 0.0)).empochees, vec![0]);
    }

    /// Des coups dans tous les sens : rien ne sort, rien ne se superpose, tout s'arrête.
    #[test]
    fn tenue_generale() {
        for k in 0..400 {
            let mut n = k * 31;
            let mut t = Table::nouvelle(|m| { n = (n * 1103 + 12345) % 1_000_003; n % m });
            let compte = t.simuler(&tir(-FRAC_PI_2 + (k as f64 * 0.37).sin() * PI, 1.0 + (k % 60) as f64 * 0.1, 0.0, 0.0));
            assert!(!t.en_mouvement());
            let restantes = t.billes.iter().filter(|b| b.en_jeu).count();
            assert_eq!(restantes + compte.empochees.len(), NB, "une bille s'est perdue");
            assert!(sans_chevauchement(&t), "coup {k}");
            for b in t.billes.iter().filter(|b| b.en_jeu) {
                assert!(b.p.x > -0.05 && b.p.x < LARGEUR + 0.05 && b.p.y > -0.05 && b.p.y < LONGUEUR + 0.05);
            }
        }
    }
}
