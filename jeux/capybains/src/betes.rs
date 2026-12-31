//! Les invités : dix petites bêtes rondes, modelées en trois morceaux (corps, tête, patte) que le
//! jeu anime séparément. Elles regardent vers l'avant (+z) et mesurent environ une unité de haut.

use crate::maths::{Pose, V3, seuil, v3};
use crate::modeles::Mod;
use crate::pixels::Image;
use crate::sdf::{Maillage, Pt, boudin, cylindre, ellipsoide, mailler, normale, pave, pt, sphere};

const JOUE: u32 = 0xF8A3A3;

pub struct Bete {
    pub nom: &'static str,
    /// Ce qu'elle aime, pour le carnet des copains.
    pub mot: &'static str,
    pub corps: Mod,
    pub tete: Mod,
    pub patte: Mod,
    pub taille: f32,
    /// Attache de la tête sur le corps.
    pub cou: V3,
    /// Hanches : deux pour les bêtes debout, quatre pour les autres.
    pub hanches: &'static [V3],
    /// Œil droit : le point visé et la direction d'où on le voit (dans le repère de la tête).
    oeil: (V3, V3),
    bouche: Option<(Image, f32)>,
    /// Là où tient un yuzu.
    pub sommet: V3,
    /// Hauteur du corps cachée sous l'eau.
    pub tirant: f32,
}

const DEBOUT: &[V3] = &[v3(-0.13, 0.10, 0.06), v3(0.13, 0.10, 0.06)];
const DEVANT: V3 = v3(0.12, 0.0, 1.0);

