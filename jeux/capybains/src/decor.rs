//! Le décor : cinq îles « macaron » (une par parfum), leurs bains, leurs coins de repos et la verdure.
//! Tout est posé sur le sol, à y = 0.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::maths::{V3, entre, seuil, semis, v3};
use crate::sdf::{
    Maillage, Pt, anneau, boudin, coeur, cylindre, ellipsoide, etoile, galette, mailler, melange, pave, pt, rvb, sphere,
    tube,
};

const BLANC: u32 = 0xFFFCF8;
const CREME: u32 = 0xFFF4E4;
const ROSE: u32 = 0xFBC6CF;
const ROSE_VIF: u32 = 0xF7A3B3;
const PECHE: u32 = 0xFCD2B4;
const JAUNE: u32 = 0xFFE39A;
const FEUILLE: u32 = 0xA4D6A2;
const LILAS: u32 = 0xDCCBF5;
const LILAS_VIF: u32 = 0xBFA6EC;
const PERVENCHE: u32 = 0xBFCBF6;
const BOIS: u32 = 0xEBC9A4;
const BOIS_SOMBRE: u32 = 0xD3A985;
const LUMIERE: u32 = 0xFFE7B5;

/// Objet posé au sol, dans une boîte centrée de demi-largeur `l`, haute de `h` et profonde de 2 × `p`.
pub fn pose(l: f32, h: f32, p: f32, pas: f32, f: impl Fn(V3) -> Pt) -> Maillage {
    mailler(v3(-l, -0.12, -p), v3(l, h, p), pas, Some(0.0), &f)
}

/// Objet suspendu ou flottant : pas de sol sous lui.
pub fn suspendu(min: V3, max: V3, pas: f32, f: impl Fn(V3) -> Pt) -> Maillage {
    mailler(min, max, pas, None, &f)
}

/// Bande peinte entre `a` et `b`, aux bords à peine flous.
fn bande(a: f32, b: f32, x: f32) -> f32 {
    seuil(a - 0.02, a + 0.02, x) * (1.0 - seuil(b - 0.02, b + 0.02, x))
}

// ---------- Îles ----------

struct Parfum {
    glacage: u32,
    clair: u32,
    biscuit: u32,
    creme: u32,
    confiture: u32,
    graine: f32,
}

/// Yuzu, fraise, matcha, lavande, lune.
const PARFUMS: [Parfum; 5] = [
    Parfum { glacage: 0xD3EDBB, clair: 0xE4F5CC, biscuit: 0xFBE3BC, creme: 0xFFFBF0, confiture: 0xFFD689, graine: 0.4 },
    Parfum { glacage: 0xFBCDD5, clair: 0xFFE0E3, biscuit: 0xFDE6D3, creme: 0xFFFDF8, confiture: 0xF7A9B8, graine: 1.9 },
    Parfum { glacage: 0xC8E0A8, clair: 0xDBECBE, biscuit: 0xEFD7BE, creme: 0xFFF9EC, confiture: 0xD8B596, graine: 3.1 },
    Parfum { glacage: 0xDCCCF4, clair: 0xEBE0FB, biscuit: 0xF6E3EC, creme: 0xFFFDFB, confiture: 0xC5AEEA, graine: 4.6 },
    Parfum { glacage: 0xC6D3F7, clair: 0xDCE5FD, biscuit: 0xE4E0FA, creme: 0xFFFDF6, confiture: 0xFFE7A8, graine: 5.7 },
];

/// Demi-largeur et demi-profondeur d'une île.
pub const DEMI_ILE: (f32, f32) = (3.8, 3.3);

/// Distance signée au bord de l'île, vue du dessus (négative sur l'île).
pub fn bord_ile(k: usize, x: f32, z: f32) -> f32 {
    let g = PARFUMS[k].graine;
    let a = z.atan2(x);
    let ondule = 1.0 + 0.026 * (3.0 * a + g).sin() + 0.020 * (5.0 * a + 2.1 * g).sin();
    let r = ((x / DEMI_ILE.0).abs().powf(2.5) + (z / DEMI_ILE.1).abs().powf(2.5)).powf(0.4) / ondule;
    (r - 1.0) * DEMI_ILE.1
}

pub fn ile(k: usize) -> Maillage {
    let f = &PARFUMS[k];
    let g = f.graine;
    mailler(v3(-4.25, -2.0, -3.75), v3(4.25, 0.12, 3.75), 0.112, None, &|p| {
        let d2 = bord_ile(k, p.x, p.z);
        let a = p.z.atan2(p.x);
        // Le glaçage dégouline sur le biscuit.
        let coulure = 0.42 + 0.15 * (a * 13.0 + g).sin() + 0.10 * (a * 7.0 + 1.7 * g).sin() + 0.05 * (a * 23.0).sin();
        let nuance = 0.5 + 0.5 * ((p.x * 1.1 + g).sin() * (p.z * 1.3 - g).cos() + 0.4 * (p.x * 2.7 - p.z * 2.1).sin());
        let glacage = pt(galette(d2, p.y + coulure * 0.5, coulure * 0.5, 0.21), f.glacage)
            .peint(seuil(-0.10, 0.0, p.y) * seuil(0.35, 0.9, nuance) * 0.8, f.clair);
        let retrait = 0.13 + 0.75 * ((-p.y - 0.65) / 1.15).max(0.0).powi(2);
        let couche = p.y + 0.035 * (a * 8.0 + g).sin();
        let biscuit = pt(galette(d2 + retrait, p.y + 1.0, 0.86, 0.34), f.biscuit)
            .peint(bande(-1.06, -0.84, couche), f.creme)
            .peint(bande(-1.20, -1.06, couche), f.confiture);
        glacage.ou(biscuit)
    })
}

// ---------- Nuages ----------

fn nuage(p: V3, boules: &[(f32, f32, f32, f32)]) -> Pt {
    let mut f = pt(f32::MAX, 0xFFFFFF);
    for (x, y, z, r) in boules {
        f = f.fondu(pt(sphere(p - v3(*x, *y, *z), *r), 0xFFFFFF), 0.16);
    }
    // Dessous aplati et à peine rosé.
    f.creuse(p.y + 0.18, 0.25).peint((1.0 - seuil(-0.1, 0.5, p.y)) * 0.55, 0xFFEAF0)
}

pub fn gros_nuage() -> Maillage {
    let b = [
        (0.0, 0.42, 0.0, 0.78),
        (-0.85, 0.22, 0.10, 0.55),
        (0.88, 0.25, 0.05, 0.60),
        (0.38, 0.30, 0.48, 0.48),
        (-0.42, 0.26, 0.45, 0.46),
        (1.45, 0.08, 0.0, 0.34),
        (-1.40, 0.06, 0.05, 0.32),
        (0.30, 0.60, -0.30, 0.55),
    ];
    suspendu(v3(-1.95, -0.4, -1.1), v3(2.0, 1.4, 1.2), 0.10, |p| nuage(p, &b))
}

pub fn petit_nuage() -> Maillage {
    let b = [(0.0, 0.22, 0.0, 0.46), (-0.48, 0.10, 0.06, 0.32), (0.50, 0.12, 0.04, 0.34), (0.12, 0.14, 0.30, 0.30)];
    suspendu(v3(-0.95, -0.35, -0.6), v3(1.0, 0.8, 0.75), 0.065, |p| nuage(p, &b))
}

/// Nuage-barque : les invités s'y tiennent debout (à y = 0).
pub fn barque() -> Maillage {
    let b = [
        (0.0, -0.30, 0.0, 0.42),
        (-0.42, -0.24, 0.05, 0.30),
        (0.42, -0.24, 0.05, 0.30),
        (0.0, -0.22, -0.40, 0.32),
        (0.22, -0.26, 0.36, 0.29),
        (-0.24, -0.25, 0.34, 0.27),
    ];
    suspendu(v3(-0.85, -0.85, -0.85), v3(0.85, 0.25, 0.8), 0.062, |p| {
        let mut f = pt(f32::MAX, 0xFFFFFF);
        for (x, y, z, r) in b {
            f = f.fondu(pt(sphere(p - v3(x, y, z), r), 0xFFFFFF), 0.14);
        }
        f.peint((1.0 - seuil(-0.7, -0.15, p.y)) * 0.6, 0xFFE6EE)
    })
}

