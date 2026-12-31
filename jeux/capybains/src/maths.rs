//! Petite boîte à outils 3D : vecteurs, poses (matrices affines), courbes d'animation et hasard.
//! Repère : x vers la droite, y vers le haut, z vers le joueur.

use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}

impl V3 {
    pub const ZERO: V3 = v3(0.0, 0.0, 0.0);
    pub const HAUT: V3 = v3(0.0, 1.0, 0.0);

    pub fn scalaire(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn croix(self, o: V3) -> V3 {
        v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }

    pub fn norme(self) -> f32 {
        self.scalaire(self).sqrt()
    }

    pub fn unitaire(self) -> V3 {
        let n = self.norme();
        if n > 1e-9 { self * (1.0 / n) } else { V3::ZERO }
    }

    /// Point entre `self` (t = 0) et `o` (t = 1).
    pub fn vers(self, o: V3, t: f32) -> V3 {
        self + (o - self) * t
    }

    /// Repli gauche-droite : modéliser une seule oreille suffit.
    pub fn miroir(self) -> V3 {
        v3(self.x.abs(), self.y, self.z)
    }

    /// Distance à plat, sans tenir compte de la hauteur.
    pub fn a_plat(self, o: V3) -> f32 {
        (self.x - o.x).hypot(self.z - o.z)
    }

    /// Penche vers l'avant (l'avant plonge vers le bas) quand `a` est positif.
    pub fn tourne_x(self, a: f32) -> V3 {
        let (s, c) = a.sin_cos();
        v3(self.x, self.y * c - self.z * s, self.y * s + self.z * c)
    }

    /// Pivote sur place : l'avant (+z) part vers la droite (+x) quand `a` est positif.
    pub fn tourne_y(self, a: f32) -> V3 {
        let (s, c) = a.sin_cos();
        v3(self.x * c + self.z * s, self.y, self.z * c - self.x * s)
    }

    pub fn tourne_z(self, a: f32) -> V3 {
        let (s, c) = a.sin_cos();
        v3(self.x * c - self.y * s, self.x * s + self.y * c, self.z)
    }
}

impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl AddAssign for V3 {
    fn add_assign(&mut self, o: V3) {
        *self = *self + o;
    }
}

impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl SubAssign for V3 {
    fn sub_assign(&mut self, o: V3) {
        *self = *self - o;
    }
}

impl Mul<f32> for V3 {
    type Output = V3;
    fn mul(self, k: f32) -> V3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
}

impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        v3(-self.x, -self.y, -self.z)
    }
}

/// Position, orientation et taille d'un objet : matrice affine 3 × 4, rangée par lignes.
/// Les transformations s'enchaînent dans le repère de l'objet : `Pose::en(p).tourne_y(a).echelle(e)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose(pub [f32; 12]);

impl Pose {
    pub const NEUTRE: Pose = Pose([1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]);

    pub fn en(p: V3) -> Pose {
        Pose([1.0, 0.0, 0.0, p.x, 0.0, 1.0, 0.0, p.y, 0.0, 0.0, 1.0, p.z])
    }

    /// Repère posé sur une surface : l'avant suit la normale, le haut reste en haut.
    pub fn sur(p: V3, normale: V3) -> Pose {
        let z = normale.unitaire();
        let x = V3::HAUT.croix(z).unitaire();
        let y = z.croix(x);
        Pose([x.x, y.x, z.x, p.x, x.y, y.y, z.y, p.y, x.z, y.z, z.z, p.z])
    }

    pub fn fois(self, o: Pose) -> Pose {
        let (a, b) = (&self.0, &o.0);
        let mut m = [0.0; 12];
        for l in 0..3 {
            for c in 0..4 {
                m[l * 4 + c] = a[l * 4] * b[c] + a[l * 4 + 1] * b[4 + c] + a[l * 4 + 2] * b[8 + c];
            }
            m[l * 4 + 3] += a[l * 4 + 3];
        }
        Pose(m)
    }

    pub fn va(self, d: V3) -> Pose {
        self.fois(Pose::en(d))
    }

    pub fn tourne_x(self, a: f32) -> Pose {
        let (s, c) = a.sin_cos();
        self.fois(Pose([1.0, 0.0, 0.0, 0.0, 0.0, c, -s, 0.0, 0.0, s, c, 0.0]))
    }

