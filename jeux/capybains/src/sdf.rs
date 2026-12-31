//! Pâte à modeler numérique : chaque objet est une fonction qui donne, pour un point de l'espace,
//! la distance à sa surface (négative à l'intérieur) et sa couleur. On fond les formes entre elles
//! puis `mailler` en tire un maillage lisse. Aucun fichier 3D dans le jeu.

use crate::maths::{V3, seuil, v3};

pub type Rvb = [f32; 3];

/// `0xRRVVBB` → composantes entre 0 et 1.
pub const fn rvb(c: u32) -> Rvb {
    [((c >> 16) & 255) as f32 / 255.0, ((c >> 8) & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]
}

pub fn melange(a: Rvb, b: Rvb, t: f32) -> Rvb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// Ce que vaut une forme en un point.
#[derive(Clone, Copy, Debug)]
pub struct Pt {
    /// Distance à la surface (négative à l'intérieur).
    pub d: f32,
    pub c: Rvb,
    /// Lueur : part de la couleur qui éclaire la nuit (lanternes, étoiles).
    pub e: f32,
}

pub fn pt(d: f32, couleur: u32) -> Pt {
    Pt { d, c: rvb(couleur), e: 0.0 }
}

impl Pt {
    pub fn lueur(self, e: f32) -> Pt {
        Pt { e, ..self }
    }

    /// Pose une forme contre une autre, avec une arête franche.
    pub fn ou(self, o: Pt) -> Pt {
        if o.d < self.d { o } else { self }
    }

    /// Fond deux formes l'une dans l'autre sur une largeur `k`.
    pub fn fondu(self, o: Pt, k: f32) -> Pt {
        let h = 0.5 + 0.5 * (self.d - o.d) / k;
        if h >= 1.0 {
            return o;
        } else if h <= 0.0 {
            return self;
        }
        // La couleur change plus vite que la forme : le raccord reste lisible.
        let t = ((h - 0.5) * 2.2 + 0.5).clamp(0.0, 1.0);
        Pt {
            d: self.d + (o.d - self.d) * h - k * h * (1.0 - h),
            c: melange(self.c, o.c, t),
            e: self.e + (o.e - self.e) * t,
        }
    }

    /// Creuse la forme avec la distance `d`, en arrondissant le bord sur une largeur `k`.
    pub fn creuse(self, d: f32, k: f32) -> Pt {
        let h = (0.5 - 0.5 * (self.d + d) / k).clamp(0.0, 1.0);
        Pt { d: self.d + (-d - self.d) * h + k * h * (1.0 - h), ..self }
    }

    /// Repeint la forme là où `m` vaut 1.
    pub fn peint(self, m: f32, couleur: u32) -> Pt {
        Pt { c: melange(self.c, rvb(couleur), m.clamp(0.0, 1.0)), ..self }
    }

    /// Tache ronde aux bords flous (joues roses, ventre clair…).
    pub fn tache(self, p: V3, centre: V3, r: f32, couleur: u32, force: f32) -> Pt {
        let m = 1.0 - seuil(r * 0.45, r, (p - centre).norme());
        self.peint(m * force, couleur)
    }
}

// ---------- Formes ----------

pub fn sphere(p: V3, r: f32) -> f32 {
    p.norme() - r
}

pub fn ellipsoide(p: V3, r: V3) -> f32 {
    let k0 = v3(p.x / r.x, p.y / r.y, p.z / r.z).norme();
    let k1 = v3(p.x / (r.x * r.x), p.y / (r.y * r.y), p.z / (r.z * r.z)).norme();
    if k1 < 1e-6 { -r.x.min(r.y).min(r.z) } else { k0 * (k0 - 1.0) / k1 }
}

/// Pavé aux arêtes arrondies ; `demi` : demi-dimensions, arrondi compris.
pub fn pave(p: V3, demi: V3, arrondi: f32) -> f32 {
    let q = v3(p.x.abs() - demi.x + arrondi, p.y.abs() - demi.y + arrondi, p.z.abs() - demi.z + arrondi);
    v3(q.x.max(0.0), q.y.max(0.0), q.z.max(0.0)).norme() + q.x.max(q.y).max(q.z).min(0.0) - arrondi
}

/// Boudin de `a` à `b`, de rayon `ra` à un bout et `rb` à l'autre.
pub fn boudin(p: V3, a: V3, b: V3, ra: f32, rb: f32) -> f32 {
    let (pa, ba) = (p - a, b - a);
    let h = (pa.scalaire(ba) / ba.scalaire(ba)).clamp(0.0, 1.0);
    (pa - ba * h).norme() - (ra + (rb - ra) * h)
}

/// Donne de l'épaisseur (`demi_h` de part et d'autre de y = 0) à un contour à plat.
pub fn galette(contour: f32, y: f32, demi_h: f32, arrondi: f32) -> f32 {
    let (a, b) = (contour + arrondi, y.abs() - demi_h + arrondi);
    a.max(b).min(0.0) + a.max(0.0).hypot(b.max(0.0)) - arrondi
}

pub fn cylindre(p: V3, r: f32, demi_h: f32, arrondi: f32) -> f32 {
    galette(p.x.hypot(p.z) - r, p.y, demi_h, arrondi)
}

/// Anneau couché à plat.
pub fn anneau(p: V3, grand: f32, petit: f32) -> f32 {
    (p.x.hypot(p.z) - grand).hypot(p.y) - petit
}

/// Cœur vu du dessus, la pointe vers l'avant (+z), haut de 1,1 pour 1,2 de large.
pub fn coeur(x: f32, z: f32) -> f32 {
    let (x, y) = (x.abs(), 0.55 - z);
    if y + x > 1.0 {
        return (x - 0.25).hypot(y - 0.75) - 0.353_553_4;
    }
    let m = 0.5 * (x + y).max(0.0);
    let d = (x * x + (y - 1.0) * (y - 1.0)).min((x - m) * (x - m) + (y - m) * (y - m)).sqrt();
    if x > y { d } else { -d }
}

/// Étoile à cinq branches bien dodues, de rayon 1, dressée dans le plan (x, y).
pub fn etoile(x: f32, y: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let a = (x.atan2(y) + PI / 5.0).rem_euclid(TAU / 5.0) - PI / 5.0;
    let r = x.hypot(y);
    // Bord d'une branche : le segment qui va de la pointe au creux.
    let (px, py) = (r * a.sin().abs(), r * a.cos());
    let (bx, by) = (0.52 * (PI / 5.0).sin(), 0.52 * (PI / 5.0).cos());
    let (dx, dy) = (bx, by - 1.0);
    let t = ((px * dx + (py - 1.0) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    let d = (px - dx * t).hypot(py - 1.0 - dy * t);
    if px * dy - (py - 1.0) * dx > 0.0 { -d } else { d }
}

// ---------- Maillage ----------

#[derive(Clone, Copy, Debug)]
pub struct Sommet {
    pub p: V3,
    pub n: V3,
    pub c: Rvb,
    pub e: f32,
    /// 1 à l'air libre, moins dans les creux.
    pub creux: f32,
}

#[derive(Default)]
pub struct Maillage {
    pub sommets: Vec<Sommet>,
    pub indices: Vec<u32>,
}

impl Maillage {
    /// Taille d'un sommet une fois rangé pour la carte graphique.
    pub const OCTETS: usize = 20;

    pub fn avec(mut self, autre: Maillage) -> Maillage {
        let base = self.sommets.len() as u32;
        self.sommets.extend(autre.sommets);
        self.indices.extend(autre.indices.iter().map(|i| i + base));
        self
    }

    /// Position (3 × f32), normale et lueur (4 × i8), couleur et creux (4 × u8).
    pub fn octets(&self) -> Vec<u8> {
        let mut o = Vec::with_capacity(self.sommets.len() * Self::OCTETS);
        let signe = |v: f32| (v.clamp(-1.0, 1.0) * 127.0).round() as i8 as u8;
        let part = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        for s in &self.sommets {
            for v in [s.p.x, s.p.y, s.p.z] {
                o.extend_from_slice(&v.to_le_bytes());
            }
            o.extend_from_slice(&[signe(s.n.x), signe(s.n.y), signe(s.n.z), signe(s.e)]);
            o.extend_from_slice(&[part(s.c[0]), part(s.c[1]), part(s.c[2]), part(s.creux)]);
        }
        o
    }
}

/// Pente de la forme en `p` : la direction qui s'en éloigne le plus vite.
pub fn normale(f: &dyn Fn(V3) -> Pt, p: V3, h: f32) -> V3 {
    let d = |x: f32, y: f32, z: f32| f(p + v3(x, y, z)).d;
    v3(d(h, 0.0, 0.0) - d(-h, 0.0, 0.0), d(0.0, h, 0.0) - d(0.0, -h, 0.0), d(0.0, 0.0, h) - d(0.0, 0.0, -h)).unitaire()
}

/// Transforme une forme en maillage (« surface nets » : un sommet par petite case traversée par la
/// surface, puis ramené dessus). `pas` : taille d'une case. `sol` : hauteur du sol sur lequel
/// l'objet est posé, pour assombrir doucement son pied.
pub fn mailler(min: V3, max: V3, pas: f32, sol: Option<f32>, f: &dyn Fn(V3) -> Pt) -> Maillage {
    let Some(mut s) = SEANCE.take() else {
        let mut e = Ebauche::new(min, max, pas);
        while !e.avancer(sol, f) {}
        return e.m;
    };
    // Dans un chantier : on reprend cette partie là où elle en était.
    let rang = s.rang;
    s.rang += 1;
    let mut sortie = Maillage::default();
    if s.livraison {
        sortie = std::mem::take(&mut s.chantier.finies[rang]);
    } else if rang >= s.chantier.finies.len() && !s.interrompue {
        let mut e = s.chantier.en_cours.take().unwrap_or_else(|| Ebauche::new(min, max, pas));
        loop {
            if e.avancer(sol, f) {
                s.chantier.finies.push(e.m);
                break;
            }
            if (s.horloge)() >= s.fin {
                s.interrompue = true;
                s.chantier.en_cours = Some(e);
                break;
            }
        }
    }
    SEANCE.set(Some(s));
    sortie
}

/// Un objet modelé peu à peu, quelques millisecondes par image : le jeu reste fluide pendant ce temps.
#[derive(Default)]
pub struct Chantier {
    /// Parties terminées (une par appel à `mailler`), et celle en cours.
    finies: Vec<Maillage>,
    en_cours: Option<Ebauche>,
}

struct Seance {
    chantier: Chantier,
    rang: usize,
    horloge: fn() -> f64,
    fin: f64,
    interrompue: bool,
    /// Tout est fini : `mailler` rend les parties, dans l'ordre.
    livraison: bool,
}

thread_local! {
    static SEANCE: std::cell::Cell<Option<Seance>> = const { std::cell::Cell::new(None) };
}

impl Chantier {
    /// Travaille jusqu'à l'heure `fin` et rend l'objet quand il est terminé. `construire` est rappelé
    /// à chaque séance, mais ce qui est déjà fait n'est pas refait.
    pub fn avancer(&mut self, horloge: fn() -> f64, fin: f64, construire: impl Fn() -> Maillage) -> Option<Maillage> {
        let seance = |chantier, livraison| {
            SEANCE.set(Some(Seance { chantier, rang: 0, horloge, fin, interrompue: false, livraison }));
            let m = construire();
            (m, SEANCE.take().expect("séance en cours"))
        };
        let (_, s) = seance(std::mem::take(self), false);
        if s.interrompue {
            *self = s.chantier;
            return None;
        }
        Some(seance(s.chantier, true).0)
    }
}

const COINS: [(usize, usize, usize); 8] =
    [(0, 0, 0), (1, 0, 0), (0, 1, 0), (1, 1, 0), (0, 0, 1), (1, 0, 1), (0, 1, 1), (1, 1, 1)];
const ARETES: [(usize, usize); 12] =
    [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)];

/// Un maillage en train de se faire, tranche par tranche.
struct Ebauche {
    min: V3,
    pas: f32,
    /// Nombre de points de la grille.
    n: (usize, usize, usize),
    /// Distances sur la grille, et sommet de chaque case.
    d: Vec<f32>,
    numero: Vec<u32>,
    m: Maillage,
    travail: Travail,
    /// Prochaine tranche.
    k: usize,
}

#[derive(Clone, Copy)]
enum Travail {
    Grille,
    Sommets,
    Facettes,
}

impl Ebauche {
    fn new(min: V3, max: V3, pas: f32) -> Ebauche {
        let compte = |a: f32, b: f32| ((b - a) / pas).ceil() as usize + 2;
        let n = (compte(min.x, max.x), compte(min.y, max.y), compte(min.z, max.z));
        let nb = n.0 * n.1 * n.2;
        Ebauche { min, pas, n, d: vec![0.0; nb], numero: vec![u32::MAX; nb], m: Maillage::default(), travail: Travail::Grille, k: 0 }
    }

    fn rang(&self, i: usize, j: usize, k: usize) -> usize {
        i + self.n.0 * (j + self.n.1 * k)
    }

    fn point(&self, i: usize, j: usize, k: usize) -> V3 {
        self.min + v3(i as f32, j as f32, k as f32) * self.pas
    }

    /// Avance d'une tranche. Vrai quand le maillage est fini.
    fn avancer(&mut self, sol: Option<f32>, f: &dyn Fn(V3) -> Pt) -> bool {
        match self.travail {
            Travail::Grille => {
                self.mesurer(f);
                if self.k >= self.n.2 {
                    (self.travail, self.k) = (Travail::Sommets, 0);
                }
            }
            Travail::Sommets => {
                self.placer(sol, f);
                self.k += 1;
                if self.k == self.n.2 - 1 {
                    (self.travail, self.k) = (Travail::Facettes, 0);
                }
            }
            Travail::Facettes => {
                self.relier();
                self.k += 1;
                return self.k == self.n.2 - 1;
            }
        }
        false
    }

    /// Distances sur la grille. Un bloc loin de la surface n'est évalué qu'en son centre.
    fn mesurer(&mut self, f: &dyn Fn(V3) -> Pt) {
        const BLOC: usize = 4;
        let (nx, ny, nz) = self.n;
        let demi = (BLOC as f32 - 1.0) * 0.5;
        let bk = self.k;
        for bj in (0..ny).step_by(BLOC) {
            for bi in (0..nx).step_by(BLOC) {
                let dc = f(self.point(bi, bj, bk) + v3(demi, demi, demi) * self.pas).d;
                let loin = dc.abs() > self.pas * BLOC as f32 * 1.9;
                for k in bk..(bk + BLOC).min(nz) {
                    for j in bj..(bj + BLOC).min(ny) {
                        for i in bi..(bi + BLOC).min(nx) {
                            let r = self.rang(i, j, k);
                            self.d[r] = if loin { dc } else { f(self.point(i, j, k)).d };
                        }
                    }
                }
            }
        }
        self.k += BLOC;
    }

    /// Un sommet dans chaque case traversée par la surface, puis ramené dessus.
    fn placer(&mut self, sol: Option<f32>, f: &dyn Fn(V3) -> Pt) {
        let (k, pas) = (self.k, self.pas);
        for j in 0..self.n.1 - 1 {
            for i in 0..self.n.0 - 1 {
                let v = COINS.map(|(a, b, c)| self.d[self.rang(i + a, j + b, k + c)]);
                let dedans = v.iter().filter(|x| **x < 0.0).count();
                if dedans == 0 || dedans == 8 {
                    continue;
                }
                let (mut somme, mut nb) = (V3::ZERO, 0.0);
                for (a, b) in ARETES {
                    if (v[a] < 0.0) != (v[b] < 0.0) {
                        let coin = |c: usize| v3(COINS[c].0 as f32, COINS[c].1 as f32, COINS[c].2 as f32);
                        somme += coin(a).vers(coin(b), v[a] / (v[a] - v[b]));
                        nb += 1.0;
                    }
                }
                let mut p = self.point(i, j, k) + somme * (pas / nb);
                let h = pas * 0.3;
                let mut n = normale(f, p, h);
                p -= n * f(p).d.clamp(-pas * 0.7, pas * 0.7);
                n = normale(f, p, h);
                let ici = f(p);
                let r = self.rang(i, j, k);
                self.numero[r] = self.m.sommets.len() as u32;
                self.m.sommets.push(Sommet { p, n, c: ici.c, e: ici.e, creux: creux(f, p, n, sol) });
            }
        }
    }

    /// Une facette par arête de la grille qui traverse la surface, tournée vers l'extérieur.
    fn relier(&mut self) {
        let k = self.k;
        for j in 0..self.n.1 - 1 {
            for i in 0..self.n.0 - 1 {
                let r = |a: usize, b: usize, c: usize| self.rang(a, b, c);
                let dedans = |a: usize, b: usize, c: usize| self.d[r(a, b, c)] < 0.0;
                let ici = dedans(i, j, k);
                let mut faces = [None; 3];
                if j > 0 && k > 0 && ici != dedans(i + 1, j, k) {
                    faces[0] = Some([r(i, j - 1, k - 1), r(i, j, k - 1), r(i, j, k), r(i, j - 1, k)]);
                }
                if i > 0 && k > 0 && ici != dedans(i, j + 1, k) {
                    faces[1] = Some([r(i - 1, j, k - 1), r(i - 1, j, k), r(i, j, k), r(i, j, k - 1)]);
                }
                if i > 0 && j > 0 && ici != dedans(i, j, k + 1) {
                    faces[2] = Some([r(i - 1, j - 1, k), r(i, j - 1, k), r(i, j, k), r(i - 1, j, k)]);
                }
                for face in faces.into_iter().flatten() {
                    let q = face.map(|c| self.numero[c]);
                    if q.contains(&u32::MAX) {
                        continue;
                    }
                    let q = if ici { q } else { [q[0], q[3], q[2], q[1]] };
                    self.m.indices.extend_from_slice(&[q[0], q[1], q[2], q[0], q[2], q[3]]);
                }
            }
        }
    }
}

/// Lumière qui arrive jusqu'à un point : on s'éloigne de la surface et on regarde si elle reste proche.
fn creux(f: &dyn Fn(V3) -> Pt, p: V3, n: V3, sol: Option<f32>) -> f32 {
    let (mut manque, mut poids) = (0.0, 1.0);
    for h in [0.05, 0.13, 0.27, 0.48] {
        let q = p + n * h;
        let d = f(q).d.min(sol.map_or(f32::MAX, |s| q.y - s));
        manque += poids * (h - d.clamp(0.0, h));
        poids *= 0.62;
    }
    (1.0 - 1.15 * manque).clamp(0.3, 1.0)
}

/// Tube fin le long d'une ligne : bouches, paupières, cordes et fils de guirlande.
pub fn tube(ligne: &[V3], rayon: f32, couleur: u32) -> Maillage {
    const COTES: usize = 6;
    let mut m = Maillage::default();
    let n = ligne.len();
    for (i, p) in ligne.iter().enumerate() {
        let sens = (ligne[(i + 1).min(n - 1)] - ligne[i.saturating_sub(1)]).unitaire();
        let appui = if sens.y.abs() > 0.9 { v3(1.0, 0.0, 0.0) } else { V3::HAUT };
        let a = appui.croix(sens).unitaire();
        let b = sens.croix(a);
        // Bouts arrondis : le tube se pince à ses extrémités.
        let r = if i == 0 || i == n - 1 { rayon * 0.45 } else { rayon };
        for c in 0..COTES {
            let (s, k) = (c as f32 / COTES as f32 * std::f32::consts::TAU).sin_cos();
            let normale = a * k + b * s;
            m.sommets.push(Sommet { p: *p + normale * r, n: normale, c: rvb(couleur), e: 0.0, creux: 1.0 });
        }
    }
    for i in 0..n.saturating_sub(1) {
        for c in 0..COTES {
            let (a, b) = ((i * COTES + c) as u32, (i * COTES + (c + 1) % COTES) as u32);
            let (c, d) = (a + COTES as u32, b + COTES as u32);
            m.indices.extend_from_slice(&[a, b, d, a, d, c]);
        }
    }
    m
}

/// Nappe d'eau : disque de rayon 1 déformé par `rayon(angle)`. Pour chaque sommet : x, y, z puis la
/// proximité du bord (0 au centre, 1 au bord).
pub fn nappe(rayon: &dyn Fn(f32) -> f32) -> (Vec<f32>, Vec<u32>) {
    const TOURS: usize = 8;
    const PARTS: usize = 56;
    let mut s = vec![0.0, 0.0, 0.0, 0.0];
    for t in 1..=TOURS {
        let k = t as f32 / TOURS as f32;
        for i in 0..PARTS {
            let a = i as f32 / PARTS as f32 * std::f32::consts::TAU;
            let r = rayon(a) * k;
            s.extend_from_slice(&[a.sin() * r, 0.0, a.cos() * r, k]);
        }
    }
    let rang = |t: usize, i: usize| (1 + (t - 1) * PARTS + i % PARTS) as u32;
    let mut ind = Vec::new();
    for i in 0..PARTS {
        ind.extend_from_slice(&[0, rang(1, i), rang(1, i + 1)]);
        for t in 1..TOURS {
            ind.extend_from_slice(&[rang(t, i), rang(t + 1, i), rang(t + 1, i + 1)]);
            ind.extend_from_slice(&[rang(t, i), rang(t + 1, i + 1), rang(t, i + 1)]);
        }
    }
    (s, ind)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn volume(m: &Maillage) -> f32 {
        m.indices
            .chunks(3)
            .map(|t| {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| m.sommets[i as usize].p);
                a.scalaire(b.croix(c)) / 6.0
            })
            .sum()
    }

    #[test]
    fn boule_lisse_et_fermee() {
        let m = mailler(v3(-1.2, -1.2, -1.2), v3(1.2, 1.2, 1.2), 0.1, None, &|p| pt(sphere(p, 1.0), 0xFFFFFF));
        for s in &m.sommets {
            assert!((s.p.norme() - 1.0).abs() < 0.004, "sommet hors de la surface : {}", s.p.norme());
            assert!(s.n.scalaire(s.p) > 0.99, "normale de travers");
        }
        // Volume positif : les facettes regardent toutes vers l'extérieur et la forme est fermée.
        let v = volume(&m);
        assert!((v - 4.18).abs() < 0.08, "volume {v}");
    }

    #[test]
    fn tube_tourne_vers_l_exterieur() {
        let m = tube(&[v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(0.0, 0.0, 2.0)], 0.2, 0);
        for t in m.indices.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| m.sommets[i as usize]);
            assert!((b.p - a.p).croix(c.p - a.p).scalaire(a.n + b.n + c.n) > 0.0);
        }
    }

    #[test]
    fn contours_signes() {
        assert!(coeur(0.0, 0.0) < 0.0 && coeur(0.0, 0.7) > 0.0 && coeur(0.7, 0.0) > 0.0);
        assert!(etoile(0.0, 0.0) < 0.0 && etoile(0.0, 0.95) < 0.0 && etoile(0.0, -0.8) > 0.0);
        assert!(etoile(0.0, 1.1) > 0.0);
    }
}
