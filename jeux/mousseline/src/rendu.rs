//! La petite image de l'écran : le sol, l'eau qui bouge, les objets, puis la lumière du moment.

use crate::couleurs::{Saison, sol};
use crate::ile::{BOIS, COTE, Ile, PAVES, mat, rang};
use crate::maths::{bruit, grain, trame};
use crate::toile::{Couleur, Image, est_lueur, est_vitre, mele, plein};

/// Couleurs du sol, rangées par matière.
pub struct Palette {
    pub sol: [Couleur; 32],
    mer: [Couleur; 4],
    riviere: [Couleur; 4],
    ecume: Couleur,
}

impl Palette {
    pub fn new(s: Saison) -> Palette {
        let c = sol(s);
        let mut p = [0xFF00FF; 32];
        let mut ranger = |debut: u8, l: &[Couleur]| {
            for (i, v) in l.iter().enumerate() {
                p[debut as usize + i] = plein(*v);
            }
        };
        ranger(mat::HERBE, &c.herbe);
        ranger(mat::LISIERE, &[c.lisiere]);
        ranger(mat::CHEMIN, &c.chemin);
        ranger(mat::SABLE, &c.sable);
        ranger(mat::MOUILLE, &[c.mouille]);
        ranger(mat::ROCHE, &c.roche);
        ranger(mat::BERGE, &[c.berge[1], c.berge[0]]);
        ranger(mat::FLEURETTE, &c.fleurettes);
        ranger(mat::BOIS, &BOIS);
        ranger(mat::PAVE, &PAVES);
        Palette { sol: p, mer: c.mer.map(plein), riviere: c.riviere.map(plein), ecume: plein(c.ecume) }
    }
}

/// Côté du carré de bruit, qui se répète.
const B: i32 = 128;

pub struct Cadre {
    pub w: i32,
    pub h: i32,
    /// Coin haut gauche de l'écran dans le monde.
    pub cx: i32,
    pub cy: i32,
    pub px: Vec<Couleur>,
    lum: Vec<u8>,
    /// Rouge, vert, bleu, opacité : prêt pour l'écran.
    pub sortie: Vec<u8>,
    flou: Vec<u8>,
}

