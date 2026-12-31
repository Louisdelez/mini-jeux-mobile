//! Les cinq lieux de la maison : ce qu'on y voit, ce qu'on y touche, et d'où vient la lumière.

use crate::maths::grain;
use crate::meubles::*;
use crate::pompon::Allure;
use crate::temps::Saison;
use crate::toile::{Couleur, Image, mele};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lieu {
    Salon,
    Cuisine,
    Bain,
    Chambre,
    Jardin,
}

/// Dans l'ordre des boutons, et de gauche à droite dans la maison.
pub const LIEUX: [Lieu; 5] = [Lieu::Cuisine, Lieu::Bain, Lieu::Salon, Lieu::Chambre, Lieu::Jardin];

impl Lieu {
    pub fn rang(self) -> usize {
        LIEUX.iter().position(|l| *l == self).unwrap_or(0)
    }
}

/// Ce que l'on peut toucher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Coffre,
    Disque,
    Frigo,
    Lampe,
    Livres,
    Armoire,
    Veilleuse,
    Pot(u8),
    Nid,
    Boite,
}

/// La taille de la vue et ses repères.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cotes {
    pub w: i32,
    pub h: i32,
    pub cx: i32,
    /// Le bas du mur (ou de la clôture).
    pub mur: i32,
    /// Là où le pompon pose les pieds.
    pub sol: i32,
    /// Le haut des boutons de la page : rien d'utile en dessous.
    pub bas: i32,
}

impl Cotes {
    pub fn new(w: i32, h: i32, bas: i32) -> Cotes {
        let sol = ((h as f32 * 0.72) as i32).min(bas - 70);
        Cotes { w, h, cx: w / 2, mur: sol - (h as f32 * 0.09).clamp(26.0, 40.0) as i32, sol, bas }
    }
}

/// Le décor choisi : papier, sol et tapis de chaque pièce (salon, cuisine, bain, chambre).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decoration {
    pub papiers: [u8; 4],
    pub sols: [u8; 4],
    pub tapis: [u8; 2],
}

impl Decoration {
    pub const DEPART: Decoration = Decoration { papiers: [0, 1, 2, 3], sols: [0, 1, 2, 3], tapis: [0, 1] };

    /// Rang d'une pièce dans ces listes ; le jardin n'a pas de murs.
    pub fn piece(l: Lieu) -> Option<usize> {
        match l {
            Lieu::Salon => Some(0),
            Lieu::Cuisine => Some(1),
            Lieu::Bain => Some(2),
            Lieu::Chambre => Some(3),
            Lieu::Jardin => None,
        }
    }
}

/// Ce qui change dans le décor sans que le joueur l'ait choisi.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Etat {
    pub saison: Saison,
    pub lampe: bool,
    pub courrier: bool,
    pub oeuf: Option<u8>,
    pub portrait: Option<Allure>,
}

/// Un lieu, dessiné une fois pour toutes : seul ce qui bouge est refait à chaque image.
pub struct Fond {
    /// Percé là où l'on voit le ciel.
    pub image: Image,
    /// Fenêtres : x, y, largeur, hauteur.
    pub vues: Vec<[i32; 4]>,
    /// Lampes : x, y, rayon, force.
    pub lampes: Vec<(i32, i32, f32, f32)>,
    pub zones: Vec<(Zone, [i32; 4])>,
}

impl Fond {
    pub fn zone(&self, z: Zone) -> Option<[i32; 4]> {
        self.zones.iter().find(|(q, _)| *q == z).map(|(_, r)| *r)
    }

    /// Pose un meuble qu'on peut toucher.
    fn objet(&mut self, z: Zone, dessin: &Image, cx: i32, base: i32) {
        poser(&mut self.image, dessin, cx, base);
        self.zones.push((z, [cx - dessin.w / 2, base - dessin.h + 1, dessin.w, dessin.h]));
    }

