//! Petits dessins : prises, objets du sac, boutons de l'interface, bulles.

use crate::nature::{self, ESSENCES, PETALES};
use crate::toile::{Couleur, ENCRE, Image, mele, ton, tons, vitre};

/// Côté d'une icône d'objet.
pub const COTE: i32 = 22;

struct Nageur {
    rx: f32,
    ry: f32,
    dos: Couleur,
    ventre: Couleur,
    nageoire: Couleur,
    /// Bandes ou taches.
    motif: Option<(Couleur, u8)>,
}

fn nageur(i: &mut Image, p: Nageur) {
    let (cx, cy) = (9.5, 11.0);
    // Queue et nageoires.
    let q = (cx + p.rx) as i32 - 1;
    for k in 0..5 {
        i.rect(q + k, 11 - k / 2 - 1, 1, 2 + (k / 2) * 2, p.nageoire);
    }
    i.gomme(q + 4, 11);
    i.gomme(q + 4, 10);
    let h = (cy - p.ry) as i32;
    i.rect(7, h - 1, 5, 2, p.nageoire);
    i.rect(9, h - 2, 3, 1, p.nageoire);
    i.rect(9, (cy + p.ry) as i32 - 1, 3, 2, p.nageoire);
    let t = tons(p.dos);
    i.forme(cx, cy, p.rx, p.ry, 2.1, |u, v, x, y| {
        let m = match p.motif {
            Some((c, 0)) if x % 4 == 0 && u > -0.5 => Some(c),
            Some((c, 1)) if (x * 3 + y * 5) % 7 == 0 && v < 0.2 => Some(c),
            Some((c, 2)) if (x == 5 || x == 6 || x == 11 || x == 12) && u > -0.7 => Some(c),
            Some((c, 3)) if (3..8).contains(&x) && v < 0.3 || (11..15).contains(&x) && v > -0.5 => Some(c),
            _ => None,
        };
        Some(if v > 0.35 { m.filter(|_| p.motif.unwrap().1 >= 2).unwrap_or(p.ventre) } else { m.unwrap_or(t[ton(u, v)]) })
    });
    i.contour_doux();
    let ox = (cx - p.rx) as i32 + 2;
    i.rect(ox, 9, 2, 2, ENCRE);
    i.point(ox, 9, 0xFFFFFF);
}

pub const NB_POISSONS: usize = 16;