pub const BETES: [Bete; 10] = [
    Bete {
        nom: "Capybara",
        mot: "Copain avec tout le monde, sans rien faire.",
        corps: Mod::CapybaraCorps,
        tete: Mod::CapybaraTete,
        patte: Mod::CapybaraPatte,
        taille: 1.0,
        cou: v3(0.0, 0.64, 0.27),
        hanches: &[v3(-0.18, 0.2, 0.18), v3(0.18, 0.2, 0.18), v3(-0.19, 0.2, -0.38), v3(0.19, 0.2, -0.38)],
        oeil: (v3(0.20, 0.19, 0.17), v3(0.78, 0.12, 0.62)),
        bouche: Some((Image::PetiteBouche, -0.02)),
        sommet: v3(0.0, 0.33, 0.06),
        tirant: 0.36,
    },
    Bete {
        nom: "Caneton",
        mot: "Flotte tout seul, et en est très fier.",
        corps: Mod::CanetonCorps,
        tete: Mod::CanetonTete,
        patte: Mod::CanetonPatte,
        taille: 0.82,
        cou: v3(0.0, 0.52, 0.10),
        hanches: DEBOUT,
        oeil: (v3(0.15, 0.24, 0.0), DEVANT),
        bouche: None,
        sommet: v3(0.0, 0.50, 0.03),
        tirant: 0.20,
    },
    Bete {
        nom: "Lapin",
        mot: "Écoute la vapeur avec ses grandes oreilles.",
        corps: Mod::LapinCorps,
        tete: Mod::LapinTete,
        patte: Mod::LapinPatte,
        taille: 0.94,
        cou: v3(0.0, 0.54, 0.02),
        hanches: DEBOUT,
        oeil: (v3(0.165, 0.21, 0.0), DEVANT),
        bouche: Some((Image::PetiteBouche, 0.115)),
        sommet: v3(0.0, 0.475, 0.12),
        tirant: 0.34,
    },
    Bete {
        nom: "Chat",
        mot: "N'aime pas l'eau. Sauf ici.",
        corps: Mod::ChatCorps,
        tete: Mod::ChatTete,
        patte: Mod::ChatPatte,
        taille: 0.94,
        cou: v3(0.0, 0.54, 0.02),
        hanches: DEBOUT,
        oeil: (v3(0.17, 0.21, 0.0), DEVANT),
        bouche: Some((Image::PetiteBouche, 0.12)),
        sommet: v3(0.0, 0.485, 0.03),
        tirant: 0.34,
    },
    Bete {
        nom: "Grenouille",
        mot: "Vient pour le thé, reste pour la mousse.",
        corps: Mod::GrenouilleCorps,
        tete: Mod::GrenouilleTete,
        patte: Mod::GrenouillePatte,
        taille: 0.88,
        cou: v3(0.0, 0.46, 0.03),
        hanches: &[v3(-0.17, 0.09, 0.08), v3(0.17, 0.09, 0.08)],
        oeil: (v3(0.195, 0.41, 0.05), v3(0.18, 0.05, 1.0)),
        bouche: Some((Image::Sourire, 0.17)),
        sommet: v3(0.0, 0.40, 0.02),
        tirant: 0.30,
    },
    Bete {
        nom: "Mouton",
        mot: "Un nuage qui aurait des pattes.",
        corps: Mod::MoutonCorps,
        tete: Mod::MoutonTete,
        patte: Mod::MoutonPatte,
        taille: 0.98,
        cou: v3(0.0, 0.60, 0.30),
        hanches: &[v3(-0.17, 0.2, 0.16), v3(0.17, 0.2, 0.16), v3(-0.17, 0.2, -0.30), v3(0.17, 0.2, -0.30)],
        oeil: (v3(0.115, 0.12, 0.05), v3(0.25, 0.05, 1.0)),
        bouche: Some((Image::PetiteBouche, 0.025)),
        sommet: v3(0.0, 0.395, 0.04),
        tirant: 0.36,
    },
    Bete {
        nom: "Axolotl",
        mot: "Sourit tout le temps, même en dormant.",
        corps: Mod::AxolotlCorps,
        tete: Mod::AxolotlTete,
        patte: Mod::AxolotlPatte,
        taille: 0.9,
        cou: v3(0.0, 0.46, 0.05),
        hanches: DEBOUT,
        oeil: (v3(0.225, 0.22, 0.0), v3(0.2, 0.05, 1.0)),
        bouche: Some((Image::Sourire, 0.16)),
        sommet: v3(0.0, 0.455, 0.04),
        tirant: 0.30,
    },
    Bete {
        nom: "Pingouin",
        mot: "A traversé la banquise pour un bain chaud.",
        corps: Mod::PingouinCorps,
        tete: Mod::PingouinTete,
        patte: Mod::PingouinPatte,
        taille: 0.9,
        cou: v3(0.0, 0.60, 0.02),
        hanches: DEBOUT,
        oeil: (v3(0.125, 0.225, 0.0), DEVANT),
        bouche: None,
        sommet: v3(0.0, 0.49, 0.02),
        tirant: 0.36,
    },
    Bete {
        nom: "Panda",
        mot: "Dort déjà. Ne pas déranger.",
        corps: Mod::PandaCorps,
        tete: Mod::PandaTete,
        patte: Mod::PandaPatte,
        taille: 1.02,
        cou: v3(0.0, 0.55, 0.02),
        hanches: DEBOUT,
        oeil: (v3(0.16, 0.215, 0.0), DEVANT),
        bouche: Some((Image::PetiteBouche, 0.11)),
        sommet: v3(0.0, 0.495, 0.03),
        tirant: 0.36,
    },
    Bete {
        nom: "Renard",
        mot: "Fait un vœu à chaque lanterne.",
        corps: Mod::RenardCorps,
        tete: Mod::RenardTete,
        patte: Mod::RenardPatte,
        taille: 0.94,
        cou: v3(0.0, 0.54, 0.02),
        hanches: DEBOUT,
        oeil: (v3(0.165, 0.215, 0.0), DEVANT),
        bouche: None,
        sommet: v3(0.0, 0.475, 0.02),
        tirant: 0.34,
    },
];

/// Où dessiner les yeux et la bouche d'une bête, calculé en cherchant la surface de sa tête.
#[derive(Clone, Copy)]
pub struct Visage {
    pub yeux: [Pose; 2],
    pub bouche: Option<(Image, Pose)>,
}

impl Bete {
    pub fn visage(&self) -> Visage {
        let tete = forme_tete(self.tete);
        let (vise, dir) = self.oeil;
        let (p, n) = surface(&tete, vise, dir.unitaire());
        // Le regard se tourne un peu vers l'avant : plus attentif, plus mignon.
        let n = (n * 0.55 + dir.unitaire() * 0.45).unitaire();
        let gauche = |v: V3| v3(-v.x, v.y, v.z);
        Visage {
            yeux: [Pose::sur(gauche(p), gauche(n)), Pose::sur(p, n)],
            bouche: self.bouche.map(|(m, y)| {
                let (p, n) = surface(&tete, v3(0.0, y, 0.0), v3(0.0, 0.0, 1.0));
                (m, Pose::sur(p, v3(0.0, n.y * 0.6, n.z).unitaire()))
            }),
        }
    }
}