// ---------- Verdure ----------

/// Feuillage en boules : clair au sommet, plus soutenu dessous.
fn feuillage(p: V3, boules: &[(f32, f32, f32, f32)], clair: u32, fonce: u32) -> Pt {
    let mut d = f32::MAX;
    let (mut bas, mut haut) = (f32::MAX, f32::MIN);
    for (x, y, z, r) in boules {
        d = pt(d, 0).fondu(pt(sphere(p - v3(*x, *y, *z), *r), 0), 0.12).d;
        bas = bas.min(y - r);
        haut = haut.max(y + r);
    }
    // Petites bosses, comme des touffes de feuilles.
    let bosses = (p.x * 9.0).sin() * (p.y * 9.0 + 1.0).sin() * (p.z * 9.0 + 2.0).sin();
    let t = seuil(bas, haut, p.y + 0.12 * bosses);
    Pt { d: d - 0.028 * bosses, c: melange(rvb(fonce), rvb(clair), t), e: 0.0 }
}

fn tronc(p: V3, h: f32, penche: f32, r: f32, couleur: u32) -> Pt {
    let milieu = v3(penche * 0.55, h * 0.5, 0.0);
    pt(boudin(p, v3(0.0, -0.05, 0.0), milieu, r * 1.35, r), couleur)
        .fondu(pt(boudin(p, milieu, v3(penche, h, 0.0), r, r * 0.8), couleur), 0.05)
}

/// Fruits ronds accrochés au feuillage.
fn fruits(f: Pt, p: V3, places: &[(f32, f32, f32)], r: f32, couleur: u32) -> Pt {
    places.iter().fold(f, |f, (x, y, z)| f.ou(pt(sphere(p - v3(*x, *y, *z), r), couleur)))
}

pub fn arbre_yuzu() -> Maillage {
    let b = [
        (0.0, 1.50, 0.0, 0.60),
        (-0.42, 1.28, 0.10, 0.42),
        (0.44, 1.30, 0.06, 0.44),
        (0.08, 1.20, 0.38, 0.38),
        (0.05, 1.90, -0.05, 0.38),
    ];
    let places = [
        (-0.62, 1.12, 0.38),
        (0.12, 1.32, 0.74),
        (0.66, 1.18, 0.38),
        (-0.24, 1.66, 0.52),
        (0.42, 1.76, 0.36),
        (0.02, 2.12, 0.26),
        (-0.72, 1.52, 0.12),
    ];
    pose(1.05, 2.4, 0.95, 0.062, |p| {
        fruits(
            tronc(p, 1.15, 0.05, 0.12, BOIS_SOMBRE).fondu(feuillage(p, &b, 0xCDEFC6, 0x9BD3A4), 0.06),
            p,
            &places,
            0.105,
            0xFFD166,
        )
    })
}

pub fn cerisier() -> Maillage {
    let b = [
        (0.10, 1.75, 0.0, 0.62),
        (-0.55, 1.52, 0.06, 0.48),
        (0.70, 1.55, 0.04, 0.50),
        (0.02, 1.45, 0.42, 0.42),
        (-0.22, 2.08, -0.08, 0.42),
        (0.48, 2.02, -0.10, 0.40),
        (1.08, 1.36, 0.10, 0.30),
    ];
    pose(1.45, 2.65, 0.95, 0.064, |p| {
        tronc(p, 1.35, 0.10, 0.12, 0xC79F95)
            .fondu(pt(boudin(p, v3(0.05, 0.75, 0.0), v3(0.55, 1.35, 0.05), 0.075, 0.05), 0xC79F95), 0.05)
            .fondu(feuillage(p, &b, 0xFFE3E8, 0xF8B4C3), 0.05)
    })
}

/// Bonsaï géant : trois coussins de verdure sur un tronc tordu.
pub fn pin() -> Maillage {
    let coussin = |p: V3, c: V3, r: f32| {
        let bosses = (p.x * 10.0).sin() * (p.z * 10.0 + 1.0).sin();
        let d = ellipsoide(p - c, v3(r, r * 0.46, r * 0.86)) - 0.022 * bosses;
        let t = seuil(c.y - r * 0.25, c.y + r * 0.45, p.y);
        Pt { d, c: melange(rvb(0x9AC492), rvb(0xCDE7B2), t), e: 0.0 }
    };
    pose(1.2, 2.2, 0.8, 0.058, move |p| {
        pt(boudin(p, v3(0.0, -0.05, 0.0), v3(-0.18, 0.60, 0.0), 0.15, 0.11), 0xC5A088)
            .fondu(pt(boudin(p, v3(-0.18, 0.60, 0.0), v3(0.16, 1.15, 0.0), 0.11, 0.09), 0xC5A088), 0.05)
            .fondu(pt(boudin(p, v3(0.16, 1.15, 0.0), v3(-0.02, 1.60, 0.0), 0.09, 0.06), 0xC5A088), 0.05)
            .fondu(pt(boudin(p, v3(-0.12, 0.72, 0.0), v3(-0.60, 0.98, 0.05), 0.06, 0.05), 0xC5A088), 0.04)
            .fondu(coussin(p, v3(-0.62, 1.10, 0.05), 0.46), 0.04)
            .fondu(coussin(p, v3(0.45, 1.38, 0.0), 0.56), 0.04)
            .fondu(coussin(p, v3(-0.05, 1.74, 0.0), 0.52), 0.04)
    })
}

pub fn bambou() -> Maillage {
    let cannes = [(0.0, 0.0, 2.1, 0.03), (0.26, 0.12, 1.65, 0.12), (-0.25, 0.10, 1.4, -0.12)];
    pose(0.75, 2.45, 0.55, 0.045, move |p| {
        let mut f = pt(f32::MAX, 0xB9DB9A);
        for (i, (x, z, h, penche)) in cannes.into_iter().enumerate() {
            let q = p - v3(x + penche * p.y * 0.5, 0.0, z);
            // Nœuds réguliers.
            let noeud = 0.014 * (1.0 - seuil(0.0, 0.05, ((q.y + 0.1).rem_euclid(0.34) - 0.17).abs()));
            f = f.ou(pt(cylindre(q - v3(0.0, h * 0.5, 0.0), 0.068 + noeud, h * 0.5, 0.03) * 0.9, 0xC3E2A3)
                .peint(noeud * 60.0, 0xA2CB88));
            for j in 0..4 {
                let a = j as f32 * 1.9 + i as f32;
                let y = h - 0.10 - j as f32 * 0.22;
                let bout = v3(a.sin() * 0.30, 0.10, a.cos() * 0.30);
                f = f.ou(pt(boudin(q - v3(0.0, y, 0.0), v3(0.0, 0.0, 0.0), bout, 0.030, 0.058), 0xB2DA9C));
            }
        }
        f
    })
}