pub fn poisson(n: usize) -> Image {
    let mut i = Image::new(COTE, COTE);
    let p = |rx, ry, dos, ventre, nageoire, motif| Nageur { rx, ry, dos, ventre, nageoire, motif };
    match n {
        0 => nageur(&mut i, p(7.5, 2.8, 0x8FB4D8, 0xF4FAFF, 0x7C9EC4, None)),
        1 => nageur(&mut i, p(7.0, 4.8, 0xF2B9B4, 0xFFF3EC, 0xE28F92, None)),
        2 => {
            i.boule_carree(10.0, 11.5, 8.0, 5.0, 2.0, tons(0xC9A982));
            i.rect(17, 9, 3, 5, 0xB08E6E);
            for (x, y) in [(7, 9), (11, 13), (13, 9), (9, 14), (6, 12)] {
                i.rect(x, y, 2, 1, 0xA5805F);
            }
            i.contour_doux();
            i.rect(4, 9, 2, 2, ENCRE);
            i.rect(7, 8, 2, 2, ENCRE);
        }
        3 => {
            let t = tons(0xFFC46B);
            i.boule(10.0, 6.0, 3.6, 3.2, t);
            i.rect(4, 6, 4, 2, t[1]);
            i.boule(11.5, 11.5, 3.2, 4.4, t);
            i.ligne((11, 15), (9, 18), t[2]);
            i.ligne((12, 15), (10, 18), t[2]);
            i.rect(7, 17, 3, 2, t[1]);
            i.rect(7, 15, 1, 2, t[1]);
            i.rect(14, 9, 2, 4, 0xFFE4A8);
            i.rect(9, 2, 1, 2, t[2]);
            i.rect(11, 2, 1, 2, t[2]);
            i.contour_doux();
            i.rect(9, 5, 2, 2, ENCRE);
        }
        4 => nageur(&mut i, p(6.5, 4.4, 0xFF9A5C, 0xFFB47C, 0xFF9A5C, Some((0xFFFFFF, 2)))),
        5 => {
            let t = tons(0xE88FA6);
            i.boule(11.0, 8.0, 6.0, 6.0, t);
            for (x, y) in [(4, 15), (7, 17), (11, 18), (14, 17), (17, 15)] {
                i.ligne((11 + (x - 11) / 2, 12), (x, y), t[1]);
                i.ligne((12 + (x - 11) / 2, 12), (x + 1, y), t[2]);
            }
            i.contour_doux();
            i.rect(8, 8, 2, 3, ENCRE);
            i.rect(13, 8, 2, 3, ENCRE);
            i.point(8, 8, 0xFFFFFF);
            i.point(13, 8, 0xFFFFFF);
            i.rect(11, 11, 1, 2, ENCRE);
        }
        6 => {
            let t = tons(0xA99CC4);
            i.boule_carree(9.5, 11.0, 7.5, 6.5, 1.35, t);
            i.ligne((16, 11), (20, 14), t[2]);
            i.contour_doux();
            for (x, y) in [(9, 8), (12, 11), (9, 14)] {
                i.rect(x, y, 2, 1, 0xDCD3EC);
            }
            i.rect(5, 9, 1, 2, ENCRE);
            i.rect(5, 12, 1, 2, ENCRE);
        }
        7 => {
            let t = tons(0xB4C4DC);
            i.rect(9, 1, 4, 5, t[1]);
            i.rect(9, 16, 4, 5, t[2]);
            i.boule(10.0, 11.0, 7.5, 7.0, t);
            i.rect(17, 8, 2, 6, t[2]);
            i.contour_doux();
            i.rect(5, 9, 2, 2, ENCRE);
            i.point(5, 9, 0xFFFFFF);
            i.point(3, 12, ENCRE);
            i.rect(11, 12, 3, 2, t[0]);
        }
        8 => nageur(&mut i, p(6.5, 3.2, 0x9FC8B4, 0xF4F8E8, 0xEF9A78, None)),
        9 => nageur(&mut i, p(7.5, 3.4, 0xB9C38E, 0xFFE9D8, 0xE6A184, Some((0x8E7F6E, 1)))),
        10 => nageur(&mut i, p(8.0, 3.8, 0xF29884, 0xFFDFCE, 0xD87C74, None)),
        11 => {
            let t = tons(0xE8796A);
            i.boule(12.0, 12.0, 4.6, 3.2, t);
            i.rect(16, 11, 3, 3, t[2]);
            i.rect(19, 10, 2, 5, t[1]);
            i.ligne((9, 10), (5, 7), t[1]);
            i.ligne((9, 14), (5, 16), t[1]);
            i.boule(4.0, 5.5, 2.4, 2.2, t);
            i.boule(4.0, 17.0, 2.4, 2.2, t);
            i.contour_doux();
            i.gomme(2, 5);
            i.gomme(2, 17);
            i.point(9, 11, ENCRE);
            i.point(9, 13, ENCRE);
        }
        12 => nageur(&mut i, p(7.5, 4.2, 0xFFFAF2, 0xFFFFFF, 0xFFE0CC, Some((0xF2805E, 3)))),
        13 => nageur(&mut i, p(5.5, 4.0, 0xFF9668, 0xFFC08C, 0xFFAE7C, None)),
        14 => {
            i.boule(8.0, 11.0, 4.4, 3.8, tons(0x7C8296));
            i.ligne((12, 11), (17, 9), 0x7C8296);
            i.ligne((12, 12), (18, 10), 0x666C80);
            i.contour_doux();
            i.rect(5, 9, 2, 2, 0xFFFFFF);
            i.point(5, 10, ENCRE);
        }
        _ => {
            let t = tons(0xA9D9DE);
            i.boule(11.0, 13.0, 6.0, 5.0, t);
            i.rect(3, 9, 3, 2, t[1]);
            i.ligne((5, 10), (7, 13), t[1]);
            i.rect(9, 6, 4, 2, 0xF7A9C2);
            i.rect(7, 8, 8, 1, 0xF6D27E);
            i.rect(17, 11, 3, 1, t[2]);
            i.rect(19, 11, 1, 5, t[2]);
            i.rect(17, 15, 3, 1, t[2]);
            i.contour_doux();
            i.rect(9, 12, 2, 2, 0xFFFDF6);
        }
    }
    i
}