/// Premier point de la forme rencontré en venant de `dir`, et sa normale.
fn surface(f: &dyn Fn(V3) -> Pt, vise: V3, dir: V3) -> (V3, V3) {
    let mut p = vise + dir * 1.2;
    for _ in 0..60 {
        let d = f(p).d;
        if d < 0.0005 {
            break;
        }
        p -= dir * (d * 0.8);
    }
    (p, normale(f, p, 0.01))
}

fn forme_tete(m: Mod) -> impl Fn(V3) -> Pt {
    match m {
        Mod::CapybaraTete => capybara_tete,
        Mod::CanetonTete => caneton_tete,
        Mod::LapinTete => lapin_tete,
        Mod::ChatTete => chat_tete,
        Mod::GrenouilleTete => grenouille_tete,
        Mod::MoutonTete => mouton_tete,
        Mod::AxolotlTete => axolotl_tete,
        Mod::PingouinTete => pingouin_tete,
        Mod::PandaTete => panda_tete,
        _ => renard_tete,
    }
}

// ---------- Maillages ----------

pub fn corps(f: fn(V3) -> Pt) -> Maillage {
    mailler(v3(-0.55, 0.02, -0.85), v3(0.55, 1.0, 0.55), 0.045, Some(0.0), &f)
}

pub fn tete(f: fn(V3) -> Pt) -> Maillage {
    mailler(v3(-0.75, -0.22, -0.42), v3(0.75, 0.98, 0.62), 0.030, None, &f)
}

pub fn patte(f: fn(V3) -> Pt) -> Maillage {
    mailler(v3(-0.2, -0.25, -0.2), v3(0.2, 0.15, 0.25), 0.04, None, &f)
}

// ---------- Capybara ----------

const CAPY: u32 = 0xF4C99E;

pub fn capybara_corps(p: V3) -> Pt {
    pt(pave(p - v3(0.0, 0.46, -0.10), v3(0.325, 0.29, 0.46), 0.27), CAPY)
        .fondu(pt(ellipsoide(p - v3(0.0, 0.49, -0.28), v3(0.35, 0.31, 0.33)), CAPY), 0.12)
        .peint(1.0 - seuil(0.20, 0.40, p.y), 0xFDE8CE)
}

pub fn capybara_tete(p: V3) -> Pt {
    let m = p.miroir();
    pt(pave(p - v3(0.0, 0.13, 0.06), v3(0.245, 0.21, 0.25), 0.18), CAPY)
        .fondu(pt(pave(p - v3(0.0, 0.065, 0.30), v3(0.20, 0.16, 0.18), 0.135), 0xEAB88C), 0.10)
        .peint(seuil(0.38, 0.46, p.z) * seuil(0.08, 0.13, p.y), 0xCB9276)
        .ou(pt(ellipsoide(m - v3(0.062, 0.135, 0.472), v3(0.026, 0.018, 0.016)), 0x7A5953))
        .fondu(pt(ellipsoide(m - v3(0.165, 0.32, -0.04), v3(0.072, 0.082, 0.045)), 0xE3B189), 0.03)
        .tache(m, v3(0.168, 0.33, 0.01), 0.06, 0xF1BFB0, 0.9)
        .tache(m, v3(0.225, 0.045, 0.28), 0.12, JOUE, 0.7)
}

pub fn capybara_patte(p: V3) -> Pt {
    pt(boudin(p, V3::ZERO, v3(0.0, -0.12, 0.01), 0.10, 0.082), 0xE8B98F)
}

// ---------- Caneton ----------

const CANETON: u32 = 0xFFE59B;

pub fn caneton_corps(p: V3) -> Pt {
    let m = p.miroir();
    pt(ellipsoide(p - v3(0.0, 0.36, -0.02), v3(0.31, 0.27, 0.35)), CANETON)
        .fondu(pt(boudin(p, v3(0.0, 0.42, -0.26), v3(0.0, 0.58, -0.45), 0.13, 0.035), CANETON), 0.10)
        .fondu(pt(ellipsoide((m - v3(0.29, 0.38, -0.06)).tourne_x(0.35), v3(0.065, 0.13, 0.21)), 0xFBD67E), 0.035)
        .peint(1.0 - seuil(0.12, 0.34, p.y), 0xFFF3CF)
}