/// Glycine : des grappes lilas qui pendent.
pub fn glycine() -> Maillage {
    let b = [
        (0.0, 1.85, 0.0, 0.55),
        (-0.60, 1.68, 0.05, 0.44),
        (0.62, 1.70, 0.05, 0.46),
        (0.05, 1.66, 0.40, 0.40),
        (0.30, 2.05, -0.10, 0.36),
    ];
    let grappes = [
        (-0.88, 1.52, 0.18, 0.60),
        (-0.52, 1.45, 0.42, 0.72),
        (-0.12, 1.42, 0.62, 0.56),
        (0.30, 1.44, 0.58, 0.74),
        (0.68, 1.48, 0.38, 0.58),
        (0.98, 1.54, 0.12, 0.70),
        (-0.70, 1.48, -0.25, 0.6),
        (0.74, 1.50, -0.25, 0.6),
    ];
    pose(1.3, 2.5, 0.95, 0.060, move |p| {
        let mut f = tronc(p, 1.5, -0.06, 0.12, 0xC7A9A6).fondu(feuillage(p, &b, 0xEFE4FD, 0xC7B0EF), 0.05);
        for (x, y, z, l) in grappes {
            let t = ((y - p.y) / l).clamp(0.0, 1.0);
            let bosses = 0.018 * (p.y * 26.0).sin();
            let d = boudin(p, v3(x, y, z), v3(x, y - l, z), 0.155, 0.035) - bosses;
            f = f.fondu(Pt { d, c: melange(rvb(0xC4ABEF), rvb(0xEAD9FB), t), e: 0.0 }, 0.03);
        }
        f
    })
}

/// Arbre de lune : un feuillage argenté semé de petites étoiles.
pub fn arbre_lune() -> Maillage {
    let b = [
        (0.0, 1.55, 0.0, 0.58),
        (-0.42, 1.32, 0.10, 0.42),
        (0.42, 1.35, 0.06, 0.42),
        (0.02, 1.95, -0.04, 0.40),
    ];
    let places =
        [(-0.52, 1.20, 0.42), (0.05, 1.42, 0.58), (0.60, 1.30, 0.36), (-0.24, 1.76, 0.46), (0.28, 1.90, 0.30), (0.0, 2.22, 0.26)];
    pose(1.0, 2.45, 0.9, 0.058, |p| {
        let f = tronc(p, 1.2, 0.0, 0.11, 0xBDB4D6).fondu(feuillage(p, &b, 0xF3F6FF, 0xB9C6F3), 0.05);
        places.iter().fold(f, |f, (x, y, z)| {
            f.ou(pt(sphere(p - v3(*x, *y, *z), 0.075), 0xFFEFB8).lueur(1.0))
        })
    })
}

/// Trois fleurs sur leur tige, la corolle tournée vers le joueur.
pub fn fleurs(petale: u32, coeur_fleur: u32) -> Maillage {
    let tiges = [(0.0, -0.02, 0.36, 1.0, 0.0), (0.21, 0.08, 0.25, 0.86, -0.25), (-0.20, 0.10, 0.22, 0.80, 0.25)];
    pose(0.42, 0.55, 0.32, 0.026, move |p| {
        let mut f = pt(f32::MAX, petale);
        for (x, z, h, e, penche) in tiges {
            f = f.ou(pt(boudin(p, v3(x * 0.6, -0.02, z * 0.6), v3(x, h, z - 0.02), 0.024, 0.020), FEUILLE));
            let q = (p - v3(x, h, z)).tourne_z(penche).tourne_x(-0.85) * (1.0 / e);
            let a = q.z.atan2(q.x);
            let r = q.x.hypot(q.z);
            let bord = 0.088 + 0.034 * (a * 5.0).cos();
            let corolle = pt(galette((r - bord) * 0.85, q.y, 0.026, 0.024) * e, petale);
            f = f.ou(corolle).ou(pt(ellipsoide(q - v3(0.0, 0.022, 0.0), v3(0.042, 0.026, 0.042)) * e, coeur_fleur));
        }
        // Deux feuilles au pied.
        let m = p.miroir();
        f.ou(pt(boudin(m, v3(0.02, 0.0, 0.06), v3(0.17, 0.10, 0.14), 0.040, 0.018), FEUILLE))
    })
}

pub fn herbe(couleur: u32) -> Maillage {
    let brins = [(-0.10, 0.20, -0.06), (0.0, 0.28, 0.0), (0.11, 0.19, 0.05), (0.05, 0.15, 0.10)];
    pose(0.26, 0.38, 0.22, 0.026, move |p| {
        brins.into_iter().fold(pt(f32::MAX, couleur), |f, (x, h, z)| {
            f.fondu(pt(boudin(p, v3(x * 0.35, -0.02, z * 0.4), v3(x * 1.5, h, z), 0.042, 0.016), couleur), 0.02)
        })
    })
}

pub fn cailloux(couleurs: [u32; 3]) -> Maillage {
    pose(0.5, 0.34, 0.35, 0.038, move |p| {
        pt(ellipsoide(p - v3(-0.10, 0.09, 0.0), v3(0.22, 0.17, 0.19)), couleurs[0])
            .ou(pt(ellipsoide(p - v3(0.20, 0.06, 0.06), v3(0.15, 0.11, 0.13)), couleurs[1]))
            .ou(pt(ellipsoide(p - v3(0.04, 0.035, 0.20), v3(0.09, 0.07, 0.08)), couleurs[2]))
    })
}

pub fn champignons() -> Maillage {
    let pousses = [(0.0, 0.0, 1.0), (0.25, 0.10, 0.62), (-0.20, 0.14, 0.5)];
    pose(0.45, 0.55, 0.35, 0.028, move |p| {
        let mut f = pt(f32::MAX, CREME);
        for (x, z, e) in pousses {
            let q = (p - v3(x, 0.0, z)) * (1.0 / e);
            let a = q.z.atan2(q.x);
            let r = q.x.hypot(q.z);
            let chapeau = pt(ellipsoide(q - v3(0.0, 0.27, 0.0), v3(0.21, 0.155, 0.21)).max(0.235 - q.y) * e, 0xF9AEB6);
            let pois = ((a * 6.0 / TAU).rem_euclid(1.0) - 0.5).abs() * r * 1.0;
            let pois = (1.0 - seuil(0.030, 0.045, pois.hypot((q.y - 0.335) * 0.8))).max(1.0 - seuil(0.035, 0.055, r));
            f = f.ou(pt(boudin(q, v3(0.0, -0.02, 0.0), v3(0.0, 0.25, 0.0), 0.085, 0.062) * e, CREME));
            f = f.ou(chapeau.peint(pois * seuil(0.24, 0.28, q.y), BLANC));
        }
        f
    })
}

/// Pierre plate du chemin.
pub fn dalle() -> Maillage {
    pose(0.42, 0.10, 0.36, 0.036, |p| {
        let a = p.z.atan2(p.x);
        let r = 0.30 + 0.022 * (a * 3.0 + 0.6).sin() + 0.014 * (a * 5.0).cos();
        pt(galette((p.x * 0.86).hypot(p.z) - r, p.y, 0.055, 0.045), 0xFBF3F2)
    })
}

pub fn buisson(clair: u32, fonce: u32, baie: Option<u32>) -> Maillage {
    let b = [(0.0, 0.24, 0.0, 0.32), (-0.28, 0.17, 0.04, 0.23), (0.29, 0.18, 0.05, 0.24), (0.04, 0.15, 0.20, 0.20)];
    let places = [(-0.36, 0.25, 0.22), (-0.10, 0.40, 0.25), (0.14, 0.20, 0.38), (0.34, 0.32, 0.20), (0.06, 0.55, 0.05)];
    pose(0.65, 0.72, 0.5, 0.044, move |p| {
        let f = feuillage(p, &b, clair, fonce);
        baie.map_or(f, |c| fruits(f, p, &places, 0.068, c))
    })
}

/// Rangée de lavande.
pub fn lavande() -> Maillage {
    pose(0.62, 0.72, 0.32, 0.032, |p| {
        let mut f = pt(ellipsoide(p - v3(0.0, 0.05, 0.0), v3(0.46, 0.13, 0.20)), 0xBFDDB4);
        for i in 0..8 {
            let x = -0.42 + i as f32 * 0.12;
            let (h, z) = (0.36 + 0.13 * semis(i), (semis(i + 20) - 0.5) * 0.20);
            let haut = v3(x * 1.2, h, z);
            f = f.fondu(pt(boudin(p, v3(x * 0.8, 0.05, z), haut, 0.022, 0.020), 0xB4D6AA), 0.01);
            let bosses = 0.012 * (p.y * 44.0).sin();
            f = f.ou(pt(boudin(p, haut, haut + v3(x * 0.10, 0.17, 0.0), 0.062, 0.030) - bosses, 0xC3ABEE));
        }
        f
    })
}