pub const NB_INSECTES: usize = 14;

fn papillon(i: &mut Image, aile: Couleur, bord: Couleur, ouvert: bool) {
    let t = tons(aile);
    let l = if ouvert { 1.0 } else { 0.45 };
    for k in [-1.0f32, 1.0] {
        i.boule(11.0 + k * 4.6 * l, 8.0, 4.4 * l, 4.2, t);
        i.boule(11.0 + k * 3.8 * l, 14.0, 3.4 * l, 3.2, [t[1], t[1], t[2]]);
        if ouvert {
            i.sur((11.0 + k * 7.4) as i32, 7, bord);
            i.sur((11.0 + k * 7.4) as i32, 6, bord);
            i.sur((11.0 + k * 5.0) as i32, 14, bord);
        }
    }
    i.contour_doux();
    i.rect(10, 7, 2, 9, 0x6B5264);
    i.point(9, 5, 0x6B5264);
    i.point(12, 5, 0x6B5264);
    i.point(8, 4, 0x6B5264);
    i.point(13, 4, 0x6B5264);
}

pub fn insecte(n: usize) -> Image {
    let mut i = Image::new(COTE, COTE);
    match n {
        0 => papillon(&mut i, 0xFFFDF6, 0xB9B4C6, true),
        1 => papillon(&mut i, 0xFFE57E, 0xF6A85E, true),
        2 => papillon(&mut i, 0x7FC0F4, 0x5570B8, true),
        3 => {
            i.boule(11.0, 12.0, 6.0, 5.4, tons(0xF07070));
            i.contour_doux();
            i.rect(11, 7, 1, 10, ENCRE);
            for (x, y) in [(7, 10), (14, 10), (8, 14), (13, 14)] {
                i.rect(x, y, 2, 2, ENCRE);
            }
            i.galet(8, 4, 6, 4, ENCRE);
            i.point(9, 5, 0xFFFFFF);
            i.point(12, 5, 0xFFFFFF);
        }
        4 => {
            i.boule(6.5, 7.0, 3.4, 2.6, [0xFFFFFF, 0xEAF6FC, 0xCBE2EE]);
            i.boule(12.0, 6.0, 3.4, 3.0, [0xFFFFFF, 0xEAF6FC, 0xCBE2EE]);
            i.boule(10.5, 12.5, 6.5, 4.8, tons(0xFFD45E));
            i.contour_doux();
            for x in [9, 13] {
                i.rect(x, 9, 2, 8, 0x7A5C62);
            }
            i.rect(5, 11, 2, 2, ENCRE);
            i.rect(6, 14, 2, 1, 0xF9A9A6);
        }
        5 => {
            i.ligne((11, 6), (11, 19), 0x5FB3B0);
            i.ligne((10, 6), (10, 19), 0x7FD0C6);
            i.boule(10.8, 5.0, 2.8, 2.4, tons(0x7FD0C6));
            for k in [-1.0f32, 1.0] {
                i.boule(11.0 + k * 5.0, 8.5, 4.6, 1.5, [0xFFFFFF, 0xDDF2F8, 0xBFDCEA]);
                i.boule(11.0 + k * 4.4, 12.0, 4.0, 1.4, [0xFFFFFF, 0xDDF2F8, 0xBFDCEA]);
            }
            i.contour_doux();
            i.point(9, 5, ENCRE);
            i.point(12, 5, ENCRE);
        }
        6 => {
            i.boule_carree(9.0, 16.0, 7.5, 2.4, 2.4, tons(0xF3D8B8));
            i.rect(3, 9, 1, 6, 0xF3D8B8);
            i.rect(6, 9, 1, 6, 0xF3D8B8);
            i.boule(13.0, 11.0, 5.4, 5.0, tons(0xE39A84));
            i.contour_doux();
            i.ovale(13.0, 11.0, 2.8, 2.6, 0xF6BDA6);
            i.rect(12, 10, 2, 2, 0xC47466);
            i.point(3, 9, ENCRE);
            i.point(6, 9, ENCRE);
        }
        7 => {
            i.boule(11.0, 13.0, 5.4, 6.0, [0xFFF2AE, 0xF1C85A, 0xC4954A]);
            i.boule(11.0, 6.0, 3.6, 2.6, [0xFFE58C, 0xD9A84E, 0xA97B46]);
            for (a, b) in [((6, 11), (3, 9)), ((6, 14), (3, 15)), ((15, 11), (18, 9)), ((15, 14), (18, 15))] {
                i.ligne(a, b, 0x8B6353);
            }
            i.contour_doux();
            i.rect(11, 8, 1, 10, 0xC4954A);
        }
        8 => {
            let t = tons(0xA6D98F);
            i.boule_carree(10.0, 12.0, 6.5, 2.6, 2.2, t);
            i.boule(4.5, 10.0, 2.6, 2.6, t);
            i.ligne((11, 12), (15, 5), t[1]);
            i.ligne((15, 5), (18, 16), t[2]);
            i.ligne((4, 7), (1, 3), 0x7FB87E);
            i.ligne((6, 14), (5, 17), t[2]);
            i.ligne((9, 14), (9, 17), t[2]);
            i.contour_doux();
            i.point(4, 9, ENCRE);
            i.point(4, 10, ENCRE);
        }
        9 => {
            i.boule(11.0, 9.0, 3.4, 5.0, tons(0x7F6E86));
            i.boule(11.0, 15.0, 3.0, 3.4, [vitre(0xFFFFE0), vitre(0xF6F08C), vitre(0xDDE07A)]);
            i.contour_doux();
            i.rect(9, 5, 1, 2, 0xF08C94);
            i.rect(12, 5, 1, 2, 0xF08C94);
        }
        10 => papillon(&mut i, 0xC4AFC9, 0x8D7199, true),
        11 => {
            i.boule(12.0, 9.0, 5.6, 5.0, tons(0xF3D0AE));
            i.boule(9.0, 6.0, 2.6, 2.2, tons(0xF3D0AE));
            i.boule_carree(9.0, 15.0, 5.4, 2.6, 2.2, tons(0xF08C74));
            i.boule(3.5, 15.5, 2.4, 2.2, tons(0xF08C74));
            i.rect(6, 10, 1, 3, 0xF08C74);
            i.rect(9, 10, 1, 3, 0xF08C74);
            i.contour_doux();
            i.point(6, 10, ENCRE);
            i.point(9, 10, ENCRE);
        }
        12 => {
            for (n, (x, y)) in [(17.0, 14.0), (14.0, 11.5), (10.5, 13.5), (7.0, 12.0)].into_iter().enumerate() {
                i.boule(x, y, 2.9, 2.9, tons(if n % 2 == 0 { 0xBCE394 } else { 0x9BD08A }));
            }
            i.boule(4.6, 10.0, 3.2, 3.2, tons(0xBCE394));
            i.contour_doux();
            i.point(3, 10, ENCRE);
            i.point(5, 10, ENCRE);
            i.point(2, 5, 0xF08C94);
            i.point(6, 5, 0xF08C94);
        }
        _ => papillon(&mut i, 0xDDF1FC, 0x8FBFE8, true),
    }
    i
}

