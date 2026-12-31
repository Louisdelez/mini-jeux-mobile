//! La journée des habitants : flâner, saluer, se retrouver autour du feu, rentrer dormir.

use std::collections::VecDeque;

use crate::chemin::{chercher, proche};
use crate::icones::Humeur;
use crate::ile::{COTE, FEU, Ile, MAISONS, MARE, PONTON};
use crate::maths::{Hasard, hache};
use crate::monde::{Evenement, Grain, Lieu, Monde, orienter, orienter_vers};
use crate::paroles::VOISINS;
use crate::partie::NB_VOISINS;
use crate::persos::Vue;
use crate::temps::{Instant, Meteo};

const PAS: f32 = 27.0;

pub struct Gens {
    pub x: f32,
    pub y: f32,
    pub vue: Vue,
    pub gauche: bool,
    /// Distance parcourue ; négative à l'arrêt.
    pub marche: f32,
    pub lieu: Lieu,
    pub dort: bool,
    /// Bulle d'humeur et temps restant.
    pub bulle: Option<(Humeur, f32)>,
    /// Temps restant à faire coucou.
    pub coucou: f32,
    /// Lève les pattes de joie.
    pub joie: f32,
    chemin: VecDeque<(f32, f32)>,
    pause: f32,
    /// Attend que le joueur arrive.
    attend: f32,
    dernier_coucou: f32,
    rentre: bool,
}

#[derive(Default)]
pub struct Voisinage {
    pub gens: Vec<Gens>,
    /// Celui à qui l'on parle.
    pub parle: Option<usize>,
    /// Celui à qui l'on rend visite.
    pub visite: Option<usize>,
}

/// Coins favoris de chacun, en plus de la place et des chemins.
const COINS: [&[(f32, f32)]; NB_VOISINS] = [
    &[(560.0, 660.0), (520.0, 620.0), (470.0, 560.0)],
    &[(172.0, 490.0), (220.0, 500.0), (250.0, 520.0)],
    &[(MARE.0, MARE.1 + 46.0), (MARE.0 + 66.0, MARE.1), (312.0, 700.0)],
    &[(752.0, 540.0), (700.0, 520.0), (800.0, 470.0)],
    &[(480.0, 270.0), (420.0, 280.0), (560.0, 262.0)],
    &[(768.0, 270.0), (690.0, 270.0), (640.0, 480.0)],
    &[(350.0, 850.0), (PONTON.0 as f32, PONTON.1 as f32 - 40.0), (420.0, 850.0)],
];

pub fn nouveau_voisinage() -> Voisinage {
    let gens = (0..NB_VOISINS)
        .map(|v| Gens {
            x: MAISONS[v + 1].x as f32,
            y: MAISONS[v + 1].y as f32 + 10.0,
            vue: Vue::Face,
            gauche: false,
            marche: -1.0,
            lieu: Lieu::Dehors,
            dort: false,
            bulle: None,
            coucou: 0.0,
            joie: 0.0,
            chemin: VecDeque::new(),
            pause: 1.0,
            attend: 0.0,
            dernier_coucou: -100.0,
            rentre: false,
        })
        .collect();
    Voisinage { gens, parle: None, visite: None }
}

pub fn eveille(v: usize, q: &Instant) -> bool {
    let (a, b) = VOISINS[v].debout;
    q.reveillon() || if a < b { (a..b).contains(&q.heure) } else { q.heure >= a || q.heure < b }
}

/// L'heure du feu de camp.
pub fn veillee(q: &Instant, meteo: Meteo) -> bool {
    q.reveillon() || ((19.0..21.6).contains(&q.heure) && meteo != Meteo::Pluie)
}

fn dehors(v: usize, q: &Instant, meteo: Meteo) -> bool {
    eveille(v, q) && (veillee(q, meteo) || hache(q.jour as u64 * 24 + q.heure as u64, v as u64 + 40) % 5 != 0)
}

