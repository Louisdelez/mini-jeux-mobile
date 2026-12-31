//! Le pompon : une boule de poils, dessinée par morceaux (queue, oreilles, corps, frimousse, chapeau),
//! chacun avec son trait. Tout est recalculé à chaque image : il respire, se tasse, s'étire et regarde.

use crate::maths::{grain, trame};
use crate::toile::{Couleur, ENCRE, Image, lueur, mele, ton, tons};

/// Taille de la planche, et place des pieds.
pub const COTE: i32 = 112;
pub const PIEDS: (i32, i32) = (56, 104);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Stade {
    Oeuf,
    Bebe,
    Petit,
    Grand,
}

/// Ce que devient un petit, selon la façon dont on s'est occupé de lui.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Forme {
    Lapin,
    Ours,
    Axolotl,
    Mouton,
    Renard,
    Grenouille,
    Chat,
    Dragon,
}

pub const FORMES: [Forme; 8] =
    [Forme::Lapin, Forme::Ours, Forme::Axolotl, Forme::Mouton, Forme::Renard, Forme::Grenouille, Forme::Chat, Forme::Dragon];

/// Les couleurs d'un œuf, gardées toute la vie.
pub struct Teinte {
    pub nom: &'static str,
    pub poil: Couleur,
    /// Ventre et museau.
    pub clair: Couleur,
    /// Intérieur des oreilles, bout de la queue.
    pub detail: Couleur,
    pub joues: Couleur,
}