    pub fn tourne_y(self, a: f32) -> Pose {
        let (s, c) = a.sin_cos();
        self.fois(Pose([c, 0.0, s, 0.0, 0.0, 1.0, 0.0, 0.0, -s, 0.0, c, 0.0]))
    }

    pub fn tourne_z(self, a: f32) -> Pose {
        let (s, c) = a.sin_cos();
        self.fois(Pose([c, -s, 0.0, 0.0, s, c, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]))
    }

    pub fn echelle(self, e: f32) -> Pose {
        self.echelle3(v3(e, e, e))
    }

    pub fn echelle3(self, e: V3) -> Pose {
        let mut m = self.0;
        for l in 0..3 {
            m[l * 4] *= e.x;
            m[l * 4 + 1] *= e.y;
            m[l * 4 + 2] *= e.z;
        }
        Pose(m)
    }

    pub fn point(&self, p: V3) -> V3 {
        self.vecteur(p) + self.origine()
    }

    pub fn vecteur(&self, v: V3) -> V3 {
        let m = &self.0;
        v3(
            m[0] * v.x + m[1] * v.y + m[2] * v.z,
            m[4] * v.x + m[5] * v.y + m[6] * v.z,
            m[8] * v.x + m[9] * v.y + m[10] * v.z,
        )
    }

    pub fn origine(&self) -> V3 {
        v3(self.0[3], self.0[7], self.0[11])
    }
}

// ---------- Courbes ----------

pub fn entre(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Départ et arrivée en douceur.
pub fn doux(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 0 avant `a`, 1 après `b`, en douceur entre les deux.
pub fn seuil(a: f32, b: f32, x: f32) -> f32 {
    doux((x - a) / (b - a))
}

/// Apparition moelleuse : dépasse un peu 1, puis s'y pose (terminé à t = 1).
pub fn ressort(t: f32) -> f32 {
    if t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        1.0 - (-6.5 * t).exp() * (11.0 * t).cos()
    }
}

/// Suit une cible sans à-coup, quel que soit le nombre d'images par seconde.
pub fn suivre(valeur: f32, cible: f32, vivacite: f32, dt: f32) -> f32 {
    cible + (valeur - cible) * (-vivacite * dt).exp()
}

/// Ramène un angle entre -π et π.
pub fn angle_court(a: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (a + PI).rem_euclid(TAU) - PI
}

// ---------- Hasard ----------

/// Générateur xorshift : même graine, même suite.
pub struct Hasard(u64);

impl Hasard {
    pub fn new(graine: u64) -> Self {
        Self(graine.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn suivant(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Entre 0 (compris) et 1 (exclu).
    pub fn reel(&mut self) -> f32 {
        (self.suivant() >> 40) as f32 / (1u32 << 24) as f32
    }

    pub fn entre(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.reel()
    }

    pub fn entier(&mut self, n: usize) -> usize {
        ((self.reel() * n as f32) as usize).min(n.saturating_sub(1))
    }

    pub fn signe(&mut self) -> f32 {
        if self.reel() < 0.5 { -1.0 } else { 1.0 }
    }
}

/// Valeur fixe entre 0 et 1 pour un numéro : varier les objets sans les faire bouger à chaque image.
pub fn semis(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x5BD1_E995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    (x & 0xFFFF) as f32 / 65536.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poses_enchainees() {
        let p = Pose::en(v3(1.0, 2.0, 3.0)).tourne_y(std::f32::consts::FRAC_PI_2).echelle(2.0);
        let q = p.point(v3(0.0, 0.0, 1.0));
        assert!((q - v3(3.0, 2.0, 3.0)).norme() < 1e-5, "{q:?}");
    }

    #[test]
    fn repere_sur_surface() {
        let p = Pose::sur(v3(0.0, 1.0, 0.0), v3(1.0, 0.0, 1.0));
        let avant = p.vecteur(v3(0.0, 0.0, 1.0));
        assert!((avant - v3(1.0, 0.0, 1.0).unitaire()).norme() < 1e-5);
        assert!(p.vecteur(V3::HAUT).y > 0.99);
    }

    #[test]
    fn ressort_borne() {
        assert_eq!(ressort(0.0), 0.0);
        assert_eq!(ressort(1.0), 1.0);
        let haut = (0..100).map(|i| ressort(i as f32 / 100.0)).fold(0.0, f32::max);
        assert!(haut > 1.02 && haut < 1.25, "{haut}");
    }
}
