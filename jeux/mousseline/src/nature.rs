//! Ce qui pousse sur l'île : arbres, sapins, buissons, rochers, fleurs et coquillages.

use crate::couleurs::*;
use crate::maths::grain;
use crate::toile::{Couleur, ENCRE, Image, mele, plein, tons};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Essence {
    Pommier,
    Poirier,
    Pecher,
    Cerisier,
    Chene,
    Sapin,
}

pub const ESSENCES: [Essence; 6] = [Essence::Pommier, Essence::Poirier, Essence::Pecher, Essence::Cerisier, Essence::Chene, Essence::Sapin];

/// Planche d'un arbre, et pied du tronc.
pub const ARBRE_L: i32 = 52;
pub const ARBRE_H: i32 = 66;
pub const ARBRE_PIED: (i32, i32) = (26, 60);

fn feuilles(e: Essence, s: Saison) -> Feuilles {
    match (e, s) {
        (Essence::Sapin, Saison::Hiver) => AIGUILLES_GIVREES,
        (Essence::Sapin, _) => AIGUILLES,
        (_, Saison::Hiver) => FEUILLES_GIVREES,
        (Essence::Cerisier | Essence::Pecher, Saison::Printemps) => FEUILLES_ROSES,
        (_, Saison::Printemps) => FEUILLES_TENDRES,
        (Essence::Pommier | Essence::Pecher, Saison::Automne) => FEUILLES_ORANGE,
        (Essence::Cerisier, Saison::Automne) => FEUILLES_ROUGES,
        (_, Saison::Automne) => FEUILLES_JAUNES,
        _ => FEUILLES_VERTES,
    }
}

fn tronc(i: &mut Image, x: i32, haut: i32, pied: i32, l: i32) {
    let t = [0xC79A78, 0xA97B63, 0x85604F + 0x000A];
    for y in haut..=pied {
        let evase = if y > pied - 2 { 2 } else { (y > pied - 5) as i32 };
        for k in -l - evase..=l + evase - 1 {
            let c = if k < -l / 2 { t[0] } else if k > l / 2 { t[2] } else { t[1] };
            i.point(x + k, y, c);
        }
    }
    for y in (haut + 3..pied - 2).step_by(4) {
        i.point(x - 1, y, t[2]);
        i.point(x, y + 1, t[2]);
    }
}

/// Dessine un arbre. `fruits` : les fruits encore accrochés (0 à 3).
pub fn arbre(e: Essence, s: Saison, fruits: u8, variante: u32) -> Image {
    let mut i = Image::new(ARBRE_L, ARBRE_H);
    let f = feuilles(e, s);
    let (x, pied) = ARBRE_PIED;
    if e == Essence::Sapin {
        tronc(&mut i, x, pied - 9, pied, 3);
        i.contour_doux();
        let mut c = Image::new(ARBRE_L, ARBRE_H);
        // Quatre jupes d'aiguilles, de bas en haut.
        for (n, (bas, haut, large)) in [(53, 34, 17), (43, 24, 14), (33, 14, 11), (23, 4, 8)].into_iter().enumerate() {
            for y in haut..=bas {
                let k = (y - haut) as f32 / (bas - haut) as f32;
                let demi = (k * large as f32).max(0.6);
                for px in x - 20..x + 20 {
                    let u = px as f32 + 0.5 - x as f32;
                    let dent = if y == bas { (px + n as i32).rem_euclid(4) < 2 } else if y == bas - 1 { (px + n as i32).rem_euclid(4) < 3 } else { true };
                    if u.abs() > demi || !dent {
                        continue;
                    }
                    let g = grain(px / 2, y / 2, 5 + variante);
                    let v = u / large as f32;
                    // La neige se pose sur ce que la jupe du dessus ne cache pas.
                    let decouvert = [43, 33, 23, 4][n];
                    let neige = s == Saison::Hiver && ((y - decouvert) as f32) < 3.0 + g * 3.5 + if n == 3 { 5.0 } else { 0.0 };
                    c.point(px, y, if neige { if v > 0.3 { 0xDCE8F6 } else { 0xFFFFFF } } else if k > 0.86 { f[3] } else if v < -0.28 && g > 0.35 { if s == Saison::Hiver { f[1] } else { f[0] } } else if v > 0.34 || g < 0.2 { f[2] } else { f[1] });
                }
            }
        }
        c.contour_doux();
        i.coller(&c, 0, 0);
        return i;
    }
    tronc(&mut i, x, 36, pied, 4);
    i.ligne((x - 2, 44), (x - 9, 36), 0xA97B63);
    i.ligne((x + 2, 45), (x + 9, 38), 0x85604F);
    i.contour_doux();
    let mut c = Image::new(ARBRE_L, ARBRE_H);
    let g = |n: i32| (grain(n, 3, variante) - 0.5) * 2.4;
    let touffes = match variante % 3 {
        0 => [(12.0, 30.0, 9.5), (40.0, 30.0, 9.5), (26.0, 34.0, 11.0), (17.0, 19.0, 11.0), (35.0, 19.0, 11.0), (26.0, 14.0, 11.5), (25.0, 25.0, 11.0)],
        1 => [(13.0, 32.0, 9.0), (39.0, 31.0, 10.0), (26.0, 34.0, 10.5), (15.0, 21.0, 10.5), (37.0, 20.0, 10.0), (28.0, 13.0, 10.5), (25.0, 24.0, 12.0)],
        _ => [(12.0, 28.0, 9.0), (40.0, 32.0, 9.0), (26.0, 35.0, 10.0), (18.0, 17.0, 11.5), (36.0, 21.0, 10.5), (25.0, 14.0, 11.0), (27.0, 26.0, 11.0)],
    };
    let touffes: Vec<_> = touffes.iter().enumerate().map(|(n, t)| (t.0 + g(n as i32), t.1 + g(n as i32 + 20), t.2)).collect();
    c.feuillage(&touffes, f, 40 + variante);
    c.contour_doux();
    i.coller(&c, 0, 0);
    for (n, (fx, fy)) in [(14, 26), (36, 24), (25, 32)].into_iter().enumerate() {
        if n < fruits as usize {
            let mut p = Image::new(12, 12);
            fruit(&mut p, e, 1, 1);
            i.coller(&p, fx - 5, fy - 5);
        }
    }
    i
}

