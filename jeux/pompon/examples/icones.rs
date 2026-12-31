//! Les icônes de l'application : un bébé pompon qui passe la tête, sur un papier à pois.
//! Se lance par `python3 outils/icones_pompon.py`, qui allège ensuite les fichiers.

mod commun;

use pompon::pompon::{Allure, Bouche, Forme, Pose, Stade, dessiner};
use pompon::toile::{Image, mele};

/// Le dessin, sur une grille de `n` pixels.
fn icone(n: i32) -> Image {
    let mut i = Image::new(n, n);
    let c = n as f32 / 2.0;
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = (x as f32 + 0.5 - c, y as f32 + 0.5 - c);
            let fond = if dx.hypot(dy + 1.0) < n as f32 * 0.46 { 0xFFE3DF } else { 0xFFC9D3 };
            let (a, b) = ((x + (y.div_euclid(8) & 1) * 5).rem_euclid(10), y.rem_euclid(8));
            i.point(x, y, if (3..5).contains(&a) && (3..5).contains(&b) { mele(fond, 0xFFFFFF, 0.7) } else { fond });
        }
    }
    let p = dessiner(&Allure { stade: Stade::Bebe, forme: Forme::Lapin, teinte: 0, chapeau: 0 }, &Pose { bouche: Bouche::Ouverte, ..Pose::DEBOUT }).rogner().0;
    i.coller(&p, (n - p.w) / 2, (n - p.h) / 2 + 1);
    i
}

fn main() {
    let dossier = std::env::args().nth(1).unwrap_or_else(|| "jeux/pompon/web/icones".into());
    for (nom, n, zoom, taille) in [("icone-512", 52, 10, 512), ("icone-192", 48, 4, 192), ("icone-masquable-512", 64, 8, 512), ("apple-touch-icon", 45, 4, 180)] {
        // La grille dépasse à peine du cadre : on la recoupe au milieu.
        let (dessin, bord) = (icone(n), (n * zoom - taille) / 2);
        let mut grand = Image::new(taille, taille);
        for y in 0..taille {
            for x in 0..taille {
                grand.point(x, y, dessin.lire((x + bord) / zoom, (y + bord) / zoom));
            }
        }
        commun::png(&format!("{dossier}/{nom}.png"), &grand, 1, 0xFFFFFF);
    }
}
