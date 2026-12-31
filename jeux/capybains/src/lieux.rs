//! Le plan : où se trouvent les îles, les bains, les places de chacun et tout le décor.
//! Les positions d'un lieu sont données par rapport à son centre, lui-même placé sur son île.

use crate::economie::{NB_ILES, NB_LIEUX};
use crate::maths::{V3, v3};
use crate::modeles::Mod;

/// Ce que fait un invité dans un lieu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repos {
    /// Il barbote dans un grand bain.
    Bain,
    /// Il saute dans son propre tonneau.
    Tonneau,
    Assis,
    Sieste,
    Balancoire,
    /// Il lâche une lanterne dans le ciel.
    Voeu,
}

#[derive(Clone, Copy)]
pub struct Place {
    /// Surface de l'eau, dessus du coussin ou accroche de la balançoire.
    pub p: V3,
    pub cap: f32,
}

const fn place(x: f32, y: f32, z: f32, cap: f32) -> Place {
    Place { p: v3(x, y, z), cap }
}

/// Comment un objet du décor bouge.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Jeu {
    Fixe,
    /// Balancé par le vent.
    Vent,
    /// Posé sur l'eau.
    Flotte,
    /// Suspendu en l'air, monte et descend.
    Plane,
}

#[derive(Clone, Copy)]
pub struct Objet {
    pub m: Mod,
    pub p: V3,
    pub cap: f32,
    pub taille: f32,
    /// Niveau du lieu à partir duquel l'objet apparaît.
    pub niveau: usize,
    pub teinte: Option<u32>,
    pub jeu: Jeu,
}

const fn o(m: Mod, x: f32, z: f32, cap: f32, taille: f32) -> Objet {
    Objet { m, p: v3(x, 0.0, z), cap, taille, niveau: 1, teinte: None, jeu: Jeu::Fixe }
}

impl Objet {
    const fn des(self, niveau: usize) -> Objet {
        Objet { niveau, ..self }
    }
    const fn haut(self, y: f32) -> Objet {
        Objet { p: v3(self.p.x, y, self.p.z), ..self }
    }
    const fn teint(self, c: u32) -> Objet {
        Objet { teinte: Some(c), ..self }
    }
    const fn vent(self) -> Objet {
        Objet { jeu: Jeu::Vent, ..self }
    }
    const fn flotte(self) -> Objet {
        Objet { jeu: Jeu::Flotte, ..self }
    }
    const fn plane(self) -> Objet {
        Objet { jeu: Jeu::Plane, ..self }
    }
}

pub struct Plan {
    pub centre: V3,
    pub repos: Repos,
    pub places: [Place; 5],
    /// Points de passage entre le carrefour de l'île et l'endroit d'où l'on s'installe.
    pub passage: &'static [V3],
    /// Hauteur de l'étiquette : avant, puis après la troisième fleur (un tipi, un paravent… s'ajoute).
    pub etiquette: (f32, f32),
    /// Endroit où tombent les yuzus.
    pub recolte: V3,
    /// Coiffe des baigneurs.
    pub coiffe: Mod,
    pub objets: &'static [Objet],
}

/// Places des grands bains ronds : x, z et orientation.
const RONDS: [(f32, f32, f32); 5] =
    [(-0.62, 0.34, 0.30), (0.66, 0.30, -0.30), (0.02, -0.70, 0.02), (-1.02, -0.46, 0.45), (1.02, -0.50, -0.45)];

const fn bain_rond(eau: f32) -> [Place; 5] {
    let mut p = [place(0.0, 0.0, 0.0, 0.0); 5];
    let mut i = 0;
    while i < 5 {
        p[i] = place(RONDS[i].0, eau, RONDS[i].1, RONDS[i].2);
        i += 1;
    }
    p
}

const ROSE: u32 = 0xFBC9D1;
const MENTHE: u32 = 0xC9ECCF;
const LILAS: u32 = 0xDCCBF5;
const MIEL: u32 = 0xFFE7AC;