pub fn cristaux() -> Maillage {
    let pointes = [(0.0, 0.0, 0.55, 0.0, 0.15), (0.20, 0.06, 0.34, -0.35, 0.115), (-0.19, 0.08, 0.30, 0.35, 0.105)];
    pose(0.5, 0.75, 0.35, 0.034, move |p| {
        let mut f = pt(f32::MAX, PERVENCHE);
        for (x, z, h, penche, r) in pointes {
            let q = (p - v3(x, 0.0, z)).tourne_z(penche);
            let a = q.z.atan2(q.x).rem_euclid(TAU / 6.0) - TAU / 12.0;
            let cote = q.x.hypot(q.z) * a.cos();
            let d = (cote - r).max((q.y - h) * 0.55 + (cote - r) * 0.75).max(-0.05 - q.y);
            f = f.ou(Pt { d: d - 0.012, c: melange(rvb(LILAS), rvb(0xE8F0FF), seuil(0.0, h, q.y)), e: 0.35 });
        }
        f
    })
}

// ---------- Lumières ----------

/// Petite lanterne ronde accrochée à son bras de bois. Sa lumière est en `LANTERNE_LUEUR`.
pub fn lanterne() -> Maillage {
    pose(0.55, 1.75, 0.32, 0.036, |p| {
        pt(boudin(p, v3(-0.12, -0.05, 0.0), v3(-0.12, 1.50, 0.0), 0.062, 0.050), BOIS_SOMBRE)
            .ou(pt(boudin(p, v3(-0.18, 1.44, 0.0), v3(0.26, 1.50, 0.0), 0.042, 0.038), BOIS_SOMBRE))
            .ou(pt(ellipsoide(p - v3(-0.12, 0.05, 0.0), v3(0.16, 0.09, 0.15)), 0xEAE2F0))
            .ou(lampion(p - LANTERNE_LUEUR, LUMIERE))
    })
}

pub const LANTERNE_LUEUR: V3 = v3(0.24, 1.14, 0.0);

/// Lampion de papier à côtes.
fn lampion(p: V3, couleur: u32) -> Pt {
    let cotes = 0.010 * (p.y * 52.0).sin();
    pt(ellipsoide(p, v3(0.185, 0.205, 0.185)) - cotes, couleur)
        .lueur(1.0)
        .ou(pt(cylindre(p - v3(0.0, 0.205, 0.0), 0.085, 0.028, 0.014), 0xC9A08B))
        .ou(pt(cylindre(p - v3(0.0, -0.205, 0.0), 0.075, 0.024, 0.012), 0xC9A08B))
        .ou(pt(boudin(p, v3(0.0, 0.20, 0.0), v3(0.0, 0.33, 0.0), 0.018, 0.018), 0xC9A08B))
}

/// Lanterne volante : elle s'envole avec un vœu.
pub fn lanterne_volante() -> Maillage {
    suspendu(v3(-0.32, -0.08, -0.32), v3(0.32, 0.58, 0.32), 0.034, |p| {
        let r = 0.155 + 0.075 * seuil(0.0, 0.34, p.y) - 0.10 * seuil(0.34, 0.54, p.y);
        let chaud = 1.0 - seuil(0.0, 0.45, p.y);
        Pt {
            d: galette(p.x.hypot(p.z) - r, p.y - 0.24, 0.25, 0.09) * 0.85,
            c: melange(rvb(0xFFEFD2), rvb(0xFFC79A), chaud),
            e: 1.0,
        }
    })
}

/// Guirlande de boules colorées entre deux mâts écartés de 2 × `demi`.
pub fn guirlande(demi: f32) -> Maillage {
    const COULEURS: [u32; 5] = [0xFFC9CF, 0xFFE7A6, 0xCDEFCB, 0xCFE0FF, 0xE2D0FB];
    let creux = |t: f32| v3(entre(-demi, demi, t), 1.72 - 0.42 * (1.0 - (2.0 * t - 1.0).powi(2)), 0.0);
    let corde: Vec<V3> = (0..=18).map(|i| creux(i as f32 / 18.0)).collect();
    pose(demi + 0.2, 1.95, 0.22, 0.040, move |p| {
        let m = p.miroir();
        let mut f = pt(boudin(m, v3(demi, -0.05, 0.0), v3(demi, 1.76, 0.0), 0.058, 0.045), BOIS_SOMBRE)
            .ou(pt(sphere(m - v3(demi, 1.80, 0.0), 0.075), CREME));
        let nb = (demi * 3.2).round() as usize;
        for i in 0..nb {
            let c = creux((i as f32 + 0.5) / nb as f32) - v3(0.0, 0.13, 0.0);
            f = f.ou(pt(sphere(p - c, 0.098), COULEURS[i % 5]).lueur(1.0));
        }
        f
    })
    .avec(tube(&corde, 0.016, BOIS_SOMBRE))
}

/// Étoile dodue, debout.
pub fn grande_etoile() -> Maillage {
    suspendu(v3(-0.42, -0.42, -0.16), v3(0.42, 0.46, 0.16), 0.034, |p| {
        let gonfle = 0.085 * (1.0 - (p.x.hypot(p.y) / 0.42).powi(2)).max(0.12).sqrt();
        pt(galette(etoile(p.x / 0.36, p.y / 0.36) * 0.36 - 0.03, p.z, gonfle + 0.02, 0.05) * 0.8, 0xFFECB0).lueur(0.8)
    })
}

/// Croissant de lune endormi, haut d'environ deux unités, posé au-dessus du bain.
pub fn lune() -> Maillage {
    let corps = |p: V3| {
        let c = ellipsoide(p, v3(1.0, 1.0, 0.36));
        pt(c, 0xFFF0C2)
            .creuse(sphere(p - v3(0.62, 0.20, 0.0), 0.80), 0.16)
            .tache(p, v3(-0.42, -0.36, 0.36), 0.20, 0xFBC3B4, 0.85)
            .tache(p, v3(-0.55, 0.52, 0.28), 0.16, 0xFFE3A2, 0.8)
            .tache(p, v3(0.10, -0.74, 0.24), 0.13, 0xFFE3A2, 0.8)
            .lueur(0.75)
    };
    // Une paupière et un sourire, plaqués sur la joue.
    let trait_courbe = |cx: f32, cy: f32, l: f32, h: f32| {
        let ligne: Vec<V3> = (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0 * 2.0 - 1.0;
                let (x, y) = (cx + t * l, cy + h * t * t);
                let z = 0.36 * (1.0 - x * x - y * y).max(0.0).sqrt();
                v3(x, y, z + 0.012)
            })
            .collect();
        tube(&ligne, 0.026, 0xB98F86)
    };
    suspendu(v3(-1.12, -1.12, -0.45), v3(0.85, 1.12, 0.45), 0.062, corps)
        .avec(trait_courbe(-0.50, -0.06, 0.13, 0.06))
        .avec(trait_courbe(-0.20, -0.44, 0.09, 0.05))
}

// ---------- Île Yuzu ----------

/// Bain de galets pastel.
pub fn bain_yuzu() -> Maillage {
    const TEINTES: [u32; 5] = [0xEDE6F3, 0xFFF3E6, 0xE3EAF4, 0xFBE6E6, 0xE9F1E4];
    const NB: i32 = 17;
    pose(2.2, 0.62, 2.2, 0.058, |p| {
        let mut f = pt(cylindre(p - v3(0.0, 0.03, 0.0), 1.72, 0.07, 0.03), 0xBCE6E0);
        let i0 = (p.z.atan2(p.x) / TAU * NB as f32).round() as i32;
        for i in i0 - 1..=i0 + 1 {
            let n = i.rem_euclid(NB) as u32;
            let a = i as f32 / NB as f32 * TAU;
            let (s, t) = (semis(n), semis(n + 50));
            let c = v3(a.cos() * (1.74 + 0.05 * s), 0.17 + 0.05 * t, a.sin() * (1.74 + 0.05 * s));
            let q = (p - c).tourne_y(a);
            let galet = ellipsoide(q, v3(0.25 + 0.05 * t, 0.23 + 0.05 * s, 0.335 + 0.04 * t));
            f = f.fondu(pt(galet, TEINTES[n as usize % 5]), 0.035);
        }
        f
    })
}

