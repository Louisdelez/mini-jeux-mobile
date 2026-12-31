//! Les meubles : chacun est dessiné sur une planche, pieds au milieu en bas.

use crate::nature::{PETALES, fleur};
use crate::toile::{Couleur, ENCRE, Image, lueur, mele, ton, tons, vitre};

/// Où se pose un meuble.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Genre {
    Sol,
    /// Sous les autres, on marche dessus.
    Tapis,
    Mur,
}

/// Ce que l'on peut faire avec.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Usage {
    Rien,
    /// S'asseoir, à cette hauteur au-dessus du sol.
    Assise(i32),
    Dormir,
    /// Lampe qu'on allume et qu'on éteint : rayon.
    Lampe(i32),
    Musique,
}

#[derive(Clone, Copy, Debug)]
pub struct Meuble {
    pub nom: &'static str,
    /// Taille au sol, en cases de 16 pixels.
    pub l: i32,
    pub h: i32,
    pub prix: u32,
    pub genre: Genre,
    pub usage: Usage,
    /// Fait pour le jardin : Ficelle le range à part.
    pub jardin: bool,
}

const fn m(nom: &'static str, l: i32, h: i32, prix: u32, genre: Genre, usage: Usage) -> Meuble {
    Meuble { nom, l, h, prix, genre, usage, jardin: false }
}
const fn j(nom: &'static str, l: i32, h: i32, prix: u32, genre: Genre, usage: Usage) -> Meuble {
    Meuble { nom, l, h, prix, genre, usage, jardin: true }
}

use Genre::{Mur, Sol, Tapis};
use Usage::{Assise, Dormir, Lampe, Musique, Rien};

/// L'ordre compte : les sauvegardes retiennent les rangs. On n'ajoute qu'à la fin.
pub const MEUBLES: [Meuble; 46] = [
    m("Lit douillet", 2, 2, 240, Sol, Dormir),
    m("Table ronde", 2, 1, 160, Sol, Rien),
    m("Chaise en bois", 1, 1, 80, Sol, Assise(6)),
    m("Fauteuil moelleux", 1, 1, 220, Sol, Assise(6)),
    m("Canapé nuage", 2, 1, 380, Sol, Assise(6)),
    m("Lampe champignon", 1, 1, 180, Sol, Lampe(54)),
    m("Lampadaire", 1, 1, 200, Sol, Lampe(66)),
    m("Bibliothèque", 2, 1, 420, Sol, Rien),
    m("Commode", 2, 1, 260, Sol, Rien),
    m("Monstera", 1, 1, 120, Sol, Rien),
    m("Cactus fleuri", 1, 1, 90, Sol, Rien),
    m("Poêle à bois", 1, 1, 460, Sol, Lampe(60)),
    m("Cheminée", 2, 1, 800, Sol, Lampe(78)),
    m("Tourne-disque", 1, 1, 520, Sol, Musique),
    m("Aquarium", 2, 1, 560, Sol, Lampe(40)),
    m("Horloge à balancier", 1, 1, 340, Sol, Rien),
    m("Cuisinière", 1, 1, 420, Sol, Rien),
    m("Frigo pastel", 1, 1, 380, Sol, Rien),
    m("Baignoire à mousse", 2, 1, 640, Sol, Rien),
    m("Grosse peluche", 1, 1, 200, Sol, Rien),
    m("Pouf", 1, 1, 110, Sol, Assise(4)),
    m("Pile de livres", 1, 1, 70, Sol, Rien),
    m("Chevalet", 1, 1, 190, Sol, Rien),
    m("Machine à coudre", 1, 1, 300, Sol, Rien),
    m("Piano droit", 2, 1, 900, Sol, Musique),
    m("Table chauffante", 2, 2, 540, Sol, Lampe(36)),
    m("Tapis rond", 2, 2, 140, Tapis, Rien),
    m("Tapis rayé", 3, 2, 180, Tapis, Rien),
    m("Tapis marguerite", 2, 2, 210, Tapis, Rien),
    m("Guirlande lumineuse", 2, 1, 150, Mur, Lampe(46)),
    m("Tableau de mer", 1, 1, 130, Mur, Rien),
    m("Fenêtre ronde", 1, 1, 160, Mur, Rien),
    m("Étagère à bocaux", 2, 1, 170, Mur, Rien),
    j("Lanterne", 1, 1, 120, Sol, Lampe(60)),
    j("Banc", 2, 1, 200, Sol, Assise(6)),
    j("Barrière", 1, 1, 30, Sol, Rien),
    j("Épouvantail rigolo", 1, 1, 160, Sol, Rien),
    j("Puits", 2, 1, 480, Sol, Rien),
    j("Balançoire", 2, 1, 420, Sol, Assise(8)),
    j("Pot de fleurs", 1, 1, 60, Sol, Rien),
    j("Nappe de pique-nique", 2, 2, 180, Tapis, Rien),
    j("Petite tente", 2, 2, 360, Sol, Rien),
    j("Parasol", 1, 1, 150, Sol, Rien),
    j("Sapin de fête", 1, 1, 300, Sol, Lampe(50)),
    j("Bonhomme de neige", 1, 1, 140, Sol, Rien),
    j("Arche fleurie", 2, 1, 520, Sol, Rien),
];

pub const LIT: usize = 0;
pub const LAMPE_CHAMPIGNON: usize = 5;
pub const TAPIS_ROND: usize = 26;
pub const FENETRE: usize = 31;
pub const BANC: usize = 34;

const L: i32 = 64;
const H: i32 = 76;
/// Milieu du bas, sur la planche.
const X: i32 = 32;
const Y: i32 = 72;

const BOIS: [Couleur; 3] = [0xF0CFA2, 0xD9AC80, 0xB4836A];
const CREME: [Couleur; 3] = [0xFFFDF6, 0xFFF3E2, 0xE6D2C6];
const VERT: [Couleur; 3] = [0xBCE4A0, 0x8FC98C, 0x68A67C];

fn couche(i: &mut Image, f: impl FnOnce(&mut Image)) {
    let mut c = Image::new(i.w, i.h);
    f(&mut c);
    c.contour_doux();
    i.coller(&c, 0, 0);
}

/// Bloc en volume : dessus clair, face, et une ombre à droite.
fn bloc(i: &mut Image, x: i32, y: i32, l: i32, h: i32, dessus: i32, t: [Couleur; 3]) {
    i.rect(x, y, l, h, t[1]);
    i.rect(x, y, l, dessus, t[0]);
    i.rect(x + l - 2, y + dessus, 2, h - dessus, t[2]);
    i.rect(x, y + h - 2, l, 2, t[2]);
}

