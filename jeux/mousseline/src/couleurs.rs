//! Les saisons et leurs couleurs.

use crate::toile::Couleur;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Saison {
    Printemps,
    Ete,
    Automne,
    Hiver,
}

pub const SAISONS: [Saison; 4] = [Saison::Printemps, Saison::Ete, Saison::Automne, Saison::Hiver];

impl Saison {
    pub fn nom(self) -> &'static str {
        match self {
            Saison::Printemps => "Printemps",
            Saison::Ete => "Été",
            Saison::Automne => "Automne",
            Saison::Hiver => "Hiver",
        }
    }
}

/// Couleurs du sol pour une saison.
pub struct Sol {
    /// Clair, base, ombre, brins.
    pub herbe: [Couleur; 4],
    /// Lisière de l'herbe, au-dessus du sable ou du vide.
    pub lisiere: Couleur,
    pub chemin: [Couleur; 3],
    pub sable: [Couleur; 3],
    pub mouille: Couleur,
    pub roche: [Couleur; 4],
    pub berge: [Couleur; 2],
    /// Petites fleurs du sol.
    pub fleurettes: [Couleur; 2],
    /// Eau : bord, milieu, large, fond.
    pub mer: [Couleur; 4],
    pub riviere: [Couleur; 4],
    pub ecume: Couleur,
}

pub fn sol(s: Saison) -> Sol {
    let commun = Sol {
        herbe: [0xC4E8A4, 0xB0DE98, 0x97CC8C, 0x7FBA82],
        lisiere: 0x74AC7C,
        chemin: [0xFBEBCB, 0xF3DDB6, 0xE2C59C],
        sable: [0xFFF6DC, 0xFBEBC6, 0xF0D8AC],
        mouille: 0xE6CDA2,
        roche: [0xE9D5C6, 0xD4B8AC, 0xB89A98, 0x987C88],
        berge: [0xC9A488, 0xA98678],
        fleurettes: [0xFFFDF2, 0xFFE58C],
        mer: [0xC4F1E6, 0xA4E3E2, 0x8BD2E0, 0x78C0DA],
        riviere: [0xBCECE8, 0xA0DDE4, 0x8CCEE0, 0x7CBEDA],
        ecume: 0xFFFFFF,
    };
    match s {
        Saison::Printemps => Sol { herbe: [0xCDEDA6, 0xBAE49C, 0xA0D292, 0x86C088], lisiere: 0x7CB484, fleurettes: [0xFFFFFF, 0xFFC4D6], ..commun },
        Saison::Ete => commun,
        Saison::Automne => Sol {
            herbe: [0xE6E3A0, 0xD8D58E, 0xC4BF7E, 0xABA470],
            lisiere: 0x9C9468,
            fleurettes: [0xF0A868, 0xE48A66],
            mer: [0xC2E9E0, 0xA3D8DC, 0x8CC6D8, 0x7BB3D0],
            riviere: [0xBBE4E0, 0xA0D2DC, 0x8EC3D8, 0x7FB2D0],
            ..commun
        },
        Saison::Hiver => Sol {
            herbe: [0xFFFFFF, 0xF3F5FC, 0xDFE5F5, 0xC6D0EA],
            lisiere: 0xB3BFDF,
            chemin: [0xF1E8E4, 0xE6DAD6, 0xD2C4C6],
            sable: [0xFBF5EC, 0xF3EADC, 0xE4D6C8],
            mouille: 0xD6C7BA,
            roche: [0xE4DCE2, 0xC9BDCB, 0xAA9DB4, 0x8C80A0],
            berge: [0xB7A2A8, 0x98859A],
            fleurettes: [0xFFFFFF, 0xDCE6FA],
            mer: [0xC6E9EF, 0xA5D5E6, 0x8DC0DE, 0x7BACD4],
            riviere: [0xD6EEF6, 0xBCDDF0, 0xA6CCE8, 0x94BBDF],
            ecume: 0xFFFFFF,
        },
    }
}

/// Quatre tons de feuillage, du reflet à l'ombre.
pub type Feuilles = [Couleur; 4];

pub const FEUILLES_VERTES: Feuilles = [0xCBEBA0, 0xA3D78E, 0x7DBE84, 0x5E9F7C];
pub const FEUILLES_TENDRES: Feuilles = [0xDDF2A6, 0xBCE394, 0x94CC86, 0x72AE7E];
pub const FEUILLES_ROSES: Feuilles = [0xFFE9EE, 0xFFCBDA, 0xF7A9C2, 0xDC87AC];
pub const FEUILLES_ORANGE: Feuilles = [0xFFDD94, 0xF9BC70, 0xEA9660, 0xC9765E];
pub const FEUILLES_ROUGES: Feuilles = [0xFFC08E, 0xF2937A, 0xD87272, 0xB05A6C];
pub const FEUILLES_JAUNES: Feuilles = [0xFFF0A8, 0xF9DB7C, 0xE8BC62, 0xC69A5C];
pub const FEUILLES_GIVREES: Feuilles = [0xFFFFFF, 0xEAF1FB, 0xC3D5EA, 0x9DB4D4];
pub const AIGUILLES: Feuilles = [0xA4D4A4, 0x7DB994, 0x5F9C86, 0x4B7F78];
pub const AIGUILLES_GIVREES: Feuilles = [0xFFFFFF, 0x93BFB4, 0x6B9C9C, 0x547E8A];
