//! Les goûters, les plantes du jardin, et les petits dessins de l'interface.

use crate::toile::{Couleur, ENCRE, Image, mele, ton, tons};

// ---------- Goûters ----------

pub struct Plat {
    pub nom: &'static str,
    /// En étoiles ; 0 : ne s'achète pas (la fraise est toujours là, le reste vient du jardin).
    pub prix: u32,
    /// Ce qu'il apporte au ventre, et à la joie.
    pub ventre: f32,
    pub joie: f32,
}

const fn plat(nom: &'static str, prix: u32, ventre: f32, joie: f32) -> Plat {
    Plat { nom, prix, ventre, joie }
}

/// Toujours là, autant qu'on veut : personne n'a jamais le ventre vide.
pub const FRAISE: u8 = 0;

pub const PLATS: [Plat; 14] = [
    plat("Fraise", 0, 0.22, 0.02),
    plat("Carotte", 0, 0.28, 0.04),
    plat("Myrtilles", 0, 0.30, 0.06),
    plat("Pastèque", 0, 0.38, 0.12),
    plat("Citrouille", 0, 0.50, 0.12),
    plat("Cookie", 5, 0.22, 0.12),
    plat("Lait chaud", 6, 0.26, 0.10),
    plat("Brioche", 7, 0.34, 0.08),
    plat("Onigiri", 8, 0.40, 0.08),
    plat("Flan", 9, 0.28, 0.16),
    plat("Glace", 9, 0.24, 0.20),
    plat("Crêpes", 10, 0.42, 0.14),
    plat("Soupe", 10, 0.48, 0.10),
    plat("Fraisier", 14, 0.40, 0.26),
];

/// Côté du dessin d'un goûter.
pub const ASSIETTE: i32 = 22;

fn couche(i: &mut Image, dessin: impl FnOnce(&mut Image)) {
    let mut c = Image::new(i.w, i.h);
    dessin(&mut c);
    c.contour_doux();
    i.coller(&c, 0, 0);
}

