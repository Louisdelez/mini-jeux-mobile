//! Les icônes de l'application : une voisine qui passe la tête, sur un matin de printemps.
//! Se lance par `python3 outils/icones_mousseline.py`, qui allège ensuite les fichiers.

mod commun;

use mousseline::paroles::VOISINS;
use mousseline::persos::{Corps, Pose, dessiner};
use mousseline::toile::{Image, mele};

/// Le dessin, sur une grille de `n` pixels. Les oreilles tiennent dans le rond que gardent les téléphones.
fn icone(n: i32) -> Image {
    let mut i = Image::new(n, n);
    i.rect(0, 0, n, n, 0xBFE6F2);
    // Un halo de soleil, une colline en fleurs.
    let c = n / 2;
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = (x as f32 + 0.5 - c as f32, y as f32 + 0.5 - c as f32);
            if dx.hypot(dy) < n as f32 * 0.44 {
                i.point(x, y, 0xD6F1F4);
            }
            let colline = n as f32 * 0.7 - (1.0 - (dx / n as f32 * 2.0).powi(2)) * 2.5;
            if y as f32 > colline {
                i.point(x, y, if (y as f32) < colline + 1.0 { 0xC6E8A6 } else { 0xA9D88E });
            }
        }
    }
    for (x, y, t) in [(3, n - 4, 0xFFFFFF), (n - 5, n - 6, 0xFFB3C8), (n - 3, n - 3, 0xFFE08A), (5, n - 8, 0xFFE08A)] {
        i.point(x, y, t);
        i.point(x + 1, y, mele(t, 0xA9D88E, 0.3));
        i.point(x, y + 1, mele(t, 0xA9D88E, 0.3));
    }
    let v = &VOISINS[0];
    let p = dessiner(&Corps::Bete(v.bete), &v.tenue, Pose::DEBOUT).rogner().0;
    i.coller(&p, c - p.w / 2, n - p.h + (p.h - n + 3).max(0) + 1);
    i
}

fn main() {
    let dossier = std::env::args().nth(1).unwrap_or_else(|| "jeux/mousseline/web/icones".into());
    for (nom, n, taille) in [("icone-512", 32, 512), ("icone-192", 32, 192), ("icone-masquable-512", 32, 512), ("apple-touch-icon", 36, 180)] {
        commun::png(&format!("{dossier}/{nom}.png"), &icone(n), taille / n, 0xFFFFFF);
    }
}