/// Le fruit d'un arbre, dans une case de 10 pixels.
pub fn fruit(i: &mut Image, e: Essence, x: i32, y: i32) {
    let mut p = Image::new(i.w, i.h);
    let (fx, fy) = (x as f32, y as f32);
    match e {
        Essence::Poirier => {
            let t = tons(0xD9DE7A);
            p.boule(fx + 5.0, fy + 6.2, 3.3, 2.9, t);
            p.boule(fx + 5.0, fy + 3.6, 2.0, 2.0, t);
        }
        Essence::Pecher => {
            p.boule(fx + 5.0, fy + 5.4, 3.6, 3.4, tons(0xFFB59A));
            p.ligne((x + 5, y + 3), (x + 4, y + 7), 0xEF8F8A);
        }
        Essence::Cerisier => {
            p.boule(fx + 3.0, fy + 6.5, 2.1, 2.1, tons(0xE8637A));
            p.boule(fx + 7.0, fy + 7.0, 2.1, 2.1, tons(0xE8637A));
            p.ligne((x + 3, y + 4), (x + 5, y + 1), 0x7FA870);
            p.ligne((x + 6, y + 4), (x + 5, y + 1), 0x7FA870);
        }
        Essence::Chene => {
            p.boule(fx + 5.0, fy + 6.0, 2.6, 3.0, tons(0xDDA86C));
            p.galet(x + 2, y + 2, 6, 3, 0x9C7560);
        }
        Essence::Sapin => {
            p.boule(fx + 5.0, fy + 5.5, 3.0, 3.8, tons(0xB88868));
            for k in 0..3 {
                p.sur(x + 3 + k * 2, y + 4, 0x8B6353);
                p.sur(x + 4 + k * 2, y + 6, 0x8B6353);
                p.sur(x + 3 + k * 2, y + 8, 0x8B6353);
            }
        }
        Essence::Pommier => p.boule(fx + 5.0, fy + 5.6, 3.6, 3.4, tons(0xF07F7F)),
    }
    if matches!(e, Essence::Pommier | Essence::Poirier | Essence::Pecher) {
        p.point(x + 5, y + 1, 0x8B6353);
        p.rect(x + 6, y + 1, 2, 1, 0x93C987);
    }
    p.contour_doux();
    i.coller(&p, 0, 0);
}

pub fn souche() -> Image {
    let mut i = Image::new(24, 20);
    for y in 7..17 {
        for x in 4..20 {
            i.point(x, y, if x < 9 { 0xC79A78 } else if x > 15 { 0x85604F } else { 0xA97B63 });
        }
    }
    i.ovale(12.0, 7.0, 8.2, 3.6, 0xF0D3A8);
    i.forme(12.0, 7.0, 5.0, 2.2, 2.0, |u, v, _, _| (u.hypot(v) > 0.6).then_some(0xDDB68A));
    i.contour_doux();
    i
}

