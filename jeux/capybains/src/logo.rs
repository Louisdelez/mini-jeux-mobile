//! Le logo : neuf lettres rondes comme des bonbons, tracées au pinceau puis posées sur la grille des
//! pixels. Le point du « i » est un yuzu.

use std::f32::consts::PI;

use crate::pixels::Image;
use crate::sdf::{Rvb, melange, rvb};

/// Morceau de lettre : un trait droit, ou un arc (centre, rayon, angles de départ et d'arrivée).
enum Trait {
    Droit(f32, f32, f32, f32),
    Arc(f32, f32, f32, f32, f32),
}
use Trait::*;

const ROND: Trait = Arc(6.0, 6.0, 6.0, 0.0, 2.0 * PI);

struct Lettre {
    traits: &'static [Trait],
    largeur: f32,
    couleur: u32,
}

const fn lettre(traits: &'static [Trait], largeur: f32, couleur: u32) -> Lettre {
    Lettre { traits, largeur, couleur }
}

const LETTRES: [Lettre; 9] = [
    lettre(&[Arc(9.0, 9.0, 9.0, 0.24 * PI, 1.76 * PI)], 15.0, 0xFFB0C4),
    lettre(&[ROND, Droit(12.0, 12.0, 12.0, 0.0)], 12.0, 0xFFC9A0),
    lettre(&[ROND, Droit(0.0, 12.0, 0.0, -7.0)], 12.0, 0xFFE08A),
    lettre(
        &[Droit(0.0, 12.0, 0.0, 5.0), Arc(5.5, 5.5, 5.5, PI, 2.0 * PI), Droit(11.0, 12.0, 11.0, -2.0), Arc(5.5, -2.0, 5.5, 1.22 * PI, 2.0 * PI)],
        11.0,
        0xB4E6B4,
    ),
    lettre(&[ROND, Droit(0.0, 20.0, 0.0, 0.0)], 12.0, 0xA9DCF4),
    lettre(&[ROND, Droit(12.0, 12.0, 12.0, 0.0)], 12.0, 0xCDB8F8),
    lettre(&[Droit(0.0, 12.0, 0.0, 0.0)], 0.0, 0xFFB0C4),
    lettre(&[Droit(0.0, 12.0, 0.0, 0.0), Arc(5.5, 6.5, 5.5, 0.0, PI), Droit(11.0, 6.5, 11.0, 0.0)], 11.0, 0xFFC9A0),
    lettre(&[Arc(4.2, 9.1, 2.9, 0.18 * PI, 1.5 * PI), Arc(4.2, 3.0, 3.2, -0.82 * PI, 0.5 * PI)], 8.4, 0xFFE08A),
];

/// Demi-épaisseur du pinceau, puis des liserés prune et blanc.
const PINCEAU: f32 = 3.0;
const LISERE: f32 = 1.3;
const BORD: f32 = 2.9;
const ESPACE: f32 = 2.0;

impl Trait {
    fn distance(&self, x: f32, y: f32) -> f32 {
        match *self {
            Droit(ax, ay, bx, by) => {
                let (dx, dy) = (bx - ax, by - ay);
                let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                (x - ax - dx * t).hypot(y - ay - dy * t)
            }
            Arc(cx, cy, r, debut, fin) => {
                let (dx, dy) = (x - cx, y - cy);
                let angle = (dy.atan2(dx) - debut).rem_euclid(2.0 * PI);
                if angle <= fin - debut {
                    (dx.hypot(dy) - r).abs()
                } else {
                    let bout = |a: f32| (dx - r * a.cos()).hypot(dy - r * a.sin());
                    bout(debut).min(bout(fin))
                }
            }
        }
    }
}

/// Largeur, hauteur et pixels du logo.
pub fn logo() -> (usize, usize, Vec<u8>) {
    let marge = PINCEAU + BORD + 0.5;
    let pas = 2.0 * PINCEAU + ESPACE;
    let largeur = LETTRES.iter().map(|l| l.largeur).sum::<f32>() + pas * 8.0 + 2.0 * marge;
    let (w, h) = (largeur.ceil() as usize, 42);
    // Ligne d'écriture, comptée depuis le bas.
    let base = 14.0;
    let distance = |x: f32, y: f32| -> (f32, usize) {
        let (mut ici, mut d) = (marge, (f32::MAX, 0));
        for (i, l) in LETTRES.iter().enumerate() {
            // Elles sautillent un peu, une sur deux.
            let saut = if i % 2 == 1 { 1.0 } else { 0.0 };
            for t in l.traits {
                let e = t.distance(x - ici, y - base - saut) - PINCEAU;
                if e < d.0 {
                    d = (e, i);
                }
            }
            ici += l.largeur + pas;
        }
        d
    };
    let mut octets = vec![0u8; w * h * 4];
    let mut poser = |x: usize, y: usize, c: Rvb| {
        let k = (y * w + x) * 4;
        octets[k..k + 3].copy_from_slice(&c.map(|v| (v * 255.0).round() as u8));
        octets[k + 3] = 255;
    };
    for py in 0..h {
        for px in 0..w {
            let (x, y) = (px as f32 + 0.5, (h - py) as f32 - 0.5);
            let (d, i) = distance(x, y);
            // Une ombre lilas décalée d'un pixel sous l'autocollant.
            if d > BORD {
                if distance(x, y + 1.0).0 <= BORD {
                    poser(px, py, rvb(0xCDBCE0));
                }
                continue;
            }
            let couleur = if d > LISERE {
                rvb(0xFFFFFF)
            } else if d > 0.0 {
                rvb(0x6E5468)
            } else {
                // Trois tons : la lumière vient d'en haut à gauche.
                let e = 0.5;
                let pente = |dx: f32, dy: f32| distance(x + dx, y + dy).0 - distance(x - dx, y - dy).0;
                let (nx, ny) = (pente(e, 0.0), pente(0.0, e));
                let lumiere = (ny * 0.8 - nx * 0.6) / (2.0 * e);
                let c = rvb(LETTRES[i].couleur);
                if lumiere > 0.62 && (-2.0..-0.9).contains(&d) {
                    rvb(0xFFFFFF)
                } else if lumiere < -0.45 && d > -1.7 {
                    melange(c, rvb(0xC77FA6), 0.34)
                } else {
                    c
                }
            };
            poser(px, py, couleur);
        }
    }
    // Le yuzu, bien au-dessus du « i ».
    let (yw, yh, yuzu) = Image::PetitYuzu.pixels();
    let i = marge + LETTRES[..6].iter().map(|l| l.largeur + pas).sum::<f32>();
    let (gauche, haut) = ((i - yw as f32 * 0.5).round() as usize, h - base as usize - 24);
    for y in 0..yh {
        for x in 0..yw {
            let de = (y * yw + x) * 4;
            if yuzu[de + 3] > 0 {
                let vers = ((haut + y) * w + gauche + x) * 4;
                octets[vers..vers + 4].copy_from_slice(&yuzu[de..de + 4]);
            }
        }
    }
    (w, h, octets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logo_entier() {
        let (w, h, octets) = logo();
        assert_eq!(octets.len(), w * h * 4);
        // Il tient sur le plus petit écran (195 pixels de large), et rien n'est coupé.
        assert!(w <= 176, "{w}");
        let vide = |x: usize, y: usize| octets[(y * w + x) * 4 + 3] == 0;
        assert!((0..w).all(|x| vide(x, 0)) && (0..h).all(|y| vide(0, y) && vide(w - 1, y)));
        assert!((0..w).any(|x| !vide(x, h / 2)));
    }
}
