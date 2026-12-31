//! L'île : sa forme, son sol pixel par pixel, ce qui y pousse et où l'on peut marcher.
//! Tout est calculé une fois, à partir de quelques lignes et d'un peu de bruit : l'île est la même
//! pour tout le monde, d'une visite à l'autre.

use crate::maisons::Maison;
use crate::maths::{Hasard, bruit, entre, grain, rampe, segment};
use crate::nature::Essence;

/// Côté de l'île, mer comprise (pixels d'art).
pub const COTE: i32 = 960;
/// Hauteur de la falaise.
pub const FALAISE: i32 = 30;

/// Matières du sol : rang dans la palette de la saison, ou eau.
pub mod mat {
    pub const HERBE: u8 = 0; // clair, base, ombre, brins
    pub const LISIERE: u8 = 4;
    pub const CHEMIN: u8 = 5; // clair, base, ombre
    pub const SABLE: u8 = 8; // clair, base, ombre
    pub const MOUILLE: u8 = 11;
    pub const ROCHE: u8 = 12; // quatre tons
    pub const BERGE: u8 = 16; // deux tons
    pub const FLEURETTE: u8 = 18; // deux tons
    pub const BOIS: u8 = 20; // quatre tons
    pub const PAVE: u8 = 24; // trois tons
    pub const MER: u8 = 240;
    pub const RIVIERE: u8 = 241;
    pub const CHUTE: u8 = 242;
}

/// Bois et pavés ne changent pas avec les saisons.
pub const BOIS: [u32; 4] = [0xF0CFA2, 0xDDB285, 0xBE8E6C, 0x8F6A60];
pub const PAVES: [u32; 3] = [0xFBEFE0, 0xEEDCCB, 0xD0B8AE];

