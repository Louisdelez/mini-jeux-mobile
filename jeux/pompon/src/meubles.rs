//! Tout ce qui meuble la maison et le jardin. Chaque dessin est une petite image, posée par son milieu et
//! par sa base.

use crate::maths::grain;
use crate::temps::Saison;
use crate::toile::{Couleur, ENCRE, Image, lueur, mele, ton, tons, vitre};

const BOIS: Couleur = 0xE9BB90;
const BOIS_SOMBRE: Couleur = 0xC9906C;
const CREME: Couleur = 0xFFF6E8;

/// Une partie, dessinée à part puis entourée d'un trait.
fn piece(i: &mut Image, dessin: impl FnOnce(&mut Image)) {
    let mut c = Image::new(i.w, i.h);
    dessin(&mut c);
    c.contour_doux();
    i.coller(&c, 0, 0);
}

/// Une planche de face : clair en haut, ombre en bas et à droite.
fn bloc(c: &mut Image, x: i32, y: i32, w: i32, h: i32, teinte: Couleur) {
    let t = tons(teinte);
    c.galet(x, y, w, h, t[1]);
    c.rect(x + 1, y, w - 2, 1, t[0]);
    c.rect(x + 1, y + h - 1, w - 2, 1, t[2]);
    c.rect(x + w - 1, y + 1, 1, h - 2, t[2]);
}

pub fn poser(i: &mut Image, dessin: &Image, cx: i32, base: i32) {
    i.coller(dessin, cx - dessin.w / 2, base - dessin.h + 1);
}

// ---------- Murs et sols ----------

pub struct Article {
    pub nom: &'static str,
    pub prix: u32,
}

const fn article(nom: &'static str, prix: u32) -> Article {
    Article { nom, prix }
}

pub const PAPIERS: [Article; 10] = [
    article("Rayures pêche", 0),
    article("Vichy menthe", 0),
    article("Carreaux d’eau", 0),
    article("Ciel étoilé", 0),
    article("Pois guimauve", 30),
    article("Petits nuages", 40),
    article("Fleurettes", 40),
    article("Cœurs lavande", 50),
    article("Arcs-en-ciel", 60),
    article("Sous-bois", 60),
];

pub const SOLS: [Article; 7] = [
    article("Parquet miel", 0),
    article("Tomettes", 0),
    article("Damier d’eau", 0),
    article("Moquette lilas", 0),
    article("Damier rose", 35),
    article("Parquet crème", 35),
    article("Herbe douce", 50),
];

pub const TAPIS: [Article; 7] = [
    article("Rond pêche", 0),
    article("Nuage", 0),
    article("Marguerite", 30),
    article("Cœur", 35),
    article("Arc-en-ciel", 45),
    article("Lune", 45),
    article("Patte", 50),
];

/// La couleur du mur en (x, y) ; `x` est compté depuis le milieu de la pièce, `y` depuis la plinthe.
pub fn papier(n: u8, x: i32, y: i32) -> Couleur {
    let motif = |w: i32, h: i32| {
        // Un rang sur deux est décalé.
        let r = y.div_euclid(h);
        ((x + if r & 1 == 1 { w / 2 } else { 0 }).rem_euclid(w), y.rem_euclid(h))
    };
    let art = |u: i32, v: i32, dessin: &[&str]| dessin.get(v as usize).and_then(|l| l.as_bytes().get(u as usize)).is_some_and(|c| *c == b'#');
    match n {
        0 => match x.rem_euclid(16) {
            0..=7 => 0xFFEBD9,
            8 | 15 => 0xFFE4CE,
            _ => 0xFFDFC8,
        },
        1 => match ((x.div_euclid(6)) & 1, (y.div_euclid(6)) & 1) {
            (0, 0) => 0xF6FBEF,
            (1, 1) => 0xC9EAD3,
            _ => 0xE0F3E1,
        },
        2 => {
            let (u, v) = (x.rem_euclid(14), y.rem_euclid(14));
            if u == 0 || v == 0 {
                0xF4FBFA
            } else if u == 1 || v == 13 {
                0xD8F1F1
            } else if grain(x.div_euclid(14), y.div_euclid(14), 5) < 0.12 {
                0xA9DEE2
            } else {
                0xC6EAEC
            }
        }
        3 => {
            let (u, v) = motif(30, 26);
            if art(u - 12, v - 9, &["..#..", "..#..", "#####", ".###.", ".#.#."]) {
                0xFFEFB4
            } else if art(u - 3, v - 20, &[".#.", "###", ".#."]) || (u, v) == (24, 3) {
                0xC4B8EC
            } else {
                0x9C94D4
            }
        }
        4 => {
            let (u, v) = motif(18, 14);
            if art(u - 6, v - 4, &[".###.", "#####", "#####", "#####", ".###."]) { 0xFFF6F2 } else { 0xFFD0DC }
        }
        5 => {
            let (u, v) = motif(44, 26);
            if art(u - 8, v - 7, &["......####......", "...########.....", "..#############.", "################", "################"]) {
                if v > 10 { 0xEAF3FB } else { 0xFFFFFF }
            } else {
                0xBFE2F5
            }
        }
        6 => {
            let (u, v) = motif(26, 22);
            let coeur = u == 9 && v == 8;
            if coeur {
                0xFFD166
            } else if art(u - 7, v - 6, &[".##.#", "###.#", "..###", "##...", "##.##"]) || ((u - 9).abs() + (v - 8).abs() == 1) {
                if grain(x.div_euclid(26), y.div_euclid(22), 9) < 0.5 { 0xF79DB5 } else { 0xF7B27A }
            } else if art(u - 19, v - 16, &["#.#", ".#."]) {
                0x9BD0A0
            } else {
                0xFFF4E2
            }
        }
        7 => {
            let (u, v) = motif(22, 18);
            if art(u - 8, v - 6, &[".#.#.", "#####", "#####", ".###.", "..#.."]) { 0xF9B9D2 } else { 0xDCD0F7 }
        }
        8 => {
            let (u, v) = motif(40, 30);
            let d = (u as f32 - 19.5).hypot(v as f32 - 20.0);
            if v < 20 && d < 12.0 && d > 4.0 {
                [0xFFE3A0, 0xFFC4A8, 0xF9B4C8, 0xCDBDF2][((d - 4.0) / 2.0) as usize]
            } else if v >= 18 && v < 22 && ((u - 11).abs() < 4 || (u - 28).abs() < 4) {
                0xFFFFFF
            } else {
                0xE6F4F7
            }
        }
        _ => {
            let (u, v) = motif(28, 30);
            let l = (v - 4) / 2;
            if (4..20).contains(&v) && (u - 13).abs() <= l * 5 / 7 {
                if (v / 5) & 1 == 0 { 0xA9D3B0 } else { 0x9BC8A6 }
            } else if (20..24).contains(&v) && (u - 13).abs() < 2 {
                0xC9A58A
            } else {
                0xDDEBD2
            }
        }
    }
}

/// La couleur du sol en (x, y), `y` depuis la plinthe.
pub fn sol(n: u8, x: i32, y: i32) -> Couleur {
    // Les rangs s'élargissent en s'approchant.
    let rang = ((y as f32 / 6.0 + 1.0).sqrt() * 3.4) as i32;
    let bord = ((y as f32 - 1.0) / 6.0 + 1.0).max(0.0).sqrt() * 3.4;
    let joint = bord as i32 != rang;
    let parquet = |c: [Couleur; 3]| {
        let long = 46 + rang * 6;
        let dx = x + (grain(rang, 0, 8) * 40.0) as i32;
        let k = grain(dx.div_euclid(long), rang, 11);
        if joint || dx.rem_euclid(long) == 0 { c[2] } else if k < 0.3 { mele(c[1], c[0], 0.6) } else if k > 0.8 { mele(c[1], c[2], 0.35) } else { c[1] }
    };
    let damier = |a: Couleur, b: Couleur, trait_: Couleur| {
        // Les lignes se rejoignent au loin.
        let large = 17.0 + y as f32 * 0.20;
        let k = (x as f32 / large).floor() as i32;
        let ici = ((x as f32) / large).fract().abs() * large;
        if joint || ici < 0.9 { trait_ } else if (k + rang) & 1 == 0 { a } else { b }
    };
    match n {
        0 => parquet([0xF9D7AE, 0xF2C795, 0xE2AF7E]),
        1 => damier(0xF0B79A, 0xEBAA8C, 0xDD9A80),
        2 => damier(0xEFFAF8, 0xBFE4E8, 0xAED6DD),
        3 => {
            let k = grain(x / 2, y / 2, 4);
            if k < 0.16 { 0xB9ABE4 } else if k > 0.88 { 0xCFC4F2 } else { 0xC3B6EB }
        }
        4 => damier(0xFFF3F1, 0xFFCBD8, 0xF6BACA),
        5 => parquet([0xFFF6E6, 0xF9EAD3, 0xEBD6BC]),
        _ => {
            let k = grain(x / 2, y, 4);
            if k < 0.10 { 0x93CC8C } else if k > 0.92 { 0xC9EDAE } else { 0xAEDD9A }
        }
    }
}

