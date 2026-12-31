//! La planche à dessin : de petites images, pixel par pixel, sans jamais rien lisser.
//!
//! Une couleur est `0xAARRGGBB`. L'octet du haut dit de quelle matière est le pixel : vide, ordinaire,
//! ou lumineux (la nuit ne l'assombrit pas).

use crate::maths::{grain, trame};

pub type Couleur = u32;

pub const VIDE: Couleur = 0;
const PLEIN: u32 = 0xFF00_0000;
/// Vitre : claire le jour, allumée la nuit.
const VITRE: u32 = 0xFE00_0000;
/// Flamme, lampe, luciole : brille toujours.
const LUEUR: u32 = 0xFD00_0000;

/// Le trait de tous les dessins : un prune doux, jamais noir.
pub const ENCRE: Couleur = 0x5A4655;

pub const fn plein(c: Couleur) -> Couleur {
    PLEIN | (c & 0xFF_FFFF)
}
pub const fn vitre(c: Couleur) -> Couleur {
    VITRE | (c & 0xFF_FFFF)
}
pub const fn lueur(c: Couleur) -> Couleur {
    LUEUR | (c & 0xFF_FFFF)
}
pub const fn est_vitre(c: Couleur) -> bool {
    c >> 24 == 0xFE
}
pub const fn est_lueur(c: Couleur) -> bool {
    c >> 24 == 0xFD
}

/// Une couleur sans matière précisée est ordinaire.
fn matiere(c: Couleur) -> Couleur {
    if c >> 24 == 0 { plein(c) } else { c }
}

pub fn mele(a: Couleur, b: Couleur, t: f32) -> Couleur {
    let v = |d: u32| {
        let (x, y) = ((a >> d & 255) as f32, (b >> d & 255) as f32);
        ((x + (y - x) * t).round() as u32) << d
    };
    (a & 0xFF00_0000) | v(16) | v(8) | v(0)
}

/// Trois tons d'une même couleur : clair, base, ombre. L'ombre tire vers le violet, jamais vers le gris.
pub fn tons(c: Couleur) -> [Couleur; 3] {
    [mele(c, 0xFFFBEA, 0.38), c, mele(c, 0x7A5A8C, 0.26)]
}

/// Ton d'un volume rond à la place (u, v), de -1 à 1 : un reflet en haut à gauche, une ombre en croissant
/// en bas à droite.
pub fn ton(u: f32, v: f32) -> usize {
    if (u + 0.36).hypot((v + 0.46) * 1.15) < 0.40 {
        0
    } else if (u + 0.20).hypot(v + 0.30) > 1.03 {
        2
    } else {
        1
    }
}

#[derive(Clone, Debug, Default)]
pub struct Image {
    pub w: i32,
    pub h: i32,
    pub px: Vec<Couleur>,
}

impl Image {
    pub fn new(w: i32, h: i32) -> Image {
        Image { w, h, px: vec![VIDE; (w * h) as usize] }
    }

    pub fn lire(&self, x: i32, y: i32) -> Couleur {
        if x >= 0 && y >= 0 && x < self.w && y < self.h { self.px[(y * self.w + x) as usize] } else { VIDE }
    }