#[derive(Clone, Copy, Debug)]
pub struct Arbre {
    pub x: i32,
    pub y: i32,
    pub essence: Essence,
    pub variante: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Element {
    Buisson,
    Rocher,
    Souche,
    Herbes,
    /// Feuille de nénuphar (fleurie ou non).
    Nenuphar(bool),
}

#[derive(Clone, Copy, Debug)]
pub struct Decor {
    pub x: i32,
    pub y: i32,
    pub quoi: Element,
    pub variante: u32,
}

/// Une maison et le bas de sa porte.
#[derive(Clone, Copy, Debug)]
pub struct Batie {
    pub maison: Maison,
    pub x: i32,
    pub y: i32,
}

pub const PLACE: (i32, i32) = (440, 500);
pub const FEU: (i32, i32) = (440, 498);
pub const ESCALIERS: [i32; 2] = [368, 776];
/// Bout du ponton, là où accoste la barque.
pub const PONTON: (i32, i32) = (500, 896);
pub const BOITE: (i32, i32) = (334, 470);

/// La maison du joueur, celles des habitants (dans l'ordre de `habitants::GENS`), puis la roulotte et le phare.
pub const MAISONS: [Batie; 10] = [
    Batie { maison: Maison::Chaumiere, x: 282, y: 462 },
    Batie { maison: Maison::Champignon, x: 560, y: 626 },
    Batie { maison: Maison::Souche, x: 172, y: 452 },
    Batie { maison: Maison::Theiere, x: 312, y: 664 },
    Batie { maison: Maison::Citrouille, x: 752, y: 500 },
    Batie { maison: Maison::Gland, x: 480, y: 226 },
    Batie { maison: Maison::Yourte, x: 768, y: 236 },
    Batie { maison: Maison::Coquillage, x: 350, y: 812 },
    Batie { maison: Maison::Roulotte, x: 510, y: 452 },
    Batie { maison: Maison::Phare, x: 772, y: 826 },
];
pub const CHEZ_MOI: usize = 0;
pub const ROULOTTE: usize = 8;
pub const PHARE: usize = 9;

const CHEMINS: [&[(f32, f32)]; 9] = [
    &[(440.0, 500.0), (380.0, 492.0), (330.0, 480.0), (282.0, 474.0), (230.0, 478.0), (172.0, 464.0)],
    &[(440.0, 500.0), (410.0, 440.0), (376.0, 400.0), (368.0, 372.0)],
    &[(368.0, 320.0), (378.0, 280.0), (430.0, 250.0), (480.0, 240.0), (560.0, 252.0), (637.0, 250.0), (720.0, 252.0), (768.0, 248.0)],
    &[(768.0, 248.0), (780.0, 290.0), (776.0, 320.0)],
    &[(776.0, 368.0), (790.0, 400.0), (820.0, 440.0), (816.0, 490.0), (752.0, 514.0)],
    &[(440.0, 500.0), (520.0, 490.0), (598.0, 482.0), (680.0, 500.0), (752.0, 514.0)],
    &[(440.0, 500.0), (446.0, 570.0), (470.0, 640.0), (490.0, 720.0), (500.0, 800.0)],
    &[(462.0, 632.0), (510.0, 644.0), (560.0, 638.0)],
    &[(478.0, 690.0), (400.0, 690.0), (312.0, 676.0)],
];
const SENTIERS: [&[(f32, f32)]; 2] = [
    &[(490.0, 726.0), (580.0, 740.0), (680.0, 780.0), (772.0, 838.0)],
    &[(496.0, 790.0), (430.0, 812.0), (350.0, 824.0)],
];

const HAUTE: [(f32, f32); 5] = [(612.0, 176.0), (640.0, 214.0), (637.0, 260.0), (628.0, 300.0), (630.0, 400.0)];
const BASSE: [(f32, f32); 8] =
    [(630.0, 350.0), (606.0, 420.0), (598.0, 482.0), (604.0, 540.0), (648.0, 600.0), (716.0, 656.0), (810.0, 700.0), (960.0, 740.0)];
/// Mare des nénuphars : centre et rayons.
pub const MARE: (f32, f32, f32, f32) = (196.0, 590.0, 48.0, 30.0);
const SOURCE: (f32, f32, f32, f32) = (606.0, 164.0, 46.0, 26.0);

fn ligne(x: f32, y: f32, l: &[(f32, f32)]) -> f32 {
    l.windows(2).map(|w| segment(x, y, w[0], w[1])).fold(f32::MAX, f32::min)
}

/// Distance au rivage, à peu près : positive sur la terre.
pub fn terre(x: f32, y: f32) -> f32 {
    let (dx, dy) = (((x - 480.0) / 394.0).abs(), ((y - 478.0) / 386.0).abs());
    let r = (dx.powf(2.7) + dy.powf(2.7)).powf(1.0 / 2.7);
    let corps = (1.0 - r) * 388.0;
    let cap = 74.0 - (x - 780.0).hypot(y - 806.0);
    corps.max(cap) + (bruit(x / 86.0, y / 86.0, 11) - 0.5) * 58.0 + (bruit(x / 24.0, y / 24.0, 12) - 0.5) * 13.0
}

/// Bord du plateau : tout ce qui est plus haut sur l'écran est perché.
pub fn bord(x: f32) -> f32 {
    let b = |x: f32| 326.0 + (bruit(x / 66.0, 0.0, 21) - 0.5) * 46.0 + (bruit(x / 14.0, 4.0, 22) - 0.5) * 7.0;
    let mut y = b(x);
    for e in ESCALIERS {
        y = entre(y, 326.0, rampe(46.0, 22.0, (x - e as f32).abs()));
    }
    // La cascade tombe d'un bord bien droit.
    entre(y, 328.0, rampe(40.0, 20.0, (x - 629.0).abs()))
}

fn ovale(x: f32, y: f32, o: (f32, f32, f32, f32)) -> f32 {
    (1.0 - ((x - o.0) / o.2).hypot((y - o.1) / o.3)) * o.2.min(o.3)
}

/// Eau douce : positive dedans.
fn douce(x: f32, y: f32) -> f32 {
    let flou = (bruit(x / 17.0, y / 17.0, 31) - 0.5) * 7.0;
    let haut = y < 340.0;
    let l = if haut { ligne(x, y, &HAUTE) } else { ligne(x, y, &BASSE) };
    let large = if haut { 13.0 } else { 14.0 + ((y - 560.0) / 14.0).clamp(0.0, 9.0) };
    (large - l).max(ovale(x, y, MARE)).max(ovale(x, y, SOURCE)) + flou
}

fn plage(x: f32, y: f32) -> f32 {
    let sud = rampe(620.0, 800.0, y);
    30.0 + 34.0 * sud + (bruit(x / 50.0, y / 50.0, 41) - 0.5) * 26.0 + (bruit(x / 11.0, y / 11.0, 42) - 0.5) * 7.0
}

pub struct Ile {
    pub mat: Vec<u8>,
    /// Dans l'eau : distance à la terre. Sur le sable : distance à la mer, en négatif.
    pub dist: Vec<i8>,
    /// Là où l'on peut poser le pied, sans compter les objets.
    sol: Vec<bool>,
    /// Le même, une fois les objets posés.
    pub pied: Vec<bool>,
    pub arbres: Vec<Arbre>,
    pub decors: Vec<Decor>,
    /// Où poussent les fleurs sauvages (x, y, espèce).
    pub fleurs: Vec<(i32, i32, u8)>,
    /// Endroits de la plage où la mer peut déposer quelque chose.
    pub laisses: Vec<(i32, i32)>,
}

#[inline]
pub fn rang(x: i32, y: i32) -> usize {
    (y * COTE + x) as usize
}

pub fn dedans(x: i32, y: i32) -> bool {
    x >= 0 && y >= 0 && x < COTE && y < COTE
}

/// Un pont ou le ponton : coin, taille.
const PLANCHERS: [(i32, i32, i32, i32); 3] = [(572, 470, 54, 26), (612, 238, 50, 24), (488, 826, 24, 74)];

impl Ile {
    pub fn new() -> Ile {
        let n = (COTE * COTE) as usize;
        let mut ile = Ile {
            mat: vec![mat::MER; n],
            dist: vec![0; n],
            sol: vec![false; n],
            pied: Vec::new(),
            arbres: Vec::new(),
            decors: Vec::new(),
            fleurs: Vec::new(),
            laisses: Vec::new(),
        };
        ile.dessiner_sol();
        ile.mesurer_eaux();
        ile.batir();
        ile.planter();
        ile.pied = ile.sol.clone();
        ile.encombrer(&[]);
        let mut h = Hasard::new(77);
        while ile.laisses.len() < 90 {
            let (x, y) = (h.entier(COTE as usize) as i32, 400 + h.entier(COTE as usize - 400) as i32);
            let sable = (mat::SABLE..=mat::MOUILLE).contains(&ile.matiere(x, y)) && (-34..=-13).contains(&ile.dist[rang(x, y)]);
            if sable && ile.libre(x as f32, y as f32) {
                ile.laisses.push((x, y));
            }
        }
        ile
    }

