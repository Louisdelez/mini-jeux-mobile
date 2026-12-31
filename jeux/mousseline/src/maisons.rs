//! Les bâtiments de l'île. Chaque maison ressemble à son habitant.

use crate::couleurs::Saison;
use crate::maths::grain;
use crate::toile::{Couleur, ENCRE, Image, lueur, mele, ton, tons, vitre};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Maison {
    /// La maison du joueur ; son toit prend une couleur au choix.
    Chaumiere,
    Champignon,
    Souche,
    Theiere,
    Citrouille,
    Gland,
    Yourte,
    Coquillage,
    /// La mercerie de Ficelle.
    Roulotte,
    Phare,
}

pub struct Batiment {
    pub image: Image,
    /// Milieu du seuil, au sol, dans l'image.
    pub pied: (i32, i32),
    /// D'où sort la fumée.
    pub fumee: Option<(i32, i32)>,
}

pub const TOITS: [Couleur; 6] = [0xF29A92, 0x8FBFE0, 0xF6C873, 0xA8CF96, 0xC0A8E4, 0xB98F78];

const VERRE: Couleur = 0xFFE9A6;

/// Fenêtre ronde ou carrée, qui s'allume la nuit.
fn fenetre(i: &mut Image, x: i32, y: i32, l: i32, h: i32, cadre: Couleur, ronde: bool) {
    let mut f = Image::new(i.w, i.h);
    if ronde {
        let r = l as f32 / 2.0;
        f.ovale(x as f32 + r, y as f32 + r, r, r, cadre);
        f.ovale(x as f32 + r, y as f32 + r, r - 1.4, r - 1.4, vitre(VERRE));
    } else {
        f.galet(x, y, l, h, cadre);
        f.rect(x + 1, y + 1, l - 2, h - 2, vitre(VERRE));
    }
    for k in 1..l - 1 {
        f.sur(x + k, y + h / 2, cadre);
    }
    for k in 1..h - 1 {
        f.sur(x + l / 2, y + k, cadre);
    }
    f.contour_doux();
    i.coller(&f, 0, 0);
    i.point(x + 2, y + 2, vitre(0xFFFFFF));
}

/// Porte arrondie de 13 × 19, dont le bas est en `y`.
fn porte(i: &mut Image, x: i32, y: i32, c: Couleur) {
    let t = tons(c);
    let mut p = Image::new(i.w, i.h);
    for j in 0..19 {
        let r = [4, 2, 1, 1][(j as usize).min(3)] * (j < 4) as i32;
        for k in r..13 - r {
            p.point(x - 6 + k, y - 18 + j, if k < 2 { t[0] } else if k % 4 == 3 { t[2] } else { t[1] });
        }
    }
    p.ovale(x as f32 + 0.5, y as f32 - 12.0, 2.6, 2.6, mele(c, ENCRE, 0.3));
    p.ovale(x as f32 + 0.5, y as f32 - 12.0, 1.6, 1.6, vitre(VERRE));
    p.contour_doux();
    p.point(x + 4, y - 7, 0xFFE08A);
    p.point(x + 4, y - 6, 0xD9A84E);
    i.coller(&p, 0, 0);
}

/// Marche de pierre devant la porte.
fn seuil(i: &mut Image, x: i32, y: i32) {
    let mut s = Image::new(i.w, i.h);
    s.boule_carree(x as f32 + 0.5, y as f32 + 1.0, 9.0, 2.6, 2.4, [0xF6E8DA, 0xE2CDBF, 0xC4A9A4]);
    s.contour_doux();
    i.coller(&s, 0, 0);
}

fn cheminee(i: &mut Image, x: i32, y: i32, c: Couleur) {
    let t = tons(c);
    let mut m = Image::new(i.w, i.h);
    m.rect(x, y + 2, 7, 14, t[1]);
    m.rect(x + 5, y + 2, 2, 14, t[2]);
    m.rect(x - 1, y, 9, 3, t[0]);
    for (a, b) in [(1, 5), (4, 8), (1, 11)] {
        m.rect(x + a, y + b, 2, 1, t[2]);
    }
    m.contour_doux();
    i.coller(&m, 0, 0);
}

