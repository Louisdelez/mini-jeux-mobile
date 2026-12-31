//! Trois petits jeux du coffre à jouets. On n'y perd jamais : une erreur fait rire, puis on continue.

use crate::maths::{Hasard, lisse, suivre};
use crate::monde::{Evenement, Genre, Grain, Monde, Son};
use crate::partie::{Besoin, Habitude};
use crate::pompon::{Bouche, Bras, Yeux};

pub const NOMS: [&str; 3] = ["Pluie d’étoiles", "Petite chanson", "Cache-cache"];
pub const REGLES: [&str; 3] = [
    "Glisse le doigt : il court attraper ce qui tombe du ciel.",
    "Écoute sa chanson, puis rejoue-la sur les clochettes.",
    "Il se cache sous un panier. Suis-le des yeux, puis touche le bon.",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Chute {
    Petite,
    Grosse,
    Coeur,
    /// Un nuage : on est mouillé, et c'est tout.
    Nuage,
}

/// Durée de la pluie d'étoiles, en secondes.
pub const PLUIE: f32 = 40.0;
/// La chanson s'arrête, applaudie, à cette longueur.
pub const REFRAIN: usize = 8;
pub const MANCHES: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Chant {
    /// Il chante : note en cours, temps écoulé.
    Ecoute(usize, f32),
    /// À nous : note attendue.
    Repete(usize),
    Bravo(f32),
    Oups(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cache {
    /// Il file sous un panier.
    Montre(f32),
    /// Deux paniers s'échangent : temps écoulé, échanges restants.
    Melange(f32, usize, usize, usize),
    Cherche,
    /// Panier soulevé et temps écoulé.
    Leve(usize, f32),
}

pub enum Partie3 {
    Pluie { chutes: Vec<(Chute, f32, f32, f32)>, prochaine: f32, mouille: f32 },
    Chanson { air: Vec<usize>, etat: Chant, allume: Option<(usize, f32)> },
    Cache { etat: Cache, ou: usize, manche: usize, places: [usize; 3] },
}

pub struct MiniJeu {
    pub rang: usize,
    pub score: u32,
    pub t: f32,
    pub etat: Partie3,
    pub x: f32,
    but: f32,
    fin: bool,
    hasard: Hasard,
    pub sortie: f32,
}

impl MiniJeu {
    pub fn new(rang: usize, graine: u64) -> MiniJeu {
        let mut hasard = Hasard::new(graine);
        let etat = match rang {
            0 => Partie3::Pluie { chutes: Vec::new(), prochaine: 0.8, mouille: 0.0 },
            1 => Partie3::Chanson { air: (0..2).map(|_| hasard.entier(4)).collect(), etat: Chant::Ecoute(0, -0.8), allume: None },
            _ => Partie3::Cache { etat: Cache::Montre(0.0), ou: hasard.entier(3), manche: 0, places: [0, 1, 2] },
        };
        MiniJeu { rang, score: 0, t: 0.0, etat, x: 0.0, but: 0.0, fin: false, hasard, sortie: 0.0 }
    }

    pub fn fini(&self) -> bool {
        self.fin
    }

    /// Les étoiles gagnées pour ce score.
    pub fn gain(rang: usize, score: u32) -> u32 {
        match rang {
            0 => (score / 3).clamp(3, 16),
            1 => (score * 2).clamp(3, 16),
            _ => (score * 2 + 1).clamp(3, 13),
        }
    }

    /// Arrête la partie et compte ce qu'elle a rapporté.
    fn finir(&mut self, m: &mut Monde) {
        self.fin = true;
        let v = m.veillee();
        m.partie.moi_mut().soigner(Besoin::Joie, 0.40, Habitude::Jeux, v);
        m.partie.records[self.rang] = m.partie.records[self.rang].max(self.score);
        let n = MiniJeu::gain(self.rang, self.score);
        m.partie.etoiles += n;
        m.evenements.push(Evenement::Gagne(n));
        m.evenements.push(Evenement::JeuFini(self.rang, self.score));
        m.acteur.x = 0.0;
        m.acteur.mimer(Yeux::Joie, Bouche::Ouverte, Bras::Hourra, 2.0);
        m.acteur.sauter(140.0);
    }

    /// Place des clochettes et des paniers, comptée depuis le milieu.
    pub fn colonne(n: usize, sur: usize, large: f32) -> f32 {
        (n as f32 - (sur as f32 - 1.0) / 2.0) * (large / sur as f32).min(72.0)
    }

    pub fn avancer(&mut self, dt: f32, m: &mut Monde) {
        self.t += dt;
        let large = m.cotes.w as f32;
        m.acteur.vibre_dans_le_jeu(dt);
        match &mut self.etat {
            Partie3::Pluie { chutes, prochaine, mouille } => {
                let bord = (large / 2.0 - 24.0).min(150.0);
                let avant = self.x;
                self.x = suivre(self.x, self.but.clamp(-bord, bord), 11.0, dt);
                let v = (self.x - avant) / dt.max(0.001);
                m.acteur.pas = if v.abs() > 8.0 { m.acteur.pas + dt * 16.0 } else { 0.0 };
                m.acteur.penche = suivre(m.acteur.penche, (-v * 0.05).clamp(-7.0, 7.0), 12.0, dt);
                *mouille = (*mouille - dt).max(0.0);
                *prochaine -= dt;
                if *prochaine <= 0.0 && self.t < PLUIE - 2.5 {
                    // Une averse un peu plus drue à mesure qu'on avance.
                    *prochaine = 0.78 - 0.36 * (self.t / PLUIE);
                    let c = [Chute::Petite, Chute::Grosse, Chute::Coeur, Chute::Nuage][self.hasard.poids(&[0.68, 0.12, 0.08, 0.12])];
                    let x = self.hasard.entre(-bord, bord);
                    chutes.push((c, x, -(m.cotes.sol as f32) - 10.0, self.hasard.entre(74.0, 112.0) + self.t * 1.1));
                }
                let p = m.plan();
                let mut prises = Vec::new();
                chutes.retain_mut(|(c, x, y, v)| {
                    *y += *v * dt;
                    if (*x - self.x).abs() < p.rx + 7.0 && *y > -p.ry * 2.0 - 5.0 && *y < 2.0 {
                        prises.push((*c, *x, *y));
                        return false;
                    }
                    *y < 6.0
                });
                for (c, x, y) in prises {
                    let (points, son) = match c {
                        Chute::Petite => (1, Son::Etoile),
                        Chute::Grosse => (3, Son::Etincelle),
                        Chute::Coeur => (2, Son::Coeur),
                        Chute::Nuage => (0, Son::Mouille),
                    };
                    self.score += points;
                    m.evenements.push(Evenement::Son(son));
                    if c == Chute::Nuage {
                        *mouille = 1.1;
                        for _ in 0..9 {
                            let (vx, vy) = (self.hasard.entre(-70.0, 70.0), self.hasard.entre(-90.0, -20.0));
                            m.grains.push(Grain { genre: Genre::Goutte, x, y, vx, vy, age: 0.0, duree: 0.6 });
                        }
                        m.acteur.mimer(Yeux::Clos, Bouche::Rond, Bras::Repos, 0.9);
                    } else {
                        m.scintiller(x, y, 2 + points as usize);
                        m.acteur.mimer(if c == Chute::Coeur { Yeux::Coeurs } else { Yeux::Joie }, Bouche::Ouverte, Bras::Hourra, 0.5);
                        m.acteur.rebondir(1.4);
                    }
                }
                if self.t > PLUIE {
                    self.finir(m);
                }
            }
            Partie3::Chanson { air, etat, allume } => {
                if let Some((_, t)) = allume {
                    *t -= dt;
                    if *t <= 0.0 {
                        *allume = None;
                    }
                }
                match etat {
                    Chant::Ecoute(n, t) => {
                        let pas = (0.62 - air.len() as f32 * 0.02).max(0.42);
                        let avant = *t;
                        *t += dt;
                        if avant < 0.0 && *t >= 0.0 || avant == 0.0 {
                            let k = air[*n];
                            *allume = Some((k, pas * 0.75));
                            m.evenements.push(Evenement::Son(Son::Note(k)));
                            m.acteur.mimer(Yeux::Joie, Bouche::Chante, Bras::Repos, pas * 0.7);
                            m.acteur.rebondir(1.2);
                            let vx = self.hasard.entre(-12.0, 12.0);
                            let y = -m.plan().ry * 2.0;
                            m.grains.push(Grain { genre: Genre::Note, x: 14.0, y, vx, vy: -30.0, age: 0.0, duree: 1.2 });
                        }
                        if *t >= pas {
                            if *n + 1 < air.len() {
                                (*n, *t) = (*n + 1, -0.001);
                            } else {
                                *etat = Chant::Repete(0);
                            }
                        }
                    }
                    Chant::Repete(_) => {}
                    Chant::Bravo(t) => {
                        *t += dt;
                        if *t > 1.1 {
                            if air.len() >= REFRAIN {
                                self.finir(m);
                                return;
                            }
                            let mut k = self.hasard.entier(4);
                            // Jamais trois fois la même note de suite.
                            if air.len() > 1 && air[air.len() - 1] == k && air[air.len() - 2] == k {
                                k = (k + 1) % 4;
                            }
                            air.push(k);
                            *etat = Chant::Ecoute(0, -0.3);
                        }
                    }
                    Chant::Oups(t) => {
                        *t += dt;
                        if *t > 1.2 {
                            *etat = Chant::Ecoute(0, -0.3);
                        }
                    }
                }
            }
            Partie3::Cache { etat, ou, manche, places } => match etat {
                Cache::Montre(t) => {
                    let avant = *t;
                    *t += dt;
                    let but = MiniJeu::colonne(places[*ou], 3, large);
                    self.x = suivre(self.x, but, 6.0, dt);
                    if avant < 0.25 && *t >= 0.25 {
                        m.acteur.sauter(130.0);
                        m.evenements.push(Evenement::Son(Son::Couine(1.25)));
                    }
                    if *t > 1.9 {
                        let n = 3 + *manche;
                        *etat = Cache::Melange(0.0, n, 0, 1);
                        choisir(etat, &mut self.hasard);
                        m.evenements.push(Evenement::Son(Son::Pose));
                    }
                }
                Cache::Melange(t, reste, a, b) => {
                    *t += dt / (0.62 - 0.055 * *manche as f32);
                    if *t >= 1.0 {
                        places.swap(*a, *b);
                        m.evenements.push(Evenement::Son(Son::Glisse));
                        if *reste <= 1 {
                            *etat = Cache::Cherche;
                        } else {
                            (*t, *reste) = (0.0, *reste - 1);
                            choisir(etat, &mut self.hasard);
                        }
                    }
                }
                Cache::Cherche => {}
                Cache::Leve(n, t) => {
                    *t += dt;
                    let trouve = n == ou;
                    self.x = MiniJeu::colonne(places[*ou], 3, large);
                    if *t > if trouve { 1.5 } else { 1.9 } {
                        *manche += 1;
                        if *manche >= MANCHES {
                            self.finir(m);
                            return;
                        }
                        *ou = self.hasard.entier(3);
                        *etat = Cache::Montre(0.0);
                    }
                }
            },
        }
    }

    pub fn poser(&mut self, x: f32, y: f32, m: &mut Monde) {
        self.but = x;
        let large = m.cotes.w as f32;
        match &mut self.etat {
            Partie3::Pluie { .. } => {}
            Partie3::Chanson { air, etat, allume } => {
                let Chant::Repete(n) = *etat else { return };
                let Some(k) = (0..4).find(|k| (x - MiniJeu::colonne(*k, 4, large)).abs() < 25.0) else { return };
                if y < 8.0 {
                    return;
                }
                *allume = Some((k, 0.32));
                m.evenements.push(Evenement::Son(Son::Note(k)));
                if air[n] == k {
                    if n + 1 < air.len() {
                        *etat = Chant::Repete(n + 1);
                        m.acteur.rebondir(0.8);
                    } else {
                        self.score = air.len() as u32;
                        *etat = Chant::Bravo(0.0);
                        m.acteur.mimer(Yeux::Etoiles, Bouche::Ouverte, Bras::Hourra, 1.0);
                        m.acteur.sauter(140.0);
                        m.coeurs(3);
                        m.evenements.push(Evenement::Son(Son::Etincelle));
                    }
                } else {
                    // Raté : il rit, et la rechante.
                    *etat = Chant::Oups(0.0);
                    m.acteur.mimer(Yeux::Joie, Bouche::Ouverte, Bras::Devant, 1.1);
                    m.acteur.rebondir(1.6);
                    m.evenements.push(Evenement::Son(Son::Couine(1.35)));
                }
            }
            Partie3::Cache { etat, ou, places, .. } => {
                if *etat != Cache::Cherche || !(-64.0..20.0).contains(&y) {
                    return;
                }
                let Some(n) = (0..3).find(|n| (x - MiniJeu::colonne(places[*n], 3, large)).abs() < 32.0) else { return };
                *etat = Cache::Leve(n, 0.0);
                self.x = MiniJeu::colonne(places[*ou], 3, large);
                if n == *ou {
                    self.score += 1;
                    m.acteur.mimer(Yeux::Joie, Bouche::Ouverte, Bras::Hourra, 1.4);
                    m.acteur.sauter(130.0);
                    m.evenements.push(Evenement::Son(Son::Trouve));
                    let x = self.x;
                    m.scintiller(x, -28.0, 8);
                } else {
                    m.acteur.mimer(Yeux::Joie, Bouche::Sourire, Bras::Coucou, 1.8);
                    m.evenements.push(Evenement::Son(Son::Vide));
                }
            }
        }
    }

    pub fn bouger(&mut self, x: f32, _y: f32) {
        self.but = x;
    }

    pub fn lever(&mut self) {}
}

/// Choisit les deux prochains paniers à échanger.
fn choisir(e: &mut Cache, h: &mut Hasard) {
    if let Cache::Melange(_, _, a, b) = e {
        let k = h.entier(3);
        (*a, *b) = [(0, 1), (1, 2), (0, 2)][k];
    }
}

/// Place d'un panier pendant l'échange : (x, avance vers nous).
pub fn panier(places: &[usize; 3], etat: &Cache, n: usize, large: f32) -> (f32, f32) {
    let x = MiniJeu::colonne(places[n], 3, large);
    if let Cache::Melange(t, _, a, b) = etat {
        let autre = if n == *a { Some(*b) } else if n == *b { Some(*a) } else { None };
        if let Some(o) = autre {
            let k = lisse(*t);
            let y = (k * std::f32::consts::PI).sin() * if n == *a { 14.0 } else { -9.0 };
            return (x + (MiniJeu::colonne(places[o], 3, large) - x) * k, y);
        }
    }
    (x, 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::partie::Partie;
    use crate::pompon::Stade;
    use crate::temps::{Instant, Saison};

    fn monde(rang: usize) -> Monde {
        let q = Instant { jour: 20_818, heure: 14.0, saison: Saison::Ete, date: (1, 7) };
        let mut p = Partie::new(5, 0.0);
        p.moi_mut().stade = Stade::Petit;
        let mut m = Monde::new(p, q, 0.0, 5);
        m.jeu = Some(MiniJeu::new(rang, 3));
        m
    }

    fn score(m: &Monde) -> Option<u32> {
        m.evenements.iter().find_map(|e| if let Evenement::JeuFini(_, s) = e { Some(*s) } else { None })
    }

    #[test]
    fn pluie() {
        // En suivant ce qui tombe, on attrape presque tout ; sans rien faire, on gagne quand même un peu.
        for suit in [true, false] {
            let mut m = monde(0);
            for _ in 0..(PLUIE * 60.0) as i32 + 30 {
                let cible = m.jeu.as_ref().and_then(|j| if let Partie3::Pluie { chutes, .. } = &j.etat { chutes.iter().filter(|c| c.0 != Chute::Nuage).max_by(|a, b| a.2.total_cmp(&b.2)).map(|c| c.1) } else { None });
                if let (true, Some(x)) = (suit, cible) {
                    m.bouger(x, 0.0);
                }
                m.avancer(1.0 / 60.0);
            }
            let s = score(&m).expect("la pluie s'arrête");
            assert!(if suit { s > 45 } else { s < 40 }, "suit {suit} : {s}");
            assert!(m.jeu.is_none() && m.partie.etoiles >= 23);
        }
    }

    #[test]
    fn chanson() {
        let mut m = monde(1);
        let (mut erreurs, mut rate) = (0, false);
        for _ in 0..60 * 240 {
            m.avancer(1.0 / 60.0);
            let coup = m.jeu.as_ref().and_then(|j| if let Partie3::Chanson { air, etat: Chant::Repete(n), .. } = &j.etat { Some((air[*n], air.len())) } else { None });
            if let Some((mut k, n)) = coup {
                if n == 4 && !rate {
                    (k, rate) = ((k + 1) % 4, true);
                    erreurs += 1;
                }
                m.poser(MiniJeu::colonne(k, 4, m.cotes.w as f32), 50.0, &[]);
                m.lever();
            }
            if m.jeu.is_none() {
                break;
            }
        }
        assert_eq!((score(&m), erreurs), (Some(REFRAIN as u32), 1));
    }

    #[test]
    fn cache_cache() {
        let mut m = monde(2);
        for _ in 0..60 * 120 {
            m.avancer(1.0 / 60.0);
            let coup = m.jeu.as_ref().and_then(|j| if let Partie3::Cache { etat: Cache::Cherche, ou, places, .. } = &j.etat { Some(places[*ou]) } else { None });
            if let Some(p) = coup {
                m.poser(MiniJeu::colonne(p, 3, m.cotes.w as f32), -20.0, &[]);
                m.lever();
            }
            if m.jeu.is_none() {
                break;
            }
        }
        assert_eq!(score(&m), Some(MANCHES as u32));
    }
}
