//! La vie à la maison, seconde par seconde : les gestes du pompon, ce que tient le doigt, les bulles, les
//! cœurs. Rien ici ne touche au navigateur : le jeu lit les `Evenement` et la scène dessine.

use std::f32::consts::TAU;

use crate::decor::{Cotes, Lieu, LIEUX, Zone};
use crate::maths::{Hasard, hache, lisse, suivre};
use crate::meubles;
use crate::minijeux::MiniJeu;
use crate::objets::{ASSIETTE, GRAINES, PLATS};
use crate::partie::{Besoin, Habitude, Partie};
use crate::pompon::{Bouche, Bras, Plan, Pose, Stade, Yeux};
use crate::temps::{Instant, Meteo};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Son {
    /// Petite voix, plus ou moins aiguë.
    Couine(f32),
    Ronron,
    Croque,
    Avale,
    Bulle,
    Eau,
    Secoue,
    Etincelle,
    Boing(f32),
    Coin,
    Lampe(bool),
    Craque,
    Eclosion,
    Lumiere,
    Grandi,
    Coeur,
    Plante,
    Arrose,
    Recolte,
    Prend,
    Pose,
    Non,
    Note(usize),
    Etoile,
    Mouille,
    Glisse,
    Trouve,
    Vide,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Evenement {
    Son(Son),
    /// Un objet de la pièce a été touché.
    Toucher(Zone),
    /// Une plante vient d'être cueillie : son espèce.
    Recolte(u8),
    /// Un pompon du jardin a été touché.
    Copain(usize),
    /// On a changé de pièce.
    Arrive(Lieu),
    Eclos,
    Grandi(Stade),
    /// Des étoiles gagnées.
    Gagne(u32),
    /// On vient de découvrir son goûter préféré.
    Prefere(u8),
    Rassasie,
    Propre,
    Endormi,
    /// Réveillé ; vrai s'il a vraiment dormi.
    Reveil(bool),
    SouffleFini,
    /// Petit jeu terminé : son rang et le score.
    JeuFini(usize, u32),
    Oeuf,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Genre {
    Coeur,
    Etoile,
    Bulle,
    Goutte,
    Miette(u32),
    Note,
    Zzz,
    Eclat,
    Vapeur,
    /// Une moitié de coquille : vrai pour le bas.
    Coquille(bool),
    Poussiere,
    Confetti(u32),
}

/// Une petite chose qui vole puis s'en va. Position comptée depuis les pieds du pompon, au repos.
#[derive(Clone, Copy, Debug)]
pub struct Grain {
    pub genre: Genre,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub age: f32,
    pub duree: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Libre,
    Marche(f32),
    /// Goûter, temps écoulé, bouchées déjà prises.
    Mange(u8, f32, u8),
    Dort(f32),
    Eclot(f32),
    /// Temps écoulé ; l'âge change au milieu.
    Grandit(f32, bool),
    /// S'ébroue après le bain.
    Secoue(f32),
    /// Respire avec nous.
    Souffle(f32),
    /// Écoute une histoire.
    Ecoute(f32),
}

/// Ce que tient le doigt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Prise {
    Rien,
    /// Caresse : chemin parcouru sur le poil.
    Caresse(f32),
    Plat(u8),
    Eponge,
    Pomme,
    Ballon,
    Zone(Zone),
    Copain(usize),
    /// Le vide : un glissé change de pièce.
    Fond,
}

pub struct Acteur {
    pub x: f32,
    pub y: f32,
    pub haut: f32,
    vh: f32,
    pub etire: f32,
    ve: f32,
    pub oreilles: f32,
    vo: f32,
    pub penche: f32,
    pub regard: (f32, f32),
    vise: (f32, f32),
    /// Prochain changement d'humeur au repos.
    ennui: f32,
    cligne: f32,
    pub pas: f32,
    /// Mimique passagère.
    mine: Option<(Yeux, Bouche, Bras, f32)>,
    pub action: Action,
    /// Gonflé tout propre : temps restant.
    pub gonfle: f32,
}

impl Acteur {
    fn new() -> Acteur {
        Acteur {
            x: 0.0,
            y: 0.0,
            haut: 0.0,
            vh: 0.0,
            etire: 0.0,
            ve: 0.0,
            oreilles: 0.0,
            vo: 0.0,
            penche: 0.0,
            regard: (0.0, 0.0),
            vise: (0.0, 0.0),
            ennui: 2.0,
            cligne: 2.0,
            pas: 0.0,
            mine: None,
            action: Action::Libre,
            gonfle: 0.0,
        }
    }

    pub fn sauter(&mut self, force: f32) {
        if self.haut <= 0.0 {
            self.vh = force;
            self.ve += 1.6;
        }
    }

    pub fn tasser(&mut self, k: f32) {
        self.ve -= k;
    }

    pub fn mimer(&mut self, yeux: Yeux, bouche: Bouche, bras: Bras, duree: f32) {
        self.mine = Some((yeux, bouche, bras, duree));
    }

    pub fn rebondir(&mut self, k: f32) {
        self.ve += k;
    }

    /// Pendant un petit jeu, seul le corps bouge.
    pub fn vibre_dans_le_jeu(&mut self, dt: f32) {
        self.vibrer(dt);
        self.action = Action::Libre;
        self.regard = (0.0, 0.0);
        self.cligne -= dt;
        if self.cligne < -0.13 {
            self.cligne = 3.1;
        }
        if let Some(m) = &mut self.mine {
            m.3 -= dt;
            if m.3 <= 0.0 {
                self.mine = None;
            }
        }
    }

    /// Ressorts : le corps et les oreilles suivent avec un temps de retard.
    fn vibrer(&mut self, dt: f32) {
        self.ve += (-190.0 * self.etire - 11.0 * self.ve) * dt;
        self.etire = (self.etire + self.ve * dt).clamp(-0.4, 0.4);
        let but = (-self.vh * 0.004).clamp(-1.0, 1.0) + self.etire * 1.4;
        self.vo += (90.0 * (but - self.oreilles) - 8.0 * self.vo) * dt;
        self.oreilles = (self.oreilles + self.vo * dt).clamp(-1.4, 1.4);
        if self.haut > 0.0 || self.vh > 0.0 {
            self.haut += self.vh * dt;
            self.vh -= 520.0 * dt;
            if self.haut <= 0.0 {
                self.haut = 0.0;
                self.ve -= (self.vh.abs() * 0.022).min(4.0);
                self.vh = 0.0;
            }
        }
    }
}

pub struct Ballon {
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    pub tour: f32,
}

/// Un pompon qui vit au jardin.
pub struct Copain {
    pub qui: usize,
    pub x: f32,
    /// Profondeur : 0 au fond, 1 près de nous.
    pub z: f32,
    but: f32,
    pub haut: f32,
    pub vh: f32,
    attend: f32,
    pub joie: f32,
}

/// Une touffe de mousse sur le poil : sa place, de -1 à 1, et sa taille.
#[derive(Clone, Copy, Debug)]
pub struct Mousse {
    pub u: f32,
    pub v: f32,
    pub r: f32,
}

pub struct Monde {
    pub partie: Partie,
    pub instant: Instant,
    pub meteo: Meteo,
    pub maintenant: f64,
    pub t: f32,
    pub cotes: Cotes,
    pub lieu: Lieu,
    /// Glissement d'une pièce à l'autre : d'où l'on vient, et de 0 à 1.
    pub glisse: Option<(Lieu, f32)>,
    pub acteur: Acteur,
    pub grains: Vec<Grain>,
    derriere: Option<Zone>,
    pub prise: Prise,
    pub doigt: (f32, f32),
    depart: (f32, f32),
    pub ballon: Ballon,
    pub etal: usize,
    pub mousse: Vec<Mousse>,
    /// Il y a eu de la mousse : le rinçage compte.
    lave: usize,
    /// Outils du bain : ils reviennent à leur place tout seuls.
    pub eponge: (f32, f32),
    pub pomme: (f32, f32),
    pub canard: f32,
    pub copains: Vec<Copain>,
    /// Arrosage en cours : pot et temps.
    pub arrose: Option<(u8, f32)>,
    /// Bulle de pensée : besoin et temps restant.
    pub envie: Option<(Besoin, f32)>,
    prochaine_envie: f32,
    pub jeu: Option<MiniJeu>,
    pub evenements: Vec<Evenement>,
    pub hasard: Hasard,
    /// Durée du somme en cours.
    pub somme: f32,
    /// Étoiles tombées d'un petit geste : pas deux fois de suite.
    repit: f32,
    /// Les panneaux de la page sont ouverts : le pompon reste où il est.
    pub calme: bool,
}

/// Une respiration : inspirer, garder, souffler (secondes).
pub const SOUFFLE: [f32; 3] = [4.0, 2.0, 6.0];
pub const SOUFFLES: usize = 5;

impl Monde {
    pub fn new(partie: Partie, instant: Instant, maintenant: f64, graine: u64) -> Monde {
        let dort = partie.dort && partie.moi().stade != Stade::Oeuf;
        let mut m = Monde {
            meteo: instant.meteo(),
            instant,
            maintenant,
            t: 0.0,
            cotes: Cotes::new(196, 426, 381),
            lieu: if dort { Lieu::Chambre } else { Lieu::Salon },
            glisse: None,
            acteur: Acteur::new(),
            grains: Vec::new(),
            derriere: None,
            prise: Prise::Rien,
            doigt: (0.0, 0.0),
            depart: (0.0, 0.0),
            ballon: Ballon { x: -34.0, y: 0.0, vx: 0.0, vy: 0.0, tour: 0.4 },
            etal: 0,
            mousse: Vec::new(),
            lave: 0,
            eponge: (0.0, 0.0),
            pomme: (0.0, 0.0),
            canard: 0.0,
            copains: Vec::new(),
            arrose: None,
            envie: None,
            prochaine_envie: 9.0,
            jeu: None,
            evenements: Vec::new(),
            hasard: Hasard::new(graine),
            somme: 0.0,
            repit: 0.0,
            calme: false,
            partie,
        };
        if dort {
            m.acteur.action = Action::Dort(9.0);
            m.somme = 999.0;
        }
        (m.eponge, m.pomme) = (Self::EPONGE, Self::POMME);
        m.acteur.y = m.assise(m.lieu);
        m.inviter();
        m
    }

    /// Où reposent l'éponge et la douche, comptés depuis le milieu et le sol.
    pub const EPONGE: (f32, f32) = (-52.0, -40.0);
    pub const POMME: (f32, f32) = (42.0, -106.0);

    pub fn regler_heure(&mut self, instant: Instant, maintenant: f64) {
        self.instant = instant;
        self.meteo = instant.meteo();
        self.maintenant = maintenant;
        self.partie.passer(maintenant);
        if self.partie.couver(&mut self.hasard) {
            self.evenements.push(Evenement::Oeuf);
        }
    }

    pub fn veillee(&self) -> bool {
        !(5.5..20.0).contains(&self.instant.heure)
    }

    pub fn dort(&self) -> bool {
        matches!(self.acteur.action, Action::Dort(_))
    }

    pub fn oeuf(&self) -> bool {
        self.partie.moi().stade == Stade::Oeuf
    }

    /// Occupé par quelque chose qu'on n'interrompt pas.
    pub fn occupe(&self) -> bool {
        matches!(self.acteur.action, Action::Mange(..) | Action::Eclot(_) | Action::Grandit(..) | Action::Secoue(_) | Action::Souffle(_) | Action::Ecoute(_))
    }

    fn son(&mut self, s: Son) {
        self.evenements.push(Evenement::Son(s));
    }

    fn gagner(&mut self, n: u32) {
        self.partie.etoiles += n;
        self.evenements.push(Evenement::Gagne(n));
    }

    pub fn plan(&self) -> Plan {
        Plan::new(self.partie.moi().stade, &Pose { etire: self.acteur.etire, ..Pose::DEBOUT })
    }

    /// Hauteur des pieds dans chaque pièce : dans l'eau, sur le lit, ou par terre.
    pub fn assise(&self, l: Lieu) -> f32 {
        match l {
            Lieu::Bain => -24.0 + 2.0 * self.plan().ry * 0.24,
            // Endormi, sa frimousse dépasse de la couette, même s'il est tout petit.
            Lieu::Chambre if self.dort() => (0.73 * self.plan().ry - 15.0).min(1.0),
            Lieu::Chambre => 1.0,
            _ => 0.0,
        }
    }

    /// Fait venir quelques pompons au jardin.
    pub fn inviter(&mut self) {
        let mut qui: Vec<usize> = (0..self.partie.pompons.len()).filter(|n| *n != self.partie.ici && self.partie.pompons[*n].stade != Stade::Oeuf).collect();
        self.hasard.melanger(&mut qui);
        qui.truncate((self.cotes.w / 62).clamp(2, 7) as usize);
        let (n, w) = (qui.len().max(1) as f32, self.cotes.w as f32);
        self.copains = qui
            .into_iter()
            .enumerate()
            .map(|(k, qui)| {
                let x = ((k as f32 + 0.5) / n - 0.5) * (w - 50.0);
                Copain { qui, x, but: x, z: if k % 2 == 0 { 0.2 } else { 0.7 }, haut: 0.0, vh: 0.0, attend: self.hasard.entre(1.0, 5.0), joie: 0.0 }
            })
            .collect();
    }

    // ---------- D'une pièce à l'autre ----------

    pub fn aller(&mut self, l: Lieu) {
        if l == self.lieu || self.glisse.is_some() || self.oeuf() || self.jeu.is_some() || self.occupe() {
            return;
        }
        if self.dort() {
            self.reveiller();
        }
        self.glisse = Some((self.lieu, 0.0));
        self.lieu = l;
        self.prise = Prise::Rien;
        self.acteur.action = Action::Libre;
        self.acteur.sauter(150.0);
        self.mousse.clear();
        self.lave = 0;
        if l == Lieu::Jardin {
            self.inviter();
        }
        self.son(Son::Glisse);
        self.evenements.push(Evenement::Arrive(l));
    }

    /// De 0 (on vient de partir) à 1 (arrivé).
    pub fn passage(&self) -> f32 {
        self.glisse.map_or(1.0, |g| lisse(g.1))
    }

    // ---------- Le temps ----------

    pub fn avancer(&mut self, dt: f32) {
        self.t += dt;
        self.repit = (self.repit - dt).max(0.0);
        if let Some(mut j) = self.jeu.take() {
            j.avancer(dt, self);
            if !j.fini() {
                self.jeu = Some(j);
            }
            self.voler(dt);
            return;
        }
        if let Some(g) = &mut self.glisse {
            g.1 += dt / 0.5;
            if g.1 >= 1.0 {
                self.glisse = None;
            }
        }
        self.jouer(dt);
        self.acteur.vibrer(dt);
        self.vivre(dt);
        self.rouler(dt);
        self.baigner(dt);
        self.flaner(dt);
        self.voler(dt);
        self.penser(dt);
        if let Some((p, t)) = &mut self.arrose {
            let (p, avant) = (*p, *t);
            *t += dt;
            if avant < 0.35 && *t >= 0.35 {
                self.son(Son::Arrose);
            }
            if self.arrose.is_some_and(|a| a.1 > 1.5) {
                self.arrose = None;
                self.partie.pots[p as usize].arroser(self.maintenant);
                self.scintiller((p as f32 - 1.0) * 60.0, 30.0, 5);
            }
        }
        // L'heure de grandir vient au calme, jamais au milieu d'autre chose.
        if self.partie.moi().mur() && self.acteur.action == Action::Libre && self.glisse.is_none() && self.prise == Prise::Rien && !self.calme && self.acteur.mine.is_none() {
            self.acteur.action = Action::Grandit(0.0, false);
            self.envie = None;
            self.son(Son::Lumiere);
        }
    }

    /// Ce que fait le pompon en ce moment.
    fn jouer(&mut self, dt: f32) {
        let maison = self.assise(self.lieu);
        self.acteur.y = suivre(self.acteur.y, maison, 9.0, dt);
        self.acteur.gonfle = (self.acteur.gonfle - dt).max(0.0);
        if !matches!(self.lieu, Lieu::Salon | Lieu::Jardin) || self.oeuf() {
            self.acteur.x = suivre(self.acteur.x, 0.0, 6.0, dt);
        }
        match self.acteur.action {
            Action::Libre => {}
            Action::Marche(but) => {
                let d = but - self.acteur.x;
                let v = 34.0 * dt;
                self.acteur.pas += dt * 11.0;
                self.acteur.vise = (d.signum() * 0.9, 0.0);
                if d.abs() <= v {
                    self.acteur.x = but;
                    self.acteur.pas = 0.0;
                    self.acteur.action = Action::Libre;
                    self.acteur.ennui = self.hasard.entre(1.5, 5.0);
                } else {
                    self.acteur.x += v * d.signum();
                }
            }
            Action::Mange(plat, t, bouchees) => self.manger(plat, t + dt, bouchees),
            Action::Dort(t) => {
                self.acteur.action = Action::Dort(t + dt);
                self.somme += dt;
                // Sous nos yeux, un somme d'une minute et demie suffit.
                self.partie.moi_mut().soigner(Besoin::Repos, dt / 80.0, Habitude::Dodos, false);
                if ((t + dt) / 1.7) as i32 != (t / 1.7) as i32 {
                    let (h, x) = (self.plan().ry * 2.0, self.plan().rx);
                    self.grains.push(Grain { genre: Genre::Zzz, x: self.acteur.x + x * 0.7, y: self.acteur.y - h, vx: 7.0, vy: -11.0, age: 0.0, duree: 2.6 });
                }
            }
            Action::Eclot(t) => self.eclore(t + dt),
            Action::Grandit(t, fait) => {
                let t = t + dt;
                self.acteur.action = Action::Grandit(t, fait);
                if (t * 9.0) as i32 != ((t - dt) * 9.0) as i32 && t < 2.6 {
                    let a = self.hasard.entre(0.0, TAU);
                    let r = 46.0;
                    let c = -self.plan().ry;
                    self.grains.push(Grain { genre: Genre::Eclat, x: self.acteur.x + a.cos() * r, y: c + a.sin() * r, vx: -a.cos() * r * 1.4, vy: -a.sin() * r * 1.4, age: 0.0, duree: 0.7 });
                }
                if t > 2.6 && !fait {
                    let formes = self.partie.formes;
                    let p = self.partie.moi_mut();
                    p.stade = if p.stade == Stade::Bebe { Stade::Petit } else { Stade::Grand };
                    if p.stade == Stade::Grand {
                        p.forme = p.destin(formes);
                        let n = crate::pompon::FORMES.iter().position(|f| *f == p.forme).unwrap_or(0);
                        self.partie.formes |= 1 << n;
                    }
                    self.acteur.action = Action::Grandit(t, true);
                    self.acteur.sauter(190.0);
                    self.son(Son::Grandi);
                    self.feter(26);
                }
                if t > 3.8 {
                    self.acteur.action = Action::Libre;
                    self.acteur.mimer(Yeux::Etoiles, Bouche::Ouverte, Bras::Hourra, 2.2);
                    let s = self.partie.moi().stade;
                    self.evenements.push(Evenement::Grandi(s));
                }
            }
            Action::Secoue(t) => {
                let t = t + dt;
                self.acteur.action = Action::Secoue(t);
                self.acteur.penche = (t * 34.0).sin() * 7.0 * (1.0 - t / 1.1).max(0.0);
                if t < 0.9 {
                    let s = if self.hasard.chance(0.5) { 1.0 } else { -1.0 };
                    let y = -self.plan().ry * self.hasard.entre(0.4, 1.8);
                    let (vx, vy) = (s * self.hasard.entre(40.0, 110.0), self.hasard.entre(-90.0, -20.0));
                    self.grains.push(Grain { genre: Genre::Goutte, x: self.acteur.x + s * 18.0, y: self.acteur.y + y, vx, vy, age: 0.0, duree: 0.7 });
                }
                if t > 1.1 {
                    self.acteur.action = Action::Libre;
                    self.acteur.gonfle = 25.0;
                    self.acteur.ve += 3.0;
                    self.acteur.mimer(Yeux::Joie, Bouche::Ouverte, Bras::Hourra, 2.0);
                    self.scintiller(self.acteur.x, self.acteur.y - 26.0, 9);
                    self.son(Son::Etincelle);
                    self.gagner(3);
                    self.evenements.push(Evenement::Propre);
                }
            }
            Action::Souffle(t) => {
                let t = t + dt;
                self.acteur.action = Action::Souffle(t);
                let cycle: f32 = SOUFFLE.iter().sum();
                if t >= cycle * SOUFFLES as f32 {
                    self.acteur.action = Action::Libre;
                    let v = self.veillee();
                    let p = self.partie.moi_mut();
                    p.soigner(Besoin::Repos, 0.25, Habitude::Dodos, v);
                    p.soigner(Besoin::Calin, 0.25, Habitude::Calins, v);
                    self.acteur.mimer(Yeux::Joie, Bouche::Sourire, Bras::Repos, 2.5);
                    self.coeurs(4);
                    self.son(Son::Coeur);
                    self.gagner(5);
                    self.evenements.push(Evenement::SouffleFini);
                }
            }
            Action::Ecoute(t) => self.acteur.action = Action::Ecoute(t + dt),
        }
        if !matches!(self.acteur.action, Action::Secoue(_)) {
            let but = if let Prise::Caresse(_) = self.prise { ((self.doigt.0 - self.acteur.x) * 0.16).clamp(-6.0, 6.0) } else { 0.0 };
            self.acteur.penche = suivre(self.acteur.penche, but, 9.0, dt);
        }
    }

    /// Petites choses qu'il fait tout seul : cligner, regarder, flâner, bâiller.
    fn vivre(&mut self, dt: f32) {
        let a = &mut self.acteur;
        a.cligne -= dt;
        if a.cligne < -0.13 {
            a.cligne = self.hasard.entre(1.8, 5.5);
        }
        if let Some(m) = &mut a.mine {
            m.3 -= dt;
            if m.3 <= 0.0 {
                a.mine = None;
            }
        }
        if !matches!(self.prise, Prise::Rien | Prise::Fond) {
            let c = self.plan().ry;
            let (dx, dy) = (self.doigt.0 - self.acteur.x, self.doigt.1 - (self.acteur.y - c));
            self.acteur.vise = ((dx / 40.0).clamp(-1.0, 1.0), (dy / 40.0).clamp(-1.0, 1.0));
        }
        let a = &mut self.acteur;
        a.regard = (suivre(a.regard.0, a.vise.0, 9.0, dt), suivre(a.regard.1, a.vise.1, 9.0, dt));
        if a.action != Action::Libre || self.prise != Prise::Rien || self.oeuf() {
            return;
        }
        self.acteur.ennui -= dt;
        if self.acteur.ennui > 0.0 {
            return;
        }
        self.acteur.ennui = self.hasard.entre(1.6, 5.0);
        let fatigue = self.partie.moi().besoin(Besoin::Repos) < 0.4;
        let libre = matches!(self.lieu, Lieu::Salon | Lieu::Jardin) && !self.calme && self.glisse.is_none();
        match self.hasard.entier(if libre { 9 } else { 6 }) {
            0 => self.acteur.vise = (0.0, 0.0),
            1 | 2 => self.acteur.vise = (self.hasard.entre(-1.0, 1.0), self.hasard.entre(-0.7, 0.5)),
            3 if fatigue => {
                self.acteur.mimer(Yeux::Clos, Bouche::Chante, Bras::Repos, 1.5);
                self.acteur.ve += 1.2;
                self.son(Son::Couine(0.62));
            }
            3 => {
                self.acteur.sauter(105.0);
                self.acteur.mimer(Yeux::Joie, Bouche::Sourire, Bras::Repos, 0.9);
            }
            4 => self.acteur.ve -= 1.6,
            5 => self.acteur.vise = (0.0, -0.8),
            _ => {
                // Au jardin, il laisse voir le nid et la boîte aux lettres.
                let large = if self.lieu == Lieu::Jardin { 66.0 - self.plan().rx } else { (self.cotes.w as f32 * 0.5 - 40.0).min(64.0) };
                self.acteur.action = Action::Marche(self.hasard.entre(-large, large).round());
            }
        }
    }

    /// De temps en temps, une petite envie passe dans une bulle.
    fn penser(&mut self, dt: f32) {
        if let Some((_, t)) = &mut self.envie {
            *t -= dt;
            if *t <= 0.0 || self.acteur.action != Action::Libre && !matches!(self.acteur.action, Action::Marche(_)) {
                self.envie = None;
            }
        }
        self.prochaine_envie -= dt;
        if self.prochaine_envie <= 0.0 {
            self.prochaine_envie = self.hasard.entre(16.0, 30.0);
            if self.acteur.action == Action::Libre && !self.calme && !self.oeuf() {
                self.envie = self.partie.moi().envie().map(|b| (b, 5.0));
            }
        }
    }

    // ---------- L'œuf ----------

    fn eclore(&mut self, t: f32) {
        let avant = self.acteur.action;
        self.acteur.action = Action::Eclot(t);
        let Action::Eclot(a) = avant else { return };
        if (t * 5.0) as i32 != (a * 5.0) as i32 && t < 1.6 {
            self.son(Son::Craque);
        }
        if a < 1.7 && t >= 1.7 {
            let jour = self.instant.jour;
            let p = self.partie.moi_mut();
            p.stade = Stade::Bebe;
            p.ne_le = jour;
            for (bas, vx, vy) in [(false, 34.0, -190.0), (true, -10.0, -60.0)] {
                self.grains.push(Grain { genre: Genre::Coquille(bas), x: 0.0, y: 0.0, vx, vy, age: 0.0, duree: 1.4 });
            }
            self.feter(22);
            self.son(Son::Eclosion);
            self.acteur.sauter(170.0);
            self.acteur.mimer(Yeux::Ronds, Bouche::Rond, Bras::Hourra, 1.2);
        }
        if t > 3.4 {
            self.acteur.action = Action::Libre;
            self.acteur.mimer(Yeux::Joie, Bouche::Ouverte, Bras::Coucou, 2.0);
            self.son(Son::Couine(1.3));
            self.evenements.push(Evenement::Eclos);
        }
    }

    // ---------- Cuisine ----------

    /// Goûters visibles d'un coup, et leur place : (goûter, x) ; la hauteur est `etal_y`.
    pub fn plateau(&self) -> Vec<(u8, f32)> {
        let tout = self.partie.etal();
        let n = self.places();
        let debut = self.etal.min(tout.len().saturating_sub(1) / n * n);
        let visibles: Vec<u8> = tout.into_iter().skip(debut).take(n).collect();
        let k = visibles.len() as f32;
        visibles.into_iter().enumerate().map(|(i, p)| (p, ((i as f32 - (k - 1.0) / 2.0) * 33.0).round())).collect()
    }

    fn places(&self) -> usize {
        ((self.cotes.w - 44) / 33).clamp(3, 9) as usize
    }

    pub fn etal_pages(&self) -> (bool, bool) {
        (self.etal > 0, self.etal + self.places() < self.partie.etal().len())
    }

    /// Le milieu des goûters, compté depuis le sol.
    pub fn etal_y(&self) -> f32 {
        (self.cotes.bas - self.cotes.sol) as f32 - 23.0
    }

    pub fn servir(&mut self, plat: u8) {
        if self.occupe() || self.dort() {
            return;
        }
        if self.partie.moi().besoin(Besoin::Ventre) > 0.97 {
            self.acteur.mimer(Yeux::Clos, Bouche::Petite, Bras::Devant, 1.6);
            self.son(Son::Non);
            self.evenements.push(Evenement::Rassasie);
            return;
        }
        if let Some(n) = self.partie.reste(plat) {
            if n == 0 {
                return;
            }
            self.partie.garde_manger[plat as usize] -= 1;
            let pages = self.partie.etal().len().saturating_sub(1) / self.places() * self.places();
            self.etal = self.etal.min(pages);
        }
        self.acteur.mine = None;
        self.acteur.action = Action::Mange(plat, 0.0, 0);
        self.envie = None;
        self.son(Son::Pose);
    }

    fn manger(&mut self, plat: u8, t: f32, bouchees: u8) {
        const BOUCHEE: f32 = 0.62;
        self.acteur.action = Action::Mange(plat, t, bouchees);
        let n = ((t - 0.35) / BOUCHEE).floor().max(-1.0) + 1.0;
        if n as u8 > bouchees && bouchees < 3 {
            self.acteur.action = Action::Mange(plat, t, bouchees + 1);
            self.acteur.tasser(2.0);
            self.son(Son::Croque);
            let y = self.acteur.y - self.plan().ry * 0.75;
            for _ in 0..4 {
                let c = [0xFFE3A8, 0xF7C888, 0xFFB7CC][self.hasard.entier(3)];
                let (vx, vy) = (self.hasard.entre(-40.0, 40.0), self.hasard.entre(-70.0, -20.0));
                self.grains.push(Grain { genre: Genre::Miette(c), x: self.acteur.x, y, vx, vy, age: 0.0, duree: 0.6 });
            }
        }
        if t > 0.35 + BOUCHEE * 3.0 + 0.55 {
            let v = self.veillee();
            let p = self.partie.moi_mut();
            let q = &PLATS[plat as usize];
            let prefere = p.prefere == plat;
            p.soigner(Besoin::Ventre, q.ventre, Habitude::Repas, v);
            p.soigner(Besoin::Joie, q.joie * if prefere { 2.0 } else { 1.0 }, Habitude::Repas, v);
            let decouverte = prefere && !p.devine;
            p.devine |= prefere;
            self.acteur.action = Action::Libre;
            self.son(Son::Avale);
            if prefere {
                self.acteur.mimer(Yeux::Coeurs, Bouche::Ouverte, Bras::Hourra, 2.4);
                self.acteur.sauter(150.0);
                self.coeurs(6);
                self.son(Son::Coeur);
            } else {
                self.acteur.mimer(Yeux::Joie, Bouche::Sourire, Bras::Repos, 1.4);
                self.coeurs(1);
            }
            self.gagner(if prefere { 3 } else { 1 });
            if decouverte {
                self.evenements.push(Evenement::Prefere(plat));
            }
        }
    }

    // ---------- Bain ----------

    /// Place du doigt sur le corps, de -1 à 1.
    fn sur_le_corps(&self, x: f32, y: f32) -> (f32, f32) {
        let p = self.plan();
        ((x - self.acteur.x) / p.rx, (y - (self.acteur.y - p.ry)) / p.ry)
    }

    fn baigner(&mut self, dt: f32) {
        self.canard = (self.canard - dt).max(0.0);
        if self.prise != Prise::Eponge {
            self.eponge = (suivre(self.eponge.0, Self::EPONGE.0, 8.0, dt), suivre(self.eponge.1, Self::EPONGE.1, 8.0, dt));
        }
        if self.prise != Prise::Pomme {
            self.pomme = (suivre(self.pomme.0, Self::POMME.0, 8.0, dt), suivre(self.pomme.1, Self::POMME.1, 8.0, dt));
        } else {
            // L'eau tombe sous la pomme de douche.
            let (x, y) = self.pomme;
            for _ in 0..3 {
                let dx = self.hasard.entre(-9.0, 9.0);
                self.grains.push(Grain { genre: Genre::Goutte, x: x + dx, y: y + 10.0, vx: dx * 2.0, vy: 130.0, age: 0.0, duree: 0.45 });
            }
            let (u, v) = self.sur_le_corps(x, y);
            if u.abs() < 1.5 && v < 0.6 {
                let avant = self.mousse.len();
                if let Some(n) = self.mousse.iter().position(|m| (m.u - u).abs() < 0.55) {
                    if self.hasard.chance(dt * 13.0) {
                        let m = self.mousse.swap_remove(n);
                        let p = self.plan();
                        self.grains.push(Grain { genre: Genre::Bulle, x: self.acteur.x + m.u * p.rx, y: self.acteur.y - p.ry + m.v * p.ry, vx: m.u * 12.0, vy: -18.0, age: 0.0, duree: 1.6 });
                        self.son(Son::Bulle);
                    }
                }
                if avant > self.mousse.len() {
                    let v = self.veillee();
                    self.partie.moi_mut().soigner(Besoin::Propre, 0.05, Habitude::Bains, v);
                }
                if self.mousse.is_empty() && self.lave >= 12 {
                    self.lave = 0;
                    let v = self.veillee();
                    self.partie.moi_mut().soigner(Besoin::Propre, 0.6, Habitude::Bains, v);
                    self.prise = Prise::Rien;
                    self.acteur.mine = None;
                    self.acteur.action = Action::Secoue(0.0);
                    self.son(Son::Secoue);
                }
            }
        }
        if self.lieu == Lieu::Bain && self.hasard.chance(dt * 0.9) {
            let (x, vy) = (self.hasard.entre(-54.0, 54.0), self.hasard.entre(-20.0, -9.0));
            self.grains.push(Grain { genre: Genre::Bulle, x, y: -34.0, vx: 0.0, vy, age: 0.0, duree: 4.0 });
        }
        if self.lieu == Lieu::Cuisine && self.hasard.chance(dt * 2.2) {
            // La bouilloire fume : elle est au fond, près de la fenêtre.
            let y = (self.cotes.mur - self.cotes.sol) as f32 - 54.0;
            self.grains.push(Grain { genre: Genre::Vapeur, x: -62.0, y, vx: 5.0, vy: -13.0, age: 0.0, duree: 2.2 });
        }
    }

    fn savonner(&mut self) {
        let (u, v) = self.sur_le_corps(self.eponge.0, self.eponge.1);
        if u.hypot(v) > 1.25 || self.occupe() {
            return;
        }
        if self.mousse.len() < 26 {
            let (a, b) = (u + self.hasard.entre(-0.22, 0.22), v + self.hasard.entre(-0.22, 0.22));
            let k = a.hypot(b).max(1.0);
            let (a, b) = (a / k * 0.98, b / k * 0.98);
            // La mousse laisse voir la frimousse.
            let visage = a.abs() < 0.62 && (-0.18..0.52).contains(&b);
            if !visage && self.mousse.iter().all(|m| (m.u - a).hypot(m.v - b) > 0.24) {
                let r = self.hasard.entre(4.0, 7.0) * self.plan().k;
                self.mousse.push(Mousse { u: a, v: b, r });
                self.lave = self.lave.max(self.mousse.len());
                self.son(Son::Bulle);
                if self.lave == 12 {
                    self.acteur.mimer(Yeux::Joie, Bouche::Ouverte, Bras::Repos, 1.4);
                }
            }
        }
        if self.acteur.mine.is_none() {
            self.acteur.mimer(Yeux::Joie, Bouche::Sourire, Bras::Repos, 0.5);
        }
    }

    // ---------- Chambre ----------

    pub fn coucher(&mut self) {
        if self.oeuf() || self.dort() {
            return;
        }
        self.partie.dort = true;
        self.somme = 0.0;
        self.envie = None;
        self.acteur.mine = None;
        self.acteur.action = Action::Dort(0.0);
        self.acteur.tasser(1.5);
        self.son(Son::Lampe(false));
        self.evenements.push(Evenement::Endormi);
    }

    pub fn reveiller(&mut self) {
        if !self.dort() {
            return;
        }
        let repose = self.somme > 40.0;
        self.partie.dort = false;
        self.acteur.action = Action::Libre;
        self.acteur.mimer(if repose { Yeux::Joie } else { Yeux::Doux }, if repose { Bouche::Ouverte } else { Bouche::Petite }, Bras::Hourra, 1.8);
        self.acteur.ve += 2.5;
        self.son(Son::Lampe(true));
        self.son(Son::Couine(1.05));
        if repose {
            self.gagner(3);
        }
        self.somme = 0.0;
        self.evenements.push(Evenement::Reveil(repose));
    }

    /// Commence l'exercice de respiration.
    pub fn souffler(&mut self) {
        if !self.oeuf() && !self.occupe() {
            if self.dort() {
                self.reveiller();
            }
            self.acteur.mine = None;
            self.acteur.action = Action::Souffle(0.0);
        }
    }

    pub fn arreter(&mut self) {
        if matches!(self.acteur.action, Action::Souffle(_) | Action::Ecoute(_)) {
            self.acteur.action = Action::Libre;
        }
    }

    /// Phase de la respiration (0 inspirer, 1 garder, 2 souffler), avancée dans la phase, numéro.
    pub fn souffle(&self) -> Option<(usize, f32, usize)> {
        let Action::Souffle(t) = self.acteur.action else { return None };
        let cycle: f32 = SOUFFLE.iter().sum();
        let (n, mut r) = ((t / cycle) as usize, t % cycle);
        for (k, d) in SOUFFLE.iter().enumerate() {
            if r < *d {
                return Some((k, r / d, n));
            }
            r -= d;
        }
        Some((2, 1.0, n))
    }

    // ---------- Salon ----------

    /// Où le ballon touche terre.
    const TERRE: f32 = 8.0;

    fn rouler(&mut self, dt: f32) {
        if self.lieu != Lieu::Salon || self.oeuf() {
            return;
        }
        let bord = self.cotes.w as f32 / 2.0 - 9.0;
        if self.prise == Prise::Ballon {
            let (x, y) = (self.doigt.0.clamp(-bord, bord), self.doigt.1.min(Self::TERRE));
            let b = &mut self.ballon;
            // La vitesse du geste passe au ballon.
            b.vx = b.vx * 0.7 + ((x - b.x) / dt.max(0.008)).clamp(-420.0, 420.0) * 0.3;
            b.vy = b.vy * 0.7 + ((y - b.y) / dt.max(0.008)).clamp(-420.0, 420.0) * 0.3;
            (b.x, b.y) = (x, y);
            return;
        }
        let b = &mut self.ballon;
        b.vy += 430.0 * dt;
        b.x += b.vx * dt;
        b.y += b.vy * dt;
        b.tour += b.vx * dt / 9.0;
        let mut choc = 0.0f32;
        if b.y > Self::TERRE {
            b.y = Self::TERRE;
            if b.vy > 40.0 {
                choc = b.vy;
            }
            b.vy = if b.vy > 40.0 { -b.vy * 0.66 } else { 0.0 };
            b.vx *= 1.0 - 1.1 * dt;
            if b.vx.abs() < 3.0 {
                b.vx = 0.0;
            }
        }
        if b.x.abs() > bord {
            b.x = bord * b.x.signum();
            choc = choc.max(b.vx.abs());
            b.vx *= -0.75;
        }
        let (bx, by, vx) = (b.x, b.y, b.vx);
        if choc > 60.0 {
            self.son(Son::Boing((choc / 400.0).min(1.0)));
        }
        // Il court après, et le renvoie.
        let d = bx - self.acteur.x;
        let actif = vx != 0.0 || by < Self::TERRE - 1.0;
        let dispo = matches!(self.acteur.action, Action::Libre | Action::Marche(_)) && !self.calme && self.glisse.is_none();
        if dispo && actif {
            self.acteur.vise = ((d / 40.0).clamp(-1.0, 1.0), ((by + 20.0) / 40.0).clamp(-1.0, 1.0));
            let p = self.plan();
            if d.abs() < p.rx + 6.0 && by > -p.ry * 2.0 - self.acteur.haut {
                let s = if d.abs() < 4.0 { if self.hasard.chance(0.5) { 1.0 } else { -1.0 } } else { d.signum() };
                self.ballon.vx = s * self.hasard.entre(60.0, 130.0);
                self.ballon.vy = -self.hasard.entre(130.0, 220.0);
                self.ballon.x = self.acteur.x + s * (p.rx + 7.0);
                self.acteur.action = Action::Libre;
                self.acteur.pas = 0.0;
                self.acteur.sauter(110.0);
                self.acteur.mimer(Yeux::Joie, Bouche::Ouverte, Bras::Hourra, 0.8);
                self.son(Son::Boing(0.6));
                self.son(Son::Couine(1.2));
                let v = self.veillee();
                let gain = self.partie.moi_mut().soigner(Besoin::Joie, 0.05, Habitude::Jeux, v);
                self.coeurs(1);
                if gain > 0.0 && self.repit <= 0.0 {
                    self.repit = 6.0;
                    self.gagner(1);
                }
            } else if d.abs() > p.rx && self.acteur.haut <= 0.0 {
                self.acteur.action = Action::Marche(bx.clamp(-bord + 18.0, bord - 18.0));
            }
        }
    }

    // ---------- Jardin ----------

    /// Où se tient un copain, compté depuis le sol.
    pub fn copain_y(&self, c: &Copain) -> f32 {
        let fond = (self.cotes.mur - self.cotes.sol) as f32 + 12.0;
        fond + (-10.0 - fond) * c.z
    }

    fn flaner(&mut self, dt: f32) {
        if self.lieu != Lieu::Jardin {
            return;
        }
        let nuit = self.instant.nuit() > 0.8;
        let bord = self.cotes.w as f32 / 2.0 - 26.0;
        for c in &mut self.copains {
            c.joie = (c.joie - dt).max(0.0);
            if c.haut > 0.0 || c.vh > 0.0 {
                c.haut += c.vh * dt;
                c.vh -= 480.0 * dt;
                if c.haut <= 0.0 {
                    (c.haut, c.vh) = (0.0, 0.0);
                }
            }
            if nuit {
                continue;
            }
            let d = c.but - c.x;
            if d.abs() > 1.0 {
                c.x += (22.0 * dt).min(d.abs()) * d.signum();
                if c.haut <= 0.0 && c.vh <= 0.0 {
                    c.vh = 62.0;
                }
            } else {
                c.attend -= dt;
                if c.attend < 0.0 {
                    c.attend = self.hasard.entre(3.0, 9.0);
                    c.but = (c.x + self.hasard.entre(-60.0, 60.0)).clamp(-bord, bord);
                }
            }
        }
        // Prendre l'air fait du bien.
        let gain = dt / 240.0;
        self.partie.moi_mut().soigner(Besoin::Joie, gain, Habitude::Jardin, false);
    }

    pub fn planter(&mut self, pot: u8, graine: u8) {
        let p = &mut self.partie.pots[pot as usize % 3];
        if p.graine.is_none() && (graine as usize) < GRAINES.len() {
            p.graine = Some(graine);
            p.pousse = 0.0;
            self.son(Son::Plante);
            let v = self.veillee();
            self.partie.moi_mut().soigner(Besoin::Joie, 0.06, Habitude::Jardin, v);
        }
    }

    /// Touche un pot : récolter, arroser, ou demander quoi planter.
    fn jardiner(&mut self, n: u8) {
        let x = (n as f32 - 1.0) * 60.0;
        let pot = self.partie.pots[n as usize];
        if pot.mur() {
            let g = &GRAINES[pot.graine.unwrap_or(0) as usize];
            self.partie.pots[n as usize] = Default::default();
            let v = self.veillee();
            self.partie.moi_mut().soigner(Besoin::Joie, 0.12, Habitude::Jardin, v);
            self.son(Son::Recolte);
            self.scintiller(x, 22.0, 9);
            self.acteur.mimer(Yeux::Etoiles, Bouche::Ouverte, Bras::Hourra, 1.6);
            self.acteur.sauter(130.0);
            match g.plat {
                Some(p) => self.partie.garde_manger[p as usize] += g.nombre,
                None => self.gagner(g.nombre),
            }
            self.evenements.push(Evenement::Recolte(pot.graine.unwrap_or(0)));
        } else if pot.graine.is_some() {
            if pot.humide > self.maintenant {
                // Déjà bien arrosé : la plante frétille.
                self.scintiller(x, 14.0, 3);
                self.son(Son::Etincelle);
            } else if self.arrose.is_none() {
                self.arrose = Some((n, 0.0));
                let v = self.veillee();
                self.partie.moi_mut().soigner(Besoin::Joie, 0.05, Habitude::Jardin, v);
            }
        } else {
            self.evenements.push(Evenement::Toucher(Zone::Pot(n)));
        }
    }

    // ---------- Étincelles ----------

    fn voler(&mut self, dt: f32) {
        for g in &mut self.grains {
            g.age += dt;
            g.x += g.vx * dt;
            g.y += g.vy * dt;
            match g.genre {
                Genre::Goutte | Genre::Miette(_) => g.vy += 340.0 * dt,
                Genre::Coquille(_) => g.vy += 430.0 * dt,
                Genre::Confetti(_) => {
                    g.vy += 160.0 * dt;
                    g.vx *= 1.0 - 1.4 * dt;
                    g.vy = g.vy.min(46.0);
                }
                Genre::Coeur | Genre::Bulle | Genre::Vapeur | Genre::Zzz => g.x += (g.age * 3.0 + g.duree * 7.0).sin() * 9.0 * dt,
                _ => {}
            }
        }
        self.grains.retain(|g| g.age < g.duree);
        if self.grains.len() > 260 {
            let trop = self.grains.len() - 260;
            self.grains.drain(..trop);
        }
    }

    pub fn coeurs(&mut self, n: usize) {
        let p = self.plan();
        for _ in 0..n {
            let (x, vy) = (self.hasard.entre(-1.0, 1.0) * p.rx, self.hasard.entre(-34.0, -20.0));
            let y = self.acteur.y - self.acteur.haut - p.ry * self.hasard.entre(1.5, 2.2);
            self.grains.push(Grain { genre: Genre::Coeur, x: self.acteur.x + x, y, vx: x * 0.3, vy, age: 0.0, duree: 1.3 });
        }
    }

    pub fn scintiller(&mut self, x: f32, y: f32, n: usize) {
        for _ in 0..n {
            let (dx, dy) = (self.hasard.entre(-26.0, 26.0), self.hasard.entre(-26.0, 26.0));
            let duree = self.hasard.entre(0.4, 1.1);
            self.grains.push(Grain { genre: Genre::Eclat, x: x + dx, y: y + dy, vx: 0.0, vy: -6.0, age: 0.0, duree });
        }
    }

    pub fn feter(&mut self, n: usize) {
        for _ in 0..n {
            let c = [0xFFD877, 0xF9B4C8, 0xB2DBF8, 0xB9E8CB, 0xCDBDF2][self.hasard.entier(5)];
            let a = self.hasard.entre(-2.9, -0.25);
            let v = self.hasard.entre(70.0, 190.0);
            let duree = self.hasard.entre(1.4, 2.8);
            self.grains.push(Grain { genre: Genre::Confetti(c), x: self.acteur.x, y: self.acteur.y - 26.0, vx: a.cos() * v, vy: a.sin() * v, age: 0.0, duree });
        }
        self.scintiller(self.acteur.x, self.acteur.y - 28.0, n / 3);
    }

    // ---------- Le doigt ----------

    /// Pose le doigt en (x, y), compté depuis le milieu de la pièce et le sol. `zones` : ce qu'on peut
    /// toucher dans le décor.
    pub fn poser(&mut self, x: f32, y: f32, zones: &[(Zone, [i32; 4])]) {
        (self.doigt, self.depart) = ((x, y), (x, y));
        if let Some(mut j) = self.jeu.take() {
            j.poser(x, y, self);
            self.jeu = Some(j);
            return;
        }
        if self.glisse.is_some() || matches!(self.acteur.action, Action::Eclot(_) | Action::Grandit(..)) {
            return;
        }
        self.prise = self.attraper(x, y, zones);
        // Un objet dépasse derrière lui : une caresse est pour lui, un simple toucher pour l'objet.
        self.derriere = None;
        if matches!(self.prise, Prise::Caresse(_)) {
            let (u, v) = self.sur_le_corps(x, y + self.acteur.haut);
            if u.hypot(v) > 0.72 {
                self.derriere = self.zone(x, y, zones, |_| true);
            }
        }
        match self.prise {
            Prise::Caresse(_) if !self.dort() && !self.occupe() => {
                self.acteur.tasser(1.6);
                if matches!(self.acteur.action, Action::Marche(_)) {
                    self.acteur.action = Action::Libre;
                    self.acteur.pas = 0.0;
                }
            }
            Prise::Plat(_) | Prise::Eponge | Prise::Pomme | Prise::Ballon => {
                self.son(Son::Prend);
                if self.prise == Prise::Pomme {
                    self.son(Son::Eau);
                }
                self.bouger(x, y);
            }
            _ => {}
        }
    }

    fn attraper(&mut self, x: f32, y: f32, zones: &[(Zone, [i32; 4])]) -> Prise {
        let pres = |c: (f32, f32), r: f32| (x - c.0).hypot(y - c.1) < r;
        if self.oeuf() {
            return if x.abs() < 26.0 && (-46.0..10.0).contains(&y) { Prise::Caresse(0.0) } else { Prise::Fond };
        }
        match self.lieu {
            Lieu::Cuisine if !self.occupe() => {
                let ey = self.etal_y();
                if (y - ey).abs() < 19.0 {
                    if let Some((p, _)) = self.plateau().into_iter().find(|(_, px)| (x - px).abs() < 16.5) {
                        return Prise::Plat(p);
                    }
                    let (avant, apres) = self.etal_pages();
                    let n = self.places();
                    if x < 0.0 && avant {
                        self.etal -= n;
                        self.son(Son::Glisse);
                    } else if x > 0.0 && apres {
                        self.etal += n;
                        self.son(Son::Glisse);
                    }
                    return Prise::Rien;
                }
            }
            Lieu::Bain if !self.occupe() => {
                if pres(self.pomme, 22.0) {
                    return Prise::Pomme;
                }
                if pres(self.eponge, 17.0) {
                    return Prise::Eponge;
                }
                if pres((44.0, -40.0), 15.0) {
                    self.canard = 0.7;
                    self.son(Son::Coin);
                    return Prise::Rien;
                }
            }
            Lieu::Salon if pres((self.ballon.x, self.ballon.y - 8.0), 14.0) => return Prise::Ballon,
            _ => {}
        }
        // La petite envie mène à la bonne pièce.
        if let Some((b, _)) = self.envie {
            let p = self.plan();
            if pres((self.acteur.x + p.rx + 12.0, self.acteur.y - p.ry * 2.0 - 10.0), 17.0) {
                self.envie = None;
                let l = match b {
                    Besoin::Ventre => Some(Lieu::Cuisine),
                    Besoin::Propre => Some(Lieu::Bain),
                    Besoin::Repos => Some(Lieu::Chambre),
                    Besoin::Joie => Some(Lieu::Salon),
                    Besoin::Calin => None,
                };
                if let Some(l) = l {
                    self.aller(l);
                }
                return Prise::Rien;
            }
        }
        if self.lieu == Lieu::Jardin {
            // Les pots sont devant tout le monde.
            if let Some(z) = self.zone(x, y, zones, |z| matches!(z, Zone::Pot(_))) {
                return Prise::Zone(z);
            }
        }
        let p = self.plan();
        let (u, v) = self.sur_le_corps(x, y + self.acteur.haut);
        if u.abs() < 1.05 + 4.0 / p.rx && (-1.5..1.15).contains(&v) {
            return Prise::Caresse(0.0);
        }
        if self.lieu == Lieu::Jardin {
            let touche = self.copains.iter().rposition(|c| (x - c.x).abs() < 25.0 && {
                let y0 = self.copain_y(c);
                (y0 - 56.0..y0 + 4.0).contains(&y)
            });
            if let Some(n) = touche {
                return Prise::Copain(n);
            }
        }
        match self.zone(x, y, zones, |_| true) {
            Some(z) => Prise::Zone(z),
            None => Prise::Fond,
        }
    }

    fn zone(&self, x: f32, y: f32, zones: &[(Zone, [i32; 4])], garde: impl Fn(Zone) -> bool) -> Option<Zone> {
        let (x, y) = (x as i32 + self.cotes.cx, y as i32 + self.cotes.sol);
        zones.iter().rev().find(|(z, r)| garde(*z) && x >= r[0] - 3 && x < r[0] + r[2] + 3 && y >= r[1] - 3 && y < r[1] + r[3] + 3).map(|z| z.0)
    }

    pub fn bouger(&mut self, x: f32, y: f32) {
        let avant = self.doigt;
        self.doigt = (x, y);
        if let Some(mut j) = self.jeu.take() {
            j.bouger(x, y);
            self.jeu = Some(j);
            return;
        }
        let d = (x - avant.0).hypot(y - avant.1);
        match self.prise {
            Prise::Caresse(chemin) => {
                let (u, v) = self.sur_le_corps(x, y + self.acteur.haut);
                if u.hypot(v) < 1.6 {
                    self.caresser(chemin, d.min(30.0));
                }
            }
            Prise::Eponge => {
                self.eponge = (x, y - 6.0);
                if d > 1.0 {
                    self.savonner();
                }
            }
            Prise::Pomme => self.pomme = (x, y - 14.0),
            _ => {}
        }
    }

    fn caresser(&mut self, chemin: f32, d: f32) {
        self.prise = Prise::Caresse(chemin + d);
        let pas = |k: f32| ((chemin + d) / k) as i32 != (chemin / k) as i32;
        if self.oeuf() {
            let avant = self.partie.moi().chaleur;
            let c = (avant + d / 900.0).min(1.0);
            self.partie.moi_mut().chaleur = c;
            self.acteur.penche = (self.t * 21.0).sin() * 1.6;
            if pas(46.0) {
                self.son(Son::Ronron);
                let x = self.hasard.entre(-14.0, 14.0);
                self.grains.push(Grain { genre: Genre::Coeur, x, y: -38.0, vx: 0.0, vy: -24.0, age: 0.0, duree: 1.2 });
            }
            if (c * 3.0) as i32 != (avant * 3.0) as i32 {
                self.son(Son::Craque);
                self.acteur.sauter(90.0);
            }
            if c >= 1.0 {
                self.prise = Prise::Rien;
                self.acteur.action = Action::Eclot(0.0);
            }
            return;
        }
        if self.occupe() {
            return;
        }
        if self.dort() {
            // Une caresse dans son sommeil : il sourit et dort encore.
            if pas(60.0) {
                self.coeurs(1);
                self.son(Son::Ronron);
                self.partie.moi_mut().soigner(Besoin::Calin, 0.03, Habitude::Calins, true);
            }
            return;
        }
        self.acteur.mimer(Yeux::Joie, Bouche::Sourire, Bras::Repos, 0.7);
        if pas(34.0) {
            let v = self.veillee();
            let gain = self.partie.moi_mut().soigner(Besoin::Calin, 0.035, Habitude::Calins, v);
            self.coeurs(1);
            self.son(Son::Ronron);
            if gain > 0.0 && self.repit <= 0.0 {
                self.repit = 8.0;
                self.gagner(1);
            }
        }
    }

    pub fn lever(&mut self) {
        if let Some(mut j) = self.jeu.take() {
            j.lever();
            self.jeu = Some(j);
            return;
        }
        let (x, y) = self.doigt;
        let (dx, dy) = (x - self.depart.0, y - self.depart.1);
        let bref = dx.hypot(dy) < 7.0;
        match std::mem::replace(&mut self.prise, Prise::Rien) {
            Prise::Caresse(chemin) if chemin < 8.0 => match self.derriere.take() {
                Some(z) if bref => self.toucher(z),
                _ => self.chatouiller(),
            },
            Prise::Plat(p) => {
                let (u, v) = self.sur_le_corps(x, y);
                if bref || u.abs() < 1.7 && v > -1.9 && v < 1.5 {
                    self.servir(p);
                }
            }
            Prise::Zone(z) if bref => self.toucher(z),
            Prise::Copain(n) if bref => {
                if let Some(c) = self.copains.get_mut(n) {
                    c.joie = 1.6;
                    c.vh = 120.0;
                    let qui = c.qui;
                    self.son(Son::Couine(0.8 + (hache(qui as u64, 5) % 50) as f32 / 100.0));
                    self.evenements.push(Evenement::Copain(qui));
                }
            }
            Prise::Fond => {
                if dx.abs() > 34.0 && dx.abs() > dy.abs() * 1.4 {
                    let n = self.lieu.rang() as i32 - dx.signum() as i32;
                    if let Some(l) = usize::try_from(n).ok().and_then(|n| LIEUX.get(n)) {
                        self.aller(*l);
                    }
                } else if bref && matches!(self.lieu, Lieu::Salon | Lieu::Jardin) && y > -24.0 && !self.occupe() && !self.oeuf() {
                    let bord = self.cotes.w as f32 / 2.0 - 28.0;
                    self.acteur.action = Action::Marche(x.clamp(-bord, bord).round());
                }
            }
            _ => {}
        }
    }

    fn toucher(&mut self, z: Zone) {
        match z {
            Zone::Pot(n) => self.jardiner(n),
            Zone::Lampe => {
                if self.dort() { self.reveiller() } else { self.coucher() }
            }
            _ => {
                self.son(Son::Pose);
                self.evenements.push(Evenement::Toucher(z));
            }
        }
    }

    /// Le doigt est parti ailleurs (appel, changement d'application).
    pub fn oublier(&mut self) {
        self.prise = Prise::Rien;
    }

    fn chatouiller(&mut self) {
        if self.oeuf() {
            self.acteur.sauter(70.0);
            self.son(Son::Couine(1.5));
            self.partie.moi_mut().chaleur = (self.partie.moi().chaleur + 0.02).min(0.99);
            return;
        }
        if self.dort() {
            self.reveiller();
            return;
        }
        if self.occupe() {
            return;
        }
        let (yeux, bouche, bras, ton) = [
            (Yeux::Joie, Bouche::Ouverte, Bras::Hourra, 1.2),
            (Yeux::Joie, Bouche::Sourire, Bras::Repos, 1.0),
            (Yeux::Ronds, Bouche::Rond, Bras::Devant, 1.4),
            (Yeux::Etoiles, Bouche::Ouverte, Bras::Coucou, 1.1),
        ][self.hasard.entier(4)];
        self.acteur.mimer(yeux, bouche, bras, 1.1);
        self.acteur.sauter(130.0);
        self.son(Son::Couine(ton));
    }

    // ---------- L'allure du moment ----------

    pub fn pose(&self) -> Pose {
        let a = &self.acteur;
        let p = self.partie.moi();
        let dort = self.dort();
        let souffle = (self.t * if dort { 1.5 } else { 2.4 }).sin() * if dort { 0.035 } else { 0.016 };
        let clin = a.cligne < 0.0;
        let fatigue = p.besoin(Besoin::Repos) < 0.36;
        let (yeux, bouche, bras) = match a.action {
            Action::Dort(_) => (Yeux::Clos, Bouche::Petite, Bras::Repos),
            Action::Mange(_, t, n) => {
                // Il ouvre grand juste avant de croquer.
                let k = ((t - 0.35) / 0.62).rem_euclid(1.0);
                if n < 3 && k > 0.62 || t < 0.35 { (Yeux::Ouverts, Bouche::Chante, Bras::Devant) } else { (Yeux::Joie, Bouche::Mache, Bras::Devant) }
            }
            Action::Grandit(..) => (Yeux::Clos, Bouche::Sourire, Bras::Devant),
            Action::Secoue(_) => (Yeux::Clos, Bouche::Petite, Bras::Repos),
            Action::Souffle(_) => match self.souffle() {
                Some((2, _, _)) => (Yeux::Clos, Bouche::Rond, Bras::Devant),
                _ => (Yeux::Clos, Bouche::Petite, Bras::Devant),
            },
            Action::Ecoute(t) => (if t > 26.0 { Yeux::Clos } else if t > 12.0 { Yeux::Doux } else { Yeux::Ouverts }, Bouche::Sourire, Bras::Devant),
            _ => match a.mine {
                Some((y, b, r, _)) => (y, b, r),
                None => (if clin { Yeux::Clos } else if fatigue { Yeux::Doux } else { Yeux::Ouverts }, Bouche::Sourire, Bras::Repos),
            },
        };
        // Un clin d'œil rapide reste un trait, sans le sourire du sommeil.
        let mut etire = a.etire + souffle + if dort { -0.10 } else { 0.0 };
        let mut gonfle = (a.gonfle / 4.0).min(1.0);
        if let Some((phase, k, _)) = self.souffle() {
            let plein = match phase {
                0 => lisse(k),
                1 => 1.0,
                _ => 1.0 - lisse(k),
            };
            etire += plein * 0.10 - 0.05;
            gonfle = plein * 2.2;
        }
        if let Action::Mange(_, t, _) = a.action {
            etire += (t * 20.0).sin() * 0.018;
        }
        Pose {
            etire,
            regard: a.regard,
            yeux,
            bouche,
            bras,
            oreilles: a.oreilles + if dort { -0.7 } else { 0.0 },
            penche: a.penche,
            pas: a.pas,
            queue: (self.t * if matches!(yeux, Yeux::Joie | Yeux::Coeurs | Yeux::Etoiles) { 12.0 } else { 2.0 }).sin() * if dort { 0.2 } else { 0.8 },
            gonfle,
            sale: if self.lieu == Lieu::Bain && self.lave > 6 { 0.0 } else { ((0.62 - p.besoin(Besoin::Propre)) / 0.37).clamp(0.0, 1.0) },
        }
    }

    /// Ce qui reste du goûter : l'image, percée des bouchées.
    pub fn bouchees(&self) -> Option<crate::toile::Image> {
        let Action::Mange(plat, _, n) = self.acteur.action else { return None };
        if n >= 3 {
            return None;
        }
        let mut i = crate::objets::gouter(plat);
        for k in 0..n as i32 {
            for (dx, dy, r) in [(0.0, 0.0, 6.4), (5.0, 3.0, 5.0), (-5.0, 3.0, 5.0)] {
                let (cx, cy) = (ASSIETTE as f32 / 2.0 + dx + 1.0, 3.5 + k as f32 * 6.0 + dy);
                for y in 0..i.h {
                    for x in 0..i.w {
                        if (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy) < r {
                            i.gomme(x, y);
                        }
                    }
                }
            }
        }
        Some(i)
    }

    /// Hauteur de la table et de ce qui est posé dessus.
    pub fn table() -> (i32, i32) {
        (26, 26 - meubles::table().h + 12)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::temps::Saison;

    fn monde() -> Monde {
        let q = Instant { jour: 20_818, heure: 14.0, saison: Saison::Hiver, date: (31, 12) };
        Monde::new(Partie::new(5, 0.0), q, 0.0, 5)
    }

    fn attendre(m: &mut Monde, s: f32) -> Vec<Evenement> {
        for _ in 0..(s * 60.0) as i32 {
            m.avancer(1.0 / 60.0);
        }
        std::mem::take(&mut m.evenements)
    }

    #[test]
    fn objet_derriere_lui() {
        let mut m = monde();
        naitre(&mut m);
        attendre(&mut m, 1.0);
        // Un meuble qui dépasse au-dessus de sa tête.
        let h = (m.plan().ry * 2.3) as i32;
        let (x, y) = (m.acteur.x, m.acteur.y - m.plan().ry * 2.2);
        let z = [(Zone::Disque, [m.cotes.cx + x as i32 - 20, m.cotes.sol - h - 10, 40, h + 10])];
        m.poser(x, y, &z);
        assert!(matches!(m.prise, Prise::Caresse(_)));
        m.lever();
        assert!(m.evenements.contains(&Evenement::Toucher(Zone::Disque)));
        // En plein sur lui, c'est une chatouille ; en frottant, une caresse.
        m.evenements.clear();
        m.poser(m.acteur.x, m.acteur.y - m.plan().ry, &z);
        m.lever();
        m.poser(x, y, &z);
        for i in 0..40 {
            m.bouger(x + (i as f32 * 0.7).sin() * 8.0, y);
        }
        m.lever();
        assert!(!m.evenements.contains(&Evenement::Toucher(Zone::Disque)));
    }

    fn naitre(m: &mut Monde) {
        m.poser(0.0, -20.0, &[]);
        for i in 0..2000 {
            m.bouger((i as f32 * 0.9).sin() * 14.0, -20.0);
            if m.prise == Prise::Rien {
                break;
            }
        }
        let e = attendre(m, 4.0);
        assert!(e.contains(&Evenement::Eclos), "{e:?}");
        assert_eq!(m.partie.moi().stade, Stade::Bebe);
    }

    #[test]
    fn premiere_visite() {
        let mut m = monde();
        naitre(&mut m);
        // Cuisine : un toucher suffit pour servir.
        m.aller(Lieu::Cuisine);
        attendre(&mut m, 1.0);
        let (avant, y) = (m.partie.moi().besoin(Besoin::Ventre), m.etal_y());
        let x = m.plateau()[0].1;
        m.poser(x, y, &[]);
        m.lever();
        assert!(matches!(m.acteur.action, Action::Mange(0, ..)));
        attendre(&mut m, 3.2);
        assert!(m.partie.moi().besoin(Besoin::Ventre) > avant + 0.15);
        // Bain : savonner, rincer, s'ébrouer.
        m.aller(Lieu::Bain);
        attendre(&mut m, 1.2);
        m.poser(Monde::EPONGE.0, Monde::EPONGE.1, &[]);
        assert_eq!(m.prise, Prise::Eponge);
        for i in 0..900 {
            let a = i as f32 * 0.21;
            let c = m.acteur.y - m.plan().ry;
            m.bouger(a.cos() * 13.0, c + a.sin() * 12.0 + 6.0);
            m.avancer(1.0 / 60.0);
        }
        assert!(m.mousse.len() >= 12, "{} touffes", m.mousse.len());
        m.lever();
        attendre(&mut m, 1.0);
        m.poser(m.pomme.0, m.pomme.1, &[]);
        assert_eq!(m.prise, Prise::Pomme);
        let mut e = Vec::new();
        for i in 0..1200 {
            m.bouger((i as f32 * 0.05).sin() * 12.0, -40.0);
            m.avancer(1.0 / 60.0);
            e.append(&mut m.evenements);
        }
        assert!(e.contains(&Evenement::Propre), "pas encore propre : {} touffes", m.mousse.len());
        assert!(m.partie.moi().besoin(Besoin::Propre) > 0.95);
        // Au lit, puis réveil en forme.
        m.lever();
        m.aller(Lieu::Chambre);
        attendre(&mut m, 1.0);
        m.coucher();
        attendre(&mut m, 60.0);
        assert!(m.dort() && m.partie.dort && m.partie.moi().besoin(Besoin::Repos) > 0.95);
        m.reveiller();
        assert!(m.evenements.contains(&Evenement::Reveil(true)));
    }

    #[test]
    fn il_grandit_puis_un_oeuf_arrive() {
        let mut m = monde();
        naitre(&mut m);
        m.partie.moi_mut().croissance = 14.0;
        assert!(attendre(&mut m, 12.0).contains(&Evenement::Grandi(Stade::Petit)));
        m.partie.moi_mut().croissance = 71.0;
        assert!(attendre(&mut m, 12.0).contains(&Evenement::Grandi(Stade::Grand)));
        assert_eq!(m.partie.formes.count_ones(), 1);
        m.partie.moi_mut().croissance = 120.0;
        m.regler_heure(m.instant, 60.0);
        assert!(m.evenements.contains(&Evenement::Oeuf));
        // L'œuf rentre à la maison, le grand part au jardin.
        assert!(m.partie.adopter());
        m.inviter();
        assert_eq!(m.copains.len(), 1);
    }

    #[test]
    fn respirer_puis_se_sentir_mieux() {
        let mut m = monde();
        naitre(&mut m);
        m.souffler();
        assert_eq!(m.souffle().map(|s| s.0), Some(0));
        let e = attendre(&mut m, 61.0);
        assert!(e.contains(&Evenement::SouffleFini));
    }

    #[test]
    fn rien_ne_deborde() {
        // Une longue après-midi de doigts au hasard : pas de panique, tout reste borné.
        let mut m = monde();
        naitre(&mut m);
        let mut h = Hasard::new(9);
        for n in 0..30_000 {
            let (x, y) = (h.entre(-98.0, 98.0), h.entre(-200.0, 80.0));
            match h.entier(40) {
                0 => m.poser(x, y, &[(Zone::Lampe, [60, 200, 30, 30]), (Zone::Pot(1), [80, 320, 40, 40])]),
                1 => m.bouger(x, y),
                2 => m.lever(),
                3 if n % 7 == 0 => m.aller(*h.choix(&LIEUX)),
                _ => {}
            }
            m.avancer(1.0 / 30.0);
            m.evenements.clear();
            let p = m.pose();
            assert!(p.etire.is_finite() && m.acteur.x.abs() < 200.0 && m.ballon.x.abs() < 200.0 && m.ballon.y < 20.0);
            assert!(m.partie.moi().besoins.iter().all(|b| (0.0..=1.0).contains(b)));
        }
    }
}
