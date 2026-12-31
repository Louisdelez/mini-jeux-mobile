//! La mise en scène : à chaque image, place les îles, le décor, les invités et les lumières.

use std::f32::consts::{PI, TAU};

use crate::betes::{BETES, Visage};
use crate::camera::{Camera, GRAIN, avant, caler, dessus};
use crate::ciel::Ciel;
use crate::decor::{CORDES, LANTERNE_LUEUR, TONNEAU};
use crate::economie::{LIEUX, NB_ILES, NB_LIEUX, NIVEAU_MAX, Partie, places};
use crate::effets::Effets;
use crate::lieux::{self, DECORS, ILES, Jeu, Objet, PLANS, Repos};
use crate::maths::{Pose, V3, angle_court, doux, entre, ressort, seuil, semis, v3};
use crate::modeles::Mod;
use crate::pixels::Image;
use crate::rendu::{Contour, Eau, FormeEau, Grain, Motif, Scene};
use crate::sdf::{Rvb, melange, rvb};
use crate::vie::{Geste, Invite, Vie, balancement};

/// Âge de ce qui était déjà là au chargement : plus aucune animation d'arrivée.
const LONGTEMPS: f32 = 1e4;
/// Durée de la dispersion des nuages quand une île se découvre.
const DECOUVERTE: f32 = 2.2;
/// Dessins par seconde : comme dans un vrai dessin animé en pixels, les poses changent par à-coups.
const CADENCE: f32 = 8.0;
/// Les bêtes sont un peu plus grandes que nature, pour qu'on voie bien leur bouille.
const BOUILLE: f32 = 1.16;
/// Traversée d'un nuage-cadeau (secondes).
pub const TRAVERSEE: f32 = 30.0;

/// Un petit nuage passe avec quelques yuzus : un cadeau pour qui le touche.
#[derive(Clone, Copy)]
pub struct Cadeau {
    pub ile: usize,
    pub t: f32,
    pub sens: f32,
}

impl Cadeau {
    pub fn position(&self) -> V3 {
        let k = self.t / TRAVERSEE;
        lieux::ile(self.ile) + v3(self.sens * entre(-8.5, 8.5, k), 2.75 + 0.16 * (self.t * 0.9).sin(), 1.6)
    }
}

pub struct Monde {
    visages: Vec<Visage>,
    pub temps: f32,
    /// Temps écoulé depuis la découverte de chaque île, et depuis chaque étape de chaque lieu.
    iles: [f32; NB_ILES],
    etapes: [[f32; NIVEAU_MAX]; NB_LIEUX],
    /// Temps depuis que l'île suivante se laisse deviner.
    cocon: f32,
    pub cadeau: Option<Cadeau>,
    pub effets: Effets,
}

/// Teintes d'une eau : le fond, puis ses reflets.
fn teintes_eau(lieu: usize) -> (Rvb, Rvb, Motif) {
    match lieu {
        0 => (rvb(0x9FDDDF), rvb(0xDDF7F1), Motif::Aucun),
        2 => (rvb(0xF9B9C8), rvb(0xFFE9EC), Motif::Aucun),
        4 => (rvb(0xB4D88B), rvb(0xE0F1C4), Motif::Mousse),
        6 => (rvb(0xC3AEEF), rvb(0xEBE1FD), Motif::Aucun),
        _ => (rvb(0x8C9FE4), rvb(0xC9D5FC), Motif::Etoiles),
    }
}

/// Pelote de nuages qui cache l'île suivante : position et grosseur.
const PELOTE: [(f32, f32, f32, f32); 12] = [
    (0.0, 0.35, 0.1, 1.45),
    (-2.15, -0.05, 0.6, 1.15),
    (2.20, 0.0, 0.5, 1.20),
    (-1.25, -0.35, 1.95, 1.05),
    (1.35, -0.40, 1.85, 1.10),
    (0.15, 0.75, -1.45, 1.30),
    (-2.25, 0.35, -1.35, 1.05),
    (2.30, 0.40, -1.45, 1.05),
    (0.05, -0.85, 2.45, 0.95),
    (0.10, -0.20, 1.30, 1.15),
    (-3.10, -0.55, 0.9, 0.75),
    (3.15, -0.55, 0.7, 0.75),
];

impl Monde {
    pub fn new(graine: u64) -> Monde {
        Monde {
            visages: BETES.iter().map(|b| b.visage()).collect(),
            temps: 0.0,
            iles: [LONGTEMPS; NB_ILES],
            etapes: [[LONGTEMPS; NIVEAU_MAX]; NB_LIEUX],
            cocon: LONGTEMPS,
            cadeau: None,
            effets: Effets::new(graine),
        }
    }

