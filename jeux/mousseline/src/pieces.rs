//! L'intérieur des maisons : taille des pièces, meubles des voisins, et ce qui barre le passage.

use crate::meubles::{Genre, MEUBLES};
use crate::partie::{MAISON, Partie, Place};

pub const CASE: i32 = 16;
/// Hauteur du mur du fond.
pub const MUR: i32 = 46;

pub struct Piece {
    /// Taille du sol, en cases.
    pub l: i32,
    pub h: i32,
    pub papier: u8,
    pub parquet: u8,
    pub places: Vec<Place>,
}

const fn p(meuble: u8, x: i32, y: i32) -> Place {
    Place { meuble, x, y, miroir: false, allume: true }
}

/// Chez les voisins (rang dans `VOISINS`).
pub fn chez(v: usize) -> Piece {
    let (papier, parquet, places): (u8, u8, Vec<Place>) = match v {
        0 => (1, 0, vec![p(0, 0, 0), p(32, 3, -1), p(16, 3, 0), p(17, 4, 0), p(29, 5, -1), p(8, 6, 0), p(28, 3, 2), p(1, 5, 3), p(2, 7, 3), p(9, 0, 4), p(39, 7, 5)]),
        1 => (7, 7, vec![p(0, 6, 0), p(9, 0, 0), p(9, 1, 0), p(39, 2, 0), p(31, 3, -1), p(10, 5, 0), p(26, 3, 2), p(20, 2, 3), p(3, 0, 3), p(39, 7, 4), p(9, 0, 5), p(5, 6, 2)]),
        2 => (4, 2, vec![p(7, 0, 0), p(21, 2, 0), p(30, 3, -1), p(0, 6, 0), p(25, 2, 2), p(14, 4, 0), p(21, 0, 4), p(20, 5, 4), p(5, 0, 2), p(31, 5, -1)]),
        3 => (6, 3, vec![p(24, 0, 0), p(13, 2, 0), p(29, 2, -1), p(0, 6, 0), p(4, 4, 3), p(27, 3, 2), p(6, 7, 3), p(21, 0, 3), p(22, 4, 0), p(20, 1, 2)]),
        4 => (5, 3, vec![p(0, 0, 0), p(31, 2, -1), p(7, 3, 0), p(7, 5, 0), p(31, 7, -1), p(26, 3, 2), p(3, 6, 3), p(5, 7, 3), p(21, 0, 3), p(15, 7, 0), p(21, 1, 5), p(29, 4, -1)]),
        5 => (3, 0, vec![p(41, 0, 0), p(30, 2, -1), p(30, 4, -1), p(8, 3, 0), p(0, 6, 0), p(40, 3, 2), p(33, 2, 0), p(20, 1, 3), p(19, 7, 3), p(21, 0, 5), p(32, 5, -1)]),
        _ => (2, 1, vec![p(18, 0, 0), p(30, 2, -1), p(14, 3, 0), p(0, 6, 0), p(27, 2, 2), p(20, 1, 3), p(11, 5, 0), p(31, 6, -1), p(42, 7, 3), p(8, 0, 4)]),
    };
    Piece { l: 8, h: 6, papier, parquet, places }
}

pub fn chez_moi(partie: &Partie) -> Piece {
    let (l, h, _) = MAISON[partie.maison as usize];
    Piece { l, h, papier: partie.papier, parquet: partie.parquet, places: partie.chez_moi.clone() }
}

/// Colonne du paillasson (la porte occupe deux cases).
pub fn porte(l: i32) -> i32 {
    (l - 1) / 2
}

/// Deux meubles se gênent-ils ? Un tapis ne gêne qu'un tapis, un cadre ne gêne que les cadres.
pub fn se_touchent(a: &Place, b: &Place) -> bool {
    let (m, n) = (&MEUBLES[a.meuble as usize], &MEUBLES[b.meuble as usize]);
    m.genre == n.genre && a.x < b.x + n.l && b.x < a.x + m.l && a.y < b.y + n.h && b.y < a.y + m.h
}

impl Piece {
    /// Ce meuble tient-il à cette place ? `sauf` : le meuble que l'on déplace.
    pub fn accueille(&self, q: &Place, sauf: Option<usize>) -> bool {
        let m = &MEUBLES[q.meuble as usize];
        let dedans = match m.genre {
            Genre::Mur => q.y == -1 && q.x >= 0 && q.x + m.l <= self.l,
            _ => q.x >= 0 && q.y >= 0 && q.x + m.l <= self.l && q.y + m.h <= self.h,
        };
        let c = porte(self.l);
        let seuil = m.genre == Genre::Sol && q.y + m.h == self.h && q.x < c + 2 && q.x + m.l > c;
        dedans && !seuil && !self.places.iter().enumerate().any(|(i, o)| Some(i) != sauf && se_touchent(q, o))
    }

    pub fn libre(&self, x: f32, y: f32) -> bool {
        let c = porte(self.l) * CASE;
        if y > (self.h * CASE - 2) as f32 {
            // Le pas de la porte.
            return y < (self.h * CASE + 9) as f32 && x > c as f32 + 5.0 && x < (c + 27) as f32;
        }
        if x < 5.0 || x > (self.l * CASE - 5) as f32 || y < 5.0 {
            return false;
        }
        !self.places.iter().any(|q| {
            let m = &MEUBLES[q.meuble as usize];
            let (a, b) = ((q.x * CASE) as f32, (q.y * CASE) as f32);
            m.genre == Genre::Sol && x > a - 2.0 && x < a + (m.l * CASE) as f32 + 2.0 && y > b + 2.0 && y < b + (m.h * CASE) as f32 + 1.0
        })
    }

    /// Où l'on arrive en entrant.
    pub fn entree(&self) -> (f32, f32) {
        ((porte(self.l) * CASE + CASE) as f32, (self.h * CASE - 5) as f32)
    }

    pub fn taille(&self) -> (i32, i32) {
        (self.l * CASE, self.h * CASE + 16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chemin::chercher;
    use crate::ile::Ile;

    #[test]
    fn pieces_bien_rangees() {
        let mut toutes: Vec<Piece> = (0..7).map(chez).collect();
        toutes.push(chez_moi(&Partie::new(&Ile::new())));
        for (n, piece) in toutes.iter().enumerate() {
            for (i, q) in piece.places.iter().enumerate() {
                assert!(piece.accueille(q, Some(i)), "pièce {n} : {} mal placé", MEUBLES[q.meuble as usize].nom);
            }
            let e = piece.entree();
            assert!(piece.libre(e.0, e.1), "pièce {n} : entrée bouchée");
            // On peut aller au milieu, et ressortir.
            let c = chercher(e, (piece.l as f32 * 8.0, 34.0), piece.taille(), &|x, y| piece.libre(x, y));
            assert!(!c.is_empty(), "pièce {n}");
        }
    }
}
