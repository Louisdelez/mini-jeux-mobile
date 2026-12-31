//! Ce qui vole, tombe et scintille : yuzus à ramasser, cœurs, gouttes, pétales et lanternes à vœux.

use crate::camera::caler;
use crate::maths::{Hasard, Pose, V3, doux, ressort, semis, v3};
use crate::modeles::Mod;
use crate::pixels::Image;
use crate::rendu::{Contour, Grain, Scene};
use crate::sdf::{Rvb, rvb};

const MAX_PARTICULES: usize = 420;
/// Un yuzu posé attend qu'on le touche, puis part tout seul (secondes).
const PATIENCE: f32 = 6.0;
/// Yuzus posés devant un même lieu.
const MAX_FRUITS: usize = 5;
const CHUTE: f32 = 0.62;
const TRAJET: f32 = 0.62;

#[derive(Clone, Copy, PartialEq)]
enum Genre {
    Goutte,
    Coeur,
    Petale,
    Etincelle,
    Dodo,
}

struct Particule {
    genre: Genre,
    p: V3,
    v: V3,
    poids: f32,
    frein: f32,
    age: f32,
    duree: f32,
    couleur: Rvb,
    /// Variante du dessin, propre à chaque particule.
    sorte: u32,
}

#[derive(Clone, Copy, PartialEq)]
enum Etat {
    /// Il saute de l'invité jusqu'au sol, depuis ce point de l'île.
    Tombe(V3),
    Pose,
    /// Il rejoint le compteur : position de départ dans le monde, et temps avant de partir.
    Vole(V3, f32),
}

pub struct Fruit {
    pub lieu: usize,
    pub ile: usize,
    montant: f64,
    p: V3,
    t: f32,
    etat: Etat,
}

impl Fruit {
    pub fn pose(&self) -> bool {
        matches!(self.etat, Etat::Pose | Etat::Tombe(_))
    }
}

struct Voeu {
    p: V3,
    t: f32,
    graine: f32,
}

pub struct Effets {
    particules: Vec<Particule>,
    pub fruits: Vec<Fruit>,
    voeux: Vec<Voeu>,
    hasard: Hasard,
}

impl Effets {
    pub fn new(graine: u64) -> Effets {
        Effets { particules: Vec::new(), fruits: Vec::new(), voeux: Vec::new(), hasard: Hasard::new(graine) }
    }

    fn semer(&mut self, p: Particule) {
        if self.particules.len() < MAX_PARTICULES {
            self.particules.push(p);
        }
    }

    // ---------- Petites gerbes (positions dans le monde) ----------

    pub fn plouf(&mut self, p: V3, couleur: u32) {
        for i in 0..12 {
            let h = &mut self.hasard;
            let a = h.entre(0.0, std::f32::consts::TAU);
            let vite = h.entre(0.5, 1.5);
            let v = v3(a.cos() * vite, h.entre(1.6, 3.2), a.sin() * vite);
            self.semer(Particule {
                genre: Genre::Goutte,
                p: p + v3(v.x * 0.15, 0.05, v.z * 0.15),
                v,
                poids: 8.0,
                frein: 0.4,
                age: 0.0,
                duree: 0.62,
                couleur: rvb(if i % 3 == 0 { 0xFFFFFF } else { couleur }),
                sorte: i,
            });
        }
    }

    pub fn coeurs(&mut self, p: V3, nombre: u32) {
        for i in 0..nombre {
            let h = &mut self.hasard;
            let v = v3(h.entre(-0.55, 0.55), h.entre(0.75, 1.15), 0.0);
            self.semer(Particule {
                genre: Genre::Coeur,
                p: p + v3(v.x * 0.6, 0.0, 0.0),
                v,
                poids: 0.0,
                frein: 1.3,
                age: i as f32 * -0.09,
                duree: 1.35,
                couleur: [1.0; 3],
                sorte: i,
            });
        }
    }