/// Sa place autour du feu.
fn place_au_feu(v: usize) -> (f32, f32) {
    let a = std::f32::consts::PI * (0.04 + v as f32 * 0.292);
    (FEU.0 as f32 + a.cos() * 38.0, FEU.1 as f32 + 4.0 + a.sin() * 25.0)
}

impl Voisinage {
    pub fn installer(&mut self, m: &mut Monde) {
        for v in 0..self.gens.len() {
            let q = m.instant;
            let ici = dehors(v, &q, m.meteo);
            self.gens[v].dort = !eveille(v, &q);
            if !ici {
                self.gens[v].lieu = Lieu::Chez(v + 1);
                continue;
            }
            self.gens[v].lieu = Lieu::Dehors;
            let but = if veillee(&q, m.meteo) { place_au_feu(v) } else { flaner(v, &m.ile, &mut m.hasard) };
            if let Some(p) = proche(but, 40.0, &|x, y| m.ile.libre(x, y)) {
                (self.gens[v].x, self.gens[v].y) = p;
            }
            self.gens[v].pause = m.hasard.entre(0.5, 6.0);
        }
    }

    /// Quelqu'un est-il sous le doigt ?
    pub fn touche(&self, x: f32, y: f32, lieu: Lieu) -> Option<usize> {
        self.gens
            .iter()
            .enumerate()
            .filter(|(_, g)| g.lieu == lieu && (g.x - x).abs() < 12.0 && y > g.y - 38.0 && y < g.y + 6.0)
            .max_by(|a, b| a.1.y.total_cmp(&b.1.y))
            .map(|(v, _)| v)
    }

    /// On vient vers lui : il s'arrête et attend.
    pub fn attendre(&mut self, v: usize) {
        self.gens[v].attend = 7.0;
        self.gens[v].chemin.clear();
    }

    pub fn ecouter(&mut self, v: usize, x: f32, y: f32) {
        let g = &mut self.gens[v];
        g.chemin.clear();
        g.marche = -1.0;
        g.bulle = None;
        if !g.dort {
            (g.vue, g.gauche) = orienter(x - g.x, y - g.y);
        }
        self.parle = Some(v);
    }

    pub fn finir(&mut self) {
        if let Some(v) = self.parle.take() {
            self.gens[v].pause = 3.0;
            self.gens[v].attend = 0.0;
        }
    }

    pub fn rejouir(&mut self, v: usize) {
        self.gens[v].joie = 1.8;
        self.gens[v].bulle = Some((Humeur::Coeur, 2.6));
    }

    /// Le joueur fait coucou : ceux d'à côté répondent.
    pub fn repondre(&mut self, x: f32, y: f32) {
        for g in &mut self.gens {
            if g.lieu == Lieu::Dehors && !g.dort && (g.x - x).hypot(g.y - y) < 90.0 {
                (g.vue, g.gauche) = orienter(x - g.x, y - g.y);
                g.coucou = 1.6;
                g.pause = 3.0;
                g.chemin.clear();
            }
        }
    }

    /// Le joueur entre chez lui : il est là, réveillé ou non.
    pub fn recevoir(&mut self, v: usize, q: &Instant) {
        let g = &mut self.gens[v];
        g.dort = !eveille(v, q);
        g.lieu = Lieu::Chez(v + 1);
        g.chemin.clear();
        g.marche = -1.0;
        (g.vue, g.gauche) = (Vue::Face, false);
        if let (true, Some(lit)) = (g.dort, crate::pieces::chez(v).places.iter().find(|p| p.meuble == 0)) {
            (g.x, g.y) = (lit.x as f32 * 16.0 + 10.0, lit.y as f32 * 16.0 + 32.0);
        } else {
            (g.x, g.y) = (72.0, 34.0);
            g.coucou = 1.6;
        }
        g.pause = 4.0;
        self.visite = Some(v);
    }

    pub fn au_revoir(&mut self, v: usize) {
        let g = &mut self.gens[v];
        g.pause = 1.0;
        g.chemin.clear();
        self.visite = None;
        self.parle = None;
    }