pub fn caneton_tete(p: V3) -> Pt {
    let m = p.miroir();
    pt(ellipsoide(p - v3(0.0, 0.22, 0.02), v3(0.295, 0.275, 0.28)), CANETON)
        // Trois petites mèches.
        .fondu(pt(boudin(p, v3(0.0, 0.47, 0.0), v3(0.0, 0.59, -0.05), 0.045, 0.02), CANETON), 0.04)
        .fondu(pt(boudin(m, v3(0.02, 0.47, 0.0), v3(0.075, 0.555, -0.03), 0.035, 0.016), CANETON), 0.03)
        // Bec : deux petites galettes.
        .ou(pt(ellipsoide(p - v3(0.0, 0.175, 0.31), v3(0.105, 0.040, 0.10)), 0xFBB37F))
        .ou(pt(ellipsoide(p - v3(0.0, 0.140, 0.29), v3(0.078, 0.030, 0.08)), 0xF3A06E))
        .tache(m, v3(0.215, 0.135, 0.20), 0.105, JOUE, 0.8)
}

pub fn caneton_patte(p: V3) -> Pt {
    palme(p, 0xFBB37F)
}

/// Pied plat, pour les bêtes debout.
fn palme(p: V3, couleur: u32) -> Pt {
    pt(ellipsoide(p - v3(0.0, -0.055, 0.045), v3(0.105, 0.052, 0.135)), couleur)
        .fondu(pt(boudin(p, v3(0.0, 0.03, 0.0), v3(0.0, -0.04, 0.0), 0.055, 0.06), couleur), 0.04)
}

// ---------- Lapin ----------

const LAPIN: u32 = 0xFFF5EE;

/// Corps commun aux bêtes debout : une poire et deux petits bras posés devant.
fn poire(p: V3, couleur: u32, ventre: u32) -> Pt {
    let m = p.miroir();
    pt(ellipsoide(p - v3(0.0, 0.34, 0.0), v3(0.285, 0.30, 0.27)), couleur)
        .tache(p, v3(0.0, 0.32, 0.30), 0.27, ventre, 1.0)
        .fondu(pt(boudin(m, v3(0.23, 0.47, 0.06), v3(0.20, 0.33, 0.24), 0.068, 0.062), couleur), 0.035)
}

pub fn lapin_corps(p: V3) -> Pt {
    poire(p, LAPIN, 0xFFFFFF)
        .fondu(pt(sphere(p - v3(0.0, 0.26, -0.29), 0.105), 0xFFFFFF), 0.03)
}

pub fn lapin_tete(p: V3) -> Pt {
    let m = p.miroir();
    // L'oreille droite reste dressée, la gauche se casse un peu.
    let dressee = pt(boudin(p, v3(0.12, 0.42, -0.02), v3(0.17, 0.86, -0.06), 0.075, 0.072), LAPIN)
        .tache(p, v3(0.155, 0.66, 0.06), 0.15, 0xFBC4CC, 0.95);
    let pliee = pt(boudin(p, v3(-0.12, 0.42, -0.02), v3(-0.19, 0.72, -0.04), 0.075, 0.075), LAPIN)
        .fondu(pt(boudin(p, v3(-0.19, 0.72, -0.04), v3(-0.35, 0.68, 0.06), 0.075, 0.062), LAPIN), 0.05)
        .tache(p, v3(-0.165, 0.60, 0.05), 0.13, 0xFBC4CC, 0.95);
    pt(ellipsoide(p - v3(0.0, 0.21, 0.03), v3(0.325, 0.275, 0.285)), LAPIN)
        .fondu(pt(sphere(m - v3(0.085, 0.12, 0.215), 0.095), LAPIN), 0.09)
        .fondu(dressee, 0.05)
        .fondu(pliee, 0.05)
        .ou(pt(ellipsoide(p - v3(0.0, 0.168, 0.318), v3(0.030, 0.021, 0.02)), 0xF294A4))
        .tache(m, v3(0.235, 0.115, 0.22), 0.11, JOUE, 0.75)
}

pub fn lapin_patte(p: V3) -> Pt {
    palme(p, LAPIN)
}

// ---------- Chat ----------

const CHAT: u32 = 0xFFE6C8;
const TIGRE: u32 = 0xF6BE8E;

