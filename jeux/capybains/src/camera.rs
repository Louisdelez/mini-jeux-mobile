//! La caméra : une vue plongeante sans perspective, calée sur la grille des pixels.
//!
//! Tout est dessiné dans une petite image (un « pixel d'art » = 1/24 d'unité), agrandie ensuite à
//! l'écran. La grille est accrochée au monde : un objet immobile garde toujours les mêmes pixels, même
//! quand la vue défile.

use crate::maths::{V3, v3};

/// Pixels d'art par unité du monde.
pub const GRAIN: f32 = 24.0;
/// Inclinaison vers le bas (radians).
pub const PLONGEE: f32 = 0.62;
/// Profondeur visible devant et derrière la cible.
pub const PROFONDEUR: f32 = 48.0;

#[derive(Clone, Copy)]
pub struct Camera {
    pub cible: V3,
    /// Matrice monde → petite image (rangée par colonnes).
    pub vue: [f32; 16],
    /// Taille de la petite image, et position de son coin bas gauche sur la grille du monde.
    pub lw: i32,
    pub lh: i32,
    pub x0: i32,
    pub y0: i32,
    /// Ce qui dépasse à gauche et en bas (moins d'un pixel d'art) : le défilement reste fluide.
    pub reste: (f32, f32),
    /// Taille de l'écran et d'un pixel d'art (pixels CSS).
    pub w: f32,
    pub h: f32,
    pub zoom: f32,
    centre: (f32, f32),
}

/// Vers la droite, vers le haut de l'image, et vers le fond.
pub const DROITE: V3 = v3(1.0, 0.0, 0.0);

pub fn dessus() -> V3 {
    v3(0.0, PLONGEE.cos(), -PLONGEE.sin())
}

pub fn avant() -> V3 {
    v3(0.0, -PLONGEE.sin(), -PLONGEE.cos())
}

/// Position sur la grille des pixels d'art (y vers le haut).
pub fn grille(p: V3) -> (f32, f32) {
    (p.x * GRAIN, p.scalaire(dessus()) * GRAIN)
}

/// Déplace un point de moins d'un pixel pour qu'il tombe pile sur la grille.
pub fn caler(p: V3) -> V3 {
    let (x, y) = grille(p);
    p + DROITE * ((x.round() - x) / GRAIN) + dessus() * ((y.round() - y) / GRAIN)
}

impl Camera {
    /// Vise `cible` ; `zoom` : pixels CSS par pixel d'art ; `decal` : la cible est remontée de cette
    /// part de la demi-hauteur.
    pub fn viser(cible: V3, zoom: f32, decal: f32, w: f32, h: f32) -> Camera {
        let (gx, gy) = grille(cible);
        let centre = (gx, gy - decal * h * 0.5 / zoom);
        let (vw, vh) = (w / zoom, h / zoom);
        let (lw, lh) = (vw.ceil() as i32 + 1, vh.ceil() as i32 + 1);
        let (gauche, bas) = (centre.0 - vw * 0.5, centre.1 - vh * 0.5);
        let (x0, y0) = (gauche.floor() as i32, bas.floor() as i32);
        let (kx, ky) = (2.0 * GRAIN / lw as f32, 2.0 * GRAIN / lh as f32);
        let (h_, a) = (dessus(), avant());
        let kz = 1.0 / PROFONDEUR;
        let mut vue = [0.0; 16];
        for (i, (hx, ax)) in [(h_.x, a.x), (h_.y, a.y), (h_.z, a.z)].into_iter().enumerate() {
            vue[i * 4] = if i == 0 { kx } else { 0.0 };
            vue[i * 4 + 1] = hx * ky;
            vue[i * 4 + 2] = ax * kz;
        }
        vue[12] = -1.0 - 2.0 * x0 as f32 / lw as f32;
        vue[13] = -1.0 - 2.0 * y0 as f32 / lh as f32;
        vue[14] = -cible.scalaire(a) * kz;
        vue[15] = 1.0;
        Camera { cible, vue, lw, lh, x0, y0, reste: (gauche - x0 as f32, bas - y0 as f32), w, h, zoom, centre }
    }

    /// Position à l'écran (px CSS) d'un point du monde.
    pub fn ecran(&self, p: V3) -> (f32, f32) {
        let (x, y) = grille(p);
        (self.w * 0.5 + (x - self.centre.0) * self.zoom, self.h * 0.5 - (y - self.centre.1) * self.zoom)
    }

    /// Point du monde situé sous le pixel (x, y), à la même profondeur que `p`.
    pub fn monde(&self, x: f32, y: f32, p: V3) -> V3 {
        let (px, py) = self.ecran(p);
        p + DROITE * ((x - px) / self.echelle()) - dessus() * ((y - py) / self.echelle())
    }

    /// Pixels CSS par unité du monde.
    pub fn echelle(&self) -> f32 {
        self.zoom * GRAIN
    }

    /// Un disque de rayon `r` autour de `p` touche-t-il l'écran ?
    pub fn visible(&self, p: V3, r: f32) -> bool {
        let (x, y) = self.ecran(p);
        let m = r * self.echelle();
        x > -m && x < self.w + m && y > -m && y < self.h + m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grille_et_matrice_d_accord() {
        let cam = Camera::viser(v3(0.3, 2.0, -4.0), 2.0, 0.2, 390.0, 844.0);
        for p in [v3(1.0, 2.0, -3.0), v3(-2.0, 0.0, 1.0), v3(0.3, 2.0, -4.0)] {
            let m = &cam.vue;
            let c: [f32; 3] = std::array::from_fn(|l| m[l] * p.x + m[4 + l] * p.y + m[8 + l] * p.z + m[12 + l]);
            // Position dans la petite image, d'après la matrice puis d'après la grille.
            let (ix, iy) = ((c[0] * 0.5 + 0.5) * cam.lw as f32, (c[1] * 0.5 + 0.5) * cam.lh as f32);
            let (gx, gy) = grille(p);
            assert!((ix - (gx - cam.x0 as f32)).abs() < 1e-3 && (iy - (gy - cam.y0 as f32)).abs() < 1e-3);
            assert!(c[2].abs() < 1.0);
            // Et l'agrandissement retombe sur la position à l'écran.
            let (x, y) = cam.ecran(p);
            assert!(((ix - cam.reste.0) * cam.zoom - x).abs() < 0.01, "{x}");
            assert!((cam.h - (iy - cam.reste.1) * cam.zoom - y).abs() < 0.01, "{y}");
            assert!((cam.monde(x, y, p) - p).norme() < 1e-3);
        }
        let (x, y) = cam.ecran(cam.cible);
        assert!((x - 195.0).abs() < 0.01 && (y - 844.0 * 0.4).abs() < 0.01);
    }

    #[test]
    fn caler_deplace_a_peine() {
        for i in 0..50 {
            let p = v3(i as f32 * 0.137, i as f32 * 0.071, i as f32 * -0.213);
            let q = caler(p);
            let (x, y) = grille(q);
            assert!((x - x.round()).abs() < 1e-3 && (y - y.round()).abs() < 1e-3);
            assert!((q - p).norme() <= 0.75 / GRAIN);
            // La profondeur ne change pas : l'ordre des objets non plus.
            assert!((q - p).scalaire(avant()).abs() < 1e-4);
        }
    }
}