impl Cadre {
    pub fn new() -> Cadre {
        // Un bruit sans couture : on le mêle à lui-même près des bords.
        let mut flou = vec![0; (B * B) as usize];
        for y in 0..B {
            for x in 0..B {
                let n = |x: f32, y: f32| bruit(x / 16.0, y / 16.0, 7);
                let (kx, ky) = (x as f32 / B as f32, y as f32 / B as f32);
                let (fx, fy, b) = (x as f32, y as f32, B as f32);
                let v = (n(fx, fy) * (1.0 - kx) + n(fx - b, fy) * kx) * (1.0 - ky) + (n(fx, fy - b) * (1.0 - kx) + n(fx - b, fy - b) * kx) * ky;
                flou[(y * B + x) as usize] = (((v - 0.5) * 1.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
        Cadre { w: 0, h: 0, cx: 0, cy: 0, px: Vec::new(), lum: Vec::new(), sortie: Vec::new(), flou }
    }

    pub fn tailler(&mut self, w: i32, h: i32) {
        if (w, h) != (self.w, self.h) {
            (self.w, self.h) = (w, h);
            let n = (w * h) as usize;
            self.px = vec![0; n];
            self.lum = vec![0; n];
            self.sortie = vec![255; n * 4];
        }
    }

    fn flou(&self, x: i32, y: i32) -> f32 {
        self.flou[((y & (B - 1)) * B + (x & (B - 1))) as usize] as f32 / 255.0
    }

    pub fn remplir(&mut self, c: Couleur) {
        self.px.fill(plein(c));
        self.lum.fill(0);
    }

    // ---------- Le sol et l'eau ----------

    pub fn sol(&mut self, ile: &Ile, p: &Palette, t: f32) {
        self.lum.fill(0);
        let glisse = (t * 7.0) as i32;
        for y in 0..self.h {
            let wy = y + self.cy;
            for x in 0..self.w {
                let wx = x + self.cx;
                let c = if wx < 0 || wy < 0 || wx >= COTE || wy >= COTE {
                    self.eau(wx, wy, 120, t, &p.mer, p.ecume, 0)
                } else {
                    let i = rang(wx, wy);
                    let m = ile.mat[i];
                    match m {
                        mat::MER => self.eau(wx, wy, ile.dist[i], t, &p.mer, p.ecume, 0),
                        mat::RIVIERE => self.eau(wx, wy, ile.dist[i] * 2 + 1, t, &p.riviere, p.ecume, glisse),
                        mat::CHUTE => self.chute(wx, wy, t, p),
                        mat::SABLE..=10 if ile.dist[i] > -22 => self.ressac(wx, wy, -ile.dist[i], t, p, p.sol[m as usize]),
                        _ => p.sol[m as usize],
                    }
                };
                self.px[(y * self.w + x) as usize] = c;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    #[inline]
    fn eau(&self, x: i32, y: i32, d: i8, t: f32, c: &[Couleur; 4], ecume: Couleur, glisse: i32) -> Couleur {
        let n = self.flou(x, y + (t * 3.0) as i32);
        let d = d as f32;
        // La profondeur, en quatre nappes aux bords tramés.
        let fond = d + (n - 0.5) * 12.0 + (trame(x, y) - 0.5) * 7.0;
        let base = if fond < 8.0 { c[0] } else if fond < 24.0 { c[1] } else if fond < 56.0 { c[2] } else { c[3] };
        if glisse == 0 {
            // Des rides claires qui viennent mourir sur la plage.
            let ride = (d + t * 4.6 + self.flou(x + 40, y) * 16.0).rem_euclid(19.0);
            if d < 40.0 && ride < 1.15 && self.flou(x * 2, y * 2 + 60) > 0.34 + d * 0.008 {
                return if d < 9.0 { ecume } else { mele(base, c[0], if d < 24.0 { 0.9 } else { 0.55 }) };
            }
        } else if d < 3.0 {
            return if self.flou(x * 2 + glisse, y * 2 - glisse) > 0.45 { ecume } else { c[0] };
        }
        // Reflets : de petits traits qui s'allument puis s'éteignent.
        let yy = y - glisse;
        let (gx, gy) = (x.div_euclid(22), yy.div_euclid(11));
        let k = grain(gx, gy, 3);
        if k < 0.5 {
            let vie = (t * 0.55 + k * 40.0).sin();
            if vie > 0.0 {
                let (ox, oy) = (4 + (grain(gx, gy, 4) * 12.0) as i32, 1 + (grain(gx, gy, 5) * 8.0) as i32);
                let l = (vie * (3.0 + k * 8.0)) as i32;
                let (px, py) = (x.rem_euclid(22) - ox, yy.rem_euclid(11) - oy);
                if (py == 0 && px.abs() <= l) || (py == 1 && px > l / 3 && px <= l + 1 && l > 2) {
                    return mele(base, ecume, if k < 0.12 { 0.75 } else { 0.42 });
                }
            }
        }
        base
    }

    /// Le bord de la mer va et vient sur le sable.
    fn ressac(&self, x: i32, y: i32, d: i8, t: f32, p: &Palette, sable: Couleur) -> Couleur {
        let d = d as f32 + (self.flou(x * 2, y * 2) - 0.5) * 4.0;
        let onde = (t * 0.62 + (x as f32 + y as f32 * 0.6) * 0.012).sin();
        let bord = 5.0 + onde * 4.6;
        if d < bord - 1.3 {
            p.mer[0]
        } else if d < bord {
            p.ecume
        } else if d < 10.5 + trame(x, y) * 1.5 {
            p.sol[mat::MOUILLE as usize]
        } else {
            sable
        }
    }

    fn chute(&self, x: i32, y: i32, t: f32, p: &Palette) -> Couleur {
        let v = self.flou(x * 5, (y as f32 * 1.4 - t * 62.0) as i32);
        if v > 0.66 { p.ecume } else if v > 0.44 { p.riviere[0] } else if v > 0.24 { p.riviere[1] } else { p.riviere[2] }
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

    /// Le phare balaie la mer : deux pinceaux de lumière qui tournent.
    pub fn faisceau(&mut self, x: i32, y: i32, angle: f32, force: f32) {
        const PORTEE: f32 = 260.0;
        let (sx, sy) = (x - self.cx, y - self.cy);
        if force <= 0.0 || sx < -260 || sy < -260 || sx > self.w + 260 || sy > self.h + 260 {
            return;
        }
        let (s, c) = angle.sin_cos();
        for j in 0..self.h {
            for i in 0..self.w {
                let (dx, dy) = ((i - sx) as f32, (j - sy) as f32 * 1.3);
                let (u, v) = ((dx * c + dy * s).abs(), (dx * s - dy * c).abs());
                if u < PORTEE && v < 3.0 + u * 0.13 {
                    let k = (1.0 - u / PORTEE) * (1.0 - v / (3.0 + u * 0.13)).min(0.5) * 2.0;
                    let palier = ((k * 5.0 + trame(i + self.cx, j + self.cy)).floor() / 5.0).clamp(0.0, 1.0);
                    let l = &mut self.lum[(j * self.w + i) as usize];
                    *l = l.saturating_add((palier * force * 255.0) as u8);
                }
            }
        }
    }

    /// L'ombre des nuages qui passent sur l'île.
    pub fn nuages(&mut self, t: f32, seuil: f32, force: f32) {
        let (dx, dy) = ((t * 5.0) as i32, (t * 2.0) as i32);
        for y in 0..self.h {
            for x in 0..self.w {
                let (wx, wy) = (x + self.cx, y + self.cy);
                let v = self.flou((wx + dx) >> 2, (wy + dy) >> 2) * 0.8 + self.flou((wx + dx) >> 1, (wy + dy) >> 1) * 0.2;
                if v + (trame(wx, wy) - 0.5) * 0.05 > seuil {
                    let i = (y * self.w + x) as usize;
                    self.px[i] = mele(self.px[i], 0x5B5C9C, force);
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

impl Default for Cadre {
    fn default() -> Self {
        Self::new()
    }
}