/// Un tapis vu de côté : large et aplati.
pub fn tapis(n: u8) -> Image {
    let (w, h) = (132, 36);
    let mut i = Image::new(w, h);
    let (cx, cy) = (66.0, 17.0);
    piece(&mut i, |c| match n {
        0 => c.forme(cx, cy, 62.0, 15.0, 2.0, |u, v, _, _| {
            let d = u.hypot(v);
            Some(if d > 0.88 { 0xF7A98C } else if d > 0.62 { 0xFFE7D6 } else if d > 0.36 { 0xFFC3A8 } else { 0xFFEFE2 })
        }),
        1 => {
            for (x, y, rx, ry) in [(30.0, 20.0, 26.0, 11.0), (54.0, 14.0, 28.0, 13.0), (84.0, 13.0, 26.0, 12.0), (103.0, 20.0, 25.0, 11.0), (66.0, 22.0, 40.0, 11.0)] {
                c.ovale(x, y, rx, ry, 0xFFFFFF);
            }
            let plein = c.clone();
            c.teindre(|k, x, y| if plein.lire(x, y + 3) == 0 { 0xDCE6F6 } else { k });
        }
        2 => {
            for a in 0..12 {
                let (s, co) = (a as f32 * std::f32::consts::TAU / 12.0 + 0.2).sin_cos();
                c.ovale(cx + co * 42.0, cy + s * 9.6, 16.0, 5.6, if a & 1 == 0 { 0xFFFFFF } else { 0xF3EEF6 });
            }
            c.ovale(cx, cy, 24.0, 6.6, 0xFFD877);
            c.ovale(cx - 4.0, cy - 1.0, 15.0, 3.6, 0xFFE6A6);
        }
        3 => {
            for y in 0..h {
                for x in 0..w {
                    let (u, v) = ((x as f32 + 0.5 - cx) / 48.0, -(y as f32 + 0.5 - 15.0) / 13.5);
                    let k = (u * u + v * v - 1.0).powi(3) - u * u * v * v * v;
                    if k < 0.0 {
                        c.point(x, y, if k > -0.12 { 0xF58CA6 } else { 0xFFB3C6 });
                    }
                }
            }
        }
        4 => {
            for y in 0..h {
                for x in 0..w {
                    let d = ((x as f32 + 0.5 - cx) / 60.0).hypot((y as f32 - 31.0) / 28.0);
                    if d < 1.0 && y < 32 && d > 0.22 {
                        c.point(x, y, [0xFFF6E8, 0xCDBDF2, 0xB2DBF8, 0xB9E8CB, 0xFFE3A0, 0xFFB3C6][(d * 6.0).min(5.0) as usize]);
                    }
                }
            }
        }
        5 => c.forme(cx, cy, 54.0, 15.0, 2.0, |u, v, _, _| ((u - 0.42).hypot(v + 0.18) > 0.72).then_some(if u.hypot(v) > 0.88 { 0xF6CC77 } else { 0xFFE8A8 })),
        _ => {
            c.ovale(cx, cy + 4.0, 30.0, 10.0, 0xF7B594);
            for (dx, dy) in [(-40.0, -1.0), (-17.0, -9.0), (17.0, -9.0), (40.0, -1.0)] {
                c.ovale(cx + dx, cy + dy, 12.0, 5.4, 0xF7B594);
            }
            c.ovale(cx, cy + 4.0, 22.0, 6.4, 0xFFD3BC);
        }
    });
    i
}

// ---------- Fenêtres et lumières ----------

/// Un cadre de fenêtre ; le milieu reste vide, pour laisser voir le ciel. Renvoie aussi la vitre.
pub fn fenetre(w: i32, h: i32, cadre: Couleur, ronde: bool) -> (Image, [i32; 4]) {
    let mut i = Image::new(w + 8, h + 8);
    let t = tons(cadre);
    let dedans = |x: i32, y: i32, marge: f32| {
        let (u, v) = (x as f32 + 0.5 - 4.0 - w as f32 / 2.0, y as f32 + 0.5 - 4.0);
        let l = w as f32 / 2.0 - marge;
        if ronde {
            u.hypot(v - h as f32 / 2.0) < l
        } else {
            // Un arrondi en haut.
            let r = w as f32 / 2.0;
            u.abs() < l && v > marge && v < h as f32 - marge && (v > r * 0.7 || (u / l).hypot((v - r * 0.7) / (r * 0.7 - marge)) < 1.0)
        }
    };
    for y in 0..i.h {
        for x in 0..i.w {
            if dedans(x, y, 0.0) && !dedans(x, y, 4.0) {
                i.point(x, y, if x < w / 2 { t[0] } else { t[1] });
            }
        }
    }
    // Croisillons.
    for y in 0..i.h {
        for x in 0..i.w {
            let croix = (x - 4 - w / 2).abs() < 2 && x - 4 - w / 2 < 1 || (y - 4 - h / 2).abs() < 2 && y - 4 - h / 2 < 1;
            if croix && dedans(x, y, 4.0) {
                i.point(x, y, t[1]);
            }
        }
    }
    i.contour_doux();
    if !ronde {
        piece(&mut i, |c| bloc(c, 1, h + 2, w + 6, 5, cadre));
    }
    (i, [8, 8, w - 8, h - 8])
}

/// Un pan de rideau, tenu par une embrasse. `cote` : -1 à gauche, 1 à droite.
pub fn rideau(h: i32, teinte: Couleur, cote: i32) -> Image {
    let w = 26;
    let mut i = Image::new(w, h);
    piece(&mut i, |c| {
        let t = tons(teinte);
        for y in 1..h - 1 {
            let k = y as f32 / h as f32;
            let l = if k < 0.62 { 22.0 - (k / 0.62).powi(2) * 13.0 } else { 9.0 + ((k - 0.62) / 0.38).powf(0.7) * 6.0 };
            for d in 0..l as i32 {
                let pli = (d as f32 / l * 4.0 + k * 0.6).rem_euclid(1.0);
                let x = if cote < 0 { 1 + d } else { w - 2 - d };
                c.point(x, y, if (k - 0.62).abs() < 0.02 { 0xFFD877 } else if pli < 0.3 { t[0] } else if pli > 0.74 { t[2] } else { t[1] });
            }
        }
    });
    i
}

/// Guirlande lumineuse, d'un bord à l'autre de l'écran. Renvoie la place des ampoules.
pub fn guirlande(i: &mut Image, y: i32, cx: i32, pas: i32) -> Vec<(i32, i32)> {
    let mut v = Vec::new();
    let creux = |x: i32| {
        let k = (x - cx).rem_euclid(pas) as f32 / pas as f32;
        (4.0 * k * (1.0 - k) * 10.0) as i32
    };
    for x in 0..i.w {
        i.point(x, y + creux(x), 0x9A8296);
        if (x - cx).rem_euclid(pas / 4) == pas / 8 {
            v.push((x, y + creux(x) + 3));
        }
    }
    for (n, (x, y)) in v.iter().enumerate() {
        let c = [0xFFD877, 0xFFB3C6, 0xA8E0F0, 0xC9F0B8][n % 4];
        i.rect(*x, *y - 2, 2, 1, 0x9A8296);
        i.rect(*x - 1, *y - 1, 4, 3, lueur(c));
        i.rect(*x, *y + 2, 2, 1, lueur(c));
        i.point(*x, *y, lueur(0xFFFDF0));
    }
    v
}

pub fn fanions(i: &mut Image, y: i32, cx: i32) {
    for x in 0..i.w {
        let k = (x - cx).rem_euclid(98) as f32 / 98.0;
        let c = (4.0 * k * (1.0 - k) * 9.0) as i32;
        i.point(x, y + c, 0x9A8296);
        let u = (x - cx).rem_euclid(14);
        let teinte = [0xF9B4C8, 0xFFE3A0, 0xB9E8CB, 0xB2DBF8, 0xCDBDF2][(x - cx).div_euclid(14).rem_euclid(5) as usize];
        if (2..12).contains(&u) {
            let h = 9 - (u * 2 - 13).abs() * 3 / 4;
            i.rect(x, y + c + 1, 1, h.max(1), if u > 7 { mele(teinte, 0x7A5A8C, 0.12) } else { teinte });
        }
    }
}