/// Dessine un meuble ; renvoie l'image et la place de ses pieds.
pub fn meuble(n: usize, allume: bool) -> (Image, (i32, i32)) {
    let mut i = Image::new(L, H);
    let lampe = |c: Couleur, eteinte: Couleur| if allume { lueur(c) } else { eteinte };
    match n {
        0 => {
            couche(&mut i, |i| {
                i.galet(18, 32, 29, 14, BOIS[1]);
                i.rect(20, 33, 25, 2, BOIS[0]);
                i.ovale(32.5, 32.0, 6.0, 4.0, BOIS[1]);
            });
            couche(&mut i, |i| i.galet(19, 39, 27, 32, CREME[1]));
            couche(&mut i, |i| {
                i.boule_carree(26.0, 43.5, 5.5, 3.8, 2.8, CREME);
                i.boule_carree(39.0, 43.5, 5.5, 3.8, 2.8, CREME);
            });
            couche(&mut i, |i| {
                let t = tons(0xF7A9C2);
                for y in 49..71 {
                    for x in 18..47 {
                        let c = if y < 52 { 0xFFF3E2 } else if (x - 18) % 8 < 4 && (y - 52) % 8 < 4 || (x - 18) % 8 >= 4 && (y - 52) % 8 >= 4 { t[1] } else { 0xFBC3D2 };
                        i.point(x, y, if y > 67 { mele(c, 0x8D6A9C, 0.22) } else { c });
                    }
                }
            });
        }
        1 => {
            couche(&mut i, |i| {
                i.rect(30, 58, 5, 12, BOIS[2]);
                i.rect(26, 69, 13, 3, BOIS[1]);
            });
            couche(&mut i, |i| {
                i.boule_carree(32.5, 56.0, 14.0, 7.0, 2.2, CREME);
                for x in 19..47 {
                    let y = 58 + ((1.0 - ((x as f32 + 0.5 - 32.5) / 14.0).powi(2)).max(0.0).sqrt() * 4.0) as i32;
                    i.rect(x, y, 1, 4 + (x % 4 == 1 || x % 4 == 2) as i32, if x % 8 < 4 { 0xF7A9C2 } else { 0xFFF3E2 });
                }
            });
            couche(&mut i, |i| {
                i.boule_carree(27.0, 52.0, 4.0, 3.4, 2.2, tons(0xA9D9DE));
                i.rect(31, 51, 2, 2, 0xA9D9DE);
                i.rect(26, 47, 2, 2, 0xF7A9C2);
            });
            couche(&mut i, |i| i.galet(35, 52, 6, 5, 0xFFFDF6));
            i.rect(36, 53, 4, 1, 0xC48F6E);
        }
        2 => {
            couche(&mut i, |i| {
                i.galet(26, 46, 13, 14, BOIS[1]);
                i.rect(28, 48, 9, 3, BOIS[0]);
                for x in [29, 32, 35] {
                    i.rect(x, 52, 1, 7, BOIS[2]);
                }
            });
            couche(&mut i, |i| {
                i.rect(26, 60, 13, 5, BOIS[0]);
                i.rect(27, 60, 11, 3, 0xF7A9C2);
                i.rect(26, 65, 3, 6, BOIS[1]);
                i.rect(36, 65, 3, 6, BOIS[2]);
            });
        }
        3 | 4 => {
            let (x, l, c) = if n == 3 { (22, 21, 0x9FCFC0) } else { (15, 35, 0xC3D3F2) };
            let t = tons(c);
            couche(&mut i, |i| {
                let r = l / if n == 3 { 1 } else { 2 };
                for k in 0..l / r {
                    i.boule_carree(x as f32 + r as f32 * (k as f32 + 0.5), 53.0, r as f32 / 2.0 + 0.5, 9.5, 2.8, t);
                }
            });
            couche(&mut i, |i| {
                i.rect(x + 1, 58, l - 2, 12, t[1]);
                i.rect(x + 1, 66, l - 2, 4, t[2]);
                i.rect(x + 3, 58, l - 6, 5, t[0]);
            });
            couche(&mut i, |i| {
                i.boule_carree(x as f32 + 2.5, 63.0, 3.5, 7.0, 2.6, t);
                i.boule_carree((x + l) as f32 - 2.5, 63.0, 3.5, 7.0, 2.6, t);
            });
            couche(&mut i, |i| i.boule_carree(x as f32 + l as f32 * 0.5 + 1.0, 56.0, 4.5, 3.8, 2.8, tons(if n == 3 { 0xFFE08A } else { 0xF7A9C2 })));
        }
        5 => {
            couche(&mut i, |i| i.boule_carree(32.5, 66.0, 4.0, 5.5, 2.4, CREME));
            couche(&mut i, |i| {
                let t = tons(0xF0858A);
                i.forme(32.5, 60.0, 10.0, 11.0, 2.2, |u, v, _, _| {
                    (v < 0.15).then(|| if allume { lueur(if v > -0.12 { 0xFFB08E } else { [0xFFE3BE, 0xFFB79C, 0xF79A8C][ton(u, v * 1.5 + 0.5)] }) } else if v > -0.12 { t[2] } else { t[ton(u, v * 1.5 + 0.5)] })
                });
            });
            for (x, y, r) in [(28.0, 54.0, 1.8), (36.0, 53.0, 2.2), (33.0, 58.0, 1.3), (39.0, 58.0, 1.2)] {
                i.ovale(x, y, r, r, lampe(0xFFFFF0, 0xFFF6E8));
            }
        }
        6 => {
            couche(&mut i, |i| {
                i.rect(32, 38, 2, 32, 0xB9806A);
                i.boule_carree(33.0, 70.0, 6.0, 2.2, 2.2, BOIS);
            });
            couche(&mut i, |i| {
                for y in 0..13 {
                    let d = 5 + y / 2;
                    for x in 33 - d..33 + d {
                        i.point(x, 28 + y, lampe(if x < 30 { 0xFFFBE2 } else { 0xFFEDB8 }, if x < 30 { 0xFFF9EA } else if x > 38 { 0xE8D5BC } else { 0xFBEBD0 }));
                    }
                }
                for x in 23..43 {
                    if x % 3 == 0 {
                        i.point(x, 41, 0xF7A9C2);
                    }
                }
            });
        }
        7 => {
            couche(&mut i, |i| bloc(i, 16, 26, 33, 45, 3, BOIS));
            let livres = [0xF08C94, 0x8FBFE0, 0xF6C873, 0xA8CF96, 0xC0A8E4, 0xFFF3E2, 0x8CC4BE, 0xEF9A78];
            for e in 0..3 {
                let y = 31 + e * 13;
                i.rect(18, y, 28, 11, 0x9A7064);
                let mut x = 19;
                let mut k = e as usize * 3;
                while x < 44 {
                    let l = 2 + (k % 3 == 1) as i32;
                    let h = 7 + (k * 5 % 3) as i32;
                    if !(e == 1 && (30..38).contains(&x)) {
                        i.rect(x, y + 11 - h, l, h, livres[k % 8]);
                        i.rect(x, y + 12 - h, l, 1, mele(livres[k % 8], 0xFFFFFF, 0.5));
                    }
                    x += l + (k % 4 == 3) as i32;
                    k += 1;
                }
            }
            couche(&mut i, |i| i.galet(32, 50, 5, 4, 0xF7A9C2));
            i.rect(33, 46, 1, 4, VERT[2]);
            i.rect(31, 46, 6, 2, VERT[1]);
        }
        8 => {
            couche(&mut i, |i| bloc(i, 17, 46, 31, 24, 4, CREME));
            for y in [51, 57, 63] {
                i.rect(19, y, 26, 5, 0xF4E2D2);
                i.rect(19, y + 5, 26, 1, 0xD9C2B6);
                i.rect(25, y + 2, 2, 2, 0xE4B25E);
                i.rect(37, y + 2, 2, 2, 0xE4B25E);
            }
            couche(&mut i, |i| {
                i.boule(40.0, 38.0, 5.0, 6.0, tons(0xF6D27E));
                i.rect(39, 43, 3, 4, 0xE4B25E);
            });
            i.ovale(40.0, 38.0, 3.4, 4.4, 0xD5EDF6);
            i.rect(38, 35, 2, 2, 0xFFFFFF);
            couche(&mut i, |i| i.galet(21, 41, 9, 6, 0xF7A9C2));
        }
        9 => {
            couche(&mut i, |i| {
                for (x, y, r) in [(24.0, 48.0, 5.5), (41.0, 47.0, 5.5), (32.5, 40.0, 6.0), (27.0, 56.0, 4.5), (39.0, 56.0, 4.5)] {
                    i.boule(x, y, r, r * 0.8, VERT);
                }
            });
            for (a, b) in [((32, 62), (24, 48)), ((33, 62), (41, 47)), ((32, 62), (32, 40))] {
                i.ligne(a, b, VERT[2]);
            }
            for (x, y) in [(20, 49), (27, 45), (38, 44), (45, 48), (29, 37), (36, 39)] {
                i.gomme(x, y);
            }
            couche(&mut i, |i| i.boule_carree(32.5, 65.5, 6.5, 6.0, 3.0, tons(0xF0B79A)));
        }
        10 => {
            couche(&mut i, |i| {
                i.boule_carree(32.5, 54.0, 5.0, 9.0, 2.4, VERT);
                i.boule_carree(24.5, 53.0, 2.4, 4.0, 2.4, VERT);
                i.rect(25, 55, 5, 3, VERT[1]);
                i.boule_carree(40.5, 49.0, 2.4, 4.0, 2.4, VERT);
                i.rect(36, 51, 4, 3, VERT[1]);
            });
            for (x, y) in [(31, 49), (34, 53), (31, 57), (24, 51), (40, 47)] {
                i.point(x, y, 0xFFFDF6);
            }
            couche(&mut i, |i| i.boule(32.5, 45.0, 3.0, 2.4, tons(0xF7A9C2)));
            couche(&mut i, |i| i.boule_carree(32.5, 66.0, 6.0, 5.5, 3.0, tons(0xA9C4EA)));
        }
        11 => {
            couche(&mut i, |i| {
                i.rect(31, 22, 4, 24, 0x8E7F9C);
                i.rect(34, 22, 1, 24, 0x72657F);
            });
            couche(&mut i, |i| {
                i.boule_carree(32.5, 56.0, 9.5, 11.0, 3.2, [0xA99AB6, 0x8E7F9C, 0x72657F]);
                i.rect(24, 66, 3, 5, 0x72657F);
                i.rect(38, 66, 3, 5, 0x72657F);
                i.rect(22, 45, 21, 2, 0xB7A9C2);
            });
            couche(&mut i, |i| i.galet(27, 52, 11, 10, lampe(0xFFB45E, 0x54465E)));
            if allume {
                for (x, y, h) in [(29, 57, 4), (31, 54, 7), (33, 56, 5), (35, 55, 6)] {
                    i.rect(x, y, 2, h, lueur(0xFFE38C));
                }
            }
        }
        12 => {
            couche(&mut i, |i| {
                for y in 32..71 {
                    for x in 15..50 {
                        let r = (y - 32) / 5;
                        let joint = (y - 32) % 5 == 4 || (x + r % 2 * 4) % 8 == 0;
                        i.point(x, y, if joint { 0xC98C82 } else if x > 45 { 0xD79C90 } else { 0xEDB5A4 });
                    }
                }
            });
            couche(&mut i, |i| bloc(i, 13, 28, 39, 6, 2, BOIS));
            couche(&mut i, |i| i.forme(32.5, 71.0, 10.5, 21.0, 2.8, |_, v, _, _| (v < 0.0).then_some(0x5F4C5E)));
            i.rect(25, 67, 15, 3, 0x9A6A5C);
            i.rect(27, 65, 11, 2, 0xB4836A);
            if allume {
                for (x, y, h, c) in [(26, 60, 6, 0xFFA45E), (29, 56, 10, 0xFFB45E), (33, 58, 8, 0xFFA45E), (36, 61, 5, 0xFFB45E), (30, 61, 5, 0xFFE99C), (34, 62, 4, 0xFFE99C)] {
                    i.rect(x, y, 3, h, lueur(c));
                }
            }
            couche(&mut i, |i| {
                i.galet(18, 22, 5, 6, 0xA9D9DE);
                i.galet(41, 20, 6, 8, 0xF6D27E);
            });
        }
        13 => {
            couche(&mut i, |i| bloc(i, 23, 56, 19, 15, 4, BOIS));
            i.rect(26, 62, 11, 6, BOIS[2]);
            for x in (27..37).step_by(2) {
                i.rect(x, 62, 1, 6, BOIS[1]);
            }
            couche(&mut i, |i| i.boule_carree(31.0, 55.0, 7.5, 3.0, 2.0, [0x7F7190, 0x65587A, 0x54465E]));
            i.rect(30, 54, 2, 2, 0xF7A9C2);
            couche(&mut i, |i| {
                for k in 0..11 {
                    i.rect(41 - k / 2, 50 - k, 3 + k, 2, if k > 8 { 0xFFE9A6 } else { 0xF6D27E });
                }
            });
        }
        14 => {
            couche(&mut i, |i| bloc(i, 17, 60, 31, 11, 2, BOIS));
            couche(&mut i, |i| {
                i.rect(17, 38, 31, 23, lampe(0xA9E2EE, 0x9AD2E4));
                i.rect(17, 38, 31, 3, 0xB9806A);
                i.rect(18, 56, 29, 5, 0xF3DDB6);
            });
            for x in [21, 24, 41] {
                i.ligne((x, 56), (x + 1, 47), 0x7DBE84);
                i.ligne((x + 1, 56), (x, 50), 0x5E9F7C);
            }
            for (x, y, c) in [(29, 46, 0xFF9E6E), (37, 51, 0xFFD45E), (30, 53, 0xF7A9C2)] {
                i.rect(x, y, 4, 3, c);
                i.point(x + 4, y, c);
                i.point(x + 4, y + 2, c);
                i.point(x, y, 0xFFFFFF);
            }
            for (x, y) in [(27, 43), (35, 44), (36, 42)] {
                i.point(x, y, 0xFFFFFF);
            }
            i.rect(19, 42, 1, 10, 0xDDF6FA);
        }
        15 => {
            couche(&mut i, |i| {
                i.forme(32.5, 30.0, 8.5, 8.5, 2.2, |_, _, _, _| Some(BOIS[1]));
                bloc(i, 26, 32, 13, 38, 0, BOIS);
                i.rect(24, 66, 17, 5, BOIS[2]);
            });
            i.ovale(32.5, 30.0, 6.0, 6.0, 0xFFFDF6);
            i.ligne((32, 30), (32, 26), ENCRE);
            i.ligne((32, 30), (35, 31), ENCRE);
            i.rect(29, 42, 7, 20, 0x8A6058);
            i.rect(32, 42, 1, 12, 0xF6D27E);
            i.ovale(32.5, 56.0, 2.4, 2.4, 0xF6D27E);
        }
        16 => {
            couche(&mut i, |i| bloc(i, 22, 48, 21, 23, 5, [0xFFFDF6, 0xF2B4B0, 0xD58E94]));
            i.galet(25, 57, 15, 10, 0x7E6274);
            i.rect(26, 58, 13, 3, 0x9A7C8C);
            i.rect(25, 54, 15, 1, 0xFFFDF6);
            for x in [26, 31, 36] {
                i.rect(x, 50, 3, 1, 0x8E7F9C);
            }
            couche(&mut i, |i| {
                i.boule_carree(35.0, 44.0, 5.0, 4.0, 2.4, tons(0x8FBFE0));
                i.rect(33, 38, 4, 2, 0x6E93BC);
                i.rect(28, 42, 3, 2, 0x8FBFE0);
            });
        }
        17 => {
            couche(&mut i, |i| {
                let t = tons(0xA9DCC4);
                i.galet(23, 30, 19, 41, t[1]);
                i.rect(24, 31, 3, 38, t[0]);
                i.rect(39, 32, 2, 37, t[2]);
                i.rect(24, 45, 17, 1, t[2]);
            });
            i.rect(26, 38, 2, 5, 0xFFFDF6);
            i.rect(26, 49, 2, 8, 0xFFFDF6);
            for (x, y, c) in [(34, 34, 0xF7A9C2), (31, 39, 0xFFE08A), (35, 50, 0xFFFDF6)] {
                i.rect(x, y, 3, 3, c);
            }
        }
        18 => {
            couche(&mut i, |i| {
                i.rect(45, 46, 2, 14, 0xE4B25E);
                i.rect(41, 46, 5, 2, 0xE4B25E);
            });
            couche(&mut i, |i| {
                i.boule_carree(32.0, 62.0, 16.5, 8.5, 3.0, [0xFFFFFF, 0xFFFDF6, 0xE3D6E4]);
                i.rect(20, 69, 3, 3, 0xE4B25E);
                i.rect(41, 69, 3, 3, 0xE4B25E);
            });
            couche(&mut i, |i| {
                for (x, y, r) in [(20.0, 54.0, 3.5), (26.0, 51.5, 4.5), (33.0, 53.0, 4.0), (39.0, 54.5, 3.4), (30.0, 49.0, 3.0)] {
                    i.boule(x, y, r, r, [0xFFFFFF, 0xEAF6FC, 0xC9E3F0]);
                }
            });
            couche(&mut i, |i| i.boule(37.0, 49.0, 3.0, 2.4, tons(0xFFD45E)));
            i.rect(40, 49, 2, 1, 0xEF9A78);
        }
        19 => {
            let t = tons(0xD9A882);
            couche(&mut i, |i| {
                i.boule(24.0, 45.0, 3.6, 3.6, t);
                i.boule(41.0, 45.0, 3.6, 3.6, t);
            });
            couche(&mut i, |i| {
                i.boule_carree(32.5, 63.0, 9.0, 8.0, 2.2, t);
                i.boule(24.0, 68.0, 4.4, 3.4, t);
                i.boule(41.0, 68.0, 4.4, 3.4, t);
            });
            couche(&mut i, |i| i.boule_carree(32.5, 51.0, 10.0, 8.0, 2.3, t));
            i.ovale(32.5, 64.0, 4.6, 4.4, 0xF6DCC2);
            i.ovale(32.5, 54.0, 4.0, 2.8, 0xF6DCC2);
            for x in [27, 36] {
                i.rect(x, 49, 2, 2, ENCRE);
            }
            i.rect(31, 52, 3, 2, 0x7E524A);
            i.rect(24, 53, 2, 2, 0xF9A9A6);
            i.rect(39, 53, 2, 2, 0xF9A9A6);
            couche(&mut i, |i| {
                i.boule(29.0, 59.0, 2.6, 2.0, tons(0xF08C94));
                i.boule(36.0, 59.0, 2.6, 2.0, tons(0xF08C94));
            });
        }
        20 => couche(&mut i, |i| {
            i.boule_carree(32.5, 64.5, 9.5, 6.8, 2.4, tons(0xF6C873));
            i.rect(24, 64, 17, 1, 0xD9A05E);
            i.rect(32, 58, 2, 2, 0xD9A05E);
        }),
        21 => {
            for (k, (dx, l, c)) in [(0, 17, 0x8FBFE0), (1, 15, 0xF08C94), (-1, 16, 0xF6C873), (1, 13, 0xA8CF96), (0, 12, 0xC0A8E4)].into_iter().enumerate() {
                let y = 67 - k as i32 * 4;
                couche(&mut i, |i| {
                    i.rect(32 - l / 2 + dx, y, l, 4, c);
                    i.rect(32 - l / 2 + dx + l - 4, y + 1, 4, 2, 0xFFFDF6);
                });
            }
            couche(&mut i, |i| i.galet(29, 45, 6, 5, 0xFFFDF6));
            i.rect(30, 46, 4, 1, 0xC48F6E);
        }
        22 => {
            couche(&mut i, |i| {
                i.ligne((32, 34), (24, 71), BOIS[1]);
                i.ligne((33, 34), (41, 71), BOIS[2]);
                i.ligne((25, 34), (25, 34), BOIS[1]);
                i.rect(22, 60, 21, 2, BOIS[1]);
            });
            couche(&mut i, |i| i.rect(22, 39, 21, 20, 0xFFFDF6));
            i.rect(24, 41, 17, 9, 0xBFE4F2);
            i.rect(24, 50, 17, 7, 0xA8CF96);
            i.boule(36.0, 45.0, 2.4, 2.4, tons(0xFFD45E));
            i.boule(29.0, 51.0, 3.6, 3.0, tons(0xF7A9C2));
            i.rect(29, 53, 1, 3, BOIS[2]);
        }
        23 => {
            couche(&mut i, |i| {
                bloc(i, 22, 59, 21, 3, 2, BOIS);
                i.rect(24, 62, 2, 9, 0x8E7F9C);
                i.rect(39, 62, 2, 9, 0x8E7F9C);
                i.rect(28, 68, 9, 2, 0x8E7F9C);
            });
            couche(&mut i, |i| {
                i.rect(25, 56, 15, 3, 0x7FA0CC);
                i.rect(35, 46, 5, 10, 0x9DB9E0);
                i.rect(25, 46, 13, 5, 0x9DB9E0);
                i.rect(26, 51, 3, 4, 0x9DB9E0);
                i.boule(41.5, 50.0, 2.6, 2.6, tons(0xF6D27E));
                i.rect(35, 42, 3, 4, 0xF7A9C2);
            });
            i.rect(22, 58, 9, 3, 0xF7A9C2);
            i.rect(27, 55, 1, 3, 0xFFFFFF);
        }
        24 => {
            couche(&mut i, |i| bloc(i, 16, 36, 33, 34, 4, [0xE3B897, 0xC48F74, 0x9C6C5E]));
            couche(&mut i, |i| {
                i.rect(16, 53, 33, 7, 0xFFFDF6);
                i.rect(16, 58, 33, 2, 0xE3D6D0);
            });
            for x in (19..48).step_by(4) {
                i.rect(x, 53, 2, 3, ENCRE);
            }
            i.rect(24, 42, 17, 9, 0xAF7C66);
            couche(&mut i, |i| i.rect(27, 41, 11, 9, 0xFFFDF6));
            for y in [43, 45, 47] {
                i.rect(29, y, 7, 1, 0xC9B9C6);
            }
            couche(&mut i, |i| {
                i.rect(20, 31, 2, 5, 0xFFFDF6);
                i.rect(43, 31, 2, 5, 0xFFFDF6);
            });
            i.point(20, 30, lueur(0xFFD98C));
            i.point(43, 30, lueur(0xFFD98C));
            i.rect(30, 66, 5, 2, 0xE4B25E);
        }
        25 => {
            couche(&mut i, |i| {
                let t = tons(0xF08C94);
                i.boule_carree(32.5, 60.0, 17.0, 11.5, 3.0, t);
                for x in (18..48).step_by(5) {
                    i.sur(x, 68, t[0]);
                    i.sur(x + 1, 66, t[0]);
                    i.sur(x, 64, t[0]);
                }
            });
            couche(&mut i, |i| i.boule_carree(32.5, 54.0, 12.5, 6.5, 3.4, BOIS));
            couche(&mut i, |i| {
                i.boule(30.0, 51.0, 2.4, 2.2, tons(0xFFA95E));
                i.boule(34.0, 51.5, 2.4, 2.2, tons(0xFFA95E));
                i.boule(32.0, 48.5, 2.4, 2.2, tons(0xFFA95E));
            });
            i.rect(38, 52, 4, 3, 0xA9D9DE);
        }
        26 => i.forme(32.5, 57.0, 16.0, 14.5, 2.0, |u, v, _, _| {
            let d = u.hypot(v);
            Some(if d > 0.90 { 0xE59AA8 } else if d > 0.76 { 0xFFF6EA } else if d > 0.44 { 0xF9BBC6 } else if d > 0.30 { 0xFFF6EA } else { 0xF9BBC6 })
        }),
        27 => {
            for y in 42..71 {
                for x in 9..56 {
                    let b = (x - 9) / 6 % 4;
                    i.point(x, y, [0xA9D3E8, 0xFFF6EA, 0xF6C873, 0xFFF6EA][b as usize]);
                }
            }
            for x in (9..56).step_by(2) {
                i.point(x, 41, 0xFFF6EA);
                i.point(x, 71, 0xE8D8CC);
            }
        }
        28 => {
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                i.ovale(32.5 + a.cos() * 10.5, 57.0 + a.sin() * 9.5, 5.4, 4.8, if k % 2 == 0 { 0xFFFDF6 } else { 0xF7EFE6 });
            }
            i.ovale(32.5, 57.0, 6.4, 5.8, 0xFFD45E);
            i.ovale(31.5, 56.0, 3.4, 3.0, 0xFFE59A);
        }
        29 => {
            for k in 0..29 {
                let y = 50 + ((k as f32 / 28.0 * std::f32::consts::PI).sin() * 7.0) as i32;
                i.point(18 + k, y, 0x7E9A78);
                if k % 5 == 2 {
                    let c = [0xFFE08A, 0xFFB9C8, 0xBCE8F0, 0xD6C6FA][(k / 5 % 4) as usize];
                    i.rect(18 + k, y + 1, 2, 3, lampe(c, mele(c, 0xA99AB6, 0.35)));
                }
            }
        }
        30 => {
            couche(&mut i, |i| i.rect(24, 48, 17, 14, 0xE4B25E));
            i.rect(26, 50, 13, 5, 0xFFD9C4);
            i.rect(26, 55, 13, 5, 0x8BD2E0);
            i.rect(31, 51, 3, 3, 0xFFF0A8);
            i.rect(28, 57, 4, 1, 0xFFFFFF);
            i.rect(34, 58, 3, 1, 0xFFFFFF);
        }
        31 => {
            couche(&mut i, |i| i.ovale(32.5, 54.0, 9.0, 9.0, 0xFFFDF6));
            i.ovale(32.5, 54.0, 7.2, 7.2, vitre(0xBFE4F5));
            i.rect(32, 47, 1, 15, 0xFFFDF6);
            i.rect(25, 54, 15, 1, 0xFFFDF6);
            i.rect(28, 50, 2, 2, 0xFFFFFF);
        }
        32 => {
            couche(&mut i, |i| {
                i.rect(17, 58, 31, 3, BOIS[1]);
                i.rect(20, 61, 2, 3, BOIS[2]);
                i.rect(43, 61, 2, 3, BOIS[2]);
            });
            for (n, x) in [19, 26, 33, 40].into_iter().enumerate() {
                let c = [0xF6A48C, 0xA8CF96, 0xC0A8E4, 0xF6C873][n];
                couche(&mut i, |i| {
                    i.galet(x, 50, 6, 8, 0xE6F4F6);
                    i.rect(x + 1, 48, 4, 2, BOIS[1]);
                });
                i.rect(x + 1, 53, 4, 4, c);
            }
        }
        33 => {
            couche(&mut i, |i| {
                i.rect(31, 44, 3, 27, BOIS[2]);
                i.rect(31, 44, 1, 27, BOIS[1]);
                i.rect(27, 69, 11, 3, 0xB89A98);
            });
            couche(&mut i, |i| {
                i.rect(26, 33, 13, 2, 0x8F6A60);
                i.rect(28, 31, 9, 2, 0x8F6A60);
                i.rect(28, 35, 9, 9, lampe(0xFFE59A, 0xF6E6C6));
                i.rect(27, 44, 11, 2, 0x8F6A60);
            });
            i.rect(31, 38, 3, 4, lampe(0xFFFFF0, 0xE8D5B6));
        }
        34 => {
            couche(&mut i, |i| {
                i.rect(16, 50, 33, 4, BOIS[1]);
                i.rect(16, 55, 33, 3, BOIS[0]);
                i.rect(18, 49, 3, 12, BOIS[2]);
                i.rect(44, 49, 3, 12, BOIS[2]);
            });
            couche(&mut i, |i| {
                i.rect(15, 61, 35, 4, BOIS[0]);
                i.rect(15, 64, 35, 2, BOIS[2]);
                i.rect(18, 66, 3, 5, BOIS[1]);
                i.rect(44, 66, 3, 5, BOIS[2]);
            });
        }
        35 => couche(&mut i, |i| {
            for x in [25, 31, 37] {
                i.rect(x, 53, 4, 18, 0xFFFDF6);
                i.rect(x + 1, 52, 2, 1, 0xFFFDF6);
                i.rect(x + 3, 53, 1, 18, 0xDCCDD2);
            }
            i.rect(24, 57, 18, 3, 0xFFF6EA);
            i.rect(24, 65, 18, 3, 0xEADCD8);
        }),
        36 => {
            couche(&mut i, |i| {
                i.rect(32, 56, 2, 15, BOIS[2]);
                i.rect(20, 52, 25, 3, BOIS[1]);
            });
            couche(&mut i, |i| {
                i.boule_carree(32.5, 57.0, 7.5, 7.0, 3.0, tons(0x8FBFE0));
                i.rect(22, 50, 5, 6, 0x8FBFE0);
                i.rect(38, 50, 5, 6, 0x8FBFE0);
            });
            couche(&mut i, |i| i.boule(32.5, 43.0, 7.0, 6.4, tons(0xFFB366)));
            i.rect(29, 41, 2, 3, ENCRE);
            i.rect(35, 41, 2, 3, ENCRE);
            i.rect(31, 46, 4, 1, ENCRE);
            couche(&mut i, |i| {
                i.rect(24, 37, 18, 2, 0xE8C27A);
                i.rect(28, 31, 10, 6, 0xF3D28C);
            });
            i.rect(28, 35, 10, 2, 0xF08C94);
        }
        37 => {
            couche(&mut i, |i| {
                i.rect(20, 34, 3, 28, BOIS[2]);
                i.rect(43, 34, 3, 28, BOIS[2]);
                i.rect(23, 43, 20, 2, BOIS[1]);
                i.rect(32, 45, 1, 8, 0xD9C2A8);
                i.galet(30, 52, 6, 6, 0xB98F78);
            });
            couche(&mut i, |i| {
                i.boule_carree(33.0, 63.0, 16.0, 8.5, 3.2, [0xE9D5C6, 0xD4B8AC, 0xB89A98]);
                i.ovale(33.0, 57.5, 13.0, 3.6, 0x7FB4D0);
            });
            for (x, y) in [(20, 63), (28, 66), (37, 64), (44, 66), (24, 68)] {
                i.rect(x, y, 5, 1, 0xB89A98);
            }
            couche(&mut i, |i| {
                for y in 0..13 {
                    let d = 5 + y * 13 / 12;
                    i.rect(33 - d, 24 + y, d * 2, 1, if y % 4 == 3 { 0xC96F74 } else { 0xF08C94 });
                }
            });
        }
        38 => {
            couche(&mut i, |i| {
                i.ligne((18, 34), (14, 71), BOIS[2]);
                i.ligne((19, 34), (15, 71), BOIS[1]);
                i.ligne((46, 34), (50, 71), BOIS[2]);
                i.ligne((45, 34), (49, 71), BOIS[1]);
                i.rect(16, 32, 33, 3, BOIS[1]);
            });
            for x in [24, 40] {
                i.rect(x, 35, 1, 26, 0xD9C2A8);
            }
            couche(&mut i, |i| {
                i.rect(22, 61, 21, 3, BOIS[0]);
                i.rect(22, 63, 21, 1, BOIS[2]);
            });
            for (x, c) in [(18, 0xF7A9C2), (24, 0xFFFDF6), (30, 0xFFE08A), (36, 0xF7A9C2), (42, 0xFFFDF6)] {
                i.rect(x, 31, 3, 3, c);
                i.point(x + 3, 33, VERT[1]);
            }
        }
        39 => {
            for (n, dx) in [(0, -7), (3, 6), (1, 0)] {
                i.coller(&fleur(n, 2), 24 + dx, 44 + (dx == 0) as i32 * -2);
            }
            couche(&mut i, |i| {
                i.boule_carree(32.5, 66.0, 9.0, 5.8, 3.0, tons(0xE59A78));
                i.rect(23, 60, 19, 3, 0xF2B08E);
            });
        }
        40 => {
            for y in 42..71 {
                for x in 17..48 {
                    let (a, b) = ((x - 17) / 5 % 2, (y - 42) / 5 % 2);
                    i.point(x, y, [0xFFFDF6, 0xF9BBC6, 0xF08C94][(a + b) as usize]);
                }
            }
            couche(&mut i, |i| {
                i.boule_carree(26.0, 52.0, 6.0, 4.5, 2.6, BOIS);
                i.rect(20, 50, 12, 2, BOIS[2]);
            });
            couche(&mut i, |i| i.boule(38.0, 60.0, 4.0, 3.0, tons(0xFFE9A6)));
            couche(&mut i, |i| i.boule(28.0, 63.0, 2.4, 2.2, tons(0xF07F7F)));
        }
        41 => {
            couche(&mut i, |i| {
                for y in 0..34 {
                    let d = 2 + y / 2;
                    for x in 32 - d..33 + d {
                        let b = (x - 32 + 40) / 6 % 2 == 0;
                        i.point(x, 37 + y, if x > 32 + d - 3 { if b { 0xD9B45E } else { 0xE8D3BE } } else if b { 0xFFDC7A } else { 0xFFF6EA });
                    }
                }
            });
            couche(&mut i, |i| {
                for y in 0..20 {
                    let d = 1 + y / 3;
                    i.rect(32 - d, 51 + y, d * 2 + 1, 1, 0x8A6A78);
                }
            });
            i.rect(32, 30, 1, 7, BOIS[2]);
            i.rect(33, 30, 6, 3, 0xF08C94);
        }
        42 => {
            couche(&mut i, |i| {
                i.rect(32, 40, 2, 31, 0xFFFDF6);
                i.rect(33, 40, 1, 31, 0xDCCDD2);
            });
            couche(&mut i, |i| {
                i.forme(32.5, 44.0, 17.0, 17.0, 2.0, |u, v, _, _| {
                    (v < 0.0).then(|| {
                        let k = ((u / (1.0 - v * v).max(0.05).sqrt() + 1.0) * 3.0) as i32;
                        let c = if k % 2 == 0 { 0x8CD0D8 } else { 0xFFFDF6 };
                        if u > 0.55 || v > -0.12 { mele(c, 0x8D6A9C, 0.2) } else { c }
                    })
                })
            });
        }
        43 => {
            couche(&mut i, |i| i.rect(30, 66, 5, 5, BOIS[2]));
            couche(&mut i, |i| {
                for (haut, bas, l) in [(52, 67, 13), (41, 56, 10), (30, 45, 7)] {
                    for y in haut..bas {
                        let d = 1 + (y - haut) * l / (bas - haut);
                        for x in 32 - d..33 + d {
                            i.point(x, y, if y == bas - 1 || x > 32 + d * 2 / 3 { 0x5F9C86 } else if x < 32 - d / 2 { 0xA4D4A4 } else { 0x7DB994 });
                        }
                    }
                }
            });
            for (n, (x, y)) in [(28, 41), (35, 43), (26, 51), (33, 53), (38, 54), (23, 63), (30, 62), (37, 64), (42, 63)].into_iter().enumerate() {
                let c = [0xFFE08A, 0xFF9EAE, 0xBCE8F0][n % 3];
                i.rect(x, y, 2, 2, lampe(c, mele(c, 0x8D6A9C, 0.2)));
            }
            couche(&mut i, |i| {
                i.rect(32, 24, 1, 6, 0xFFE08A);
                i.rect(29, 26, 7, 2, 0xFFE08A);
                i.rect(30, 28, 5, 1, 0xFFE08A);
            });
        }
        44 => {
            let t = [0xFFFFFF, 0xF3F6FD, 0xCBD8EE];
            couche(&mut i, |i| i.boule(32.5, 62.0, 10.5, 9.5, t));
            couche(&mut i, |i| i.boule(32.5, 47.0, 7.8, 7.2, t));
            i.rect(29, 45, 2, 2, ENCRE);
            i.rect(35, 45, 2, 2, ENCRE);
            i.rect(32, 48, 4, 2, 0xFF9E5E);
            couche(&mut i, |i| {
                i.rect(26, 53, 14, 3, 0xF08C94);
                i.rect(37, 55, 3, 6, 0xF08C94);
            });
            couche(&mut i, |i| {
                i.rect(25, 40, 16, 2, 0x7E6A92);
                i.rect(28, 33, 10, 7, 0x7E6A92);
            });
            i.rect(28, 38, 10, 2, 0xF6D27E);
            for y in [60, 64] {
                i.rect(32, y, 2, 2, ENCRE);
            }
            i.ligne((22, 60), (15, 54), BOIS[2]);
            i.ligne((43, 60), (50, 54), BOIS[2]);
        }
        _ => {
            couche(&mut i, |i| {
                i.forme(32.5, 48.0, 17.0, 20.0, 2.6, |u, v, _, _| (v < 0.05 && u.abs().powf(2.6) + v.abs().powf(2.6) > 0.52).then_some(VERT[ton(u, v)]));
                i.rect(16, 48, 5, 23, VERT[1]);
                i.rect(44, 48, 5, 23, VERT[2]);
            });
            for (n, (x, y)) in [(16, 64), (18, 55), (16, 46), (19, 37), (25, 31), (32, 29), (39, 31), (45, 37), (46, 46), (45, 55), (46, 64)].into_iter().enumerate() {
                let c = PETALES[[0, 1, 5, 0, 1, 3][n % 6]];
                i.rect(x - 1, y, 4, 2, c);
                i.rect(x, y - 1, 2, 4, c);
                i.point(x, y, 0xFFE08A);
            }
        }
    }
    let (image, x0, y0) = i.rogner();
    let bas = match MEUBLES[n].genre {
        Genre::Mur => y0 + image.h,
        Genre::Tapis => 72,
        Genre::Sol => Y,
    };
    (image, (X - x0, bas - y0))
}