    /// Confettis de pétales, quand un lieu s'embellit.
    pub fn petales(&mut self, p: V3, nombre: u32, rayon: f32) {
        const TEINTES: [u32; 5] = [0xFFB3C6, 0xFFDC8C, 0xCDB6F7, 0xB5E6BB, 0xFFFFFF];
        for i in 0..nombre {
            let h = &mut self.hasard;
            let a = h.entre(0.0, std::f32::consts::TAU);
            let r = rayon * h.reel().sqrt();
            let v = v3(a.cos() * h.entre(0.4, 1.3), h.entre(1.7, 3.3), a.sin() * h.entre(0.4, 1.3));
            let (haut, duree) = (h.entre(0.15, 0.65), h.entre(1.6, 2.7));
            self.semer(Particule {
                genre: Genre::Petale,
                p: p + v3(a.cos() * r, haut, a.sin() * r),
                v,
                poids: 2.6,
                frein: 1.9,
                age: 0.0,
                duree,
                couleur: rvb(TEINTES[i as usize % 5]),
                sorte: i,
            });
        }
    }

    pub fn etincelles(&mut self, p: V3, nombre: u32, rayon: f32) {
        for i in 0..nombre {
            let h = &mut self.hasard;
            let a = h.entre(0.0, std::f32::consts::TAU);
            let r = rayon * h.reel().sqrt();
            let (haut, retard, duree) = (h.entre(0.1, 1.5), h.entre(0.0, 0.5), h.entre(0.5, 0.95));
            self.semer(Particule {
                genre: Genre::Etincelle,
                p: p + v3(a.cos() * r, haut, a.sin() * r),
                v: v3(0.0, 0.25, 0.0),
                poids: 0.0,
                frein: 0.0,
                age: -retard,
                duree,
                couleur: rvb(if i % 2 == 0 { 0xFFFFFF } else { 0xFFF0B0 }),
                sorte: i,
            });
        }
    }

    /// Un Z s'échappe d'un dormeur.
    pub fn dodo(&mut self, p: V3) {
        let derive = self.hasard.entre(0.10, 0.26);
        self.semer(Particule {
            genre: Genre::Dodo,
            p,
            v: v3(derive, 0.42, 0.0),
            poids: 0.0,
            frein: 0.0,
            age: 0.0,
            duree: 2.2,
            couleur: [1.0; 3],
            sorte: 0,
        });
    }

    pub fn voeu(&mut self, p: V3) {
        let graine = self.hasard.reel();
        self.voeux.push(Voeu { p, t: 0.0, graine });
    }

    /// Des lanternes partout : la fête de la fin.
    pub fn fete(&mut self, p: V3, largeur: f32) {
        let h = &mut self.hasard;
        let q = p + v3(h.entre(-largeur, largeur), h.entre(-1.0, 0.5), h.entre(-3.0, 3.0));
        self.voeu(q);
    }

    // ---------- Yuzus à ramasser (positions sur leur île) ----------

    /// Un invité content laisse un yuzu devant le lieu.
    pub fn laisser(&mut self, lieu: usize, ile: usize, de: V3, vers: V3, montant: f64) {
        let h = &mut self.hasard;
        let p = vers + v3(h.entre(-0.42, 0.42), 0.0, h.entre(-0.28, 0.28));
        self.fruits.push(Fruit { lieu, ile, montant, p, t: 0.0, etat: Etat::Tombe(de) });
        // Trop de yuzus devant ce lieu : le plus ancien part tout seul.
        let poses: Vec<usize> = (0..self.fruits.len()).filter(|&i| self.fruits[i].lieu == lieu && self.fruits[i].pose()).collect();
        if poses.len() > MAX_FRUITS {
            self.fruits[poses[0]].t = PATIENCE + CHUTE;
        }
    }

    /// Des yuzus qui partent droit vers le compteur (cadeau, retour d'absence).
    pub fn offrir(&mut self, p: V3, montant: f64, nombre: usize) {
        let part = (montant / nombre as f64).floor();
        for i in 0..nombre {
            let montant = if i == 0 { montant - part * (nombre - 1) as f64 } else { part };
            let h = &mut self.hasard;
            let q = p + v3(h.entre(-0.5, 0.5), h.entre(-0.3, 0.4), 0.0);
            self.fruits.push(Fruit { lieu: usize::MAX, ile: 0, montant, p: q, t: 0.0, etat: Etat::Vole(q, i as f32 * 0.07) });
        }
    }

    /// Yuzus gagnés mais pas encore arrivés au compteur.
    pub fn en_attente(&self) -> f64 {
        self.fruits.iter().map(|f| f.montant).sum()
    }

