//! La petite image de l'écran : ce qu'on y pose, puis la lumière du moment.

use crate::maths::trame;
use crate::toile::{Couleur, Image, est_lueur, est_vitre, mele, plein};

#[derive(Default)]
pub struct Cadre {
    pub w: i32,
    pub h: i32,
    /// Coin haut gauche de l'écran dans le lieu.
    pub cx: i32,
    pub cy: i32,
    pub px: Vec<Couleur>,
    lum: Vec<u8>,
    /// Rouge, vert, bleu, opacité : prêt pour l'écran.
    pub sortie: Vec<u8>,
}

impl Cadre {
    pub fn tailler(&mut self, w: i32, h: i32) {
        if (w, h) != (self.w, self.h) {
            (self.w, self.h) = (w, h);
            let n = (w * h) as usize;
            self.px = vec![0; n];
            self.lum = vec![0; n];
            self.sortie = vec![255; n * 4];
        }
    }

    pub fn remplir(&mut self, c: Couleur) {
        self.px.fill(plein(c));
        self.lum.fill(0);
    }

    // ---------- Objets ----------

    /// Pose une image, coin haut gauche en (x, y) dans le monde.
    pub fn poser(&mut self, i: &Image, x: i32, y: i32) {
        self.poser_avec(i, x, y, |_| 0, |_, _| true);
    }

    pub fn poser_miroir(&mut self, i: &Image, x: i32, y: i32, miroir: bool) {
        if !miroir {
            return self.poser(i, x, y);
        }
        for j in 0..i.h {
            for k in 0..i.w {
                let c = i.px[(j * i.w + i.w - 1 - k) as usize];
                if c != 0 {
                    self.point(x + k, y + j, c);
                }
            }
        }
    }

    /// `decalage` : glissement d'une ligne (vent) ; `voir` : pixels gardés (transparence tramée).
    pub fn poser_avec(&mut self, i: &Image, x: i32, y: i32, decalage: impl Fn(i32) -> i32, voir: impl Fn(i32, i32) -> bool) {
        let (sx, sy) = (x - self.cx, y - self.cy);
        if sx > self.w + 4 || sy >= self.h || sx + i.w < -4 || sy + i.h <= 0 {
            return;
        }
        for j in (-sy).max(0)..i.h.min(self.h - sy) {
            let d = sx + decalage(j);
            let ligne = &i.px[(j * i.w) as usize..((j + 1) * i.w) as usize];
            for k in (-d).max(0)..i.w.min(self.w - d) {
                let c = ligne[k as usize];
                if c != 0 && voir(d + k + self.cx, y + j) {
                    self.px[((sy + j) * self.w + d + k) as usize] = c;
                }
            }
        }
    }

    pub fn point(&mut self, x: i32, y: i32, c: Couleur) {
        let (x, y) = (x - self.cx, y - self.cy);
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = if c >> 24 == 0 { plein(c) } else { c };
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, l: i32, h: i32, c: Couleur) {
        for j in 0..h {
            for i in 0..l {
                self.point(x + i, y + j, c);
            }
        }
    }

    /// Mêle une couleur à ce qui est déjà dessiné.
    pub fn voiler(&mut self, x: i32, y: i32, c: Couleur, k: f32) {
        let (x, y) = (x - self.cx, y - self.cy);
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let i = (y * self.w + x) as usize;
            self.px[i] = mele(self.px[i], c, k);
        }
    }

    /// Ombre ronde au sol, centrée en (x, y).
    pub fn ombre(&mut self, x: i32, y: i32, rx: f32, ry: f32) {
        for j in -(ry as i32) - 1..=ry as i32 + 1 {
            for i in -(rx as i32) - 1..=rx as i32 + 1 {
                if ((i as f32 + 0.5) / rx).hypot((j as f32 + 0.5) / ry) < 1.0 {
                    self.voiler(x + i, y + j, 0x5B4C8C, 0.24);
                }
            }
        }
    }

    /// Éclaire autour de (x, y) : la lumière décroît par paliers tramés.
    pub fn lampe(&mut self, x: i32, y: i32, rayon: f32, force: f32) {
        if force <= 0.0 {
            return;
        }
        let (sx, sy) = (x - self.cx, y - self.cy);
        let r = rayon as i32 + 1;
        for j in (sy - r).max(0)..(sy + r).min(self.h) {
            for i in (sx - r).max(0)..(sx + r).min(self.w) {
                let d = ((i - sx) as f32).hypot((j - sy) as f32 * 1.25) / rayon;
                if d < 1.0 {
                    let k = (1.0 - d) * 1.35;
                    let palier = ((k * 6.0 + trame(i + self.cx, j + self.cy) * 0.9).floor() / 6.0).clamp(0.0, 1.0);
                    let v = &mut self.lum[(j * self.w + i) as usize];
                    *v = v.saturating_add((palier * force * 255.0) as u8);
                }
            }
        }
    }

    /// Applique la lumière du ciel et des lampes, et prépare l'image pour l'écran.
    pub fn finir(&mut self, ciel: [f32; 3], nuit: f32) {
        // Lampe : une lumière chaude, un peu rose.
        const CHAUD: [f32; 3] = [1.06, 0.93, 0.74];
        let table: Vec<[u32; 3]> = (0..256)
            .map(|l| {
                let k = l as f32 / 255.0;
                std::array::from_fn(|i| ((ciel[i] + (CHAUD[i].max(ciel[i]) - ciel[i]) * k) * 256.0) as u32)
            })
            .collect();
        let eteinte = table[0];
        let allumee = nuit > 0.12;
        for (n, c) in self.px.iter().enumerate() {
            let c = *c;
            let s = &mut self.sortie[n * 4..n * 4 + 3];
            let (r, v, b) = (c >> 16 & 255, c >> 8 & 255, c & 255);
            if est_lueur(c) || (allumee && est_vitre(c)) {
                s.copy_from_slice(&[r as u8, v as u8, b as u8]);
                continue;
            }
            let m = if self.lum[n] == 0 { &eteinte } else { &table[self.lum[n] as usize] };
            s[0] = (r * m[0] >> 8).min(255) as u8;
            s[1] = (v * m[1] >> 8).min(255) as u8;
            s[2] = (b * m[2] >> 8).min(255) as u8;
        }
    }

    /// Ne laisse voir qu'un rond autour de (x, y) : la vue se ferme et s'ouvre en passant une porte.
    pub fn iris(&mut self, x: i32, y: i32, ouvert: f32) {
        if ouvert >= 1.0 {
            return;
        }
        let r = ouvert * ouvert * (self.w as f32).hypot(self.h as f32) * 0.8;
        let (sx, sy) = (x - self.cx, y - self.cy);
        for j in 0..self.h {
            for i in 0..self.w {
                let d = ((i - sx) as f32).hypot((j - sy) as f32);
                if d > r {
                    let c: [u8; 3] = if d < r + 2.0 { [0xF7, 0x9D, 0xB5] } else { [0x4A, 0x3A, 0x54] };
                    let n = ((j * self.w + i) * 4) as usize;
                    self.sortie[n..n + 3].copy_from_slice(&c);
                }
            }
        }
    }

    /// Recopie l'image finie (pour les aperçus et les cartes postales).
    pub fn image(&self) -> Image {
        Image { w: self.w, h: self.h, px: self.sortie.chunks(4).map(|o| plein((o[0] as u32) << 16 | (o[1] as u32) << 8 | o[2] as u32)).collect() }
    }
}