pub fn lampadaire() -> Image {
    let mut i = Image::new(38, 98);
    piece(&mut i, |c| {
        c.rect(18, 26, 2, 66, BOIS_SOMBRE);
        c.ovale(19.0, 93.0, 10.0, 3.0, BOIS_SOMBRE);
    });
    piece(&mut i, |c| {
        for y in 2..28 {
            let l = 8.0 + (y - 2) as f32 * 0.36;
            for x in 0..38 {
                let u = (x as f32 + 0.5 - 19.0) / l;
                if u.abs() < 1.0 {
                    c.point(x, y, vitre(if u.abs() > 0.8 || y > 25 || y < 4 { 0xF9C98F } else if u < -0.2 { 0xFFF3CF } else { 0xFFE6AE }));
                }
            }
        }
    });
    i.rect(26, 28, 1, 9, 0x9A8296);
    i.rect(25, 37, 3, 2, 0xF58CA6);
    i
}

pub fn suspension(teinte: Couleur, corde: i32) -> Image {
    let mut i = Image::new(46, corde + 26);
    i.rect(22, 0, 2, corde, 0x9A8296);
    piece(&mut i, |c| {
        c.forme(23.0, corde as f32 + 18.0, 20.0, 18.0, 2.0, |u, v, _, _| (v < 0.0).then_some(tons(teinte)[ton(u, v + 0.3)]));
    });
    piece(&mut i, |c| c.ovale(23.0, corde as f32 + 19.0, 7.0, 4.0, vitre(0xFFF0B8)));
    i
}

// ---------- Salon ----------

pub fn fauteuil() -> Image {
    let mut i = Image::new(66, 60);
    let t = 0xA8D8C0;
    piece(&mut i, |c| {
        for x in [12, 50] {
            c.rect(x, 52, 4, 6, BOIS_SOMBRE);
        }
    });
    piece(&mut i, |c| c.boule_carree(33.0, 26.0, 24.0, 24.0, 2.8, tons(t)));
    piece(&mut i, |c| c.boule_carree(33.0, 42.0, 22.0, 8.0, 3.0, tons(mele(t, 0xFFFFFF, 0.25))));
    for x in [9.0, 57.0] {
        piece(&mut i, |c| c.boule_carree(x, 39.0, 8.0, 14.0, 2.6, tons(t)));
    }
    // Un coussin.
    piece(&mut i, |c| {
        c.boule_carree(34.0, 28.0, 10.0, 9.0, 3.4, tons(0xFFE3A0));
        c.lettres(31, 25, ".#.#.\n#####\n#####\n.###.\n..#..", |_| 0xF58CA6);
    });
    for (x, y) in [(24, 12), (33, 10), (42, 12)] {
        i.rect(x, y, 2, 2, mele(t, 0x7A5A8C, 0.3));
    }
    i
}

pub fn coffre() -> Image {
    let mut i = Image::new(50, 48);
    // Les jouets dépassent.
    piece(&mut i, |c| c.boule(15.0, 15.0, 8.0, 8.0, tons(0xFFC4A8)));
    piece(&mut i, |c| {
        c.boule(10.0, 8.0, 3.2, 3.2, tons(0xFFC4A8));
        c.boule(20.0, 8.0, 3.2, 3.2, tons(0xFFC4A8));
    });
    i.rect(12, 14, 2, 2, ENCRE);
    i.rect(17, 14, 2, 2, ENCRE);
    i.rect(14, 17, 2, 1, ENCRE);
    piece(&mut i, |c| {
        c.forme(34.0, 15.0, 8.5, 8.5, 2.0, |u, v, _, _| Some(if (v + u * 0.3).abs() < 0.28 { 0xFFF6E8 } else { tons(0x8FC7EE)[ton(u, v)] }));
    });
    piece(&mut i, |c| c.lettres(22, 3, "...##...\n...##...\n.######.\n########\n.######.\n..####..\n.##..##.", |_| 0xFFD877));
    piece(&mut i, |c| {
        bloc(c, 3, 22, 44, 23, 0xF9B4C8);
        c.rect(3, 29, 44, 1, 0xEB9AB2);
        c.rect(3, 37, 44, 1, 0xEB9AB2);
    });
    piece(&mut i, |c| bloc(c, 1, 19, 48, 6, 0xFFD0DC));
    piece(&mut i, |c| c.lettres(20, 30, "...##...\n...##...\n########\n.######.\n.######.\n.##..##.", |_| 0xFFF6E8));
    i
}

/// Une étagère et ce qu'on y pose.
pub fn etagere(n: u8) -> Image {
    let mut i = Image::new(64, 36);
    piece(&mut i, |c| bloc(c, 1, 29, 62, 4, BOIS));
    match n {
        0 => {
            for (x, h, t) in [(5, 18, 0xF9B4C8), (10, 21, 0xB2DBF8), (15, 16, 0xFFE3A0), (20, 19, 0xCDBDF2)] {
                piece(&mut i, |c| {
                    bloc(c, x, 28 - h, 4, h, t);
                    c.rect(x, 28 - h + 3, 4, 1, CREME);
                });
            }
            piece(&mut i, |c| bloc(c, 34, 20, 10, 8, 0xF0A07E));
            piece(&mut i, |c| c.feuillage(&[(36.0, 14.0, 5.0), (43.0, 13.0, 5.0), (39.0, 9.0, 5.0)], [0xB9E8A8, 0xA0DA94, 0x86CB82, 0x66AE76], 2));
            // Un petit œuf souvenir.
            piece(&mut i, |c| {
                c.boule(55.0, 22.0, 5.0, 6.4, tons(0xFFF6E8));
                c.ovale(53.0, 20.0, 1.4, 1.4, 0xFFC4A8);
                c.ovale(57.0, 24.0, 1.6, 1.4, 0xFFC4A8);
            });
        }
        1 => {
            for (x, t, b) in [(6, 0xF7A98C, 0xC9906C), (20, 0xFFE3A0, 0xF58CA6), (34, 0xC9A0D8, 0x8FC7EE)] {
                piece(&mut i, |c| {
                    c.galet(x, 14, 11, 14, 0xE8F6F8);
                    c.rect(x + 1, 18, 9, 9, t);
                    c.rect(x + 1, 18, 2, 9, mele(t, 0xFFFFFF, 0.4));
                });
                piece(&mut i, |c| bloc(c, x + 1, 11, 9, 3, b));
            }
            piece(&mut i, |c| {
                c.boule_carree(54.0, 22.5, 5.0, 5.5, 3.0, tons(0xFFC4D2));
            });
            i.lettres(52, 20, "#.#\n###\n.#.", |_| 0xFFFDF6);
        }
        _ => {
            for (y, t) in [(24, 0xFFC4D2), (19, 0xFFF6E8), (14, 0xB2DBF8)] {
                piece(&mut i, |c| {
                    c.boule_carree(15.0, y as f32 + 2.0, 12.0, 2.6, 4.0, tons(t));
                });
            }
            for (x, h, t) in [(34, 13, 0xB9E8CB), (43, 10, 0xFFE3A0)] {
                piece(&mut i, |c| bloc(c, x, 28 - h, 7, h, t));
                piece(&mut i, |c| bloc(c, x + 2, 25 - h, 3, 3, CREME));
            }
            piece(&mut i, |c| c.feuillage(&[(56.0, 22.0, 4.0), (54.0, 16.0, 3.4), (58.0, 13.0, 3.0)], [0xB9E8A8, 0xA0DA94, 0x86CB82, 0x66AE76], 6));
        }
    }
    i
}

/// Un tableau ; le portrait qu'on y met est cadré sur la frimousse.
pub fn tableau(portrait: Option<&Image>, fond: Couleur) -> Image {
    let mut i = Image::new(34, 32);
    piece(&mut i, |c| bloc(c, 1, 1, 32, 30, BOIS));
    i.rect(4, 4, 26, 24, fond);
    match portrait {
        Some(p) => {
            for y in 0..24 {
                for x in 0..26 {
                    let k = p.lire(p.w / 2 - 13 + x, y + p.h - 30);
                    if k != 0 {
                        i.point(4 + x, 4 + y, k);
                    }
                }
            }
        }
        None => {
            i.ovale(24.0, 10.0, 3.0, 3.0, 0xFFE3A0);
            for x in 0..26 {
                let h = 7 + ((x as f32 * 0.28).sin() * 3.0) as i32;
                i.rect(4 + x, 28 - h, 1, h, 0xA9D88E);
                let h = 4 + ((x as f32 * 0.35 + 2.0).sin() * 2.0) as i32;
                i.rect(4 + x, 28 - h, 1, h, 0x86CB82);
            }
        }
    }
    i.rect(4, 4, 26, 1, mele(fond, ENCRE, 0.2));
    i
}