    /// Envoie des fruits posés vers le compteur, l'un après l'autre.
    pub fn ramasser(&mut self, lieu: usize, monde: impl Fn(usize, V3) -> V3) -> usize {
        let mut n = 0;
        for f in self.fruits.iter_mut().filter(|f| f.lieu == lieu && f.pose()) {
            let p = f.position();
            f.etat = Etat::Vole(monde(f.ile, p), n as f32 * 0.075);
            f.t = 0.0;
            n += 1;
        }
        n
    }

    /// Fait avancer le temps. Renvoie les montants arrivés au compteur.
    pub fn avancer(&mut self, dt: f32, monde: impl Fn(usize, V3) -> V3) -> Vec<f64> {
        for p in &mut self.particules {
            p.age += dt;
            if p.age > 0.0 {
                p.v.y -= p.poids * dt;
                p.v = p.v * (-p.frein * dt).exp();
                p.p += p.v * dt;
            }
        }
        self.particules.retain(|p| p.age < p.duree);
        for v in &mut self.voeux {
            v.t += dt;
            let k = doux(v.t / 3.0);
            v.p += v3(0.16 * (v.t * 0.7 + v.graine * 9.0).sin(), 0.16 + 0.62 * k, -0.12 * k) * dt;
        }
        self.voeux.retain(|v| v.t < 15.0);
        for f in &mut self.fruits {
            f.t += dt;
            match f.etat {
                Etat::Tombe(_) if f.t >= CHUTE => f.etat = Etat::Pose,
                Etat::Pose if f.t >= PATIENCE + CHUTE => {
                    f.etat = Etat::Vole(monde(f.ile, f.p), 0.0);
                    f.t = 0.0;
                }
                _ => {}
            }
        }
        let arrive = |f: &Fruit| matches!(f.etat, Etat::Vole(_, retard) if f.t >= TRAJET + retard);
        let gagnes = self.fruits.iter().filter(|f| arrive(f)).map(|f| f.montant).collect();
        self.fruits.retain(|f| !arrive(f));
        gagnes
    }