/// Bec de bambou d'où coule l'eau (vers +z).
pub fn bec() -> Maillage {
    pose(0.28, 1.15, 0.95, 0.036, |p| {
        let noeud = |y: f32| 0.012 * (1.0 - seuil(0.0, 0.05, ((y + 0.1).rem_euclid(0.36) - 0.18).abs()));
        pt(cylindre(p - v3(0.0, 0.46, -0.12), 0.088 + noeud(p.y), 0.50, 0.03) * 0.9, 0xC9E0A6)
            .ou(pt(boudin(p, v3(0.0, 0.82, -0.26), v3(0.0, 0.66, 0.52), 0.072, 0.066), 0xD6E9B4))
            .ou(pt(boudin(p, v3(0.0, 0.64, 0.56), v3(0.0, 0.30, 0.66), 0.036, 0.050), 0xDDF3F6).lueur(0.15))
    })
}

/// Grande ombrelle rayée.
pub fn ombrelle() -> Maillage {
    pose(1.25, 2.35, 1.25, 0.056, |p| {
        let q = p - v3(0.0, 2.12, 0.0);
        let r = q.x.hypot(q.z);
        let a = q.z.atan2(q.x);
        let bord = 1.10 - 0.05 * (a * 6.0).cos().abs();
        let toit = (((q.y + 0.10 + 0.34 * r).abs() - 0.04) * 0.93).max((r - bord) * 0.9);
        let rayure = seuil(-0.12, 0.12, (a * 6.0).sin());
        pt(boudin(p, v3(0.0, -0.05, 0.0), v3(0.0, 2.05, 0.0), 0.050, 0.040), BOIS_SOMBRE)
            .ou(pt(toit - 0.012, 0xFBC6CF).peint(rayure, CREME).peint(bande(0.86, 0.96, r), BLANC))
            .ou(pt(sphere(q - v3(0.0, -0.05, 0.0), 0.075), 0xE9B08C))
    })
}

/// Canard de bain (il flotte).
pub fn canard() -> Maillage {
    suspendu(v3(-0.36, -0.12, -0.45), v3(0.36, 0.72, 0.45), 0.034, |p| {
        let m = p.miroir();
        pt(ellipsoide(p - v3(0.0, 0.12, -0.04), v3(0.255, 0.18, 0.31)), JAUNE)
            .fondu(pt(boudin(p, v3(0.0, 0.18, -0.26), v3(0.0, 0.32, -0.36), 0.09, 0.03), JAUNE), 0.05)
            .fondu(pt(sphere(p - v3(0.0, 0.42, 0.10), 0.185), JAUNE), 0.05)
            .ou(pt(ellipsoide(p - v3(0.0, 0.385, 0.295), v3(0.085, 0.032, 0.075)), 0xFBAA78))
            .ou(pt(ellipsoide(m - v3(0.095, 0.465, 0.245), v3(0.022, 0.028, 0.018)), 0x5A4655))
            .tache(m, v3(0.13, 0.38, 0.22), 0.06, 0xF8A3A3, 0.8)
    })
}

/// Petit kiosque de bois à l'auvent rayé.
pub fn kiosque() -> Maillage {
    pose(1.45, 2.15, 1.05, 0.055, |p| {
        let m = p.miroir();
        let planches = 1.0 - seuil(0.012, 0.03, ((p.x / 0.28).rem_euclid(1.0) - 0.5).abs() * 0.28);
        let comptoir = pt(pave(p - v3(0.0, 0.36, 0.10), v3(1.0, 0.38, 0.36), 0.07), 0xFFEBD6).peint(planches * 0.7, PECHE);
        let plateau = pt(pave(p - v3(0.0, 0.77, 0.12), v3(1.12, 0.055, 0.46), 0.05), BOIS);
        let poteaux = boudin(v3(m.x, p.y, (p.z + 0.16).abs()), v3(0.95, 0.0, 0.32), v3(0.95, 1.72, 0.32), 0.060, 0.055);
        let fond = pt(pave(p - v3(0.0, 0.95, -0.50), v3(0.94, 0.95, 0.045), 0.04), 0xFFF1DE);
        // Auvent incliné vers le joueur, bordé de festons.
        let q = (p - v3(0.0, 1.80, 0.06)).tourne_x(-0.30);
        const PAS: f32 = 0.305;
        let feston = (q.x / PAS).round().clamp(-4.0, 4.0);
        let pan = pave(q, v3(1.28, 0.055, 0.86), 0.05);
        let dents = galette((q.x - feston * PAS).hypot(q.y + 0.03) - 0.150, q.z - 0.80, 0.045, 0.04);
        let raies = seuil(-0.25, 0.25, ((q.x / PAS) * PI).cos());
        comptoir
            .ou(plateau)
            .ou(pt(poteaux, BOIS_SOMBRE))
            .ou(fond)
            .ou(pt(pan.min(dents), BLANC).peint(raies, 0xF9AEBB))
    })
}

/// Coussin rond pour s'asseoir (blanc : le jeu le teinte).
pub fn coussin() -> Maillage {
    pose(0.52, 0.34, 0.52, 0.034, |p| {
        let r = p.x.hypot(p.z);
        let a = p.z.atan2(p.x);
        let plis = 0.010 * (a * 10.0).cos() * seuil(0.05, 0.3, r);
        pt(ellipsoide(p - v3(0.0, 0.125, 0.0), v3(0.42, 0.135, 0.42)) + plis, 0xFFFFFF)
            .creuse(sphere(p - v3(0.0, 0.36, 0.0), 0.13), 0.12)
            .ou(pt(sphere(p - v3(0.0, 0.235, 0.0), 0.035), 0xFFF3DC))
    })
}

/// Trois mochis sur leur planchette.
pub fn mochis() -> Maillage {
    pose(0.55, 0.36, 0.25, 0.030, |p| {
        let boule = |x: f32, c: u32| pt(ellipsoide(p - v3(x, 0.155, 0.0), v3(0.145, 0.115, 0.145)), c);
        pt(pave(p - v3(0.0, 0.03, 0.0), v3(0.48, 0.03, 0.18), 0.025), BOIS_SOMBRE)
            .ou(boule(-0.30, 0xFBC0CC))
            .ou(boule(0.0, BLANC))
            .ou(boule(0.30, 0xCBE6A9))
    })
}

/// Panier vapeur (la vapeur est ajoutée par le jeu).
pub fn panier() -> Maillage {
    pose(0.34, 0.5, 0.34, 0.030, |p| {
        let r = p.x.hypot(p.z);
        pt(cylindre(p - v3(0.0, 0.12, 0.0), 0.27, 0.12, 0.03), BOIS)
            .ou(pt(anneau(p - v3(0.0, 0.05, 0.0), 0.265, 0.026), BOIS_SOMBRE))
            .ou(pt(anneau(p - v3(0.0, 0.215, 0.0), 0.265, 0.028), BOIS_SOMBRE))
            .ou(pt(sphere(p - v3(0.0, 0.18, 0.0), 0.135), BLANC))
            .ou(pt(sphere(p.miroir() - v3(0.13, 0.17, 0.10), 0.095), if r > 0.1 { 0xFFF1E0 } else { BLANC }))
    })
}