/// Dépose de la neige sur tout ce qui regarde le ciel, jusqu'à la hauteur `bas`.
fn neiger(i: &mut Image, s: Saison, bas: i32) {
    if s != Saison::Hiver {
        return;
    }
    let avant = i.clone();
    for x in 0..i.w {
        let Some(y) = (0..i.h).find(|y| avant.lire(x, *y) != 0) else { continue };
        if y > bas {
            continue;
        }
        let e = 3 + (grain(x / 3, 1, 8) * 3.0) as i32;
        for d in 1..=e {
            i.sur(x, y + d, if d == e { 0xDCE6F6 } else { 0xFFFFFF });
        }
    }
}

/// Bardeaux : rangées de tuiles rondes.
fn tuiles(i: &mut Image, t: [Couleur; 3], x: i32, y: i32, y0: i32) -> Couleur {
    let _ = i;
    let rang = (y - y0).div_euclid(5);
    let dans = (y - y0).rem_euclid(5);
    let col = (x + (rang & 1) * 4).rem_euclid(8);
    if dans == 4 || (dans == 3 && (col == 0 || col == 7)) { t[2] } else if dans == 0 && (2..5).contains(&col) { t[0] } else { t[1] }
}

pub fn batir(m: Maison, s: Saison, toit: u8) -> Batiment {
    let mut i = Image::new(100, 100);
    let (x, sol) = (50, 92);
    let mut fumee = None;
    match m {
        Maison::Chaumiere => {
            let t = tons(TOITS[toit as usize % TOITS.len()]);
            cheminee(&mut i, 70, 22, 0xD9A08C);
            fumee = Some((73, 20));
            let mut mur = Image::new(100, 100);
            for y in 54..sol {
                for px in 21..80 {
                    let c = if px > 75 { 0xE6CDB4 } else if y < 58 { 0xE9D3B8 } else { 0xFFF3DE };
                    mur.point(px, y, c);
                }
            }
            for px in 21..80 {
                for y in sol - 5..sol {
                    let pierre = (px + if y > sol - 3 { 4 } else { 0 }) % 8 == 0 || y == sol - 3;
                    mur.point(px, y, if pierre { 0xBFA39C } else { 0xDCC4B4 });
                }
            }
            for (a, l) in [(21, 3), (77, 3)] {
                mur.rect(a, 54, l, sol - 54, 0xC79A78);
            }
            mur.contour_doux();
            i.coller(&mur, 0, 0);
            // Le toit, large et bien rabattu.
            let mut c = Image::new(100, 100);
            for y in 24..60 {
                let k = ((y - 24) as f32 / 35.0).powf(0.72);
                let demi = (18.0 + 20.0 * k) as i32;
                for px in x - demi..=x + demi {
                    let bord = px <= x - demi + 1 || px >= x + demi - 1 || y >= 57;
                    let mut v = tuiles(&mut i, t, px, y, 26);
                    if bord {
                        v = t[2];
                    }
                    if y < 27 {
                        v = t[0];
                    }
                    c.point(px, y, v);
                }
            }
            c.contour_doux();
            neiger(&mut c, s, 60);
            i.coller(&c, 0, 0);
            // Lucarne.
            let mut l = Image::new(100, 100);
            l.boule_carree(50.5, 44.0, 9.0, 9.0, 2.2, t);
            l.contour_doux();
            i.coller(&l, 0, 0);
            fenetre(&mut i, 45, 39, 11, 11, 0xFFF9EE, true);
            fenetre(&mut i, 27, 66, 11, 11, 0xFFF9EE, false);
            fenetre(&mut i, 63, 66, 11, 11, 0xFFF9EE, false);
            for a in [26, 62] {
                i.galet(a, 78, 13, 4, 0xB9806A);
                for k in 0..6 {
                    let p = [0xFFA9BE, 0xFFE08A, 0xFFFDF4][k as usize % 3];
                    i.rect(a + k * 2 + 1, 76 + (k % 2), 2, 2, if s == Saison::Hiver { 0xE86F7A } else { p });
                    i.point(a + k * 2, 78, 0x8CCB84);
                }
            }
            seuil(&mut i, x, sol);
            porte(&mut i, x, sol, 0xC98F6C);
        }
        Maison::Champignon => {
            let mut p = Image::new(100, 100);
            p.forme(50.5, 74.0, 22.0, 21.0, 3.0, |u, v, _, y| (y < sol).then_some([0xFFFBF0, 0xFBEBD6, 0xE8CDBB][ton(u, v)]));
            for (a, b) in [(33, 84), (67, 80), (36, 72), (64, 70)] {
                p.rect(a, b, 2, 1, 0xE0C2B0);
            }
            p.contour_doux();
            i.coller(&p, 0, 0);
            let t = tons(0xF0858A);
            let mut c = Image::new(100, 100);
            c.forme(50.5, 52.0, 41.0, 40.0, 2.2, |u, v, _, _| {
                if v > 0.16 {
                    return None;
                }
                // Le dessous du chapeau, plissé.
                if v > 0.03 && u.abs() < 0.93 {
                    return Some(if ((u * 26.0) as i32) % 2 == 0 { 0xE9C8B4 } else { 0xF6DECB });
                }
                Some(if v > -0.06 { t[2] } else { t[ton(u, v * 1.7 + 0.72)] })
            });
            c.contour_doux();
            for (a, b, r, q) in [(30.0, 40.0, 6.5, 5.5), (54.0, 26.0, 7.5, 5.5), (74.0, 42.0, 5.5, 5.0), (50.0, 44.0, 3.6, 3.2), (36.0, 22.0, 3.6, 2.8), (68.0, 27.0, 3.0, 2.6), (15.0, 47.0, 2.6, 2.6)] {
                c.forme(a, b, r, q, 2.0, |u, v, _, _| Some([0xFFFFFF, 0xFFF6E8, 0xF3D8D0][ton(u, v)]));
            }
            neiger(&mut c, s, 34);
            i.coller(&c, 0, 0);
            fenetre(&mut i, 33, 66, 10, 10, 0xC98F6C, true);
            fenetre(&mut i, 59, 66, 10, 10, 0xC98F6C, true);
            seuil(&mut i, x, sol);
            porte(&mut i, x, sol, 0xE4A06E);
        }
        Maison::Souche => {
            let t = tons(0xB88A6C);
            let mut c = Image::new(100, 100);
            for y in 34..sol {
                let evase = ((y - 78).max(0) as f32).powf(1.35) as i32;
                let demi = 27 + evase + ((y as f32 * 0.3).sin() * 0.8) as i32;
                for px in x - demi..=x + demi {
                    let u = (px - x) as f32 / demi as f32;
                    let veine = grain(px / 2, y / 9, 3) < 0.22;
                    c.point(px, y, if u > 0.62 || veine { t[2] } else if u < -0.62 { t[0] } else { t[1] });
                }
            }
            // Racines : le bas se découpe.
            for (a, l) in [(30, 7), (62, 8)] {
                for y in sol - 4..sol {
                    for px in a + (y - sol + 4)..a + l {
                        c.gomme(px, y + 1);
                    }
                }
            }
            c.contour_doux();
            i.coller(&c, 0, 0);
            let mut d = Image::new(100, 100);
            d.ovale(50.5, 34.0, 29.0, 9.5, 0xF6DDB4);
            for (r, v) in [(24.0, 0xE3BE90), (21.5, 0xF6DDB4), (16.0, 0xE3BE90), (13.5, 0xF6DDB4), (7.5, 0xE3BE90), (5.0, 0xF6DDB4)] {
                d.ovale(50.5, 34.0, r, r * 0.33, v);
            }
            d.contour_doux();
            neiger(&mut d, s, 40);
            i.coller(&d, 0, 0);
            // Une jeune pousse et un petit tuyau de poêle.
            let mut p = Image::new(100, 100);
            p.ligne((34, 32), (34, 21), 0x7FB87E);
            p.boule(30.0, 20.0, 4.0, 2.6, [0xCBEBA0, 0xA3D78E, 0x7DBE84]);
            p.boule(38.0, 18.0, 4.0, 2.6, [0xCBEBA0, 0xA3D78E, 0x7DBE84]);
            p.contour_doux();
            i.coller(&p, 0, 0);
            let mut p = Image::new(100, 100);
            p.rect(64, 18, 5, 16, 0x9D8CA6);
            p.rect(67, 18, 2, 16, 0x80708C);
            p.rect(63, 15, 7, 3, 0xB6A6BE);
            p.contour_doux();
            i.coller(&p, 0, 0);
            fumee = Some((66, 13));
            fenetre(&mut i, 27, 56, 11, 11, 0xF3D8AE, true);
            fenetre(&mut i, 63, 52, 11, 11, 0xF3D8AE, true);
            let mut q = Image::new(100, 100);
            for (a, b, l) in [(22, 74, 9), (21, 79, 7), (71, 72, 8)] {
                q.boule(a as f32 + l as f32 / 2.0, b as f32, l as f32 / 2.0, 2.0, tons(0xF2A07A));
            }
            q.contour_doux();
            i.coller(&q, 0, 0);
            seuil(&mut i, x, sol);
            porte(&mut i, x, sol, 0x8FB68E);
        }
        Maison::Theiere => {
            let t = tons(0xA9D9DE);
            let mut a = Image::new(100, 100);
            // Le bec, à gauche ; l'anse, à droite.
            for k in 0..22 {
                let (px, py) = (26 - k * 2 / 3, 72 - k);
                a.rect(px - 4, py, 9 - k / 6, 3, if k % 22 > 18 { t[0] } else { t[1] });
            }
            a.rect(5, 48, 9, 3, 0xF6D27E);
            a.contour_doux();
            i.coller(&a, 0, 0);
            let mut b = Image::new(100, 100);
            b.forme(82.0, 66.0, 14.0, 15.0, 2.2, |u, v, _, _| (u.hypot(v) > 0.64).then_some(t[ton(u, v)]));
            b.contour_doux();
            i.coller(&b, 0, 0);
            let mut c = Image::new(100, 100);
            c.forme(50.5, 68.0, 31.0, 25.0, 2.4, |u, v, _, y| (y < sol).then_some(t[ton(u, v)]));
            c.contour_doux();
            i.coller(&c, 0, 0);
            // Un semis de fleurs peintes et un filet doré.
            for px in 20..81 {
                i.sur(px, 57, 0xF6D27E);
            }
            for (a, b) in [(27, 63), (72, 62), (25, 80), (74, 80), (39, 51), (62, 51)] {
                for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                    i.point(a + dx, b + dy, 0xFFFDF6);
                }
                i.point(a, b, 0xF7A9C2);
            }
            let mut c = Image::new(100, 100);
            c.forme(50.5, 46.0, 22.0, 12.0, 2.2, |u, v, _, _| (v < 0.12).then_some(t[ton(u, v * 1.4 + 0.5)]));
            c.rect(28, 45, 46, 3, 0xF6D27E);
            c.boule(50.5, 31.0, 4.4, 4.0, tons(0xF7A9C2));
            c.contour_doux();
            neiger(&mut c, s, 44);
            i.coller(&c, 0, 0);
            fumee = Some((9, 45));
            fenetre(&mut i, 28, 66, 11, 11, 0xFFFDF6, true);
            fenetre(&mut i, 62, 66, 11, 11, 0xFFFDF6, true);
            seuil(&mut i, x, sol);
            porte(&mut i, x, sol, 0xF0A4B4);
        }
        Maison::Citrouille => {
            let t = [0xFFCF92, 0xF7AE66, 0xDC8458];
            let mut c = Image::new(100, 100);
            // Des quartiers, des bords vers le milieu.
            for (dx, r) in [(-24.0, 14.0), (24.0, 14.0), (-13.0, 15.0), (13.0, 15.0), (0.0, 14.0)] {
                let mut q = Image::new(100, 100);
                q.forme(50.5 + dx, 66.0, r, 27.0, 2.3, |u, v, _, y| (y < sol).then_some(t[ton(u, v)]));
                q.contour(0xC27455);
                c.coller(&q, 0, 0);
            }
            c.contour_doux();
            neiger(&mut c, s, 50);
            i.coller(&c, 0, 0);
            let mut q = Image::new(100, 100);
            for k in 0..14 {
                q.rect(47 + k / 4, 42 - k, 7 - k / 5, 2, if k % 4 == 3 { 0x74A078 } else { 0x8FBC86 });
            }
            q.boule(63.0, 39.0, 8.0, 4.0, [0xBFE49A, 0x97CC8C, 0x74AC7C]);
            q.ligne((38, 40), (32, 36), 0x8FBC86);
            q.ligne((32, 36), (28, 39), 0x8FBC86);
            q.point(28, 40, 0x8FBC86);
            q.contour_doux();
            i.coller(&q, 0, 0);
            fumee = Some((53, 26));
            fenetre(&mut i, 25, 60, 12, 12, 0x9C6A58, true);
            fenetre(&mut i, 64, 60, 12, 12, 0x9C6A58, true);
            seuil(&mut i, x, sol);
            porte(&mut i, x, sol, 0x8A6A9C);
        }
        Maison::Gland => {
            let mut c = Image::new(100, 100);
            let t = [0xF6DCA8, 0xE6BC80, 0xC4936A];
            c.forme(50.5, 62.0, 27.0, 32.0, 2.5, |u, v, _, y| (y < sol).then_some(t[ton(u, v)]));
            for y in 50..sol {
                for a in [30, 41, 60, 71] {
                    if grain(a, y / 4, 2) > 0.3 {
                        c.sur(a, y, t[2]);
                    }
                }
            }
            c.contour_doux();
            i.coller(&c, 0, 0);
            let k = [0xC9A184, 0xA67F6A, 0x80604F + 0x0A];
            let mut c = Image::new(100, 100);
            c.forme(50.5, 50.0, 33.0, 32.0, 2.2, |u, v, px, y| {
                if v > 0.1 {
                    return None;
                }
                let e = (px + (y / 4 % 2) * 3).rem_euclid(6);
                Some(if y % 4 == 3 || e == 0 { k[2] } else if (y % 4 == 0 && e < 4) && u < 0.3 { k[0] } else { k[1] })
            });
            c.rect(48, 9, 5, 10, k[1]);
            c.rect(51, 9, 2, 10, k[2]);
            c.contour_doux();
            neiger(&mut c, s, 40);
            i.coller(&c, 0, 0);
            // Une longue-vue dépasse de la lucarne.
            fenetre(&mut i, 43, 34, 15, 15, 0xF3D8AE, true);
            let mut l = Image::new(100, 100);
            for n in 0..14 {
                l.rect(54 + n, 40 - n / 2, 3, 4 + n / 5, if n % 6 == 5 { 0xF6D27E } else { 0x8E9CCB });
            }
            l.contour_doux();
            i.coller(&l, 0, 0);
            fenetre(&mut i, 29, 64, 10, 10, 0xF3D8AE, true);
            fenetre(&mut i, 62, 64, 10, 10, 0xF3D8AE, true);
            seuil(&mut i, x, sol);
            porte(&mut i, x, sol, 0x7F92C4);
        }
        Maison::Yourte => {
            let mut c = Image::new(100, 100);
            for y in 56..sol {
                for px in 18..83 {
                    let u = (px as f32 - 50.5) / 32.5;
                    let creux = (px - 18) % 8 == 0;
                    c.point(px, y, if u > 0.7 || creux { 0xE2CDB6 } else if u < -0.75 { 0xFFFFFF } else { 0xFFF6E6 });
                }
            }
            for px in 18..83 {
                let z = (px % 8 - 4i32).abs();
                for (dy, coul) in [(0, 0xEF9A78), (1, 0xEF9A78), (2, 0xF6D27E)] {
                    c.point(px, 60 + dy + z / 2, coul);
                }
                c.rect(px, sol - 4, 1, 2, 0x8CC4BE);
            }
            c.contour_doux();
            i.coller(&c, 0, 0);
            let mut r = Image::new(100, 100);
            for y in 28..58 {
                let k = (y - 28) as f32 / 29.0;
                let demi = 7.0 + 30.0 * k.powf(0.85);
                for px in (50.5 - demi) as i32..=(50.5 + demi) as i32 {
                    let u = (px as f32 - 50.5) / demi;
                    let bande = ((u + 1.0) * 5.0) as i32;
                    let v = if bande % 2 == 0 { [0xFFF9EE, 0xFFF3DE, 0xE8D3BE] } else { [0xFFC29C, 0xF6A07C, 0xD8806C] };
                    r.point(px, y, v[if y > 55 || u > 0.72 { 2 } else if u < -0.3 && k < 0.7 { 0 } else { 1 }]);
                }
            }
            r.contour_doux();
            neiger(&mut r, s, 58);
            i.coller(&r, 0, 0);
            let mut p = Image::new(100, 100);
            p.galet(43, 24, 15, 5, 0xB98F78);
            p.rect(50, 8, 1, 17, 0xA97B63);
            for k in 0..9 {
                p.rect(51, 8 + k, 11 - (k - 4).abs() * 2, 1, 0x8CC4BE);
            }
            p.contour_doux();
            i.coller(&p, 0, 0);
            fumee = Some((45, 22));
            fenetre(&mut i, 27, 68, 10, 10, 0xE6B98C, false);
            fenetre(&mut i, 64, 68, 10, 10, 0xE6B98C, false);
            seuil(&mut i, x, sol);
            porte(&mut i, x, sol, 0xE58E74);
        }
        Maison::Coquillage => {
            let t = [0xFFEDE6, 0xFFCFC8, 0xE59FAA];
            let mut c = Image::new(100, 100);
            // Une spirale : des tours de plus en plus petits.
            c.forme(48.0, 68.0, 34.0, 25.0, 2.2, |u, v, _, y| (y < sol).then_some(t[ton(u, v)]));
            c.contour_doux();
            i.coller(&c, 0, 0);
            for (cx, cy, rx, ry) in [(56.0, 48.0, 26.0, 18.0), (62.0, 33.0, 18.0, 13.0), (66.0, 21.0, 11.0, 8.5), (69.0, 12.0, 5.5, 5.0)] {
                let mut c = Image::new(100, 100);
                c.forme(cx, cy, rx, ry, 2.2, |u, v, _, _| Some(if v > 0.55 { 0xF7B4BA } else { t[ton(u, v)] }));
                c.contour_doux();
                i.coller(&c, 0, 0);
            }
            let avant = i.clone();
            for (a, b) in [(24, 58), (30, 52), (76, 62), (80, 70), (44, 42), (68, 45), (74, 31), (56, 27), (22, 74)] {
                if avant.lire(a, b) != 0 {
                    i.rect(a, b, 3, 2, 0xFFFFFF);
                }
            }
            neiger(&mut i, s, 60);
            fenetre(&mut i, 25, 66, 11, 11, 0xFFFDF6, true);
            fenetre(&mut i, 63, 66, 11, 11, 0xFFFDF6, true);
            fenetre(&mut i, 53, 39, 9, 9, 0xFFFDF6, true);
            seuil(&mut i, x, sol);
            porte(&mut i, x, sol, 0x7FB9C9);
        }
        Maison::Roulotte => {
            // Roues.
            for a in [22.0, 79.0] {
                let mut r = Image::new(100, 100);
                r.ovale(a, 84.0, 8.5, 8.5, 0xC98F6C);
                r.ovale(a, 84.0, 5.6, 5.6, 0x7A5C62);
                for (dx, dy) in [(0, 5), (0, -6), (5, 0), (-6, 0)] {
                    r.ligne((a as i32, 84), (a as i32 + dx, 84 + dy), 0xC98F6C);
                }
                r.ovale(a, 84.0, 2.0, 2.0, 0xF6D27E);
                r.contour_doux();
                i.coller(&r, 0, 0);
            }
            let mut c = Image::new(100, 100);
            for y in 34..82 {
                for px in 13..88 {
                    let l = (px - 13) % 6 == 5;
                    c.point(px, y, if l || px > 83 { 0xA58FCB } else if px < 16 { 0xDACBF4 } else { 0xC3AEE6 });
                }
            }
            c.rect(13, 78, 75, 4, 0xF6D27E);
            c.rect(13, 81, 75, 1, 0xD9A84E);
            c.contour_doux();
            i.coller(&c, 0, 0);
            // Le comptoir ouvert : un intérieur chaud, des bobines sur l'étagère.
            let mut o = Image::new(100, 100);
            o.rect(24, 44, 53, 27, vitre(0xFFE2A8));
            for px in 24..77 {
                o.point(px, 52, 0xB9806A);
                o.point(px, 53, 0x9A6A5C);
            }
            for (n, px) in (27..75).step_by(6).enumerate() {
                let c = [0xF08C94, 0x8FBFE0, 0xF6C873, 0xA8CF96, 0xC0A8E4, 0xF7A9C2, 0x8CC4BE, 0xEF9A78][n % 8];
                o.rect(px, 47, 4, 5, c);
                o.rect(px, 46, 4, 1, 0xE9D3B8);
                o.rect(px, 51, 4, 1, 0xE9D3B8);
            }
            o.contour_doux();
            i.coller(&o, 0, 0);
            let mut b = Image::new(100, 100);
            b.rect(21, 69, 59, 4, 0xE6B98C);
            b.rect(21, 73, 59, 3, 0xC48F6E);
            b.contour_doux();
            i.coller(&b, 0, 0);
            // Le toit bombé et l'auvent rayé.
            let mut r = Image::new(100, 100);
            r.forme(50.5, 36.0, 42.0, 18.0, 2.6, |u, v, _, _| (v < 0.0).then_some([0xF6B9C6, 0xF29CB0, 0xD67F9C][if v > -0.12 { 2 } else { ton(u, v * 1.4 + 0.5) }]));
            r.contour_doux();
            neiger(&mut r, s, 40);
            i.coller(&r, 0, 0);
            let mut a = Image::new(100, 100);
            for px in 20..81 {
                let bande = (px - 20) / 7;
                let fest = if (1..6).contains(&((px - 20) % 7)) { 2 } else { 0 };
                for y in 37..45 + fest {
                    a.point(px, y, if bande % 2 == 0 { if y > 43 { 0xE8D3CE } else { 0xFFFDF6 } } else if y > 43 { 0xD67F9C } else { 0xF7A9C2 });
                }
            }
            a.contour_doux();
            i.coller(&a, 0, 0);
            // L'enseigne : un gros bouton.
            let mut e = Image::new(100, 100);
            e.boule(50.5, 20.0, 9.0, 9.0, tons(0xFFE08A));
            for (dx, dy) in [(-3, -3), (1, -3), (-3, 1), (1, 1)] {
                e.rect(50 + dx, 20 + dy, 2, 2, 0xC48F4E);
            }
            e.contour_doux();
            i.coller(&e, 0, 0);
            // Guirlande de fanions lumineux.
            for (n, px) in (18..84).step_by(8).enumerate() {
                let y = 35 + (n as i32 % 2);
                i.rect(px, y, 2, 2, lueur([0xFFE08A, 0xFFB9C8, 0xBCE8F0][n % 3]));
            }
        }
        Maison::Phare => {}
    }
    let (image, x0, y0) = i.rogner();
    Batiment { image, pied: (x - x0, sol - y0), fumee: fumee.map(|(a, b)| (a - x0, b - y0)) }
}