    fn dessiner_sol(&mut self) {
        let bords: Vec<f32> = (0..COTE).map(|x| bord(x as f32)).collect();
        // Cartes de l'eau et de la terre, pour regarder le voisinage ensuite.
        let mut eau = vec![false; self.mat.len()];
        let mut rive = vec![0f32; self.mat.len()];
        for y in 0..COTE {
            for x in 0..COTE {
                let (fx, fy) = (x as f32, y as f32);
                let i = rang(x, y);
                // Loin au large ou au cœur de l'île, inutile de calculer le détail.
                rive[i] = terre(fx, fy);
                eau[i] = rive[i] > 0.0 && douce(fx, fy) > 0.0;
            }
        }
        for y in 0..COTE {
            for x in 0..COTE {
                let i = rang(x, y);
                let t = rive[i];
                if t <= 0.0 {
                    continue;
                }
                let (fx, fy) = (x as f32, y as f32);
                let b = bords[x as usize];
                let perche = fy < b;
                let face = !perche && fy < b + FALAISE as f32;
                let g = grain(x, y, 1);
                if face {
                    self.mat[i] = self.falaise(x, y, b as i32, eau[rang(x, (b as i32 - 2).max(0))] && ligne(fx, b, &HAUTE) < 14.5);
                    continue;
                }
                if eau[i] {
                    // La berge se voit quand la terre est derrière l'eau.
                    let haut = (1..=6).find(|d| !eau[rang(x, (y - d).max(0))] && rive[rang(x, (y - d).max(0))] > 0.0);
                    let sable = t < plage(fx, fy);
                    self.mat[i] = match haut {
                        Some(d) if !sable && !(fy - (b + FALAISE as f32) < 8.0 && !perche) => mat::BERGE + (d > 2) as u8,
                        _ => mat::RIVIERE,
                    };
                    continue;
                }
                self.sol[i] = true;
                if perche && t < 7.0 + bruit(fx / 9.0, fy / 9.0, 51) * 5.0 {
                    // Le plateau finit en rochers dans la mer.
                    let l = bruit(fx / 5.0, fy / 5.0, 52) + (t - 6.0) * 0.05;
                    self.mat[i] = mat::ROCHE + if l > 0.62 { 0 } else if l > 0.42 { 1 } else if l > 0.25 { 2 } else { 3 };
                    self.sol[i] = false;
                    continue;
                }
                let p = plage(fx, fy);
                if !perche && t < p {
                    // La lisière de l'herbe déborde sur le sable.
                    let herbe = (1..=3).find(|d| {
                        let j = rang(x, (y - d).max(0));
                        rive[j] >= plage(fx, (y - d) as f32) && !eau[j]
                    });
                    let l = bruit(fx / 26.0 + fy / 60.0, fy / 22.0, 61) + (bruit(fx / 6.0, fy / 5.0, 62) - 0.5) * 0.2;
                    self.mat[i] = if herbe.is_some() { mat::LISIERE } else { mat::SABLE + if g > 0.984 { 2 } else if l > 0.68 { 0 } else { 1 } };
                    continue;
                }
                if perche && fy > b - 3.0 {
                    self.mat[i] = if fy > b - 1.5 { mat::LISIERE } else { mat::HERBE };
                    continue;
                }
                let flou = (bruit(fx / 9.0, fy / 9.0, 71) - 0.5) * 6.0;
                let place = 46.0 - (fx - PLACE.0 as f32).hypot((fy - PLACE.1 as f32) * 1.25) + flou * 0.4;
                if place > 0.0 {
                    self.mat[i] = pave(x, y, place);
                    continue;
                }
                let c = CHEMINS.iter().map(|c| ligne(fx, fy, c)).fold(f32::MAX, f32::min) + flou;
                if c < 9.0 {
                    let l = bruit(fx / 12.0, fy / 9.0, 72);
                    self.mat[i] = mat::CHEMIN + if c > 7.4 || g > 0.985 { 2 } else if l > 0.62 { 0 } else { 1 };
                    continue;
                }
                let s = SENTIERS.iter().map(|c| ligne(fx, fy, c)).fold(f32::MAX, f32::min);
                if s < 9.0 {
                    // Pas japonais : des pierres rondes dans l'herbe.
                    let (cx, cy) = (x.div_euclid(12) * 12 + 6, y.div_euclid(10) * 10 + 5);
                    let d = ((x - cx) as f32 / 5.0).hypot((y - cy) as f32 / 3.8);
                    if d < 1.0 && SENTIERS.iter().map(|c| ligne(cx as f32, cy as f32, c)).fold(f32::MAX, f32::min) < 7.0 {
                        self.mat[i] = mat::PAVE + if d > 0.78 && y > cy { 2 } else if y < cy - 1 { 0 } else { 1 };
                        continue;
                    }
                }
                self.mat[i] = herbe(x, y);
                // Un trait d'ombre au bord de l'eau et sous les falaises.
                if (0..2).any(|d| eau[rang(x, (y + d + 1).min(COTE - 1))]) || eau[rang((x + 1).min(COTE - 1), y)] || eau[rang(x - 1, y)] {
                    self.mat[i] = mat::LISIERE;
                } else if !perche && fy < b + FALAISE as f32 + 4.0 {
                    self.mat[i] = mat::HERBE + 3;
                }
            }
        }
    }