pub fn plante(haute: bool) -> Image {
    let h = if haute { 74 } else { 44 };
    let mut i = Image::new(48, h);
    let base = h as f32;
    piece(&mut i, |c| {
        let n = if haute { 9 } else { 7 };
        for k in 0..n {
            let a = -1.57 + (k as f32 / (n - 1) as f32 - 0.5) * 2.5;
            let l = (base - 26.0) * (1.0 - (a + 1.57).abs() * 0.24);
            for q in 0..l as i32 {
                let p = q as f32 / l;
                let (x, y) = (24.0 + a.cos() * q as f32 * 0.8, base - 18.0 + a.sin() * q as f32 + p * p * 10.0 * (a + 1.57).abs());
                let r = 1.0 + (p * 3.1).sin() * 3.4;
                c.ovale(x, y, r, r, if k & 1 == 0 { 0x86CB82 } else { 0xA0DA94 });
            }
        }
    });
    piece(&mut i, |c| {
        for y in 0..15 {
            let l = 10 - y / 5;
            c.rect(24 - l, h - 17 + y, l * 2, 1, if y < 3 { 0xFFE0C8 } else { 0xF7B594 });
        }
    });
    i
}

pub fn bibliotheque(etages: i32) -> Image {
    let (w, h) = (54, etages * 26 + 8);
    let mut i = Image::new(w, h);
    piece(&mut i, |c| bloc(c, 1, 1, w - 2, h - 2, BOIS));
    for e in 0..etages {
        let y = 5 + e * 26;
        i.rect(5, y, w - 10, 21, mele(BOIS_SOMBRE, ENCRE, 0.12));
        i.rect(5, y, w - 10, 2, mele(BOIS_SOMBRE, ENCRE, 0.35));
        let mut x = 6;
        let mut n = 0;
        while x < w - 12 {
            let k = grain(n, e, 21);
            let (l, t) = (3 + (k * 2.6) as i32, 12 + (grain(n, e, 5) * 6.0) as i32);
            if k < 0.13 && x < w - 20 {
                // Un bibelot à la place d'un livre.
                i.boule(x as f32 + 5.0, y as f32 + 15.5, 4.6, 5.0, tons([0xFFE3A0, 0xF9B4C8, 0xB9E8CB][(e % 3) as usize]));
                x += 12;
            } else {
                let c = [0xF9B4C8, 0xFFE3A0, 0xB2DBF8, 0xCDBDF2, 0xB9E8CB, 0xFFC4A8][(grain(n, e, 33) * 6.0) as usize % 6];
                i.rect(x, y + 21 - t, l, t, c);
                i.rect(x + l - 1, y + 21 - t, 1, t, mele(c, 0x7A5A8C, 0.25));
                i.rect(x, y + 24 - t, l - 1, 1, mele(c, 0xFFFFFF, 0.6));
                x += l + (n % 4 == 3) as i32;
            }
            n += 1;
        }
    }
    i
}

/// Un tourne-disque sur son petit meuble.
pub fn tourne_disque() -> Image {
    let mut i = Image::new(44, 50);
    piece(&mut i, |c| {
        c.rect(6, 40, 3, 9, BOIS_SOMBRE);
        c.rect(35, 40, 3, 9, BOIS_SOMBRE);
    });
    piece(&mut i, |c| bloc(c, 3, 26, 38, 16, BOIS));
    i.rect(6, 29, 15, 10, mele(BOIS, ENCRE, 0.12));
    i.rect(23, 29, 15, 10, mele(BOIS, ENCRE, 0.12));
    i.rect(18, 33, 2, 2, 0xFFD877);
    i.rect(24, 33, 2, 2, 0xFFD877);
    piece(&mut i, |c| bloc(c, 7, 19, 30, 7, 0xF9B4C8));
    piece(&mut i, |c| c.ovale(20.0, 18.0, 10.0, 2.4, 0x6B5768));
    i.ovale(20.0, 18.0, 3.0, 1.0, 0xFFD877);
    piece(&mut i, |c| {
        c.boule(33.0, 9.0, 7.0, 7.0, tons(0xFFD877));
        c.ovale(34.0, 9.5, 3.6, 3.6, 0xE9A94F);
        c.rect(31, 14, 2, 5, 0xE9A94F);
    });
    i
}

// ---------- Cuisine ----------

pub fn frigo() -> Image {
    let mut i = Image::new(44, 92);
    piece(&mut i, |c| {
        c.rect(8, 88, 5, 3, ENCRE);
        c.rect(31, 88, 5, 3, ENCRE);
    });
    piece(&mut i, |c| c.boule_carree(22.0, 45.0, 20.0, 43.5, 7.0, [0xD6F5E4, 0xB4E6CB, 0x9BCFB8]));
    i.rect(3, 34, 38, 1, 0x7FB9A0);
    i.rect(3, 35, 38, 1, 0xDDF8EA);
    for (y, h) in [(20, 10), (42, 15)] {
        piece(&mut i, |c| bloc(c, 34, y, 3, h, CREME));
    }
    // Aimants et dessin.
    i.lettres(9, 12, ".#.#.\n#####\n#####\n.###.\n..#..", |_| 0xF58CA6);
    i.lettres(18, 17, "..#..\n#####\n.###.\n.#.#.", |_| 0xFFD877);
    i.rect(8, 46, 17, 19, CREME);
    i.rect(8, 64, 17, 1, 0xE6D8DC);
    i.rect(15, 45, 3, 2, 0x8FC7EE);
    i.lettres(11, 51, "#.......#\n.#######.\n#.#...#.#\n#...#...#\n.#######.\n.#.....#.", |_| 0xF7A98C);
    i
}

/// Meubles bas avec évier ou four, longs de `w`.
pub fn cuisiniere() -> Image {
    let mut i = Image::new(110, 78);
    // Bouilloire et casserole.
    piece(&mut i, |c| {
        c.rect(16, 13, 10, 2, BOIS_SOMBRE);
        c.rect(15, 14, 2, 4, BOIS_SOMBRE);
        c.rect(25, 14, 2, 4, BOIS_SOMBRE);
        c.boule_carree(21.0, 25.0, 9.5, 8.0, 2.4, tons(0x8FC7EE));
        for k in 0..6 {
            c.rect(30 + k, 24 - k, 2, 3, 0x8FC7EE);
        }
    });
    piece(&mut i, |c| {
        bloc(c, 38, 23, 19, 10, 0xFFE3A0);
        c.rect(35, 25, 3, 2, 0xE9BE72);
        c.rect(57, 25, 3, 2, 0xE9BE72);
    });
    piece(&mut i, |c| bloc(c, 37, 20, 21, 3, 0xFFF0C4));
    i.rect(46, 18, 3, 2, 0xE9BE72);
    // Le plan de travail.
    piece(&mut i, |c| bloc(c, 2, 38, 58, 38, 0xFFE4DA));
    piece(&mut i, |c| bloc(c, 60, 38, 48, 38, 0xFFF1E4));
    piece(&mut i, |c| bloc(c, 0, 33, 110, 6, BOIS));
    // Four.
    for (n, x) in [8, 17, 26, 46].into_iter().enumerate() {
        i.ovale(x as f32 + 2.0, 43.5, 2.2, 2.2, if n == 3 { 0xF58CA6 } else { 0xFFFDF6 });
    }
    piece(&mut i, |c| bloc(c, 9, 50, 44, 21, 0xC98F7E));
    i.rect(12, 53, 38, 15, vitre(0xF7B06A));
    i.rect(12, 53, 38, 4, vitre(0xE99A62));
    i.ovale(31.0, 64.0, 9.0, 4.0, vitre(0xFFD28C));
    i.rect(12, 67, 38, 1, vitre(0xC98050));
    piece(&mut i, |c| bloc(c, 15, 47, 32, 2, CREME));
    // Placards.
    for x in [63, 85] {
        i.rect(x, 43, 20, 29, 0xF3DCCB);
        i.rect(x + 1, 44, 18, 27, 0xFFF6EC);
        i.lettres(x + 7, 54, ".#.#.\n#####\n.###.\n..#..", |_| 0xF9B4C8);
    }
    i.rect(81, 47, 2, 5, 0xFFD877);
    i.rect(86, 47, 2, 5, 0xFFD877);
    // Un bouquet et une planche.
    piece(&mut i, |c| bloc(c, 72, 22, 9, 11, 0xCFEAFB));
    piece(&mut i, |c| {
        for (x, y, t) in [(71.0, 14.0, 0xF9B4C8), (77.0, 10.0, 0xFFD877), (83.0, 14.0, 0xCDBDF2), (77.0, 17.0, 0xFFF6E8)] {
            c.ovale(x, y, 3.8, 3.6, t);
        }
    });
    for (x, y) in [(71, 14), (77, 10), (83, 14), (77, 17)] {
        i.rect(x - 1, y - 1, 2, 2, 0xF7A35C);
    }
    piece(&mut i, |c| c.boule_carree(98.0, 25.0, 6.0, 8.0, 3.0, tons(BOIS_SOMBRE)));
    i.ovale(98.0, 20.0, 1.2, 1.2, 0x9A6B52);
    i
}