    pub fn avancer(&mut self, m: &mut Monde, dt: f32) {
        let q = m.instant;
        let feu = veillee(&q, m.meteo);
        let joueur = (m.joueur.x, m.joueur.y);
        for v in 0..self.gens.len() {
            let parle = self.parle == Some(v);
            let g = &mut self.gens[v];
            g.coucou = (g.coucou - dt).max(0.0);
            g.joie = (g.joie - dt).max(0.0);
            g.attend = (g.attend - dt).max(0.0);
            g.bulle = g.bulle.and_then(|(h, t)| (t > dt).then_some((h, t - dt)));
            let visite = self.visite == Some(v);
            if parle || (visite && g.dort) {
                if g.dort && g.bulle.is_none() {
                    g.bulle = Some((Humeur::Dodo, 3.0));
                }
                continue;
            }
            // Rentrer ou sortir, selon l'heure.
            if !visite {
                let ici = dehors(v, &q, m.meteo);
                let porte = (MAISONS[v + 1].x as f32, MAISONS[v + 1].y as f32 + 5.0);
                let vu = m.lieu == Lieu::Dehors && (g.x - joueur.0).abs() < 190.0 && (g.y - joueur.1).abs() < 260.0;
                if g.lieu == Lieu::Dehors && !ici {
                    let arrive = (g.x - porte.0).hypot(g.y - porte.1) < 10.0;
                    if arrive || !vu {
                        g.lieu = Lieu::Chez(v + 1);
                        g.dort = !eveille(v, &q);
                        g.chemin.clear();
                        g.rentre = false;
                        continue;
                    }
                    if !g.rentre && g.attend == 0.0 {
                        g.rentre = true;
                        g.chemin = chercher((g.x, g.y), porte, (COTE, COTE), &|x, y| m.ile.libre(x, y)).into();
                    }
                } else if g.lieu != Lieu::Dehors {
                    g.dort = !eveille(v, &q);
                    if !ici {
                        continue;
                    }
                    g.lieu = Lieu::Dehors;
                    (g.x, g.y) = porte;
                    (g.vue, g.pause, g.rentre) = (Vue::Face, 1.0, false);
                }
            }
            let chez = g.lieu != Lieu::Dehors;
            if g.lieu != m.lieu && chez {
                continue;
            }
            // Un coucou au joueur qui passe.
            let d = (g.x - joueur.0).hypot(g.y - joueur.1);
            if g.lieu == m.lieu && d < 52.0 && m.t - g.dernier_coucou > 75.0 && !g.rentre {
                g.dernier_coucou = m.t;
                g.coucou = 1.7;
                g.pause = 3.2;
                g.chemin.clear();
                (g.vue, g.gauche) = orienter(joueur.0 - g.x, joueur.1 - g.y);
                g.bulle = Some((if m.partie.amities[v].coeurs() >= 2 { Humeur::Coeur } else { Humeur::Soleil }, 2.2));
            }
            if g.attend > 0.0 || g.coucou > 0.0 {
                g.marche = -1.0;
                if g.attend > 0.0 && d < 60.0 {
                    (g.vue, g.gauche) = orienter(joueur.0 - g.x, joueur.1 - g.y);
                }
                continue;
            }
            // Marcher.
            if let Some(but) = g.chemin.front().copied() {
                let (dx, dy) = (but.0 - g.x, but.1 - g.y);
                let l = dx.hypot(dy);
                let pas = PAS * dt * if feu && !chez { 1.35 } else { 1.0 };
                if l <= pas + 0.2 {
                    (g.x, g.y) = but;
                    g.chemin.pop_front();
                    if g.chemin.is_empty() {
                        g.marche = -1.0;
                        g.pause = m.hasard.entre(3.0, 11.0);
                    }
                } else {
                    (g.vue, g.gauche) = orienter_vers(dx / l, dy / l, g.vue, g.gauche);
                    g.x += dx / l * pas;
                    g.y += dy / l * pas;
                    g.marche = g.marche.max(0.0) + pas;
                }
                continue;
            }
            g.marche = -1.0;
            g.pause -= dt;
            // Autour du feu, on se tourne vers les flammes.
            let place = place_au_feu(v);
            let assis_au_feu = feu && !chez && (g.x - place.0).hypot(g.y - place.1) < 14.0;
            if assis_au_feu {
                (g.vue, g.gauche) = if (g.x - FEU.0 as f32).abs() > 18.0 { (Vue::Cote, g.x > FEU.0 as f32) } else if g.y > FEU.1 as f32 { (Vue::Dos, false) } else { (Vue::Face, false) };
            }
            if g.pause > 0.0 {
                if g.bulle.is_none() && m.hasard.chance(dt * 0.05) {
                    let h = if feu { *m.hasard.choix(&[Humeur::Note, Humeur::Coeur, Humeur::Note]) } else { *m.hasard.choix(&[Humeur::Note, Humeur::Soleil, Humeur::Fleur, Humeur::Idee, Humeur::Points]) };
                    g.bulle = Some((h, 2.4));
                }
                continue;
            }
            g.pause = m.hasard.entre(3.0, 9.0);
            if assis_au_feu {
                if q.reveillon() {
                    g.joie = 1.4;
                }
                continue;
            }
            if chez {
                let Some(p) = &m.piece else { continue };
                let but = (m.hasard.entre(10.0, p.l as f32 * 16.0 - 10.0), m.hasard.entre(20.0, p.h as f32 * 16.0 - 14.0));
                if p.libre(but.0, but.1) {
                    let c = chercher((g.x, g.y), but, p.taille(), &|x, y| p.libre(x, y));
                    g.chemin = c.into();
                }
                continue;
            }
            // Parfois, on regarde juste autour de soi.
            if !feu && m.hasard.chance(0.35) {
                (g.vue, g.gauche) = *m.hasard.choix(&[(Vue::Face, false), (Vue::Cote, true), (Vue::Cote, false), (Vue::Face, false)]);
                continue;
            }
            let but = if feu { place } else { flaner(v, &m.ile, &mut m.hasard) };
            // Une promenade à la fois : chercher son chemin demande un peu de réflexion.
            if let Some(but) = proche(but, 30.0, &|x, y| m.ile.libre(x, y)) {
                g.chemin = chercher((g.x, g.y), but, (COTE, COTE), &|x, y| m.ile.libre(x, y)).into();
            }
        }
        // Les ronflements montent en petites bulles.
        for g in &self.gens {
            if g.coucou > 0.0 && g.lieu == m.lieu && m.hasard.chance(dt * 1.5) {
                m.semer(Grain::Note, g.x + 9.0, g.y - 34.0, 3.0, -9.0, 1.0);
            }
        }
    }
}