pub fn chat_corps(p: V3) -> Pt {
    let queue = pt(boudin(p, v3(0.02, 0.20, -0.22), v3(0.17, 0.30, -0.44), 0.062, 0.060), CHAT)
        .fondu(pt(boudin(p, v3(0.17, 0.30, -0.44), v3(0.17, 0.60, -0.50), 0.060, 0.058), CHAT), 0.03)
        .peint(seuil(0.50, 0.54, p.y), TIGRE);
    let dos = seuil(0.02, 0.14, -p.z) * (1.0 - seuil(0.030, 0.050, ((p.y + 0.02).rem_euclid(0.14) - 0.07).abs()));
    poire(p, CHAT, 0xFFFAF2).peint(dos * 0.85, TIGRE).fondu(queue, 0.05)
}

pub fn chat_tete(p: V3) -> Pt {
    let m = p.miroir();
    let front = seuil(0.32, 0.37, p.y) * (1.0 - seuil(0.022, 0.034, ((m.x + 0.045).rem_euclid(0.09) - 0.045).abs()));
    pt(ellipsoide(p - v3(0.0, 0.21, 0.02), v3(0.335, 0.27, 0.285)), CHAT)
        .peint(front * (1.0 - seuil(0.12, 0.15, m.x)), TIGRE)
        .fondu(pt(boudin(m, v3(0.205, 0.37, 0.0), v3(0.265, 0.545, -0.01), 0.108, 0.034), TIGRE), 0.05)
        .tache(m, v3(0.225, 0.44, 0.085), 0.085, 0xFBC4CC, 1.0)
        .fondu(pt(sphere(m - v3(0.065, 0.125, 0.235), 0.075), 0xFFFAF2), 0.06)
        .ou(pt(ellipsoide(p - v3(0.0, 0.168, 0.312), v3(0.028, 0.019, 0.018)), 0xF294A4))
        .tache(m, v3(0.245, 0.115, 0.20), 0.105, JOUE, 0.7)
}

pub fn chat_patte(p: V3) -> Pt {
    palme(p, 0xFFFAF2)
}

// ---------- Grenouille ----------

const GRENOUILLE: u32 = 0xC3E8B2;

pub fn grenouille_corps(p: V3) -> Pt {
    let m = p.miroir();
    pt(ellipsoide(p - v3(0.0, 0.30, 0.0), v3(0.315, 0.27, 0.28)), GRENOUILLE)
        .fondu(pt(ellipsoide(m - v3(0.24, 0.15, 0.06), v3(0.13, 0.12, 0.19)), GRENOUILLE), 0.06)
        .tache(p, v3(0.0, 0.27, 0.30), 0.27, 0xFBFBE4, 1.0)
        .fondu(pt(boudin(m, v3(0.24, 0.40, 0.08), v3(0.17, 0.27, 0.27), 0.062, 0.058), GRENOUILLE), 0.035)
}

pub fn grenouille_tete(p: V3) -> Pt {
    let m = p.miroir();
    pt(ellipsoide(p - v3(0.0, 0.18, 0.02), v3(0.36, 0.225, 0.285)), GRENOUILLE)
        .fondu(pt(sphere(m - v3(0.19, 0.39, 0.03), 0.125), GRENOUILLE), 0.06)
        .peint(1.0 - seuil(0.05, 0.12, p.y), 0xFBFBE4)
        .tache(m, v3(0.265, 0.16, 0.20), 0.115, JOUE, 0.75)
}

pub fn grenouille_patte(p: V3) -> Pt {
    palme(p, 0xAEDD9F)
}

// ---------- Mouton ----------

const LAINE: u32 = 0xFFFAF3;
const PEAU: u32 = 0xE8CBBE;

/// Toison : des petites boules réparties sur une ellipse.
fn toison(p: V3, centre: V3, r: V3, nombre: usize, boule: f32) -> f32 {
    let q = p - centre;
    let mut d = ellipsoide(q, r);
    for i in 0..nombre {
        let y = 1.0 - 2.0 * (i as f32 + 0.5) / nombre as f32;
        let (s, c) = (i as f32 * 2.399_963).sin_cos();
        let rayon = (1.0 - y * y).sqrt();
        d = d.min(sphere(q - v3(s * rayon * r.x, y * r.y, c * rayon * r.z) * 0.92, boule));
    }
    d
}

pub fn mouton_corps(p: V3) -> Pt {
    pt(toison(p, v3(0.0, 0.48, -0.08), v3(0.30, 0.27, 0.38), 26, 0.135), LAINE)
        .fondu(pt(sphere(p - v3(0.0, 0.52, -0.52), 0.09), LAINE), 0.03)
}