/// La rampe où pendent les casseroles.
pub fn rampe() -> Image {
    let mut i = Image::new(70, 32);
    piece(&mut i, |c| bloc(c, 1, 2, 68, 3, BOIS_SOMBRE));
    for (x, t, r) in [(13.0, 0xF7A98C, 7.0), (34.0, 0xFFE3A0, 8.0), (55.0, 0xB2DBF8, 6.0)] {
        i.rect(x as i32, 5, 1, 5, 0x9A8296);
        piece(&mut i, |c| {
            c.rect(x as i32 - 1, 8, 3, 7, 0xC98F7E);
            c.boule(x + 0.5, 15.0 + r * 0.9, r, r * 0.95, tons(t));
        });
        i.ovale(x + 0.5, 15.0 + r * 0.9, r * 0.6, r * 0.55, mele(t, 0x7A5A8C, 0.18));
    }
    i
}

/// La table basse, devant le pompon.
pub fn table() -> Image {
    let mut i = Image::new(96, 34);
    piece(&mut i, |c| {
        for x in [16, 74] {
            c.rect(x, 14, 6, 18, BOIS_SOMBRE);
        }
    });
    piece(&mut i, |c| {
        c.forme(48.0, 12.0, 46.0, 9.0, 2.6, |u, v, x, y| {
            let vichy = (x.div_euclid(5) & 1) + (y.div_euclid(3) & 1);
            Some(if u.abs() > 0.9 || v > 0.72 { 0xF79DB5 } else { [0xFFF8F4, 0xFFDDE4, 0xFFC4D2][vichy as usize] })
        });
        // La nappe retombe.
        for x in 6..90 {
            let h = 5 + ((x as f32 * 0.42).sin() * 2.0) as i32;
            c.rect(x, 18, 1, h, if x / 5 & 1 == 0 { 0xFFC4D2 } else { 0xFFE4EA });
        }
    });
    piece(&mut i, |c| {
        c.ovale(48.0, 11.0, 17.0, 4.6, 0xFFFFFF);
        c.ovale(48.0, 11.0, 12.0, 3.0, 0xE6F0F8);
    });
    i
}

// ---------- Salle de bain ----------

/// La baignoire, en deux morceaux : derrière et devant le pompon.
pub fn baignoire() -> [Image; 2] {
    let (w, h) = (128, 58);
    let mut arriere = Image::new(w, h);
    piece(&mut arriere, |c| {
        c.ovale(64.0, 13.0, 61.0, 10.0, 0xFFFFFF);
        c.ovale(64.0, 14.0, 55.0, 7.4, 0xA9DDF0);
        c.ovale(60.0, 13.0, 44.0, 4.6, 0xC2E9F6);
    });
    let mut avant = Image::new(w, h);
    piece(&mut avant, |c| {
        for x in [22.0, 106.0] {
            c.boule(x, 53.0, 6.0, 4.6, tons(0xFFD877));
        }
    });
    piece(&mut avant, |c| {
        for y in 14..52 {
            let k = (y - 14) as f32 / 38.0;
            let l = 60.0 * (1.0 - k.powi(3) * 0.26);
            for x in 0..w {
                let u = (x as f32 + 0.5 - 64.0) / l;
                // Le bord avant s'incurve sous l'eau.
                let haut = 14.0 + (1.0 - (u * u).min(1.0)).sqrt() * 8.6;
                if u.abs() < 1.0 && y as f32 > haut {
                    let bord = (y as f32) < haut + 5.0;
                    let t = [0xFFFFFF, 0xFFEFF3, 0xEBCFDC];
                    c.point(x, y, if bord { if u > 0.6 { 0xF3E6EE } else { 0xFFFFFF } } else if y as f32 <= haut + 6.0 { 0xE8C6D4 } else if u < -0.55 && k < 0.6 { t[0] } else if u > 0.62 || k > 0.86 { t[2] } else { t[1] });
                }
            }
        }
    });
    avant.lettres(58, 36, ".##...##.\n####.####\n#########\n#########\n.#######.\n..#####..\n...###...\n....#....", |_| 0xF9B4C8);
    [arriere, avant]
}

/// Le tuyau et la robinetterie, derrière la baignoire.
pub fn robinet() -> Image {
    let mut i = Image::new(34, 120);
    piece(&mut i, |c| {
        c.rect(24, 8, 3, 108, 0xFFD877);
        c.rect(26, 8, 1, 108, 0xE9B455);
        for a in 0..14 {
            let (s, co) = (a as f32 / 13.0 * 3.14).sin_cos();
            c.rect((17.0 + co * 8.5) as i32, (9.0 - s * 7.0) as i32, 3, 3, 0xFFD877);
        }
    });
    for y in [70.0, 96.0] {
        piece(&mut i, |c| c.boule(25.5, y, 4.0, 4.0, tons(0xFFF6E8)));
    }
    i
}

/// La pomme de douche, qu'on promène.
pub fn pomme() -> Image {
    let mut i = Image::new(26, 22);
    piece(&mut i, |c| {
        c.rect(12, 1, 3, 8, 0xE9B455);
        c.forme(13.0, 15.0, 11.0, 9.0, 2.0, |u, v, _, _| (v < 0.35).then_some(tons(0xFFD877)[ton(u, v)]));
    });
    for x in [5, 9, 13, 17, 21] {
        i.sur(x, 17, 0xC98F3E);
    }
    i
}

pub fn eponge() -> Image {
    let mut i = Image::new(26, 20);
    piece(&mut i, |c| {
        c.boule_carree(13.0, 10.0, 11.0, 7.6, 3.4, tons(0xFFE08A));
        c.rect(3, 13, 20, 4, 0xF9B4C8);
        for (x, y) in [(7, 6), (12, 8), (17, 5), (19, 9), (9, 11), (15, 11)] {
            c.rect(x, y, 2, 1, 0xE9BC5E);
        }
    });
    i
}

pub fn canard() -> Image {
    let mut i = Image::new(24, 22);
    piece(&mut i, |c| c.boule(13.0, 15.0, 9.0, 5.4, tons(0xFFDD77)));
    piece(&mut i, |c| c.boule(8.5, 7.5, 5.6, 5.4, tons(0xFFDD77)));
    piece(&mut i, |c| c.boule(2.8, 9.0, 1.9, 1.5, tons(0xF7A35C)));
    i.rect(7, 6, 2, 2, ENCRE);
    i.rect(14, 14, 5, 1, 0xEDB958);
    i.rect(15, 15, 4, 1, 0xEDB958);
    i
}

pub fn miroir() -> Image {
    let mut i = Image::new(38, 50);
    piece(&mut i, |c| c.ovale(19.0, 24.0, 17.0, 22.0, 0xF9B4C8));
    i.ovale(19.0, 24.0, 13.0, 18.0, 0xDDF3F8);
    for k in 0..12 {
        i.rect(12 + k, 28 - k, 3, 1, 0xFFFFFF);
        i.rect(20 + k / 2, 34 - k, 2, 1, 0xF1FBFC);
    }
    piece(&mut i, |c| c.lettres(14, 1, ".##...##.\n####.####\n####.####\n.##...##.", |_| 0xF58CA6));
    i.rect(18, 2, 1, 3, 0xE9688A);
    i
}