    fn falaise(&self, x: i32, y: i32, b: i32, chute: bool) -> u8 {
        if chute {
            return mat::CHUTE;
        }
        let d = y - b;
        // Une frange d'herbe pend du bord.
        if d < 3 + (grain(x / 2, 0, 81) * 4.0) as i32 {
            return if d < 2 { mat::HERBE + 2 } else { mat::LISIERE };
        }
        if d >= FALAISE - 3 && grain(x / 3, 0, 82) > 0.45 + (FALAISE - 1 - d) as f32 * 0.2 {
            return mat::HERBE + 3;
        }
        // De gros blocs, clairs en haut, sombres dans les joints.
        let rangee = (d + 3) / 9;
        let dans_y = (d + 3) % 9;
        let decale = (grain(rangee, 7, 83) * 14.0) as i32;
        let dans_x = (x + decale + (grain(x / 15, rangee, 84) * 3.0) as i32).rem_euclid(15);
        let l = bruit(x as f32 / 8.0, y as f32 / 6.0, 85);
        mat::ROCHE
            + if dans_y == 8 || dans_x == 14 {
                3
            } else if dans_y == 0 || (dans_x == 0 && dans_y < 5) {
                0
            } else if l < 0.30 || dans_y == 7 {
                2
            } else {
                1
            }
    }