pub fn mouton_tete(p: V3) -> Pt {
    let m = p.miroir();
    let oreille = (m - v3(0.235, 0.15, 0.0)).tourne_z(0.45);
    pt(ellipsoide(p - v3(0.0, 0.10, 0.09), v3(0.195, 0.215, 0.20)), PEAU)
        .fondu(pt(ellipsoide(oreille, v3(0.115, 0.055, 0.04)), PEAU), 0.03)
        .tache(oreille, v3(0.02, 0.0, 0.04), 0.08, 0xF7BDB9, 0.8)
        .ou(pt(toison(p, v3(0.0, 0.27, 0.0), v3(0.15, 0.085, 0.13), 14, 0.082), LAINE))
        .tache(m, v3(0.15, 0.045, 0.22), 0.09, JOUE, 0.75)
}

pub fn mouton_patte(p: V3) -> Pt {
    pt(boudin(p, V3::ZERO, v3(0.0, -0.13, 0.01), 0.075, 0.068), 0xD9B7AB)
}

// ---------- Axolotl ----------

const AXOLOTL: u32 = 0xFDCFD6;

pub fn axolotl_corps(p: V3) -> Pt {
    let nageoire = ellipsoide(p - v3(0.0, 0.34, -0.42), v3(0.035, 0.17, 0.30));
    poire(p - v3(0.0, -0.04, 0.0), AXOLOTL, 0xFFF0EE)
        .fondu(pt(boudin(p, v3(0.0, 0.24, -0.16), v3(0.0, 0.32, -0.62), 0.15, 0.045), AXOLOTL), 0.08)
        .fondu(pt(nageoire, 0xF6A9BA), 0.03)
}

pub fn axolotl_tete(p: V3) -> Pt {
    let m = p.miroir();
    let mut f = pt(ellipsoide(p - v3(0.0, 0.20, 0.03), v3(0.385, 0.25, 0.285)), AXOLOTL);
    // Trois branchies en éventail de chaque côté.
    for (bout, base) in [(v3(0.50, 0.55, -0.12), 0.31), (v3(0.62, 0.37, -0.12), 0.23), (v3(0.56, 0.17, -0.10), 0.14)] {
        let pied = v3(0.29, base, -0.04);
        f = f.fondu(pt(boudin(m, pied, bout, 0.050, 0.036), 0xF28FA8), 0.025);
        for t in [0.45, 0.72, 0.98] {
            f = f.fondu(pt(sphere(m - pied.vers(bout, t), 0.056), 0xF59DB3), 0.015);
        }
    }
    f.tache(m, v3(0.285, 0.125, 0.20), 0.11, JOUE, 0.8)
}

pub fn axolotl_patte(p: V3) -> Pt {
    palme(p, 0xF9BECA)
}

// ---------- Pingouin ----------

const PINGOUIN: u32 = 0xA9BCE6;

pub fn pingouin_corps(p: V3) -> Pt {
    let m = p.miroir();
    pt(ellipsoide(p - v3(0.0, 0.38, 0.0), v3(0.30, 0.345, 0.28)), PINGOUIN)
        .tache(p, v3(0.0, 0.33, 0.33), 0.36, 0xFFFDF8, 1.0)
        .fondu(pt(ellipsoide((m - v3(0.31, 0.42, 0.0)).tourne_z(-0.35), v3(0.05, 0.19, 0.10)), 0x98ACDC), 0.03)
        .fondu(pt(boudin(p, v3(0.0, 0.14, -0.22), v3(0.0, 0.08, -0.36), 0.08, 0.03), PINGOUIN), 0.05)
}

pub fn pingouin_tete(p: V3) -> Pt {
    let m = p.miroir();
    // Masque blanc en forme de cœur autour des yeux.
    let masque = (m.x - 0.105).hypot(p.y - 0.225);
    pt(ellipsoide(p - v3(0.0, 0.21, 0.02), v3(0.295, 0.275, 0.28)), PINGOUIN)
        .peint((1.0 - seuil(0.120, 0.180, masque)) * seuil(0.0, 0.10, p.z), 0xFFFDF8)
        .peint((1.0 - seuil(0.10, 0.14, p.y)) * seuil(0.05, 0.14, p.z), 0xFFFDF8)
        .ou(pt(boudin(p, v3(0.0, 0.165, 0.27), v3(0.0, 0.150, 0.37), 0.052, 0.020), 0xFBB37F))
        .tache(m, v3(0.205, 0.125, 0.20), 0.09, JOUE, 0.8)
}

pub fn pingouin_patte(p: V3) -> Pt {
    palme(p, 0xFBB37F)
}

