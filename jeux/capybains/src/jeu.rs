//! Le jeu vu par le joueur : relie la partie, les invités, la scène, l'interface et les sons.

use js_sys::Date;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{HtmlCanvasElement, Storage, Window};

use crate::audio::Audio;
use crate::betes::BETES;
use crate::camera::{Camera, avant};
use crate::ciel::{Ciel, JOURNEE, ciel};
use crate::economie::{LIEUX, NB_ILES, NB_LIEUX, NIVEAU_MAX, NOMS_ILES, Partie};
use crate::interface::{Commande, Contenu, Dessin, ETIQUETTE_ILE, Interface, Panneau, Portraits};
use crate::lieux::{self, PLANS};
use crate::maths::{Hasard, Pose, V3, doux, entre, suivre, v3};
use crate::modeles::Mod;
use crate::rendu::{Rendu, Scene};
use crate::scene::{Cadeau, Monde, chemin};
use crate::vie::{Evenement, Geste, Invite, Vie};

const CLE_PARTIE: &str = "capybains/partie";
const CLE_MUSIQUE: &str = "capybains/musique";
const CLE_SONS: &str = "capybains/son";

/// Les conseils, donnés une seule fois chacun (bits de `Partie::conseils`).
const OUVRIR: u16 = 1;
const RAMASSER: u16 = 1 << 1;
const CARESSER: u16 = 1 << 2;
const EMBELLIR: u16 = 1 << 3;
const MONTER: u16 = 1 << 4;
/// Un conseil ignoré n'insiste pas (secondes).
const PATIENCE: f32 = 14.0;

/// Sans rien toucher, l'interface s'efface (secondes).
const REVERIE: f32 = 30.0;
/// En deçà, un doigt qui bouge reste un toucher (pixels CSS).
const SEUIL_GLISSE: f32 = 9.0;
/// Hauteur de l'île visée : un peu sous le milieu de l'écran.
const REPOS_VUE: f32 = -0.12;

#[derive(Clone, Copy, PartialEq)]
enum Etape {
    /// Les premiers objets se préparent derrière l'écran de chargement.
    Attente,
    Accueil,
    /// Passage de la vitrine à la partie du joueur (temps écoulé).
    Fondu(f32),
    Jeu,
}

struct Doigt {
    id: i32,
    depart: (f32, f32),
    y: f32,
    /// Date du dernier mouvement (ms).
    t: f64,
    glisse: bool,
    /// Posé sur le monde, pas sur une étiquette.
    monde: bool,
}

pub struct Jeu {
    fenetre: Window,
    canvas: HtmlCanvasElement,
    ui: Interface,
    rendu: Rendu,
    scene: Scene,
    audio: Audio,
    monde: Monde,
    vie: Vie,
    partie: Partie,
    /// La partie du joueur, tant que l'accueil montre la vitrine.
    vraie: Option<Partie>,
    etape: Etape,
    hasard: Hasard,
    evenements: Vec<Evenement>,
    /// Objets modelés d'avance, un par un.
    prepares: usize,

    w: f32,
    h: f32,
    zoom: f32,
    /// Place le long des îles (0 : la première), élan, et but d'un défilement automatique.
    s: f32,
    elan: f32,
    but: Option<f32>,
    decal: f32,
    cam: Camera,
    compteur: (f32, f32),
    /// Bas de la barre du haut (pixels CSS).
    barre: f32,
    doigt: Option<Doigt>,
    /// Fin du dernier glissement parti d'une étiquette (ms) : le clic qui le suit ne compte pas.
    fin_glisse: f64,

    choisi: Option<usize>,
    page: usize,
    avant: f64,
    cache_depuis: Option<f64>,
    sauvee: f32,
    inactif: f32,
    /// L'interface s'est effacée.
    reve: bool,
    /// Yuzus arrivés coup sur coup : le son monte. Rang et temps depuis le dernier.
    rafale: (usize, f32),
    /// Temps depuis la dernière récolte à la main.
    recolte: f32,
    prochain_cadeau: f32,
    /// Yuzus de l'absence, pas encore remis.
    du: f64,
    conseil: (u16, f32),
    repit: f32,
    fete: f32,
}

fn stockage(f: &Window) -> Option<Storage> {
    f.local_storage().ok().flatten()
}

fn maintenant() -> f64 {
    Date::now() / 1000.0
}

impl Jeu {
    pub fn new(fenetre: Window, canvas: HtmlCanvasElement) -> Result<Jeu, JsValue> {
        let doc = fenetre.document().ok_or("page absente")?;
        let ui = Interface::new(doc)?;
        let rendu = Rendu::new(&canvas)?;
        let lu = |cle: &str| stockage(&fenetre).and_then(|s| s.get_item(cle).ok().flatten());
        let graine = Date::now() as u64;
        let audio = Audio::new(lu(CLE_MUSIQUE).as_deref() != Some("0"), lu(CLE_SONS).as_deref() != Some("0"), graine);
        let retour = lu(CLE_PARTIE).as_deref().and_then(Partie::lire).filter(|(p, _)| p.niveaux[0] > 0);
        let mut du = 0.0;
        let (partie, vraie) = match retour {
            Some((p, instant)) => {
                let absence = maintenant() - instant;
                if absence >= 60.0 {
                    du = p.absence(absence);
                }
                (p, None)
            }
            // Première visite : l'accueil montre une île épanouie, la partie commencera juste après.
            None => (vitrine(), Some(Partie::default())),
        };
        let s = if vraie.is_some() { 0.0 } else { (partie.iles - 1) as f32 };
        let mut jeu = Jeu {
            ui,
            rendu,
            scene: Scene::default(),
            audio,
            monde: Monde::new(graine ^ 5),
            vie: Vie::new(graine ^ 9),
            partie,
            vraie,
            etape: Etape::Attente,
            hasard: Hasard::new(graine ^ 3),
            evenements: Vec::new(),
            prepares: 0,
            w: 1.0,
            h: 1.0,
            zoom: 1.0,
            s,
            elan: 0.0,
            but: None,
            decal: REPOS_VUE,
            cam: Camera::viser(V3::ZERO, 1.0, 0.0, 1.0, 1.0),
            compteur: (0.0, 0.0),
            barre: 0.0,
            doigt: None,
            fin_glisse: -1e9,
            choisi: None,
            page: 0,
            avant: 0.0,
            cache_depuis: None,
            sauvee: 0.0,
            inactif: 0.0,
            reve: false,
            rafale: (0, 9.0),
            recolte: 9.0,
            prochain_cadeau: 60.0,
            du,
            conseil: (0, 0.0),
            repit: 1.2,
            fete: 0.0,
            fenetre,
            canvas,
        };
        jeu.ui.reglages(jeu.audio.musique, jeu.audio.sons);
        jeu.mesurer();
        jeu.chauffer(25.0);
        Ok(jeu)
    }