pub fn panier() -> Image {
    let mut i = Image::new(38, 42);
    piece(&mut i, |c| {
        c.boule(13.0, 12.0, 8.0, 6.0, tons(0xB2DBF8));
        c.boule(25.0, 11.0, 8.0, 7.0, tons(0xFFF6E8));
    });
    piece(&mut i, |c| {
        for y in 14..40 {
            for x in 3..35 {
                let l = 15.0 - ((y - 14) as f32 / 26.0) * 2.0;
                if (x as f32 + 0.5 - 19.0).abs() < l {
                    let t = ((x / 4 + y / 3) & 1) == 0;
                    c.point(x, y, if y < 17 { 0xF7D7A8 } else if t { 0xEBC394 } else { 0xDDAF80 });
                }
            }
        }
    });
    i
}

// ---------- Chambre ----------

/// Le lit : la tête et le matelas, puis la couette, qui se pose par-dessus.
pub fn lit(couette: Couleur) -> [Image; 2] {
    let (w, h) = (124, 92);
    let mut arriere = Image::new(w, h);
    // Une tête de lit en nuage.
    piece(&mut arriere, |c| {
        for (x, y, r) in [(24.0, 38.0, 19.0), (46.0, 25.0, 21.0), (76.0, 24.0, 22.0), (100.0, 38.0, 19.0)] {
            c.ovale(x, y, r, r, 0xFFF6E8);
        }
        c.rect(8, 38, 108, 34, 0xFFF6E8);
    });
    let copie = arriere.clone();
    arriere.teindre(|k, x, y| if k == crate::toile::plein(0xFFF6E8) && copie.lire(x, y - 4) != crate::toile::plein(0xFFF6E8) && y < 60 { 0xFFFFFF } else { k });
    piece(&mut arriere, |c| {
        c.boule_carree(62.0, 58.0, 34.0, 15.0, 2.8, tons(0xFFFFFF));
    });
    piece(&mut arriere, |c| c.boule_carree(62.0, 76.0, 57.0, 12.0, 5.0, tons(0xF3ECFB)));
    let mut avant = Image::new(w, h);
    piece(&mut avant, |c| {
        c.rect(8, 84, 6, 7, BOIS_SOMBRE);
        c.rect(110, 84, 6, 7, BOIS_SOMBRE);
    });
    piece(&mut avant, |c| {
        let t = tons(couette);
        for y in 56..86i32 {
            for x in 3..121i32 {
                let u = (x as f32 + 0.5 - 62.0) / 59.0;
                let haut = 60.0 + u * u * 6.0 + (x as f32 * 0.13).sin();
                if (y as f32) < haut || (u.abs() > 0.97 && y > 83) {
                    continue;
                }
                let revers = (y as f32) < haut + 7.0;
                let motif = {
                    let r = (y - 56) / 9;
                    let (a, b) = ((x + r * 9).rem_euclid(18), (y - 56).rem_euclid(9));
                    b >= 3 && b < 6 && (a - 8).abs() < 2 || b == 4 && (a - 8).abs() < 3
                };
                c.point(x, y, if revers { if y as f32 > haut + 5.0 { 0xE6D8EE } else { 0xFFFDF8 } } else if motif { mele(couette, 0xFFFFFF, 0.6) } else if u > 0.86 || y > 82 { t[2] } else { t[1] });
            }
        }
    });
    [arriere, avant]
}

pub fn chevet() -> Image {
    let mut i = Image::new(34, 30);
    piece(&mut i, |c| {
        c.rect(5, 24, 3, 5, BOIS_SOMBRE);
        c.rect(26, 24, 3, 5, BOIS_SOMBRE);
    });
    piece(&mut i, |c| bloc(c, 3, 4, 28, 21, BOIS));
    piece(&mut i, |c| bloc(c, 1, 1, 32, 4, mele(BOIS, 0xFFFFFF, 0.25)));
    i.rect(6, 9, 22, 6, mele(BOIS, ENCRE, 0.13));
    i.rect(6, 17, 22, 5, mele(BOIS, ENCRE, 0.13));
    i.rect(16, 11, 2, 2, 0xFFD877);
    i.rect(16, 19, 2, 2, 0xFFD877);
    i
}

/// La lampe champignon.
pub fn champignon(allume: bool) -> Image {
    let mut i = Image::new(34, 32);
    let m = |c: Couleur| if allume { lueur(c) } else { c };
    piece(&mut i, |c| c.boule_carree(17.0, 24.0, 5.0, 7.0, 3.0, tons(0xFFF6E8).map(m)));
    piece(&mut i, |c| {
        c.forme(17.0, 17.0, 15.0, 15.0, 2.0, |u, v, _, _| (v < 0.12).then_some(m(if allume { tons(0xFF9E8E)[ton(u, v)] } else { tons(0xE9808A)[ton(u, v)] })));
        for (x, y, r) in [(10.0, 11.0, 2.6), (19.0, 7.0, 2.8), (26.0, 13.0, 2.2), (17.0, 14.0, 1.6)] {
            c.ovale(x, y, r, r * 0.9, m(0xFFF8E0));
        }
    });
    i
}

pub fn armoire() -> Image {
    let mut i = Image::new(58, 104);
    piece(&mut i, |c| {
        c.rect(6, 98, 6, 5, BOIS_SOMBRE);
        c.rect(46, 98, 6, 5, BOIS_SOMBRE);
    });
    piece(&mut i, |c| {
        c.forme(29.0, 16.0, 26.0, 14.0, 2.0, |u, v, _, _| (v < 0.1).then_some(if u < 0.0 { 0xFFE9F0 } else { 0xFFDCE6 }));
        bloc(c, 2, 14, 54, 85, 0xFFD0DC);
    });
    for (x, t) in [(6, 0xFFE4EB), (30, 0xFFDEE7)] {
        i.rect(x, 20, 22, 72, 0xF3B3C6);
        i.rect(x + 1, 21, 20, 70, t);
        i.lettres(x + 6, 32, ".##...##.\n####.####\n#########\n#########\n.#######.\n..#####..\n...###...\n....#....", |_| 0xFFC4D2);
    }
    i.rect(25, 54, 2, 7, 0xFFD877);
    i.rect(31, 54, 2, 7, 0xFFD877);
    i
}

/// Le mobile : une lune, un nuage et des étoiles au bout de leurs fils.
pub fn mobile(t: f32) -> Image {
    let mut i = Image::new(84, 72);
    i.rect(41, 0, 2, 10, 0x9A8296);
    piece(&mut i, |c| bloc(c, 8, 10, 68, 3, BOIS));
    for (n, (x, l)) in [(12, 22), (30, 36), (50, 26), (70, 38)].into_iter().enumerate() {
        let d = ((t * 0.8 + n as f32 * 1.7).sin() * 1.6).round() as i32;
        i.ligne((x, 13), (x + d, 13 + l), 0xB9A6C4);
        let (x, y) = (x + d, 13 + l);
        match n {
            0 => piece(&mut i, |c| c.lettres(x - 5, y, "....##....\n....##....\n##########\n.########.\n..######..\n..######..\n.##....##.", |_| lueur(0xFFE08A))),
            1 => piece(&mut i, |c| c.forme(x as f32, y as f32 + 8.0, 8.0, 8.0, 2.0, |u, v, _, _| ((u - 0.5).hypot(v + 0.3) > 0.78).then_some(lueur(0xFFE8A8)))),
            2 => piece(&mut i, |c| {
                for (dx, r) in [(-6.0, 4.0), (0.0, 5.6), (6.0, 4.0)] {
                    c.ovale(x as f32 + dx, y as f32 + 6.0, r, r * 0.85, 0xFFFFFF);
                }
            }),
            _ => piece(&mut i, |c| c.lettres(x - 3, y, "...#...\n..###..\n#######\n.#####.\n.##.##.", |_| lueur(0xFFC4D2))),
        }
    }
    i
}

/// Une veilleuse en forme d'étoile : on y respire ensemble.
pub fn veilleuse() -> Image {
    let mut i = Image::new(26, 26);
    piece(&mut i, |c| {
        for y in 0..26 {
            for x in 0..26 {
                let (u, v) = (x as f32 + 0.5 - 13.0, y as f32 + 0.5 - 14.0);
                let a = v.atan2(u) + std::f32::consts::FRAC_PI_2;
                let r = 8.4 + 3.4 * (a * 5.0).cos();
                if u.hypot(v) < r {
                    c.point(x, y, lueur(if u.hypot(v) < 5.0 { 0xFFF6CE } else { 0xFFE396 }));
                }
            }
        }
    });
    i.rect(10, 13, 1, 2, 0xB98A5A);
    i.rect(15, 13, 1, 2, 0xB98A5A);
    i.rect(12, 16, 2, 1, 0xB98A5A);
    i
}