pub const EAU_YUZU: f32 = 0.40;
pub const EAU_FRAISE: f32 = 0.33;
pub const EAU_MATCHA: f32 = 0.66;
pub const EAU_TONNEAU: f32 = 0.52;
pub const EAU_LUNE: f32 = 0.38;

/// Les bains sont à gauche sur les îles paires, à droite sur les autres.
pub const PLANS: [Plan; NB_LIEUX] = [
    // ---------- Bain aux yuzus ----------
    Plan {
        centre: v3(-1.45, 0.0, 0.25),
        repos: Repos::Bain,
        places: bain_rond(EAU_YUZU),
        passage: &[v3(2.02, 0.0, 0.95)],
        etiquette: (1.50, 1.50),
        recolte: v3(1.75, 0.0, 1.60),
        coiffe: Mod::Yuzu,
        objets: &[
            o(Mod::BainYuzu, 0.0, 0.0, 0.0, 1.0),
            o(Mod::Yuzu, 0.10, 1.10, 0.4, 0.95).haut(EAU_YUZU).flotte(),
            o(Mod::Yuzu, -1.28, 0.22, 2.0, 0.85).haut(EAU_YUZU).flotte(),
            o(Mod::Bec, -0.95, -1.95, 0.45, 1.0).des(2),
            o(Mod::Yuzu, 1.30, 0.28, 1.0, 0.9).haut(EAU_YUZU).flotte().des(2),
            o(Mod::Yuzu, -0.52, -1.16, 3.0, 0.85).haut(EAU_YUZU).flotte().des(2),
            o(Mod::Lanterne, -1.98, -0.98, 0.5, 1.0).des(3),
            o(Mod::Paquerettes, -2.15, 0.30, 0.2, 0.95).des(3).vent(),
            o(Mod::Paquerettes, -1.70, 1.40, -0.3, 0.9).des(3).vent(),
            o(Mod::Ombrelle, 1.05, -1.95, 0.0, 1.0).des(4),
            o(Mod::Canard, 0.02, 0.98, -0.4, 0.95).haut(EAU_YUZU).flotte().des(5),
            o(Mod::Guirlande, 0.0, -2.30, 0.0, 1.05).des(5),
        ],
    },
    // ---------- Kiosque à mochis ----------
    Plan {
        centre: v3(2.05, 0.0, -1.15),
        repos: Repos::Assis,
        places: [
            place(-0.62, 0.23, 1.05, 0.25),
            place(0.72, 0.23, 1.00, -0.25),
            place(0.05, 0.23, 1.62, 0.0),
            place(0.0, 0.0, 0.0, 0.0),
            place(0.0, 0.0, 0.0, 0.0),
        ],
        passage: &[v3(-0.45, 0.0, 2.10)],
        etiquette: (2.35, 2.35),
        recolte: v3(0.75, 0.0, 1.95),
        coiffe: Mod::Mochi,
        objets: &[
            o(Mod::Kiosque, 0.0, 0.0, 0.0, 1.0),
            o(Mod::Coussin, -0.62, 1.05, 0.0, 1.0).teint(ROSE),
            o(Mod::Mochis, 0.05, 0.22, 0.0, 1.0).haut(0.82),
            o(Mod::Coussin, 0.72, 1.00, 0.0, 1.0).teint(MENTHE).des(2),
            o(Mod::Panier, 0.72, 0.18, 0.0, 0.9).haut(0.82).des(3),
            o(Mod::Tulipes, -1.42, 0.55, 0.2, 1.0).des(3).vent(),
            o(Mod::Tulipes, 1.45, 0.45, -0.2, 0.9).des(3).vent(),
            o(Mod::Coussin, 0.05, 1.62, 0.0, 1.0).teint(LILAS).des(4),
            o(Mod::Dango, -1.40, -0.05, 0.0, 1.0).des(5),
        ],
    },
    // ---------- Bain à la fraise ----------
    Plan {
        centre: v3(1.45, 0.0, 0.20),
        repos: Repos::Bain,
        places: [
            place(-0.70, EAU_FRAISE, 0.12, 0.28),
            place(0.70, EAU_FRAISE, 0.12, -0.28),
            place(0.0, EAU_FRAISE, -0.72, 0.0),
            place(-1.06, EAU_FRAISE, -0.76, 0.40),
            place(1.06, EAU_FRAISE, -0.76, -0.40),
        ],
        passage: &[v3(-1.75, 0.0, 1.05)],
        etiquette: (1.45, 1.45),
        recolte: v3(-1.45, 0.0, 1.70),
        coiffe: Mod::Fraise,
        objets: &[
            o(Mod::BainFraise, 0.0, 0.0, 0.0, 1.0),
            o(Mod::Fraise, 0.02, 0.92, 0.3, 0.95).haut(EAU_FRAISE).flotte(),
            o(Mod::Creme, -1.42, -1.42, 0.0, 1.0).des(2),
            o(Mod::Creme, 1.42, -1.42, 0.8, 1.0).des(2),
            o(Mod::Fraise, -0.42, 0.68, 1.3, 0.85).haut(EAU_FRAISE).flotte().des(2),
            o(Mod::Lanterne, 2.05, -0.55, 2.6, 1.0).des(3),
            o(Mod::Tulipes, 1.95, 0.45, 0.0, 1.0).des(3).vent(),
            o(Mod::Tulipes, 1.30, 1.45, 0.3, 0.95).des(3).vent(),
            o(Mod::Fraise, 0.10, -2.25, 0.4, 3.5).haut(-0.10).des(4),
            o(Mod::Ballon, -1.75, -1.15, 0.2, 1.0).des(5).vent(),
            o(Mod::Ballon, 1.95, -1.40, -0.2, 0.9).des(5).vent(),
        ],
    },
    // ---------- Coin sieste ----------
    Plan {
        centre: v3(-2.05, 0.0, -1.05),
        repos: Repos::Sieste,
        places: [
            place(0.62, 0.27, 1.10, -0.22),
            place(-0.90, 0.27, 1.05, 0.30),
            place(-0.10, 0.25, -0.05, 0.0),
            place(0.0, 0.0, 0.0, 0.0),
            place(0.0, 0.0, 0.0, 0.0),
        ],
        passage: &[v3(0.30, 0.0, 2.25)],
        etiquette: (0.75, 1.5),
        recolte: v3(-0.35, 0.0, 2.25),
        coiffe: Mod::Serviette,
        objets: &[
            o(Mod::Matelas, 0.62, 1.10, std::f32::consts::PI - 0.22, 0.92).teint(ROSE),
            o(Mod::Violettes, 1.35, 0.15, 0.0, 0.9).vent(),
            o(Mod::Matelas, -0.90, 1.05, std::f32::consts::PI + 0.30, 0.92).teint(MENTHE).des(2),
            o(Mod::Tipi, -0.10, -0.55, 0.0, 1.0).des(3),
            o(Mod::Champignons, -1.42, 0.10, 0.0, 1.0).des(4),
            o(Mod::Serviette, 1.25, 0.75, 0.5, 1.1).des(4),
            o(Mod::Mobile, 1.45, -0.35, -0.2, 1.0).des(5).vent(),
        ],
    },
    // ---------- Bain matcha ----------
    Plan {
        centre: v3(-1.45, 0.0, 0.25),
        repos: Repos::Bain,
        places: bain_rond(EAU_MATCHA),
        passage: &[v3(2.30, 0.0, 1.10)],
        etiquette: (1.60, 1.60),
        recolte: v3(1.75, 0.0, 1.70),
        coiffe: Mod::Mochi,
        objets: &[
            o(Mod::BainMatcha, 0.0, 0.0, 0.0, 1.0),
            o(Mod::Marchepied, 1.93, 0.88, 1.14 + std::f32::consts::PI, 0.95),
            o(Mod::Fouet, 1.35, -1.85, 0.0, 1.0).des(2),
            o(Mod::Lanterne, -2.0, -1.15, 0.5, 1.0).des(3),
            o(Mod::Champignons, -1.95, 1.05, 0.3, 1.0).des(3),
            o(Mod::Mochi, -0.75, -2.15, 0.2, 3.0).des(4),
            o(Mod::Mochi, 0.10, -2.35, 0.8, 2.4).des(4).teint(0xFFE3EC),
            o(Mod::Guirlande, -0.05, -2.55, 0.0, 1.05).des(5),
        ],
    },
    // ---------- Salon de thé ----------
    Plan {
        centre: v3(2.0, 0.0, -0.95),
        repos: Repos::Assis,
        places: [
            place(-0.42, 0.28, -0.98, 0.10),
            place(0.44, 0.28, -0.98, -0.10),
            place(1.32, 0.28, 0.02, -0.75),
            place(0.0, 0.0, 0.0, 0.0),
            place(0.0, 0.0, 0.0, 0.0),
        ],
        passage: &[v3(-1.10, 0.06, 1.15), v3(-1.25, 0.06, -0.65)],
        etiquette: (1.15, 1.6),
        recolte: v3(-0.15, 0.0, 1.75),
        coiffe: Mod::Mochi,
        objets: &[
            o(Mod::Natte, 0.0, 0.0, 0.0, 1.0),
            o(Mod::Kotatsu, 0.0, 0.0, 0.0, 1.0).haut(0.05),
            o(Mod::Coussin, -0.42, -0.98, 0.0, 0.95).haut(0.06).teint(ROSE),
            o(Mod::Coussin, 0.44, -0.98, 0.0, 0.95).haut(0.06).teint(MIEL).des(2),
            o(Mod::Theiere, 0.02, 0.38, 0.4, 0.82).haut(0.67).des(2),
            o(Mod::Paravent, 0.05, -1.72, 0.0, 1.0).des(3),
            o(Mod::Coussin, 1.32, 0.02, 0.0, 0.95).haut(0.06).teint(LILAS).des(4),
            o(Mod::Lanterne, -1.62, -1.10, 0.3, 1.0).des(5),
            o(Mod::Myosotis, 1.50, 1.05, 0.0, 0.95).des(5).vent(),
        ],
    },
    // ---------- Bain de lavande ----------
    Plan {
        centre: v3(1.30, 0.0, 0.25),
        repos: Repos::Tonneau,
        places: [
            place(-0.86, EAU_TONNEAU, 0.92, 0.22),
            place(0.94, EAU_TONNEAU, 0.98, -0.22),
            place(0.02, EAU_TONNEAU, -0.52, 0.0),
            place(-1.72, EAU_TONNEAU, -0.52, 0.30),
            place(1.74, EAU_TONNEAU, -0.46, -0.30),
        ],
        passage: &[v3(-1.95, 0.0, 1.25)],
        etiquette: (1.65, 1.65),
        recolte: v3(0.05, 0.0, 1.95),
        coiffe: Mod::Brin,
        objets: &[
            o(Mod::Tonneau, -0.86, 0.92, 0.3, 1.0),
            o(Mod::Tonneau, 0.94, 0.98, 1.1, 1.0),
            o(Mod::Tonneau, 0.02, -0.52, 2.0, 1.0).des(2),
            o(Mod::Lavande, 0.95, -1.55, 0.1, 1.1).des(3).vent(),
            o(Mod::Lavande, -0.90, -1.60, -0.1, 1.1).des(3).vent(),
            o(Mod::Lanterne, 0.10, -1.85, 0.0, 1.0).des(3),
            o(Mod::Tonneau, -1.72, -0.52, 0.8, 1.0).des(4),
            o(Mod::Tonneau, 1.74, -0.46, 1.7, 1.0).des(5),
            o(Mod::Guirlande, 0.0, -2.35, 0.0, 1.05).des(5),
        ],
    },
    // ---------- Balançoires ----------
    Plan {
        centre: v3(-2.0, 0.0, -1.25),
        repos: Repos::Balancoire,
        places: [
            place(0.0, crate::decor::POUTRE, 0.0, 0.0),
            place(-0.96, crate::decor::POUTRE, 0.0, 0.0),
            place(0.96, crate::decor::POUTRE, 0.0, 0.0),
            place(0.0, 0.0, 0.0, 0.0),
            place(0.0, 0.0, 0.0, 0.0),
        ],
        passage: &[v3(0.35, 0.0, 1.35)],
        etiquette: (2.75, 2.75),
        recolte: v3(-0.35, 0.0, 1.75),
        coiffe: Mod::Brin,
        objets: &[
            o(Mod::Portique, 0.0, 0.0, 0.0, 1.0),
            o(Mod::Violettes, -1.62, 0.95, 0.2, 1.0).des(3).vent(),
            o(Mod::Violettes, 1.70, 0.85, -0.2, 0.95).des(3).vent(),
            o(Mod::Lanterne, -1.55, 1.75, 0.4, 0.9).des(5),
        ],
    },
    // ---------- Bain de lune ----------
    Plan {
        centre: v3(-1.45, 0.0, 0.25),
        repos: Repos::Bain,
        places: bain_rond(EAU_LUNE),
        passage: &[v3(2.10, 0.0, 1.00)],
        etiquette: (1.50, 1.50),
        recolte: v3(1.75, 0.0, 1.65),
        coiffe: Mod::Etoile,
        objets: &[
            o(Mod::BainLune, 0.0, 0.0, 0.0, 1.0),
            o(Mod::Etoile, 0.05, 1.10, 0.3, 0.55).haut(EAU_LUNE).flotte().des(2),
            o(Mod::Etoile, -1.25, 0.30, 1.0, 0.45).haut(EAU_LUNE).flotte().des(2),
            o(Mod::Cristaux, -2.05, 0.95, 0.3, 1.0).des(3),
            o(Mod::Lanterne, 1.55, -1.55, 2.6, 1.0).des(3),
            o(Mod::Lune, -0.55, -2.15, 0.25, 1.15).haut(1.85).plane().des(4),
            o(Mod::Etoile, 0.95, -2.10, 0.0, 0.85).haut(2.20).plane().des(5),
            o(Mod::Etoile, 1.65, -1.80, 0.0, 0.60).haut(1.65).plane().des(5),
            o(Mod::Etoile, -2.05, -1.55, 0.0, 0.70).haut(2.35).plane().des(5),
        ],
    },
    // ---------- Lanternes à vœux ----------
    Plan {
        centre: v3(2.0, 0.0, -0.95),
        repos: Repos::Voeu,
        places: [
            place(0.0, 0.16, 0.35, 0.0),
            place(-0.86, 0.16, 0.30, 0.25),
            place(0.86, 0.16, 0.30, -0.25),
            place(0.0, 0.0, 0.0, 0.0),
            place(0.0, 0.0, 0.0, 0.0),
        ],
        passage: &[v3(-0.45, 0.0, 1.75)],
        etiquette: (1.9, 1.9),
        recolte: v3(0.45, 0.0, 1.80),
        coiffe: Mod::Etoile,
        objets: &[
            o(Mod::Ponton, 0.0, 0.0, 0.0, 1.0),
            o(Mod::Reserve, 0.95, -0.72, -0.2, 1.0).haut(0.14).des(2),
            o(Mod::Myosotis, -1.45, 0.75, 0.1, 1.0).des(3).vent(),
            o(Mod::Cristaux, 1.50, 0.55, -0.3, 0.9).des(3),
            o(Mod::Reserve, -0.95, -0.72, 0.2, 0.95).haut(0.14).des(4),
            o(Mod::Guirlande, 0.0, -1.55, 0.0, 1.0).des(5),
        ],
    },
];