// ---------- Panda ----------

const PANDA: u32 = 0xFFFBF6;
const MAUVE: u32 = 0xA99CB8;

pub fn panda_corps(p: V3) -> Pt {
    let m = p.miroir();
    let bras = boudin(m, v3(0.25, 0.50, 0.04), v3(0.20, 0.33, 0.25), 0.082, 0.075);
    pt(ellipsoide(p - v3(0.0, 0.34, 0.0), v3(0.315, 0.31, 0.29)), PANDA)
        .peint(seuil(0.44, 0.52, p.y), MAUVE)
        .fondu(pt(bras, MAUVE), 0.03)
        .fondu(pt(sphere(p - v3(0.0, 0.22, -0.29), 0.07), MAUVE), 0.02)
}

pub fn panda_tete(p: V3) -> Pt {
    let m = p.miroir();
    let tour = (m - v3(0.165, 0.205, 0.0)).tourne_z(0.5);
    let cerne = v3(tour.x / 0.082, tour.y / 0.105, 0.0).norme();
    pt(ellipsoide(p - v3(0.0, 0.21, 0.02), v3(0.345, 0.285, 0.295)), PANDA)
        .peint((1.0 - seuil(0.72, 1.12, cerne)) * seuil(0.05, 0.12, p.z), MAUVE)
        .fondu(pt(sphere(m - v3(0.255, 0.435, -0.02), 0.105), MAUVE), 0.02)
        .fondu(pt(sphere(p - v3(0.0, 0.135, 0.235), 0.095), PANDA), 0.07)
        .ou(pt(ellipsoide(p - v3(0.0, 0.165, 0.325), v3(0.034, 0.023, 0.02)), 0x7D7089))
        .tache(m, v3(0.262, 0.09, 0.20), 0.10, JOUE, 0.75)
}

pub fn panda_patte(p: V3) -> Pt {
    palme(p, MAUVE)
}

// ---------- Renard ----------

const RENARD: u32 = 0xFFCBA4;
const RENARD_CLAIR: u32 = 0xFFF8EE;

pub fn renard_corps(p: V3) -> Pt {
    let queue = pt(boudin(p, v3(0.0, 0.22, -0.20), v3(0.05, 0.36, -0.44), 0.075, 0.150), RENARD)
        .fondu(pt(boudin(p, v3(0.05, 0.36, -0.44), v3(0.07, 0.68, -0.52), 0.150, 0.045), RENARD), 0.06)
        .peint(seuil(0.52, 0.57, p.y), RENARD_CLAIR);
    poire(p, RENARD, RENARD_CLAIR).fondu(queue, 0.05)
}

pub fn renard_tete(p: V3) -> Pt {
    let m = p.miroir();
    // Joues claires qui remontent vers l'extérieur, comme un masque.
    let clair = seuil(-0.02, 0.05, 0.13 + m.x * 0.42 - p.y) * seuil(-0.02, 0.08, p.z);
    let oreille = pt(boudin(m, v3(0.195, 0.36, 0.0), v3(0.27, 0.60, -0.02), 0.115, 0.032), RENARD)
        .peint(seuil(0.50, 0.55, p.y), 0xB08E90);
    pt(ellipsoide(p - v3(0.0, 0.205, 0.0), v3(0.33, 0.26, 0.275)), RENARD)
        .fondu(pt(boudin(p, v3(0.0, 0.15, 0.17), v3(0.0, 0.125, 0.36), 0.125, 0.042), RENARD), 0.08)
        .peint(clair, RENARD_CLAIR)
        .fondu(oreille, 0.05)
        .tache(m, v3(0.222, 0.43, 0.09), 0.085, 0xFFEFE2, 1.0)
        .ou(pt(ellipsoide(p - v3(0.0, 0.150, 0.392), v3(0.036, 0.028, 0.028)), 0x85696F))
        .tache(m, v3(0.225, 0.095, 0.20), 0.10, JOUE, 0.65)
}

pub fn renard_patte(p: V3) -> Pt {
    palme(p, 0xB08E90)
}

// ---------- Ce que les bêtes portent sur la tête ----------

/// Serviette pliée en trois, rayée de rose.
pub fn serviette(p: V3) -> Pt {
    let raie = 1.0 - seuil(0.018, 0.03, (p.x.abs() - 0.11).abs());
    pt(pave(p - v3(0.0, 0.035, 0.0), v3(0.17, 0.035, 0.115), 0.03), 0xFFFDF9)
        .ou(pt(pave(p - v3(0.0, 0.095, 0.0), v3(0.165, 0.032, 0.11), 0.028), 0xFFFDF9))
        .peint(raie, 0xF9B9C4)
}