// ---------- Murs et sols ----------

pub const NB_PAPIERS: usize = 8;
pub const PAPIERS: [&str; NB_PAPIERS] =
    ["Rayures crème", "Petites fleurs", "Nuages", "Lambris clair", "Vichy menthe", "Nuit étoilée", "Briques roses", "Forêt"];
pub const NB_PARQUETS: usize = 8;
pub const PARQUETS: [&str; NB_PARQUETS] =
    ["Parquet miel", "Carreaux pastel", "Tatami", "Parquet foncé", "Moquette rose", "Damier crème", "Galets", "Pelouse"];

/// Couleur du papier peint au pixel (x, y), y compté depuis le plafond.
pub fn papier(n: usize, x: i32, y: i32) -> Couleur {
    let p = |a: Couleur, b: Couleur, c: bool| if c { a } else { b };
    match n {
        0 => p(0xFFF6E4, 0xFBE9D0, x.rem_euclid(12) < 6),
        1 => {
            let (a, b) = ((x + y.div_euclid(10) % 2 * 7).rem_euclid(14), y.rem_euclid(10));
            match (a, b) {
                (3, 3) | (5, 3) | (4, 2) | (4, 4) => 0xF7A9C2,
                (4, 3) => 0xFFE08A,
                (5, 5) | (6, 4) => 0xA8CF96,
                _ => 0xFFF1EE,
            }
        }
        2 => {
            let (a, b) = ((x + y.div_euclid(16) % 2 * 13).rem_euclid(26), y.rem_euclid(16));
            let n = (b == 8 && (4..16).contains(&a)) || (b == 7 && (4..16).contains(&a)) || (b == 6 && (6..14).contains(&a)) || (b == 5 && (7..11).contains(&a));
            p(0xFFFFFF, 0xC4E4F4, n)
        }
        3 => p(0xD9B08C, if x.rem_euclid(9) == 1 { 0xF6DDBC } else { 0xEBCBA4 }, x.rem_euclid(9) == 0),
        4 => match (x.rem_euclid(8) < 4, y.rem_euclid(8) < 4) {
            (true, true) => 0xA9DCC4,
            (false, false) => 0xF6FCF6,
            _ => 0xD2EEDF,
        },
        5 => {
            let (a, b) = ((x + y.div_euclid(12) * 7).rem_euclid(19), y.rem_euclid(12));
            match (a, b) {
                (5, 5) => 0xFFF6C8,
                (4, 5) | (6, 5) | (5, 4) | (5, 6) => 0xE8D48E,
                (14, 9) | (11, 2) => 0xB9B4E8,
                _ => 0x7F7CB8,
            }
        }
        6 => {
            let r = y.div_euclid(6);
            p(0xE3AFA8, if r % 3 == 0 && x.div_euclid(12) % 2 == 0 { 0xFAD0C4 } else { 0xF6C2B8 }, y.rem_euclid(6) == 5 || (x + r % 2 * 6).rem_euclid(12) == 0)
        }
        _ => {
            let a = (x + y.div_euclid(18) % 2 * 9).rem_euclid(18) - 9;
            let b = y.rem_euclid(18);
            if b < 13 && a.abs() * 2 <= b { p(0x8FC0A0, 0x9FCCAC, a > 0) } else if b >= 13 && b < 16 && a.abs() < 1 { 0xC79A78 } else { 0xD6EBD2 }
        }
    }
}