pub fn gouter(n: u8) -> Image {
    let mut i = Image::new(ASSIETTE, ASSIETTE);
    match n {
        0 => {
            couche(&mut i, |c| {
                c.forme(11.0, 10.0, 7.5, 9.5, 1.7, |u, v, _, _| (v > -0.45).then_some(tons(0xF56B7C)[ton(u, v)]));
                for (x, y) in [(7, 9), (11, 8), (14, 10), (9, 12), (12, 13), (10, 16)] {
                    c.sur(x, y, 0xFFE3A0);
                }
            });
            couche(&mut i, |c| {
                for (x, y, r) in [(6.0, 6.5, 2.8), (16.0, 6.5, 2.8), (11.0, 7.0, 3.2)] {
                    c.ovale(x, y, r, 1.9, 0x86C97E);
                }
                c.rect(10, 3, 2, 3, 0x6FB56C);
            });
        }
        1 => {
            couche(&mut i, |c| {
                for (dx, h) in [(-3, 5), (0, 7), (3, 5)] {
                    c.ovale(11.0 + dx as f32, 6.0 - h as f32 * 0.4, 1.7, h as f32 * 0.6, if dx == 0 { 0x9ADB8C } else { 0x7CC57A });
                }
            });
            couche(&mut i, |c| {
                for y in 6..20 {
                    let l = (4.6 * (1.0 - ((y - 6) as f32 / 14.0).powf(1.7)) + 0.6) as i32;
                    for x in -l..=l {
                        c.point(11 + x, y, if x < -l / 2 { 0xFFC08A } else if x > l / 2 { 0xE8874E } else { 0xFBA05E });
                    }
                }
                for (x, y) in [(8, 9), (9, 9), (12, 12), (13, 12), (10, 15)] {
                    c.sur(x, y, 0xDE7E4A);
                }
            });
        }
        2 => {
            for (x, y) in [(7.0, 13.0), (15.0, 13.0), (11.0, 8.0), (11.0, 16.0)] {
                couche(&mut i, |c| {
                    c.boule(x, y, 4.4, 4.4, tons(0x7D8FE0));
                    c.point(x as i32, y as i32 - 1, 0x4E5AA8);
                    c.point(x as i32 - 1, y as i32, 0x4E5AA8);
                });
            }
            couche(&mut i, |c| c.ovale(15.0, 5.5, 3.6, 2.0, 0x8ED08A));
        }
        3 => couche(&mut i, |c| {
            for y in 5..18 {
                for x in 1..21 {
                    let d = (x as f32 + 0.5 - 11.0).hypot((y as f32 - 5.0) * 1.0);
                    if y >= 5 && d < 10.4 {
                        c.point(x, y, if d > 8.9 { 0x6DBE77 } else if d > 7.6 { 0xE9F7D2 } else if y < 7 { 0xFFA0A4 } else { 0xF87C86 });
                    }
                }
            }
            for (x, y) in [(6, 8), (11, 7), (15, 9), (9, 11), (13, 12)] {
                c.sur(x, y, 0x5B3E48);
                c.sur(x, y + 1, 0x5B3E48);
            }
        }),
        4 => {
            couche(&mut i, |c| {
                c.boule(6.5, 13.0, 5.0, 6.0, tons(0xF7A050));
                c.boule(15.5, 13.0, 5.0, 6.0, tons(0xEE9446));
                c.boule(11.0, 13.0, 4.6, 6.6, tons(0xFFB060));
            });
            couche(&mut i, |c| {
                c.rect(10, 3, 2, 4, 0x7FA866);
                c.ovale(14.5, 5.0, 3.2, 1.8, 0x8FCB82);
            });
        }
        5 => couche(&mut i, |c| {
            c.boule(11.0, 11.5, 8.6, 8.2, tons(0xE8B478));
            for (x, y) in [(7, 8), (12, 6), (15, 11), (9, 13), (13, 15), (6, 12)] {
                c.rect(x, y, 2, 2, 0x8A5A48);
            }
        }),
        6 => {
            couche(&mut i, |c| c.boule(17.0, 12.0, 3.6, 4.0, tons(0xBFE3F7)));
            for (x, y) in [(17, 10), (17, 11), (17, 12), (17, 13), (18, 11), (18, 12)] {
                i.gomme(x, y);
            }
            couche(&mut i, |c| {
                c.boule_carree(10.0, 12.5, 6.6, 7.2, 4.0, tons(0xCFEAFB));
                c.ovale(10.0, 7.0, 5.6, 1.8, 0xFFFDF6);
                c.lettres(8, 11, ".#.#.\n#####\n.###.\n..#..", |_| 0xF79DB5);
            });
        }
        7 => couche(&mut i, |c| {
            c.boule(11.0, 14.0, 9.0, 5.8, tons(0xF2BC74));
            c.boule(11.0, 9.0, 6.2, 5.0, tons(0xF7C888));
            for (x, y) in [(9, 6), (12, 8), (7, 12), (14, 13), (11, 11)] {
                c.sur(x, y, 0xFFF8E8);
                c.sur(x + 1, y, 0xFFF8E8);
            }
        }),
        8 => couche(&mut i, |c| {
            for y in 3..19 {
                let l = 2.6 + (y - 3) as f32 * 0.46;
                for x in 0..22 {
                    let d = (x as f32 + 0.5 - 11.0).abs();
                    if d < l && !(y == 18 && d > l - 1.0) {
                        c.point(x, y, if x > 14 { 0xEDE4EC } else { 0xFFFDF8 });
                    }
                }
            }
            c.rect(7, 12, 8, 7, 0x4F6158);
            c.rect(7, 12, 2, 7, 0x627A6D);
            // Un petit visage de riz.
            c.point(9, 9, ENCRE);
            c.point(12, 9, ENCRE);
            c.point(8, 10, 0xFFB3BC);
            c.point(13, 10, 0xFFB3BC);
        }),
        9 => couche(&mut i, |c| {
            c.ovale(11.0, 18.0, 9.5, 2.0, 0xE9F2F8);
            for y in 7..18 {
                let l = 5.0 + (y - 7) as f32 * 0.26;
                for x in 0..22 {
                    if (x as f32 + 0.5 - 11.0).abs() < l {
                        c.point(x, y, if y < 10 { 0xB8714E } else if x > 14 { 0xF3CF7E } else { 0xFFE29A });
                    }
                }
            }
            c.ovale(11.0, 7.0, 5.0, 1.8, 0xCB8258);
            for (x, h) in [(7, 12), (11, 13), (14, 11)] {
                c.rect(x, 9, 1, h - 9, 0xB8714E);
            }
            c.boule(11.0, 4.5, 2.0, 2.0, tons(0xF2708F));
        }),
        10 => {
            couche(&mut i, |c| {
                for y in 11..21 {
                    let l = (21 - y) / 2;
                    for x in -l..=l {
                        c.point(11 + x, y, if (x + y).rem_euclid(3) == 0 { 0xDD9F62 } else { 0xF4C586 });
                    }
                }
            });
            couche(&mut i, |c| {
                c.boule(7.5, 9.0, 4.4, 4.2, tons(0xFFB7CC));
                c.boule(14.5, 9.0, 4.4, 4.2, tons(0xBDE8CF));
                c.boule(11.0, 5.0, 4.4, 4.2, tons(0xFFF3D2));
            });
        }
        11 => {
            for (y, n) in [(16.0, 0), (13.0, 1), (10.0, 0)] {
                couche(&mut i, |c| c.boule_carree(11.0, y, 8.6 - n as f32 * 0.4, 2.7, 2.6, [0xFFE3AE, 0xF5C27C, 0xDA9A5C]));
            }
            i.forme(10.5, 8.5, 6.0, 1.6, 2.0, |_, _, _, _| Some(0xE5985A));
            i.rect(15, 9, 2, 6, 0xE5985A);
            couche(&mut i, |c| c.rect(9, 6, 5, 3, 0xFFF3B8));
        }
        12 => {
            couche(&mut i, |c| {
                c.forme(11.0, 10.0, 9.4, 9.0, 2.2, |u, v, _, _| (v > 0.0).then_some(tons(0xF7A3B4)[ton(u, v - 0.5)]));
                c.rect(8, 19, 6, 1, 0xDD8398);
            });
            couche(&mut i, |c| {
                c.ovale(11.0, 10.0, 9.0, 2.8, 0xFFD28C);
                c.rect(6, 9, 2, 2, 0x8ED08A);
                c.rect(12, 10, 3, 1, 0xF58A5A);
                c.rect(10, 8, 2, 1, 0xF58A5A);
            });
            for x in [7, 12] {
                for (k, dx) in [0, 1, 1, 0].into_iter().enumerate() {
                    i.point(x + dx, 5 - k as i32, 0xF3EAF2);
                }
            }
        }
        _ => {
            couche(&mut i, |c| {
                for y in 7..19 {
                    for x in 2..20 {
                        let bas = y >= 9;
                        let c1 = match y {
                            7..=9 => 0xFFFDF6,
                            10..=12 => 0xFFE3A8,
                            13..=14 => 0xF7899B,
                            15..=17 => 0xFFE3A8,
                            _ => 0xE9C184,
                        };
                        if bas || x > 11 - (y - 6) * 5 {
                            c.point(x, y, if x > 15 { mele(c1, 0x7A5A8C, 0.14) } else { c1 });
                        }
                    }
                }
            });
            couche(&mut i, |c| {
                c.forme(11.0, 4.5, 3.4, 4.2, 1.8, |u, v, _, _| Some(tons(0xF56B7C)[ton(u, v)]));
                c.rect(10, 1, 2, 1, 0x86C97E);
            });
        }
    }
    i
}

