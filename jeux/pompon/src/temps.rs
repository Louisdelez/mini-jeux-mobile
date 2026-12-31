//! Le temps qu'il fait et l'heure qu'il est : saison, lumière, couleurs du ciel, météo du moment.

use crate::maths::{Hasard, entre, hache, lisse, rampe};
use crate::toile::{Couleur, mele};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saison {
    Printemps,
    Ete,
    Automne,
    Hiver,
}

pub const SAISONS: [Saison; 4] = [Saison::Printemps, Saison::Ete, Saison::Automne, Saison::Hiver];

/// Un instant chez le pompon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Instant {
    /// Jours écoulés depuis le 1er janvier 1970, à l'heure locale.
    pub jour: i64,
    /// Heure locale, de 0 à 24.
    pub heure: f32,
    pub saison: Saison,
    /// Jour et mois.
    pub date: (u32, u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meteo {
    Soleil,
    Nuages,
    Pluie,
    Neige,
}

pub fn saison_du(mois: u32) -> Saison {
    match mois {
        3..=5 => Saison::Printemps,
        6..=8 => Saison::Ete,
        9..=11 => Saison::Automne,
        _ => Saison::Hiver,
    }
}

/// Lever et coucher du soleil.
fn soleil(s: Saison) -> (f32, f32) {
    match s {
        Saison::Printemps => (6.8, 20.0),
        Saison::Ete => (6.0, 21.2),
        Saison::Automne => (7.4, 19.0),
        Saison::Hiver => (8.0, 17.4),
    }
}

impl Instant {
    /// Obscurité : 0 en plein jour, 1 en pleine nuit.
    pub fn nuit(&self) -> f32 {
        let (lever, coucher) = soleil(self.saison);
        let h = self.heure;
        if h < 12.0 { 1.0 - rampe(lever - 0.8, lever + 0.7, h) } else { rampe(coucher - 0.4, coucher + 1.3, h) }
    }

    /// Couleur de la lumière : tout le paysage est multiplié par elle.
    pub fn lumiere(&self, meteo: Meteo) -> [f32; 3] {
        const JOUR: [f32; 3] = [1.0, 1.0, 1.0];
        const MATIN: [f32; 3] = [1.0, 0.94, 0.90];
        const AUBE: [f32; 3] = [0.92, 0.76, 0.86];
        const SOIR: [f32; 3] = [1.0, 0.93, 0.84];
        const COUCHANT: [f32; 3] = [1.0, 0.82, 0.80];
        const BRUNE: [f32; 3] = [0.76, 0.66, 0.88];
        const NUIT: [f32; 3] = [0.62, 0.62, 0.83];
        let (l, c) = soleil(self.saison);
        let reperes = [
            (0.0, NUIT),
            (l - 1.0, NUIT),
            (l - 0.1, AUBE),
            (l + 1.2, MATIN),
            (l + 3.0, JOUR),
            (c - 2.6, JOUR),
            (c - 1.2, SOIR),
            (c - 0.1, COUCHANT),
            (c + 0.7, BRUNE),
            (c + 1.7, NUIT),
            (24.1, NUIT),
        ];
        let k = reperes.windows(2).find(|w| self.heure < w[1].0).unwrap_or(&reperes[9..11]);
        let t = lisse((self.heure - k[0].0) / (k[1].0 - k[0].0));
        let gris: [f32; 3] = match meteo {
            Meteo::Pluie => [0.84, 0.88, 0.95],
            Meteo::Neige => [0.95, 0.96, 1.0],
            Meteo::Nuages => [0.97, 0.97, 0.99],
            Meteo::Soleil => [1.0; 3],
        };
        std::array::from_fn(|i| entre(k[0].1[i], k[1].1[i], t) * gris[i])
    }

    /// Couleurs du ciel : en haut, et près de l'horizon.
    pub fn ciel(&self, meteo: Meteo) -> [Couleur; 2] {
        const NUIT: [Couleur; 2] = [0x3D4078, 0x7A72B4];
        const AUBE: [Couleur; 2] = [0xA8A2DC, 0xFFCDB8];
        const MATIN: [Couleur; 2] = [0x9FDAF0, 0xFFF1D6];
        const JOUR: [Couleur; 2] = [0x8ED2F4, 0xDDF5F1];
        const SOIR: [Couleur; 2] = [0x93BCEC, 0xFFE0AE];
        const COUCHANT: [Couleur; 2] = [0x9E8ED6, 0xFFB29E];
        const BRUNE: [Couleur; 2] = [0x5D5A9E, 0xD796BC];
        let (l, c) = soleil(self.saison);
        let reperes = [
            (0.0, NUIT),
            (l - 1.0, NUIT),
            (l - 0.1, AUBE),
            (l + 1.2, MATIN),
            (l + 3.0, JOUR),
            (c - 2.6, JOUR),
            (c - 1.2, SOIR),
            (c - 0.1, COUCHANT),
            (c + 0.7, BRUNE),
            (c + 1.7, NUIT),
            (24.1, NUIT),
        ];
        let k = reperes.windows(2).find(|w| self.heure < w[1].0).unwrap_or(&reperes[9..11]);
        let t = lisse((self.heure - k[0].0) / (k[1].0 - k[0].0));
        // Un ciel couvert garde ses couleurs, en plus pâle.
        let gris = match meteo {
            Meteo::Soleil => 0.0,
            Meteo::Nuages => 0.25,
            Meteo::Neige => 0.45,
            Meteo::Pluie => 0.55,
        };
        let voile = mele(0xD5DEEA, 0x55588C, self.nuit());
        [0, 1].map(|i| mele(mele(k[0].1[i], k[1].1[i], t), voile, gris))
    }

    /// Hauteur du soleil dans le ciel, de 0 (horizon) à 1 (midi) ; négative la nuit.
    pub fn soleil(&self) -> (f32, f32) {
        let (l, c) = soleil(self.saison);
        let k = (self.heure - l) / (c - l);
        (k, (k * std::f32::consts::PI).sin())
    }

    /// Moment de la journée, pour les bonjours et la musique.
    pub fn moment(&self) -> Moment {
        match self.heure {
            h if h < 5.0 => Moment::Nuit,
            h if h < 11.0 => Moment::Matin,
            h if h < 17.5 => Moment::Jour,
            h if h < 22.0 => Moment::Soir,
            _ => Moment::Nuit,
        }
    }

    /// La météo change toutes les quatre heures ; elle est la même pour tout le monde.
    pub fn meteo(&self) -> Meteo {
        let mut h = Hasard::new(hache(self.jour as u64, (self.heure / 4.0) as u64 + 77));
        let r = h.reel();
        match self.saison {
            Saison::Hiver if r < 0.42 => Meteo::Neige,
            Saison::Hiver if r < 0.60 => Meteo::Nuages,
            Saison::Printemps if r < 0.20 => Meteo::Pluie,
            Saison::Ete if r < 0.10 => Meteo::Pluie,
            Saison::Automne if r < 0.28 => Meteo::Pluie,
            _ if r > 0.72 => Meteo::Nuages,
            _ => Meteo::Soleil,
        }
    }

    /// Le soir du 31 décembre et la première nuit de l'année.
    pub fn reveillon(&self) -> bool {
        self.date == (31, 12) && self.heure >= 18.0 || self.date == (1, 1) && self.heure < 3.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    Matin,
    Jour,
    Soir,
    Nuit,
}

/// Jour et mois d'un jour compté depuis 1970 (calendrier grégorien).
pub fn date_du(jour: i64) -> (u32, u32) {
    let z = jour + 719_468;
    let j = z.rem_euclid(146_097);
    let a = (j - j / 1460 + j / 36_524 - j / 146_096) / 365;
    let da = j - (365 * a + a / 4 - a / 100);
    let mp = (5 * da + 2) / 153;
    ((da - (153 * mp + 2) / 5 + 1) as u32, if mp < 10 { mp + 3 } else { mp - 9 } as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(heure: f32, saison: Saison) -> Instant {
        Instant { jour: 20_000, heure, saison, date: (1, 6) }
    }

    #[test]
    fn jour_et_nuit() {
        for s in SAISONS {
            assert_eq!(a(13.0, s).nuit(), 0.0);
            assert_eq!(a(2.0, s).nuit(), 1.0);
            assert_eq!(a(13.0, s).lumiere(Meteo::Soleil), [1.0; 3]);
            // Jamais de saut de lumière, jamais de noir.
            let mut avant = a(0.0, s).lumiere(Meteo::Soleil);
            for i in 0..2400 {
                let l = a(i as f32 / 100.0, s).lumiere(Meteo::Soleil);
                for k in 0..3 {
                    assert!((l[k] - avant[k]).abs() < 0.02 && l[k] > 0.4);
                }
                avant = l;
            }
        }
    }

    #[test]
    fn calendrier() {
        assert_eq!(date_du(0), (1, 1));
        assert_eq!(date_du(59), (1, 3));
        assert_eq!(date_du(20_818), (31, 12));
        assert_eq!(date_du(20_819), (1, 1));
    }
}