    fn fenetre(&mut self, w: i32, h: i32, cadre: Couleur, ronde: bool, cx: i32, base: i32) {
        let (dessin, v) = fenetre(w, h, cadre, ronde);
        let (x, y) = (cx - dessin.w / 2, base - dessin.h + 1);
        // Perce le mur, puis pose le cadre.
        for j in 0..v[3] {
            for i in 0..v[2] {
                let (u, b) = (i as f32 + 0.5 - v[2] as f32 / 2.0, j as f32 + 0.5);
                let r = v[2] as f32 / 2.0;
                let dedans = if ronde { u.hypot(b - r) < r + 0.6 } else { b > r * 0.7 || (u / r).hypot((b - r * 0.7) / (r * 0.7)) < 1.04 };
                if dedans {
                    self.image.gomme(x + v[0] + i, y + v[1] + j);
                }
            }
        }
        self.image.coller(&dessin, x, y);
        self.vues.push([x + v[0], y + v[1], v[2], v[3]]);
    }
}

pub fn dresser(l: Lieu, q: &Cotes, deco: &Decoration, e: &Etat) -> Fond {
    let mut f = Fond { image: Image::new(q.w, q.h), vues: Vec::new(), lampes: Vec::new(), zones: Vec::new() };
    if let Some(n) = Decoration::piece(l) {
        murs(&mut f.image, q, deco.papiers[n], deco.sols[n]);
    }
    match l {
        Lieu::Salon => salon(&mut f, q, deco, e),
        Lieu::Cuisine => cuisine(&mut f, q),
        Lieu::Bain => bain(&mut f, q),
        Lieu::Chambre => chambre(&mut f, q, deco, e),
        Lieu::Jardin => jardin(&mut f, q, e),
    }
    f
}

fn murs(i: &mut Image, q: &Cotes, p: u8, s: u8) {
    for y in 0..q.h {
        for x in 0..q.w {
            let c = if y < q.mur - 7 {
                papier(p, x - q.cx, y - q.mur)
            } else if y < q.mur {
                // Plinthe.
                match q.mur - y {
                    7 => 0xFFFFFF,
                    1 => 0xD9C3CC,
                    2 => 0xEFDDE0,
                    _ => 0xFFF6F0,
                }
            } else {
                let c = sol(s, x - q.cx, y - q.mur);
                // L'ombre du mur.
                if y < q.mur + 3 { mele(c, 0x7A5A8C, 0.16) } else { c }
            };
            i.point(x, y, c);
        }
    }
}

/// Ombre au sol, sous un meuble.
fn ombre(i: &mut Image, cx: i32, y: i32, rx: f32) {
    let ry = (rx * 0.16).max(3.0);
    for j in -(ry as i32)..=ry as i32 {
        for k in -(rx as i32)..=rx as i32 {
            if (k as f32 / rx).hypot(j as f32 / ry) < 1.0 {
                let c = i.lire(cx + k, y + j);
                i.sur(cx + k, y + j, mele(c, 0x5B4C8C, 0.18));
            }
        }
    }
}

fn salon(f: &mut Fond, q: &Cotes, d: &Decoration, e: &Etat) {
    let (cx, m) = (q.cx, q.mur);
    let y = (m - 212).max(20);
    guirlande(&mut f.image, y, cx, 98);
    f.fenetre(74, 88, 0xFFF6EE, false, cx - 32, m - 74);
    for (dx, s) in [(-70, -1), (6, 1)] {
        poser(&mut f.image, &rideau(102, 0xF9B4C8, s), cx + dx, m - 66);
    }
    // La tringle.
    f.image.rect(cx - 84, m - 169, 104, 2, 0xC9906C);
    f.image.rect(cx - 86, m - 170, 3, 4, 0xFFD877);
    f.image.rect(cx + 19, m - 170, 3, 4, 0xFFD877);

    let portrait = e.portrait.map(|a| crate::pompon::dessiner(&Allure { chapeau: 0, ..a }, &crate::pompon::Pose::DEBOUT).rogner().0);
    poser(&mut f.image, &tableau(portrait.as_ref(), 0xD9F0F4), cx + 56, m - 122);
    poser(&mut f.image, &etagere(0), cx + 58, m - 74);

    // De quoi remplir les grands écrans.
    poser(&mut f.image, &bibliotheque(4), cx + 172, m + 4);
    poser(&mut f.image, &tableau(None, 0xFFE9D0), cx - 122, m - 120);
    ombre(&mut f.image, cx - 134, m + 9, 20.0);
    poser(&mut f.image, &plante(true), cx - 134, m + 10);
    f.fenetre(74, 88, 0xFFF6EE, false, cx - 200, m - 74);
    f.fenetre(74, 88, 0xFFF6EE, false, cx + 250, m - 74);
    poser(&mut f.image, &tapis(d.tapis[0]), cx, q.sol + 13);

    ombre(&mut f.image, cx + 58, m + 9, 31.0);
    poser(&mut f.image, &fauteuil(), cx + 58, m + 10);
    ombre(&mut f.image, cx + 112, m + 6, 13.0);
    poser(&mut f.image, &lampadaire(), cx + 112, m + 8);
    ombre(&mut f.image, cx - 16, m + 5, 20.0);
    let disque = tourne_disque();
    f.objet(Zone::Disque, &disque, cx - 14, m + 6);
    ombre(&mut f.image, cx - 66, m + 11, 25.0);
    f.objet(Zone::Coffre, &coffre(), cx - 66, m + 13);
    f.lampes.push((cx + 112, m - 72, 90.0, 0.9));
    for x in [-98, -49, 0, 49, 98] {
        f.lampes.push((cx + x, y + 8, 54.0, 0.42));
    }
    f.lampes.push((cx + 30, m - 30, 110.0, 0.5));
}