    /// Laisse vivre les invités quelques secondes d'avance : on n'arrive jamais sur une île déserte.
    fn chauffer(&mut self, secondes: f32) {
        const PAS: f32 = 1.0 / 20.0;
        for _ in 0..(secondes / PAS) as usize {
            self.vie.avancer(PAS, &self.partie, &mut self.evenements);
        }
        self.evenements.clear();
    }

    // ---------- Écran ----------

    fn taille(&self) -> (f32, f32) {
        (self.canvas.client_width().max(1) as f32, self.canvas.client_height().max(1) as f32)
    }

    /// Certains téléphones annoncent leur nouvelle taille avant de l'avoir prise : sans ce contrôle à
    /// chaque image, le monde resterait étiré après une rotation.
    fn suivre_taille(&mut self) {
        if self.taille() != (self.w, self.h) || self.ui.bas_barre() != self.barre {
            self.mesurer();
        }
    }

    /// Taille de l'écran et des pixels d'art : toujours un nombre entier de pixels réels.
    pub fn mesurer(&mut self) {
        let finesse = self.fenetre.device_pixel_ratio().max(1.0) as f32;
        let (w, h) = self.taille();
        // Une île tient toujours en largeur (187 pixels d'art) ; ni trop gros, ni illisible.
        let large = w / 187.0;
        let z = large.min(h / 290.0).min((h / 380.0).max(3.0)).max(large.min(1.5));
        self.zoom = (z * finesse + 0.01).floor().max(1.0) / finesse;
        (self.w, self.h) = (w, h);
        self.rendu.redimensionner(w, h, finesse);
        self.ui.regler_pixel(self.zoom, finesse);
        self.compteur = self.ui.centre_compteur();
        self.barre = self.ui.bas_barre();
    }

    /// La carte graphique a été reprise par le téléphone : on reconstruit tout.
    pub fn reprendre_dessin(&mut self) -> Result<(), JsValue> {
        self.rendu = Rendu::new(&self.canvas)?;
        self.prepares = 0;
        self.mesurer();
        Ok(())
    }

    fn viser(&self) -> Camera {
        Camera::viser(chemin(self.s), self.zoom, self.decal, self.w, self.h)
    }

    /// Plus haut défilement permis : l'île à découvrir, ou la dernière.
    fn s_max(&self) -> f32 {
        self.partie.ile_en_vue().unwrap_or(self.partie.iles - 1) as f32
    }

    /// Hauteur à l'écran entre deux îles (pixels CSS).
    fn etage(&self) -> f32 {
        (self.cam.ecran(chemin(0.0)).1 - self.cam.ecran(chemin(1.0)).1).max(1.0)
    }

    fn defiler(&mut self, dt: f32) {
        if self.doigt.as_ref().is_some_and(|d| d.glisse) {
            self.elan = suivre(self.elan, 0.0, 6.0, dt);
            return;
        }
        if let Some(but) = self.but {
            self.elan = 0.0;
            self.s = suivre(self.s, but, 4.2, dt);
            if (self.s - but).abs() < 0.002 {
                (self.s, self.but) = (but, None);
            }
        } else {
            self.s += self.elan * dt;
            self.elan = suivre(self.elan, 0.0, 3.2, dt);
            // Au bout, la vue revient toute seule.
            let bord = self.s.clamp(0.0, self.s_max());
            if self.s != bord {
                self.elan = suivre(self.elan, 0.0, 12.0, dt);
                self.s = suivre(self.s, bord, 9.0, dt);
            }
        }
        let vise = if self.choisi.is_some() {
            let (haut, bas) = self.ui.vue_libre(self.h);
            1.0 - (haut + bas) / self.h - 0.03
        } else {
            REPOS_VUE
        };
        self.decal = suivre(self.decal, vise, 5.5, dt);
        if let Some(l) = self.choisi {
            if (self.s - LIEUX[l].ile as f32).abs() > 0.75 && self.but.is_none() {
                self.fermer();
            }
        }
    }

    // ---------- Une image ----------

