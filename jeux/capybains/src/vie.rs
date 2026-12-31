//! La vie des invités : ils arrivent sur un petit nuage, trouvent une place libre, se détendent,
//! laissent quelques yuzus et repartent. Personne n'attend, personne ne s'impatiente.
//! Les positions sont données dans le repère de chaque île.

use std::collections::VecDeque;

use crate::betes::BETES;
use crate::decor::CORDES;
use crate::economie::{LIEUX, NB_ILES, NB_LIEUX, Partie};
use crate::lieux::{MOUILLAGES, PLANS, Repos, accostage, carrefour, cote, mouillage};
use crate::maths::{Hasard, V3, angle_court, doux, suivre, v3};

const VITESSE_MARCHE: f32 = 1.35;
const VITESSE_NAGE: f32 = 0.80;
/// Distance que les promeneurs gardent entre eux.
const POLITESSE: f32 = 0.74;
const DUREE_VOL: f32 = 3.2;
/// Une place s'ouvre au prochain nuage quand il ne reste plus que ce temps à son occupant (secondes) :
/// le temps du vol et de la marche, elle sera vide à l'arrivée du suivant.
const AVANCE: f32 = 4.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Etat {
    Libre,
    Prise,
    /// Encore occupée, mais plus pour longtemps : seul un invité venu de loin peut la réserver.
    Bientot,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Geste {
    Vole,
    Marche,
    Saute,
    Nage,
    Repos(Repos),
    /// Sorti du bain, il secoue les gouttes.
    Ebroue,
}

#[derive(Clone, Copy, Debug)]
enum Action {
    Voler { vers: V3, arrivee: bool },
    Marcher(V3),
    Sauter { vers: V3, plouf: bool },
    Nager(V3),
    Profiter,
    Ebrouer,
    /// Encore une activité, ou c'est l'heure de rentrer ?
    Choisir,
}

pub enum Evenement {
    Arrivee { espece: usize },
    Plouf { ile: usize, p: V3 },
    Gouttes { ile: usize, p: V3 },
    Paiement { lieu: usize, montant: f64 },
    Lanterne { ile: usize, p: V3 },
}

pub struct Invite {
    pub espece: usize,
    pub ile: usize,
    pub p: V3,
    pub cap: f32,
    pub geste: Geste,
    /// Temps écoulé dans le geste en cours, et sa durée prévue.
    pub t: f32,
    pub duree: f32,
    /// Avancée des pas (radians).
    pub pas: f32,
    /// Hasard propre à cet invité, entre 0 et 1.
    pub graine: f32,
    /// Taille à l'écran : il grandit en arrivant de l'horizon et rapetisse en repartant.
    pub taille: f32,
    /// Lieu et place occupés.
    pub lieu: Option<(usize, usize)>,
    /// Temps depuis la dernière caresse.
    pub caresse: f32,
    /// Temps depuis le dernier atterrissage : il se tasse un peu en touchant le sol.
    pub atterri: f32,
    /// Ce qu'il porte sur la tête au bain, de 0 (rien) à 1 (bien en place).
    pub coiffe: f32,
    /// Passages en douceur d'une posture à l'autre, de 0 à 1.
    pub eau: f32,
    pub assis: f32,
    pub couche: f32,
    /// Son nuage : où il est et sa taille (il l'attend, puis se dissipe).
    pub nuage: (V3, f32),
    remercie: bool,
    lanterne_lachee: bool,
    /// Sa place est toujours à son nom.
    promise: bool,
    visites: u8,
    depart: V3,
    suite: VecDeque<Action>,
}

impl Invite {
    /// Une bête debout, au centre de son île, qui regarde devant elle.
    pub fn modele(espece: usize) -> Invite {
        Invite {
            espece,
            ile: 0,
            p: V3::ZERO,
            cap: 0.0,
            geste: Geste::Vole,
            t: 0.0,
            duree: DUREE_VOL,
            pas: 0.0,
            graine: 0.0,
            taille: 1.0,
            lieu: None,
            caresse: 1e3,
            atterri: 1e3,
            coiffe: 0.0,
            eau: 0.0,
            assis: 0.0,
            couche: 0.0,
            nuage: (V3::ZERO, 0.0),
            remercie: false,
            lanterne_lachee: false,
            promise: true,
            visites: 0,
            depart: V3::ZERO,
            suite: VecDeque::new(),
        }
    }

    /// Dans l'eau jusqu'au cou.
    pub fn baigne(&self) -> bool {
        matches!(self.geste, Geste::Nage | Geste::Repos(Repos::Bain | Repos::Tonneau))
    }

    fn assouplir(&mut self, dt: f32) {
        let vers = |v: f32, oui: bool| suivre(v, if oui { 1.0 } else { 0.0 }, 9.0, dt);
        let au_bain = matches!(self.geste, Geste::Repos(Repos::Bain | Repos::Tonneau));
        if au_bain && self.t > 0.5 {
            self.coiffe = (self.coiffe + dt / 0.7).min(1.0);
        } else if self.geste != Geste::Nage {
            self.coiffe = (self.coiffe - dt / 0.18).max(0.0);
        }
        self.eau = vers(self.eau, self.baigne());
        // Dans un tonneau, on se tient assis : il n'y a pas la place de s'allonger.
        let siege = matches!(self.geste, Geste::Repos(Repos::Assis | Repos::Balancoire | Repos::Tonneau));
        self.assis = vers(self.assis, siege);
        self.couche = vers(self.couche, self.geste == Geste::Repos(Repos::Sieste));
        // Le nuage porte l'invité, l'attend au bord quand il repart, et se dissipe quand il est descendu.
        if self.geste == Geste::Vole {
            self.nuage = (self.p, self.taille);
        } else {
            let attendu = self.suite.iter().find_map(|a| match a {
                Action::Sauter { vers, .. } if self.suite.len() <= 3 => Some(*vers),
                _ => None,
            });
            match attendu {
                Some(p) if self.lieu.is_none() => self.nuage = (p, suivre(self.nuage.1, 1.0, 4.0, dt)),
                _ => {
                    let (p, taille) = self.nuage;
                    let large = v3(p.x.signum() * 0.35, -0.10, 0.45) * dt;
                    self.nuage = (p + large, suivre(taille, 0.0, 2.2, dt));
                }
            }
        }
    }

    /// Tient encore sa lanterne (coin des vœux).
    pub fn tient_lanterne(&self) -> bool {
        self.geste == Geste::Repos(Repos::Voeu) && !self.lanterne_lachee
    }
}

pub struct Vie {
    pub invites: Vec<Invite>,
    etats: [[Etat; 5]; NB_LIEUX],
    /// Temps avant la prochaine arrivée, par île.
    prochain: [f32; NB_ILES],
    hasard: Hasard,
}

impl Vie {
    pub fn new(graine: u64) -> Vie {
        Vie { invites: Vec::new(), etats: [[Etat::Libre; 5]; NB_LIEUX], prochain: [0.4; NB_ILES], hasard: Hasard::new(graine) }
    }

    /// Un lieu vient d'ouvrir : quelqu'un arrive sans tarder.
    pub fn ouvrir(&mut self, lieu: usize) {
        self.prochain[LIEUX[lieu].ile] = 0.2;
    }

    /// Réserve une place sur l'île, de préférence ailleurs que dans `sauf`.
    /// `de_loin` : l'invité arrive en nuage, il peut prendre une place sur le point de se libérer.
    fn reserver(&mut self, partie: &Partie, ile: usize, sauf: Option<usize>, de_loin: bool) -> Option<(usize, usize)> {
        let ouverte = |e: Etat| e == Etat::Libre || (de_loin && e == Etat::Bientot);
        let mut choix: Vec<(usize, usize)> = Vec::new();
        for l in (0..NB_LIEUX).filter(|&l| LIEUX[l].ile == ile && Some(l) != sauf) {
            choix.extend((0..partie.places(l)).filter(|&i| ouverte(self.etats[l][i])).map(|i| (l, i)));
        }
        let (l, i) = *choix.get(self.hasard.entier(choix.len()))?;
        self.etats[l][i] = Etat::Prise;
        Some((l, i))
    }

    /// Qui vient ? D'abord les espèces jamais vues sur leur île, puis au hasard, avec un faible pour
    /// les habitués du coin et pour les capybaras.
    fn espece(&mut self, partie: &Partie, ile: usize) -> usize {
        let connues = (partie.iles * 2).min(BETES.len());
        for e in [ile * 2, ile * 2 + 1] {
            if partie.copains & (1 << e) == 0 && self.invites.iter().all(|i| i.espece != e) {
                return e;
            }
        }
        let poids = |e: usize| if e / 2 == ile { 3.0 } else if e == 0 { 2.0 } else { 1.0 };
        let total: f32 = (0..connues).map(poids).sum();
        let mut tirage = self.hasard.reel() * total;
        for e in 0..connues {
            tirage -= poids(e);
            if tirage < 0.0 {
                return e;
            }
        }
        0
    }

    fn accueillir(&mut self, partie: &Partie, ile: usize) -> bool {
        let Some(lieu) = self.reserver(partie, ile, None, true) else { return false };
        let espece = self.espece(partie, ile);
        let place = self.mouillage_libre(ile);
        let h = &mut self.hasard;
        // Il vient de loin, d'en bas, plutôt du côté du quai.
        let cote_arrivee = if h.reel() < 0.75 { cote(ile) } else { -cote(ile) };
        let p = v3(cote_arrivee * h.entre(5.5, 7.5), h.entre(-2.6, -1.4), h.entre(4.5, 7.0));
        let mut inv = Invite { ile, p, graine: h.reel(), taille: 0.0, nuage: (p, 0.0), depart: p, ..Invite::modele(espece) };
        inv.suite.push_back(Action::Voler { vers: mouillage(ile, place), arrivee: true });
        inv.suite.push_back(Action::Sauter { vers: accostage(ile, place), plouf: false });
        self.visiter(&mut inv, lieu);
        self.invites.push(inv);
        true
    }

    /// Un endroit où amarrer un nuage, à l'écart des autres.
    fn mouillage_libre(&mut self, ile: usize) -> usize {
        let premier = self.hasard.entier(MOUILLAGES);
        let gene = |p: V3| {
            self.invites
                .iter()
                .filter(|v| v.ile == ile)
                .flat_map(|v| {
                    let but = v.suite.iter().filter_map(|a| match a {
                        Action::Voler { vers, arrivee: true } => Some(*vers),
                        Action::Sauter { vers, .. } if v.lieu.is_none() => Some(*vers),
                        _ => None,
                    });
                    but.chain((v.nuage.1 > 0.2).then_some(v.nuage.0))
                })
                .filter(|q| q.a_plat(p) < 0.9)
                .count()
        };
        (0..MOUILLAGES).map(|i| (premier + i) % MOUILLAGES).min_by_key(|&i| gene(mouillage(ile, i))).unwrap_or(0)
    }

    /// Prévoit tout le trajet d'une visite : y aller, profiter, en ressortir.
    fn visiter(&mut self, inv: &mut Invite, (lieu, place): (usize, usize)) {
        let plan = &PLANS[lieu];
        inv.lieu = Some((lieu, place));
        inv.promise = true;
        inv.remercie = false;
        inv.lanterne_lachee = false;
        // Chacun a sa façon de longer le chemin : à l'aller d'un côté, au retour de l'autre.
        let ecart = |h: &mut Hasard, sens: f32| v3(sens * 0.16 + h.entre(-0.08, 0.08), 0.0, h.entre(-0.10, 0.10));
        let suite = &mut inv.suite;
        suite.push_back(Action::Marcher(carrefour(inv.ile) + ecart(&mut self.hasard, 1.0)));
        for q in plan.passage {
            suite.push_back(Action::Marcher(plan.centre + *q + ecart(&mut self.hasard, 0.5) * 0.6));
        }
        let bord = plan.centre + plan.passage[plan.passage.len() - 1];
        let la = plan.centre + plan.places[place].p;
        match plan.repos {
            Repos::Bain => {
                // On saute juste derrière la margelle, puis on nage jusqu'à sa place.
                let sens = (bord - plan.centre).unitaire();
                let dedans = v3(plan.centre.x + sens.x * 1.02, la.y, plan.centre.z + sens.z * 1.02);
                suite.push_back(Action::Sauter { vers: dedans, plouf: true });
                suite.push_back(Action::Nager(la));
                suite.push_back(Action::Profiter);
                suite.push_back(Action::Nager(dedans));
                suite.push_back(Action::Sauter { vers: bord, plouf: false });
                suite.push_back(Action::Ebrouer);
            }
            Repos::Tonneau => {
                suite.push_back(Action::Sauter { vers: la, plouf: true });
                suite.push_back(Action::Profiter);
                suite.push_back(Action::Sauter { vers: bord, plouf: false });
                suite.push_back(Action::Ebrouer);
            }
            Repos::Assis | Repos::Sieste | Repos::Balancoire | Repos::Voeu => {
                let siege = if plan.repos == Repos::Balancoire { la + v3(0.0, 0.045 - CORDES, 0.0) } else { la };
                suite.push_back(Action::Sauter { vers: siege, plouf: false });
                suite.push_back(Action::Profiter);
                suite.push_back(Action::Sauter { vers: bord, plouf: false });
            }
        }
        for q in plan.passage.iter().rev().skip(1) {
            suite.push_back(Action::Marcher(plan.centre + *q + ecart(&mut self.hasard, -0.5) * 0.6));
        }
        suite.push_back(Action::Choisir);
    }

    pub fn avancer(&mut self, dt: f32, partie: &Partie, evenements: &mut Vec<Evenement>) {
        for ile in 0..partie.iles {
            self.prochain[ile] -= dt;
            if self.prochain[ile] <= 0.0 {
                self.prochain[ile] = if self.accueillir(partie, ile) { self.hasard.entre(1.1, 2.0) } else { 0.3 };
            }
        }
        let mut invites = std::mem::take(&mut self.invites);
        for inv in &mut invites {
            inv.caresse += dt;
            inv.atterri += dt;
            self.jouer(inv, dt, partie, evenements);
            inv.assouplir(dt);
        }
        invites.retain(|i| !i.suite.is_empty());
        se_croiser(&mut invites, dt);
        self.invites = invites;
    }

    fn jouer(&mut self, inv: &mut Invite, dt: f32, partie: &Partie, evenements: &mut Vec<Evenement>) {
        let Some(action) = inv.suite.front().copied() else { return };
        inv.t += dt;
        let fini = match action {
            Action::Voler { vers, arrivee } => {
                let k = (inv.t / DUREE_VOL).clamp(0.0, 1.0);
                inv.geste = Geste::Vole;
                inv.duree = DUREE_VOL;
                // Courbe souple : on ralentit en accostant, on accélère en repartant.
                let u = if arrivee { 1.0 - (1.0 - k).powi(2) } else { k * k };
                let avant = inv.p;
                let milieu = inv.depart.vers(vers, 0.5) + v3(0.0, 0.55, 0.0);
                inv.p = inv.depart.vers(milieu, u).vers(milieu.vers(vers, u), u);
                let sens = inv.p - avant;
                if sens.x.hypot(sens.z) > 1e-4 {
                    // De trois quarts : on voit toujours un peu son museau.
                    let cap = sens.x.atan2(sens.z).clamp(-1.9, 1.9);
                    inv.cap = tourner(inv.cap, cap, 5.0, dt);
                }
                inv.taille = if arrivee { doux(k * 3.5) } else { doux((1.0 - k) * 3.5) };
                if k >= 1.0 && arrivee {
                    evenements.push(Evenement::Arrivee { espece: inv.espece });
                }
                k >= 1.0
            }
            Action::Marcher(vers) => {
                inv.geste = Geste::Marche;
                inv.pas += dt * 11.0;
                let vitesse = VITESSE_MARCHE * (0.92 + 0.16 * inv.graine);
                avancer_vers(inv, vers, vitesse, 9.0, 0.16, dt)
            }
            Action::Nager(vers) => {
                inv.geste = Geste::Nage;
                inv.pas += dt * 7.0;
                avancer_vers(inv, vers, VITESSE_NAGE, 4.0, 0.0, dt)
            }
            Action::Sauter { vers, plouf } => {
                if inv.t <= dt * 1.5 {
                    inv.depart = inv.p;
                }
                let loin = inv.depart.a_plat(vers);
                inv.geste = Geste::Saute;
                inv.duree = 0.36 + 0.12 * loin;
                let k = (inv.t / inv.duree).clamp(0.0, 1.0);
                let sommet = 0.42 + 0.16 * loin + (vers.y - inv.depart.y).abs() * 0.25;
                inv.p = inv.depart.vers(vers, k) + v3(0.0, 4.0 * sommet * k * (1.0 - k), 0.0);
                if loin > 0.05 {
                    let cap = (vers.x - inv.depart.x).atan2(vers.z - inv.depart.z);
                    inv.cap = tourner(inv.cap, cap, 14.0, dt);
                }
                if k >= 1.0 {
                    inv.atterri = 0.0;
                    if plouf {
                        evenements.push(Evenement::Plouf { ile: inv.ile, p: vers });
                    }
                }
                k >= 1.0
            }
            Action::Profiter => self.profiter(inv, dt, partie, evenements),
            Action::Ebrouer => {
                inv.geste = Geste::Ebroue;
                inv.duree = 0.6;
                if inv.t - dt <= 0.08 && inv.t > 0.08 {
                    evenements.push(Evenement::Gouttes { ile: inv.ile, p: inv.p });
                }
                inv.t >= inv.duree
            }
            Action::Choisir => {
                inv.visites += 1;
                let ici = inv.lieu.take().map(|(l, _)| l);
                let encore = inv.visites < 2 && self.hasard.reel() < 0.6;
                match if encore { self.reserver(partie, inv.ile, ici, false) } else { None } {
                    Some(place) => self.visiter(inv, place),
                    None => {
                        let k = inv.ile;
                        let place = self.mouillage_libre(k);
                        let h = &mut self.hasard;
                        let sens = if h.reel() < 0.6 { cote(k) } else { -cote(k) };
                        let horizon = v3(sens * h.entre(5.5, 7.5), h.entre(-2.4, -1.2), h.entre(5.0, 7.0));
                        inv.suite.extend([
                            Action::Marcher(carrefour(k) + v3(-0.16, 0.0, 0.05)),
                            Action::Marcher(accostage(k, place)),
                            Action::Sauter { vers: mouillage(k, place), plouf: false },
                            Action::Voler { vers: horizon, arrivee: false },
                        ]);
                    }
                }
                true
            }
        };
        if fini {
            inv.suite.pop_front();
            inv.t = 0.0;
            inv.depart = inv.p;
        }
    }

    fn profiter(&mut self, inv: &mut Invite, dt: f32, partie: &Partie, evenements: &mut Vec<Evenement>) -> bool {
        let Some((lieu, place)) = inv.lieu else { return true };
        let plan = &PLANS[lieu];
        inv.geste = Geste::Repos(plan.repos);
        inv.duree = LIEUX[lieu].duree * (0.9 + 0.2 * inv.graine);
        inv.cap = tourner(inv.cap, plan.places[place].cap, 5.0, dt);
        if plan.repos == Repos::Voeu && !inv.lanterne_lachee && inv.t > inv.duree * 0.62 {
            inv.lanterne_lachee = true;
            evenements.push(Evenement::Lanterne { ile: inv.ile, p: inv.p + v3(0.0, 1.22, 0.05) });
        }
        if inv.promise && inv.duree - inv.t < AVANCE {
            inv.promise = false;
            self.etats[lieu][place] = Etat::Bientot;
        }
        let fini = inv.t >= inv.duree;
        if fini {
            // Personne ne l'a réservée entre-temps : la place redevient libre pour tous.
            if self.etats[lieu][place] == Etat::Bientot {
                self.etats[lieu][place] = Etat::Libre;
            }
            evenements.push(Evenement::Paiement { lieu, montant: partie.gain(lieu) });
        }
        fini
    }

    /// Caresse un invité. La première de chaque visite vaut un petit pourboire.
    pub fn caresser(&mut self, i: usize, partie: &Partie) -> Option<f64> {
        let inv = self.invites.get_mut(i)?;
        inv.caresse = 0.0;
        let (lieu, _) = inv.lieu?;
        if inv.remercie || inv.geste == Geste::Vole {
            return None;
        }
        inv.remercie = true;
        Some((partie.gain(lieu) * 0.3).ceil())
    }
}

/// Angle d'une balançoire à un instant de la visite : elle démarre et s'arrête en douceur.
pub fn balancement(inv: &Invite) -> f32 {
    let force = doux(inv.t / 2.0) * doux((inv.duree - inv.t) / 1.4);
    0.42 * force * (inv.t * 2.15).sin()
}

fn tourner(cap: f32, vers: f32, vivacite: f32, dt: f32) -> f32 {
    suivre(0.0, angle_court(vers - cap), vivacite, dt) + cap
}

/// Les promeneurs s'écartent un peu quand ils se croisent.
fn se_croiser(invites: &mut [Invite], dt: f32) {
    let marche = |v: &Invite| v.geste == Geste::Marche;
    for i in 1..invites.len() {
        for j in 0..i {
            let (a, b) = (&invites[i], &invites[j]);
            if a.ile != b.ile || !marche(a) || !marche(b) {
                continue;
            }
            let ecart = v3(a.p.x - b.p.x, 0.0, a.p.z - b.p.z);
            let d = ecart.norme();
            if d < POLITESSE {
                // Face à face, chacun passe sur sa droite.
                let sens = if d > 0.02 { ecart * (1.0 / d) } else { v3(1.0, 0.0, 0.0) };
                let pousse = (sens + v3(sens.z, 0.0, -sens.x) * 0.5) * (0.75 * (1.0 - d / POLITESSE) * dt);
                invites[i].p += pousse;
                invites[j].p -= pousse;
            }
        }
    }
}

/// Avance tout droit vers un point ; vrai quand on y est, à `pres` près.
fn avancer_vers(inv: &mut Invite, vers: V3, vitesse: f32, vivacite: f32, pres: f32, dt: f32) -> bool {
    let d = vers - inv.p;
    let loin = d.x.hypot(d.z);
    let pas = vitesse * dt;
    if loin > 0.05 {
        inv.cap = tourner(inv.cap, d.x.atan2(d.z), vivacite, dt);
    }
    if loin <= pas.max(pres) {
        if pres == 0.0 {
            inv.p = vers;
        }
        return true;
    }
    inv.p += v3(d.x / loin * pas, d.y * (pas / loin).min(1.0), d.z / loin * pas);
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economie::NIVEAU_MAX;

    const DT: f32 = 1.0 / 30.0;

    /// Fait vivre une partie figée et renvoie les yuzus gagnés par seconde.
    fn observer(partie: &Partie, minutes: f32) -> (f64, usize) {
        let mut vie = Vie::new(7);
        let mut ev = Vec::new();
        let (mut total, mut foule) = (0.0, 0);
        let chauffe = 40.0;
        let images = ((minutes * 60.0 + chauffe) / DT) as usize;
        for i in 0..images {
            vie.avancer(DT, partie, &mut ev);
            for e in ev.drain(..) {
                if let Evenement::Paiement { montant, .. } = e {
                    if i as f32 * DT > chauffe {
                        total += montant;
                    }
                }
            }
            foule = foule.max(vie.invites.len());
            // Personne sur les genoux de personne.
            let assis: Vec<_> =
                vie.invites.iter().filter(|v| matches!(v.geste, Geste::Repos(_))).filter_map(|v| v.lieu).collect();
            for (k, a) in assis.iter().enumerate() {
                assert!(!assis[..k].contains(a), "deux invités à la même place : {a:?}");
            }
            for v in &vie.invites {
                assert!(v.p.norme() < 14.0 && v.cap.is_finite(), "invité perdu en {:?}", v.p);
                assert!(v.t < 25.0, "invité figé : {:?}", v.geste);
            }
        }
        (total / (minutes as f64 * 60.0), foule)
    }

    #[test]
    fn premier_bain() {
        let mut p = Partie::default();
        p.ameliorer(0);
        let mut vie = Vie::new(3);
        vie.ouvrir(0);
        let (mut ev, mut t) = (Vec::new(), 0.0);
        while !ev.iter().any(|e| matches!(e, Evenement::Paiement { .. })) {
            vie.avancer(DT, &p, &mut ev);
            t += DT;
            assert!(t < 25.0, "le premier yuzu se fait trop attendre");
        }
        assert!(matches!(ev[0], Evenement::Arrivee { espece: 0 }), "le premier invité est un capybara");
    }

    #[test]
    fn le_revenu_annonce_est_le_vrai() {
        let mut p = Partie { iles: NB_ILES, ..Partie::default() };
        for niveau in [1, 3, NIVEAU_MAX] {
            p.niveaux = [niveau; NB_LIEUX];
            let (vrai, foule) = observer(&p, 4.0);
            let part = vrai / p.revenu();
            println!("niveau {niveau} : {vrai:.0}/s au lieu de {:.0}/s ({part:.2}), {foule} invités", p.revenu());
            assert!((0.88..1.12).contains(&part), "niveau {niveau} : revenu réel {part:.2} fois l'annoncé");
            assert!(foule < 90, "trop de monde : {foule}");
        }
    }

    #[test]
    fn caresse_et_pourboire() {
        let mut p = Partie::default();
        p.ameliorer(0);
        let mut vie = Vie::new(5);
        let mut ev = Vec::new();
        while !vie.invites.iter().any(|i| matches!(i.geste, Geste::Repos(_))) {
            vie.avancer(DT, &p, &mut ev);
        }
        let i = vie.invites.iter().position(|i| matches!(i.geste, Geste::Repos(_))).unwrap();
        assert!(vie.caresser(i, &p).is_some_and(|v| v >= 1.0));
        assert_eq!(vie.caresser(i, &p), None, "un seul pourboire par visite");
        assert_eq!(vie.caresser(999, &p), None);
    }

    #[test]
    fn les_nouveaux_copains_viennent_vite() {
        let mut p = Partie { iles: NB_ILES, niveaux: [1; NB_LIEUX], ..Partie::default() };
        let mut vie = Vie::new(11);
        let mut ev = Vec::new();
        for _ in 0..(60.0 / DT) as usize {
            vie.avancer(DT, &p, &mut ev);
            for e in ev.drain(..) {
                if let Evenement::Arrivee { espece } = e {
                    p.copains |= 1 << espece;
                }
            }
        }
        assert_eq!(p.copains, 0x3FF, "au bout d'une minute, les dix espèces sont venues");
    }
}