/// Le phare, plus haut que tout le reste.
pub fn phare(s: Saison) -> Batiment {
    let mut i = Image::new(64, 132);
    let (x, sol) = (32, 126);
    let mut c = Image::new(64, 132);
    for y in 40..sol {
        let demi = 11.0 + (y - 40) as f32 * 0.085;
        for px in (32.5 - demi) as i32..=(32.5 + demi) as i32 {
            let u = (px as f32 - 32.5) / demi;
            let rouge = ((y - 40) / 15) % 2 == 1;
            let t = if rouge { [0xF9B4AE, 0xF29A92, 0xD27A80] } else { [0xFFFFFF, 0xFFF6EA, 0xE3CFCB] };
            c.point(px, y, t[if u > 0.5 { 2 } else if u < -0.55 { 0 } else { 1 }]);
        }
    }
    c.contour_doux();
    i.coller(&c, 0, 0);
    let mut l = Image::new(64, 132);
    l.rect(24, 22, 17, 16, vitre(VERRE));
    for px in [24, 29, 35, 40] {
        l.rect(px, 22, 1, 16, 0xB9806A);
    }
    l.contour_doux();
    i.coller(&l, 0, 0);
    let mut b = Image::new(64, 132);
    b.galet(17, 36, 31, 5, 0xD9A08C);
    for px in (18..47).step_by(4) {
        b.rect(px, 31, 1, 5, 0xD9A08C);
    }
    b.rect(18, 31, 29, 1, 0xD9A08C);
    b.contour_doux();
    i.coller(&b, 0, 0);
    let mut t = Image::new(64, 132);
    t.forme(32.5, 24.0, 13.0, 14.0, 2.1, |u, v, _, _| (v < 0.0).then_some([0xF9B4AE, 0xF29A92, 0xD27A80][if v > -0.15 { 2 } else { ton(u, v * 1.4 + 0.5) }]));
    t.rect(32, 5, 1, 6, 0xF6D27E);
    t.contour_doux();
    neiger(&mut t, s, 24);
    i.coller(&t, 0, 0);
    fenetre(&mut i, 28, 62, 9, 9, 0xC98F6C, true);
    seuil(&mut i, x, sol);
    porte(&mut i, x, sol, 0x7FA8C8);
    let (image, x0, y0) = i.rogner();
    Batiment { image, pied: (x - x0, sol - y0), fumee: None }
}