    pub fn image(&mut self, t: f64) -> Result<(), JsValue> {
        // Écrans à 120 images par seconde : une sur deux suffit, et le téléphone chauffe moins.
        if t - self.avant < 10.0 && self.avant > 0.0 {
            return Ok(());
        }
        let ecoule = ((t - self.avant) / 1000.0).clamp(0.0, 0.5) as f32;
        let dt = ecoule.min(0.05);
        self.avant = t;
        self.suivre_taille();
        if let Etape::Fondu(age) = self.etape {
            // En temps réel : même sur un téléphone à la peine, le voile se lève à l'heure.
            let apres = age + ecoule;
            self.etape = Etape::Fondu(apres);
            if age < 0.6 && apres >= 0.6 {
                self.commencer();
            }
            if apres >= 0.85 {
                self.ui.voile(false);
                self.etape = Etape::Jeu;
            }
        }
        self.monde.avancer(dt);
        self.vie.avancer(dt, &self.partie, &mut self.evenements);
        self.monde.rever(&self.vie, dt);
        self.partie.heure = (self.partie.heure + dt / JOURNEE).rem_euclid(1.0);
        let lumiere = ciel(self.partie.heure);
        self.raconter();
        self.encaisser(dt);
        self.defiler(dt);
        self.cam = self.viser();

        // Le monde
        self.monde.peindre(&mut self.scene, &self.partie, &self.vie, &self.cam, &lumiere, self.choisi);
        let (monde, cam) = (&self.monde, &self.cam);
        let (cx, cy) = self.compteur;
        monde.effets.peindre(&mut self.scene, monde.temps, lumiere.nuit, |k| monde.base(k), |k, depart| {
            let (x, y) = cam.ecran(depart);
            let (k, e) = (doux(k), k * k);
            cam.monde(entre(x, cx, e), entre(y, cy, k), depart) - avant() * (30.0 * k.min(0.5))
        });
        if !self.rendu.perdu() {
            let budget = if self.etape == Etape::Attente { 60.0 } else { 9.0 };
            let pret = self.preparer(budget)?;
            self.rendu.dessiner(&self.scene, &self.cam, &lumiere, self.monde.temps)?;
            if self.etape == Etape::Attente && pret {
                self.etape = Etape::Accueil;
                self.ui.corps("attente", false);
                self.ui.corps("accueil", true);
            }
        }
        if self.etape != Etape::Attente {
            self.ui.teindre(lumiere.haut, lumiere.bas, dt);
        }

        // L'interface
        if self.etape == Etape::Jeu {
            self.vivre(dt);
        }
        self.audio.avancer(lumiere.nuit);
        Ok(())
    }

    /// Modèle les objets de la scène, puis d'avance tous les autres, sans dépasser `budget` (ms).
    /// Vrai quand la scène est complète.
    fn preparer(&mut self, budget: f64) -> Result<bool, JsValue> {
        let debut = Date::now();
        for m in self.scene.utilises().collect::<Vec<_>>() {
            if !self.rendu.charger(m, debut + budget)? {
                return Ok(false);
            }
        }
        if self.etape != Etape::Attente && self.doigt.is_none() {
            while self.prepares < Mod::TOUS.len() && self.rendu.charger(Mod::TOUS[self.prepares], debut + budget * 0.5)? {
                self.prepares += 1;
            }
            // Puis les portraits de l'album, un par image.
            if self.prepares == Mod::TOUS.len() {
                if let Some(e) = (0..BETES.len()).find(|&e| !self.ui.portrait_pret(e)) {
                    self.portraits(e);
                }
            }
        }
        Ok(true)
    }

    /// Ce qui vient d'arriver aux invités : éclaboussures, yuzus, nouvelles têtes.
    fn raconter(&mut self) {
        let joue = self.etape == Etape::Jeu;
        for e in std::mem::take(&mut self.evenements) {
            match e {
                Evenement::Arrivee { espece } => {
                    if joue && self.partie.copains & (1 << espece) == 0 {
                        self.partie.copains |= 1 << espece;
                        self.portraits(espece);
                        self.ui.presenter(espece);
                        self.ui.nouveau_copain(true);
                        self.page = espece;
                        self.audio.copain();
                        self.sauver();
                    }
                }
                Evenement::Plouf { ile, p } => {
                    if self.monde.a_l_ecran(&self.cam, ile) {
                        self.monde.effets.plouf(self.monde.base(ile).point(p), 0xE6FAFA);
                        if joue {
                            self.audio.plouf();
                        }
                    }
                }
                Evenement::Gouttes { ile, p } => {
                    if self.monde.a_l_ecran(&self.cam, ile) {
                        self.monde.effets.plouf(self.monde.base(ile).point(p + v3(0.0, 0.35, 0.0)), 0xD9F3F7);
                    }
                }
                Evenement::Paiement { lieu, montant } => {
                    let plan = &PLANS[lieu];
                    let (de, vers) = (plan.centre + v3(0.0, 0.5, 0.0), plan.centre + plan.recolte);
                    self.monde.effets.laisser(lieu, LIEUX[lieu].ile, de, vers, montant);
                }
                Evenement::Lanterne { ile, p } => {
                    self.monde.effets.voeu(self.monde.base(ile).point(p));
                    if joue && self.monde.a_l_ecran(&self.cam, ile) {
                        self.audio.lanterne();
                    }
                }
            }
        }
    }

    /// Les yuzus arrivés au compteur.
    fn encaisser(&mut self, dt: f32) {
        self.rafale.1 += dt;
        self.recolte += dt;
        let bases: Vec<Pose> = (0..NB_ILES).map(|k| self.monde.base(k)).collect();
        for montant in self.monde.effets.avancer(dt, |k, p| bases[k].point(p)) {
            self.partie.yuzus += montant;
            if self.etape == Etape::Jeu {
                self.rafale = (if self.rafale.1 < 0.5 { self.rafale.0 + 1 } else { 0 }, 0.0);
                self.audio.yuzu(self.rafale.0, self.recolte < 2.0);
                self.ui.compter(self.partie.yuzus, true);
            }
        }
    }