fn cuisine(f: &mut Fond, q: &Cotes) {
    let (cx, m) = (q.cx, q.mur);
    fanions(&mut f.image, (m - 214).max(18), cx);
    // Une frise sous le papier peint.
    for x in 0..q.w {
        for y in m - 62..m - 7 {
            let (u, v) = ((x - cx).rem_euclid(12), (y - m).rem_euclid(12));
            f.image.point(x, y, if u == 0 || v == 0 { 0xFFFBF4 } else if u == 11 || v == 11 { 0xFFDCCB } else { 0xFFE9DB });
        }
        f.image.rect(x, m - 65, 1, 3, if (x - cx).rem_euclid(6) < 3 { 0xF9B4C8 } else { 0xFFF6EE });
    }
    f.fenetre(56, 58, 0xFFF6EE, false, cx - 46, m - 90);
    poser(&mut f.image, &rideau(26, 0xFFE3A0, -1), cx - 66, m - 128);
    poser(&mut f.image, &rideau(26, 0xFFE3A0, 1), cx - 26, m - 128);
    poser(&mut f.image, &etagere(1), cx + 50, m - 116);
    poser(&mut f.image, &rampe(), cx + 130, m - 100);
    poser(&mut f.image, &rampe(), cx - 132, m - 100);
    ombre(&mut f.image, cx - 38, m + 6, 56.0);
    poser(&mut f.image, &cuisiniere(), cx - 42, m + 7);
    poser(&mut f.image, &plante(true), cx - 124, m + 8);
    poser(&mut f.image, &bibliotheque(3), cx - 184, m + 6);
    poser(&mut f.image, &bibliotheque(3), cx + 140, m + 6);
    poser(&mut f.image, &plante(true), cx + 190, m + 6);
    ombre(&mut f.image, cx + 68, m + 8, 22.0);
    f.objet(Zone::Frigo, &frigo(), cx + 68, m + 9);
    poser(&mut f.image, &suspension(0xF9B4C8, (m - 178).max(12)), cx + 8, (m - 178).max(12) + 25);
    f.lampes.push((cx + 8, (m - 160).max(26), 110.0, 0.95));
    f.lampes.push((cx - 66, m - 16, 46.0, 0.6));
}

fn bain(f: &mut Fond, q: &Cotes) {
    let (cx, m) = (q.cx, q.mur);
    // Une frise de vagues.
    for x in 0..q.w {
        let v = (((x - cx) as f32 * 0.30).sin() * 2.4) as i32;
        f.image.rect(x, m - 176 + v, 1, 4, 0xFFFFFF);
        f.image.rect(x, m - 170 + v, 1, 2, 0x8FD0DC);
    }
    f.fenetre(58, 58, 0xFFF6EE, true, cx - 44, m - 98);
    poser(&mut f.image, &miroir(), cx + 26, m - 104);
    poser(&mut f.image, &etagere(2), cx + 66, m - 66);
    poser(&mut f.image, &robinet(), cx + 62, m + 4);
    ombre(&mut f.image, cx - 80, m + 8, 17.0);
    poser(&mut f.image, &panier(), cx - 80, m + 9);
    poser(&mut f.image, &plante(true), cx + 118, m + 8);
    poser(&mut f.image, &bibliotheque(2), cx + 176, m + 8);
    poser(&mut f.image, &plante(false), cx - 130, m + 8);
    f.fenetre(58, 58, 0xFFF6EE, true, cx - 160, m - 98);
    f.lampes.push((cx, m - 120, 120.0, 0.85));
    f.lampes.push((cx, m - 10, 90.0, 0.5));
}