// ---------- Jardin ----------

pub struct Verdure {
    pub herbe: [Couleur; 3],
    pub loin: [Couleur; 2],
    pub feuilles: [Couleur; 4],
    pub fleurs: [Couleur; 3],
}

pub fn verdure(s: Saison) -> Verdure {
    match s {
        Saison::Printemps => Verdure { herbe: [0xC6ECA8, 0xB2E09A, 0x97CF8A], loin: [0xCDEBC4, 0xB9DFB4], feuilles: [0xFFE3EC, 0xFFCBDC, 0xF9B1CA, 0xE595B8], fleurs: [0xFFFFFF, 0xFFB3C8, 0xFFE08A] },
        Saison::Ete => Verdure { herbe: [0xBDE79C, 0xA5DA8C, 0x88C67D], loin: [0xBFE3BC, 0xA6D5AC], feuilles: [0xC4ECA4, 0xA2DA8C, 0x82C47E, 0x66AC76], fleurs: [0xFFFFFF, 0xF79DB5, 0xFFD166] },
        Saison::Automne => Verdure { herbe: [0xE4DF9E, 0xD6D08C, 0xC2B97C], loin: [0xEBDCB4, 0xDDC9A0], feuilles: [0xFFDC9A, 0xFBBF74, 0xEE9F60, 0xD5825A], fleurs: [0xF7A35C, 0xF2838F, 0xFFD877] },
        Saison::Hiver => Verdure { herbe: [0xFFFFFF, 0xF0F5FC, 0xD6E2F2], loin: [0xE4EDF7, 0xD0DEEF], feuilles: [0xFFFFFF, 0xE9F2FA, 0xA9CDB8, 0x7FAF9C], fleurs: [0xF2838F, 0xFFFFFF, 0xCDDCF2] },
    }
}

pub fn arbre(v: &Verdure, hiver: bool) -> Image {
    let mut i = Image::new(96, 128);
    piece(&mut i, |c| {
        for y in 76..126 {
            let l = 6.0 + ((y - 76) as f32 / 50.0).powi(4) * 7.0;
            for x in 0..96 {
                let u = (x as f32 + 0.5 - 48.0) / l;
                if u.abs() < 1.0 {
                    c.point(x, y, if u < -0.4 { 0xD9A583 } else if u > 0.4 { 0xA97563 } else { 0xC48E70 });
                }
            }
        }
    });
    i.rect(43, 100, 3, 1, 0xA97563);
    i.rect(48, 92, 4, 1, 0xA97563);
    piece(&mut i, |c| c.feuillage(&[(26.0, 62.0, 20.0), (70.0, 62.0, 20.0), (48.0, 68.0, 20.0), (32.0, 38.0, 21.0), (64.0, 38.0, 21.0), (48.0, 24.0, 20.0)], v.feuilles, 14));
    if !hiver {
        for (x, y) in [(28.0, 56.0), (48.0, 44.0), (68.0, 60.0), (40.0, 26.0), (62.0, 30.0)] {
            piece(&mut i, |c| {
                c.boule(x, y, 4.2, 4.0, tons(0xF7707F));
                c.rect(x as i32, y as i32 - 5, 1, 2, 0x8A5A48);
            });
        }
    }
    i
}

pub fn cloture(i: &mut Image, y: i32, cx: i32, neige: bool) {
    for x in 0..i.w {
        i.rect(x, y - 13, 1, 3, 0xFFF6EE);
        i.rect(x, y - 10, 1, 1, 0xDCC8D2);
        i.rect(x, y - 6, 1, 3, 0xFFF6EE);
        i.rect(x, y - 3, 1, 1, 0xDCC8D2);
    }
    let mut x = cx.rem_euclid(11) - 11;
    while x < i.w {
        let mut p = Image::new(8, 22);
        piece(&mut p, |c| {
            c.rect(1, 4, 6, 17, 0xFFFBF6);
            c.rect(2, 2, 4, 2, 0xFFFBF6);
            c.rect(3, 1, 2, 1, 0xFFFBF6);
            c.rect(6, 4, 1, 17, 0xE6D4DE);
        });
        if neige {
            p.rect(2, 0, 4, 2, 0xFFFFFF);
        }
        i.coller(&p, x, y - 20);
        x += 11;
    }
}

/// Le nid, sur sa souche.
pub fn nid(oeuf: Option<u8>) -> Image {
    let mut i = Image::new(56, 66);
    piece(&mut i, |c| {
        for y in 42..64 {
            let l = 17.0 + ((y - 42) as f32 / 22.0).powi(3) * 6.0;
            for x in 0..56 {
                let u = (x as f32 + 0.5 - 28.0) / l;
                if u.abs() < 1.0 {
                    c.point(x, y, if u < -0.5 { 0xD9A583 } else if u > 0.5 { 0xA97563 } else { 0xC48E70 });
                }
            }
        }
        c.ovale(28.0, 43.0, 17.0, 3.6, 0xF0CFAE);
    });
    piece(&mut i, |c| c.ovale(28.0, 38.0, 20.0, 5.0, 0xC79A6C));
    if let Some(t) = oeuf {
        let e = crate::pompon::oeuf(t, 0, 0.0, 0.0).rogner().0;
        i.coller(&e, 28 - e.w / 2, 42 - e.h);
    }
    piece(&mut i, |c| {
        c.forme(28.0, 40.0, 21.0, 8.0, 2.0, |_, v, x, y| {
            (v > -0.2).then_some([0xF3D49C, 0xDDB47C, 0xC79A6C][(grain(x / 3, y, 2) * 3.0) as usize % 3])
        });
    });
    for (x, y) in [(6, 37), (47, 36), (14, 34), (41, 34)] {
        i.rect(x, y, 4, 1, 0xF3D49C);
    }
    i
}

pub fn boite(pleine: bool) -> Image {
    let mut i = Image::new(32, 48);
    piece(&mut i, |c| {
        c.rect(14, 24, 4, 23, 0xC48E70);
        c.rect(17, 24, 1, 23, 0xA97563);
    });
    piece(&mut i, |c| {
        c.forme(15.0, 13.0, 12.5, 10.0, 2.4, |u, v, _, _| (v < 0.2).then_some(tons(0xF9B4C8)[ton(u, v)]));
        c.rect(3, 13, 24, 11, 0xF9B4C8);
        c.rect(3, 22, 24, 2, 0xE59AB4);
    });
    i.rect(8, 13, 14, 2, mele(0xF9B4C8, ENCRE, 0.5));
    if pleine {
        piece(&mut i, |c| c.rect(9, 7, 12, 8, 0xFFFDF6));
        i.lettres(13, 8, "#.#\n###\n.#.", |_| 0xF58CA6);
        i.rect(9, 14, 12, 1, 0xE6D8DC);
    }
    piece(&mut i, |c| {
        let h = if pleine { 4 } else { 14 };
        c.rect(28, h, 2, 9, 0xE9688A);
        c.rect(if pleine { 24 } else { 23 }, if pleine { h } else { h + 6 }, 4, 3, 0xE9688A);
    });
    i
}

/// La maisonnette, tout au fond.
pub fn maisonnette(neige: bool) -> Image {
    let mut i = Image::new(76, 84);
    piece(&mut i, |c| {
        bloc(c, 12, 42, 52, 40, 0xFFF1E0);
    });
    piece(&mut i, |c| bloc(c, 50, 8, 9, 18, 0xF0B79A));
    piece(&mut i, |c| {
        for y in 10..46 {
            let l = 4.0 + ((y - 10) as f32 / 36.0).powf(0.8) * 32.0;
            for x in 0..76 {
                let u = x as f32 + 0.5 - 38.0;
                if u.abs() < l {
                    let tuile = (y % 6 == 0) || ((x + (y / 6 % 2) * 4) % 8 == 0 && y % 6 > 3);
                    c.point(x, y, if neige && y < 30 { if y > 27 { 0xDCE6F4 } else { 0xFFFFFF } } else if tuile { 0xE58FA6 } else if u > l * 0.55 { 0xF09DB2 } else { 0xF9B4C8 });
                }
            }
        }
    });
    piece(&mut i, |c| {
        c.forme(38.0, 66.0, 8.0, 14.0, 2.6, |u, v, _, _| Some(if (u * 3.0).fract().abs() < 0.12 { 0xB87C60 } else if v > 2.0 { 0 } else { 0xD39A78 }));
    });
    i.rect(12, 80, 52, 2, 0xE9D3C0);
    i.rect(43, 66, 2, 2, 0xFFD877);
    for x in [20.0, 56.0] {
        piece(&mut i, |c| c.ovale(x, 58.0, 5.6, 5.6, 0xE9BB90));
        i.ovale(x, 58.0, 4.0, 4.0, vitre(0xFFE8A8));
        i.rect(x as i32, 54, 1, 8, 0xE9BB90);
        i.rect(x as i32 - 4, 58, 8, 1, 0xE9BB90);
    }
    i.lettres(34, 26, ".#.#.\n#####\n#####\n.###.\n..#..", |_| 0xFFF6E8);
    i
}