    pub fn avancer(&mut self, dt: f32) {
        self.temps += dt;
        self.cocon += dt;
        self.iles.iter_mut().for_each(|t| *t += dt);
        self.etapes.iter_mut().flatten().for_each(|t| *t += dt);
        if let Some(c) = &mut self.cadeau {
            c.t += dt;
            if c.t > TRAVERSEE {
                self.cadeau = None;
            }
        }
    }

    /// Une étape vient d'être franchie : ses objets vont éclore.
    pub fn embellir(&mut self, lieu: usize, niveau: usize) {
        self.etapes[lieu][niveau - 1] = 0.0;
    }

    pub fn decouvrir(&mut self, ile: usize) {
        self.iles[ile] = 0.0;
    }

    pub fn deviner(&mut self) {
        self.cocon = 0.0;
    }

    /// Temps depuis la découverte d'une île.
    pub fn age(&self, ile: usize) -> f32 {
        self.iles[ile]
    }

    /// Pose d'une île, qui flotte doucement : un pixel plus haut, un pixel plus bas.
    pub fn base(&self, k: usize) -> Pose {
        let n = (1.3 * (self.temps * 0.55 + k as f32 * 1.9).sin()).round();
        Pose::en(caler(lieux::ile(k)) + dessus() * (n / GRAIN))
    }

    pub fn a_l_ecran(&self, cam: &Camera, k: usize) -> bool {
        let (_, y) = cam.ecran(lieux::ile(k) + v3(0.0, 0.5, 0.0));
        let marge = 4.4 * cam.echelle();
        y > -marge && y < cam.h + marge
    }

    pub fn peindre(&self, s: &mut Scene, partie: &Partie, vie: &Vie, cam: &Camera, ciel: &Ciel, choisi: Option<usize>) {
        s.vider();
        self.nuages(s, cam);
        for k in 0..NB_ILES {
            if !self.a_l_ecran(cam, k) {
                continue;
            }
            if k < partie.iles {
                self.ile(s, k, partie, vie, ciel, choisi);
                if self.iles[k] < DECOUVERTE {
                    self.pelote(s, k, 1.0, Some(self.iles[k]));
                }
            } else if partie.ile_en_vue() == Some(k) {
                self.pelote(s, k, ressort(self.cocon / 1.4), None);
            }
        }
        if let Some(c) = &self.cadeau {
            self.nuage_cadeau(s, c);
        }
    }

    // ---------- Ciel ----------

    fn nuages(&self, s: &mut Scene, cam: &Camera) {
        let t = self.temps;
        // Petits nuages derrière les îles, à la dérive.
        for i in 0..24u32 {
            let (a, b, c) = (semis(i), semis(i + 100), semis(i + 200));
            let etage = i as f32 * 0.30 - 1.2;
            let tour = (a + t * (0.0022 + 0.0022 * b)).fract();
            let bord = doux(tour * 16.0) * doux((1.0 - tour) * 16.0);
            let p = v3((tour - 0.5) * 27.0, 3.2 * etage - 2.0 - 1.5 * c, -6.5 * etage - 6.0 - 3.0 * c);
            if cam.visible(p, 2.5) {
                let taille = (0.85 + 0.75 * b) * bord;
                let m = if c > 0.55 { Mod::GrosNuage } else { Mod::PetitNuage };
                s.nuage();
                s.objet(m, Pose::en(caler(p)).tourne_y(c - 0.5).echelle(taille));
            }
        }
        // Mer de nuages, tout en bas : trois rangs qui moutonnent.
        for i in 0..27u32 {
            let (g, rang) = (semis(i + 300), i % 3);
            let x = ((i / 3) as f32 - 4.0) * 2.7 + rang as f32 * 1.1 + 0.4 * (t * 0.11 + g * 9.0).sin();
            let creux = [(-4.05, 1.2), (-4.70, 3.6), (-5.55, 6.0)][rang as usize];
            let p = v3(x, creux.0 - 0.45 * g + 0.10 * (t * 0.35 + g * 7.0).sin(), creux.1 + 0.9 * semis(i + 330));
            if cam.visible(p, 3.0) {
                let pose = Pose::en(caler(p)).tourne_y(g * 1.6 - 0.8).echelle(1.10 + 0.55 * semis(i + 350));
                s.nuage();
                s.teinte(Mod::GrosNuage, pose, [[1.0; 3], rvb(0xFFF1F6), rvb(0xFFE6EF)][rang as usize], 0.0);
            }
        }
    }