    /// Distance de chaque pixel d'eau à la terre, et de chaque grain de sable à la mer.
    fn mesurer_eaux(&mut self) {
        let eau = |m: u8| m == mat::MER || m == mat::RIVIERE;
        let mesurer = |zero: &dyn Fn(u8) -> bool, mats: &[u8]| -> Vec<u8> {
            let c = COTE as usize;
            let mut d: Vec<u16> = mats.iter().map(|m| if zero(*m) { 0 } else { 900 }).collect();
            for y in 0..c {
                for x in 0..c {
                    let i = y * c + x;
                    let mut v = d[i];
                    if x > 0 { v = v.min(d[i - 1] + 5); }
                    if y > 0 { v = v.min(d[i - c] + 5); }
                    if x > 0 && y > 0 { v = v.min(d[i - c - 1] + 7); }
                    if x + 1 < c && y > 0 { v = v.min(d[i - c + 1] + 7); }
                    d[i] = v;
                }
            }
            for y in (0..c).rev() {
                for x in (0..c).rev() {
                    let i = y * c + x;
                    let mut v = d[i];
                    if x + 1 < c { v = v.min(d[i + 1] + 5); }
                    if y + 1 < c { v = v.min(d[i + c] + 5); }
                    if x + 1 < c && y + 1 < c { v = v.min(d[i + c + 1] + 7); }
                    if x > 0 && y + 1 < c { v = v.min(d[i + c - 1] + 7); }
                    d[i] = v;
                }
            }
            d.iter().map(|v| (v / 5).min(120) as u8).collect()
        };
        let a_terre = mesurer(&|m| !eau(m), &self.mat);
        let a_mer = mesurer(&|m| m == mat::MER, &self.mat);
        for i in 0..self.mat.len() {
            let m = self.mat[i];
            self.dist[i] = if eau(m) {
                a_terre[i] as i8
            } else if (mat::SABLE..mat::SABLE + 3).contains(&m) {
                -(a_mer[i] as i8)
            } else {
                0
            };
        }
    }

    /// Ponts, ponton et escaliers.
    fn batir(&mut self) {
        for (n, (x0, y0, l, h)) in PLANCHERS.into_iter().enumerate() {
            let debout = n == 2;
            for y in y0..y0 + h {
                for x in x0..x0 + l {
                    let i = rang(x, y);
                    let (le_long, travers, large) = if debout { (y - y0, x - x0, l) } else { (x - x0, y - y0, h) };
                    let rambarde = travers < 3 || travers >= large - 3;
                    let t = if rambarde {
                        if travers == 0 || travers == large - 1 { 3 } else if le_long % 12 < 3 { 0 } else { 2 }
                    } else if le_long % 6 == 5 {
                        2
                    } else if grain(le_long / 6, travers / 5, 5) > 0.72 || le_long % 6 == 0 {
                        0
                    } else {
                        1
                    };
                    self.mat[i] = mat::BOIS + t;
                    self.dist[i] = 0;
                    self.sol[i] = !rambarde;
                }
            }
        }
        for e in ESCALIERS {
            let b = bord(e as f32) as i32;
            for y in b - 4..b + FALAISE + 5 {
                for x in e - 14..e + 14 {
                    let i = rang(x, y);
                    let k = (y - b + 4) % 5;
                    let mur = x < e - 11 || x >= e + 11;
                    self.mat[i] = if mur {
                        mat::ROCHE + if x == e - 14 || x == e + 13 { 3 } else if (y - b) % 8 == 0 { 2 } else { 0 }
                    } else {
                        mat::PAVE + if k == 4 { 2 } else if k < 2 { 0 } else { 1 }
                    };
                    self.sol[i] = !mur;
                }
            }
        }
    }

