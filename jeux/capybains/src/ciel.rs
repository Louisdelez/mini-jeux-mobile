//! L'heure qu'il est : couleurs du ciel et de la lumière, du matin rose à la nuit pervenche.

use crate::maths::{V3, doux, v3};
use crate::sdf::{Rvb, melange, rvb};

/// Durée d'une journée (secondes).
pub const JOURNEE: f32 = 480.0;

#[derive(Clone, Copy)]
pub struct Ciel {
    pub haut: Rvb,
    pub bas: Rvb,
    /// Teinte de l'heure, multipliée à toutes les couleurs.
    pub ambiance: Rvb,
    /// 0 en plein jour, 1 la nuit : allume lanternes, étoiles et lucioles.
    pub nuit: f32,
    /// Direction vers la lumière (fixe : les ombres restent calées sur les pixels).
    pub vers: V3,
}

struct Moment {
    heure: f32,
    haut: u32,
    bas: u32,
    ambiance: u32,
    nuit: f32,
}

const JOUR: Moment = Moment { heure: 0.0, haut: 0xA8D8F0, bas: 0xFDE8EC, ambiance: 0xFFFFFF, nuit: 0.0 };
const SOIR: Moment = Moment { heure: 0.0, haut: 0xF3A9BE, bas: 0xFFE3B8, ambiance: 0xFFE9DE, nuit: 0.3 };
const NUIT: Moment = Moment { heure: 0.0, haut: 0x5D62AE, bas: 0xB79FDC, ambiance: 0xAFA9E4, nuit: 1.0 };
const AUBE: Moment = Moment { heure: 0.0, haut: 0xBFC0F0, bas: 0xFFD9CF, ambiance: 0xF6EAF6, nuit: 0.2 };

/// La journée, de 0 à 1.
const FIL: [Moment; 7] = [
    Moment { heure: 0.0, ..JOUR },
    Moment { heure: 0.46, ..JOUR },
    Moment { heure: 0.58, ..SOIR },
    Moment { heure: 0.68, ..NUIT },
    Moment { heure: 0.89, ..NUIT },
    Moment { heure: 0.95, ..AUBE },
    Moment { heure: 1.0, ..JOUR },
];

pub fn ciel(heure: f32) -> Ciel {
    let h = heure.rem_euclid(1.0);
    let i = (1..FIL.len()).find(|&i| h <= FIL[i].heure).unwrap_or(FIL.len() - 1);
    let (a, b) = (&FIL[i - 1], &FIL[i]);
    let t = doux((h - a.heure) / (b.heure - a.heure));
    let couleur = |x: u32, y: u32| melange(rvb(x), rvb(y), t);
    Ciel {
        haut: couleur(a.haut, b.haut),
        bas: couleur(a.bas, b.bas),
        ambiance: couleur(a.ambiance, b.ambiance),
        nuit: a.nuit + (b.nuit - a.nuit) * t,
        vers: v3(-0.50, 0.80, 0.42).unitaire(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journee_sans_saut() {
        let mut avant = ciel(0.0);
        for i in 1..=2000 {
            let c = ciel(i as f32 / 2000.0);
            for k in 0..3 {
                assert!((c.haut[k] - avant.haut[k]).abs() < 0.02 && (c.ambiance[k] - avant.ambiance[k]).abs() < 0.02);
            }
            avant = c;
        }
        assert_eq!(ciel(0.2).nuit, 0.0);
        assert_eq!(ciel(0.8).nuit, 1.0);
    }
}
