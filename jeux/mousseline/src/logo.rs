//! Le titre du jeu, en lettres dodues comme des petits pains.

use crate::maths::segment;
use crate::toile::{ENCRE, Image, mele, plein};

/// Chaque lettre : largeur, puis ses traits (points reliés) dans une case haute de 18.
type Lettre = (f32, &'static [&'static [(f32, f32)]]);

const M: Lettre = (19.0, &[&[(2.0, 17.0), (2.5, 1.0), (9.5, 10.0), (16.5, 1.0), (17.0, 17.0)]]);
const O: Lettre = (12.5, &[&[(6.2, 6.0), (3.0, 7.6), (2.0, 11.6), (3.2, 15.6), (6.2, 17.2), (9.3, 15.6), (10.5, 11.6), (9.4, 7.6), (6.2, 6.0)]]);
const U: Lettre = (11.5, &[&[(2.0, 6.0), (2.0, 13.4), (3.8, 16.6), (6.4, 16.8), (9.5, 14.0)], &[(9.5, 6.0), (9.5, 17.0)]]);
const S: Lettre = (10.0, &[&[(8.2, 6.9), (5.0, 5.8), (2.2, 7.6), (3.0, 10.2), (7.0, 12.4), (8.0, 15.0), (5.2, 17.2), (1.8, 16.2)]]);
const E: Lettre = (12.0, &[&[(2.4, 11.0), (10.0, 11.0), (9.2, 7.2), (6.0, 5.4), (3.0, 7.0), (2.0, 11.2), (3.2, 15.4), (6.4, 17.6), (9.8, 17.4)]]);
const L: Lettre = (4.5, &[&[(2.2, 0.0), (2.2, 17.0)]]);
const I: Lettre = (4.5, &[&[(2.2, 7.4), (2.2, 17.0)], &[(2.2, 1.2), (2.2, 1.4)]]);
const N: Lettre = (11.5, &[&[(2.0, 6.0), (2.0, 17.0)], &[(2.0, 9.6), (4.4, 6.6), (7.2, 6.3), (9.3, 8.8), (9.5, 17.0)]]);

const MOT: [Lettre; 10] = [M, O, U, S, S, E, L, I, N, E];
/// Chaque lettre a sa couleur de guimauve.
const TEINTES: [u32; 10] = [0xF79DB5, 0xF9B48C, 0xF7CE6E, 0x9FD69A, 0x7FCBC4, 0x8DBDEB, 0xB4A6EC, 0xF79DB5, 0xF9B48C, 0xF7CE6E];

pub fn logo() -> Image {
    const R: f32 = 2.25;
    let l: f32 = MOT.iter().map(|m| m.0 + 3.8).sum::<f32>() + 8.0;
    let (w, h) = (l.ceil() as i32, 36);
    let mut i = Image::new(w, h);
    let mut x0 = 6.5;
    for (n, ((large, traits), teinte)) in MOT.iter().zip(TEINTES).enumerate() {
        // Les lettres dansent un peu.
        let y0 = 7.5 + [0.0, 1.5, -0.5, 1.0, 0.0, 1.5, 0.0, 1.0, -0.5, 1.0][n];
        let mut c = Image::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let (px, py) = (x as f32 + 0.5 - x0, y as f32 + 0.5 - y0);
                if px < -5.0 || px > large + 5.0 {
                    continue;
                }
                let d = traits.iter().flat_map(|t| t.windows(2)).map(|s| segment(px, py, s[0], s[1])).fold(f32::MAX, f32::min);
                if d < R {
                    // Lumière en haut, ombre en bas : on regarde où l'on est par rapport au trait.
                    let haut = traits.iter().flat_map(|t| t.windows(2)).map(|s| segment(px, py + 1.6, s[0], s[1])).fold(f32::MAX, f32::min);
                    let bas = traits.iter().flat_map(|t| t.windows(2)).map(|s| segment(px, py - 1.6, s[0], s[1])).fold(f32::MAX, f32::min);
                    let teinte = if bas > R { mele(teinte, 0xFFFFFF, 0.55) } else if haut > R { mele(teinte, 0xB0608C, 0.28) } else { teinte };
                    c.point(x, y, teinte);
                }
            }
        }
        // Un reflet sur l'épaule de chaque lettre.
        let (sx, sy) = traits[0][0];
        c.sur((x0 + sx - 0.5) as i32, (y0 + sy + 0.5) as i32, 0xFFFFFF);
        c.contour(ENCRE);
        i.coller(&c, 0, 0);
        x0 += large + 3.8;
    }
    // Un liseré crème, puis une ombre : lisible sur l'herbe comme sur la nuit.
    i.contour(0xFFFBF4);
    let mut fond = Image::new(w, h + 2);
    let mut ombre = i.clone();
    ombre.teindre(|c, _, _| if c == 0 { 0 } else { plein(0x8D7588) });
    fond.coller(&ombre, 0, 2);
    fond.coller(&i, 0, 0);
    fond.contour(ENCRE);
    fond
}