    /// Nuages qui cachent l'île suivante ; ils s'écartent quand `depart` est lancé.
    fn pelote(&self, s: &mut Scene, k: usize, arrivee: f32, depart: Option<f32>) {
        const TEINTES: [u32; NB_ILES] = [0xFFFFFF, 0xFFEAEE, 0xF1F8E2, 0xF0E8FE, 0xE8EDFF];
        let base = self.base(k);
        for (i, (x, y, z, taille)) in PELOTE.into_iter().enumerate() {
            let g = semis(i as u32 + 60);
            let souffle = 1.0 + 0.035 * (self.temps * 0.8 + g * 9.0).sin().round();
            let fuite = depart.map_or(0.0, |t| doux((t - 0.05 * i as f32) / (DECOUVERTE - 0.55)));
            let loin = 1.0 + 1.5 * fuite;
            let p = v3(x * loin, y + 0.9 * fuite, z * loin + 1.2 * fuite);
            let e = taille * souffle * arrivee * (1.0 - fuite);
            if e > 0.05 {
                s.nuage();
                s.teinte(Mod::GrosNuage, base.va(p).tourne_y(g * 1.6 - 0.8).echelle(e), rvb(TEINTES[k]), 0.02);
            }
        }
        if depart.is_none() && arrivee > 0.8 {
            for i in 0..6 {
                let g = semis(i + 90);
                let tour = self.temps * (0.25 + 0.1 * g) + g * 5.0;
                let n = tour.floor() as u32;
                let p = v3(entre(-2.6, 2.6, semis(n * 7 + i)), entre(0.9, 1.9, semis(n * 11 + i)), entre(-0.8, 2.2, semis(n * 5 + i)));
                scintille(s, base.point(p), tour.fract(), rvb(0xFFF3C2));
            }
        }
    }

    fn nuage_cadeau(&self, s: &mut Scene, c: &Cadeau) {
        let vie = doux(c.t / 1.2) * doux((TRAVERSEE - c.t) / 1.2);
        let pose = Pose::en(caler(c.position())).echelle(vie * 0.95);
        s.nuage();
        s.objet(Mod::PetitNuage, pose);
        for (i, (x, y, z)) in [(-0.24, 0.42, 0.10), (0.22, 0.44, 0.14), (0.0, 0.62, -0.10)].into_iter().enumerate() {
            s.clair();
            s.objet(Mod::Yuzu, pose.va(v3(x, y, z)).tourne_y(i as f32 * 1.7).echelle(1.15));
        }
        for i in 0..3 {
            let tour = c.t * 0.6 + i as f32 * 0.37;
            let n = tour.floor() as u32 + i * 17;
            let p = pose.point(v3(entre(-0.8, 0.8, semis(n)), entre(0.4, 1.2, semis(n + 9)), 0.3));
            scintille(s, p, tour.fract(), rvb(0xFFF3C2));
        }
    }

    // ---------- Îles et lieux ----------

    fn ile(&self, s: &mut Scene, k: usize, partie: &Partie, vie: &Vie, ciel: &Ciel, choisi: Option<usize>) {
        let nait = self.iles[k];
        let base = self.base(k).echelle(0.02 + 0.98 * ressort((nait - 0.30) / 1.4));
        s.groupe(Contour::Net);
        s.objet(ILES[k], base);
        for (i, d) in DECORS[k].iter().enumerate() {
            self.objet(s, d, base, ressort((nait - 0.85 - 0.05 * i as f32) / 0.9), 0.0, false, ciel);
        }
        for l in (0..NB_LIEUX).filter(|&l| LIEUX[l].ile == k) {
            self.lieu(s, l, base, partie, vie, ciel, choisi == Some(l));
        }
        for inv in vie.invites.iter().filter(|i| i.ile == k) {
            self.invite(s, inv, base);
        }
        if nait > 1.5 {
            self.petales(s, k, base, ciel);
        }
    }

    /// Pétales au vent ; la nuit, des lucioles.
    fn petales(&self, s: &mut Scene, k: usize, base: Pose, ciel: &Ciel) {
        const TEINTES: [u32; NB_ILES] = [0xFFF0B8, 0xFFB7CA, 0xC2E49C, 0xD0B9F7, 0xFFF3C0];
        let t = self.temps;
        for i in 0..8u32 {
            let g = semis(k as u32 * 20 + i);
            let c = t / (8.0 + 5.0 * g) + g * 3.0;
            let (a, tour) = (c.fract(), c.floor() as u32);
            let (u, w) = (semis(tour * 13 + i), semis(tour * 29 + i + 7));
            let x = -3.6 + 6.0 * u + 0.9 * a + 0.25 * (t * 1.3 + g * 9.0).sin();
            let p = base.point(v3(x, 2.8 - 3.2 * a, -3.0 + 4.8 * w + 0.5 * a));
            if k == NB_ILES - 1 {
                scintille(s, p, (t * 0.5 + g * 7.0).fract(), rvb(TEINTES[k]));
            } else if (0.03..0.94).contains(&a) {
                let image = [Image::Petale1, Image::Petale3, Image::Petale2, Image::Petale3][((t * 3.0 + g * 9.0) as usize) % 4];
                s.grains.push(Grain::dessin(image, p).teint(rvb(TEINTES[k]), 1.0));
            }
        }
        if ciel.nuit > 0.3 {
            for i in 0..9u32 {
                let g = semis(k as u32 * 31 + i + 500);
                let p = v3(
                    3.3 * (t * 0.13 + g * 40.0).sin(),
                    0.75 + 0.45 * (t * 0.4 + g * 25.0).sin(),
                    2.7 * (t * 0.11 + g * 63.0).cos(),
                );
                let force = seuil(0.3, 1.0, ciel.nuit) * (0.55 + 0.6 * (t * 1.6 + g * 80.0).sin());
                if force > 0.15 {
                    let image = if force > 0.7 { Image::Lueur } else { Image::Point };
                    s.grains.push(Grain::dessin(image, base.point(p)).teint(rvb(0xFFF6A8), 1.0).avance(0.3));
                }
            }
        }
    }