pub const TEINTES: [Teinte; 7] = [
    Teinte { nom: "Pêche", poil: 0xFFCDB0, clair: 0xFFF3E6, detail: 0xFF9FA6, joues: 0xFF9C9C },
    Teinte { nom: "Menthe", poil: 0xB4E6CB, clair: 0xF2FCEF, detail: 0x7CCBA9, joues: 0xFFAFB4 },
    Teinte { nom: "Lavande", poil: 0xCDBDF2, clair: 0xF7F1FF, detail: 0xA389DE, joues: 0xFFA8CB },
    Teinte { nom: "Miel", poil: 0xFFDD94, clair: 0xFFF8E0, detail: 0xF2AD5E, joues: 0xFFA48C },
    Teinte { nom: "Ciel", poil: 0xB2DBF8, clair: 0xF3FAFF, detail: 0x7EB2E8, joues: 0xFFAEC2 },
    Teinte { nom: "Guimauve", poil: 0xFFC2D8, clair: 0xFFF2F6, detail: 0xF58CB2, joues: 0xFF8FA9 },
    Teinte { nom: "Voie lactée", poil: 0x7F78C4, clair: 0xD9D2FA, detail: 0xF6B8E4, joues: 0xF59BD0 },
];
/// La teinte rare : son poil est piqué d'étoiles.
pub const RARE: u8 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Yeux {
    Ouverts,
    /// Endormi.
    Clos,
    /// ^ ^
    Joie,
    Coeurs,
    Etoiles,
    /// Grands ouverts.
    Ronds,
    /// Paupières lourdes.
    Doux,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bouche {
    Sourire,
    Ouverte,
    Rond,
    /// Joues pleines.
    Mache,
    Petite,
    Chante,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bras {
    Repos,
    Coucou,
    Hourra,
    /// Pattes jointes devant.
    Devant,
}

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// Étirement : au-dessus de 0 il s'allonge, au-dessous il s'écrase.
    pub etire: f32,
    /// Direction du regard, de -1 à 1.
    pub regard: (f32, f32),
    pub yeux: Yeux,
    pub bouche: Bouche,
    pub bras: Bras,
    /// Oreilles : 1 dressées, 0 au repos, -1 baissées.
    pub oreilles: f32,
    /// Penché vers la droite (pixels, au sommet).
    pub penche: f32,
    /// Phase de la marche, en radians ; 0 : immobile.
    pub pas: f32,
    /// Bat de la queue, de -1 à 1.
    pub queue: f32,
    /// Poil gonflé (après le bain).
    pub gonfle: f32,
    /// Petites saletés, de 0 à 1.
    pub sale: f32,
}

impl Pose {
    pub const DEBOUT: Pose = Pose {
        etire: 0.0,
        regard: (0.0, 0.0),
        yeux: Yeux::Ouverts,
        bouche: Bouche::Sourire,
        bras: Bras::Repos,
        oreilles: 0.0,
        penche: 0.0,
        pas: 0.0,
        queue: 0.0,
        gonfle: 0.0,
        sale: 0.0,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allure {
    pub stade: Stade,
    pub forme: Forme,
    pub teinte: u8,
    pub chapeau: u8,
}

/// Les trois tons du poil : moins tranchés que ceux d'un objet lisse.
fn poils(c: Couleur) -> [Couleur; 3] {
    [mele(c, 0xFFFBEA, 0.30), c, mele(c, 0x7A5A8C, 0.17)]
}

/// Ton du pelage : la lumière vient d'en haut et s'effiloche, l'ombre remonte en croissant du bas.
fn ton_poil(u: f32, v: f32, x: i32, y: i32) -> usize {
    let n = (grain(x / 2, y / 2, 5) - 0.5) * 0.10 + (trame(x, y) - 0.5) * 0.10;
    if (u + 0.24).hypot((v + 0.52) * 1.7) + n < 0.42 {
        0
    } else if (u + 0.13).hypot(v + 0.27) + n * 0.6 > 1.10 {
        2
    } else {
        1
    }
}

const BLANC: Couleur = 0xFFFDF6;
const PUPILLE: Couleur = 0x43314A;
const IRIS: Couleur = 0x7A5B86;

fn couche(i: &mut Image, dessin: impl FnOnce(&mut Image)) {
    let mut c = Image::new(COTE, COTE);
    dessin(&mut c);
    c.contour_doux();
    i.coller(&c, 0, 0);
}

/// Où tombent les morceaux, une fois le corps écrasé ou étiré.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub cx: f32,
    pub cy: f32,
    pub rx: f32,
    pub ry: f32,
    /// Échelle des accessoires : 1 pour un grand.
    pub k: f32,
}

impl Plan {
    pub fn new(stade: Stade, pose: &Pose) -> Plan {
        let (rx, ry, k): (f32, f32, f32) = match stade {
            Stade::Oeuf | Stade::Bebe => (14.0, 12.5, 0.62),
            Stade::Petit => (20.5, 18.5, 0.82),
            Stade::Grand => (27.0, 24.5, 1.0),
        };
        let e = pose.etire.clamp(-0.45, 0.45);
        let g = 1.0 + pose.gonfle * 0.09;
        let (rx, ry) = (rx * (1.0 - e * 0.62) * g, ry * (1.0 + e) * g);
        // Les bords tombent toujours sur un demi-pixel : le dessin reste symétrique.
        let (rx, ry) = ((rx * 2.0).round() / 2.0, (ry * 2.0).round() / 2.0);
        Plan { cx: PIEDS.0 as f32, cy: PIEDS.1 as f32 - 1.5 - ry, rx, ry, k }
    }

    /// Sommet du crâne.
    pub fn sommet(&self) -> f32 {
        self.cy - self.ry
    }
}

/// Dessine un pompon. Ses pieds sont en `PIEDS`.
pub fn dessiner(a: &Allure, pose: &Pose) -> Image {
    let p = Plan::new(a.stade, pose);
    let t = &TEINTES[a.teinte as usize % TEINTES.len()];
    let mut i = Image::new(COTE, COTE);
    let grand = a.stade == Stade::Grand;
    if grand {
        queue(&mut i, a.forme, t, &p, pose);
    } else {
        petite_queue(&mut i, t, &p, pose);
    }
    pieds(&mut i, t, &p, pose, grand && a.forme == Forme::Grenouille);
    if grand {
        oreilles(&mut i, a.forme, t, &p, pose);
    } else if a.stade == Stade::Petit {
        // De petites oreilles rondes, qui ne disent pas encore ce qu'il deviendra.
        for s in [-1.0, 1.0] {
            couche(&mut i, |c| {
                let (x, y) = (p.cx + s * p.rx * 0.62, p.cy - p.ry * 0.80 - pose.oreilles * 1.5);
                c.boule(x, y, 4.6, 5.0, tons(t.poil));
                c.ovale(x, y + 0.8, 2.2, 2.6, t.detail);
            });
        }
    }
    corps(&mut i, a, t, &p);
    if !grand {
        meche(&mut i, t, &p, pose);
    }
    if grand {
        marques(&mut i, a.forme, t, &p);
    }
    frimousse(&mut i, a, t, &p, pose);
    bras(&mut i, t, &p, pose);
    if pose.sale > 0.05 {
        saletes(&mut i, &p, pose.sale);
    }
    chapeau(&mut i, a.chapeau, &p);
    if pose.penche.abs() > 0.3 { pencher(&i, pose.penche, &p) } else { i }
}

/// Glisse les lignes du haut sur le côté.
fn pencher(i: &Image, de: f32, p: &Plan) -> Image {
    let mut r = Image::new(i.w, i.h);
    for y in 0..i.h {
        let k = ((PIEDS.1 - y) as f32 / (p.ry * 2.0)).max(0.0);
        let d = (de * k).round() as i32;
        for x in 0..i.w {
            r.px[(y * i.w + x) as usize] = i.lire(x - d, y);
        }
    }
    r
}

/// Le bord du corps : une ellipse un peu carrée, avec quelques mèches.
fn bord(angle: f32, forme: Option<Forme>) -> f32 {
    // Le mouton moutonne tout autour.
    if forme == Some(Forme::Mouton) {
        return 1.0 + 0.075 * (angle * 7.0).sin().abs();
    }
    if forme == Some(Forme::Grenouille) || forme == Some(Forme::Axolotl) {
        return 1.0;
    }
    let mut r = 1.0;
    // Mèches : (angle, demi-largeur, longueur), en miroir. L'angle part de la droite, vers le bas.
    for (a, l, h) in [(0.52, 0.13, 0.085), (0.24, 0.12, 0.07), (0.80, 0.12, 0.05)] {
        for m in [a, std::f32::consts::PI - a] {
            let d = (angle - m).abs();
            if d < l {
                r += h * (1.0 - d / l);
            }
        }
    }
    r
}

fn corps(i: &mut Image, a: &Allure, t: &Teinte, p: &Plan) {
    let forme = (a.stade == Stade::Grand).then_some(a.forme);
    let c3 = poils(t.poil);
    couche(i, |c| {
        let m = 1.16;
        for y in (p.cy - p.ry * m) as i32..=(p.cy + p.ry * m) as i32 {
            for x in (p.cx - p.rx * m) as i32..=(p.cx + p.rx * m) as i32 {
                let (u, v) = ((x as f32 + 0.5 - p.cx) / p.rx, (y as f32 + 0.5 - p.cy) / p.ry);
                let r = (u.abs().powf(2.15) + v.abs().powf(2.15)).powf(1.0 / 2.15);
                if r <= bord(v.atan2(u), forme) {
                    c.point(x, y, c3[ton_poil(u, v, x, y)]);
                }
            }
        }
        // Ventre clair.
        c.forme(p.cx, p.cy + p.ry * 0.62, p.rx * 0.56, p.ry * 0.50, 2.0, |_, v, x, y| {
            let dedans = ((x as f32 + 0.5 - p.cx) / p.rx).abs().powf(2.2) + ((y as f32 + 0.5 - p.cy) / p.ry).abs().powf(2.2) < 0.97;
            dedans.then_some(if v > 0.45 { mele(t.clair, c3[2], 0.35) } else { t.clair })
        });
    });
    // Quelques poils, dans l'ombre.
    if !matches!(forme, Some(Forme::Grenouille | Forme::Axolotl)) && a.stade != Stade::Bebe {
        for (u, v) in [(-0.74, 0.05), (0.70, -0.12), (-0.60, -0.42), (0.52, -0.55), (0.76, 0.42), (-0.72, 0.50)] {
            let (x, y) = ((p.cx + u * p.rx) as i32, (p.cy + v * p.ry) as i32);
            let ombre = mele(c3[1], c3[2], 0.75);
            for (dx, dy) in [(0, 0), (1, 1), (2, 0)] {
                i.sur(x + dx, y + dy, ombre);
            }
        }
    }
    if a.teinte == RARE {
        // Une petite voie lactée dans le poil.
        for (n, (u, v)) in [(-0.55, -0.55), (0.30, -0.72), (0.66, -0.30), (-0.82, -0.10), (0.84, 0.18), (-0.30, -0.80), (0.05, -0.50), (-0.66, 0.66), (0.64, 0.64)].into_iter().enumerate() {
            let (x, y) = ((p.cx + u * p.rx) as i32, (p.cy + v * p.ry) as i32);
            i.sur(x, y, lueur(0xFFF4C8));
            if n % 3 == 0 {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    i.sur(x + dx, y + dy, lueur(0xB9AEEF));
                }
            }
        }
    }
}

/// L'épi des petits, au sommet du crâne.
fn meche(i: &mut Image, t: &Teinte, p: &Plan, pose: &Pose) {
    couche(i, |c| {
        let (x, y) = (p.cx as i32, p.sommet() as i32);
        let d = (pose.oreilles * 1.4).round() as i32;
        let [clair, base, _] = tons(t.poil);
        for (dx, h, sens) in [(-2, 4, -1), (0, 6, 0), (2, 4, 1)] {
            for k in 0..h {
                let courbe = if k > h / 2 { sens + (sens == 0) as i32 } else { 0 };
                c.point(x + dx + courbe, y + 1 - k - (d.max(0) * k / h), if k > 2 { clair } else { base });
                c.point(x + dx + courbe - 1, y + 1 - k - (d.max(0) * k / h), if k > 2 { clair } else { base });
            }
        }
    });
    // Recolle la base au crâne : pas de trait entre les deux.
    let y = p.sommet() as i32;
    for dx in -3..3 {
        i.sur(p.cx as i32 + dx, y + 1, t.poil);
        i.sur(p.cx as i32 + dx, y, t.poil);
    }
}

fn pieds(i: &mut Image, t: &Teinte, p: &Plan, pose: &Pose, palmes: bool) {
    for s in [-1.0f32, 1.0] {
        let leve = if pose.pas == 0.0 { 0.0 } else { (pose.pas + if s > 0.0 { std::f32::consts::PI } else { 0.0 }).sin().max(0.0) * 3.0 * p.k };
        couche(i, |c| {
            let l = if palmes { 1.35 } else { 1.0 };
            let (x, y) = (p.cx + s * (p.rx * 0.42 + if palmes { 2.0 } else { 0.0 }), PIEDS.1 as f32 - 2.4 * p.k - leve);
            c.boule(x.round(), y, 6.0 * p.k * l, 3.6 * p.k, tons(mele(t.poil, t.detail, if palmes { 0.5 } else { 0.22 })));
        });
    }
}

fn bras(i: &mut Image, t: &Teinte, p: &Plan, pose: &Pose) {
    let teinte = tons(mele(t.poil, t.detail, 0.10));
    for s in [-1.0f32, 1.0] {
        let (dx, dy, rx, ry) = match pose.bras {
            Bras::Repos => (0.88, 0.40, 3.6, 5.0),
            Bras::Hourra => (0.97, -0.18, 3.6, 5.4),
            Bras::Coucou if s > 0.0 => (0.99, -0.22, 3.6, 5.4),
            Bras::Coucou => (0.88, 0.40, 3.6, 5.0),
            Bras::Devant => (0.30, 0.52, 4.4, 3.6),
        };
        couche(i, |c| c.boule((p.cx + s * dx * p.rx).round(), (p.cy + dy * p.ry).round(), rx * p.k, ry * p.k, teinte));
    }
}

fn petite_queue(i: &mut Image, t: &Teinte, p: &Plan, pose: &Pose) {
    couche(i, |c| {
        let (x, y) = (p.cx + p.rx * 0.90 + pose.queue * 1.5, p.cy + p.ry * 0.52);
        c.boule(x, y, 5.0 * p.k, 4.6 * p.k, tons(mele(t.poil, t.clair, 0.5)));
    });
}

fn queue(i: &mut Image, f: Forme, t: &Teinte, p: &Plan, pose: &Pose) {
    let q = pose.queue;
    let (dx, dy) = (p.cx + p.rx * 0.86, p.cy + p.ry * 0.55);
    couche(i, |c| match f {
        Forme::Lapin | Forme::Ours | Forme::Mouton => {
            let r = if f == Forme::Ours { 4.4 } else { 6.2 };
            c.boule(dx + 1.5 + q * 1.5, dy, r, r * 0.92, tons(if f == Forme::Lapin { t.clair } else { t.poil }));
        }
        Forme::Renard => {
            // Un grand panache au bout clair.
            for n in 0..15 {
                let k = n as f32 / 14.0;
                let (x, y) = (dx + 2.0 + k * 13.0 + q * k * 4.0 - (k * k) * 6.0, dy + 4.0 - k * 30.0);
                let r = 4.0 + (k * std::f32::consts::PI * 0.86).sin() * 5.6;
                c.boule(x, y, r, r, tons(if k > 0.66 { t.clair } else { t.poil }));
            }
        }
        Forme::Chat => {
            for n in 0..22 {
                let k = n as f32 / 21.0;
                let a = k * 3.6;
                let (x, y) = (dx + 1.0 + a.sin() * 9.0 + k * 2.0 + q * k * 3.0, dy + 5.0 - k * 27.0);
                c.boule(x, y, 2.9, 2.9, tons(if k > 0.86 || (0.40..0.50).contains(&k) || (0.62..0.72).contains(&k) { t.detail } else { t.poil }));
            }
        }
        Forme::Axolotl => {
            for n in 0..12 {
                let k = n as f32 / 11.0;
                let (x, y) = (dx - 2.0 + k * 15.0, dy + 6.0 - (k * 2.4 + q * 0.6).sin() * 5.0);
                c.boule(x, y, 5.0 - k * 2.4, 6.4 - k * 3.2, tons(t.poil));
                c.ovale(x, y - 5.0 + k * 2.6, 2.4 - k, 2.0, t.detail);
            }
        }
        Forme::Dragon => {
            for n in 0..14 {
                let k = n as f32 / 13.0;
                let (x, y) = (dx - 2.0 + k * 15.0, dy + 6.0 - k * k * 15.0 + q * k * 3.0);
                c.boule(x, y, 4.8 - k * 3.0, 4.8 - k * 3.0, tons(t.poil));
            }
            // La pointe : un petit cœur.
            let (x, y) = ((dx + 13.0) as i32, (dy - 12.0 + q * 3.0) as i32);
            c.lettres(x - 3, y - 4, ".##.##.\n#######\n#######\n.#####.\n..###..\n...#...", |_| t.detail);
        }
        Forme::Grenouille => {}
    });
    if f == Forme::Dragon {
        // De toutes petites ailes, dans le dos.
        for s in [-1.0f32, 1.0] {
            couche(i, |c| {
                let b = (q * 2.0) * s;
                for n in 0..11 {
                    let h = [3, 6, 9, 11, 12, 12, 11, 10, 8, 6, 3][n as usize];
                    let x = p.cx + s * (p.rx * 0.88 + n as f32);
                    for k in 0..h {
                        let y = p.cy - 1.0 - n as f32 * 0.75 + k as f32 - b * n as f32 * 0.12 - if n % 4 == 3 && k > h - 3 { 2.0 } else { 0.0 };
                        c.point(x as i32, y as i32, if k < 2 { t.poil } else { t.detail });
                    }
                }
            });
        }
    }
}

fn oreilles(i: &mut Image, f: Forme, t: &Teinte, p: &Plan, pose: &Pose) {
    let o = pose.oreilles;
    let haut = p.sommet();
    match f {
        Forme::Lapin => {
            for s in [-1.0f32, 1.0] {
                couche(i, |c| {
                    // Une longue oreille qui retombe quand il se détend ; la droite est toujours un peu pliée.
                    let mou = (0.42 - o * 0.42 + if s > 0.0 { 0.24 } else { 0.0 }).clamp(0.0, 1.3);
                    let (mut x, mut y, mut a) = (p.cx + s * p.rx * 0.36, haut + 6.0, 0.10f32);
                    let mut points = Vec::new();
                    for n in 0..30 {
                        let k = n as f32 / 29.0;
                        a += mou * k * 0.16;
                        x += s * a.sin();
                        y -= a.cos();
                        points.push((x, y, 3.2 + (k * 2.9).sin().max(0.0) * 2.6));
                    }
                    for (x, y, r) in &points {
                        c.boule(*x, *y, *r, *r, tons(t.poil));
                    }
                    for (x, y, r) in &points[8..25] {
                        c.ovale(*x, *y, r * 0.46, r * 0.46, t.detail);
                    }
                });
            }
        }
        Forme::Ours => {
            for s in [-1.0f32, 1.0] {
                couche(i, |c| {
                    let (x, y) = (p.cx + s * p.rx * 0.68, haut + 5.5 - o * 1.6);
                    c.boule(x, y, 8.0, 8.0, tons(t.poil));
                    c.ovale(x, y + 1.0, 4.4, 4.4, t.detail);
                });
            }
        }
        Forme::Mouton => {
            for s in [-1.0f32, 1.0] {
                couche(i, |c| {
                    // Cornes enroulées, puis oreilles tombantes.
                    let (x, y) = (p.cx + s * (p.rx * 0.98), p.cy - p.ry * 0.28 - o * 1.5);
                    c.boule(x + s * 3.0, y + 1.5, 7.0, 4.0, tons(t.clair));
                    c.ovale(x + s * 3.6, y + 2.0, 4.0, 1.7, t.detail);
                });
            }
        }
        Forme::Renard | Forme::Chat => {
            let (l, h, ecart) = if f == Forme::Renard { (9.5, 19.0, 0.60) } else { (8.0, 13.5, 0.58) };
            for s in [-1.0f32, 1.0] {
                couche(i, |c| {
                    let (x, base) = (p.cx + s * p.rx * ecart, haut + 9.0);
                    let h = h + o * 2.0;
                    let bout = s * (3.0 - o * 2.0);
                    for y in 0..(h as i32 + 1) {
                        let k = y as f32 / h;
                        let demi = l * (1.0 - k).powf(0.86);
                        for dx in -(l as i32) - 1..=l as i32 + 1 {
                            if (dx as f32 + 0.5).abs() < demi {
                                let u = (dx as f32 + 0.5) / demi.max(1.0);
                                let xx = (x + bout * k + dx as f32).floor() as i32;
                                let yy = (base - y as f32) as i32;
                                let interieur = u.abs() < 0.52 && k < 0.62;
                                let pointe = f == Forme::Renard && k > 0.66;
                                let teinte = tons(t.poil);
                                c.point(xx, yy, if pointe { mele(t.detail, ENCRE, 0.35) } else if interieur { t.detail } else if u * s > 0.55 { teinte[2] } else { teinte[1] });
                            }
                        }
                    }
                });
            }
        }
        Forme::Axolotl => {
            // Trois branchies de chaque côté.
            for s in [-1.0f32, 1.0] {
                for (n, (dv, a)) in [(-0.44, -0.72f32), (-0.10, -0.22), (0.20, 0.24)].into_iter().enumerate() {
                    couche(i, |c| {
                        let a = a - o * 0.18 + pose.queue * 0.10 * (n as f32 - 1.0);
                        let (x0, y0) = (p.cx + s * p.rx * 0.86, p.cy + dv * p.ry);
                        for k in 0..15 {
                            let q = k as f32 / 14.0;
                            let (x, y) = (x0 + s * a.cos() * k as f32, y0 + a.sin() * k as f32 - q * q * 2.0);
                            c.boule(x, y, 2.7 - q * 0.9, 2.7 - q * 0.9, tons(t.detail));
                            if k % 4 == 3 {
                                c.ovale(x, y - 2.8, 1.4, 1.7, mele(t.detail, 0xFFFFFF, 0.35));
                                c.ovale(x, y + 2.8, 1.4, 1.7, mele(t.detail, 0xFFFFFF, 0.35));
                            }
                        }
                    });
                }
            }
        }
        Forme::Grenouille => {
            for s in [-1.0f32, 1.0] {
                couche(i, |c| c.boule(p.cx + s * p.rx * 0.52, haut + 4.0 - o, 9.0, 8.6, tons(t.poil)));
            }
        }
        Forme::Dragon => {
            for s in [-1.0f32, 1.0] {
                couche(i, |c| {
                    for n in 0..12 {
                        let k = n as f32 / 11.0;
                        let (x, y) = (p.cx + s * (p.rx * 0.48 + k * k * 5.0), haut + 5.0 - k * 12.0 - o);
                        c.boule(x, y, 3.6 - k * 2.2, 3.6 - k * 2.2, tons(t.clair));
                    }
                });
                couche(i, |c| {
                    let (x, y) = (p.cx + s * p.rx * 0.96, p.cy - p.ry * 0.40 - o * 1.5);
                    for n in 0..9 {
                        let k = n as f32 / 8.0;
                        c.boule(x + s * k * 8.0, y - k * 4.0, 4.6 * (1.0 - k * 0.72), 4.6 * (1.0 - k * 0.72), tons(t.poil));
                    }
                    c.ovale(x + s * 3.0, y - 1.2, 2.4, 1.8, t.detail);
                });
            }
            // Une petite crête entre les cornes.
            couche(i, |c| {
                for (dx, h) in [(-5, 3), (0, 5), (5, 3)] {
                    for k in 0..h {
                        let l = (h - k + 1) / 2;
                        for d in -l..=l {
                            c.point(p.cx as i32 + dx + d, haut as i32 + 1 - k, t.detail);
                        }
                    }
                }
            });
        }
    }
}

/// Ce qui se dessine sur le pelage.
fn marques(i: &mut Image, f: Forme, t: &Teinte, p: &Plan) {
    let ombre = mele(t.poil, t.detail, 0.62);
    let (cx, haut) = (p.cx as i32, p.sommet() as i32);
    match f {
        Forme::Chat => {
            for (dx, h) in [(-5, 4), (0, 6), (5, 4)] {
                for k in 0..h {
                    i.sur(cx + dx, haut + 3 + k, ombre);
                    i.sur(cx + dx - 1, haut + 3 + k, ombre);
                }
            }
            for s in [-1.0f32, 1.0] {
                for (dy, l) in [(0.16, 6), (0.34, 5)] {
                    let x = (p.cx + s * p.rx * 0.94) as i32;
                    for k in 0..l {
                        i.sur(x - (s * k as f32) as i32, (p.cy + dy * p.ry) as i32, ombre);
                    }
                }
            }
        }
        Forme::Renard => {
            // Joues blanches.
            for s in [-1.0f32, 1.0] {
                for y in 0..i.h {
                    for x in 0..i.w {
                        let (u, v) = ((x as f32 + 0.5 - p.cx) * s / p.rx, (y as f32 + 0.5 - p.cy) / p.ry);
                        let r = (u.abs().powf(2.15) + v.abs().powf(2.15)).powf(1.0 / 2.15);
                        if u > 0.0 && r < 0.99 && v > 0.24 - u * 0.10 && v < 0.86 {
                            i.sur(x, y, if u > 0.80 { mele(t.clair, tons(t.poil)[2], 0.3) } else { t.clair });
                        }
                    }
                }
            }
        }
        Forme::Mouton => {
            // La frimousse claire, sous une toison bouclée.
            i.forme(p.cx, p.cy + p.ry * 0.16, p.rx * 0.72, p.ry * 0.50, 2.5, |_, _, _, _| Some(t.clair));
            for n in 0..5 {
                let x = p.cx + (n as f32 - 2.0) * p.rx * 0.30;
                let y = p.cy - p.ry * 0.36 + (n as f32 - 2.0).abs() * 1.3;
                i.boule(x, y, 5.4, 4.8, tons(t.poil));
            }
            for (u, v) in [(-0.45, -0.68), (0.10, -0.78), (0.55, -0.60), (-0.84, 0.44), (0.82, 0.46)] {
                let (x, y) = ((p.cx + u * p.rx) as i32, (p.cy + v * p.ry) as i32);
                for (dx, dy) in [(0, 0), (1, 1), (2, 1), (3, 0), (3, -1)] {
                    i.sur(x + dx, y + dy, ombre);
                }
            }
        }
        Forme::Ours => {
            let (y, _) = (p.cy + p.ry * 0.28, 0);
            i.ovale(p.cx, y, p.rx * 0.30, p.ry * 0.25, t.clair);
        }
        Forme::Grenouille => {
            for (u, v) in [(-0.28, -0.70), (0.02, -0.82), (0.30, -0.68)] {
                i.ovale(p.cx + u * p.rx, p.cy + v * p.ry + 3.0, 2.0, 1.5, ombre);
            }
        }
        Forme::Dragon => {
            for (dy, l) in [(0.56, 6), (0.74, 7), (0.90, 5)] {
                let y = (p.cy + dy * p.ry) as i32;
                for dx in -l..=l {
                    i.sur(cx + dx, y, mele(t.clair, t.detail, 0.45));
                }
            }
        }
        Forme::Axolotl => {
            for (u, v) in [(-0.40, -0.66), (0.44, -0.60), (0.12, -0.80)] {
                i.ovale(p.cx + u * p.rx, p.cy + v * p.ry, 1.6, 1.3, ombre);
            }
        }
        Forme::Lapin => {}
    }
}

fn frimousse(i: &mut Image, a: &Allure, t: &Teinte, p: &Plan, pose: &Pose) {
    let grenouille = a.stade == Stade::Grand && a.forme == Forme::Grenouille;
    let (rx, ry) = pose.regard;
    // Tout le visage glisse un peu, les yeux davantage.
    let (gx, gy) = ((rx * 2.0 * p.k).round(), (ry * 1.4 * p.k).round());
    let ecart = if grenouille { p.rx * 0.52 } else { p.rx * 0.44 };
    let y_yeux = if grenouille { p.sommet() + 4.0 - pose.oreilles } else { p.cy + p.ry * 0.04 };
    let (l, h) = match a.stade {
        Stade::Grand => (6, 8),
        Stade::Petit => (5, 7),
        _ => (4, 5),
    };
    let y_bouche = (p.cy + p.ry * if grenouille { 0.10 } else { 0.27 } + gy) as i32;

    // Joues.
    let joue = p.cy + p.ry * if grenouille { 0.16 } else { 0.32 } + gy;
    for s in [-1.0f32, 1.0] {
        i.forme(p.cx + s * p.rx * 0.66 + gx, joue, 4.2 * p.k, 2.5 * p.k, 2.0, |_, _, _, _| Some(t.joues));
    }

    for s in [-1.0f32, 1.0] {
        let cx = p.cx + s * ecart + gx;
        let x0 = (cx - l as f32 / 2.0).round() as i32;
        let y0 = (y_yeux + gy - h as f32 / 2.0).round() as i32;
        oeil(i, pose.yeux, x0, y0, l, h, s, (rx, ry), t);
    }
    bouche(i, a, t, p, pose, p.cx as i32 + gx as i32, y_bouche);
}

#[allow(clippy::too_many_arguments)]
fn oeil(i: &mut Image, yeux: Yeux, x: i32, y: i32, l: i32, h: i32, cote: f32, regard: (f32, f32), t: &Teinte) {
    match yeux {
        Yeux::Ouverts | Yeux::Ronds | Yeux::Doux => {
            let (x, y, l, h) = if yeux == Yeux::Ronds { (x, y - 1, l, h + 1) } else { (x, y, l, h) };
            i.galet(x, y, l, h, PUPILLE);
            // Le bas de l'œil s'éclaircit.
            for dx in 1..l - 1 {
                i.point(x + dx, y + h - 2, IRIS);
            }
            // Deux reflets, qui suivent le regard.
            let r = if regard.0 > 0.4 { l - 4 } else { 0 };
            let (gx, gy) = (x + 1 + r.max(0), y + 1);
            match l {
                6 => {
                    i.galet(gx, gy, 3, 3, 0xFFFFFF);
                    i.rect(gx, gy, 2, 2, 0xFFFFFF);
                    i.point(x + l - 2 - r, y + h - 3, 0xE8D8F0);
                }
                5 => {
                    i.rect(gx, gy, 2, 2, 0xFFFFFF);
                    i.point(x + l - 2 - r, y + h - 3, 0xE8D8F0);
                }
                _ => i.point(gx, gy, 0xFFFFFF),
            }
            if yeux == Yeux::Doux {
                // Paupière à mi-œil.
                for dx in 0..l {
                    for dy in 0..h / 2 - 1 {
                        i.point(x + dx, y + dy, t.poil);
                    }
                    i.point(x + dx, y + h / 2 - 1, PUPILLE);
                }
            }
        }
        Yeux::Clos => {
            let y = y + h / 2 + 1;
            let (a, b) = (x - 1, x + l);
            i.point(a, y - 1, PUPILLE);
            i.point(b, y - 1, PUPILLE);
            for k in a + 1..b {
                i.point(k, y, PUPILLE);
            }
            // Un cil.
            i.point(if cote < 0.0 { a - 1 } else { b + 1 }, y, PUPILLE);
        }
        Yeux::Joie => {
            let y = y + h / 2;
            let m = l / 2;
            for k in -1..=l {
                let d = ((k - m).abs() + if l % 2 == 0 && k >= m { 1 } else { 0 }) * 3 / 4;
                i.point(x + k, y - 1 + d, PUPILLE);
                i.point(x + k, y + d, PUPILLE);
            }
        }
        Yeux::Coeurs => {
            let art = if l >= 5 { ".##.##.\n#######\n#######\n.#####.\n..###..\n...#..." } else { "##.##\n#####\n.###.\n..#.." };
            i.lettres(x - 1, y, art, |_| 0xF2708F);
            i.point(x + if l >= 5 { 1 } else { 0 }, y + 1, 0xFFD3DE);
        }
        Yeux::Etoiles => {
            let art = if l >= 5 { "...#...\n..###..\n#######\n.#####.\n.##.##.\n.#...#." } else { "..#..\n#####\n.###.\n.#.#." };
            i.lettres(x - 1, y, art, |_| lueur(0xFFC94F));
            i.point(x + 2, y + 2, lueur(0xFFF3C0));
        }
    }
}

fn bouche(i: &mut Image, a: &Allure, t: &Teinte, p: &Plan, pose: &Pose, x: i32, y: i32) {
    let petit = a.stade != Stade::Grand;
    let grand = !petit;
    // Un nez, pour ceux qui en ont.
    let nez = grand && matches!(a.forme, Forme::Lapin | Forme::Ours | Forme::Renard | Forme::Chat | Forme::Mouton);
    let mut y = y;
    if nez {
        let c = if a.forme == Forme::Ours || a.forme == Forme::Renard { ENCRE } else { mele(t.detail, ENCRE, 0.15) };
        i.lettres(x - 2, y - 4, ".##.\n####\n.##.", |_| c);
        i.point(x - 1, y - 4, mele(c, BLANC, 0.5));
    } else {
        y -= 1;
    }
    let trait_ = |c: char| match c {
        '#' => PUPILLE,
        'r' => 0xF07F92,
        'l' => 0xFFB3BC,
        _ => 0x9C4C60,
    };
    match pose.bouche {
        Bouche::Sourire if grand && a.forme == Forme::Grenouille => i.lettres(x - 8, y - 1, "#..............#\n.##..........##.\n...##########...", trait_),
        Bouche::Sourire if grand && a.forme != Forme::Axolotl => i.lettres(x - 4, y - 1, "#..##..#\n#..##..#\n.##..##.", trait_),
        Bouche::Sourire if a.stade == Stade::Petit || grand => i.lettres(x - 3, y - 1, "#....#\n.####.", trait_),
        Bouche::Sourire => i.lettres(x - 2, y - 1, "#..#\n.##.", trait_),
        Bouche::Ouverte if a.stade == Stade::Bebe => i.lettres(x - 2, y - 1, "####\n#rr#\n.##.", trait_),
        Bouche::Ouverte => i.lettres(x - 4, y - 1, "########\n#bbbbbb#\n#brrrrb#\n.#rllr#.\n..####..", trait_),
        Bouche::Rond if a.stade == Stade::Bebe => i.lettres(x - 1, y - 1, "##\n##", trait_),
        Bouche::Rond => i.lettres(x - 2, y - 1, ".##.\n#bb#\n#rr#\n.##.", trait_),
        Bouche::Chante => i.lettres(x - 3, y - 2, ".####.\n#bbbb#\n#bbbb#\n#brrb#\n.####.", trait_),
        Bouche::Mache => {
            i.lettres(x - 2, y, "####", trait_);
            for s in [-1.0f32, 1.0] {
                i.forme(p.cx + s * p.rx * 0.50, y as f32 + 1.0, 4.6 * p.k, 3.8 * p.k, 2.0, |_, _, _, _| Some(mele(t.joues, t.poil, 0.35)));
            }
        }
        Bouche::Petite => i.lettres(x - 1, y, "##", trait_),
    }
}

/// Un peu de terre et une feuille : il a bien joué.
fn saletes(i: &mut Image, p: &Plan, combien: f32) {
    let taches = [(-0.62, -0.30, 0), (0.58, 0.60, 1), (0.30, -0.66, 0), (-0.40, 0.74, 1), (0.80, 0.02, 0), (-0.86, 0.26, 1)];
    let n = (combien * taches.len() as f32).ceil() as usize;
    for (u, v, g) in taches.into_iter().take(n) {
        let (x, y) = ((p.cx + u * p.rx) as i32, (p.cy + v * p.ry) as i32);
        let art = if g == 0 { ".##.\n####\n###." } else { ".#.\n###" };
        for (dy, l) in art.lines().enumerate() {
            for (dx, c) in l.chars().enumerate() {
                if c == '#' {
                    let (x, y) = (x + dx as i32, y + dy as i32);
                    let dessous = i.lire(x, y);
                    i.sur(x, y, mele(dessous, 0x9A7358, 0.55));
                }
            }
        }
    }
}

// ---------- Chapeaux ----------

pub struct Accessoire {
    pub nom: &'static str,
    pub prix: u32,
}

/// Le premier : tête nue.
pub const CHAPEAUX: [Accessoire; 13] = [
    Accessoire { nom: "Tête nue", prix: 0 },
    Accessoire { nom: "Petit nœud", prix: 25 },
    Accessoire { nom: "Couronne de fleurs", prix: 40 },
    Accessoire { nom: "Bonnet à pompon", prix: 45 },
    Accessoire { nom: "Béret", prix: 45 },
    Accessoire { nom: "Chapeau de paille", prix: 50 },
    Accessoire { nom: "Chapeau champignon", prix: 60 },
    Accessoire { nom: "Fraise", prix: 60 },
    Accessoire { nom: "Écouteurs", prix: 75 },
    Accessoire { nom: "Bonnet de nuit", prix: 70 },
    Accessoire { nom: "Chapeau de fête", prix: 55 },
    Accessoire { nom: "Bouée canard", prix: 90 },
    Accessoire { nom: "Petite couronne", prix: 120 },
];

fn chapeau(i: &mut Image, n: u8, p: &Plan) {
    let k = p.k;
    let (cx, h) = (p.cx, p.sommet() + 2.0);
    match n {
        1 => {
            // Nœud, posé sur le côté.
            let (x, y) = (cx + p.rx * 0.42, h + 3.0 * k);
            couche(i, |c| {
                for s in [-1.0f32, 1.0] {
                    c.boule(x + s * 6.0 * k, y, 5.4 * k, 4.6 * k, tons(0xF58CA6));
                }
            });
            couche(i, |c| c.boule(x, y, 2.6 * k, 3.0 * k, tons(0xE9688A)));
        }
        2 => {
            for n in 0..7 {
                let u = (n as f32 - 3.0) / 3.0;
                let (x, y) = (cx + u * p.rx * 0.74, h + 2.5 + u * u * 8.0 * k);
                let c3 = [0xFFFFFF, 0xFFB8CE, 0xFFE08A, 0xC9B8F5, 0xFFE08A, 0xFFB8CE, 0xFFFFFF][n];
                couche(i, |c| {
                    c.ovale(x + 4.0 * k, y + 2.0, 2.6 * k, 1.8 * k, 0x8CCB8A);
                    for a in 0..5 {
                        let (s, co) = (a as f32 * 1.2566 - 1.57).sin_cos();
                        c.ovale(x + co * 2.6 * k, y + s * 2.6 * k, 2.1 * k, 2.1 * k, c3);
                    }
                    c.ovale(x, y, 1.6 * k, 1.6 * k, if c3 == 0xFFE08A { 0xF29C6B } else { 0xFFD166 });
                });
            }
        }
        3 => {
            couche(i, |c| {
                c.forme(cx, h + 5.0 * k, 17.0 * k, 15.0 * k, 2.2, |u, v, x, _| (v < 0.1).then_some(if x.rem_euclid(5) == 0 { tons(0x8FB8EE)[2] } else { tons(0x8FB8EE)[ton(u, v)] }));
            });
            couche(i, |c| c.boule(cx, h - 11.0 * k, 5.0 * k, 5.0 * k, tons(0xFFF8EC)));
            couche(i, |c| {
                c.boule_carree(cx, h + 5.5 * k, 18.5 * k, 4.4 * k, 3.0, tons(0xFFF8EC));
                for x in (cx - 17.0 * k) as i32..(cx + 17.0 * k) as i32 {
                    if x.rem_euclid(4) == 0 {
                        c.sur(x, (h + 5.0 * k) as i32, 0xE6D8DC);
                        c.sur(x, (h + 6.0 * k) as i32, 0xE6D8DC);
                    }
                }
            });
        }
        4 => {
            couche(i, |c| c.rect(cx as i32 - 5, (h - 9.0 * k) as i32, 2, 5, 0xD96A78));
            couche(i, |c| {
                c.boule(cx - 4.0 * k, h, 20.0 * k, 8.0 * k, tons(0xEF7F8C));
                c.boule(cx + 2.0 * k, h + 4.0 * k, 15.0 * k, 4.0 * k, tons(0xE06C7C));
            });
        }
        5 => {
            couche(i, |c| {
                c.boule(cx, h + 5.0 * k, 28.0 * k, 5.4 * k, tons(0xF7D68A));
            });
            couche(i, |c| {
                c.forme(cx, h + 3.0 * k, 15.0 * k, 13.0 * k, 2.4, |u, v, x, y| {
                    (v < 0.1).then_some(if v > -0.30 { 0xF07F92 } else if (x + y).rem_euclid(4) == 0 { 0xE5BB68 } else { tons(0xF7D68A)[ton(u, v)] })
                });
            });
        }
        6 => {
            couche(i, |c| {
                c.forme(cx, h + 7.0 * k, 23.0 * k, 19.0 * k, 2.1, |u, v, _, _| (v < 0.12).then_some(tons(0xF07A76)[ton(u, v)]));
                for (dx, dy, r) in [(-11.0, -1.0, 3.2), (1.0, -5.0, 3.8), (13.0, 0.0, 3.0), (-4.0, 4.5, 2.0), (7.0, 4.0, 1.8)] {
                    c.ovale(cx + dx * k, h + dy * k, r * k, r * 0.84 * k, BLANC);
                }
                for x in (cx - 22.0 * k) as i32..(cx + 22.0 * k) as i32 {
                    c.sur(x, (h + 8.0 * k) as i32, 0xFFEFD8);
                }
            });
        }
        7 => {
            couche(i, |c| {
                c.forme(cx, h + 5.0 * k, 16.0 * k, 17.0 * k, 1.8, |u, v, _, _| (v < 0.22).then_some(tons(0xF26B7A)[ton(u, v)]));
                for (dx, dy) in [(-9.0, 2.0), (-3.0, -3.0), (4.0, 1.0), (10.0, 3.0), (-5.0, 6.0), (2.0, 7.0), (5.0, -6.0)] {
                    c.sur((cx + dx * k) as i32, (h + dy * k) as i32, 0xFFE9A8);
                }
            });
            couche(i, |c| {
                for a in [-1.0f32, -0.5, 0.0, 0.5, 1.0] {
                    c.ovale(cx + a * 8.0 * k, h - 11.0 * k + a.abs() * 4.0 * k, 3.4 * k, 2.4 * k, if a == 0.0 { 0xA6DC92 } else { 0x86C77E });
                }
                c.rect(cx as i32 - 1, (h - 17.0 * k) as i32, 2, 4, 0x6FAE6C);
            });
        }
        8 => {
            // Écouteurs : un arceau et deux coussinets.
            couche(i, |c| {
                for y in (h - 6.0) as i32..(p.cy) as i32 {
                    for x in (cx - p.rx * 1.2) as i32..(cx + p.rx * 1.2) as i32 {
                        let (u, v) = ((x as f32 + 0.5 - cx) / p.rx, (y as f32 + 0.5 - p.cy) / p.ry);
                        let r = (u.abs().powf(2.15) + v.abs().powf(2.15)).powf(1.0 / 2.15);
                        if (1.0..1.0 + 3.2 / p.ry).contains(&r) {
                            c.point(x, y, tons(0xFFF3E4)[if u < 0.0 { 1 } else { 2 }]);
                        }
                    }
                }
            });
            for s in [-1.0f32, 1.0] {
                couche(i, |c| {
                    c.boule_carree(cx + s * p.rx * 1.02, p.cy - 1.0, 4.6 * k, 7.6 * k, 2.6, tons(0xF58CA6));
                    c.ovale(cx + s * (p.rx * 1.02 + 0.6), p.cy - 1.0, 1.6 * k, 3.4 * k, 0xFFD3DE);
                });
            }
        }
        9 => {
            // Bonnet de nuit : il pend sur le côté.
            let raye = |x: i32, y: i32, n: usize| tons(if (x + y).rem_euclid(8) < 4 { 0xA9B6F0 } else { 0xC9D2FA })[n];
            couche(i, |c| {
                for n in 0..30 {
                    let q = n as f32 / 29.0;
                    let (x, y) = (cx + 2.0 + q * 27.0 * k, h - 5.0 * k - (q * 2.6).sin() * 6.0 * k + q * q * q * 21.0 * k);
                    let r = (10.0 - q * 7.0) * k;
                    c.forme(x, y, r, r, 2.0, |u, v, x, y| Some(raye(x, y, ton(u, v))));
                }
                c.forme(cx, h + 6.0 * k, 16.5 * k, 17.0 * k, 2.2, |u, v, x, y| (v < 0.1).then_some(raye(x, y, ton(u, v))));
            });
            couche(i, |c| c.boule(cx + 29.5 * k, h + 13.0 * k, 4.2 * k, 4.2 * k, tons(0xFFF3C0)));
            couche(i, |c| c.boule_carree(cx, h + 6.0 * k, 18.0 * k, 3.8 * k, 3.0, tons(0xFFF8EC)));
        }
        10 => {
            couche(i, |c| {
                let haut = 22.0 * k;
                for y in 0..haut as i32 {
                    let demi = 10.5 * k * (1.0 - y as f32 / haut) + 0.6;
                    for x in -(demi.round() as i32)..=demi.round() as i32 {
                        c.point(cx as i32 + x, (h + 6.0 * k) as i32 - y, [0xFFD166, 0xF58CA6, 0x9CD8E8, 0xC9B8F5][((x + y * 2) as f32 / (4.0 * k)).floor().rem_euclid(4.0) as usize]);
                    }
                }
            });
            couche(i, |c| c.boule(cx, h - 17.0 * k, 3.8 * k, 3.8 * k, tons(0xFFF3C0)));
        }
        11 => {
            // Bouée : autour du ventre, devant et derrière.
            let y = p.cy + p.ry * 0.62;
            couche(i, |c| {
                c.forme(cx, y, p.rx * 1.18, 6.4 * k, 2.2, |u, v, _, _| Some(if ((u * 4.0).floor() as i32).rem_euclid(2) == 0 { tons(0xFFE08A)[ton(u, v)] } else { tons(0xFFF8EC)[ton(u, v)] }));
            });
            let x = cx - p.rx * 0.98;
            couche(i, |c| c.boule(x, y - 9.0 * k, 6.2 * k, 5.8 * k, tons(0xFFE08A)));
            couche(i, |c| c.boule(x - 6.5 * k, y - 8.0 * k, 3.2 * k, 1.9 * k, tons(0xF7A35C)));
            i.rect((x - 3.0 * k) as i32, (y - 11.0 * k) as i32, 2, 2, PUPILLE);
        }
        12 => {
            couche(i, |c| {
                let l = 12.0 * k;
                for x in -(l as i32)..=l as i32 {
                    let u = (x as f32 / l + 1.0) * 1.5;
                    let dent = (1.0 - (u.fract() - 0.5).abs() * 2.0) * 7.0 * k;
                    for y in 0..(5.0 * k + dent) as i32 {
                        c.point(cx as i32 + x, (h + 4.0 * k) as i32 - y, if y < 2 { 0xF2B74F } else { 0xFFD877 });
                    }
                }
                c.point(cx as i32, (h + 1.0) as i32, 0xF07F92);
                c.point(cx as i32 - 1, (h + 1.0) as i32, 0xF07F92);
                c.point((cx - 8.0 * k) as i32, (h + 1.0) as i32, 0x8FC7EE);
                c.point((cx + 7.0 * k) as i32, (h + 1.0) as i32, 0x8FC7EE);
            });
        }
        _ => {}
    }
}

// ---------- L'œuf ----------

/// Un œuf, à la couleur de celui qui dort dedans. `fente` : 0 intact, 3 prêt à s'ouvrir.
pub fn oeuf(teinte: u8, fente: u8, penche: f32, etire: f32) -> Image {
    let t = &TEINTES[teinte as usize % TEINTES.len()];
    let mut i = Image::new(COTE, COTE);
    let (rx, ry) = (15.0 * (1.0 - etire * 0.6), 18.5 * (1.0 + etire));
    let (cx, cy) = (PIEDS.0 as f32, PIEDS.1 as f32 - ry);
    couche(&mut i, |c| {
        for y in (cy - ry) as i32..=(cy + ry) as i32 {
            for x in (cx - rx) as i32 - 1..=(cx + rx) as i32 + 1 {
                let v = (y as f32 + 0.5 - cy) / ry;
                // Plus pointu en haut.
                let large = rx * (1.0 + v * 0.16);
                let u = (x as f32 + 0.5 - cx) / large;
                if u * u + v * v <= 1.0 {
                    c.point(x, y, tons(t.clair)[ton(u, v)]);
                }
            }
        }
        // Des taches de la couleur du poil.
        for (u, v, r) in [(-0.45, -0.35, 4.0), (0.42, -0.05, 5.0), (-0.30, 0.42, 5.2), (0.12, -0.66, 3.0), (0.50, 0.62, 3.4), (-0.86, 0.08, 3.0)] {
            c.forme(cx + u * rx, cy + v * ry, r, r * 0.86, 2.0, |_, _, x, y| {
                let dedans = ((x as f32 + 0.5 - cx) / rx).powi(2) + ((y as f32 + 0.5 - cy) / ry).powi(2) < 0.98;
                dedans.then_some(t.poil)
            });
        }
        if teinte == RARE {
            for (u, v) in [(-0.1, 0.1), (0.45, -0.4), (-0.6, 0.6), (-0.5, -0.6), (0.2, 0.7)] {
                let (x, y) = ((cx + u * rx) as i32, (cy + v * ry) as i32);
                for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                    c.sur(x + dx, y + dy, lueur(0xFFE9A0));
                }
            }
        }
    });
    // La fente court en zigzag.
    if fente > 0 {
        let y0 = (cy - ry * 0.12) as i32;
        let demi: i32 = [0, 5, 10, 15][fente.min(3) as usize];
        for dx in -demi..=demi {
            let z = [0, 1, 2, 3, 2, 1][(dx + 60).rem_euclid(6) as usize];
            i.sur(cx as i32 + dx, y0 + z - 1, ENCRE);
            if fente > 1 {
                i.sur(cx as i32 + dx, y0 + z, lueur(0xFFF3C0));
            }
        }
    }
    let p = Plan { cx, cy, rx, ry, k: 1.0 };
    if penche.abs() > 0.3 { pencher(&i, penche, &p) } else { i }
}