pub fn buisson(s: Saison, variante: u32) -> Image {
    let mut i = Image::new(32, 26);
    let f = match s {
        Saison::Printemps => FEUILLES_TENDRES,
        Saison::Ete => FEUILLES_VERTES,
        Saison::Automne => FEUILLES_ORANGE,
        Saison::Hiver => FEUILLES_GIVREES,
    };
    i.feuillage(&[(9.0, 16.0, 6.5), (23.0, 16.0, 6.5), (16.0, 13.0, 8.0), (16.0, 17.0, 6.0)], f, 80 + variante);
    i.contour_doux();
    // Hortensias, camélias : le buisson a toujours une couleur à lui.
    let c = [0xFFB3C8, 0xB9B4F2, 0xFFFDF2][variante as usize % 3];
    if s != Saison::Automne {
        for (x, y) in [(9, 13), (17, 9), (23, 15), (14, 18), (20, 20)] {
            i.rect(x, y, 2, 2, c);
            i.point(x - 1, y, mele(c, 0xFFFFFF, 0.5));
            i.point(x + 1, y + 1, mele(c, 0x8D6A9C, 0.3));
        }
    }
    i
}

pub fn rocher(s: Saison, variante: u32) -> Image {
    let mut i = Image::new(28, 24);
    let r = sol(s).roche;
    let k = variante as i32 % 2;
    for y in 4..22 {
        for x in 2..26 {
            let (u, v) = ((x as f32 - 13.5) / (10.5 - k as f32), (y as f32 - 14.0) / 8.5);
            if u.abs().powf(2.6) + v.abs().powf(2.2) > 1.0 + (grain(x / 3, y / 3, variante) - 0.5) * 0.35 {
                continue;
            }
            let l = -0.5 * u - 0.7 * v + (grain(x / 4, y / 3, variante + 9) - 0.5) * 0.4;
            i.point(x, y, if l > 0.45 { r[0] } else if l > -0.1 { r[1] } else if l > -0.55 { r[2] } else { r[3] });
        }
    }
    for (x, y) in if s == Saison::Hiver { vec![] } else { vec![(6, 17), (7, 18), (8, 17), (9, 18), (17, 9), (18, 9), (18, 10)] } {
        i.sur(x, y, 0xA3CF94);
    }
    if s == Saison::Hiver {
        for x in 0..28 {
            if let Some(y) = (0..24).find(|y| i.lire(x, *y) != 0) {
                for d in 0..2 + (grain(x / 2, 0, 3) * 2.5) as i32 {
                    i.sur(x, y + d, 0xFFFFFF);
                }
            }
        }
    }
    i.contour_doux();
    i
}

// ---------- Fleurs ----------

pub const NB_FLEURS: usize = 6;
pub const PETALES: [Couleur; NB_FLEURS] = [0xFFA9BE, 0xFFFDF4, 0x9DB4F2, 0xFFD45E, 0xFF9E7A, 0xC2A6EE];

/// Une fleur : pousse (0), bouton (1) ou épanouie (2).
pub fn fleur(espece: usize, age: u8) -> Image {
    let mut i = Image::new(16, 20);
    let (v, vf) = (0x8CCB84, 0x68A878);
    let t = tons(PETALES[espece]);
    if age == 0 {
        i.ligne((8, 18), (8, 15), vf);
        i.rect(5, 14, 3, 1, v);
        i.rect(9, 13, 3, 1, v);
        i.point(6, 13, v);
        i.point(11, 12, v);
        i.contour_doux();
        return i;
    }
    let haut = if age == 1 { 10 } else { 8 };
    i.ligne((8, 18), (8, haut), vf);
    i.ligne((7, 17), (4, 14), v);
    i.ligne((9, 17), (12, 13), v);
    i.point(5, 15, v);
    i.point(11, 15, v);
    let y = haut - 2;
    if age == 1 {
        i.galet(7, y, 3, 4, t[1]);
        i.point(8, y + 3, v);
        i.contour_doux();
        return i;
    }
    match espece {
        // Tulipe
        0 => {
            i.galet(5, y - 3, 7, 7, t[1]);
            i.point(8, y - 3, 0);
            i.gomme(8, y - 3);
            i.gomme(6, y - 3);
            i.gomme(10, y - 3);
            i.rect(6, y - 1, 1, 3, t[0]);
            i.rect(10, y - 1, 1, 4, t[2]);
        }
        // Marguerite, tournesol
        1 | 3 => {
            for (dx, dy) in [(0, -3), (2, -2), (3, 0), (2, 2), (0, 3), (-2, 2), (-3, 0), (-2, -2)] {
                i.rect(8 + dx - (dx > 0) as i32, y + dy - (dy > 0) as i32, 2, 2, if dx + dy > 1 { t[2] } else { t[1] });
            }
            let c = if espece == 1 { 0xFFCF5A } else { 0xA97B63 };
            i.galet(7, y - 1, 4, 4, c);
        }
        // Bleuet
        2 => {
            i.boule(8.5, y as f32 + 0.5, 4.0, 3.4, t);
            for (dx, dy) in [(-4, -2), (0, -4), (3, -3), (4, 0), (-4, 1)] {
                i.point(8 + dx, y + dy, t[1]);
            }
            i.rect(8, y, 2, 1, 0x6F7FCB);
        }
        // Coquelicot
        4 => {
            i.boule_carree(8.5, y as f32, 4.6, 3.6, 2.2, t);
            i.rect(7, y, 3, 2, 0x7A5262);
        }
        // Lavande
        _ => {
            for k in 0..5 {
                i.rect(7 - (k % 2), y - 5 + k * 2, 3, 2, t[(k as usize) % 3]);
            }
            i.rect(8, y - 6, 1, 1, t[0]);
        }
    }
    i.contour_doux();
    i
}