// ---------- Jardin ----------

pub struct Graine {
    pub nom: &'static str,
    /// Temps de pousse, en minutes, sans arroser.
    pub minutes: f32,
    /// Ce qu'on récolte, ou des étoiles.
    pub plat: Option<u8>,
    pub nombre: u32,
}

pub const GRAINES: [Graine; 5] = [
    Graine { nom: "Carotte", minutes: 3.0, plat: Some(1), nombre: 3 },
    Graine { nom: "Tournesol", minutes: 15.0, plat: None, nombre: 12 },
    Graine { nom: "Myrtille", minutes: 40.0, plat: Some(2), nombre: 4 },
    Graine { nom: "Pastèque", minutes: 120.0, plat: Some(3), nombre: 4 },
    Graine { nom: "Citrouille", minutes: 300.0, plat: Some(4), nombre: 4 },
];

pub const POT: (i32, i32) = (44, 62);

/// Un pot et sa plante. `graine` : rien, ou l'espèce et sa pousse de 0 à 1.
pub fn pot(graine: Option<(u8, f32)>, mouille: bool, vent: f32) -> Image {
    let mut i = Image::new(POT.0, POT.1);
    let (cx, terre) = (22.0, 44.0);
    couche(&mut i, |c| {
        for y in 46..60 {
            let l = 14.5 - (y - 46) as f32 * 0.30;
            for x in 0..44 {
                let u = (x as f32 + 0.5 - cx) / l;
                if u.abs() < 1.0 {
                    let t = tons(0xF0A07E);
                    c.point(x, y, if u < -0.45 { t[0] } else if u > 0.55 { t[2] } else { t[1] });
                }
            }
        }
    });
    couche(&mut i, |c| {
        c.boule_carree(cx, 45.0, 17.0, 3.8, 4.0, tons(0xF7B594));
        c.ovale(cx, 43.6, 14.0, 2.2, if mouille { 0x7E5A58 } else { 0xA97C68 });
    });
    let Some((g, k)) = graine else { return i };
    let vert = [0xA9E09A, 0x86CB82, 0x66AE76];
    let feuille = |i: &mut Image, x: f32, y: f32, s: f32, r: f32| {
        couche(i, |c| c.boule(x + s * r * 0.9, y, r, r * 0.55, vert));
    };
    let v = |h: f32| vent * h * 0.06;
    if k < 0.12 {
        for x in [17, 22, 27] {
            i.rect(x, 42, 2, 1, 0x7A5648);
        }
        return i;
    }
    if k < 0.40 {
        // Une petite pousse, la même pour tous.
        let h = 4.0 + (k - 0.12) * 26.0;
        i.ligne((22, terre as i32 - 1), ((22.0 + v(h)) as i32, (terre - h) as i32), vert[2]);
        feuille(&mut i, 22.0 + v(h), terre - h, -1.0, 3.4);
        feuille(&mut i, 22.5 + v(h), terre - h, 1.0, 3.4);
        return i;
    }
    let mur = k >= 1.0;
    let q = ((k - 0.4) / 0.6).min(1.0);
    match g {
        0 => {
            for (dx, h) in [(-8.0, 12.0), (0.0, 16.0), (8.0, 12.0)] {
                let h = h * (0.5 + q * 0.5);
                for s in [-1.0f32, 0.0, 1.0] {
                    couche(&mut i, |c| c.boule(cx + dx + s * 2.6 + v(h), terre - h * 0.55, 1.8, h * 0.5, vert));
                }
                if mur {
                    couche(&mut i, |c| c.boule(cx + dx, terre - 1.0, 3.2, 2.6, tons(0xFBA05E)));
                }
            }
        }
        1 => {
            let h = 14.0 + q * 18.0;
            let x = cx + v(h);
            couche(&mut i, |c| {
                for y in 0..h as i32 {
                    let xx = (cx + v(y as f32)) as i32;
                    c.rect(xx - 1, terre as i32 - y, 2, 1, vert[1]);
                }
            });
            feuille(&mut i, cx, terre - 9.0, -1.0, 5.0);
            feuille(&mut i, cx + 1.0, terre - 14.0, 1.0, 5.0);
            let y = terre - h;
            if mur {
                couche(&mut i, |c| {
                    for a in 0..12 {
                        let (s, co) = (a as f32 * std::f32::consts::TAU / 12.0).sin_cos();
                        c.ovale(x + co * 6.6, y + s * 6.6, 2.6, 2.6, if a % 2 == 0 { 0xFFD465 } else { 0xFFC24F });
                    }
                });
                couche(&mut i, |c| c.boule(x, y, 5.0, 5.0, tons(0xB47A58)));
                i.point(x as i32 - 2, y as i32 - 1, ENCRE);
                i.point(x as i32 + 1, y as i32 - 1, ENCRE);
                i.rect(x as i32 - 1, y as i32 + 1, 2, 1, ENCRE);
            } else {
                couche(&mut i, |c| c.boule(x, y, 3.0 + q * 2.0, 3.6 + q * 2.0, vert));
            }
        }
        2 => {
            couche(&mut i, |c| {
                let r = 6.0 + q * 3.0;
                c.feuillage(&[(cx - 7.0, terre - r, r), (cx + 7.0 + v(9.0), terre - r, r), (cx + v(16.0), terre - r * 1.8, r)], [0xB9E8A8, vert[0], vert[1], vert[2]], 3);
            });
            if mur {
                for (dx, dy) in [(-10.0, 8.0), (-4.0, 12.0), (3.0, 7.0), (9.0, 10.0), (1.0, 20.0), (-7.0, 17.0), (7.0, 17.0)] {
                    couche(&mut i, |c| c.boule(cx + dx + v(dy), terre - dy, 2.4, 2.4, tons(0x7D8FE0)));
                }
            }
        }
        _ => {
            for (dx, s) in [(-9.0, -1.0), (8.0, 1.0), (-2.0, -1.0), (3.0, 1.0)] {
                feuille(&mut i, cx + dx, terre - 5.0 - q * 4.0 + dx.abs() * 0.4, s, 3.6 + q * 1.6);
            }
            let r = if mur { 9.5 } else { 2.0 + q * 5.0 };
            if g == 3 {
                couche(&mut i, |c| {
                    c.forme(cx, terre - r * 0.7, r * 1.1, r * 0.95, 2.0, |u, w, _, _| {
                        let raie = ((u * 3.2 * (1.0 + w * w * 0.3)).rem_euclid(1.0)) < 0.34;
                        Some(if raie { 0x5FAE6C } else { tons(0x9ADB8C)[ton(u, w)] })
                    });
                });
            } else {
                couche(&mut i, |c| {
                    c.boule(cx - r * 0.55, terre - r * 0.7, r * 0.62, r * 0.82, tons(0xF7A050));
                    c.boule(cx + r * 0.55, terre - r * 0.7, r * 0.62, r * 0.82, tons(0xEE9446));
                    c.boule(cx, terre - r * 0.7, r * 0.56, r * 0.9, tons(0xFFB060));
                    c.rect(cx as i32 - 1, (terre - r * 1.8) as i32, 2, 3, 0x7FA866);
                });
            }
        }
    }
    i
}