    /// Tout ce qui ne vit que pendant la partie : étiquettes, conseils, cadeaux, sauvegarde.
    fn vivre(&mut self, dt: f32) {
        self.ui.compter(self.partie.yuzus, false);
        self.etiqueter();
        self.conseiller(dt);
        self.ui.avancer(dt);
        if let Some(prix) = self.choisi.and_then(|l| self.partie.prix_lieu(l)) {
            self.ui.part_fiche((self.partie.yuzus / prix).min(1.0) as f32);
        }

        self.inactif += dt;
        if self.inactif > REVERIE && self.ui.ouvert.is_none() && !self.reve {
            self.reve = true;
            self.ui.corps("reve", true);
        }

        // Un nuage passe avec un cadeau, de temps en temps.
        self.prochain_cadeau -= dt;
        if self.prochain_cadeau <= 0.0 && self.partie.revenu() > 0.0 {
            let ile = (self.s.round().max(0.0) as usize).min(self.partie.iles - 1);
            self.monde.cadeau = Some(Cadeau { ile, t: 0.0, sens: self.hasard.signe() });
            self.prochain_cadeau = self.hasard.entre(75.0, 110.0);
        }

        if self.fete > 0.0 {
            // La nuit tombe plus vite, pour que les lanternes brillent.
            if !(0.68..0.88).contains(&self.partie.heure) {
                self.partie.heure = (self.partie.heure + dt * 0.06).rem_euclid(1.0);
            }
            if (self.fete * 3.0).floor() != ((self.fete - dt) * 3.0).floor() {
                let p = chemin(self.s) + v3(0.0, -2.0, 1.0);
                self.monde.effets.fete(p, 4.0);
            }
            self.fete -= dt;
        }

        self.sauvee += dt;
        if self.sauvee > 10.0 {
            self.sauver();
        }
    }

    // ---------- Étiquettes et conseils ----------

    /// Point du monde au-dessus d'un lieu, où se pose son étiquette.
    fn ancre(&self, l: usize) -> (f32, f32) {
        let plan = &PLANS[l];
        let base = self.monde.base(LIEUX[l].ile);
        let haut = if self.partie.niveaux[l] < 3 { plan.etiquette.0 } else { plan.etiquette.1 };
        self.cam.ecran(base.point(plan.centre + v3(0.0, haut, 0.0)))
    }

    fn etiqueter(&mut self) {
        let part = |prix: f64, yuzus: f64| ((yuzus / prix * 100.0).floor() / 100.0).min(1.0) as f32;
        // Aucune étiquette ne passe sous la barre du haut (elles font 20 pixels d'art, 32 pour une île),
        // ni sous un message, le temps qu'on le lise.
        let libre = self.barre.max(self.ui.bas_annonce());
        let (plafond, plancher) = (libre + 22.0 * self.zoom, self.h + 60.0);
        for l in 0..NB_LIEUX {
            let ile = LIEUX[l].ile;
            let ouverte = ile < self.partie.iles && self.monde.age(ile) > 1.9;
            let vue = self.partie.prix_lieu(l).filter(|_| ouverte).and_then(|prix| {
                let (x, y) = self.ancre(l);
                let contenu = match self.partie.niveaux[l] {
                    0 => Contenu::Prix(prix, part(prix, self.partie.yuzus)),
                    _ if self.partie.yuzus >= prix => Contenu::Bourgeon,
                    _ => return None,
                };
                (y > plafond && y < plancher).then_some((x, y, contenu))
            });
            self.ui.etiqueter(l, &self.partie, vue);
        }
        // Celle de l'île à découvrir s'arrête sous la barre tant que l'île n'est pas loin.
        let vue = self.partie.ile_en_vue().zip(self.partie.prix_ile()).and_then(|(k, prix)| {
            let (x, y) = self.cam.ecran(self.monde.base(k).point(v3(0.0, 0.35, 1.2)));
            let plafond = self.barre + 34.0 * self.zoom;
            let contenu = Contenu::Prix(prix, part(prix, self.partie.yuzus));
            let assez_pres = y > plafond - 60.0 * self.zoom && y.max(plafond) >= libre + 34.0 * self.zoom;
            (assez_pres && y < plancher).then_some((x, y.max(plafond), contenu))
        });
        self.ui.etiqueter(ETIQUETTE_ILE, &self.partie, vue);
    }

    fn appris(&mut self, conseil: u16) {
        if self.partie.conseils & conseil == 0 {
            self.partie.conseils |= conseil;
            self.repit = 2.5;
        }
    }