/// Un but de promenade : un coin favori, ou un endroit au hasard pas trop loin.
fn flaner(v: usize, ile: &Ile, h: &mut Hasard) -> (f32, f32) {
    if h.chance(0.25) {
        return (FEU.0 as f32 + h.entre(-60.0, 60.0), FEU.1 as f32 + h.entre(-20.0, 50.0));
    }
    let c = *h.choix(COINS[v]);
    for _ in 0..20 {
        let p = (c.0 + h.entre(-46.0, 46.0), c.1 + h.entre(-34.0, 34.0));
        if ile.libre(p.0, p.1) {
            return p;
        }
    }
    c
}

/// Gagne de l'amitié ; annonce le cœur s'il vient d'en gagner un.
pub fn rapprocher(m: &mut Monde, v: usize, points: u16) -> bool {
    let avant = m.partie.amities[v].coeurs();
    m.partie.amities[v].points = m.partie.amities[v].points.saturating_add(points);
    let apres = m.partie.amities[v].coeurs();
    if apres > avant {
        m.partie.courrier.push(crate::partie::Lettre { de: v as u8, texte: avant as u8, cadeau: Some(VOISINS[v].cadeaux[avant]) });
        m.evenements.push(Evenement::Coeur(v));
        return true;
    }
    false
}