/// Yuzu : une petite orange cabossée avec sa feuille. Aussi la monnaie du jeu.
pub fn yuzu(p: V3) -> Pt {
    let feuille = (p - v3(0.085, 0.300, 0.0)).tourne_z(-0.30);
    pt(ellipsoide(p - v3(0.0, 0.140, 0.0), v3(0.152, 0.143, 0.152)), 0xFFDB6E)
        .fondu(pt(sphere(p - v3(0.0, 0.262, 0.0), 0.030), 0xF6D27A), 0.05)
        .tache(p, v3(-0.07, 0.24, 0.09), 0.13, 0xFFEFB4, 0.8)
        .ou(pt(boudin(p, v3(0.0, 0.27, 0.0), v3(0.01, 0.315, 0.0), 0.017, 0.014), 0xB99776))
        .ou(pt(ellipsoide(feuille, v3(0.095, 0.020, 0.050)), 0xA9DCA3))
}

/// Fraise : la coiffe des baigneurs de l'île rose.
pub fn fraise(p: V3) -> Pt {
    let r = p.x.hypot(p.z);
    let a = p.z.atan2(p.x);
    // Petits grains en quinconce.
    let rang = (p.y / 0.075).floor();
    let tour = (a / 0.9 + 0.5 * rang.rem_euclid(2.0)).rem_euclid(1.0) - 0.5;
    let grain = ((p.y / 0.075).rem_euclid(1.0) - 0.5).hypot(tour * r / 0.1);
    let feuilles = ellipsoide(p - v3(0.0, 0.285, 0.0), v3(0.13 + 0.035 * (a * 5.0).cos(), 0.022, 0.13 + 0.035 * (a * 5.0).cos()));
    pt(boudin(p, v3(0.0, 0.17, 0.0), v3(0.0, 0.065, 0.0), 0.135, 0.062), 0xF78FA0)
        .peint(1.0 - seuil(0.14, 0.24, grain), 0xFFE9B8)
        .ou(pt(feuilles, 0xA6D9A0))
        .ou(pt(boudin(p, v3(0.0, 0.29, 0.0), v3(0.02, 0.34, 0.0), 0.017, 0.014), 0x94C98F))
}

/// Mochi vert avec sa petite feuille.
pub fn mochi(p: V3) -> Pt {
    pt(ellipsoide(p - v3(0.0, 0.085, 0.0), v3(0.145, 0.095, 0.145)), 0xD8EBB4)
        .peint(1.0 - seuil(0.015, 0.05, p.y), 0xF6EFD9)
        .ou(pt(ellipsoide((p - v3(0.03, 0.185, 0.0)).tourne_z(-0.25), v3(0.085, 0.016, 0.045)), 0x9CCB87))
}

/// Brin de lavande noué.
pub fn brin(p: V3) -> Pt {
    let mut f = pt(boudin(p, v3(-0.17, 0.04, 0.0), v3(0.0, 0.045, 0.0), 0.017, 0.017), 0xA5CFA0);
    for i in 0..5 {
        let x = 0.02 + i as f32 * 0.048;
        let r = 0.052 - i as f32 * 0.006;
        f = f.fondu(pt(sphere(p - v3(x, 0.05, 0.022 * if i % 2 == 0 { 1.0 } else { -1.0 }), r), 0xBBA3EA), 0.012);
    }
    f.ou(pt(cylindre((p - v3(-0.06, 0.043, 0.0)).tourne_z(std::f32::consts::FRAC_PI_2), 0.03, 0.02, 0.01), 0xFBC4CC))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visages_bien_places() {
        for b in &BETES {
            let v = b.visage();
            let (g, d) = (v.yeux[0].origine(), v.yeux[1].origine());
            assert!((g.x + d.x).abs() < 1e-4 && d.x > 0.08, "{} : yeux non symétriques", b.nom);
            assert!(d.z > 0.0, "{} : l'œil est derrière la tête ({d:?})", b.nom);
            assert!(forme_tete(b.tete)(d).d.abs() < 0.01, "{} : l'œil flotte ({d:?})", b.nom);
            if let Some((_, p)) = v.bouche {
                assert!(p.origine().z > 0.15, "{} : bouche mal placée", b.nom);
            }
        }
    }
}