    /// Pose et dessine un objet du décor, avec son petit mouvement.
    fn objet(&self, s: &mut Scene, o: &Objet, base: Pose, pop: f32, eclat: f32, choisi: bool, ciel: &Ciel) {
        if pop < 0.02 {
            return;
        }
        let t = self.temps;
        let g = o.p.x * 1.7 + o.p.z * 2.3;
        // Un va-et-vient de quelques pixels, par paliers.
        let bat = |v: f32, ampleur: f32| (v.sin() * ampleur).round() / GRAIN;
        let p = base.va(o.p);
        let p = match o.jeu {
            Jeu::Fixe => p.tourne_y(o.cap),
            Jeu::Vent => p.tourne_z(0.030 * (1.2 * (t * 0.9 + g).sin()).round()).tourne_y(o.cap),
            Jeu::Flotte => {
                let p = p.va(v3(bat(t * 0.31 + g, 1.4), bat(t * 1.5 + g, 0.8) - 0.045, bat(t * 0.27 + g, 1.4)));
                p.tourne_z(0.10 * (t * 1.1 + g).sin().round()).tourne_y(o.cap)
            }
            Jeu::Plane => Pose::en(p.origine() + dessus() * bat(t * 0.7 + g, 1.8)).tourne_y(o.cap),
        };
        let p = p.echelle(o.taille * pop);
        s.groupe(if choisi { Contour::Choisi } else { contour(o.m) });
        s.teinte(o.m, p, o.teinte.map_or([1.0; 3], rvb), eclat);
        self.lumiere(s, o.m, p, ciel);
        match o.m {
            Mod::Panier => self.vapeur(s, p.point(v3(0.0, 0.30, 0.0)), 0.12, 0.75, 3, 0.55, ciel),
            Mod::Theiere => self.vapeur(s, p.point(v3(0.42, 0.36, 0.0)), 0.05, 0.6, 2, 0.45, ciel),
            Mod::Kotatsu => self.vapeur(s, p.point(v3(-0.48, 0.80, 0.22)), 0.04, 0.45, 2, 0.4, ciel),
            _ => {}
        }
    }

    /// La nuit, lanternes, lampions et lune éclairent autour d'eux.
    fn lumiere(&self, s: &mut Scene, m: Mod, p: Pose, ciel: &Ciel) {
        if ciel.nuit < 0.02 {
            return;
        }
        let (q, force, halo) = match m {
            Mod::Lanterne => (LANTERNE_LUEUR, 1.0, 0.95),
            Mod::Guirlande => (v3(0.0, 1.15, 0.12), 0.75, 0.0),
            Mod::Ponton => (v3(0.0, 1.0, -0.30), 0.85, 1.0),
            Mod::Lune => (v3(-0.2, 0.0, 0.5), 0.9, 1.7),
            Mod::Etoile => (v3(0.0, 0.0, 0.1), 0.25, 0.9),
            _ => return,
        };
        let q = p.point(q);
        // La flamme tremble, par à-coups.
        let vacille = 1.0 + 0.06 * (self.temps * 5.0 + q.x * 5.0).sin().round();
        s.lampes.push((q, force * ciel.nuit * vacille));
        if halo > 0.0 {
            let r = halo * GRAIN * 0.42 * vacille;
            s.grains.push(Grain::disque(q, r, r, rvb(0xFFD694), 0.16 * ciel.nuit));
            s.grains.push(Grain::disque(q, r * 0.6, r * 0.6, rvb(0xFFE4B0), 0.18 * ciel.nuit));
        }
    }