/// Un papillon en vol, ailes ouvertes ou repliées (dessin réduit de moitié par rapport à l'icône).
pub fn vol(n: usize, ouvert: bool) -> Image {
    let mut i = Image::new(11, 9);
    let (a, b) = match n {
        0 => (0xFFFDF6, 0xD9D3E0),
        1 => (0xFFE57E, 0xF6B85E),
        2 => (0x7FC0F4, 0x5570B8),
        10 => (0xC4AFC9, 0x9D86AC),
        _ => (0xE6F6FF, 0x9CC8EC),
    };
    if ouvert {
        i.lettres(0, 0, "\n.aa...aa.\naaab.baaa\naaab.baaa\n.aabkbaa.\n..abkba..\n..bb.bb..\n", |c| match c { 'a' => a, 'b' => b, _ => 0x6B5264 });
    } else {
        i.lettres(2, 0, "\n.a..a\n.a..a\n.ab.a\n.abka\n..bk.\n..b..\n", |c| match c { 'a' => a, 'b' => b, _ => 0x6B5264 });
    }
    i
}

// ---------- Objets du sac ----------

pub fn fruit(n: usize) -> Image {
    let mut i = Image::new(12, 12);
    nature::fruit(&mut i, ESSENCES[n], 1, 1);
    grandir(&i)
}