    fn planter(&mut self) {
        let mut h = Hasard::new(2026);
        let chemins = |x: f32, y: f32| {
            let c = CHEMINS.iter().chain(SENTIERS.iter()).map(|c| ligne(x, y, c)).fold(f32::MAX, f32::min);
            c.min((x - PLACE.0 as f32).hypot((y - PLACE.1 as f32) * 1.2) - 44.0)
        };
        // Écart aux maisons : on ne plante ni dedans, ni juste devant la porte.
        let maisons = |x: i32, y: i32, marge: i32| MAISONS.iter().any(|m| (x - m.x).abs() < 46 + marge && y > m.y - 34 - marge && y < m.y + 34 + marge);
        let au_sol = |ile: &Ile, x: i32, y: i32, r: i32| {
            (-1..=1).all(|a| (-1..=1).all(|b| dedans(x + a * r, y + b * r) && ile.mat[rang(x + a * r, y + b * r)] <= mat::HERBE + 3 || ile.mat[rang(x + a * r, y + b * r)] == mat::FLEURETTE || ile.mat[rang(x + a * r, y + b * r)] == mat::FLEURETTE + 1))
        };
        // Un petit verger autour de la place, puis le reste au gré du vent.
        let mut voulus: Vec<(i32, i32, Essence)> = vec![
            (392, 552, Essence::Cerisier),
            (488, 552, Essence::Cerisier),
            (366, 452, Essence::Pommier),
            (430, 420, Essence::Pecher),
        ];
        for _ in 0..5000 {
            let (x, y) = (60 + h.entier(840) as i32, 80 + h.entier(780) as i32);
            let perche = (y as f32) < bord(x as f32);
            let e = if perche {
                [Essence::Sapin, Essence::Sapin, Essence::Sapin, Essence::Chene][h.entier(4)]
            } else if x < 260 {
                [Essence::Chene, Essence::Sapin, Essence::Poirier, Essence::Chene, Essence::Pommier][h.entier(5)]
            } else {
                [Essence::Pommier, Essence::Poirier, Essence::Pecher, Essence::Cerisier, Essence::Chene][h.entier(5)]
            };
            voulus.push((x, y, e));
        }
        for (n, (x, y, essence)) in voulus.into_iter().enumerate() {
            let (fx, fy) = (x as f32, y as f32);
            let b = bord(fx);
            let sur_le_bord = fy > b - 10.0 && fy < b + FALAISE as f32 + 14.0;
            // Des bosquets et des clairières.
            let dense = bruit(fx / 120.0, fy / 120.0, 91);
            let ecart = if n < 4 { 20.0 } else { entre(74.0, 36.0, dense) };
            let loin = self.arbres.iter().all(|a| ((a.x - x) as f32).hypot((a.y - y) as f32 * 1.2) > ecart);
            if loin && !sur_le_bord && chemins(fx, fy) > if n < 4 { 0.0 } else { 26.0 } && !maisons(x, y, 8) && au_sol(self, x, y, 12) && self.arbres.len() < 74 {
                self.arbres.push(Arbre { x, y, essence, variante: self.arbres.len() as u32 });
            }
        }
        // Buissons, rochers, souches, herbes hautes.
        for _ in 0..4000 {
            let (x, y) = (60 + h.entier(840) as i32, 80 + h.entier(790) as i32);
            let (fx, fy) = (x as f32, y as f32);
            let compte = |i: &Ile, q: Element| i.decors.iter().filter(|d| std::mem::discriminant(&d.quoi) == std::mem::discriminant(&q)).count();
            let quoi = match h.entier(10) {
                0..=2 => Element::Buisson,
                3 => Element::Rocher,
                4 => Element::Souche,
                _ => Element::Herbes,
            };
            let trop = compte(self, quoi) >= match quoi { Element::Buisson => 26, Element::Rocher => 9, Element::Souche => 5, _ => 70 };
            let b = bord(fx);
            let r = if quoi == Element::Herbes { 5 } else { 11 };
            let libre = self.arbres.iter().all(|a| (a.x - x).abs() > 12 + r || (a.y - y).abs() > 8 + r)
                && self.decors.iter().all(|a| (a.x - x).abs() > 16 + r || (a.y - y).abs() > 10 + r);
            let falaise = fy > b - 8.0 && fy < b + FALAISE as f32 + 10.0;
            if !trop && libre && !falaise && chemins(fx, fy) > 10.0 + r as f32 && !maisons(x, y, 0) && au_sol(self, x, y, r) {
                self.decors.push(Decor { x, y, quoi, variante: h.entier(12) as u32 });
            }
        }
        // Rochers sur la plage.
        for (x, y) in [(118, 560), (640, 850), (846, 600)] {
            self.decors.push(Decor { x, y, quoi: Element::Rocher, variante: x as u32 % 5 });
        }
        for (n, (dx, dy)) in [(-28, -8), (-14, 10), (16, -12), (26, 8), (2, 14), (-34, 6)].into_iter().enumerate() {
            self.decors.push(Decor { x: MARE.0 as i32 + dx, y: MARE.1 as i32 + dy, quoi: Element::Nenuphar(n % 2 == 0), variante: 0 });
        }
        // Fleurs sauvages, par taches d'une même espèce.
        for _ in 0..5000 {
            let (x, y) = (60 + h.entier(840) as i32, 80 + h.entier(780) as i32);
            let (fx, fy) = (x as f32, y as f32);
            let tache = bruit(fx / 46.0, fy / 46.0, 95);
            let b = bord(fx);
            if tache < 0.60 || self.fleurs.len() >= 64 || (fy > b - 5.0 && fy < b + FALAISE as f32 + 8.0) || chemins(fx, fy) < 11.0 || maisons(x, y, -8) || !au_sol(self, x, y, 5) {
                continue;
            }
            let libre = self.arbres.iter().all(|a| (a.x - x).abs() > 13 || (a.y - y).abs() > 8)
                && self.decors.iter().all(|a| (a.x - x).abs() > 17 || (a.y - y).abs() > 9)
                && self.fleurs.iter().all(|f| ((f.0 - x) as f32).hypot((f.1 - y) as f32) > 12.0);
            if libre {
                let espece = (bruit(fx / 90.0, fy / 90.0, 96) * 11.0) as usize % crate::nature::NB_FLEURS;
                self.fleurs.push((x, y, espece as u8));
            }
        }
    }