    /// Volutes de vapeur au-dessus d'un disque : des bouffées rondes qui montent et rapetissent.
    #[allow(clippy::too_many_arguments)]
    fn vapeur(&self, s: &mut Scene, centre: V3, rayon: f32, haut: f32, nb: u32, force: f32, ciel: &Ciel) {
        let couleur = melange([1.0; 3], rvb(0xD9D4FA), ciel.nuit * 0.8);
        let g0 = (centre.x * 13.0 + centre.z * 7.0).abs() as u32;
        for i in 0..nb {
            let g = semis(g0 + i * 3);
            let c = self.temps / (3.4 + 1.8 * g) + g * 7.0;
            let (k, tour) = (c.fract(), c.floor() as u32);
            let a = semis(tour * 17 + i + g0) * TAU;
            let r = rayon * semis(tour * 23 + i * 5 + g0).sqrt();
            let derive = 0.14 * (self.temps * 0.9 + g * 9.0).sin() * k;
            let p = centre + v3(a.cos() * r + derive, haut * k, a.sin() * r);
            let gros = (1.2 + 3.4 * rayon.min(1.0) * (0.6 + 0.6 * g)) * (k * PI).sin().powf(0.7);
            if gros > 0.6 {
                let alpha = force * if k < 0.55 { 0.42 } else { 0.28 };
                s.grains.push(Grain::disque(p, gros, gros * 0.85, couleur, alpha));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn lieu(&self, s: &mut Scene, l: usize, base: Pose, partie: &Partie, vie: &Vie, ciel: &Ciel, choisi: bool) {
        let plan = &PLANS[l];
        let niveau = partie.niveaux[l];
        let sol = base.va(plan.centre);
        if niveau == 0 {
            if self.iles[LIEUX[l].ile] > 1.6 {
                for o in plan.objets.iter().filter(|o| o.niveau == 1 && o.jeu != Jeu::Flotte) {
                    s.silhouette();
                    s.objet(o.m, sol.va(o.p).tourne_y(o.cap).echelle(o.taille));
                }
            }
            return;
        }
        // Tout le lieu tressaille de joie quand on l'embellit.
        let dernier = self.etapes[l][niveau - 1];
        let joie = if niveau > 1 { 1.0 + 0.05 * (-dernier * 3.2).exp() * (dernier * 15.0).sin() } else { 1.0 };
        let eclat = 0.35 * (-dernier * 3.5).exp();
        let sol_vif = sol.echelle(joie);
        let mut rangs = [0u8; NIVEAU_MAX];
        for o in plan.objets.iter().filter(|o| o.niveau <= niveau) {
            let rang = &mut rangs[o.niveau - 1];
            let pop = ressort((self.etapes[l][o.niveau - 1] - 0.10 * *rang as f32) / 0.9);
            *rang += 1;
            self.objet(s, o, sol_vif, pop, eclat, choisi, ciel);
        }
        self.eaux(s, l, sol, partie, vie, ciel);
        if plan.repos == Repos::Balancoire {
            for (i, place) in plan.places[..partie.places(l)].iter().enumerate() {
                let assis = vie.invites.iter().find(|v| v.lieu == Some((l, i)) && v.geste == Geste::Repos(Repos::Balancoire));
                let angle = assis.map_or(0.035 * (self.temps * 1.1 + i as f32 * 2.0).sin(), balancement);
                s.groupe(Contour::Leger);
                s.teinte(Mod::Siege, sol.va(place.p).tourne_x(angle).echelle(self.eclosion(l, i)), [1.0; 3], eclat);
            }
        }
    }

    /// Avancée de l'apparition d'une place, ouverte par l'un des niveaux.
    fn eclosion(&self, l: usize, place: usize) -> f32 {
        let n = (1..=NIVEAU_MAX).find(|&n| places(l, n) > place).unwrap_or(1);
        ressort((self.etapes[l][n - 1] - 0.15) / 0.9)
    }

    fn eaux(&self, s: &mut Scene, l: usize, sol: Pose, partie: &Partie, vie: &Vie, ciel: &Ciel) {
        let plan = &PLANS[l];
        let (fond, clair, motif) = teintes_eau(l);
        // Autour de chaque baigneur, des ronds dans l'eau.
        let baigneurs = vie.invites.iter().filter(|v| v.eau > 0.3 && v.lieu.is_some_and(|(q, _)| q == l));
        let base = self.base(LIEUX[l].ile);
        let ondes: Vec<[f32; 4]> = baigneurs
            .map(|v| {
                let q = base.point(v.p);
                [q.x, q.z, v.eau * if v.geste == Geste::Nage { 0.95 } else { 0.42 }, v.graine * TAU]
            })
            .collect();
        let brise = [sol.origine().x + 0.4, sol.origine().z + 0.7, 0.16, 0.0];
        match plan.repos {
            Repos::Bain => {
                let pop = self.eclosion(l, 0);
                let (rayon, forme) = match l {
                    2 => (1.0, FormeEau::Coeur),
                    4 => (1.64, FormeEau::Rond),
                    _ => (1.71, FormeEau::Rond),
                };
                let y = plan.places[0].p.y;
                let pose = sol.va(v3(0.0, y * pop.min(1.0), 0.0)).echelle(rayon * pop);
                let ondes = if ondes.is_empty() { vec![brise] } else { ondes };
                s.eaux.push(Eau { forme, pose, fond, clair, motif, ondes });
                self.vapeur(s, sol.point(v3(0.0, y, -0.1)), 1.25, 1.55, 11, pop.min(1.0), ciel);
            }
            Repos::Tonneau => {
                for (i, place) in plan.places[..partie.places(l)].iter().enumerate() {
                    let pop = self.eclosion(l, i);
                    let centre = v3(place.p.x, place.p.y * pop.min(1.0), place.p.z);
                    let pose = sol.va(centre).echelle((TONNEAU + 0.05) * pop);
                    let q = pose.origine();
                    let proches = ondes.iter().filter(|o| (o[0] - q.x).hypot(o[1] - q.z) < 0.5).copied().collect();
                    s.eaux.push(Eau { forme: FormeEau::Rond, pose, fond, clair, motif, ondes: proches });
                    self.vapeur(s, q, 0.40, 1.15, 4, pop.min(1.0), ciel);
                }
            }
            _ => {}
        }
    }

    // ---------- Invités ----------

    pub fn invite(&self, s: &mut Scene, inv: &Invite, sol: Pose) {
        let b = &BETES[inv.espece];
        let visage = &self.visages[inv.espece];
        // Les poses changent quelques fois par seconde ; seul le déplacement reste fluide.
        let saccade = |v: f32| (v * CADENCE).floor() / CADENCE;
        let t = saccade(self.temps + inv.graine * 40.0);
        let tg = saccade(inv.t);
        let quatre = b.hanches.len() == 4;
        if inv.nuage.1 > 0.06 {
            let p = caler(sol.point(inv.nuage.0) + dessus() * ((t * 1.3).sin().round() / GRAIN));
            s.nuage();
            s.objet(Mod::Barque, Pose::en(p).tourne_y((inv.graine * 6.0).floor() * 0.5).echelle(inv.nuage.1));
        }
        let e = BOUILLE * b.taille * inv.taille;
        if e < 0.05 {
            return;
        }

        // Au repos, on respire et on regarde un peu autour de soi.
        let cap = match inv.geste {
            // Installé, il se tourne vers nous : c'est le moment de l'admirer.
            Geste::Repos(_) => direction(inv.cap.clamp(-0.70, 0.70)),
            _ => direction(inv.cap),
        };
        let mut haut = 0.0;
        let (mut roulis, mut tangage) = (0.0, 0.0);
        let mut etire = 1.0;
        let regard = (t * 0.31 + inv.graine * 5.0).fract();
        let mut cou = [0.0, if regard < 0.16 { 0.42 } else if regard > 0.84 { -0.42 } else { 0.0 }, 0.0];
        let mut pattes = [0.0f32; 4];
        // Les pattes avancent en diagonale.
        const DIAGONALE: [f32; 4] = [0.0, PI, PI, 0.0];
        let mut racine = Pose::en(caler(sol.point(inv.p))).tourne_y(cap);
        let mut ferme = (t * 0.27).fract() < 0.05;
        let mut dort = false;
        match inv.geste {
            Geste::Marche => {
                // Un pas en six dessins.
                let c = (inv.pas / (TAU / 6.0)).floor() * (TAU / 6.0);
                haut += c.sin().abs() * 0.07;
                roulis = c.sin() * 0.09;
                cou = [0.0; 3];
                pattes = DIAGONALE.map(|f| (c + f).sin() * 0.75);
            }
            Geste::Saute => {
                let k = (inv.t / inv.duree).clamp(0.0, 1.0);
                tangage = -0.30 * (1.0 - 2.0 * k);
                etire += 0.10 * (PI * k).sin();
                cou[1] = 0.0;
                let ouvre = (PI * k).sin() * 0.8;
                pattes = if quatre { [-ouvre, -ouvre, ouvre, ouvre] } else { [ouvre * 0.7; 4] };
            }
            Geste::Nage => {
                haut += 0.02 * inv.pas.sin().round();
                cou = [-0.10, 0.0, 0.0];
            }
            Geste::Vole => {}
            Geste::Ebroue => {
                let k = (inv.t / inv.duree).clamp(0.0, 1.0);
                let sens = if (inv.t * 14.0) as u32 % 2 == 0 { 1.0 } else { -1.0 };
                racine = racine.tourne_y(0.35 * sens * (1.0 - k));
                cou = [0.0, 0.0, 0.18 * sens * (1.0 - k)];
                ferme = true;
            }
            Geste::Repos(repos) => match repos {
                Repos::Bain | Repos::Tonneau => {
                    // Les yeux se ferment tout seuls, et se rouvrent parfois.
                    dort = inv.t > 1.1 && (t * 0.13).fract() > 0.16;
                    if dort {
                        cou[1] = 0.0;
                    }
                }
                Repos::Assis => cou[0] += 0.12 * (t * 2.6).sin().max(0.0),
                Repos::Sieste => {
                    dort = inv.t > 0.7;
                    cou[1] = 0.0;
                    etire += 0.05 * ((t * 1.5).sin() > 0.0) as u8 as f32;
                }
                Repos::Balancoire => {
                    if let Some((l, i)) = inv.lieu {
                        let a = balancement(inv);
                        let accroche = PLANS[l].centre + PLANS[l].places[i].p;
                        racine = Pose::en(caler(sol.point(accroche))).tourne_x(a).va(v3(0.0, 0.045 - CORDES, 0.0));
                        cou = [-a * 0.5, 0.0, 0.0];
                        ferme = ferme || a.abs() > 0.30;
                    }
                }
                Repos::Voeu => cou = [if inv.tient_lanterne() { -0.10 } else { -0.34 }, 0.0, 0.0],
            },
        }
        // Assis : les pattes devant. Une bête à quatre pattes se redresse sur son derrière.
        let (a, c, eau) = (inv.assis, inv.couche, inv.eau);
        let mut corps = racine;
        if quatre {
            let redresse = -0.86 * a;
            corps = corps.va(v3(0.0, (0.24 - 0.13 * c) * e, (0.02 * a - 0.30 + 0.10 * c) * e));
            corps = corps.tourne_x(redresse + tangage).va(v3(0.0, -0.24 * e, 0.30 * e));
            cou[0] += 0.74 * a - 0.06 * c;
            pattes = [
                entre(pattes[0], 0.35, a) - 1.3 * c,
                entre(pattes[1], 0.35, a) - 1.3 * c,
                entre(pattes[2], -0.75, a) - 1.3 * c,
                entre(pattes[3], -0.75, a) - 1.3 * c,
            ];
        } else {
            corps = corps.va(v3(0.0, (0.20 * c - 0.045 * a) * e, -0.06 * c * e)).tourne_x(1.40 * c + tangage);
            cou[0] -= 1.34 * c;
            pattes = pattes.map(|p| entre(p, -1.25, a) + 0.9 * c);
        }
        haut += eau * ((t * 1.6).sin().round() * 0.03 - b.tirant);
        if quatre {
            haut -= 0.22 * a * eau;
        }
        // Il se tasse en atterrissant, et sous les caresses.
        etire -= 0.17 * (-inv.atterri * 11.0).exp() * (1.0 - eau);
        if inv.caresse < 1.5 {
            etire -= 0.17 * (-inv.caresse * 4.2).exp() * (inv.caresse * 15.0).cos();
            ferme = ferme || inv.caresse < 1.1;
            dort = dort && inv.caresse > 1.1;
        }
        let large = 1.0 + (1.0 - etire) * 0.55;
        let corps = corps.va(v3(0.0, haut * e, 0.0)).tourne_z(roulis).echelle3(v3(e * large, e * etire, e * large));

        s.groupe(Contour::Net);
        s.objet(b.corps, corps);
        if eau < 0.7 {
            s.partie(1);
            for (h, angle) in b.hanches.iter().zip(pattes) {
                s.objet(b.patte, corps.va(*h).tourne_x(angle));
            }
        }
        s.partie(2);
        let tete = corps.va(b.cou).tourne_y(cou[1]).tourne_x(cou[0]).tourne_z(cou[2]);
        s.objet(b.tete, tete);
        self.bouille(s, visage, tete, ferme, dort);

        // Ce qu'il porte ou ce qu'il tient.
        if inv.coiffe > 0.01 {
            if let Some((l, _)) = inv.lieu {
                let m = PLANS[l].coiffe;
                let taille = ressort(inv.coiffe) * if m == Mod::Etoile { 0.40 } else { 1.0 };
                let leve = if m == Mod::Etoile { 0.13 } else { -0.015 };
                s.partie(3);
                s.objet(m, tete.va(b.sommet + v3(0.0, leve, 0.0)).echelle(taille));
            }
        }
        if let (Geste::Repos(Repos::Assis), Some((1, _))) = (inv.geste, inv.lieu) {
            // Un mochi, qui disparaît en trois bouchées.
            let bouchees = (inv.t / inv.duree * 3.6).floor().min(3.0);
            let reste = (1.0 - bouchees / 3.0) * ressort(inv.t / 0.6);
            if reste > 0.05 {
                s.partie(3);
                s.teinte(Mod::Mochi, corps.va(v3(0.0, 0.34, 0.33)).echelle(0.85 * reste.powf(0.4)), rvb(0xFFE3EA), 0.0);
            }
        }
        if inv.tient_lanterne() {
            let p = racine.va(v3(0.0, 1.38 + 0.04 * (t * 2.0).sin().round(), 0.05));
            s.groupe(Contour::Net);
            s.objet(Mod::LanterneVolante, p.echelle(0.72 * ressort((tg - 0.2) / 0.8)));
        }
    }

    /// Yeux et bouche, dessinés pixel par pixel là où la tête les porte.
    fn bouille(&self, s: &mut Scene, visage: &Visage, tete: Pose, ferme: bool, dort: bool) {
        let vers_oeil = -avant();
        for y in visage.yeux {
            let y = tete.fois(y);
            let face = y.vecteur(v3(0.0, 0.0, 1.0)).unitaire().scalaire(vers_oeil);
            if face < 0.28 {
                continue;
            }
            let image = if dort {
                Image::Dort
            } else if ferme {
                Image::Content
            } else {
                Image::Oeil
            };
            s.grains.push(Grain::dessin(image, y.origine()).avance(0.16));
        }
        if let Some((image, p)) = visage.bouche {
            let p = tete.fois(p);
            if p.vecteur(v3(0.0, 0.0, 1.0)).unitaire().scalaire(vers_oeil) > 0.45 {
                s.grains.push(Grain::dessin(image, p.origine()).avance(0.16));
            }
        }
    }

    /// Où toucher un invité (repère de son île) : au milieu du corps.
    pub fn milieu(inv: &Invite) -> V3 {
        let b = &BETES[inv.espece];
        let haut = if inv.baigne() { 0.32 } else { 0.55 };
        let bas = if inv.geste == Geste::Repos(Repos::Sieste) { 0.25 } else { 0.0 };
        inv.p + v3(0.0, (haut - bas) * b.taille, 0.0)
    }

    /// Les dormeurs lâchent des Z de temps en temps.
    pub fn rever(&mut self, vie: &Vie, dt: f32) {
        for inv in vie.invites.iter().filter(|i| i.geste == Geste::Repos(Repos::Sieste) && i.t > 1.2) {
            let cycle = 1.7;
            if (inv.t / cycle).floor() != ((inv.t - dt) / cycle).floor() {
                let devant = v3(0.0, 0.62, 0.45).tourne_y(inv.cap);
                let p = self.base(inv.ile).point(inv.p + devant);
                self.effets.dodo(p);
            }
        }
    }
}

/// Trait qui convient à chaque objet : net pour ce qui compte, léger pour la verdure et les nuages.
fn contour(m: Mod) -> Contour {
    match m {
        Mod::HerbeVerte | Mod::HerbeRose | Mod::HerbeLilas | Mod::HerbeBleue | Mod::Dalle | Mod::Mobile => Contour::Aucun,
        Mod::Paquerettes | Mod::Tulipes | Mod::Violettes | Mod::Myosotis | Mod::Lavande | Mod::Guirlande => Contour::Leger,
        Mod::Cailloux | Mod::Creme => Contour::Leger,
        _ => Contour::Net,
    }
}

/// Une étincelle qui s'ouvre et se referme ; `k` va de 0 à 1.
fn scintille(s: &mut Scene, p: V3, k: f32, couleur: Rvb) {
    let image = match (k * PI).sin() {
        f if f < 0.30 => return,
        f if f < 0.55 => Image::Point,
        f if f < 0.85 => Image::Etincelle1,
        _ => Image::Etincelle2,
    };
    s.grains.push(Grain::dessin(image, p).teint(couleur, 1.0).avance(0.3));
}

/// Les bêtes ne sont dessinées que sous quelques angles, comme de vraies planches de pixel art. Le
/// profil strict n'existe pas : de trois quarts, on voit toujours leur bouille.
fn direction(cap: f32) -> f32 {
    let c = angle_court(cap);
    let a = match c.abs().to_degrees() {
        d if d < 18.0 => 0.0f32,
        d if d < 48.0 => 34.0,
        d if d < 108.0 => 62.0,
        d if d < 158.0 => 138.0,
        _ => 180.0,
    };
    a.to_radians().copysign(c)
}

/// Position suivie par la caméra entre deux îles.
pub fn chemin(s: f32) -> V3 {
    let k = s.floor().clamp(0.0, (NB_ILES - 1) as f32);
    let (a, b) = (lieux::ile(k as usize), lieux::ile((k as usize + 1).min(NB_ILES - 1)));
    let t = s - k;
    // Au-delà de la dernière île, on continue tout droit dans le ciel.
    let pente = v3(0.0, 3.2, -6.5);
    v3(entre(a.x, b.x, doux(t)), a.y + pente.y * t, a.z + pente.z * t)
}