// ---------- Icônes ----------

const ROSE: Couleur = 0xF58CA6;

/// Les cinq boutons du bas. `plein` (0 à 1) : ce qui reste est pâle, du haut vers le bas.
pub fn bouton(nom: &str, plein: f32) -> Image {
    let mut i = Image::new(18, 18);
    match nom {
        "salon" => couche(&mut i, |c| {
            // Un ballon.
            c.forme(9.0, 9.0, 7.6, 7.6, 2.0, |u, v, _, _| {
                let a = v.atan2(u) + 0.4;
                let n = (a / std::f32::consts::TAU * 6.0).rem_euclid(6.0) as usize;
                let b = [ROSE, 0xFFF8EC, 0xFFD877, 0xFFF8EC, 0x8FC7EE, 0xFFF8EC][n];
                Some(if u + v > 0.85 { mele(b, 0x7A5A8C, 0.2) } else { b })
            });
            c.ovale(9.0, 9.0, 1.8, 1.8, 0xFFF8EC);
        }),
        "cuisine" => {
            couche(&mut i, |c| {
                c.boule(6.8, 10.5, 5.2, 5.8, tons(0xF2707F));
                c.boule(11.2, 10.5, 5.2, 5.8, tons(0xF2707F));
                c.sur(5, 8, 0xFFFFFF);
                c.sur(5, 9, 0xFFD3DE);
            });
            couche(&mut i, |c| {
                c.rect(8, 2, 2, 4, 0x9A6B52);
                c.ovale(12.5, 3.5, 2.8, 1.6, 0x8ED08A);
            });
        }
        "bain" => {
            couche(&mut i, |c| c.boule(9.5, 12.0, 7.4, 4.6, tons(0xFFDD77)));
            couche(&mut i, |c| c.boule(6.5, 6.5, 4.4, 4.2, tons(0xFFDD77)));
            couche(&mut i, |c| c.rect(1, 7, 3, 2, 0xF7A35C));
            i.rect(5, 5, 2, 2, ENCRE);
            i.rect(11, 11, 4, 1, 0xEDB958);
            i.rect(12, 12, 3, 1, 0xEDB958);
        }
        "chambre" => couche(&mut i, |c| {
            c.forme(9.0, 9.0, 7.6, 7.6, 2.0, |u, v, x, y| {
                let creux = (x as f32 + 0.5 - 13.2).hypot(y as f32 + 0.5 - 6.6) < 6.0;
                (!creux).then_some(tons(0xFFE08A)[ton(u, v)])
            });
            c.lettres(12, 3, ".#.\n###\n.#.", |_| 0xFFF3C0);
        }),
        _ => {
            couche(&mut i, |c| {
                c.rect(8, 10, 2, 7, 0x7CC57A);
                c.ovale(12.0, 14.5, 2.8, 1.6, 0x8ED08A);
                c.ovale(5.6, 13.5, 2.4, 1.5, 0x8ED08A);
            });
            couche(&mut i, |c| {
                for a in 0..6 {
                    let (s, co) = (a as f32 * 1.0472).sin_cos();
                    c.ovale(9.0 + co * 3.4, 6.2 + s * 3.4, 2.5, 2.5, if a % 2 == 0 { 0xFFB7CC } else { 0xFFC9D8 });
                }
                c.ovale(9.0, 6.2, 2.1, 2.1, 0xFFD877);
            });
        }
    }
    // Ce qui manque pâlit, sans jamais virer au rouge.
    let vide = ((1.0 - plein) * 18.0).round() as i32;
    let source = i.clone();
    i.teindre(|c, x, y| {
        let trait_ = [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().any(|(a, b)| source.lire(x + a, y + b) == 0);
        if y < vide && !trait_ { mele(mele(c, 0xFFFBF4, 0.55), 0xD9CBD9, 0.35) } else { c }
    });
    i
}

/// Dessins nommés de la page.
/// Les trois grands dessins du menu.
pub fn grande(n: usize) -> Image {
    let mut i = Image::new(30, 26);
    match n {
        // Un pot de peinture et son pinceau.
        0 => {
            i.boule_carree(13.0, 16.0, 9.0, 8.5, 5.0, tons(0xFFF6EE));
            i.rect(4, 14, 18, 6, 0x9CD0F0);
            i.rect(4, 19, 18, 1, 0x79B4DE);
            i.ovale(13.0, 8.0, 9.0, 3.4, 0xEADDE6);
            i.ovale(13.0, 8.2, 7.0, 2.2, ROSE);
            i.rect(7, 9, 3, 6, ROSE);
            i.rect(7, 15, 2, 2, ROSE);
            i.ligne((25, 4), (18, 11), 0xC98F66);
            i.ligne((26, 4), (19, 11), 0xE0AC80);
            i.ligne((26, 5), (19, 12), 0xC98F66);
            i.contour(ENCRE);
        }
        // L'album, un cœur sur la couverture.
        1 => {
            i.rect(6, 3, 18, 20, 0xFFFDF6);
            i.rect(6, 21, 18, 1, 0xEADDE6);
            i.rect(5, 2, 17, 19, ROSE);
            i.rect(5, 2, 4, 19, 0xE9688A);
            i.rect(10, 3, 11, 1, 0xFFC4D2);
            i.lettres(11, 7, "
.ww..ww.
wwwwwwww
wwwwwwww
.wwwwww.
..wwww..
...ww...", |_| 0xFFFDF6);
            i.contour(ENCRE);
        }
        // Un rouage.
        _ => {
            for k in 0..8 {
                let (s, c) = (k as f32 * std::f32::consts::TAU / 8.0).sin_cos();
                i.ovale(15.0 + c * 9.0, 13.0 + s * 9.0, 2.6, 2.6, 0xB7A8DC);
            }
            i.boule(15.0, 13.0, 8.6, 8.6, tons(0xC4B8EC));
            i.contour(ENCRE);
            i.ovale(15.0, 13.0, 4.0, 4.0, ENCRE);
            i.ovale(15.0, 13.0, 3.0, 3.0, 0xFFF6EE);
        }
    }
    i.rogner().0
}

pub fn nommee(nom: &str) -> Option<Image> {
    let encre = |c: char| match c {
        '#' => ENCRE,
        'r' => ROSE,
        'R' => 0xE9688A,
        'p' => 0xFFC4D2,
        'j' => 0xFFD877,
        'J' => 0xF2B74F,
        'w' => 0xFFFDF6,
        'g' => 0xEADDE6,
        'v' => 0x8ED08A,
        'b' => 0x9CD0F0,
        'm' => 0xC98F66,
        _ => ENCRE,
    };
    let art = match nom {
        "Etoile" => "
.....##.....
....#jj#....
....#jj#....
.####jj####.
#jjjwwjjjjj#
.#jjwjjjjj#.
..#jjjjjJ#..
..#jjjjjJ#..
..#jjJJjJ#..
.#jJ####jJ#.
.###....###.",
        "PetiteEtoile" => "
....#....
...#j#...
.###j###.
#jjwjjjj#
.#jjjjJ#.
..#jjJ#..
.#jJ#jJ#.
.##...##.",
        "Coeur" => "
.###.###.
#rrr#rrr#
#rwrrrrR#
#rrrrrrR#
.#rrrrR#.
..#rrR#..
...#R#...
....#....",
        "CoeurVide" => "
.###.###.
#ggg#ggg#
#gwggggg#
#ggggggg#
.#ggggg#.
..#ggg#..
...#g#...
....#....",
        "Menu" => "
#########
#########
.........
#########
#########
.........
#########
#########",
        "Croix" => "
##.....##
###...###
.###.###.
..#####..
...###...
..#####..
.###.###.
###...###
##.....##",
        "Gauche" => "
....##
...###
..###.
.###..
###...
.###..
..###.
...###
....##",
        "Droite" => "
##....
###...
.###..
..###.
...###
..###.
.###..
###...
##....",
        "Coche" => "
......##
.....###
#...###.
##.###..
.####...
..##....",
        "Sac" => "
...####...
..#....#..
.########.
#rrrrrrrr#
#rwrrrrrR#
#rrrrrrrR#
#rrrjjrrR#
#rrrjjrrR#
#rrrrrrrR#
.########.",
        "Cintre" => "
....##.....
...#..#....
......#....
.....#.....
....#r#....
..##rrr##..
.#rrrrrrr#.
#rrrrrrrrr#
.#########.",
        "Pot" => "
....###....
..##mmm##..
.#mm###mm#.
#w#######w#
#wwwwwwwww#
#bbbwwwbbw#
#bbbbwbbbw#
#bwbbbbbbw#
#wwwwbwwww#
.#########.",
        "Album" => "
.#########.
#rr#wwwwww#
#rr#wwwwww#
#rr#wrwrww#
#rr#wrrrww#
#rr#wwrwww#
#rr#wwwwww#
#rr#gggggg#
.#########.",
        "Rouage" => "
....###....
.##.#g#.##.
#gg#ggg#gg#
#ggggggggg#
.#gg###gg#.
##g#...#g##
.#gg###gg#.
#ggggggggg#
#gg#ggg#gg#
.##.#g#.##.
....###....",
        "Manette" => "
..#######..
.#wwwwwww#.
#ww#wwwrww#
#w###wjwbw#
#ww#wwwvww#
#wwwwwwwww#
#www###www#
.###...###.",
        "Livre" => "
.####.####.
#wwww#wwww#
#w##w#w##w#
#wwww#wwww#
#w##w#w##w#
#wwww#wwww#
#wwww#wwww#
.####.####.
.....#.....",
        "Souffle" => "
...####....
.##bbbb##..
#bbbbbbbb#.
#bbwwbbbb#.
#bbwbbbbb#.
#bbbbbbbb#.
.##bbbb##.#
...####..##",
        "Bebe" | "Petit" | "Grand" => {
            return Some(crate::pompon::dessiner(
                &crate::pompon::Allure { stade: crate::pompon::Stade::Bebe, forme: crate::pompon::Forme::Ours, teinte: 0, chapeau: 0 },
                &crate::pompon::Pose::DEBOUT,
            ).rogner().0);
        }
        "Arrosoir" => "
......####.
.....#....#
##..#####.#
#b##bbbbb##
.#bbwbbbb#.
..##bbbbb#.
...#bbbbb#.
...#bbbbb#.
....#####..",
        "Maison" => "
.....#.....
....#r#....
...#rrr#...
..#rrrrr#..
.#rrrrrrr#.
###########
.#wwwwwww#.
.#wbbwmmw#.
.#wbbwmmw#.
.#wwwwmmw#.
.#########.",
        _ => return None,
    };
    Some(Image::depuis(art, encre))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tout_est_dessine() {
        for n in 0..PLATS.len() as u8 {
            let i = gouter(n);
            assert!(i.px.iter().filter(|c| **c != 0).count() > 120, "{}", PLATS[n as usize].nom);
        }
        for g in 0..GRAINES.len() as u8 {
            for k in [0.0, 0.2, 0.5, 0.9, 1.0] {
                pot(Some((g, k)), true, 1.0);
            }
        }
        // La fraise ne manque jamais ; tout ce qui n'est pas vendu se récolte.
        for (n, p) in PLATS.iter().enumerate() {
            assert!(n == 0 || p.prix > 0 || GRAINES.iter().any(|g| g.plat == Some(n as u8)), "{}", p.nom);
        }
    }
}