/// Brochette de dango géante : l'enseigne du kiosque.
pub fn dango() -> Maillage {
    pose(0.42, 2.0, 0.42, 0.045, |p| {
        pt(boudin(p, v3(0.0, -0.05, 0.0), v3(0.0, 1.86, 0.0), 0.045, 0.040), BOIS_SOMBRE)
            .ou(pt(ellipsoide(p - v3(0.0, 0.78, 0.0), v3(0.27, 0.24, 0.27)), 0xCBE6A9))
            .ou(pt(ellipsoide(p - v3(0.0, 1.18, 0.0), v3(0.27, 0.24, 0.27)), BLANC))
            .ou(pt(ellipsoide(p - v3(0.0, 1.58, 0.0), v3(0.27, 0.24, 0.27)), 0xFBC0CC))
    })
}

// ---------- Île Fraise ----------

/// Contour du bain en cœur (distance signée), pointe vers le joueur.
pub fn contour_coeur(x: f32, z: f32) -> f32 {
    const E: f32 = 2.85;
    coeur(x / E, (z + 0.02) / E) * E - 0.16
}

/// Bain en cœur, à margelle de donut glacé.
pub fn bain_fraise() -> Maillage {
    const VERMICELLES: [u32; 4] = [0xFFF6D8, 0xFFFFFF, 0xCFE9FF, 0xD9F2C9];
    pose(2.35, 0.68, 2.15, 0.056, |p| {
        let d2 = contour_coeur(p.x, p.z);
        let bourrelet = (d2 - 0.05).hypot((p.y - 0.23) * 1.05) - 0.265;
        let a = p.z.atan2(p.x);
        let glace = seuil(-0.03, 0.03, p.y - 0.20 - 0.045 * (a * 14.0).sin());
        let mut f = pt(galette(d2 - 0.1, p.y - 0.03, 0.07, 0.03), 0xFBD3DA)
            .ou(pt(bourrelet, 0xFCE3C4).peint(glace, 0xF9AFBE));
        // Vermicelles de sucre semés sur le glaçage.
        if bourrelet < 0.15 && p.y > 0.2 {
            let case = v3((p.x / 0.27).round(), 0.0, (p.z / 0.27).round());
            let n = (case.x as i32 * 31 + case.z as i32 * 17 + 900) as u32;
            let c = v3(case.x * 0.27 + (semis(n) - 0.5) * 0.10, 0.0, case.z * 0.27 + (semis(n + 7) - 0.5) * 0.10);
            let q = v3(p.x - c.x, 0.0, p.z - c.z).tourne_y(semis(n + 3) * PI);
            let grain = v3((q.x.abs() - 0.045).max(0.0), 0.0, q.z).norme();
            let relief = 0.024 * (1.0 - seuil(0.018, 0.040, grain));
            f.d -= relief;
            f = f.peint(relief * 50.0, VERMICELLES[n as usize % 4]);
        }
        f
    })
}

/// Rosace de crème fouettée.
pub fn creme() -> Maillage {
    pose(0.42, 0.62, 0.42, 0.034, |p| {
        let a = p.z.atan2(p.x) + p.y * 7.0;
        let r = p.x.hypot(p.z) * (1.0 - 0.11 * (a * 6.0).cos());
        let etages = [(0.10, 0.30, 0.12), (0.25, 0.215, 0.11), (0.38, 0.125, 0.10)];
        etages
            .iter()
            .fold(pt(f32::MAX, BLANC), |f, (y, l, h)| {
                f.fondu(pt(ellipsoide(v3(r, p.y - y, 0.0), v3(*l, *h, *l)), BLANC), 0.03)
            })
            .fondu(pt(boudin(p, v3(0.0, 0.42, 0.0), v3(0.02, 0.54, 0.0), 0.05, 0.012), BLANC), 0.03)
    })
}

/// Matelas moelleux pour la sieste, avec son oreiller (blanc : le jeu le teinte).
pub fn matelas() -> Maillage {
    pose(0.82, 0.46, 0.98, 0.046, |p| {
        let q = p - v3(0.0, 0.13, 0.0);
        let bombe = 0.05 * (1.0 - (q.x / 0.7).powi(2)) * (1.0 - (q.z / 0.9).powi(2));
        pt(pave(q, v3(0.68, 0.13 + bombe.max(0.0), 0.86), 0.12), 0xFFFFFF)
            .ou(pt(ellipsoide(p - v3(0.0, 0.30, -0.56), v3(0.46, 0.115, 0.24)), BLANC))
    })
}

/// Tipi de toile, ouvert vers l'avant.
pub fn tipi() -> Maillage {
    pose(1.45, 2.75, 1.4, 0.055, |p| {
        const H: f32 = 2.30;
        let a = p.x.atan2(p.z);
        let r = p.x.hypot(p.z);
        let large = 1.18 * (1.0 - p.y / H).max(0.0);
        let cone = ((r - large) * 0.88).max(p.y - 2.05).max(-p.y - 0.05);
        // Entrée en ogive.
        let porte = (p.x.abs() * 1.0 - 0.50 * (1.0 - (p.y / 1.42).max(0.0).powf(1.6)).max(0.0)).max(-p.z);
        let pans = (a / TAU * 8.0 + 0.5).rem_euclid(2.0).floor();
        let triangles = ((a / TAU * 24.0).rem_euclid(1.0) - 0.5).abs() * 0.52;
        let motif = seuil(-0.012, 0.012, triangles + 0.02 - (p.y - 0.12)) * seuil(0.10, 0.12, p.y);
        let toile = pt(cone, if pans < 0.5 { CREME } else { 0xFFE4E2 })
            .peint(motif, ROSE_VIF)
            .peint(bande(1.62, 1.74, p.y), 0xF9C9A4)
            .creuse(((r - large + 0.09) * 0.88).max(p.y - 1.9), 0.02)
            .creuse(porte.max(-p.z + 0.2), 0.06);
        let mut f = toile;
        for i in 0..4 {
            let b = i as f32 * FRAC_PI_2 + PI / 4.0;
            let pied = v3(b.sin() * 1.10, 0.0, b.cos() * 1.10);
            f = f.ou(pt(boudin(p, pied, v3(-b.sin() * 0.16, 2.58, -b.cos() * 0.16), 0.045, 0.034), BOIS_SOMBRE));
        }
        f.ou(pt(ellipsoide(p - v3(0.0, 0.10, -0.12), v3(0.82, 0.14, 0.72)), LILAS))
    })
}

/// Mobile de sieste : un croissant et deux étoiles suspendus à une branche.
pub fn mobile() -> Maillage {
    pose(0.85, 2.2, 0.3, 0.038, |p| {
        let astre = |x: f32, y: f32, e: f32| {
            let q = p - v3(x, y, 0.0);
            galette(etoile(q.x / e, q.y / e) * e - 0.02, q.z, 0.05, 0.035) * 0.8
        };
        let q = p - v3(0.10, 1.32, 0.0);
        let croissant = pt(ellipsoide(q, v3(0.25, 0.25, 0.09)), 0xFFEFC0).creuse(sphere(q - v3(0.16, 0.06, 0.0), 0.20), 0.04);
        pt(boudin(p, v3(-0.55, -0.05, 0.0), v3(-0.55, 1.75, 0.0), 0.055, 0.045), BOIS_SOMBRE)
            .fondu(pt(boudin(p, v3(-0.55, 1.75, 0.0), v3(0.62, 1.95, 0.0), 0.045, 0.030), BOIS_SOMBRE), 0.05)
            .ou(pt(boudin(p, v3(-0.26, 1.80, 0.0), v3(-0.26, 1.62, 0.0), 0.015, 0.015), CREME))
            .ou(pt(boudin(p, v3(0.05, 1.86, 0.0), v3(0.05, 1.56, 0.0), 0.015, 0.015), CREME))
            .ou(pt(boudin(p, v3(0.50, 1.92, 0.0), v3(0.50, 1.70, 0.0), 0.015, 0.015), CREME))
            .ou(pt(astre(-0.26, 1.48, 0.15), 0xFFD9DE).lueur(0.8))
            .ou(pt(astre(0.50, 1.57, 0.15), 0xD6E6FF).lueur(0.8))
            .ou(croissant.lueur(0.8))
    })
}