/// Verdure et chemins de chaque île, présents dès sa découverte.
pub const DECORS: [&[Objet]; NB_ILES] = [
    &[
        o(Mod::ArbreYuzu, -2.45, -2.05, 0.3, 1.05).vent(),
        o(Mod::ArbreYuzu, 0.32, -2.50, 1.8, 1.0).vent(),
        o(Mod::BuissonVert, -3.25, -0.75, 0.0, 0.95).vent(),
        o(Mod::BuissonVert, 3.30, 0.55, 0.6, 0.9).vent(),
        o(Mod::Cailloux, 3.05, 1.45, 0.4, 1.0),
        o(Mod::Cailloux, -3.05, 1.55, 2.4, 0.9),
        o(Mod::HerbeVerte, -2.55, 2.10, 0.0, 1.1).vent(),
        o(Mod::HerbeVerte, 0.10, 2.80, 0.5, 1.0).vent(),
        o(Mod::HerbeVerte, 2.80, -1.80, 0.8, 1.1).vent(),
        o(Mod::HerbeVerte, -1.45, -2.65, 0.8, 1.1).vent(),
        o(Mod::Paquerettes, -0.95, 2.65, 0.1, 1.0).vent(),
        o(Mod::Paquerettes, 2.85, 1.95, -0.2, 0.9).vent(),
        o(Mod::Dalle, 1.72, 2.55, 0.2, 1.0),
        o(Mod::Dalle, 1.42, 2.02, 0.9, 0.92),
        o(Mod::Dalle, 1.08, 1.55, 1.7, 1.0),
        o(Mod::Dalle, 1.60, 1.12, 0.4, 0.88),
    ],
    &[
        o(Mod::Cerisier, 2.55, -2.05, 0.2, 1.0).vent(),
        o(Mod::Cerisier, -0.30, -2.45, 2.9, 0.95).vent(),
        o(Mod::Fraisier, 3.30, 1.05, 0.2, 0.95).vent(),
        o(Mod::Fraisier, -3.25, 0.75, 1.2, 0.9).vent(),
        o(Mod::Cailloux, -2.95, 1.65, 0.7, 0.95),
        o(Mod::HerbeRose, 2.55, 2.10, 0.0, 1.1).vent(),
        o(Mod::HerbeRose, -0.15, 2.80, 0.5, 1.0).vent(),
        o(Mod::HerbeRose, -3.25, -0.55, 0.9, 1.0).vent(),
        o(Mod::HerbeRose, 1.25, -2.75, 0.9, 1.1).vent(),
        o(Mod::Tulipes, 0.95, 2.65, 0.1, 1.0).vent(),
        o(Mod::Paquerettes, -2.55, 2.10, 0.1, 0.95).vent(),
        o(Mod::Dalle, -1.72, 2.55, 0.2, 1.0),
        o(Mod::Dalle, -1.42, 2.02, 0.9, 0.92),
        o(Mod::Dalle, -1.08, 1.55, 1.7, 1.0),
    ],
    &[
        o(Mod::Bambou, -2.75, -1.85, 0.0, 1.05).vent(),
        o(Mod::Bambou, -3.20, -1.05, 1.1, 0.85).vent(),
        o(Mod::Pin, 0.25, -2.55, 0.2, 1.0).vent(),
        o(Mod::BuissonMatcha, 3.30, 0.95, 0.2, 0.9).vent(),
        o(Mod::BuissonMatcha, -3.25, 0.80, 0.2, 0.85).vent(),
        o(Mod::Cailloux, 2.95, 1.75, 0.7, 1.05),
        o(Mod::Cailloux, -2.35, 2.25, 2.7, 1.0),
        o(Mod::HerbeVerte, -0.95, 2.75, 0.5, 1.1).vent(),
        o(Mod::HerbeVerte, 0.15, 2.85, 1.5, 0.9).vent(),
        o(Mod::HerbeVerte, -1.75, -2.60, 1.5, 1.1).vent(),
        o(Mod::Paquerettes, 2.45, 2.25, 0.1, 0.95).vent(),
        o(Mod::Dalle, 1.72, 2.55, 0.2, 1.0),
        o(Mod::Dalle, 1.42, 2.02, 0.9, 0.92),
        o(Mod::Dalle, 1.08, 1.55, 1.7, 1.0),
    ],
    &[
        o(Mod::Glycine, 2.65, -1.95, 0.2, 1.0).vent(),
        o(Mod::Glycine, -0.15, -2.55, 2.2, 0.92).vent(),
        o(Mod::Lavande, -2.45, 2.15, 0.15, 1.1).vent(),
        o(Mod::Lavande, -3.10, 1.20, 0.5, 1.0).vent(),
        o(Mod::Lavande, 0.45, 2.75, -0.05, 1.1).vent(),
        o(Mod::Cailloux, -3.35, -0.05, 0.7, 0.95),
        o(Mod::HerbeLilas, 2.85, 1.75, 0.0, 1.1).vent(),
        o(Mod::HerbeLilas, 1.55, 2.60, 0.4, 1.0).vent(),
        o(Mod::HerbeLilas, 1.25, -2.75, 0.9, 1.1).vent(),
        o(Mod::Violettes, 3.35, 0.65, 0.0, 0.95).vent(),
        o(Mod::Dalle, -1.72, 2.55, 0.2, 1.0),
        o(Mod::Dalle, -1.42, 2.02, 0.9, 0.92),
        o(Mod::Dalle, -1.08, 1.55, 1.7, 1.0),
    ],
    &[
        o(Mod::ArbreLune, -2.85, -1.75, 0.2, 1.0).vent(),
        o(Mod::ArbreLune, 0.45, -2.55, 1.4, 0.95).vent(),
        o(Mod::BuissonLune, 3.30, 0.75, 0.2, 0.9).vent(),
        o(Mod::BuissonLune, -3.25, 0.65, 0.9, 0.85).vent(),
        o(Mod::Cristaux, 2.75, 1.85, 0.4, 0.95),
        o(Mod::Cristaux, -2.35, 2.20, 1.9, 0.9),
        o(Mod::HerbeBleue, -0.95, 2.75, 0.5, 1.1).vent(),
        o(Mod::HerbeBleue, 0.25, 2.85, 1.5, 0.9).vent(),
        o(Mod::HerbeBleue, -1.65, -2.65, 1.5, 1.1).vent(),
        o(Mod::Myosotis, 2.95, 1.35, 0.1, 0.9).vent(),
        o(Mod::Myosotis, -1.65, 2.50, 0.1, 1.0).vent(),
        o(Mod::Dalle, 1.72, 2.55, 0.2, 1.0),
        o(Mod::Dalle, 1.42, 2.02, 0.9, 0.92),
        o(Mod::Dalle, 1.08, 1.55, 1.7, 1.0),
    ],
];