    pub fn point(&mut self, x: i32, y: i32, c: Couleur) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = matiere(c);
        }
    }

    pub fn gomme(&mut self, x: i32, y: i32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = VIDE;
        }
    }

    /// Pose `c` seulement là où il y a déjà quelque chose.
    pub fn sur(&mut self, x: i32, y: i32, c: Couleur) {
        if self.lire(x, y) != VIDE {
            self.point(x, y, c);
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Couleur) {
        for j in y..y + h {
            for i in x..x + w {
                self.point(i, j, c);
            }
        }
    }

    /// Rectangle aux coins rognés d'un pixel.
    pub fn galet(&mut self, x: i32, y: i32, w: i32, h: i32, c: Couleur) {
        for j in 0..h {
            for i in 0..w {
                if !((i == 0 || i == w - 1) && (j == 0 || j == h - 1)) {
                    self.point(x + i, y + j, c);
                }
            }
        }
    }

    pub fn ligne(&mut self, a: (i32, i32), b: (i32, i32), c: Couleur) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = dx.abs().max(dy.abs()).max(1);
        for i in 0..=n {
            let k = i as f32 / n as f32;
            self.point(a.0 + (dx as f32 * k).round() as i32, a.1 + (dy as f32 * k).round() as i32, c);
        }
    }

    /// Ellipse pleine ; le centre peut tomber entre deux pixels.
    pub fn ovale(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Couleur) {
        self.forme(cx, cy, rx, ry, 2.0, |_, _, _, _| Some(c));
    }

    /// Ellipse en volume : clair en haut à gauche, ombre en bas à droite.
    pub fn boule(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, t: [Couleur; 3]) {
        self.boule_carree(cx, cy, rx, ry, 2.0, t);
    }

    /// Comme `boule`, en plus carré quand `n` dépasse 2.
    pub fn boule_carree(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, n: f32, t: [Couleur; 3]) {
        self.forme(cx, cy, rx, ry, n, |u, v, _, _| Some(t[ton(u, v)]));
    }

    /// Parcourt une ellipse (exposant `n`) : `f` reçoit la place dans l'ellipse (-1 à 1) et le pixel.
    pub fn forme(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, n: f32, f: impl Fn(f32, f32, i32, i32) -> Option<Couleur>) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let (u, v) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                if u.abs().powf(n) + v.abs().powf(n) <= 1.0 {
                    if let Some(c) = f(u, v, x, y) {
                        self.point(x, y, c);
                    }
                }
            }
        }
    }

    /// Dessin en lettres : une lettre par pixel, « . » pour le vide.
    pub fn lettres(&mut self, x: i32, y: i32, art: &str, encre: impl Fn(char) -> Couleur) {
        for (j, l) in art.trim_matches('\n').lines().enumerate() {
            for (i, c) in l.trim().chars().enumerate() {
                if c != '.' {
                    self.point(x + i as i32, y + j as i32, encre(c));
                }
            }
        }
    }

    pub fn depuis(art: &str, encre: impl Fn(char) -> Couleur) -> Image {
        let art = art.trim_matches('\n');
        let w = art.lines().map(|l| l.trim().chars().count()).max().unwrap_or(0) as i32;
        let mut i = Image::new(w, art.lines().count() as i32);
        i.lettres(0, 0, art, encre);
        i
    }

    /// Entoure le dessin d'un trait d'un pixel, à l'extérieur.
    pub fn contour(&mut self, c: Couleur) {
        self.cerner(|_| c);
    }

    /// Le même trait, teinté par la couleur qu'il borde : plus doux.
    pub fn contour_doux(&mut self) {
        self.cerner(|v| mele(plein(v), ENCRE, 0.74));
    }

    fn cerner(&mut self, f: impl Fn(Couleur) -> Couleur) {
        let avant = self.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                if avant.lire(x, y) == VIDE {
                    let voisin = [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().map(|(a, b)| avant.lire(x + a, y + b)).find(|c| *c != VIDE);
                    if let Some(v) = voisin {
                        self.point(x, y, f(v));
                    }
                }
            }
        }
    }

    pub fn coller(&mut self, i: &Image, x: i32, y: i32) {
        for j in 0..i.h {
            for k in 0..i.w {
                let c = i.px[(j * i.w + k) as usize];
                if c != VIDE {
                    self.point(x + k, y + j, c);
                }
            }
        }
    }

    pub fn miroir(&self) -> Image {
        let mut i = Image::new(self.w, self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                i.px[(y * self.w + x) as usize] = self.px[(y * self.w + self.w - 1 - x) as usize];
            }
        }
        i
    }

    /// Ne garde que la partie dessinée ; renvoie aussi son coin.
    pub fn rogner(&self) -> (Image, i32, i32) {
        let (mut x0, mut y0, mut x1, mut y1) = (self.w, self.h, -1, -1);
        for y in 0..self.h {
            for x in 0..self.w {
                if self.lire(x, y) != VIDE {
                    (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
                }
            }
        }
        if x1 < 0 {
            return (Image::new(1, 1), 0, 0);
        }
        (self.couper(x0, y0, x1 - x0 + 1, y1 - y0 + 1), x0, y0)
    }

    pub fn couper(&self, x: i32, y: i32, w: i32, h: i32) -> Image {
        let mut i = Image::new(w, h);
        for b in 0..h {
            for a in 0..w {
                i.px[(b * w + a) as usize] = self.lire(x + a, y + b);
            }
        }
        i
    }

    /// Repeint chaque pixel dessiné.
    pub fn teindre(&mut self, f: impl Fn(Couleur, i32, i32) -> Couleur) {
        for y in 0..self.h {
            for x in 0..self.w {
                let c = self.lire(x, y);
                if c != VIDE {
                    self.point(x, y, f(c, x, y));
                }
            }
        }
    }

    /// Ombre chinoise : ce qu'on n'a pas encore rencontré.
    pub fn silhouette(&self) -> Image {
        let mut i = self.clone();
        i.teindre(|_, _, _| plein(0xD9CBD9));
        i
    }

    /// Rouge, vert, bleu, opacité : pour la page.
    pub fn octets(&self) -> Vec<u8> {
        self.px.iter().flat_map(|c| if *c == VIDE { [0; 4] } else { [(c >> 16) as u8, (c >> 8) as u8, *c as u8, 255] }).collect()
    }

    /// Feuillage : des touffes rondes à quatre tons, au bord dentelé.
    pub fn feuillage(&mut self, touffes: &[(f32, f32, f32)], t: [Couleur; 4], graine: u32) {
        for &(cx, cy, r) in touffes {
            for y in (cy - r) as i32 - 2..=(cy + r) as i32 + 2 {
                for x in (cx - r) as i32 - 2..=(cx + r) as i32 + 2 {
                    let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                    let bord = (grain(x / 2, y / 2, graine) - 0.5) * 1.7;
                    if dx.hypot(dy) > r + bord {
                        continue;
                    }
                    let l = -0.42 * dx / r - 0.78 * dy / r + (grain(x / 2, y / 2, graine + 7) - 0.5) * 0.5 + (trame(x, y) - 0.5) * 0.16;
                    self.point(x, y, if l > 0.52 { t[0] } else if l > 0.0 { t[1] } else if l > -0.48 { t[2] } else { t[3] });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dessiner() {
        let mut i = Image::depuis("#.\n.#", |_| 0x112233);
        assert_eq!((i.w, i.h, i.lire(0, 0), i.lire(1, 0)), (2, 2, 0xFF11_2233, VIDE));
        assert_eq!(i.miroir().lire(1, 0), 0xFF11_2233);
        i.point(-1, 0, 5);
        i.point(0, 9, 5);
        let mut b = Image::new(9, 9);
        b.boule(4.5, 4.5, 2.0, 2.0, tons(0xFF0000));
        b.contour(ENCRE);
        let (r, x, y) = b.rogner();
        assert_eq!((r.w, r.h, x, y), (7, 7, 1, 1));
        assert!(est_vitre(vitre(5)) && est_lueur(lueur(5)) && !est_vitre(plein(5)));
    }
}