/// Couleur du sol au pixel (x, y).
pub fn parquet(n: usize, x: i32, y: i32) -> Couleur {
    let p = |a: Couleur, b: Couleur, c: bool| if c { a } else { b };
    match n {
        0 | 3 => {
            let r = y.div_euclid(8);
            let t = if n == 0 { [0xF3CF9E, 0xEBC18E, 0xD3A276] } else { [0xC99A80, 0xBC8B74, 0x9E7064] };
            let k = (x + (r * 37) % 48).rem_euclid(48);
            if y.rem_euclid(8) == 7 || k == 0 { t[2] } else if (r + (x + (r * 37) % 48).div_euclid(48)) % 3 == 0 { t[0] } else { t[1] }
        }
        1 => {
            let k = (x.div_euclid(16) + y.div_euclid(16)).rem_euclid(4) as usize;
            let c = [0xFBD3DA, 0xFFF3DE, 0xCDE6F2, 0xD6EFD6][k];
            p(mele(c, 0x8D6A9C, 0.14), c, x.rem_euclid(16) == 15 || y.rem_euclid(16) == 15)
        }
        2 => {
            let bord = y.rem_euclid(32) < 2 || y.rem_euclid(32) > 29;
            if bord { 0x8FB08E } else { p(0xDCDDA0, 0xD2D392, (y + x.div_euclid(3)) % 2 == 0) }
        }
        4 => p(0xF6B6C6, p(0xFAC6D2, 0xF8BFCC, (x * 7 + y * 13) % 11 == 0), (x * 5 + y * 3) % 7 == 0),
        5 => {
            let c = p(0xFFF6E8, 0xF0DCCB, (x.div_euclid(16) + y.div_euclid(16)) % 2 == 0);
            p(mele(c, 0x8D6A9C, 0.10), c, x.rem_euclid(16) == 15 || y.rem_euclid(16) == 15)
        }
        6 => {
            let r = y.div_euclid(7);
            let (a, b) = ((x + r % 2 * 5).rem_euclid(10) - 5, y.rem_euclid(7) - 3);
            let d = a * a * 2 + b * b * 4;
            if d > 40 { 0xB6A6B4 } else if b < -1 { 0xF1E8EC } else { 0xDCCFD8 }
        }
        _ => {
            let k = crate::maths::grain(x.div_euclid(5), y.div_euclid(5), 12);
            let (a, b) = (x.rem_euclid(5), y.rem_euclid(5));
            if k < 0.3 && ((a, b) == (1, 1) || (a, b) == (2, 2) || (a, b) == (3, 1)) { 0x97CC8C } else if k > 0.95 && (a, b) == (2, 2) { 0xFFFDF2 } else { 0xB0DE98 }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meubles_a_leur_taille() {
        for (n, m) in MEUBLES.iter().enumerate() {
            for allume in [false, true] {
                let (i, pied) = meuble(n, allume);
                assert!(i.w <= m.l * 16 + 20, "{} déborde : {} px", m.nom, i.w);
                assert!(i.w >= 10 && i.h >= 8, "{} trop petit", m.nom);
                assert!(pied.0 > 0 && pied.0 < i.w, "{}", m.nom);
            }
            assert!(m.prix > 0);
        }
    }
}