pub fn buisson(v: &Verdure, graine: u32) -> Image {
    let mut i = Image::new(46, 30);
    piece(&mut i, |c| {
        c.feuillage(&[(13.0, 19.0, 9.5), (32.0, 20.0, 9.0), (23.0, 14.0, 11.0)], if v.herbe[0] == 0xFFFFFF { v.feuilles } else { [v.herbe[0], v.herbe[1], v.herbe[2], mele(v.herbe[2], 0x4E8A74, 0.35)] }, graine);
        c.rect(6, 26, 34, 3, v.herbe[2]);
    });
    for k in 0..6 {
        let (x, y) = (8 + (grain(k, 1, graine) * 30.0) as i32, 8 + (grain(k, 2, graine) * 14.0) as i32);
        let t = v.fleurs[(k % 3) as usize];
        i.sur(x, y, t);
        i.sur(x + 1, y, t);
        i.sur(x, y + 1, t);
        i.sur(x + 1, y + 1, mele(t, ENCRE, 0.15));
    }
    i
}


// ---------- Ce qui bouge ----------

pub fn ballon(tour: f32) -> Image {
    let mut i = Image::new(20, 20);
    piece(&mut i, |c| {
        c.forme(10.0, 10.0, 8.5, 8.5, 2.0, |u, v, _, _| {
            let n = ((v.atan2(u) - tour) / std::f32::consts::TAU * 6.0).rem_euclid(6.0) as usize;
            let b = [0xF58CA6, 0xFFF8EC, 0xFFD877, 0xFFF8EC, 0x8FC7EE, 0xFFF8EC][n.min(5)];
            Some(if u + v > 0.85 { mele(b, 0x7A5A8C, 0.2) } else if u + v < -0.9 { mele(b, 0xFFFFFF, 0.5) } else { b })
        });
        c.ovale(10.0, 10.0, 2.0, 2.0, 0xFFF8EC);
    });
    i
}

/// Le coussin où l'on couve l'œuf.
pub fn coussin() -> Image {
    let mut i = Image::new(72, 26);
    piece(&mut i, |c| c.boule_carree(36.0, 14.0, 33.0, 10.0, 2.6, tons(0xF9B4C8)));
    piece(&mut i, |c| c.ovale(36.0, 10.0, 24.0, 6.0, 0xFFD6E1));
    for x in [1, 67] {
        i.rect(x, 14, 4, 3, 0xFFD877);
    }
    i
}

pub fn arrosoir() -> Image {
    let mut i = Image::new(40, 30);
    piece(&mut i, |c| {
        for a in 0..16 {
            let (s, co) = (a as f32 / 15.0 * 3.6 - 1.0).sin_cos();
            c.rect((30.0 + co * 6.0) as i32, (13.0 - s * 8.0) as i32, 2, 2, 0x7EB2E8);
        }
        for k in 0..13 {
            c.rect(4 + k, 9 + k * 3 / 4, 4, 3, 0x9CCBF2);
        }
    });
    piece(&mut i, |c| c.boule_carree(22.0, 19.0, 9.0, 8.5, 3.6, tons(0x9CCBF2)));
    piece(&mut i, |c| c.ovale(4.5, 8.5, 3.0, 3.6, 0xFFD877));
    i.lettres(19, 17, ".#.#.\n#####\n.###.\n..#..", |_| 0xF9B4C8);
    i
}

/// Un panier retourné, pour jouer à cache-cache.
pub fn cachette(n: usize) -> Image {
    let mut i = Image::new(66, 58);
    let ruban = [0xF58CA6, 0xFFD877, 0x8FC7EE][n % 3];
    piece(&mut i, |c| {
        for y in 4..56 {
            let k = (y - 4) as f32 / 52.0;
            let l = 21.0 + k.powf(0.55) * 10.0;
            for x in 0..66 {
                let u = (x as f32 + 0.5 - 33.0) / l;
                if u.abs() < 1.0 && !(y < 7 && u.abs() > 0.86) {
                    let t = ((x / 5 + y / 4) & 1) == 0;
                    let b = if y > 51 { 0xF7D7A8 } else if (34..42).contains(&y) { ruban } else if t { 0xF0CB9C } else { 0xE2B686 };
                    c.point(x, y, if u > 0.72 { mele(b, 0x7A5A8C, 0.18) } else if u < -0.72 { mele(b, 0xFFFFFF, 0.25) } else { b });
                }
            }
        }
    });
    piece(&mut i, |c| {
        c.boule(26.0, 38.0, 6.0, 4.6, tons(ruban));
        c.boule(40.0, 38.0, 6.0, 4.6, tons(ruban));
    });
    piece(&mut i, |c| c.boule(33.0, 38.0, 3.0, 3.2, tons(mele(ruban, ENCRE, 0.12))));
    i
}

pub const CLOCHETTES: [Couleur; 4] = [0xF9A3B8, 0xFFD877, 0x9ADFB8, 0x9CC4F5];

/// Une clochette fleurie ; allumée, elle s'ouvre.
pub fn clochette(n: usize, allume: bool) -> Image {
    let mut i = Image::new(44, 62);
    let t = CLOCHETTES[n % 4];
    piece(&mut i, |c| {
        c.rect(21, 26, 2, 34, 0x86CB82);
        c.ovale(13.0, 50.0, 8.0, 3.4, 0xA0DA94);
        c.ovale(31.0, 46.0, 8.0, 3.4, 0x86CB82);
    });
    let y = if allume { 17.0 } else { 19.0 };
    piece(&mut i, |c| {
        let r = if allume { 11.0 } else { 9.5 };
        for a in 0..8 {
            let (s, co) = (a as f32 * std::f32::consts::TAU / 8.0 + 0.39).sin_cos();
            let b = if a & 1 == 0 { t } else { mele(t, 0xFFFFFF, 0.3) };
            c.ovale(22.0 + co * r, y + s * r, 5.6, 5.6, if allume { lueur(mele(b, 0xFFFFFF, 0.25)) } else { b });
        }
    });
    piece(&mut i, |c| c.boule(22.0, y, 7.4, 7.4, if allume { [0xFFFFFF, 0xFFF6CE, 0xFFE396].map(lueur) } else { tons(0xFFF0C4) }));
    let y = y as i32;
    if allume {
        for (dx, dy) in [(-4, -1), (-3, -2), (-2, -1), (2, -1), (3, -2), (4, -1)] {
            i.point(21 + dx, y + dy, ENCRE);
        }
        i.rect(20, y + 2, 3, 2, 0xE9688A);
    } else {
        i.rect(18, y - 1, 2, 2, ENCRE);
        i.rect(24, y - 1, 2, 2, ENCRE);
        i.rect(21, y + 2, 2, 1, ENCRE);
    }
    i
}

/// Un nuage ; `n` choisit la forme. Le dessous est plat.
pub fn nuage(n: usize) -> Image {
    let touffes: &[(f32, f32)] = [&[(9.0, 6.5), (21.0, 10.5), (35.0, 8.5), (45.0, 5.5)][..], &[(8.0, 5.5), (18.0, 8.5), (29.0, 6.0)][..], &[(9.0, 6.0), (22.0, 9.5), (38.0, 11.5), (54.0, 8.0), (64.0, 5.0)][..]][n % 3];
    let (x0, x1) = (touffes[0].0, touffes[touffes.len() - 1].0);
    let mut i = Image::new((x1 + touffes[touffes.len() - 1].1 + 2.0) as i32, 24);
    for &(x, r) in touffes {
        i.ovale(x, 22.0 - r * 0.9, r, r * 0.9, 0xFFFFFF);
    }
    i.rect(x0 as i32, 15, (x1 - x0) as i32, 7, 0xFFFFFF);
    // Le ventre du nuage est un peu plus sombre.
    let plein = i.clone();
    i.teindre(|c, x, y| if plein.lire(x, y + 3) == 0 { 0xDDE6F6 } else { c });
    i
}
