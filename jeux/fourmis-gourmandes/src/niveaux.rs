//! Images des niveaux, dessinées par du code en coordonnées normalisées
//! (u, v dans [0, 1]) : la même scène peut être rendue à toute taille.

use crate::logique::Image;

type Rgb = [u8; 3];

struct Toile {
    l: usize,
    h: usize,
    px: Vec<u8>,
    /// Inverse la scène horizontalement (variante des niveaux suivants).
    miroir: bool,
}

impl Toile {
    fn new(l: usize, h: usize, miroir: bool) -> Self {
        Self { l, h, px: vec![0; l * h], miroir }
    }

    /// Rapport largeur / hauteur, pour des cercles bien ronds.
    fn a(&self) -> f64 {
        self.l as f64 / self.h as f64
    }

    fn peindre(&mut self, c: u8, f: impl Fn(f64, f64) -> bool) {
        for y in 0..self.h {
            for x in 0..self.l {
                let mut u = (x as f64 + 0.5) / self.l as f64;
                if self.miroir {
                    u = 1.0 - u;
                }
                let v = (y as f64 + 0.5) / self.h as f64;
                if f(u, v) {
                    self.px[y * self.l + x] = c;
                }
            }
        }
    }

    /// Peint selon la position entière du pixel (motifs, rayures).
    fn peindre_xy(&mut self, c: u8, f: impl Fn(usize, usize, f64, f64) -> bool) {
        for y in 0..self.h {
            for x in 0..self.l {
                let mut u = (x as f64 + 0.5) / self.l as f64;
                if self.miroir {
                    u = 1.0 - u;
                }
                let v = (y as f64 + 0.5) / self.h as f64;
                if f(x, y, u, v) {
                    self.px[y * self.l + x] = c;
                }
            }
        }
    }

    fn rect(&mut self, u0: f64, v0: f64, u1: f64, v1: f64, c: u8) {
        self.peindre(c, |u, v| u >= u0 && u <= u1 && v >= v0 && v <= v1);
    }

    /// Disque de rayon `r` exprimé en hauteurs d'image.
    fn disque(&mut self, cx: f64, cy: f64, r: f64, c: u8) {
        let a = self.a();
        self.peindre(c, |u, v| ((u - cx) * a).powi(2) + (v - cy).powi(2) <= r * r);
    }

