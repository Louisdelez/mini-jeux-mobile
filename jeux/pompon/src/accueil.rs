//! L'écran d'accueil : le petit œuf-console, avec le pompon dans son écran, et le nom du jeu.

use crate::maths::{grain, trame};
use crate::meubles::papier;
use crate::monde::Monde;
use crate::pompon::{Allure, Bouche, Bras, Forme, PIEDS, Pose, Stade, Yeux, dessiner, oeuf};
use crate::rendu::Cadre;
use crate::toile::{Couleur, ENCRE, Image, mele, tons};

/// Le nom du jeu ; les « o » sont deux bébés pompons.
pub fn logo(clin: bool) -> Image {
    let (w, h) = (172, 52);
    let mut i = Image::new(w, h);
    let lettre = |i: &mut Image, traits: &[&[(f32, f32)]], t: Couleur| {
        let mut c = Image::new(w, h);
        for trait_ in traits {
            for s in trait_.windows(2) {
                let n = 24;
                for k in 0..=n {
                    let q = k as f32 / n as f32;
                    let (x, y) = (s[0].0 + (s[1].0 - s[0].0) * q, s[0].1 + (s[1].1 - s[0].1) * q);
                    c.ovale(x, y, 4.4, 4.4, t);
                }
            }
        }
        // Un volume tout doux : clair en haut, ombre en bas.
        let plein = c.clone();
        let q = tons(t);
        c.teindre(|_, x, y| if plein.lire(x, y + 2) == 0 || plein.lire(x + 1, y + 1) == 0 { q[2] } else if plein.lire(x, y - 2) == 0 || plein.lire(x - 2, y - 1) == 0 { mele(q[0], 0xFFFFFF, 0.35) } else { q[1] });
        c.contour(ENCRE);
        i.coller(&c, 0, 0);
    };
    let arc = |cx: f32, cy: f32, r: f32, a: f32, b: f32| -> Vec<(f32, f32)> {
        (0..=12).map(|k| { let q = a + (b - a) * k as f32 / 12.0; (cx + q.cos() * r, cy + q.sin() * r) }).collect()
    };
    use std::f32::consts::PI;
    // P
    lettre(&mut i, &[&[(10.0, 10.0), (10.0, 38.0)], &arc(14.0, 17.0, 8.5, -PI / 2.0, PI / 2.0)], 0xF9A3B8);
    // m
    lettre(&mut i, &[&[(62.0, 19.0), (62.0, 38.0)], &arc(68.5, 24.5, 6.5, -PI, 0.0), &[(75.0, 24.5), (75.0, 38.0)], &arc(81.5, 24.5, 6.5, -PI, 0.0), &[(88.0, 24.5), (88.0, 38.0)]], 0xFFD067);
    // p
    lettre(&mut i, &[&[(102.0, 19.0), (102.0, 46.0)], &arc(109.0, 27.0, 7.5, -PI, PI)], 0x8FD8B4);
    // n
    lettre(&mut i, &[&[(152.0, 19.0), (152.0, 38.0)], &arc(159.0, 25.0, 7.0, -PI, 0.0), &[(166.0, 25.0), (166.0, 38.0)]], 0xB3A2EE);
    for (x, teinte, yeux) in [(40, 0, if clin { Yeux::Clos } else { Yeux::Ouverts }), (133, 4, Yeux::Joie)] {
        let p = dessiner(&Allure { stade: Stade::Bebe, forme: Forme::Lapin, teinte, chapeau: 0 }, &Pose { yeux, bouche: if teinte == 4 { Bouche::Ouverte } else { Bouche::Sourire }, ..Pose::DEBOUT });
        i.coller(&p, x - PIEDS.0, 44 - PIEDS.1);
    }
    i
}

/// Le dessin de l'œuf-console ; l'écran, vide, est en `ECRAN`.
pub const ECRAN: [i32; 4] = [34, 58, 82, 72];
pub const CONSOLE: (i32, i32) = (150, 190);