    /// Reporte sur la carte tout ce qui barre le passage. `poses` : meubles de jardin (coin, taille).
    pub fn encombrer(&mut self, poses: &[(i32, i32, i32, i32)]) {
        self.pied.clone_from(&self.sol);
        let mut bloquer = |x0: i32, y0: i32, l: i32, h: i32| {
            for y in y0.max(0)..(y0 + h).min(COTE) {
                for x in x0.max(0)..(x0 + l).min(COTE) {
                    self.pied[rang(x, y)] = false;
                }
            }
        };
        for a in &self.arbres {
            bloquer(a.x - 6, a.y - 6, 12, 8);
        }
        for d in &self.decors {
            match d.quoi {
                Element::Buisson => bloquer(d.x - 12, d.y - 9, 24, 10),
                Element::Rocher => bloquer(d.x - 10, d.y - 9, 20, 10),
                Element::Souche => bloquer(d.x - 8, d.y - 8, 16, 9),
                _ => {}
            }
        }
        for m in MAISONS {
            let l = match m.maison {
                Maison::Phare => 38,
                Maison::Roulotte => 78,
                Maison::Champignon => 48,
                _ => 62,
            };
            bloquer(m.x - l / 2, m.y - 26, l, 26);
        }
        bloquer(FEU.0 - 9, FEU.1 - 7, 18, 11);
        bloquer(BOITE.0 - 4, BOITE.1 - 4, 8, 5);
        for (x, y, l, h) in poses {
            bloquer(*x, *y, *l, *h);
        }
    }