fn chambre(f: &mut Fond, q: &Cotes, d: &Decoration, e: &Etat) {
    let (cx, m) = (q.cx, q.mur);
    f.fenetre(62, 76, 0xFFF6EE, false, cx + 8, m - 92);
    for (dx, s) in [(-24, -1), (40, 1)] {
        poser(&mut f.image, &rideau(88, 0xC9BDF4, s), cx + dx, m - 86);
    }
    f.image.rect(cx - 38, m - 175, 92, 2, 0xC9906C);
    ombre(&mut f.image, cx - 72, m + 6, 27.0);
    f.objet(Zone::Armoire, &armoire(), cx - 70, m + 7);
    f.objet(Zone::Livres, &bibliotheque(3), cx + 76, m + 2);
    poser(&mut f.image, &plante(false), cx + 76, m - 83);
    f.objet(Zone::Veilleuse, &veilleuse(), cx - 62, m - 118);
    poser(&mut f.image, &tableau(None, 0xD9F0F4), cx - 130, m - 100);
    poser(&mut f.image, &plante(true), cx + 132, m + 6);
    poser(&mut f.image, &bibliotheque(4), cx - 170, m + 6);
    poser(&mut f.image, &plante(true), cx - 122, m + 8);
    f.fenetre(62, 76, 0xFFF6EE, false, cx + 180, m - 92);
    poser(&mut f.image, &tapis(d.tapis[1]), cx, q.sol + 26);
    // Le chevet, devant l'armoire.
    ombre(&mut f.image, cx + 78, q.sol + 1, 18.0);
    poser(&mut f.image, &chevet(), cx + 78, q.sol + 2);
    f.objet(Zone::Lampe, &champignon(e.lampe), cx + 78, q.sol - 26);
    if e.lampe {
        f.lampes.push((cx + 78, q.sol - 44, 118.0, 1.0));
        f.lampes.push((cx, m - 60, 130.0, 0.45));
    }
    f.lampes.push((cx - 62, m - 130, 40.0, 0.7));
    if !e.lampe {
        // Un rayon de lune, sur le lit.
        f.lampes.push((cx, q.sol - 26, 78.0, 0.5));
    }
}

/// Hauteur de la terre au fond du jardin.
fn colline(x: i32, n: i32) -> i32 {
    let k = x as f32;
    match n {
        0 => ((k * 0.021 + 1.0).sin() * 13.0 + (k * 0.047).sin() * 5.0) as i32,
        _ => ((k * 0.028 + 4.0).sin() * 9.0 + (k * 0.011).cos() * 8.0) as i32,
    }
}

