//! Hasard, bruit et petites courbes.

/// Générateur pseudo-aléatoire (xorshift) : même graine, même suite.
#[derive(Clone, Debug)]
pub struct Hasard(u64);

impl Hasard {
    pub fn new(graine: u64) -> Hasard {
        let mut h = Hasard(graine.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03);
        if h.0 == 0 {
            h.0 = 1;
        }
        for _ in 0..4 {
            h.brut();
        }
        h
    }

    pub fn brut(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// Entre 0 (compris) et 1 (exclu).
    pub fn reel(&mut self) -> f32 {
        (self.brut() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn entre(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.reel()
    }

    /// Entier de 0 à n - 1.
    pub fn entier(&mut self, n: usize) -> usize {
        ((self.reel() * n as f32) as usize).min(n.saturating_sub(1))
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.reel() < p
    }

    pub fn choix<'a, T>(&mut self, liste: &'a [T]) -> &'a T {
        &liste[self.entier(liste.len())]
    }

    /// Tire un rang au hasard, chacun selon son poids.
    pub fn poids(&mut self, poids: &[f32]) -> usize {
        let total: f32 = poids.iter().sum();
        let mut r = self.reel() * total;
        for (i, p) in poids.iter().enumerate() {
            r -= p;
            if r < 0.0 {
                return i;
            }
        }
        poids.iter().rposition(|p| *p > 0.0).unwrap_or(0)
    }

    pub fn melanger<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, self.entier(i + 1));
        }
    }
}

/// Nombre fixe entre 0 et 1 pour une case (x, y).
pub fn grain(x: i32, y: i32, graine: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8DA6_B343) ^ (y as u32).wrapping_mul(0xD816_3841) ^ graine.wrapping_mul(0xCB1A_B31F);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5BD1_E995);
    h ^= h >> 15;
    h = h.wrapping_mul(0x27D4_EB2F);
    h ^= h >> 16;
    (h & 0xFF_FFFF) as f32 / 0x100_0000 as f32
}

/// Bruit doux (0 à 1), sans couture d'une case à l'autre.
pub fn bruit(x: f32, y: f32, graine: u32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (lisse(x - ix), lisse(y - iy));
    let (ix, iy) = (ix as i32, iy as i32);
    let g = |dx, dy| grain(ix + dx, iy + dy, graine);
    entre(entre(g(0, 0), g(1, 0), fx), entre(g(0, 1), g(1, 1), fx), fy)
}

pub fn lisse(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn entre(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Part de chemin de `x` entre `a` et `b`, adoucie.
pub fn rampe(a: f32, b: f32, x: f32) -> f32 {
    lisse((x - a) / (b - a))
}

/// Rapproche `x` de `but`, d'autant plus vite que `vitesse` est grande.
pub fn suivre(x: f32, but: f32, vitesse: f32, dt: f32) -> f32 {
    but + (x - but) * (-vitesse * dt).exp()
}

/// Trame 4 × 4 : seuils de 0 à 1, pour mêler deux couleurs sans les fondre.
pub fn trame(x: i32, y: i32) -> f32 {
    const T: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    (T[((y & 3) * 4 + (x & 3)) as usize] as f32 + 0.5) / 16.0
}

/// Distance du point (x, y) au segment a-b.
pub fn segment(x: f32, y: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = dx * dx + dy * dy;
    let t = if l > 0.0 { (((x - a.0) * dx + (y - a.1) * dy) / l).clamp(0.0, 1.0) } else { 0.0 };
    (x - a.0 - dx * t).hypot(y - a.1 - dy * t)
}

/// Mélange un nombre : le même jour donne toujours les mêmes surprises.
pub fn hache(a: u64, b: u64) -> u64 {
    let mut h = Hasard::new(a.wrapping_mul(0x1000_0001_B3) ^ b.wrapping_add(0x9E37_79B9));
    h.brut()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hasard_sage() {
        let mut h = Hasard::new(3);
        let mut vus = [0; 5];
        for _ in 0..5000 {
            assert!((0.0..1.0).contains(&h.reel()));
            vus[h.entier(5)] += 1;
        }
        assert!(vus.iter().all(|v| *v > 800));
        for _ in 0..200 {
            assert_eq!(h.poids(&[0.0, 1.0, 0.0]), 1);
        }
        assert_eq!(Hasard::new(9).brut(), Hasard::new(9).brut());
    }

    #[test]
    fn bruit_continu() {
        for i in 0..400 {
            let x = i as f32 * 0.137;
            assert!((bruit(x, 2.3, 1) - bruit(x + 0.001, 2.3, 1)).abs() < 0.01);
        }
        assert!(segment(5.0, 5.0, (0.0, 0.0), (10.0, 0.0)) - 5.0 < 1e-5);
    }
}