/// Centre un petit dessin dans une icône.
fn grandir(i: &Image) -> Image {
    let (r, _, _) = i.rogner();
    let mut g = Image::new(COTE, COTE);
    g.coller(&r, (COTE - r.w) / 2, (COTE - r.h) / 2);
    g
}

pub fn fleur(n: usize) -> Image {
    grandir(&nature::fleur(n, 2))
}

pub fn coquillage(n: usize) -> Image {
    grandir(&nature::coquillage(n))
}

/// Sachet de graines.
pub fn graines(n: usize) -> Image {
    let mut i = Image::new(COTE, COTE);
    i.rect(5, 3, 12, 16, 0xFFF6E4);
    i.rect(5, 3, 12, 3, 0xA8CF96);
    i.rect(15, 6, 2, 13, 0xE9D6C6);
    i.contour_doux();
    let c = PETALES[n];
    for (dx, dy) in [(0, -2), (2, 0), (0, 2), (-2, 0)] {
        i.rect(10 + dx, 10 + dy, 2, 2, mele(c, 0x8D6A9C, 0.08));
    }
    i.rect(10, 10, 2, 2, 0xFFCF5A);
    i.rect(9, 15, 4, 1, 0x8CCB84);
    i
}

/// Rouleau de papier peint, ou lattes de parquet.
pub fn rouleau(couleur: impl Fn(i32, i32) -> Couleur, sol: bool) -> Image {
    let mut i = Image::new(COTE, COTE);
    if sol {
        for y in 0..12 {
            for x in 0..16 {
                i.point(x + 3, y + 5, couleur(x, y + 2));
            }
        }
        i.rect(3, 17, 16, 2, 0xC9A48C);
    } else {
        for y in 0..15 {
            for x in 0..11 {
                i.point(x + 6, y + 4, couleur(x + 1, y + 2));
            }
        }
        i.boule_carree(11.5, 4.0, 7.5, 2.4, 2.4, [0xFFFFFF, 0xFFF6EA, 0xE3D3CC]);
    }
    i.contour_doux();
    i
}

/// Une tenue, à plat sur un cintre invisible : on garde le buste d'un personnage.
pub fn vetement(v: &crate::objets::Vetement) -> Image {
    use crate::persos::*;
    let tenue = Tenue { coupe: v.coupe, couleur: v.couleur, seconde: v.seconde, chapeau: Chapeau::Aucun };
    let mut i = habit(&tenue);
    i = grandir(&i);
    i
}

pub fn chapeau(c: crate::persos::Chapeau) -> Image {
    if c == crate::persos::Chapeau::Aucun {
        return grandir(&nommee("Croix").unwrap_or_default());
    }
    let (r, _, _) = crate::persos::coiffe(c).rogner();
    let mut g = Image::new(r.w.max(COTE), r.h.max(COTE));
    g.coller(&r, (g.w - r.w) / 2, (g.h - r.h) / 2);
    g
}