pub fn console() -> Image {
    let (w, h) = CONSOLE;
    let mut i = Image::new(w, h);
    let piece = |i: &mut Image, f: &dyn Fn(&mut Image)| {
        let mut c = Image::new(w, h);
        f(&mut c);
        c.contour_doux();
        i.coller(&c, 0, 0);
    };
    // La chaînette et son anneau.
    for k in 0..5 {
        piece(&mut i, &|c| {
            c.ovale(75.0 + if k & 1 == 0 { 0.0 } else { 1.0 }, 4.0 + k as f32 * 5.0, 3.0, 3.4, 0xFFD877);
        });
        i.rect(74 + (k & 1), 3 + k * 5, 2, 3, 0xE0B050);
    }
    // La coque : un œuf.
    let coque = 0xFFC2D3;
    piece(&mut i, &|c| {
        for y in 22..188 {
            for x in 2..148 {
                let v = (y as f32 + 0.5 - 105.0) / 81.0;
                let l = 70.0 * (1.0 + v * 0.10);
                let u = (x as f32 + 0.5 - 75.0) / l;
                if u.abs().powf(2.15) + v.abs().powf(2.15) < 1.0 {
                    let t = tons(coque);
                    let ondule = y as f32 > 105.0 + ((x as f32 - 75.0) * 0.21).sin() * 3.0 + 45.0;
                    let base = if ondule { tons(0xFFF3E4) } else { t };
                    let doux = (trame(x, y) - 0.5) * 0.08;
                    c.point(x, y, base[if (u + 0.52).hypot((v + 0.62) * 1.5) + doux < 0.26 { 0 } else if (u + 0.13).hypot(v + 0.16) + doux > 1.06 { 2 } else { 1 }]);
                }
            }
        }
    });
    // La couture ondulée entre les deux couleurs.
    for x in 8..142 {
        let y = (105.0 + ((x as f32 - 75.0) * 0.21).sin() * 3.0 + 45.0) as i32;
        i.sur(x, y, 0xE88FA9);
        i.sur(x, y + 1, 0xFFFFFF);
    }
    // Le tour de l'écran.
    let [ex, ey, ew, eh] = ECRAN;
    piece(&mut i, &|c| c.boule_carree(75.0, ey as f32 + eh as f32 / 2.0, ew as f32 / 2.0 + 9.0, eh as f32 / 2.0 + 9.0, 5.0, tons(0xFFF6E8)));
    piece(&mut i, &|c| {
        for y in ey - 2..ey + eh + 2 {
            for x in ex - 2..ex + ew + 2 {
                let coin = (x < ex || x >= ex + ew) && (y < ey || y >= ey + eh);
                if !coin {
                    c.point(x, y, 0x8D7588);
                }
            }
        }
    });
    // Trois boutons, dont un en cœur.
    for (x, y, t) in [(44.0, 163.0, 0xFFD877), (106.0, 163.0, 0x9AD9F0)] {
        piece(&mut i, &|c| c.boule(x, y + 1.5, 7.4, 6.6, tons(mele(t, ENCRE, 0.2))));
        piece(&mut i, &|c| c.boule(x, y, 7.0, 6.0, tons(t)));
    }
    piece(&mut i, &|c| c.lettres(66, 163, "..###...###..\n.#####.#####.\n#############\n#############\n#############\n.###########.\n..#########..\n...#######...\n....#####....\n.....###.....\n......#......", |_| 0xE9688A));
    i.lettres(66, 161, "..###...###..\n.#wwr#.#rrr#.\n#wwrrr#rrrrr#\n#wrrrrrrrrrr#\n#rrrrrrrrrrr#\n.#rrrrrrrrr#.\n..#rrrrrrr#..\n...#rrrrr#...\n....#rrr#....\n.....#r#.....\n......#......", |c| match c { '#' => mele(0xF58CA6, ENCRE, 0.74), 'w' => 0xFFD3DE, _ => 0xF58CA6 });
    // De petites étoiles et un cœur sur la coque.
    for (x, y, t) in [(22, 104, 0xFFFFFF), (125, 92, 0xFFFFFF), (112, 40, 0xFFF0B8), (31, 48, 0xFFF0B8)] {
        for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            i.sur(x + a, y + b, t);
        }
    }
    i
}

pub struct Accueil {
    console: Image,
    logos: [Image; 2],
}

impl Default for Accueil {
    fn default() -> Self {
        Accueil { console: console(), logos: [logo(false), logo(true)] }
    }
}