    /// Peut-on se tenir debout ici ?
    pub fn libre(&self, x: f32, y: f32) -> bool {
        let (x, y) = (x.round() as i32, y.round() as i32);
        [(-3, 0), (3, 0), (0, -2), (0, 1)].iter().all(|(a, b)| dedans(x + a, y + b) && self.pied[rang(x + a, y + b)])
    }

    pub fn matiere(&self, x: i32, y: i32) -> u8 {
        if dedans(x, y) { self.mat[rang(x, y)] } else { mat::MER }
    }

    pub fn est_eau(&self, x: i32, y: i32) -> bool {
        matches!(self.matiere(x, y), mat::MER | mat::RIVIERE)
    }

    pub fn est_herbe(&self, x: i32, y: i32) -> bool {
        matches!(self.matiere(x, y), 0..=3 | mat::FLEURETTE..=19)
    }
}

impl Default for Ile {
    fn default() -> Self {
        Self::new()
    }
}

fn herbe(x: i32, y: i32) -> u8 {
    let (fx, fy) = (x as f32, y as f32);
    // De grandes nappes de deux verts, puis des touffes en « v » et quelques fleurettes.
    let (cx, cy) = (x.div_euclid(11), y.div_euclid(9));
    let k = grain(cx, cy, 101);
    let (px, py) = (x.rem_euclid(11) - 2 - (grain(cx, cy, 102) * 5.0) as i32, y.rem_euclid(9) - 1 - (grain(cx, cy, 103) * 4.0) as i32);
    if k < 0.34 {
        // « v » : deux brins qui s'écartent.
        if matches!((px, py), (0, 0) | (1, 1) | (2, 0) | (1, 2)) {
            return mat::HERBE + 2;
        }
        if k < 0.10 && matches!((px, py), (4, 1) | (5, 2) | (6, 1)) {
            return mat::HERBE + 3;
        }
    } else if k > 0.955 {
        if matches!((px, py), (1, 0) | (0, 1) | (2, 1) | (1, 2)) {
            return mat::FLEURETTE + (grain(cx, cy, 104) > 0.6) as u8;
        }
        if (px, py) == (1, 1) {
            return mat::FLEURETTE + 1;
        }
    }
    let l = bruit(fx / 44.0, fy / 34.0, 105) + (bruit(fx / 7.0, fy / 6.0, 106) - 0.5) * 0.16;
    if l > 0.60 { mat::HERBE } else { mat::HERBE + 1 }
}

fn pave(x: i32, y: i32, bord: f32) -> u8 {
    if bord < 2.0 {
        return mat::PAVE + 2;
    }
    // Des dalles en rangs, décalées une fois sur deux.
    let r = y.div_euclid(7);
    let (px, py) = ((x + (r & 1) * 6).rem_euclid(12), y.rem_euclid(7));
    let n = grain((x + (r & 1) * 6).div_euclid(12), r, 111);
    mat::PAVE + if px == 11 || py == 6 { 2 } else if n > 0.66 || py == 0 { 0 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ile_accueillante() {
        let ile = Ile::new();
        assert!(ile.arbres.len() >= 45, "{} arbres", ile.arbres.len());
        assert!(ile.fleurs.len() >= 40, "{} fleurs", ile.fleurs.len());
        for m in MAISONS {
            assert!(ile.libre(m.x as f32, m.y as f32 + 8.0), "{:?} : porte bouchée", m.maison);
        }
        for e in ESSENCES_UTILES {
            assert!(ile.arbres.iter().filter(|a| a.essence == e).count() >= 3, "trop peu de {e:?}");
        }
        // De l'eau tout autour.
        for k in 0..COTE {
            for (x, y) in [(k, 0), (k, COTE - 1), (0, k), (COTE - 1, k)] {
                assert_eq!(ile.matiere(x, y), mat::MER);
            }
        }
    }

    const ESSENCES_UTILES: [Essence; 5] = [Essence::Pommier, Essence::Poirier, Essence::Pecher, Essence::Cerisier, Essence::Sapin];
}