    fn ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, c: u8) {
        self.peindre(c, |u, v| ((u - cx) / rx).powi(2) + ((v - cy) / ry).powi(2) <= 1.0);
    }

    /// Trait épais de (u0, v0) à (u1, v1), épaisseur en hauteurs d'image.
    fn ligne(&mut self, u0: f64, v0: f64, u1: f64, v1: f64, ep: f64, c: u8) {
        let a = self.a();
        self.peindre(c, move |u, v| {
            let (px, py) = ((u - u0) * a, v - v0);
            let (dx, dy) = ((u1 - u0) * a, v1 - v0);
            let t = ((px * dx + py * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            let (ex, ey) = (px - t * dx, py - t * dy);
            (ex * ex + ey * ey).sqrt() <= ep / 2.0
        });
    }

    fn poly(&mut self, pts: &[(f64, f64)], c: u8) {
        let pts = pts.to_vec();
        self.peindre(c, move |u, v| dans_poly(&pts, u, v));
    }

    /// Un seul pixel, au point (u, v).
    fn point(&mut self, u: f64, v: f64, c: u8) {
        let u = if self.miroir { 1.0 - u } else { u };
        let x = ((u * self.l as f64) as usize).min(self.l - 1);
        let y = ((v * self.h as f64) as usize).min(self.h - 1);
        self.px[y * self.l + x] = c;
    }
}

fn dans_poly(pts: &[(f64, f64)], u: f64, v: f64) -> bool {
    let mut dedans = false;
    let mut j = pts.len() - 1;
    for i in 0..pts.len() {
        let (xi, yi) = pts[i];
        let (xj, yj) = pts[j];
        if (yi > v) != (yj > v) && u < (xj - xi) * (v - yi) / (yj - yi) + xi {
            dedans = !dedans;
        }
        j = i;
    }
    dedans
}

const NB_SCENES: u32 = 30;
const LARGEURS: [usize; NB_SCENES as usize] = [
    16, 18, 20, 20, 22, 24, 22, 26, 24, 26, 28, 28, // scènes 1 à 12
    24, 26, 26, 26, 28, 28, 28, 28, 30, 30, 30, 30, 30, 32, 32, 32, 32, 32, // scènes 13 à 30
];

/// Image du niveau `numero` (≥ 1). Après les 30 scènes, elles reviennent
/// plus grandes et en miroir.
pub fn image(numero: u32) -> Image {
    let k = (numero - 1) % NB_SCENES;
    let tour = (numero - 1) / NB_SCENES;
    let l = if tour == 0 { LARGEURS[k as usize] } else { (32 + 2 * tour as usize).min(40) };
    let h = ((l as f64) * 0.75).round() as usize;
    let mut t = Toile::new(l, h, tour % 2 == 1);
    let (nom, palette) = scene(k, &mut t);
    Image { l, h, pixels: t.px, palette, nom }
}

fn scene(k: u32, t: &mut Toile) -> (&'static str, Vec<Rgb>) {
    let a = t.a();
    match k {
        0 => {
            // Tranche de pastèque.
            let pal = vec![[255, 236, 200], [38, 128, 62], [150, 214, 108], [232, 58, 72], [52, 34, 40], [110, 180, 230]];
            t.rect(0.0, 0.84, 1.0, 1.0, 5);
            let (cx, cy, r) = (0.5, 0.2, 0.64);
            let d = move |u: f64, v: f64| (((u - cx) * a).powi(2) + (v - cy).powi(2)).sqrt();
            t.peindre(1, |u, v| v > cy && d(u, v) < r);
            t.peindre(2, |u, v| v > cy && d(u, v) < r - 0.12);
            t.peindre(3, |u, v| v > cy && d(u, v) < r - 0.21);
            for (u, v) in [(0.36, 0.42), (0.5, 0.5), (0.64, 0.42), (0.43, 0.64), (0.57, 0.64), (0.5, 0.33)] {
                t.point(u, v, 4);
            }
            ("Pastèque", pal)
        }
        1 => {
            // Champignon dans l'herbe.
            let pal = vec![[132, 202, 240], [88, 178, 78], [246, 226, 190], [218, 48, 52], [255, 255, 255], [128, 84, 52]];
            t.ellipse(0.2, 0.18, 0.12, 0.07, 4);
            t.rect(0.0, 0.8, 1.0, 1.0, 1);
            t.rect(0.0, 0.92, 1.0, 1.0, 5);
            t.rect(0.42, 0.45, 0.58, 0.88, 2);
            t.peindre(3, |u, v| v < 0.5 && ((u - 0.5) / 0.34).powi(2) + ((v - 0.5) / 0.38).powi(2) <= 1.0);
            for (u, v) in [(0.36, 0.38), (0.5, 0.24), (0.64, 0.38), (0.42, 0.44), (0.58, 0.44)] {
                t.point(u, v, 4);
            }
            t.peindre_xy(1, |x, _, _, v| v > 0.78 && v < 0.84 && x % 3 == 1);
            ("Champignon", pal)
        }
        2 => {
            // Cupcake à la cerise.
            let pal = vec![[255, 150, 190], [62, 172, 192], [30, 116, 148], [255, 250, 238], [222, 30, 60], [255, 212, 40], [196, 170, 240], [168, 108, 66]];
            t.rect(0.0, 0.5, 1.0, 1.0, 6);
            t.rect(0.0, 0.88, 1.0, 1.0, 7);
            let caissette = [(0.3, 0.56), (0.7, 0.56), (0.63, 0.9), (0.37, 0.9)];
            t.poly(&caissette, 1);
            t.peindre_xy(2, |x, _, u, v| dans_poly(&caissette, u, v) && x % 2 == 0);
            t.ellipse(0.5, 0.54, 0.25, 0.11, 3);
            t.ellipse(0.5, 0.42, 0.2, 0.11, 3);
            t.ellipse(0.5, 0.31, 0.13, 0.09, 3);
            t.disque(0.5, 0.17, 0.08, 4);
            for (u, v) in [(0.4, 0.5), (0.58, 0.45), (0.47, 0.38), (0.62, 0.55), (0.36, 0.56)] {
                t.point(u, v, 5);
            }
            ("Cupcake", pal)
        }
        3 => {
            // Coucher de soleil sur la mer.
            let pal = vec![[112, 72, 162], [240, 112, 152], [255, 130, 50], [255, 222, 84], [28, 68, 138]];
            t.rect(0.0, 0.2, 1.0, 1.0, 1);
            t.rect(0.0, 0.38, 1.0, 1.0, 2);
            t.peindre(3, |u, v| ((u - 0.5) * a).powi(2) + (v - 0.6).powi(2) <= 0.25f64.powi(2));
            t.rect(0.0, 0.6, 1.0, 1.0, 4);
            t.peindre_xy(3, |_, y, u, v| v > 0.6 && y % 2 == 0 && (u - 0.5).abs() < 0.16 - (v - 0.6) * 0.25);
            ("Coucher de soleil", pal)
        }
        4 => {
            // Poisson et algues.
            let pal = vec![[96, 184, 236], [240, 210, 140], [60, 160, 90], [255, 138, 36], [255, 255, 255], [30, 30, 40], [40, 112, 186]];
            t.rect(0.0, 0.5, 1.0, 1.0, 6);
            t.rect(0.0, 0.86, 1.0, 1.0, 1);
            t.peindre(2, |u, v| v > 0.45 && (u - 0.1 - 0.025 * (v * 18.0).sin()).abs() < 0.035);
            t.peindre(2, |u, v| v > 0.6 && (u - 0.88 - 0.025 * (v * 18.0).cos()).abs() < 0.035);
            t.poly(&[(0.68, 0.48), (0.86, 0.28), (0.86, 0.68)], 3);
            t.ellipse(0.46, 0.48, 0.26, 0.21, 3);
            t.peindre(4, |u, v| (u - 0.42).abs() < 0.03 && ((u - 0.46) / 0.26).powi(2) + ((v - 0.48) / 0.21).powi(2) <= 1.0);
            t.point(0.3, 0.42, 5);
            for (u, v) in [(0.2, 0.2), (0.24, 0.1), (0.62, 0.14)] {
                t.point(u, v, 4);
            }
            ("Poisson", pal)
        }
        5 => {
            // Petite maison au soleil.
            let pal = vec![[150, 210, 245], [255, 214, 60], [90, 180, 80], [250, 222, 152], [188, 58, 48], [118, 74, 40], [58, 118, 198], [196, 156, 110]];
            t.disque(0.86, 0.16, 0.11, 1);
            t.rect(0.0, 0.8, 1.0, 1.0, 2);
            t.rect(0.0, 0.92, 1.0, 1.0, 7);
            t.rect(0.25, 0.46, 0.75, 0.86, 3);
            t.poly(&[(0.18, 0.48), (0.82, 0.48), (0.5, 0.16)], 4);
            t.rect(0.44, 0.6, 0.56, 0.86, 5);
            t.rect(0.3, 0.56, 0.39, 0.68, 6);
            t.rect(0.61, 0.56, 0.7, 0.68, 6);
            ("Maison", pal)
        }
        6 => {
            // Glace trois boules.
            let pal = vec![[255, 226, 122], [222, 162, 92], [166, 106, 58], [250, 150, 192], [142, 226, 192], [92, 50, 30], [250, 250, 250], [176, 150, 230]];
            t.rect(0.0, 0.0, 1.0, 0.34, 6);
            t.rect(0.0, 0.68, 1.0, 1.0, 7);
            let cornet = [(0.37, 0.56), (0.63, 0.56), (0.5, 0.97)];
            t.poly(&cornet, 1);
            t.peindre_xy(2, |x, y, u, v| dans_poly(&cornet, u, v) && (x + y) % 3 == 0);
            t.disque(0.5, 0.5, 0.15, 3);
            t.disque(0.5, 0.32, 0.14, 4);
            t.disque(0.5, 0.15, 0.1, 5);
            ("Glace", pal)
        }
        7 => {
            // Montgolfière dans les nuages.
            let pal = vec![[120, 190, 250], [255, 255, 255], [228, 54, 64], [255, 208, 52], [132, 84, 46], [70, 140, 230], [190, 228, 255], [96, 172, 82]];
            t.rect(0.0, 0.0, 1.0, 0.3, 5);
            t.rect(0.0, 0.62, 1.0, 1.0, 6);
            t.peindre(7, |u, v| v > 0.86 + 0.05 * (u * 9.0).sin());
            t.ellipse(0.15, 0.72, 0.13, 0.07, 1);
            t.ellipse(0.85, 0.3, 0.12, 0.06, 1);
            t.ellipse(0.8, 0.74, 0.16, 0.06, 1);
            let ballon = move |u: f64, v: f64| {
                ((u - 0.5) * a).powi(2) + (v - 0.34).powi(2) <= 0.28f64.powi(2)
                    || dans_poly(&[(0.33, 0.45), (0.67, 0.45), (0.56, 0.68), (0.44, 0.68)], u, v)
            };
            t.peindre(2, ballon);
            t.peindre(3, move |u, v| ballon(u, v) && (((u - 0.5) / 0.07).round() as i32).rem_euclid(2) == 1);
            t.peindre(4, |u, v| (u - 0.5).abs() < 0.035 && v > 0.68 && v < 0.74);
            t.rect(0.44, 0.76, 0.56, 0.86, 4);
            ("Montgolfière", pal)
        }
        8 => {
            // Fraise.
            let pal = vec![[192, 230, 250], [220, 38, 56], [255, 220, 90], [30, 110, 50], [130, 200, 90], [255, 246, 214]];
            t.rect(0.0, 0.55, 1.0, 1.0, 5);
            t.rect(0.0, 0.86, 1.0, 1.0, 4);
            let corps = move |u: f64, v: f64| {
                ((u - 0.5) * a).powi(2) + (v - 0.4).powi(2) <= 0.22f64.powi(2)
                    || dans_poly(&[(0.33, 0.42), (0.67, 0.42), (0.6, 0.72), (0.5, 0.92), (0.4, 0.72)], u, v)
            };
            t.peindre(1, corps);
            t.peindre_xy(2, move |x, y, u, v| corps(u, v) && v > 0.28 && (x + 2 * y) % 4 == 0);
            t.poly(&[(0.32, 0.22), (0.5, 0.3), (0.68, 0.22), (0.58, 0.32), (0.5, 0.36), (0.42, 0.32)], 3);
            t.rect(0.48, 0.08, 0.53, 0.26, 3);
            ("Fraise", pal)
        }
        9 => {
            // Fusée dans la nuit.
            let pal = vec![[28, 30, 72], [255, 226, 90], [236, 236, 246], [224, 52, 60], [80, 170, 240], [255, 150, 40], [74, 56, 130], [160, 160, 172]];
            t.rect(0.0, 0.45, 1.0, 1.0, 6);
            t.peindre(7, |u, v| v > 0.9 + 0.03 * (u * 13.0).sin());
            for (u, v) in [(0.1, 0.12), (0.25, 0.4), (0.15, 0.75), (0.8, 0.1), (0.9, 0.45), (0.75, 0.7), (0.35, 0.08), (0.88, 0.6)] {
                t.point(u, v, 1);
            }
            t.poly(&[(0.5, 0.78), (0.42, 0.92), (0.5, 0.88), (0.58, 0.92)], 5);
            t.poly(&[(0.4, 0.58), (0.32, 0.82), (0.42, 0.76)], 3);
            t.poly(&[(0.6, 0.58), (0.68, 0.82), (0.58, 0.76)], 3);
            t.ellipse(0.5, 0.48, 0.1, 0.36, 2);
            t.peindre(3, |u, v| v < 0.27 && ((u - 0.5) / 0.1).powi(2) + ((v - 0.48) / 0.36).powi(2) <= 1.0);
            t.disque(0.5, 0.46, 0.065, 4);
            ("Fusée", pal)
        }
        10 => {
            // Arc-en-ciel.
            let pal = vec![[150, 212, 250], [232, 52, 60], [255, 150, 40], [255, 222, 60], [70, 176, 90], [62, 110, 210], [255, 255, 255]];
            let d = move |u: f64, v: f64| (((u - 0.5) * a).powi(2) + (v - 0.95).powi(2)).sqrt();
            let bandes = [(1u8, 0.82), (2, 0.72), (3, 0.62), (4, 0.52), (5, 0.42)];
            for (c, r) in bandes {
                t.peindre(c, move |u, v| d(u, v) < r);
            }
            t.peindre(0, move |u, v| d(u, v) < 0.32);
            t.ellipse(0.14, 0.9, 0.16, 0.1, 6);
            t.ellipse(0.86, 0.9, 0.16, 0.1, 6);
            ("Arc-en-ciel", pal)
        }
        11 => {
            // Pomme sur la nappe.
            let pal = vec![[255, 214, 170], [230, 110, 120], [206, 36, 48], [255, 255, 255], [110, 70, 40], [70, 170, 70], [170, 215, 245]];
            t.rect(0.0, 0.0, 1.0, 0.6, 6);
            t.peindre_xy(1, |x, y, _, v| v > 0.6 && (x / 2 + y / 2) % 2 == 0);
            t.disque(0.43, 0.58, 0.3, 2);
            t.disque(0.57, 0.58, 0.3, 2);
            t.point(0.36, 0.46, 3);
            t.point(0.38, 0.5, 3);
            t.rect(0.48, 0.12, 0.53, 0.3, 4);
            t.ellipse(0.6, 0.2, 0.08, 0.06, 5);
            ("Pomme", pal)
        }
        12 => {
            // Chat.
            let pal = vec![[170, 215, 245], [150, 100, 60], [240, 150, 50], [250, 170, 190], [70, 180, 80], [255, 255, 255]];
            t.rect(0.0, 0.86, 1.0, 1.0, 1);
            t.poly(&[(0.27, 0.42), (0.31, 0.1), (0.46, 0.3)], 2);
            t.poly(&[(0.73, 0.42), (0.69, 0.1), (0.54, 0.3)], 2);
            t.poly(&[(0.31, 0.34), (0.32, 0.2), (0.4, 0.3)], 3);
            t.poly(&[(0.69, 0.34), (0.68, 0.2), (0.6, 0.3)], 3);
            t.disque(0.5, 0.56, 0.3, 2);
            t.ellipse(0.5, 0.7, 0.12, 0.1, 5);
            t.disque(0.4, 0.5, 0.05, 4);
            t.disque(0.6, 0.5, 0.05, 4);
            t.point(0.5, 0.63, 3);
            ("Chat", pal)
        }
        13 => {
            // Sapin sous la neige.
            let pal = vec![[120, 180, 235], [250, 250, 255], [120, 75, 40], [40, 140, 70], [230, 40, 50], [255, 210, 0]];
            for (u, v) in [(0.1, 0.15), (0.2, 0.45), (0.85, 0.2), (0.9, 0.55), (0.12, 0.7)] {
                t.point(u, v, 1);
            }
            t.rect(0.0, 0.84, 1.0, 1.0, 1);
            t.rect(0.45, 0.72, 0.55, 0.9, 2);
            t.poly(&[(0.22, 0.76), (0.78, 0.76), (0.5, 0.42)], 3);
            t.poly(&[(0.28, 0.56), (0.72, 0.56), (0.5, 0.24)], 3);
            t.poly(&[(0.34, 0.38), (0.66, 0.38), (0.5, 0.12)], 3);
            for (u, v) in [(0.4, 0.68), (0.6, 0.66), (0.46, 0.5), (0.56, 0.32), (0.34, 0.72)] {
                t.point(u, v, 4);
            }
            t.poly(&[(0.5, 0.03), (0.54, 0.1), (0.5, 0.16), (0.46, 0.1)], 5);
            ("Sapin", pal)
        }
        14 => {
            // Tortue sur la plage.
            let pal = vec![[240, 215, 150], [70, 170, 210], [50, 120, 60], [140, 200, 90], [196, 150, 96], [30, 30, 40]];
            t.peindre(1, |u, v| v < 0.36 + 0.03 * (u * 12.0).sin());
            t.ellipse(0.27, 0.74, 0.06, 0.07, 4);
            t.ellipse(0.66, 0.74, 0.06, 0.07, 4);
            t.ellipse(0.84, 0.56, 0.09, 0.08, 4);
            t.poly(&[(0.2, 0.58), (0.12, 0.62), (0.22, 0.64)], 4);
            t.ellipse(0.47, 0.57, 0.28, 0.2, 2);
            t.peindre_xy(3, |x, y, u, v| ((u - 0.47) / 0.24).powi(2) + ((v - 0.57) / 0.16).powi(2) <= 1.0 && (x / 3 + y / 3) % 2 == 0);
            t.point(0.87, 0.53, 5);
            ("Tortue", pal)
        }
        15 => {
            // Voilier.
            let pal = vec![[150, 205, 250], [255, 214, 60], [40, 110, 190], [20, 60, 120], [140, 80, 40], [255, 255, 255], [220, 50, 60]];
            t.disque(0.14, 0.16, 0.09, 1);
            t.rect(0.0, 0.66, 1.0, 1.0, 2);
            t.peindre(3, |u, v| v > 0.84 + 0.03 * (u * 15.0).sin());
            t.rect(0.48, 0.12, 0.52, 0.64, 4);
            t.poly(&[(0.22, 0.6), (0.78, 0.6), (0.68, 0.76), (0.32, 0.76)], 4);
            t.poly(&[(0.54, 0.16), (0.54, 0.56), (0.76, 0.56)], 5);
            t.poly(&[(0.46, 0.2), (0.46, 0.56), (0.28, 0.56)], 6);
            ("Voilier", pal)
        }
        16 => {
            // Cerises.
            let pal = vec![[255, 225, 150], [100, 170, 220], [180, 20, 40], [255, 255, 255], [60, 110, 40], [110, 190, 70]];
            t.rect(0.0, 0.86, 1.0, 1.0, 1);
            t.ligne(0.38, 0.55, 0.52, 0.16, 0.07, 4);
            t.ligne(0.62, 0.5, 0.52, 0.16, 0.07, 4);
            t.ellipse(0.62, 0.16, 0.1, 0.06, 5);
            t.disque(0.36, 0.66, 0.17, 2);
            t.disque(0.63, 0.62, 0.17, 2);
            t.point(0.3, 0.6, 3);
            t.point(0.57, 0.56, 3);
            ("Cerises", pal)
        }
        17 => {
            // Château fort.
            let pal = vec![[140, 200, 250], [80, 160, 70], [160, 160, 176], [110, 70, 40], [220, 40, 50], [60, 60, 90]];
            t.rect(0.0, 0.86, 1.0, 1.0, 1);
            t.rect(0.22, 0.44, 0.78, 0.88, 2);
            t.rect(0.1, 0.28, 0.3, 0.88, 2);
            t.rect(0.7, 0.28, 0.9, 0.88, 2);
            t.peindre_xy(0, |x, _, u, v| v > 0.4 && v < 0.46 && u > 0.3 && u < 0.7 && x % 2 == 0);
            t.peindre_xy(0, |x, _, u, v| v > 0.24 && v < 0.31 && (u < 0.3 || u > 0.7) && x % 2 == 1);
            t.rect(0.42, 0.68, 0.58, 0.88, 3);
            t.disque(0.5, 0.68, 0.08, 3);
            t.rect(0.17, 0.42, 0.23, 0.52, 5);
            t.rect(0.77, 0.42, 0.83, 0.52, 5);
            t.ligne(0.2, 0.05, 0.2, 0.26, 0.05, 3);
            t.poly(&[(0.21, 0.05), (0.32, 0.1), (0.21, 0.15)], 4);
            t.ligne(0.8, 0.05, 0.8, 0.26, 0.05, 3);
            t.poly(&[(0.81, 0.05), (0.92, 0.1), (0.81, 0.15)], 4);
            ("Château", pal)
        }
        18 => {
            // Escargot.
            let pal = vec![[180, 225, 250], [110, 180, 70], [100, 70, 45], [210, 130, 60], [170, 60, 30], [240, 220, 120], [30, 30, 40]];
            t.rect(0.0, 0.82, 1.0, 1.0, 1);
            t.rect(0.0, 0.93, 1.0, 1.0, 2);
            t.ellipse(0.55, 0.78, 0.32, 0.06, 5);
            t.disque(0.84, 0.7, 0.07, 5);
            t.ligne(0.84, 0.66, 0.8, 0.5, 0.04, 5);
            t.ligne(0.86, 0.66, 0.92, 0.5, 0.04, 5);
            t.point(0.8, 0.5, 6);
            t.point(0.92, 0.5, 6);
            t.disque(0.45, 0.55, 0.24, 3);
            let a = t.a();
            t.peindre(4, move |u, v| {
                let (dx, dy) = ((u - 0.45) * a, v - 0.55);
                let d = (dx * dx + dy * dy).sqrt();
                let ang = dy.atan2(dx) / (2.0 * std::f64::consts::PI) + 0.5;
                d < 0.23 && ((d / 0.07 + ang).fract() < 0.3)
            });
            ("Escargot", pal)
        }
        19 => {
            // Hibou sous la lune.
            let pal = vec![[30, 50, 110], [240, 240, 250], [110, 70, 40], [170, 120, 80], [230, 200, 150], [255, 210, 40], [20, 20, 25], [230, 110, 40]];
            t.disque(0.84, 0.18, 0.11, 1);
            t.rect(0.0, 0.8, 1.0, 0.87, 2);
            t.poly(&[(0.32, 0.24), (0.38, 0.12), (0.42, 0.26)], 3);
            t.poly(&[(0.68, 0.24), (0.62, 0.12), (0.58, 0.26)], 3);
            t.ellipse(0.5, 0.52, 0.2, 0.3, 3);
            t.ellipse(0.5, 0.62, 0.12, 0.18, 4);
            t.disque(0.42, 0.38, 0.08, 5);
            t.disque(0.58, 0.38, 0.08, 5);
            t.point(0.42, 0.38, 6);
            t.point(0.58, 0.38, 6);
            t.poly(&[(0.44, 0.45), (0.56, 0.45), (0.5, 0.57)], 7);
            ("Hibou", pal)
        }
        20 => {
            // Papillon dans le pré.
            let pal = vec![[170, 220, 250], [90, 170, 70], [150, 80, 200], [240, 110, 170], [255, 220, 60], [50, 40, 50]];
            t.peindre(1, |u, v| v > 0.8 + 0.03 * (u * 20.0).sin());
            for (u, v) in [(0.1, 0.9), (0.3, 0.95), (0.7, 0.92), (0.88, 0.88)] {
                t.point(u, v, 4);
            }
            t.ellipse(0.35, 0.36, 0.15, 0.18, 2);
            t.ellipse(0.65, 0.36, 0.15, 0.18, 2);
            t.ellipse(0.39, 0.6, 0.1, 0.13, 3);
            t.ellipse(0.61, 0.6, 0.1, 0.13, 3);
            for (u, v) in [(0.32, 0.32), (0.68, 0.32), (0.38, 0.62), (0.62, 0.62)] {
                t.point(u, v, 4);
            }
            t.rect(0.48, 0.28, 0.52, 0.72, 5);
            t.ligne(0.49, 0.28, 0.42, 0.12, 0.04, 5);
            t.ligne(0.51, 0.28, 0.58, 0.12, 0.04, 5);
            ("Papillon", pal)
        }
        21 => {
            // Phare.
            let pal = vec![[130, 190, 240], [30, 90, 170], [120, 120, 130], [250, 250, 250], [210, 40, 50], [255, 220, 60]];
            t.poly(&[(0.5, 0.17), (0.05, 0.05), (0.05, 0.25)], 5);
            t.rect(0.0, 0.74, 1.0, 1.0, 1);
            t.ellipse(0.5, 0.84, 0.26, 0.1, 2);
            let tour = [(0.4, 0.82), (0.6, 0.82), (0.56, 0.24), (0.44, 0.24)];
            t.poly(&tour, 3);
            t.peindre_xy(4, |_, _, u, v| dans_poly(&tour, u, v) && ((v * 7.0) as i32) % 2 == 0);
            t.rect(0.44, 0.13, 0.56, 0.24, 5);
            t.poly(&[(0.4, 0.14), (0.6, 0.14), (0.5, 0.04)], 4);
            ("Phare", pal)
        }
        22 => {
            // Donut.
            let pal = vec![[80, 190, 190], [230, 200, 160], [210, 150, 80], [250, 120, 170], [255, 255, 255], [255, 230, 60], [60, 90, 220]];
            t.rect(0.0, 0.86, 1.0, 1.0, 1);
            let a = t.a();
            let d = move |u: f64, v: f64| (((u - 0.5) * a).powi(2) + ((v - 0.5) * 1.25).powi(2)).sqrt();
            t.peindre(2, move |u, v| d(u, v) < 0.4 && d(u, v) > 0.12);
            t.peindre(3, move |u, v| d(u, v) < 0.34 + 0.02 * (u * 40.0).sin() && d(u, v) > 0.16);
            t.peindre_xy(4, move |x, y, u, v| d(u, v) < 0.32 && d(u, v) > 0.18 && (x * 7 + y * 3) % 11 == 0);
            t.peindre_xy(5, move |x, y, u, v| d(u, v) < 0.32 && d(u, v) > 0.18 && (x * 5 + y * 9) % 13 == 0);
            t.peindre_xy(6, move |x, y, u, v| d(u, v) < 0.32 && d(u, v) > 0.18 && (x * 3 + y * 11) % 14 == 0);
            ("Donut", pal)
        }
        23 => {
            // Bonhomme de neige.
            let pal = vec![[90, 130, 200], [250, 250, 255], [40, 40, 50], [255, 140, 30], [210, 40, 50]];
            for (u, v) in [(0.1, 0.1), (0.25, 0.3), (0.8, 0.12), (0.9, 0.4), (0.15, 0.55), (0.7, 0.3)] {
                t.point(u, v, 1);
            }
            t.peindre(1, |u, v| v > 0.82 + 0.03 * (u * 8.0).sin());
            t.disque(0.5, 0.68, 0.19, 1);
            t.disque(0.5, 0.39, 0.13, 1);
            t.rect(0.4, 0.2, 0.6, 0.27, 2);
            t.rect(0.44, 0.06, 0.56, 0.24, 2);
            t.rect(0.38, 0.5, 0.62, 0.55, 4);
            t.point(0.45, 0.36, 2);
            t.point(0.55, 0.36, 2);
            t.point(0.5, 0.41, 3);
            t.point(0.5, 0.64, 2);
            t.point(0.5, 0.74, 2);
            ("Bonhomme de neige", pal)
        }
        24 => {
            // Camion.
            let pal = vec![[160, 210, 250], [90, 90, 100], [255, 214, 50], [220, 50, 50], [50, 110, 210], [250, 250, 250], [40, 40, 45]];
            t.rect(0.0, 0.76, 1.0, 1.0, 1);
            t.peindre_xy(2, |x, _, _, v| v > 0.88 && v < 0.93 && (x / 3) % 2 == 0);
            t.rect(0.12, 0.36, 0.6, 0.72, 3);
            t.rect(0.6, 0.48, 0.84, 0.72, 4);
            t.rect(0.66, 0.52, 0.79, 0.61, 5);
            t.disque(0.28, 0.74, 0.08, 6);
            t.disque(0.72, 0.74, 0.08, 6);
            ("Camion", pal)
        }
        25 => {
            // Pingouin sur la banquise.
            let pal = vec![[150, 200, 240], [60, 140, 200], [250, 250, 255], [35, 35, 45], [255, 150, 30]];
            t.rect(0.0, 0.62, 1.0, 1.0, 1);
            t.peindre(2, |u, v| v > 0.8 && (u - 0.5).abs() < 0.42);
            t.ellipse(0.5, 0.52, 0.17, 0.32, 3);
            t.ellipse(0.5, 0.6, 0.1, 0.22, 2);
            t.point(0.46, 0.3, 2);
            t.point(0.54, 0.3, 2);
            t.poly(&[(0.46, 0.36), (0.54, 0.36), (0.5, 0.42)], 4);
            t.ellipse(0.43, 0.84, 0.05, 0.03, 4);
            t.ellipse(0.57, 0.84, 0.05, 0.03, 4);
            ("Pingouin", pal)
        }
        26 => {
            // Fleur en pot.
            let pal = vec![[255, 232, 200], [120, 170, 220], [200, 100, 60], [60, 150, 60], [255, 210, 50], [120, 70, 30]];
            t.rect(0.0, 0.88, 1.0, 1.0, 1);
            t.ligne(0.5, 0.35, 0.5, 0.7, 0.05, 3);
            t.ellipse(0.42, 0.58, 0.07, 0.04, 3);
            t.ellipse(0.58, 0.52, 0.07, 0.04, 3);
            t.poly(&[(0.34, 0.68), (0.66, 0.68), (0.6, 0.9), (0.4, 0.9)], 2);
            for k in 0..6 {
                let ang = k as f64 * std::f64::consts::PI / 3.0;
                t.disque(0.5 + ang.cos() * 0.09, 0.3 + ang.sin() * 0.12, 0.08, 4);
            }
            t.disque(0.5, 0.3, 0.07, 5);
            ("Fleur", pal)
        }
        27 => {
            // Planète à anneaux.
            let pal = vec![[20, 20, 50], [255, 255, 255], [180, 200, 230], [230, 180, 110], [190, 120, 60], [150, 150, 160]];
            for (u, v) in [(0.08, 0.1), (0.3, 0.08), (0.9, 0.2), (0.12, 0.8), (0.85, 0.85), (0.6, 0.06), (0.05, 0.45)] {
                t.point(u, v, 1);
            }
            t.disque(0.86, 0.6, 0.06, 5);
            let anneau = |u: f64, v: f64| {
                let e = ((u - 0.5) / 0.44).powi(2) + ((v - 0.52) / 0.12).powi(2);
                e <= 1.0 && e >= 0.45
            };
            t.peindre(2, anneau);
            t.disque(0.5, 0.52, 0.26, 3);
            t.peindre_xy(4, |_, _, u, v| ((u - 0.5) * 1.33).powi(2) + (v - 0.52).powi(2) <= 0.26f64.powi(2) && (((v - 0.26) * 12.0) as i32) % 2 == 1);
            t.peindre(2, move |u, v| anneau(u, v) && v > 0.52);
            ("Planète", pal)
        }
        28 => {
            // Gâteau d'anniversaire.
            let pal = vec![[170, 130, 220], [100, 170, 220], [240, 200, 140], [255, 255, 255], [250, 120, 160], [60, 90, 210], [255, 210, 40]];
            t.rect(0.0, 0.86, 1.0, 1.0, 1);
            t.rect(0.2, 0.5, 0.8, 0.86, 2);
            t.rect(0.2, 0.62, 0.8, 0.66, 3);
            t.rect(0.2, 0.74, 0.8, 0.78, 3);
            t.peindre(4, |u, v| u > 0.19 && u < 0.81 && v > 0.44 && v < 0.52 + 0.03 * ((u * 30.0).sin()).max(0.0));
            for u in [0.3, 0.42, 0.58, 0.7] {
                t.rect(u - 0.02, 0.28, u + 0.02, 0.44, 5);
                t.ellipse(u, 0.22, 0.025, 0.05, 6);
            }
            ("Gâteau", pal)
        }
        _ => {
            // Volcan.
            let pal = vec![[120, 170, 230], [170, 170, 180], [120, 80, 50], [80, 150, 60], [255, 90, 30], [255, 210, 50]];
            t.ellipse(0.5, 0.14, 0.14, 0.08, 1);
            t.ellipse(0.62, 0.06, 0.12, 0.06, 1);
            t.poly(&[(0.05, 0.9), (0.95, 0.9), (0.6, 0.28), (0.4, 0.28)], 2);
            t.peindre(3, |u, v| v > 0.88 + 0.03 * (u * 10.0).sin());
            t.peindre(4, |u, v| v > 0.27 && v < 0.75 && (u - 0.5 - 0.04 * (v * 14.0).sin()).abs() < 0.04 + 0.05 * (v - 0.27));
            t.rect(0.42, 0.24, 0.58, 0.3, 5);
            ("Volcan", pal)
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn couleurs_bien_distinctes() {
        let mut erreurs = Vec::new();
        for n in 1..=30 {
            let img = super::image(n);
            for (i, a) in img.palette.iter().enumerate() {
                for b in &img.palette[i + 1..] {
                    let d: f64 = (0..3).map(|k| (a[k] as f64 - b[k] as f64).powi(2)).sum::<f64>().sqrt();
                    if d < 70.0 {
                        erreurs.push(format!("{} : {a:?} et {b:?} trop proches ({d:.0})", img.nom));
                    }
                }
            }
        }
        assert!(erreurs.is_empty(), "{}", erreurs.join("\n"));
    }

    #[test]
    fn chaque_couleur_de_la_palette_est_utilisee() {
        for n in 1..=60 {
            let img = super::image(n);
            for c in 0..img.palette.len() as u8 {
                assert!(img.pixels.contains(&c), "niveau {n} ({}) : couleur {c} absente", img.nom);
            }
        }
    }
}