/// Les deux moitiés de coquille : le bas, où il se tient, et le haut, qui s'envole.
pub fn coquilles(teinte: u8) -> [Image; 2] {
    let e = oeuf(teinte, 0, 0.0, 0.0);
    let milieu = PIEDS.1 - 18;
    let zig = |x: i32| [0, 1, 2, 3, 2, 1][x.rem_euclid(6) as usize];
    [true, false].map(|bas| {
        let mut i = e.clone();
        for y in 0..i.h {
            for x in 0..i.w {
                if (y >= milieu + zig(x)) != bas {
                    i.gomme(x, y);
                }
            }
        }
        i.contour_doux();
        i
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tout_tient_dans_la_planche() {
        for stade in [Stade::Bebe, Stade::Petit, Stade::Grand] {
            for forme in FORMES {
                for chapeau in 0..CHAPEAUX.len() as u8 {
                    for etire in [-0.3, 0.0, 0.3] {
                        let i = dessiner(&Allure { stade, forme, teinte: 0, chapeau }, &Pose { etire, oreilles: 1.0, queue: 1.0, ..Pose::DEBOUT });
                        for k in 0..COTE {
                            for (x, y) in [(k, 0), (k, COTE - 1), (0, k), (COTE - 1, k)] {
                                assert_eq!(i.lire(x, y), 0, "{stade:?} {forme:?} chapeau {chapeau} : touche le bord en {x}, {y}");
                            }
                        }
                    }
                }
            }
        }
    }
}