fn jardin(f: &mut Fond, q: &Cotes, e: &Etat) {
    let (cx, m) = (q.cx, q.mur - 8);
    let v = verdure(e.saison);
    let hiver = e.saison == Saison::Hiver;
    f.vues.push([0, 0, q.w, m]);
    let i = &mut f.image;
    for x in 0..q.w {
        let (a, b) = (m - 58 - colline(x - cx, 0), m - 34 - colline(x - cx, 1));
        i.rect(x, a, 1, m - a, v.loin[0]);
        i.rect(x, b, 1, m - b, v.loin[1]);
    }
    // Des arbres tout petits, sur les collines.
    for k in 0..q.w / 9 {
        let x = k * 9 + (grain(k, 3, 1) * 7.0) as i32;
        let y = m - 33 - colline(x - cx, 1);
        let r = 4.0 + grain(k, 5, 1) * 3.0;
        i.ovale(x as f32, y as f32 - r + 2.0, r, r, mele(v.loin[1], v.feuilles[2], 0.45));
        i.ovale(x as f32 - 1.0, y as f32 - r + 1.0, r * 0.6, r * 0.6, mele(v.loin[1], v.feuilles[1], 0.5));
    }
    for y in m - 6..q.h {
        for x in 0..q.w {
            let k = grain((x - cx).div_euclid(2), y.div_euclid(2), 8);
            let nappe = ((x - cx) as f32 * 0.05 + (y as f32 * 0.09).sin() * 2.0).sin() + (y as f32 * 0.21).sin() * 0.6;
            let c = if k < 0.05 { v.herbe[2] } else if nappe > 0.75 { v.herbe[0] } else { v.herbe[1] };
            i.point(x, y, c);
        }
    }
    poser(i, &maisonnette(hiver), cx - 52, m + 3);
    poser(i, &arbre(&v, hiver), cx + 150, m + 16);
    poser(i, &arbre(&v, hiver), cx - 156, m + 12);
    cloture(i, m + 6, cx, hiver);
    // Le chemin, de la porte jusqu'à nous.
    for y in m + 4..q.h {
        let k = (y - m) as f32;
        let milieu = -52.0 + k * 0.62 - (k * 0.05).sin() * 6.0;
        let l = 7.0 + k * 0.15;
        for x in 0..q.w {
            let d = ((x - cx) as f32 - milieu).abs() + (grain(x / 2, y / 2, 2) - 0.5) * 3.0;
            if d < l {
                let g = grain(x / 3, y / 2, 6);
                i.point(x, y, if d > l - 1.4 { mele(v.herbe[2], 0xE2C49C, 0.4) } else if hiver { if g < 0.2 { 0xE4DCE4 } else { 0xF3EDEE } } else if g < 0.16 { 0xEBD0A8 } else { 0xF7E3C2 });
            }
        }
    }
    poser(i, &arbre(&v, hiver), cx + 76, m + 18);
    ombre(i, cx + 76, m + 17, 26.0);
    poser(i, &arbre(&v, hiver).couper(0, 0, 96, 126), cx + 76, m + 16);
    for (n, dx) in [-196, -110, -12, 26, 120, 210].into_iter().enumerate() {
        poser(i, &buisson(&v, n as u32 + 3), cx + dx, m + 9);
    }
    // Fleurs et brins d'herbe.
    for k in 0..q.w * (q.h - m) / 420 {
        let (x, y) = ((grain(k, 7, 3) * q.w as f32) as i32, m + 14 + (grain(k, 8, 3) * (q.h - m - 16) as f32) as i32);
        let libre = [(0, 0), (3, 0), (-2, 0)].iter().all(|(a, _)| v.herbe.iter().any(|h| crate::toile::plein(*h) == i.lire(x + a, y)));
        if !libre {
            continue;
        }
        if k % 3 == 0 {
            let t = v.fleurs[(grain(k, 9, 3) * 3.0) as usize % 3];
            for (a, b) in [(0, -1), (0, 1), (1, 0), (-1, 0)] {
                i.point(x + a, y + b, t);
            }
            i.point(x, y, if t == 0xFFD166 || t == 0xFFE08A { 0xF7A35C } else { 0xFFD877 });
        } else {
            for (a, h) in [(-1, 2), (0, 3), (2, 2)] {
                i.rect(x + a, y - h, 1, h, v.herbe[2]);
            }
        }
    }
    ombre(i, cx - 78, m + 33, 9.0);
    f.objet(Zone::Boite, &boite(e.courrier), cx - 78, m + 34);
    ombre(&mut f.image, cx + 74, q.sol + 1, 22.0);
    f.objet(Zone::Nid, &nid(e.oeuf), cx + 72, q.sol + 3);
    for (n, dx) in [-60, 0, 60].into_iter().enumerate() {
        ombre(&mut f.image, cx + dx, q.sol + 51, 18.0);
        let (w, h) = crate::objets::POT;
        f.zones.push((Zone::Pot(n as u8), [cx + dx - w / 2, q.sol + 52 - h, w, h]));
    }
    f.lampes.push((cx - 52, m - 18, 50.0, 0.8));
}