pub const ILES: [Mod; NB_ILES] = [Mod::IleYuzu, Mod::IleFraise, Mod::IleMatcha, Mod::IleLavande, Mod::IleLune];

/// Centre d'une île : elles montent dans le ciel comme les marches d'un escalier.
pub fn ile(k: usize) -> V3 {
    let x = [0.0, 0.30, -0.30, 0.30, 0.0][k.min(NB_ILES - 1)];
    v3(x, 3.2 * k as f32, -6.5 * k as f32)
}

/// De quel côté de l'île on arrive : 1 à droite, -1 à gauche (à l'opposé du bain).
pub fn cote(k: usize) -> f32 {
    if k % 2 == 0 { 1.0 } else { -1.0 }
}

/// Où s'arrêtent les nuages, juste au bord de l'île : trois places, pour ne pas se gêner.
pub const MOUILLAGES: usize = 3;
pub fn mouillage(k: usize, i: usize) -> V3 {
    let (x, z) = [(1.35, 4.05), (3.05, 3.45), (-0.35, 4.20)][i % MOUILLAGES];
    v3(x * cote(k), 0.0, z)
}

/// Où l'on pose le pied en descendant de chacun de ces nuages.
pub fn accostage(k: usize, i: usize) -> V3 {
    let (x, z) = [(1.45, 2.55), (2.42, 2.00), (0.15, 2.80)][i % MOUILLAGES];
    v3(x * cote(k), 0.0, z)
}