// ---------- Île Matcha ----------

/// Bol de thé géant.
pub fn bain_matcha() -> Maillage {
    pose(2.05, 1.05, 2.05, 0.055, |p| {
        let r = p.x.hypot(p.z);
        let a = p.z.atan2(p.x);
        let dehors = ellipsoide(p - v3(0.0, 0.92, 0.0), v3(1.88, 0.90, 1.88));
        let dedans = ellipsoide(p - v3(0.0, 0.95, 0.0), v3(1.72, 0.76, 1.72));
        let paroi = dehors.max(p.y - 0.84);
        // Émail vert qui dégouline depuis le bord.
        let email = seuil(-0.03, 0.03, p.y - 0.52 - 0.10 * (a * 5.0 + 1.0).sin() - 0.06 * (a * 11.0).sin());
        pt(paroi, 0xFFF7EA)
            .peint(email, 0xC9E3B4)
            .creuse(dedans, 0.05)
            .peint(1.0 - seuil(-0.06, 0.0, dedans - 0.04), 0xD9EDBF)
            .fondu(pt(anneau(p - v3(0.0, 0.84, 0.0), 1.80, 0.085), 0xDDEFC9), 0.04)
            .ou(pt(galette((r - 0.92).abs() - 0.12, p.y - 0.06, 0.11, 0.05), 0xF3E4D2))
    })
}

/// Marchepied à deux marches (on monte vers -z).
pub fn marchepied() -> Maillage {
    pose(0.5, 0.52, 0.5, 0.036, |p| {
        pt(pave(p - v3(0.0, 0.10, 0.20), v3(0.42, 0.11, 0.20), 0.045), BOIS)
            .ou(pt(pave(p - v3(0.0, 0.21, -0.18), v3(0.42, 0.22, 0.20), 0.045), BOIS))
    })
}

/// Fouet à thé en bambou, debout.
pub fn fouet() -> Maillage {
    pose(0.5, 1.75, 0.5, 0.040, |p| {
        let a = p.z.atan2(p.x);
        let r = p.x.hypot(p.z);
        let ventre = 0.21 + 0.17 * seuil(0.0, 0.42, p.y) - 0.24 * seuil(0.42, 0.95, p.y);
        let brins = 0.016 * (a * 18.0).cos();
        let tete = galette(r - ventre + brins, p.y - 0.47, 0.50, 0.08) * 0.75;
        pt(tete, 0xF6DFB4)
            .ou(pt(cylindre(p - v3(0.0, 1.28, 0.0), 0.135, 0.36, 0.05), 0xEBCB98))
            .ou(pt(anneau(p - v3(0.0, 0.96, 0.0), 0.150, 0.036), 0x9A8DA6))
    })
}

/// Natte de paille bordée de vert.
pub fn natte() -> Maillage {
    pose(1.55, 0.14, 1.35, 0.052, |p| {
        let contour = pave(v3(p.x, 0.0, p.z), v3(1.46, 1.0, 1.26), 0.16);
        pt(galette(contour, p.y - 0.02, 0.055, 0.04), 0xF6EBC8).peint(seuil(-0.13, -0.10, contour), 0xB9D9A2)
    })
}

/// Table chauffante et sa couverture en patchwork.
pub fn kotatsu() -> Maillage {
    const CARRES: [u32; 4] = [0xFBC9D1, 0xFFF1DC, 0xDCCBF5, 0xD6EBC2];
    pose(1.25, 0.95, 1.1, 0.046, |p| {
        let y = p.y.clamp(0.0, 0.5);
        let evase = 0.20 * (1.0 - y / 0.5).powi(2);
        let plis = 0.022 * (p.z.atan2(p.x) * 22.0).cos() * (1.0 - y / 0.5);
        let jupe = pave(p - v3(0.0, 0.25, 0.0), v3(0.86 + evase + plis, 0.27, 0.70 + evase + plis), 0.10);
        // Carreaux qui suivent le tissu : sur le dessus et sur les côtés.
        let (u, v) = if p.y > 0.46 {
            (p.x, p.z)
        } else if p.x.abs() / 0.86 > p.z.abs() / 0.70 {
            (p.z, p.y)
        } else {
            (p.x, p.y)
        };
        let n = ((u / 0.27).floor() as i32 * 3 + (v / 0.27).floor() as i32 * 5).rem_euclid(4);
        pt(jupe * 0.9, CARRES[n as usize])
            .ou(pt(pave(p - v3(0.0, 0.57, 0.0), v3(0.80, 0.055, 0.64), 0.05), BOIS))
            // Mandarines et deux tasses.
            .ou(pt(ellipsoide(p - v3(0.05, 0.68, -0.05), v3(0.20, 0.06, 0.20)), 0xE8DDF3))
            .ou(pt(sphere(p - v3(-0.03, 0.755, 0.0), 0.085), 0xFFC58A))
            .ou(pt(sphere(p - v3(0.13, 0.755, -0.02), 0.085), 0xFFCF96))
            .ou(pt(sphere(p - v3(0.05, 0.755, -0.14), 0.085), 0xFFC58A))
            .ou(tasse(p - v3(-0.48, 0.62, 0.22)))
            .ou(tasse(p - v3(0.52, 0.62, 0.20)))
    })
}

fn tasse(p: V3) -> Pt {
    pt(cylindre(p - v3(0.0, 0.07, 0.0), 0.085, 0.075, 0.025), BLANC).peint(seuil(0.128, 0.138, p.y), 0xBFDB92)
}

/// Paravent à trois feuilles, peint d'une branche fleurie.
pub fn paravent() -> Maillage {
    pose(1.45, 1.65, 0.45, 0.044, |p| {
        let mut f = pt(f32::MAX, CREME);
        for i in -1..=1 {
            let angle = if i == 0 { 0.0 } else { 0.42 * i as f32 };
            let centre = v3(i as f32 * 0.86, 0.78, if i == 0 { 0.0 } else { 0.17 });
            let q = (p - centre).tourne_y(angle);
            let cadre = pave(q, v3(0.44, 0.76, 0.042), 0.035);
            let bord = (q.x.abs() - 0.35).max(q.y.abs() - 0.67);
            let branche = 1.0 - seuil(0.012, 0.03, (q.y + 0.10 - 0.35 * q.x - 0.10 * (q.x * 6.0).sin()).abs());
            let mut feuille = pt(cadre, 0xFFFAF0).peint(branche * 0.8, 0xCDA898).peint(seuil(-0.01, 0.01, bord), BOIS_SOMBRE);
            for j in 0..4 {
                let x = -0.24 + j as f32 * 0.16;
                let y = -0.10 + 0.35 * x + 0.10 * (x * 6.0).sin() + if j % 2 == 0 { 0.08 } else { -0.07 };
                feuille = feuille.peint(1.0 - seuil(0.055, 0.080, (q.x - x).hypot(q.y - y)), 0xF9AFBE);
            }
            f = f.ou(feuille);
        }
        f
    })
}

/// Théière ronde.
pub fn theiere() -> Maillage {
    pose(0.52, 0.66, 0.36, 0.030, |p| {
        let anse = {
            let q = p - v3(0.0, 0.34, 0.0);
            let r = q.x.hypot(q.y);
            (r - 0.255).hypot(q.z).max(-q.y - 0.02) - 0.028
        };
        pt(ellipsoide(p - v3(0.0, 0.20, 0.0), v3(0.275, 0.205, 0.255)), 0xB5D8C4)
            .fondu(pt(boudin(p, v3(0.20, 0.17, 0.0), v3(0.41, 0.33, 0.0), 0.075, 0.036), 0xB5D8C4), 0.04)
            .ou(pt(ellipsoide(p - v3(0.0, 0.385, 0.0), v3(0.145, 0.045, 0.145)), 0xC9E6D4))
            .ou(pt(sphere(p - v3(0.0, 0.445, 0.0), 0.040), 0xF9C9A4))
            .ou(pt(anse, BOIS_SOMBRE))
    })
}