    /// Un seul conseil à la fois, au moment où il sert.
    fn conseiller(&mut self, dt: f32) {
        self.repit -= dt;
        let sait = |c: u16| self.partie.conseils & c != 0;
        let mut choix: (u16, Option<&'static str>, Option<(f32, f32)>) = (0, None, None);
        if self.ui.ouvert.is_none() && self.repit <= 0.0 {
            if self.partie.niveaux[0] == 0 {
                choix = (OUVRIR, Some("Touche ici pour ouvrir ton premier bain"), Some(self.ancre(0)));
            } else if !sait(RAMASSER) {
                let fruit = self.monde.effets.fruits.iter().find(|f| f.pose() && self.monde.a_l_ecran(&self.cam, f.ile));
                let ou = fruit.map(|f| self.cam.ecran(self.monde.base(f.ile).point(f.position() - v3(0.0, 0.1, 0.0))));
                if ou.is_some() || self.conseil.0 == RAMASSER {
                    choix = (RAMASSER, Some("Touche les yuzus pour les ramasser"), ou);
                }
            } else if !sait(CARESSER) {
                let pose = |i: &&Invite| matches!(i.geste, Geste::Repos(_)) && i.t > 1.5 && self.monde.a_l_ecran(&self.cam, i.ile);
                let ou = self.vie.invites.iter().find(pose).map(|i| self.ecran_invite(i));
                if ou.is_some() || self.conseil.0 == CARESSER {
                    choix = (CARESSER, Some("Un petit câlin ? Touche un copain"), ou);
                }
            } else if !sait(EMBELLIR) {
                let pret = |l: &usize| self.partie.niveaux[*l] > 0 && self.partie.prix_lieu(*l).is_some_and(|p| self.partie.yuzus >= p);
                if let Some(l) = (0..NB_LIEUX).find(pret) {
                    choix = (EMBELLIR, Some("Une fleur ! Touche-la pour embellir ce lieu"), Some(self.ancre(l)));
                }
            } else if !sait(MONTER) && self.partie.ile_en_vue().is_some() && self.partie.iles > 1 && self.s < self.s_max() - 0.6 {
                let ou = (self.w * 0.5, self.h * 0.42);
                choix = (MONTER, Some("Glisse vers le bas : une île se cache plus haut"), Some(ou));
            }
        }
        let (quoi, texte, ou) = choix;
        self.conseil = if quoi == self.conseil.0 { (quoi, self.conseil.1 + dt) } else { (quoi, 0.0) };
        if quoi != 0 && quoi != OUVRIR && self.conseil.1 > PATIENCE {
            self.appris(quoi);
        }
        self.ui.conseiller(texte);
        self.ui.montrer(ou, quoi == MONTER);
    }

    // ---------- Actions ----------

    /// Un clic sur un bouton de la page, à l'instant `t` (ms).
    pub fn cliquer(&mut self, c: Commande, t: f64) {
        if t - self.fin_glisse > 350.0 {
            self.commande(c);
        }
    }

    fn commande(&mut self, c: Commande) {
        self.eveiller();
        match c {
            Commande::Entrer => self.entrer(),
            Commande::Lieu(l) if self.partie.niveaux[l] == 0 => self.construire(l),
            Commande::Lieu(l) => self.ouvrir_fiche(l),
            Commande::Embellir => {
                if let Some(l) = self.choisi {
                    self.construire(l);
                }
            }
            Commande::Precedent => self.voisin(NB_LIEUX - 1),
            Commande::Suivant => self.voisin(1),
            Commande::Ile => self.decouvrir(),
            Commande::Album => {
                self.audio.clic();
                self.basculer(Panneau::Album);
            }
            Commande::Copain(e) => {
                self.audio.clic();
                self.page = e;
                let _ = self.ui.album(&self.partie, e);
            }
            Commande::Reglages => {
                self.audio.clic();
                self.basculer(Panneau::Reglages);
            }
            Commande::Fermer => self.fermer(),
            Commande::Musique | Commande::Sons => {
                let (mut musique, mut sons) = (self.audio.musique, self.audio.sons);
                if c == Commande::Musique { musique = !musique } else { sons = !sons }
                self.audio.regler(musique, sons);
                self.audio.clic();
                self.ui.reglages(musique, sons);
                if let Some(s) = stockage(&self.fenetre) {
                    let _ = s.set_item(CLE_MUSIQUE, if musique { "1" } else { "0" });
                    let _ = s.set_item(CLE_SONS, if sons { "1" } else { "0" });
                }
            }
            Commande::Recommencer => {
                self.audio.clic();
                self.ui.certain(true);
            }
            Commande::Garder => {
                self.audio.clic();
                self.ui.certain(false);
            }
            Commande::Effacer => self.recommencer(),
            Commande::Merci => self.remercier(),
        }
    }

    /// Un geste du joueur : l'interface revient, et le son peut démarrer.
    fn eveiller(&mut self) {
        self.bouger();
        self.audio.reveiller();
    }

    /// La souris bouge : l'interface effacée réapparaît.
    pub fn bouger(&mut self) {
        self.inactif = 0.0;
        if std::mem::take(&mut self.reve) {
            self.ui.corps("reve", false);
        }
    }

    fn entrer(&mut self) {
        if self.etape != Etape::Accueil {
            return;
        }
        self.audio.activer();
        self.audio.clic();
        self.ui.corps("accueil", false);
        if self.vraie.is_some() {
            self.ui.voile(true);
            self.etape = Etape::Fondu(0.0);
        } else {
            self.etape = Etape::Jeu;
            if self.du > 0.0 {
                self.ui.retour(self.du);
            }
        }
    }

    /// Derrière le voile, la vitrine laisse place à la partie du joueur.
    fn commencer(&mut self) {
        if let Some(p) = self.vraie.take() {
            self.partie = p;
        }
        let graine = Date::now() as u64;
        self.vie = Vie::new(graine);
        self.monde = Monde::new(graine ^ 5);
        self.evenements.clear();
        (self.s, self.elan, self.but, self.decal, self.choisi) = (0.0, 0.0, None, REPOS_VUE, None);
        (self.prochain_cadeau, self.repit, self.fete, self.du) = (90.0, 1.2, 0.0, 0.0);
        (self.page, self.conseil) = (0, (0, 0.0));
        self.ui.oublier();
        self.ui.compter(self.partie.yuzus, false);
    }

    fn recommencer(&mut self) {
        self.audio.clic();
        self.fermer();
        self.vraie = Some(Partie::default());
        self.ui.voile(true);
        self.etape = Etape::Fondu(0.0);
        if let Some(s) = stockage(&self.fenetre) {
            let _ = s.remove_item(CLE_PARTIE);
        }
    }

    fn remercier(&mut self) {
        let du = std::mem::take(&mut self.du);
        self.fermer();
        if du > 0.0 {
            let p = self.cam.monde(self.w * 0.5, self.h * 0.52, self.cam.cible);
            self.recolte = 0.0;
            self.monde.effets.offrir(p, du, 9);
            self.sauver();
        }
    }

    fn basculer(&mut self, p: Panneau) {
        if self.ui.ouvert == Some(p) {
            self.fermer();
            return;
        }
        self.choisi = None;
        if p == Panneau::Album {
            (0..BETES.len()).for_each(|e| self.portraits(e));
            self.ui.nouveau_copain(false);
            let _ = self.ui.album(&self.partie, self.page);
        }
        self.ui.ouvrir(p);
    }

    fn fermer(&mut self) {
        if self.ui.ouvert == Some(Panneau::Retour) && self.du > 0.0 {
            // Fermer sans dire merci ne fait rien perdre.
            self.partie.yuzus += std::mem::take(&mut self.du);
        }
        self.choisi = None;
        self.ui.fermer();
    }

    fn ouvrir_fiche(&mut self, l: usize) {
        self.audio.clic();
        self.appris(EMBELLIR);
        self.choisi = Some(l);
        self.but = Some(LIEUX[l].ile as f32);
        let _ = self.ui.fiche(l, &self.partie, false);
        self.ui.ouvrir(Panneau::Fiche);
    }

    /// Passe à la fiche d'un autre lieu bâti.
    fn voisin(&mut self, pas: usize) {
        let Some(mut l) = self.choisi else { return };
        for _ in 0..NB_LIEUX {
            l = (l + pas) % NB_LIEUX;
            if self.partie.niveaux[l] > 0 {
                break;
            }
        }
        self.ouvrir_fiche(l);
    }

    /// Construit un lieu ou l'embellit, s'il y a de quoi.
    fn construire(&mut self, l: usize) {
        let en_vue = self.partie.ile_en_vue();
        if !self.partie.ameliorer(l) {
            self.audio.pas_encore();
            if self.choisi.is_some() {
                self.ui.refuser_embellir();
            } else {
                self.ui.refuser(l);
            }
            return;
        }
        let n = self.partie.niveaux[l];
        self.monde.embellir(l, n);
        let p = self.monde.base(LIEUX[l].ile).point(PLANS[l].centre + v3(0.0, 0.5, 0.0));
        self.monde.effets.petales(p, 22 + 4 * n as u32, 1.5);
        self.monde.effets.etincelles(p, 10 + 3 * n as u32, 1.6);
        self.audio.construire(n);
        self.vibrer(14);
        if n == 1 {
            self.appris(OUVRIR);
            self.vie.ouvrir(l);
            self.ui.annoncer(LIEUX[l].nom);
            if en_vue != self.partie.ile_en_vue() {
                self.monde.deviner();
            }
        } else {
            self.appris(EMBELLIR);
        }
        if self.choisi == Some(l) {
            let _ = self.ui.fiche(l, &self.partie, true);
        }
        if self.partie.complet() {
            self.feter();
        }
        self.sauver();
    }

    fn decouvrir(&mut self) {
        let k = self.partie.iles;
        if !self.partie.decouvrir() {
            self.audio.pas_encore();
            self.ui.refuser(ETIQUETTE_ILE);
            return;
        }
        self.monde.decouvrir(k);
        self.but = Some(k as f32);
        self.monde.effets.petales(lieux::ile(k) + v3(0.0, 0.8, 1.0), 40, 3.0);
        self.audio.ile();
        self.vibrer(20);
        self.ui.annoncer(NOMS_ILES[k]);
        self.repit = self.repit.max(3.0);
        self.sauver();
    }

    fn feter(&mut self) {
        self.fermer();
        self.fete = 45.0;
        self.audio.fete();
        self.ui.annoncer("Tout est en fleurs. Merci ♥");
    }

    fn vibrer(&self, ms: u32) {
        let nav = self.fenetre.navigator();
        // Safari sur iPhone n'a pas de vibreur : l'appeler planterait le jeu.
        let existe = js_sys::Reflect::get(&nav, &"vibrate".into()).is_ok_and(|f| f.is_function());
        if existe && self.audio.sons {
            let _ = nav.vibrate_with_duration(ms);
        }
    }

    // ---------- Toucher ----------

    pub fn poser_doigt(&mut self, id: i32, x: f32, y: f32, monde: bool, t: f64) {
        self.eveiller();
        if self.doigt.is_none() && self.etape == Etape::Jeu {
            self.doigt = Some(Doigt { id, depart: (x, y), y, t, glisse: false, monde });
            // Un doigt posé arrête le défilement.
            self.elan = 0.0;
        }
    }

    pub fn bouger_doigt(&mut self, id: i32, x: f32, y: f32, t: f64) {
        let etage = self.etage();
        let s_max = self.s_max();
        let Some(d) = self.doigt.as_mut().filter(|d| d.id == id) else { return };
        if !d.glisse && (x - d.depart.0).hypot(y - d.depart.1) > SEUIL_GLISSE {
            d.glisse = true;
            d.y = y;
            self.but = None;
        }
        if d.glisse {
            // Le monde suit le doigt ; au bout, il résiste.
            let mut ds = (y - d.y) / etage;
            if (self.s < 0.0 && ds < 0.0) || (self.s > s_max && ds > 0.0) {
                ds *= 0.35;
            }
            let duree = ((t - d.t) / 1000.0).max(0.004) as f32;
            self.elan += (ds / duree - self.elan) * 0.35;
            self.s += ds;
            (d.y, d.t) = (y, t);
        }
    }

    pub fn lever_doigt(&mut self, id: i32, annule: bool, t: f64) {
        // Sur iPhone, le son ne peut repartir qu'au lever du doigt.
        self.audio.reveiller();
        let Some(d) = self.doigt.take_if(|d| d.id == id) else { return };
        if d.glisse {
            if !d.monde {
                self.fin_glisse = t;
            }
            // Un doigt resté immobile avant de se lever ne lance rien.
            if t - d.t > 80.0 {
                self.elan = 0.0;
            }
            self.elan = self.elan.clamp(-4.0, 4.0);
            self.appris(MONTER);
        } else if d.monde && !annule {
            self.toucher(d.depart.0, d.depart.1);
        }
    }

    pub fn rouler(&mut self, delta: f32) {
        if self.etape != Etape::Jeu {
            return;
        }
        self.eveiller();
        self.but = None;
        self.elan = 0.0;
        self.s = (self.s - delta / self.etage()).clamp(-0.04, self.s_max() + 0.04);
        self.appris(MONTER);
    }

    /// Clavier (ordinateur). Vrai si la touche a servi.
    pub fn touche(&mut self, nom: &str) -> bool {
        self.eveiller();
        match (nom, self.etape) {
            ("Enter" | " ", Etape::Accueil) => self.commande(Commande::Entrer),
            ("Escape", Etape::Jeu) => self.commande(Commande::Fermer),
            ("ArrowUp" | "PageUp", Etape::Jeu) => self.but = Some((self.s + 0.05).ceil().min(self.s_max())),
            ("ArrowDown" | "PageDown", Etape::Jeu) => self.but = Some((self.s - 0.05).floor().max(0.0)),
            ("m" | "M", Etape::Jeu) => self.commande(Commande::Musique),
            _ => return false,
        }
        true
    }

    fn ecran_invite(&self, i: &Invite) -> (f32, f32) {
        self.cam.ecran(self.monde.base(i.ile).point(Monde::milieu(i)))
    }

    /// Un toucher dans le monde : cadeau, yuzus, invité, lieu, puis nuages.
    fn toucher(&mut self, x: f32, y: f32) {
        if matches!(self.ui.ouvert, Some(Panneau::Album | Panneau::Reglages | Panneau::Retour)) {
            self.fermer();
            return;
        }
        let unite = self.cam.echelle();
        let loin = |p: (f32, f32)| (p.0 - x).hypot(p.1 - y);
        if let Some(c) = self.monde.cadeau {
            let p = c.position();
            if loin(self.cam.ecran(p + v3(0.0, 0.35, 0.0))) < unite * 0.95 {
                let montant = (self.partie.revenu() * 30.0).max(5.0).round();
                self.monde.cadeau = None;
                self.monde.effets.petales(p, 16, 0.6);
                self.monde.effets.offrir(p + v3(0.0, 0.4, 0.0), montant, 5);
                self.recolte = 0.0;
                self.audio.copain();
                self.vibrer(12);
                return;
            }
        }
        let fruit = self.monde.effets.fruits.iter().filter(|f| f.pose()).map(|f| {
            let p = self.monde.base(f.ile).point(f.position() + v3(0.0, 0.12, 0.0));
            (loin(self.cam.ecran(p)), f.lieu)
        });
        if let Some((d, lieu)) = fruit.min_by(|a, b| a.0.total_cmp(&b.0)) {
            if d < (unite * 0.62).max(26.0) {
                let bases: Vec<Pose> = (0..NB_ILES).map(|k| self.monde.base(k)).collect();
                self.monde.effets.ramasser(lieu, |k, p| bases[k].point(p));
                self.recolte = 0.0;
                self.appris(RAMASSER);
                self.vibrer(6);
                return;
            }
        }
        let invite = self.vie.invites.iter().enumerate().filter(|(_, i)| i.taille > 0.6);
        let invite = invite.map(|(n, i)| (loin(self.ecran_invite(i)), n)).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((d, n)) = invite {
            if d < (unite * 0.50).max(20.0) {
                self.caresser(n);
                return;
            }
        }
        // Le lieu le plus proche, s'il est assez près.
        let lieu = (0..NB_LIEUX).filter(|&l| LIEUX[l].ile < self.partie.iles).map(|l| {
            let base = self.monde.base(LIEUX[l].ile);
            (loin(self.cam.ecran(base.point(PLANS[l].centre + v3(0.0, 0.45, 0.0)))), l)
        });
        if let Some((d, l)) = lieu.min_by(|a, b| a.0.total_cmp(&b.0)) {
            if d < unite * 1.75 {
                match self.partie.niveaux[l] {
                    0 => self.construire(l),
                    _ if self.choisi == Some(l) => self.fermer(),
                    _ => self.ouvrir_fiche(l),
                }
                return;
            }
        }
        if let Some(k) = self.partie.ile_en_vue() {
            if loin(self.cam.ecran(lieux::ile(k) + v3(0.0, 0.2, 0.6))) < unite * 2.3 {
                self.decouvrir();
                return;
            }
        }
        if self.choisi.is_some() {
            self.fermer();
        } else {
            // Rien ici, juste une petite étincelle.
            self.monde.effets.etincelles(self.cam.monde(x, y, self.cam.cible) - v3(0.0, 0.6, 0.0), 3, 0.25);
        }
    }

    fn caresser(&mut self, n: usize) {
        let i = &self.vie.invites[n];
        let tete = self.monde.base(i.ile).point(Monde::milieu(i) + v3(0.0, 0.45, 0.2));
        self.monde.effets.coeurs(tete, 4);
        self.audio.caresse(self.partie.caresses as usize);
        self.partie.caresses += 1;
        self.appris(CARESSER);
        self.vibrer(8);
        if let Some(pourboire) = self.vie.caresser(n, &self.partie) {
            self.recolte = 0.0;
            self.monde.effets.offrir(tete, pourboire, 1);
        }
    }

    // ---------- Album ----------

    /// Dessine une bête pour l'album, une fois pour toutes : en petit pour la grille, et en grand.
    fn portraits(&mut self, espece: usize) {
        if self.ui.portrait_pret(espece) || self.rendu.perdu() {
            return;
        }
        let jour = ciel(0.2);
        let mut modele = Invite::modele(espece);
        // De trois quarts, le museau du capybara se reconnaît tout de suite.
        modele.cap = if BETES[espece].hanches.len() == 4 { 0.6 } else { 0.0 };
        let petit = self.portrait(&modele, 32, 30, &jour);
        modele.taille = 1.7;
        if let (Ok(petit), Ok(grand)) = (petit, self.portrait(&modele, 72, 56, &jour)) {
            self.ui.recevoir_portrait(espece, Portraits { petit, grand });
        }
    }

    /// Une bête seule sur fond transparent, posée au milieu et en bas d'un cadre de `w` × `h` pixels.
    fn portrait(&mut self, i: &Invite, w: usize, h: usize, jour: &Ciel) -> Result<Dessin, JsValue> {
        let mut s = Scene::default();
        s.vider();
        self.monde.invite(&mut s, i, Pose::NEUTRE);
        for m in s.utilises().collect::<Vec<_>>() {
            self.rendu.charger(m, f64::INFINITY)?;
        }
        let cam = Camera::viser(v3(0.0, 0.6 * i.taille, 0.0), 1.0, 0.0, 127.0, 127.0);
        let octets = self.rendu.portrait(&s, &cam, jour)?;
        Ok(cadrer((cam.lw as usize, cam.lh as usize, octets), w, h))
    }

    // ---------- Sauvegarde, sommeil et réveil ----------

    pub fn sauver(&mut self) {
        self.sauvee = 0.0;
        // La vitrine de l'accueil n'est pas une partie.
        if self.vraie.is_some() || !matches!(self.etape, Etape::Jeu) {
            return;
        }
        let mut p = self.partie.clone();
        p.yuzus += self.monde.effets.en_attente() + self.du;
        if let Some(s) = stockage(&self.fenetre) {
            let _ = s.set_item(CLE_PARTIE, &p.ecrire(maintenant()));
        }
    }

    /// La page passe à l'arrière-plan : plus un bruit, et tout est gardé.
    pub fn endormir(&mut self) {
        if self.cache_depuis.is_none() {
            self.sauver();
            self.cache_depuis = Some(maintenant());
            self.doigt = None;
            self.audio.endormir();
        }
    }

    pub fn reveiller(&mut self) {
        let Some(depuis) = self.cache_depuis.take() else { return };
        self.audio.reveiller();
        let absence = maintenant() - depuis;
        if self.etape != Etape::Jeu || absence < 5.0 {
            return;
        }
        let gain = self.partie.absence(absence);
        if absence < 60.0 || gain < 1.0 || self.ui.ouvert == Some(Panneau::Retour) {
            self.partie.yuzus += gain;
        } else {
            self.fermer();
            self.du = gain;
            self.ui.retour(gain);
        }
        self.sauver();
    }
}

/// Recadre un dessin au plus près de ce qu'il montre. Trop haut, il garde la tête plutôt que les pieds.
fn cadrer((lw, lh, octets): Dessin, w: usize, h: usize) -> Dessin {
    let plein = |x: usize, y: usize| octets[(y * lw + x) * 4 + 3] > 0;
    let colonnes: Vec<usize> = (0..lw).filter(|&x| (0..lh).any(|y| plein(x, y))).collect();
    let rangs: Vec<usize> = (0..lh).filter(|&y| (0..lw).any(|x| plein(x, y))).collect();
    let mut sortie = vec![0; w * h * 4];
    if let (Some(&g), Some(&d), Some(&haut), Some(&bas)) = (colonnes.first(), colonnes.last(), rangs.first(), rangs.last()) {
        let dx = (g + d + 1) as i32 / 2 - w as i32 / 2;
        let dy = (bas as i32 + 1 - h as i32).min(haut as i32);
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let (sx, sy) = (x + dx, y + dy);
                if (0..lw as i32).contains(&sx) && (0..lh as i32).contains(&sy) {
                    let (de, vers) = ((sy as usize * lw + sx as usize) * 4, (y as usize * w + x as usize) * 4);
                    sortie[vers..vers + 4].copy_from_slice(&octets[de..de + 4]);
                }
            }
        }
    }
    (w, h, sortie)
}

/// Une île déjà épanouie, pour l'accueil des nouveaux.
fn vitrine() -> Partie {
    let mut niveaux = [0; NB_LIEUX];
    niveaux[0] = NIVEAU_MAX;
    niveaux[1] = NIVEAU_MAX - 1;
    Partie { niveaux, copains: u16::MAX, heure: 0.06, ..Partie::default() }
}

/// Le bouton touché, en remontant depuis l'élément visé par un clic.
pub fn commande_de(cible: Option<web_sys::EventTarget>) -> Option<Commande> {
    let e: web_sys::Element = cible?.dyn_into().ok()?;
    Commande::lire(&e.closest("[data-cmd]").ok()??.get_attribute("data-cmd")?)
}