/// Réduit un meuble à une icône de sac, sans le flouter : on garde un pixel sur deux s'il est grand.
pub fn vignette(i: &Image) -> Image {
    let k = if i.w > 27 || i.h > 27 { 2 } else { 1 };
    let mut v = Image::new((i.w + k - 1) / k, (i.h + k - 1) / k);
    for y in 0..v.h {
        for x in 0..v.w {
            // Le premier pixel plein du carré : les traits fins survivent.
            let c = (0..k * k).map(|n| i.lire(x * k + n % k, y * k + n / k)).find(|c| *c != 0).unwrap_or(0);
            if c != 0 {
                v.point(x, y, c);
            }
        }
    }
    v
}

// ---------- Interface ----------

fn encre(c: char) -> Couleur {
    match c {
        '#' => 0x5A4655,
        'w' => 0xFFFDF6,
        'r' => 0xF08CA4,
        'R' => 0xFFC4D2,
        'd' => 0xD4708E,
        'j' => 0xFFE08A,
        'J' => 0xE8B45A,
        'o' => 0xC48F4E,
        'b' => 0xD9AC80,
        'B' => 0xB4836A,
        'c' => 0xF0CFA2,
        'v' => 0xA3D78E,
        'V' => 0x6BA97E,
        'g' => 0xCDBFCB,
        'l' => 0xA9D9DE,
        'L' => 0x7FB9C9,
        _ => 0xFF00FF,
    }
}

const SAC: &str = "
....####....
...#....#...
..#.####.#..
.##bccbb##..
#bccccbbbb#.
#bcccbbbbB#.
#bb##jj##B#.
#bbbbjobbB#.
#bccccbbbB#.
#bcccbbbBB#.
#BbbbbbBBB#.
.#########..";

const CARNET: &str = "
.##########.
#rrrrrrrrrd#
#rRrrwwrrrd#
#rrrwwwwrrd#
#rRrwwwwrrd#
#rrrrwwrrrd#
#rRrrrrrrrd#
#rrrwwwwrrd#
#rRrrrrrrrd#
#dddddddddd#
#wwwwwwwwww#
.##########.";

const ROUAGE: &str = "
....###....
.##.#g#.##.
#gg##g##gg#
#ggggggggg#
.#gg###gg#.
##g#...#g##
#gg#...#gg#
##g#...#g##
.#gg###gg#.
#ggggggggg#
#gg##g##gg#
.##.#g#.##.
....###....";

const BOUTON: &str = "
...#####...
..#jjjjj#..
.#jwjjjjJ#.
#jwjjjjjjJ#
#jjj#j#jjJ#
#jjjjjjjjJ#
#jjj#j#jjJ#
#jjjjjjjJJ#
.#jjjjjJJ#.
..#JJJJJ#..
...#####...";

const PETIT_BOUTON: &str = "
..####..
.#jjjJ#.
#jwjjjJ#
#jj##jJ#
#jj##jJ#
#jjjjJJ#
.#JJJJ#.
..####..";

const COEUR: &str = "
.##..##.
#rr##rr#
#rwrrrd#
#rrrrrd#
.#rrrd#.
..#rd#..
...##...";

const COEUR_VIDE: &str = "
.gg..gg.
g..gg..g
g......g
g......g
.g....g.
..g..g..
...gg...";

const CROIX: &str = "
##...##
###.###
.#####.
..###..
.#####.
###.###
##...##";

const DROITE: &str = "
##...
###..
.###.
..###
.###.
###..
##...";

const COCHE: &str = "
.......##
......###
##...###.
###.###..
.#####...
..###....
...#.....";

const TOURNER: &str = "
..#####..
.##...##.
##.....##
##.......
##....#..
##...###.
.##.#####
..##..#..
...####..";

const BOITE_RANGER: &str = "
.#########.
#ccccccccb#
#bbbbbbbbB#
.#########.
.#bbb#bbB#.
.#bb##bbB#.
.#bbbbbbB#.
.#BBBBBBB#.
.#########.";

const LETTRE: &str = "
###########
#w#wwwww#w#
#ww#www#ww#
#www#r#www#
#wwwwrwwww#
#wwwwwwwww#
###########";