// ---------- Île Lavande ----------

/// Rayon intérieur d'un tonneau.
pub const TONNEAU: f32 = 0.66;

/// Bain-tonneau pour une personne.
pub fn tonneau() -> Maillage {
    pose(0.95, 0.80, 0.95, 0.042, |p| {
        let r = p.x.hypot(p.z);
        let a = p.z.atan2(p.x);
        let galbe = 0.79 + 0.035 * (1.0 - ((p.y - 0.33) / 0.33).powi(2));
        let douve = (a / TAU * 16.0).rem_euclid(1.0);
        let joint = 1.0 - seuil(0.03, 0.09, (douve - 0.5).abs());
        let teinte = semis((a / TAU * 16.0 + 32.5).floor() as u32);
        pt(galette(r - galbe, p.y - 0.33, 0.35, 0.05), 0xF3D6B4)
            .peint(teinte * 0.6, 0xE6C19C)
            .peint(joint * 0.6, BOIS_SOMBRE)
            .creuse(cylindre(p - v3(0.0, 0.60, 0.0), TONNEAU + 0.03, 0.50, 0.05), 0.03)
            .ou(pt(anneau(p - v3(0.0, 0.14, 0.0), 0.815, 0.030), LILAS_VIF))
            .ou(pt(anneau(p - v3(0.0, 0.54, 0.0), 0.815, 0.030), LILAS_VIF))
    })
}

/// Portique fleuri d'où pendent les balançoires. La poutre est à `POUTRE`.
pub fn portique() -> Maillage {
    let touffes = [
        (-1.42, 2.22, 0.02, 0.32),
        (-0.95, 2.34, 0.05, 0.36),
        (-0.42, 2.30, 0.02, 0.31),
        (0.10, 2.36, 0.04, 0.36),
        (0.62, 2.30, 0.02, 0.32),
        (1.10, 2.34, 0.04, 0.35),
        (1.50, 2.20, 0.0, 0.29),
    ];
    pose(1.95, 2.85, 0.75, 0.058, move |p| {
        let m = v3(p.x.abs(), p.y, p.z.abs());
        let mut f = pt(boudin(m, v3(1.62, -0.05, 0.42), v3(1.42, POUTRE, 0.0), 0.075, 0.062), BOIS)
            .ou(pt(boudin(m, v3(0.0, POUTRE, 0.0), v3(1.66, POUTRE, 0.0), 0.070, 0.070), BOIS))
            .fondu(feuillage(p, &touffes, 0xEEE3FD, 0xC4ACEE), 0.04);
        for (i, x) in [-1.52, -1.18, -0.70, -0.16, 0.36, 0.86, 1.30, 1.62].into_iter().enumerate() {
            let l = 0.24 + 0.22 * semis(i as u32 + 3);
            let d = boudin(p, v3(x, 2.05, 0.18), v3(x, 2.05 - l, 0.20), 0.105, 0.030) - 0.014 * (p.y * 30.0).sin();
            f = f.fondu(pt(d, 0xD3BEF5), 0.03);
        }
        f
    })
}

pub const POUTRE: f32 = 2.08;
/// Longueur des cordes d'une balançoire.
pub const CORDES: f32 = 1.66;

/// Siège de balançoire : l'origine est à l'accroche des cordes.
pub fn siege() -> Maillage {
    let corde = |x: f32| tube(&[v3(x, 0.0, 0.0), v3(x, -0.8, 0.0), v3(x, -CORDES, 0.0)], 0.024, 0xE8D3BC);
    suspendu(v3(-0.42, -CORDES - 0.12, -0.25), v3(0.42, -CORDES + 0.12, 0.25), 0.034, |p| {
        pt(pave(p - v3(0.0, -CORDES, 0.0), v3(0.35, 0.045, 0.17), 0.04), ROSE)
    })
    .avec(corde(-0.29))
    .avec(corde(0.29))
}

// ---------- Île Lune ----------

/// Bassin cerclé de petits nuages.
pub fn bain_lune() -> Maillage {
    const NB: i32 = 15;
    pose(2.3, 0.72, 2.3, 0.060, |p| {
        let mut f = pt(cylindre(p - v3(0.0, 0.03, 0.0), 1.74, 0.07, 0.03), 0x9DADE8);
        let i0 = (p.z.atan2(p.x) / TAU * NB as f32).round() as i32;
        for i in i0 - 1..=i0 + 1 {
            let n = i.rem_euclid(NB) as u32;
            let a = i as f32 / NB as f32 * TAU;
            let r = 0.32 + 0.075 * semis(n + 11);
            let c = v3(a.cos() * 1.80, 0.17 + 0.05 * semis(n), a.sin() * 1.80);
            f = f.fondu(pt(sphere(p - c, r), 0xFFFFFF).peint((1.0 - seuil(0.0, 0.42, p.y)) * 0.7, 0xE3E0FB), 0.09);
        }
        f
    })
}

/// Terrasse de bois en demi-lune et ses lampions.
pub fn ponton() -> Maillage {
    pose(1.75, 1.75, 1.5, 0.055, |p| {
        let r = (p.x * 0.90).hypot(p.z);
        let lame = ((p.z / 0.30).rem_euclid(1.0) - 0.5).abs() * 0.30;
        let m = p.miroir();
        pt(galette(r - 1.36, p.y - 0.06, 0.10, 0.05), 0xEFD8C8)
            .peint((1.0 - seuil(0.010, 0.026, lame)) * 0.8, 0xCDAFA6)
            .ou(pt(boudin(m, v3(1.28, 0.0, -0.45), v3(1.28, 1.42, -0.45), 0.055, 0.046), 0xD9BDB4))
            .ou(pt(boudin(m, v3(0.0, 1.36, -0.45), v3(1.42, 1.40, -0.45), 0.042, 0.042), 0xD9BDB4))
            .ou(lampion(p - v3(-0.72, 1.02, -0.45), 0xFFD7D9))
            .ou(lampion(p - v3(0.0, 1.00, -0.45), LUMIERE))
            .ou(lampion(p - v3(0.72, 1.02, -0.45), 0xDCE3FF))
    })
}

/// Petite pile de lanternes prêtes à s'envoler.
pub fn reserve() -> Maillage {
    pose(0.62, 0.75, 0.42, 0.036, |p| {
        let l = |x: f32, y: f32, c: u32| {
            pt(galette((p.x - x).hypot(p.z) - 0.155, p.y - y, 0.165, 0.07), c).lueur(0.8)
        };
        pt(pave(p - v3(0.0, 0.05, 0.0), v3(0.50, 0.05, 0.26), 0.035), 0xD9BDB4)
            .ou(l(-0.22, 0.27, 0xFFE3BE))
            .ou(l(0.20, 0.27, 0xFFD7CC))
            .ou(l(-0.02, 0.57, 0xFFEDC9))
    })
}

/// Ballon en forme de cœur, retenu par son fil.
pub fn ballon() -> Maillage {
    pose(0.5, 2.2, 0.35, 0.042, |p| {
        let q = p - v3(0.0, 1.68, 0.0);
        let gonfle = 0.24 * (1.0 - (q.x.hypot(q.y) / 0.48).powi(2)).max(0.05).sqrt();
        let d = galette(coeur(q.x / 0.62, -q.y / 0.62) * 0.62 - 0.03, q.z, gonfle, gonfle.min(0.12)) * 0.75;
        pt(d, 0xF99FB1)
            .tache(q, v3(-0.17, 0.18, 0.20), 0.13, 0xFFD5DB, 0.9)
            .ou(pt(boudin(p, v3(0.0, -0.05, 0.0), v3(0.0, 1.36, 0.0), 0.022, 0.018), CREME))
    })
}