impl Accueil {
    /// Peint l'accueil. Renvoie le milieu de l'écran de la console.
    pub fn peindre(&self, m: &Monde, c: &mut Cadre, bas: i32) -> (i32, i32) {
        (c.cx, c.cy) = (0, 0);
        c.remplir(0xFFE9DC);
        let t = m.t;
        // Un papier cadeau qui défile doucement : cœurs, pois et petits pompons.
        let (dx, dy) = ((t * 5.0) as i32, (t * 3.0) as i32);
        for y in 0..c.h {
            for x in 0..c.w {
                let (u, v) = (x + dx, y + dy);
                let r = v.div_euclid(26);
                let (a, b) = ((u + (r & 1) * 17).rem_euclid(34) - 17, v.rem_euclid(26) - 13);
                let k = y as f32 / c.h as f32 + (trame(x, y) - 0.5) * 0.12;
                let fond = if k < 0.36 { 0xFFE3E4 } else if k < 0.7 { 0xFFEBDD } else { 0xFFF3DD };
                let pois = (a as f32 + 0.5).hypot(b as f32 + 0.5) < 3.0;
                c.point(x, y, if pois { mele(fond, 0xFFFFFF, 0.7) } else { fond });
            }
        }
        let clin = t % 4.0 < 0.16;
        let logo = &self.logos[clin as usize];
        // Le logo, la console et le bouton se partagent la hauteur.
        let libre = bas - logo.h - CONSOLE.1;
        let serre = libre < 34;
        let (lx, ly, x, y) = if serre && c.w > 380 {
            // Écran large : côte à côte.
            let x = c.w / 2 - 172 - 6;
            (x, (bas - logo.h) / 2, c.w / 2 + 14, (c.h - CONSOLE.1) / 2)
        } else {
            let marge = (libre / 5).clamp(4, 40);
            let ly = (libre / 2 - marge / 2).max(8);
            ((c.w - logo.w) / 2, ly, (c.w - CONSOLE.0) / 2, ly + logo.h + marge)
        };
        c.poser(logo, lx, ly + (t * 1.7).sin().round() as i32);
        // La console se balance au bout de sa chaînette.
        let balance = (t * 1.1).sin() * 2.2;
        c.ombre(x + 75, y + CONSOLE.1 + 5, 46.0, 5.0);
        let glisse = |j: i32| (balance * j as f32 / CONSOLE.1 as f32).round() as i32;
        c.poser_avec(&self.console, x, y, glisse, |_, _| true);
        self.ecran(m, c, x, y, &glisse);
        (x + ECRAN[0] + ECRAN[2] / 2, y + ECRAN[1] + ECRAN[3] / 2)
    }

    /// Une chambre miniature dans l'écran de la console.
    fn ecran(&self, m: &Monde, c: &mut Cadre, x: i32, y: i32, glisse: &dyn Fn(i32) -> i32) {
        let [ex, ey, w, h] = ECRAN;
        let mut i = Image::new(w, h);
        let sol = 60;
        for b in 0..h {
            for a in 0..w {
                let t = if b < 46 { papier(4, a - w / 2, b - 46) } else if b < 48 { 0xFFFFFF } else if (a + (b - 48) * 2).rem_euclid(30) < 1 || (b - 48) % 8 == 7 { 0xE9BE92 } else { 0xF5D2A6 };
                i.point(a, b, t);
            }
        }
        i.forme(w as f32 / 2.0, sol as f32 + 1.0, 30.0, 6.0, 2.0, |u, v, _, _| Some(if u.hypot(v) > 0.8 { 0xF9B4C8 } else { 0xFFE6EC }));
        let p = m.partie.moi();
        let t = m.t;
        let dessin = if p.stade == Stade::Oeuf {
            oeuf(p.teinte, (p.chaleur * 3.0) as u8, if t % 3.0 < 0.6 { (t * 24.0).sin() * 2.0 } else { 0.0 }, 0.0)
        } else {
            let saut = (t % 3.4) < 1.2;
            dessiner(&Allure { stade: if p.stade == Stade::Bebe { Stade::Bebe } else { Stade::Petit }, ..p.allure() }, &Pose {
                yeux: if saut { Yeux::Joie } else if t % 2.3 < 0.13 { Yeux::Clos } else { Yeux::Ouverts },
                bouche: if saut { Bouche::Ouverte } else { Bouche::Sourire },
                bras: if saut { Bras::Coucou } else { Bras::Repos },
                etire: (t * 2.4).sin() * 0.02 + if saut { (t % 3.4 * 10.5).sin() * 0.08 } else { 0.0 },
                ..Pose::DEBOUT
            })
        };
        let haut = if p.stade != Stade::Oeuf && t % 3.4 < 1.2 { ((t % 3.4 * 5.2).sin().abs() * 9.0) as i32 } else { 0 };
        i.coller(&dessin, w / 2 - PIEDS.0, sol - PIEDS.1 - haut);
        // De petites étincelles, et un reflet sur la vitre.
        for n in 0..5 {
            if (t * 1.3 + n as f32 * 1.7).sin() > 0.5 {
                let (a, b) = ((grain(n, 1, 8) * w as f32) as i32, 4 + (grain(n, 2, 8) * 34.0) as i32);
                for (p, q) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                    i.sur(a + p, b + q, 0xFFFFFF);
                }
            }
        }
        for b in 0..h {
            for a in 0..w {
                let d = a + b;
                if (18..25).contains(&d) || (28..30).contains(&d) {
                    let k = i.lire(a, b);
                    i.sur(a, b, mele(k, 0xFFFFFF, 0.35));
                }
            }
        }
        for b in 0..h {
            c.poser(&i.couper(0, b, w, 1), x + ex + glisse(ey + b), y + ey + b);
        }
    }
}