const PELLE: &str = "
..vv...vv..
.vVvv.vvVv.
.vvVvvvVvv.
..vvvVvvv..
....vVv....
.....V.....
.....V.....
..#######..
.#bbbbbbb#.
.#bcbbbbB#.
..#bbbbB#..
..#######..";

/// Dessins nommés, demandés par la page : `<i data-dessin="Sac"></i>`.
pub fn nommee(nom: &str) -> Option<Image> {
    let art = match nom {
        "Sac" => SAC,
        "Carnet" => CARNET,
        "Rouage" => ROUAGE,
        "Bouton" => BOUTON,
        "PetitBouton" => PETIT_BOUTON,
        "Coeur" => COEUR,
        "CoeurVide" => COEUR_VIDE,
        "Croix" => CROIX,
        "Droite" => DROITE,
        "Gauche" => return Some(Image::depuis(DROITE, encre).miroir()),
        "Coche" => COCHE,
        "Tourner" => TOURNER,
        "Ranger" => BOITE_RANGER,
        "Lettre" => LETTRE,
        "Decorer" => PELLE,
        _ => return None,
    };
    Some(Image::depuis(art, encre))
}

// ---------- Bulles au-dessus des têtes ----------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Humeur {
    Coeur,
    Note,
    Surprise,
    Points,
    Dodo,
    Soleil,
    Fleur,
    Idee,
}

pub fn bulle(h: Humeur) -> Image {
    let mut i = Image::new(17, 18);
    i.galet(1, 1, 15, 12, 0xFFFDF6);
    i.point(2, 2, 0xFFFDF6);
    i.rect(6, 13, 4, 1, 0xFFFDF6);
    i.rect(7, 14, 2, 1, 0xFFFDF6);
    i.contour(ENCRE);
    let mut l = |art: &str, x, y| i.lettres(x, y, art, encre);
    match h {
        Humeur::Coeur => l(".rr.rr.\nrwrrrrr\nrrrrrrr\n.rrrrr.\n..rrr..\n...r...", 5, 4),
        Humeur::Note => l("..LLLL\n..L..L\n..L..L\n..L..L\nLLL.LL\nLL..LL", 5, 4),
        Humeur::Surprise => l("dd\ndd\ndd\ndd\n..\ndd", 7, 4),
        Humeur::Points => l("##.##.##\n##.##.##", 4, 6),
        Humeur::Dodo => l("LLLL...\n..L....\n.L..LLL\nLLLL.L.\n....LLL", 5, 4),
        Humeur::Soleil => l("..J..J.\n...jj..\nJ.jjjj.\n..jjjjJ\n...jj..\n..J..J.", 5, 4),
        Humeur::Fleur => l("..rr..\n.rrrr.\nrrjjrr\nrrjjrr\n.rrrr.\n..rr..", 5, 4),
        Humeur::Idee => l(".jjjj.\njwjjjj\njjjjjj\n.jjjj.\n..gg..\n..gg..", 5, 4),
    }
    i
}

/// Petite pastille : quelqu'un a quelque chose à dire.
pub fn pastille() -> Image {
    let mut i = Image::new(9, 12);
    i.lettres(0, 0, "\n..###..\n.#jjj#.\n#jj#jj#\n#jj#jj#\n#jj#jj#\n#jjjjj#\n#jj#jj#\n.#jjj#.\n..###..", encre);
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icones_entieres() {
        let page = include_str!("../web/index.html");
        for m in page.split("data-dessin=\"").skip(1) {
            let nom = m.split('"').next().unwrap();
            assert!(nommee(nom).is_some(), "dessin inconnu : {nom}");
        }
        for n in 0..NB_POISSONS {
            assert!(poisson(n).px.iter().filter(|c| **c != 0).count() > 40);
        }
        for n in 0..NB_INSECTES {
            assert!(insecte(n).px.iter().filter(|c| **c != 0).count() > 40);
        }
        for nom in ["Sac", "Carnet", "Rouage", "Bouton", "Coeur"] {
            assert!(nommee(nom).unwrap().px.iter().all(|c| *c != 0xFFFF_00FF), "{nom}");
        }
    }
}