pub fn carrefour(k: usize) -> V3 {
    v3(1.08 * cote(k), 0.0, 1.62)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decor::bord_ile;
    use crate::economie::{LIEUX, NIVEAU_MAX, places};

    #[test]
    fn tout_tient_sur_les_iles() {
        let mut fautes = Vec::new();
        let mut verifier = |k: usize, quoi: String, p: V3, marge: f32| {
            let d = bord_ile(k, p.x, p.z);
            if d > -marge {
                fautes.push(format!("île {k} : {quoi} en ({:.2}, {:.2}), bord à {d:.2}", p.x, p.z));
            }
        };
        for k in 0..NB_ILES {
            (0..MOUILLAGES).for_each(|i| verifier(k, format!("accostage {i}"), accostage(k, i), 0.25));
            verifier(k, "carrefour".into(), carrefour(k), 0.25);
            DECORS[k].iter().for_each(|d| verifier(k, format!("{:?}", d.m), d.p, 0.15));
        }
        for (l, plan) in PLANS.iter().enumerate() {
            let k = LIEUX[l].ile;
            for q in plan.passage.iter().copied().chain(plan.places[..places(l, NIVEAU_MAX)].iter().map(|p| p.p)) {
                verifier(k, format!("{}, place ou passage", LIEUX[l].nom), plan.centre + q, 0.2);
            }
            verifier(k, format!("{}, récolte", LIEUX[l].nom), plan.centre + plan.recolte, 0.2);
            for ob in plan.objets.iter().filter(|o| o.jeu != Jeu::Plane) {
                verifier(k, format!("{}, {:?}", LIEUX[l].nom, ob.m), plan.centre + ob.p, 0.1);
            }
        }
        assert!(fautes.is_empty(), "\n{}", fautes.join("\n"));
        for k in 0..NB_ILES {
            for m in (0..MOUILLAGES).map(|i| mouillage(k, i)) {
                assert!(bord_ile(k, m.x, m.z) > 0.35, "île {k} : le nuage touche l'île ({:.2})", bord_ile(k, m.x, m.z));
            }
        }
    }

    #[test]
    fn chacun_a_sa_place() {
        for (l, plan) in PLANS.iter().enumerate() {
            let nb = places(l, NIVEAU_MAX);
            for i in 0..nb {
                for j in 0..i {
                    let d = plan.places[i].p.a_plat(plan.places[j].p);
                    assert!(d > 0.82, "{} : places {j} et {i} trop serrées ({d:.2})", LIEUX[l].nom);
                }
            }
        }
    }

    #[test]
    fn chaque_niveau_se_voit() {
        for (l, plan) in PLANS.iter().enumerate() {
            for n in 1..=NIVEAU_MAX {
                let neuf = plan.objets.iter().any(|ob| ob.niveau == n) || places(l, n) > places(l, n - 1);
                assert!(neuf, "{} : rien de neuf au niveau {n}", LIEUX[l].nom);
            }
        }
    }
}