/// Touffe d'herbes hautes.
pub fn herbes(s: Saison) -> Image {
    let mut i = Image::new(16, 12);
    let h = sol(s).herbe;
    let (a, b) = if s == Saison::Hiver { (0xD9C9A8, 0xBFA98C) } else { (h[3], mele(h[3], 0x4F8A74, 0.35)) };
    for (x, haut, bout) in [(4, 5, 2), (7, 2, 6), (9, 3, 11), (12, 6, 14), (6, 5, 5)] {
        i.ligne((x, 11), (bout, haut), a);
        i.ligne((x + 1, 11), (bout, haut + 1), b);
    }
    i
}

// ---------- Coquillages ----------

pub const NB_COQUILLAGES: usize = 6;

pub fn coquillage(n: usize) -> Image {
    let mut i = Image::new(14, 14);
    match n {
        // Coque
        0 => {
            i.boule_carree(7.0, 7.5, 5.0, 4.4, 2.0, tons(0xFFE3CC));
            for k in -2..=2 {
                i.ligne((7, 11), (7 + k * 2, 4), 0xE8BFA4);
            }
        }
        // Bigorneau
        1 => {
            i.boule(7.0, 8.0, 4.6, 3.8, tons(0xC7B1DE));
            i.boule(5.0, 5.0, 2.8, 2.6, tons(0xB59BD2));
            i.point(4, 4, 0xEFE6F8);
            i.rect(8, 8, 3, 2, 0x8D7199);
        }
        // Étoile de mer
        2 => {
            let c = 0xFFA98C;
            for (x, y) in [(7, 1), (12, 5), (10, 11), (4, 11), (2, 5)] {
                i.ligne((7, 7), (x, y), c);
                i.ligne((6, 7), (x, y), c);
                i.ligne((7, 6), (x, y), c);
            }
            i.boule(7.0, 7.0, 3.0, 3.0, tons(c));
            for (x, y) in [(7, 4), (9, 6), (5, 6), (7, 8)] {
                i.point(x, y, 0xFFE0CC);
            }
        }
        // Conque
        3 => {
            i.boule(6.5, 6.0, 4.4, 3.6, tons(0xFFC4D2));
            i.boule(8.5, 9.0, 3.0, 2.8, tons(0xFFC4D2));
            i.point(3, 4, 0xFFFFFF);
            i.rect(6, 7, 4, 1, 0xE78CA6);
            i.point(11, 12, 0xFFC4D2);
        }
        // Corail
        4 => {
            let c = tons(0xF78F8F);
            for (a, b) in [((7, 12), (7, 4)), ((7, 9), (3, 5)), ((7, 8), (11, 4)), ((3, 5), (3, 2)), ((11, 4), (11, 1)), ((7, 4), (6, 1))] {
                i.ligne(a, b, c[1]);
                i.ligne((a.0 + 1, a.1), (b.0 + 1, b.1), c[2]);
            }
        }
        // Verre poli
        _ => {
            i.boule_carree(7.0, 7.5, 4.4, 3.6, 2.4, tons(0x9CDCC8));
            i.rect(5, 6, 2, 1, 0xFFFFFF);
        }
    }
    i.contour_doux();
    i
}

/// Feuille de nénuphar, avec ou sans fleur.
pub fn nenuphar(fleuri: bool) -> Image {
    let mut i = Image::new(18, 14);
    i.boule(9.0, 9.0, 7.0, 3.8, [0xB4E29C, 0x92CE8C, 0x74B482]);
    i.ligne((9, 9), (14, 6), 0x74B482);
    if fleuri {
        for (x, y) in [(6, 5), (8, 3), (10, 5), (7, 4), (9, 4)] {
            i.rect(x, y, 2, 3, if x < 9 { 0xFFE3EC } else { 0xFFBFD2 });
        }
        i.rect(8, 6, 2, 1, 0xFFE08A);
    }
    i
}

/// Panneau, ombre ronde sous un objet.
pub fn ombre(l: i32) -> Image {
    let h = (l / 3).max(3);
    let mut i = Image::new(l, h);
    i.ovale(l as f32 / 2.0, h as f32 / 2.0, l as f32 / 2.0, h as f32 / 2.0, plein(ENCRE));
    i
}