    /// `ile` : pose d'une île ; `compteur(avancée, départ)` : trajet dans le monde jusqu'au compteur.
    pub fn peindre(
        &self,
        s: &mut Scene,
        temps: f32,
        nuit: f32,
        ile: impl Fn(usize) -> Pose,
        compteur: impl Fn(f32, V3) -> V3,
    ) {
        for p in self.particules.iter().filter(|p| p.age > 0.0) {
            let k = p.age / p.duree;
            // Une planche de dessins par genre : la particule passe de l'un à l'autre.
            let image = match p.genre {
                Genre::Goutte => if k < 0.45 && p.sorte % 2 == 0 { Image::GrosseGoutte } else { Image::Goutte },
                Genre::Coeur => if (0.12..0.80).contains(&k) && p.sorte % 2 == 0 { Image::Coeur } else { Image::PetitCoeur },
                Genre::Petale => [Image::Petale1, Image::Petale3, Image::Petale2, Image::Petale3][((p.age * 7.0) as usize + p.sorte as usize) % 4],
                Genre::Etincelle => match (k * std::f32::consts::PI).sin() {
                    f if f < 0.35 => Image::Point,
                    f if f < 0.70 => Image::Etincelle1,
                    f if f < 0.93 || p.sorte % 3 > 0 => Image::Etincelle2,
                    _ => Image::Etincelle3,
                },
                Genre::Dodo => if k < 0.35 { Image::PetitDodo } else { Image::Dodo },
            };
            // Il clignote avant de disparaître, plutôt que de s'effacer.
            if k > 0.84 && (p.age * 16.0) as u32 % 2 == 0 {
                continue;
            }
            s.grains.push(Grain::dessin(image, p.p).teint(p.couleur, 1.0).avance(0.4));
        }
        for v in &self.voeux {
            let taille = 0.72 * (1.0 - doux((v.t - 12.0) / 3.0)) * (0.75 + 0.25 * doux(v.t * 2.0));
            s.groupe(Contour::Net);
            s.teinte(Mod::LanterneVolante, Pose::en(caler(v.p)).echelle(taille), [1.0; 3], 0.10);
            let halo = v.p + v3(0.0, 0.16, 0.0);
            let bat = 9.0 + (v.t * 3.0 + v.graine * 6.0).sin().round();
            s.grains.push(Grain::disque(halo, bat, bat, rvb(0xFFD79A), 0.12 + 0.12 * nuit).avance(-0.5));
        }
        for (i, f) in self.fruits.iter().enumerate() {
            let graine = semis((f.lieu as u32).wrapping_mul(7).wrapping_add((f.p.x * 100.0) as i32 as u32));
            s.clair();
            match f.etat {
                Etat::Vole(depart, retard) => {
                    let k = ((f.t - retard) / TRAJET).clamp(0.0, 1.0);
                    let p = compteur(k, depart);
                    let tour = ((f.t * 10.0).floor() + i as f32) * 0.7;
                    s.objet(Mod::Yuzu, Pose::en(caler(p)).tourne_z(tour).echelle(1.25));
                }
                _ => {
                    let p = f.position();
                    let sol = ile(f.ile);
                    let pose = f.t - CHUTE;
                    // Il rebondit en se posant, puis sautille de temps en temps pour qu'on le remarque.
                    let ecrase = if pose > 0.0 { 0.24 * (-pose * 7.0).exp() * (pose * 24.0).sin() } else { 0.0 };
                    let bond = (temps * 0.9 + graine * 4.0).fract();
                    let saute = if pose > 0.8 && bond < 0.22 { 0.14 * (bond / 0.22 * std::f32::consts::PI).sin() } else { 0.0 };
                    let e = 1.30 * ressort(f.t / 0.4).max(0.05);
                    let q = Pose::en(caler(sol.point(p + v3(0.0, saute, 0.0))));
                    s.objet(Mod::Yuzu, q.echelle3(v3(e * (1.0 + ecrase), e * (1.0 - ecrase), e * (1.0 + ecrase))));
                    if pose > 0.5 {
                        let eclat = (temps * 0.8 + graine * 5.0).fract();
                        let image = match eclat {
                            x if x < 0.12 => Some(Image::Etincelle1),
                            x if x < 0.26 => Some(Image::Etincelle2),
                            x if x < 0.36 => Some(Image::Etincelle1),
                            _ => None,
                        };
                        if let Some(image) = image {
                            s.grains.push(Grain::dessin(image, sol.point(p + v3(0.15, 0.30, 0.1))).avance(0.3));
                        }
                    }
                }
            }
        }
    }
}

impl Fruit {
    /// Position sur son île (ou dans le monde pour un cadeau).
    pub fn position(&self) -> V3 {
        match self.etat {
            Etat::Tombe(de) => {
                let k = (self.t / CHUTE).clamp(0.0, 1.0);
                de.vers(self.p, k) + v3(0.0, 4.0 * 0.75 * k * (1.0 - k), 0.0)
            }
            _ => self.p,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rien_ne_se_perd() {
        let mut e = Effets::new(1);
        let ici = |_: usize, p: V3| p;
        for i in 0..9 {
            e.laisser(0, 0, v3(0.0, 0.5, 0.0), v3(1.0, 0.0, 1.0), 10.0 + i as f64);
        }
        e.offrir(V3::ZERO, 100.0, 7);
        let total = (0..9).map(|i| 10.0 + i as f64).sum::<f64>() + 100.0;
        assert_eq!(e.en_attente(), total);
        let mut recu = 0.0;
        for i in 0..400 {
            if i == 60 {
                assert!(e.ramasser(0, ici) >= MAX_FRUITS);
            }
            recu += e.avancer(1.0 / 30.0, ici).iter().sum::<f64>();
        }
        assert_eq!(recu, total);
        assert!(e.fruits.is_empty());
    }

    #[test]
    fn un_fruit_oublie_part_tout_seul() {
        let mut e = Effets::new(2);
        e.laisser(3, 1, V3::ZERO, V3::ZERO, 5.0);
        let mut t = 0.0;
        while e.avancer(0.05, |_, p| p).is_empty() {
            t += 0.05;
            assert!(t < 9.0);
        }
        assert!(t > 5.0, "il laisse le temps de le toucher ({t:.1} s)");
    }
}
