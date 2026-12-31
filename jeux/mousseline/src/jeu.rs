//! Le jeu vu par le joueur : relie l'île, les dialogues, la page, les sons et la sauvegarde.

use std::collections::VecDeque;

use js_sys::Date;
use wasm_bindgen::{Clamped, JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData, Storage, Window};

use crate::audio::{Alentours, Audio};
use crate::boutique::{PRIX_TOIT, a_vendre, etal, souhait, tresor};
use crate::couleurs::{SAISONS, Saison};
use crate::icones::{nommee, vignette};
use crate::ile::{FEU, Ile, MAISONS, mat};
use crate::interface::{Action, Case, Detail, Interface, Page, Valeur, nombre};
use crate::maisons::{Maison, TOITS, batir};
use crate::maths::{Hasard, hache, rampe};
use crate::meubles::{Genre, MEUBLES};
use crate::monde::{Butin, Evenement, Grain, Lieu, Monde};
use crate::objets::{CHAPEAUX, COQUILLAGES, FLEURS, FRUITS, INSECTES, Objet, POISSONS, TENUES, indice};
use crate::paroles::{BIENVENUE, BOUTEILLES, DORMEUR, FICELLE, FICELLE_ACCUEIL, FICELLE_ACHAT, FICELLE_VENTE, RENCONTRES, VOISINS, bavardage, bonjour, remplir, reveillon};
use crate::partie::{Lettre, MAISON, NB_VOISINS, Partie};
use crate::persos::{CHEVEUX, Corps, NB_COIFFURES, PEAUX, Pose, Yeux, dessiner};
use crate::pieces::CASE;
use crate::rendu::Cadre;
use crate::scene::{Choix, FICELLE_ICI, Scene, carte};
use crate::temps::{Instant, Meteo, date_du, saison_du};
use crate::toile::{Image, mele};
use crate::voisins::rapprocher;

const CLE_PARTIE: &str = "mousseline/partie";
const CLE_MUSIQUE: &str = "mousseline/musique";
const CLE_SONS: &str = "mousseline/son";
const CLE_SAISON: &str = "mousseline/saison";
const CLE_CIEL: &str = "mousseline/ciel";

/// Les conseils, donnés une seule fois chacun (bits de `Partie::conseils`).
const MARCHER: u32 = 1;
const SECOUER: u32 = 1 << 1;
const PAPOTER: u32 = 1 << 2;
const PECHER: u32 = 1 << 3;
const DECORER: u32 = 1 << 4;
const VENDRE: u32 = 1 << 5;
const PLANTER: u32 = 1 << 6;
const DORMIR: u32 = 1 << 7;

/// En deçà, un doigt qui bouge reste un toucher (pixels CSS).
const SEUIL_GLISSE: f32 = 12.0;
/// Lettres dites par seconde.
const DEBIT: f32 = 34.0;

const JOURS: [&str; 7] = ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."];
const MOIS: [&str; 12] = ["janv.", "févr.", "mars", "avril", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."];
/// Ciels que l'on peut demander : nom et heure.
const CIELS: [(&str, f32); 5] = [("Vrai", -1.0), ("Matin", 8.6), ("Jour", 14.0), ("Soir", 19.2), ("Nuit", 22.5)];

const MERCIS: [&str; 4] = [
    "Oh, pour moi ? C’est adorable. Merci, {nom}.",
    "Un cadeau, comme ça, sans raison ? Ce sont les meilleurs.",
    "Je vais le poser là où je le vois en me levant. Merci !",
    "Tu sais, tu n’avais pas besoin. Ça me fait tout chaud, là, dedans.",
];

#[derive(Clone, Copy, PartialEq)]
enum Etape {
    Attente,
    Accueil,
    Jeu,
}

#[derive(Clone, Copy, PartialEq)]
enum Qui {
    Voisin(usize),
    Ficelle,
}

#[derive(Clone, Copy, PartialEq)]
enum Reponse {
    Bavarder,
    Offrir,
    Donner,
    Partir,
    Boutique(usize),
}

struct Dialogue {
    qui: Qui,
    lignes: VecDeque<String>,
    suite: Vec<(&'static str, Reponse)>,
    texte: Vec<char>,
    dits: f32,
    /// Les réponses sont affichées.
    choix: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Ecran {
    Rien,
    Creation,
    Sac(usize),
    /// Choisir un meuble à sortir.
    Meubles,
    Carnet(usize),
    Boutique(usize),
    Offrir(usize),
    Lettre,
    Bouteille,
    Phare,
    Reglages(bool),
}

/// Ce que fait un bouton de la page.
#[derive(Clone, Copy, PartialEq)]
enum Acte {
    Croquer(Objet),
    Planter(Objet),
    Placer(u8),
    Tapisser(Objet),
    Acheter(Objet),
    Vendre(Objet, u16),
    ToutVendre,
    Agrandir,
    Peindre(u8),
    Offrir(Objet),
    Prendre,
    Fermer,
    Commencer,
    Recommencer,
    Effacer,
    Garder,
}

struct Doigt {
    id: i32,
    depart: (f32, f32),
    ici: (f32, f32),
    glisse: bool,
    /// Meuble tenu : écart entre le doigt et sa case.
    prise: Option<(f32, f32)>,
}

pub struct Jeu {
    fenetre: Window,
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    ui: Interface,
    audio: Audio,
    cadre: Cadre,
    scene: Scene,
    monde: Monde,
    hasard: Hasard,
    etape: Etape,
    ecran: Ecran,
    /// Article choisi dans la grille, et ce que montrent la grille et les boutons.
    choisi: Option<usize>,
    liste: Vec<Option<Objet>>,
    actes: Vec<Acte>,
    mot: String,
    dialogue: Option<Dialogue>,
    derniers: [Option<&'static str>; NB_VOISINS],
    atelier: bool,
    choix: Option<Choix>,

    w: f32,
    h: f32,
    finesse: f32,
    /// Taille d'un pixel d'art, en pixels CSS.
    p: f32,
    doigt: Option<Doigt>,
    touches: Vec<String>,

    saison: Option<Saison>,
    ciel: usize,
    avant: f64,
    seconde: f32,
    sauvee: f32,
    repit: f32,
    boutons: u32,
    /// Cœur gagné pendant un dialogue : on l'annonce après.
    coeur: Option<usize>,
    alentours: Alentours,
}

fn stockage(f: &Window) -> Option<Storage> {
    f.local_storage().ok().flatten()
}

/// Jours écoulés et heure, à la montre du joueur.
fn montre() -> (i64, f32, f64) {
    let d = Date::new_0();
    let s = d.get_time() / 1000.0;
    let local = s - d.get_timezone_offset() * 60.0;
    ((local / 86_400.0).floor() as i64, ((local.rem_euclid(86_400.0)) / 3600.0) as f32, s)
}

fn maj(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|p| p.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

impl Jeu {
    pub fn new(fenetre: Window, canvas: HtmlCanvasElement) -> Result<Jeu, JsValue> {
        let doc = fenetre.document().ok_or("page absente")?;
        let ui = Interface::new(doc)?;
        let ctx: CanvasRenderingContext2d = canvas.get_context("2d")?.ok_or("pas de toile")?.dyn_into()?;
        let lu = |cle: &str| stockage(&fenetre).and_then(|s| s.get_item(cle).ok().flatten());
        let graine = Date::now() as u64;
        let audio = Audio::new(lu(CLE_MUSIQUE).as_deref() != Some("0"), lu(CLE_SONS).as_deref() != Some("0"), graine);
        let ile = Ile::new();
        let partie = lu(CLE_PARTIE).as_deref().and_then(|t| Partie::lire(t, &ile)).unwrap_or_else(|| Partie::new(&ile));
        let saison = lu(CLE_SAISON).and_then(|s| s.parse::<usize>().ok()).and_then(|n| SAISONS.get(n).copied());
        let ciel = lu(CLE_CIEL).and_then(|s| s.parse::<usize>().ok()).filter(|n| *n < CIELS.len()).unwrap_or(0);
        let (instant, maintenant) = instant(saison, ciel);
        let toit = partie.toit;
        let boutons = partie.boutons;
        let monde = Monde::new(ile, partie, instant, maintenant, graine);
        let mut jeu = Jeu {
            ui,
            audio,
            cadre: Cadre::new(),
            scene: Scene::new(instant.saison, toit),
            monde,
            hasard: Hasard::new(graine ^ 3),
            etape: Etape::Attente,
            ecran: Ecran::Rien,
            choisi: None,
            liste: Vec::new(),
            actes: Vec::new(),
            mot: String::new(),
            dialogue: None,
            derniers: [None; NB_VOISINS],
            atelier: false,
            choix: None,
            w: 1.0,
            h: 1.0,
            finesse: 1.0,
            p: 2.0,
            doigt: None,
            touches: Vec::new(),
            saison,
            ciel,
            avant: 0.0,
            seconde: 0.0,
            sauvee: 0.0,
            repit: 2.5,
            boutons,
            coeur: None,
            alentours: Alentours::default(),
            fenetre,
            canvas,
            ctx,
        };
        if jeu.neuve() {
            // On arrive près du feu, devant la roulotte de Ficelle.
            (jeu.monde.joueur.x, jeu.monde.joueur.y) = (FICELLE_ICI.0 as f32 - 32.0, FICELLE_ICI.1 as f32 + 12.0);
        }
        jeu.ui.boutons(boutons, false);
        jeu.ui.atelier(false);
        jeu.mesurer();
        Ok(jeu)
    }

    /// Le joueur ne s'est pas encore présenté.
    fn neuve(&self) -> bool {
        self.monde.partie.nom.is_empty()
    }

    // ---------- Écran ----------

    fn taille(&self) -> (f32, f32) {
        (self.canvas.client_width().max(1) as f32, self.canvas.client_height().max(1) as f32)
    }

    /// Taille des pixels d'art : toujours un nombre entier de pixels réels.
    pub fn mesurer(&mut self) {
        let finesse = self.fenetre.device_pixel_ratio().max(1.0) as f32;
        let (w, h) = self.taille();
        let z = (w / 186.0).min(h / 300.0).max((w.min(h) / 230.0).min(2.0));
        self.p = (z * finesse + 0.02).floor().max(1.0) / finesse;
        (self.w, self.h, self.finesse) = (w, h, finesse);
        let (cw, ch) = ((w / self.p).ceil() as i32, (h / self.p).ceil() as i32);
        self.cadre.tailler(cw, ch);
        self.canvas.set_width(cw as u32);
        self.canvas.set_height(ch as u32);
        // Le canvas dépasse d'une fraction de pixel plutôt que d'être étiré.
        let s = self.canvas.style();
        let _ = s.set_property("width", &format!("{}px", cw as f32 * self.p));
        let _ = s.set_property("height", &format!("{}px", ch as f32 * self.p));
        self.ui.regler_pixel(self.p);
    }

    fn fenetre_change(&self) -> bool {
        let corps = self.fenetre.document().and_then(|d| d.body());
        let Some(c) = corps else { return false };
        (c.client_width() as f32 - self.w).abs() > 0.5 || (c.client_height() as f32 - self.h).abs() > 0.5 || (self.fenetre.device_pixel_ratio().max(1.0) as f32 - self.finesse).abs() > 0.01
    }

    fn au_monde(&self, x: f32, y: f32) -> (f32, f32) {
        (x / self.p + self.cadre.cx as f32, y / self.p + self.cadre.cy as f32)
    }

    // ---------- Une image ----------

    pub fn image(&mut self, t: f64) -> Result<(), JsValue> {
        // Écrans à 120 images par seconde : une sur deux suffit, et le téléphone chauffe moins.
        if t - self.avant < 10.0 && self.avant > 0.0 {
            return Ok(());
        }
        let dt = ((t - self.avant) / 1000.0).clamp(0.0, 0.05) as f32;
        self.avant = t;
        if self.fenetre_change() {
            self.canvas.style().remove_property("width")?;
            self.canvas.style().remove_property("height")?;
            self.mesurer();
        }
        self.seconde -= dt;
        if self.seconde <= 0.0 {
            self.seconde = 1.0;
            self.chaque_seconde();
        }
        self.conduire();
        self.monde.avancer(dt);
        self.raconter();
        self.parler(dt);
        self.ui.avancer(dt);
        if self.etape == Etape::Jeu {
            self.conseiller(dt);
            self.sauvee += dt;
            if self.sauvee > 20.0 {
                self.sauver();
            }
        }

        // La vue s'écarte de ce que cachent les panneaux.
        self.scene.vise.1 = if self.dialogue.is_some() { 34.0 } else if self.atelier { self.scene.vise.1 } else { 0.0 };
        if !self.atelier {
            self.scene.vise.0 = 0.0;
        }
        self.scene.changer(self.monde.instant.saison, self.monde.partie.toit);
        self.scene.viser(&self.monde, &mut self.cadre, dt);
        self.scene.peindre(&self.monde, &mut self.cadre, self.choix);
        let j = (self.monde.joueur.x as i32, self.monde.joueur.y as i32 - 14);
        self.cadre.iris(j.0, j.1, self.monde.ouverture());
        let image = ImageData::new_with_u8_clamped_array_and_sh(Clamped(&self.cadre.sortie), self.cadre.w as u32, self.cadre.h as u32)?;
        self.ctx.put_image_data(&image, 0.0, 0.0)?;

        if self.etape == Etape::Attente {
            self.etape = Etape::Accueil;
            self.ui.corps("attente", false);
            self.ui.corps("accueil", true);
        }
        self.audio.avancer(self.monde.instant.moment(), self.alentours);
        Ok(())
    }

    fn chaque_seconde(&mut self) {
        let (q, maintenant) = instant(self.saison, self.ciel);
        self.monde.regler_heure(q, maintenant);
        let h = montre().1;
        let (d, m) = q.date;
        self.ui.horloge(&format!("{}:{:02}", h as i32, (h.fract() * 60.0) as i32), &if self.w / self.p < 230.0 { format!("{d} {}", MOIS[m as usize - 1]) } else { format!("{} {d} {}", JOURS[(q.jour + 3).rem_euclid(7) as usize], MOIS[m as usize - 1]) });
        self.ecouter_alentours();
        // Couleur des bords de l'écran, pour les barres du téléphone.
        let s = &self.cadre.sortie;
        let (w, h) = (self.cadre.w as usize, self.cadre.h as usize);
        if s.len() >= w * h * 4 && w > 8 {
            let bord = |y: usize| {
                let somme = (0..w).step_by(4).fold([0u32; 4], |a, x| {
                    let i = (y * w + x) * 4;
                    [a[0] + s[i] as u32, a[1] + s[i + 1] as u32, a[2] + s[i + 2] as u32, a[3] + 1]
                });
                // Arrondi : la nuance ne change pas à chaque pas.
                let [r, v, b] = [0, 1, 2].map(|k| (somme[k] / somme[3]) & 0xF0 | 8);
                r << 16 | v << 8 | b
            };
            let (a, b) = (bord(0), bord(h - 1));
            self.ui.teindre(a, b);
        }
    }

    fn ecouter_alentours(&mut self) {
        let m = &self.monde;
        let (x, y) = if m.lieu == Lieu::Dehors { (m.joueur.x, m.joueur.y) } else { (0.0, 0.0) };
        let mut a = Alentours {
            pluie: (m.meteo == Meteo::Pluie) as u8 as f32,
            nuit: m.instant.nuit(),
            dedans: m.lieu != Lieu::Dehors,
            hiver: m.instant.saison == Saison::Hiver,
            ..Alentours::default()
        };
        if m.lieu == Lieu::Dehors {
            // On sonde l'eau en étoile autour du joueur.
            for k in 0..16 {
                let (s, c) = (k as f32 * std::f32::consts::TAU / 16.0).sin_cos();
                for d in 1..=12 {
                    let q = (x + c * d as f32 * 12.0, y + s * d as f32 * 12.0);
                    let force = 1.0 - d as f32 / 13.0;
                    match m.ile.matiere(q.0 as i32, q.1 as i32) {
                        mat::MER => a.mer = a.mer.max(force),
                        mat::RIVIERE => a.riviere = a.riviere.max(force * 0.7),
                        mat::CHUTE => a.riviere = a.riviere.max(force * 1.6),
                        _ => {}
                    }
                }
            }
            a.mer = a.mer.max(0.12);
            if a.nuit > 0.25 {
                a.feu = 1.0 - rampe(30.0, 130.0, (x - FEU.0 as f32).hypot(y - FEU.1 as f32));
            }
        }
        self.alentours = a;
    }

    // ---------- Ce qui vient d'arriver ----------

    fn raconter(&mut self) {
        let joue = self.etape == Etape::Jeu;
        for e in std::mem::take(&mut self.monde.evenements) {
            match e {
                Evenement::Boum if joue => self.audio.boum(),
                _ if !joue => {}
                Evenement::Pas(m) => self.audio.pas(m),
                Evenement::Secoue => {
                    self.appris(SECOUER);
                    self.audio.feuillage();
                }
                Evenement::Tombe => self.audio.tombe(),
                Evenement::Ramasse(Butin::Boutons(n), _) => {
                    self.audio.boutons();
                    self.ui.annoncer(nommee("Bouton").as_ref(), &format!("{n} boutons"), "", 1.3);
                }
                Evenement::Ramasse(Butin::Objet(o), _) => {
                    self.audio.ramasse();
                    let n = self.monde.partie.combien(o);
                    self.ui.annoncer(Some(&o.icone()), &o.nom(), &if n > 1 { format!("{n} dans ton sac") } else { String::new() }, 1.5);
                }
                Evenement::Prise(o, neuf) => {
                    self.audio.prise(neuf);
                    self.vibrer(if neuf { 25 } else { 12 });
                    let mot = if neuf { maj(description(o)) } else { format!("{} dans ton sac", self.monde.partie.combien(o)) };
                    self.ui.annoncer(Some(&o.icone()), &format!("{} !", maj(&o.article())), &mot, if neuf { 4.2 } else { 2.0 });
                    if neuf {
                        self.ui.neuf("b-carnet", true);
                    }
                    self.sauver();
                }
                Evenement::Lance => self.audio.lance(),
                Evenement::Plouf => self.audio.plouf(),
                Evenement::Tremble => self.audio.tremble(),
                Evenement::Plonge => {
                    self.audio.plonge();
                    self.vibrer(30);
                }
                Evenement::Rate => self.audio.plouf(),
                Evenement::Filet => self.audio.filet(),
                Evenement::Parler(v) => self.aborder(v),
                Evenement::Boutique => self.accueillir(),
                Evenement::Courrier => {
                    if self.monde.partie.courrier.is_empty() {
                        self.audio.non();
                        self.ui.annoncer(nommee("Lettre").as_ref(), "Pas de courrier", "Les lettres viennent avec l’amitié.", 2.6);
                    } else {
                        self.audio.page();
                        self.ouvrir(Ecran::Lettre);
                    }
                }
                Evenement::Bouteille => {
                    self.audio.page();
                    let n = hache(self.monde.instant.jour as u64, 31) as usize % BOUTEILLES.len();
                    self.mot = BOUTEILLES[n].into();
                    self.ouvrir(Ecran::Bouteille);
                }
                Evenement::Phare => {
                    self.audio.page();
                    self.ouvrir(Ecran::Phare);
                }
                Evenement::Entre(_) => {
                    self.audio.porte(true);
                    self.ecouter_alentours();
                }
                Evenement::Sorti => {
                    self.audio.porte(false);
                    self.ecouter_alentours();
                    self.sauver();
                }
                Evenement::Assis => self.audio.assis(),
                Evenement::Dort => {
                    self.audio.assis();
                    self.appris(DORMIR);
                    self.sauver();
                    self.ui.annoncer(None, "Une petite sieste…", "Tout est bien rangé, tu peux fermer l’île.", 3.5);
                }
                Evenement::Croque(_) => self.audio.croque(),
                Evenement::Arrose => self.audio.arrose(),
                Evenement::Plante => {
                    self.appris(PLANTER);
                    self.audio.plante();
                }
                Evenement::Lampe(o) => self.audio.lampe(o),
                Evenement::Musique => self.audio.disque(),
                Evenement::Toc => self.audio.toc(),
                Evenement::Salue => self.audio.voix(76, 'a'),
                Evenement::Coeur(v) => self.coeur = Some(v),
                Evenement::Boum => {}
            }
        }
        if self.boutons != self.monde.partie.boutons {
            let monte = self.monde.partie.boutons > self.boutons;
            self.boutons = self.monde.partie.boutons;
            self.ui.boutons(self.boutons, monte);
        }
        self.ui.corps("decorable", self.monde.lieu == Lieu::Dehors || self.monde.lieu == Lieu::Chez(0));
    }

    fn vibrer(&self, ms: u32) {
        // Un petit frisson, sur les téléphones qui savent le faire.
        let n = self.fenetre.navigator();
        if let Ok(f) = js_sys::Reflect::get(&n, &"vibrate".into()) {
            if let Some(f) = f.dyn_ref::<js_sys::Function>().filter(|_| self.audio.sons) {
                let _ = f.call1(&n, &(ms as f64).into());
            }
        }
    }

    // ---------- Conseils ----------

    fn appris(&mut self, bit: u32) {
        if self.monde.partie.conseils & bit == 0 {
            self.monde.partie.conseils |= bit;
            if self.ui.conseil_ouvert() {
                self.ui.taire_conseil();
            }
        }
    }

    /// Un mot d'aide, une seule fois, quand il peut servir.
    fn conseiller(&mut self, dt: f32) {
        if self.dialogue.is_some() || self.ecran != Ecran::Rien || self.atelier || self.ui.conseil_ouvert() {
            return;
        }
        self.repit -= dt;
        if self.repit > 0.0 {
            return;
        }
        let m = &self.monde;
        let j = (m.joueur.x, m.joueur.y);
        let dehors = m.lieu == Lieu::Dehors;
        let pres_eau = || (0..8).any(|k| {
            let (s, c) = (k as f32 * 0.785).sin_cos();
            m.ile.est_eau((j.0 + c * 44.0) as i32, (j.1 + s * 44.0) as i32)
        });
        let liste = [
            (MARCHER, dehors, "Touche l’île pour marcher, ou fais glisser ton doigt."),
            (SECOUER, dehors && m.ile.arbres.iter().any(|a| (a.x as f32 - j.0).hypot(a.y as f32 - j.1) < 60.0), "Un arbre se secoue d’un petit toucher. Les fruits reviennent toujours."),
            (PAPOTER, dehors && m.voisins.gens.iter().any(|g| g.lieu == Lieu::Dehors && (g.x - j.0).hypot(g.y - j.1) < 90.0), "Touche un habitant pour papoter avec lui."),
            (PECHER, dehors && pres_eau(), "Touche l’eau pour pêcher. Quand le flotteur plonge, touche encore. Rien ne presse."),
            (DECORER, m.lieu == Lieu::Chez(0), "Chez toi ! Le petit pot, en bas, sert à placer tes meubles."),
            (PLANTER, dehors && m.partie.sac.keys().any(|o| matches!(o, Objet::Graine(_))), "Il y a des graines dans ton sac : plante-les où tu veux."),
            (VENDRE, dehors && tresor(&m.partie) > 90, "Ficelle échange tes trouvailles contre des boutons, à la roulotte."),
        ];
        let conseils = m.partie.conseils;
        if let Some((bit, _, texte)) = liste.into_iter().find(|(b, quand, _)| *quand && conseils & b == 0) {
            self.monde.partie.conseils |= bit;
            self.ui.conseiller(texte, 7.5);
            self.repit = 9.0;
        } else {
            self.repit = 1.0;
        }
    }

    // ---------- Doigts et clavier ----------

    pub fn poser_doigt(&mut self, id: i32, x: f32, y: f32) {
        if self.doigt.is_some() || self.etape != Etape::Jeu {
            return;
        }
        self.audio.reveiller();
        let mut prise = None;
        if self.atelier {
            let q = self.au_monde(x, y);
            self.choix = self.monde.saisir(q.0, q.1).map(|rang| {
                let p = self.monde.places()[rang];
                let case = (p.x, if MEUBLES[p.meuble as usize].genre == Genre::Mur { -1 } else { p.y });
                prise = Some((q.0 - (case.0 * CASE) as f32, q.1 - (case.1 * CASE) as f32));
                Choix { rang, case, ok: true }
            });
            self.ui.atelier(self.choix.is_some());
            if prise.is_some() {
                self.audio.clic();
            }
        }
        self.doigt = Some(Doigt { id, depart: (x, y), ici: (x, y), glisse: false, prise });
    }

    pub fn bouger_doigt(&mut self, id: i32, x: f32, y: f32) {
        let (p, c) = (self.p, (self.cadre.cx as f32, self.cadre.cy as f32));
        let Some(d) = self.doigt.as_mut().filter(|d| d.id == id) else { return };
        let pas = (x - d.ici.0, y - d.ici.1);
        d.ici = (x, y);
        if (x - d.depart.0).hypot(y - d.depart.1) > SEUIL_GLISSE {
            d.glisse = true;
        }
        if !self.atelier || !d.glisse {
            return;
        }
        match (d.prise, &mut self.choix) {
            (Some(prise), Some(k)) => {
                let Some(place) = self.monde.places().get(k.rang).copied() else { return };
                let case = (((x / p + c.0 - prise.0) / CASE as f32).round() as i32, ((y / p + c.1 - prise.1) / CASE as f32).round() as i32);
                let mur = MEUBLES[place.meuble as usize].genre == Genre::Mur;
                k.case = (case.0, if mur { -1 } else { case.1 });
                k.ok = self.monde.accueille(&crate::partie::Place { x: k.case.0, y: k.case.1, ..place }, Some(k.rang));
            }
            _ => {
                // Dans le vide, on déplace la vue.
                self.scene.vise.0 = (self.scene.vise.0 - pas.0 / p).clamp(-150.0, 150.0);
                self.scene.vise.1 = (self.scene.vise.1 - pas.1 / p).clamp(-180.0, 180.0);
            }
        }
    }

    pub fn lever_doigt(&mut self, id: i32, annule: bool) {
        if !self.doigt.as_ref().is_some_and(|d| d.id == id) {
            return;
        }
        let Some(d) = self.doigt.take() else { return };
        self.monde.pousser(0.0, 0.0);
        if self.atelier {
            if let Some(k) = self.choix.filter(|_| d.glisse && d.prise.is_some()) {
                let ok = !annule && self.monde.deplacer(k.rang, k.case.0, k.case.1);
                if ok { self.audio.tombe() } else { self.audio.non() }
                self.reprendre_choix(k.rang);
            }
            return;
        }
        if self.libre() && !annule && !d.glisse {
            self.appris(MARCHER);
            let q = self.au_monde(d.ici.0, d.ici.1);
            self.monde.toucher(q.0, q.1);
        }
    }

    /// Le meuble choisi, à sa vraie place.
    fn reprendre_choix(&mut self, rang: usize) {
        self.choix = self.monde.places().get(rang).map(|p| Choix { rang, case: (p.x, p.y), ok: true });
        self.ui.atelier(self.choix.is_some());
    }

    /// Le joueur peut bouger : rien n'est ouvert.
    fn libre(&self) -> bool {
        self.etape == Etape::Jeu && self.dialogue.is_none() && self.ecran == Ecran::Rien && !self.atelier
    }

    /// Direction donnée par le doigt qui glisse, ou par le clavier.
    fn conduire(&mut self) {
        if !self.libre() {
            return;
        }
        let mut v = (0.0f32, 0.0f32);
        if let Some(d) = self.doigt.as_mut().filter(|d| d.glisse) {
            let (dx, dy) = (d.ici.0 - d.depart.0, d.ici.1 - d.depart.1);
            let l = dx.hypot(dy);
            // Le point de départ suit le doigt, comme une laisse : on change de cap sans relever.
            if l > 56.0 {
                d.depart = (d.ici.0 - dx / l * 56.0, d.ici.1 - dy / l * 56.0);
            }
            if l > 8.0 {
                let k = (l / 34.0).min(1.0);
                v = (dx / l * k, dy / l * k);
            }
            self.monde.pousser(v.0, v.1);
            self.appris(MARCHER);
            return;
        }
        for t in &self.touches {
            match t.as_str() {
                "arrowleft" | "q" | "a" => v.0 -= 1.0,
                "arrowright" | "d" => v.0 += 1.0,
                "arrowup" | "z" | "w" => v.1 -= 1.0,
                "arrowdown" | "s" => v.1 += 1.0,
                _ => {}
            }
        }
        if !self.touches.is_empty() {
            let l = v.0.hypot(v.1).max(1.0);
            self.monde.pousser(v.0 / l, v.1 / l);
            self.appris(MARCHER);
        }
    }

    /// Une touche est enfoncée. Vrai si le jeu s'en sert.
    pub fn touche(&mut self, cle: &str) -> bool {
        if self.ui.ecrit() {
            if cle == "Enter" && self.ecran == Ecran::Creation {
                self.agir(Acte::Commencer);
                return true;
            }
            return false;
        }
        let cle = cle.to_lowercase();
        if matches!(cle.as_str(), "arrowleft" | "arrowright" | "arrowup" | "arrowdown" | "q" | "a" | "d" | "z" | "w" | "s") {
            if !self.libre() {
                return false;
            }
            if !self.touches.contains(&cle) {
                self.touches.push(cle);
            }
            return true;
        }
        match cle.as_str() {
            " " | "enter" | "e" if self.dialogue.is_some() => {
                if cle == "enter" && self.dialogue.as_ref().is_some_and(|d| d.choix) {
                    // Entrée appuie sur la réponse choisie au clavier.
                    return false;
                }
                self.suite();
            }
            " " | "e" if self.libre() => self.monde.agir(),
            "enter" if self.libre() && self.touches.is_empty() => self.monde.agir(),
            "escape" => {
                if self.ecran != Ecran::Rien {
                    self.fermer();
                } else if self.atelier {
                    self.finir_atelier();
                } else {
                    self.suite();
                }
            }
            "i" if self.libre() => self.ouvrir(Ecran::Sac(0)),
            "c" if self.libre() => self.ouvrir(Ecran::Carnet(0)),
            _ => return false,
        }
        true
    }

    pub fn lacher(&mut self, cle: &str) {
        let cle = cle.to_lowercase();
        let avant = self.touches.len();
        self.touches.retain(|t| *t != cle);
        if avant > 0 && self.touches.is_empty() {
            self.monde.pousser(0.0, 0.0);
        }
    }

    pub fn tout_lacher(&mut self) {
        self.touches.clear();
        self.doigt = None;
        self.monde.pousser(0.0, 0.0);
    }

    /// Un bouton de la page a été touché.
    pub fn commander(&mut self, cmd: &str, n: usize) {
        self.audio.reveiller();
        match cmd {
            "entrer" => self.entrer(),
            _ if self.etape != Etape::Jeu => {}
            "suite" => self.suite(),
            "repondre" => self.repondre(n),
            "sac" if self.libre() => self.ouvrir(Ecran::Sac(0)),
            "carnet" if self.libre() => self.ouvrir(Ecran::Carnet(0)),
            "reglages" if self.dialogue.is_none() => {
                if self.ecran == Ecran::Rien {
                    self.finir_atelier();
                    self.ouvrir(Ecran::Reglages(false));
                } else if self.ecran != Ecran::Creation {
                    self.fermer();
                }
            }
            "decorer" if self.libre() => self.commencer_atelier(),
            "fini" => {
                self.audio.clic();
                self.finir_atelier();
            }
            "meubles" if self.atelier => self.ouvrir(Ecran::Meubles),
            "tourner" => {
                if let Some(k) = self.choix {
                    self.audio.clic();
                    self.monde.retourner(k.rang);
                }
            }
            "ranger" => {
                if let Some(k) = self.choix.take() {
                    self.audio.ramasse();
                    self.monde.ranger(k.rang);
                    self.ui.atelier(false);
                    self.sauver();
                }
            }
            "fermer" => {
                self.audio.clic();
                self.fermer();
            }
            "onglet" => {
                self.audio.clic();
                self.choisi = None;
                self.mot.clear();
                self.ecran = match self.ecran {
                    Ecran::Sac(_) => Ecran::Sac(n),
                    Ecran::Carnet(_) => Ecran::Carnet(n),
                    Ecran::Boutique(_) => Ecran::Boutique(n),
                    e => e,
                };
                self.montrer();
            }
            // Sortir un meuble du sac : il se pose tout de suite.
            "case" if self.ecran == Ecran::Meubles => {
                if let Some(Objet::Meuble(m)) = self.liste.get(n).copied().flatten() {
                    self.agir(Acte::Placer(m));
                }
            }
            "case" => {
                self.audio.clic();
                self.choisi = if self.choisi == Some(n) && !matches!(self.ecran, Ecran::Carnet(_)) { None } else { Some(n) };
                self.montrer();
            }
            "moins" => self.regler(n, false),
            "plus" => self.regler(n, true),
            "action" => {
                if let Some(a) = self.actes.get(n).copied() {
                    self.agir(a);
                }
            }
            _ => {}
        }
    }

    fn entrer(&mut self) {
        if self.etape != Etape::Accueil {
            return;
        }
        self.audio.activer();
        self.audio.porte(true);
        self.etape = Etape::Jeu;
        self.ui.corps("accueil", false);
        if self.neuve() {
            self.ui.corps("creation", true);
            self.ouvrir(Ecran::Creation);
        } else if !self.monde.partie.courrier.is_empty() {
            self.ui.annoncer(nommee("Lettre").as_ref(), "Tu as du courrier", "La boîte rose, près de chez toi.", 3.5);
        }
    }

    // ---------- Dialogues ----------

    fn dire(&mut self, qui: Qui, lignes: Vec<String>, suite: Vec<(&'static str, Reponse)>) {
        self.tout_lacher();
        self.ui.taire_ruban();
        self.dialogue = Some(Dialogue { qui, lignes: lignes.into(), suite, texte: Vec::new(), dits: 0.0, choix: false });
        self.ui.reponses(&[]);
        self.ligne_suivante();
    }

    fn ligne_suivante(&mut self) {
        let Some(d) = &mut self.dialogue else { return };
        let Some(l) = d.lignes.pop_front() else { return };
        d.texte = l.chars().collect();
        d.dits = 0.0;
        d.choix = false;
        let (nom, teinte) = match d.qui {
            Qui::Voisin(v) => (VOISINS[v].nom, VOISINS[v].teinte),
            Qui::Ficelle => (FICELLE.0, FICELLE.1),
        };
        self.ui.corps("suite", false);
        self.ui.dire(nom, teinte, &l, 0);
    }

    /// Les lettres arrivent une à une, avec leur petite voix.
    fn parler(&mut self, dt: f32) {
        let Some(d) = &mut self.dialogue else { return };
        let total = d.texte.len();
        let avant = d.dits as usize;
        if avant < total {
            // On respire aux virgules et aux points.
            let lent = match d.texte.get(avant.saturating_sub(1)) {
                Some('.' | '!' | '?' | '…') if avant + 1 < total => 0.16,
                Some(',' | ':') => 0.4,
                _ => 1.0,
            };
            d.dits += dt * DEBIT * lent;
            let n = (d.dits as usize).min(total);
            if n > avant {
                let c = d.texte[n - 1];
                if n % 2 == 0 && c.is_alphabetic() {
                    let base = match d.qui {
                        Qui::Voisin(v) => VOISINS[v].voix,
                        Qui::Ficelle => FICELLE.2,
                    };
                    self.audio.voix(base, c);
                }
                self.ui.devoiler(n);
            }
        }
        if (d.dits as usize) >= total && !d.choix {
            if d.lignes.is_empty() && !d.suite.is_empty() {
                d.choix = true;
                let mots: Vec<&str> = d.suite.iter().map(|s| s.0).collect();
                self.ui.reponses(&mots);
            } else {
                self.ui.corps("suite", true);
            }
        }
    }

    /// Toucher la bulle : finir la phrase, ou passer à la suivante.
    fn suite(&mut self) {
        let Some(d) = &mut self.dialogue else { return };
        if (d.dits as usize) < d.texte.len() {
            d.dits = d.texte.len() as f32;
            self.ui.devoiler(d.texte.len());
        } else if !d.lignes.is_empty() {
            self.audio.clic();
            self.ligne_suivante();
        } else if d.suite.is_empty() {
            self.audio.clic();
            self.se_quitter();
        }
    }

    fn se_quitter(&mut self) {
        self.dialogue = None;
        self.ui.corps("suite", false);
        self.ui.se_taire();
        self.monde.voisins.finir();
        if let Some(v) = self.coeur.take() {
            self.audio.coeur();
            self.monde.voisins.rejouir(v);
            let (x, y) = (self.monde.voisins.gens[v].x, self.monde.voisins.gens[v].y);
            for k in 0..7 {
                let a = k as f32 * 0.9;
                self.monde.semer(Grain::Coeur, x + a.cos() * 12.0, y - 26.0 + a.sin() * 8.0, a.cos() * 5.0, -13.0, 1.5);
            }
            self.ui.annoncer(nommee("Coeur").as_ref(), &format!("Un cœur de plus avec {} !", VOISINS[v].nom), "Une lettre t’attend dans ta boîte.", 4.0);
        }
        self.sauver();
    }

    fn aborder(&mut self, v: usize) {
        self.appris(PAPOTER);
        let m = &mut self.monde;
        let q = m.instant;
        let nom = m.partie.nom.clone();
        if m.voisins.gens[v].dort {
            let l = DORMEUR[self.hasard.entier(3)].to_string();
            return self.dire(Qui::Voisin(v), vec![l], vec![]);
        }
        let rencontre = m.partie.amities[v].bavarde == 0;
        let phrase = if rencontre {
            RENCONTRES[v]
        } else if q.reveillon() && self.hasard.chance(0.7) {
            reveillon(v, q.date)
        } else {
            bonjour(v, &q, &mut self.hasard)
        };
        if m.partie.amities[v].bavarde != q.jour {
            m.partie.amities[v].bavarde = q.jour;
            rapprocher(m, v, if rencontre { 2 } else { 1 });
        }
        let suite = self.sujets(v);
        self.dire(Qui::Voisin(v), vec![remplir(phrase, &nom, None)], suite);
    }

    /// De quoi peut-on parler ?
    fn sujets(&self, v: usize) -> Vec<(&'static str, Reponse)> {
        let p = &self.monde.partie;
        let mut s = Vec::new();
        if p.amities[v].demande.is_some_and(|o| p.combien(o) > 0) {
            s.push(("J’ai ce qu’il te faut !", Reponse::Donner));
        }
        s.push(("Papoter", Reponse::Bavarder));
        if p.amities[v].offert != self.monde.instant.jour && p.sac.keys().any(|o| o.trouvaille()) {
            s.push(("Un petit cadeau", Reponse::Offrir));
        }
        s.push(("À bientôt !", Reponse::Partir));
        s
    }

    fn repondre(&mut self, n: usize) {
        let Some((qui, r)) = self.dialogue.as_ref().filter(|d| d.choix).and_then(|d| d.suite.get(n).map(|s| (d.qui, s.1))) else { return };
        self.audio.clic();
        let nom = self.monde.partie.nom.clone();
        match (qui, r) {
            (_, Reponse::Partir) => self.se_quitter(),
            (_, Reponse::Boutique(o)) => {
                self.se_quitter();
                self.mot.clear();
                self.ouvrir(Ecran::Boutique(o));
            }
            (Qui::Voisin(v), Reponse::Bavarder) => {
                let q = self.monde.instant;
                let a = &mut self.monde.partie.amities[v];
                // Un service à demander, de temps en temps ; il reste valable tant qu'on n'a pas trouvé.
                let envie = a.demande.is_none() && a.demande_jour != q.jour && a.points >= 3 && self.hasard.chance(0.45);
                let rappel = a.demande.is_some() && self.hasard.chance(0.3);
                if envie {
                    a.demande = Some(souhait(&q, &mut self.hasard));
                    a.demande_jour = q.jour;
                }
                let phrase = if envie || rappel {
                    remplir(VOISINS[v].demande, &nom, a.demande)
                } else {
                    let coeurs = a.coeurs();
                    remplir(bavardage(v, &q, self.monde.meteo, coeurs, &mut self.derniers[v], &mut self.hasard), &nom, None)
                };
                let suite = self.sujets(v);
                self.dire(qui, vec![phrase], suite);
            }
            (Qui::Voisin(v), Reponse::Offrir) => {
                self.dialogue = None;
                self.ui.se_taire();
                self.ouvrir(Ecran::Offrir(v));
            }
            (Qui::Voisin(v), Reponse::Donner) => {
                let Some(o) = self.monde.partie.amities[v].demande.take() else { return };
                if !self.monde.partie.retirer(o) {
                    return;
                }
                let gain = o.vente() * 3 + 40;
                self.monde.partie.boutons += gain;
                rapprocher(&mut self.monde, v, 3);
                self.monde.voisins.rejouir(v);
                self.audio.boutons();
                self.ui.annoncer(nommee("Bouton").as_ref(), &format!("{gain} boutons"), &format!("de la part de {}", VOISINS[v].nom), 2.6);
                self.dire(qui, vec![remplir(VOISINS[v].merci, &nom, Some(o))], vec![]);
            }
            _ => self.se_quitter(),
        }
    }

    fn offrir(&mut self, v: usize, o: Objet) {
        if !self.monde.partie.retirer(o) {
            return;
        }
        self.monde.partie.amities[v].offert = self.monde.instant.jour;
        let adore = (VOISINS[v].aime)(o);
        rapprocher(&mut self.monde, v, if adore { 3 } else { 2 });
        self.monde.voisins.rejouir(v);
        self.audio.prise(false);
        let nom = self.monde.partie.nom.clone();
        let mut lignes = vec![remplir(if adore { VOISINS[v].adore } else { MERCIS[self.hasard.entier(4)] }, &nom, Some(o))];
        if self.hasard.chance(0.45) {
            let retour = if self.hasard.chance(0.5) { Objet::Graine(self.hasard.entier(FLEURS.len()) as u8) } else { Objet::Fruit(self.hasard.entier(4) as u8) };
            self.monde.partie.ajouter(retour, 1);
            lignes.push(format!("Attends, j’ai quelque chose pour toi aussi : {}. Voilà, on est quittes de sourires.", retour.article().to_lowercase()));
        }
        self.dire(Qui::Voisin(v), lignes, vec![]);
    }

    fn accueillir(&mut self) {
        let nom = self.monde.partie.nom.clone();
        let l = remplir(FICELLE_ACCUEIL[self.hasard.entier(FICELLE_ACCUEIL.len())], &nom, None);
        self.dire(Qui::Ficelle, vec![l], vec![("Regarder l’étal", Reponse::Boutique(0)), ("Vendre", Reponse::Boutique(1)), ("Ma maison", Reponse::Boutique(2)), ("À bientôt !", Reponse::Partir)]);
    }

    // ---------- Décorer ----------

    fn commencer_atelier(&mut self) {
        self.audio.clic();
        self.appris(DECORER);
        self.tout_lacher();
        self.monde.se_lever();
        self.atelier = true;
        self.monde.decore = true;
        self.choix = None;
        self.scene.vise = (0.0, 0.0);
        self.ui.atelier(false);
        self.ui.corps("atelier", true);
        self.ui.conseiller("Fais glisser un meuble pour le déplacer.", 4.0);
    }

    fn finir_atelier(&mut self) {
        if self.atelier {
            (self.atelier, self.monde.decore, self.choix) = (false, false, None);
            self.scene.vise = (0.0, 0.0);
            self.ui.corps("atelier", false);
            self.sauver();
        }
    }

    // ---------- La page ----------

    fn ouvrir(&mut self, e: Ecran) {
        self.tout_lacher();
        self.audio.page();
        self.ui.taire_ruban();
        self.ecran = e;
        self.choisi = None;
        if matches!(e, Ecran::Carnet(_)) {
            self.ui.neuf("b-carnet", false);
        }
        if e == Ecran::Creation {
            self.ui.regler_nom("");
        }
        self.montrer();
    }

    fn fermer(&mut self) {
        if matches!(self.ecran, Ecran::Creation | Ecran::Rien) {
            return;
        }
        let e = self.ecran;
        self.ecran = Ecran::Rien;
        self.mot.clear();
        self.ui.fermer();
        if matches!(e, Ecran::Offrir(_)) {
            self.monde.voisins.finir();
        }
        if !matches!(e, Ecran::Reglages(_)) {
            self.sauver();
        }
    }

    fn portrait(&self) -> Image {
        let p = &self.monde.partie;
        dessiner(&Corps::Humain(p.corps), &p.habits(), Pose { yeux: Yeux::Ouverts, ..Pose::DEBOUT })
    }

    fn cases(&self, objets: &[Option<Objet>], note: impl Fn(Objet) -> String) -> Vec<Case> {
        objets
            .iter()
            .enumerate()
            .map(|(n, o)| Case {
                image: o.map(|o| o.icone()).unwrap_or_default(),
                nom: o.map(|o| o.nom()).unwrap_or_default(),
                note: o.map(&note).unwrap_or_default(),
                choisi: self.choisi == Some(n),
                neuf: false,
            })
            .collect()
    }

    fn objet_choisi(&self) -> Option<Objet> {
        self.choisi.and_then(|n| self.liste.get(n).copied().flatten())
    }

    fn montrer(&mut self) {
        let mut actes: Vec<(Acte, Action)> = Vec::new();
        let p = &self.monde.partie;
        let mut page = match self.ecran {
            Ecran::Rien => return,
            Ecran::Creation => {
                actes.push((Acte::Commencer, Action::premiere("C’est parti !")));
                Page { classe: "nommer", titre: "Qui es-tu ?".into(), portrait: Some(self.portrait()), lignes: self.apparence(false), fermee: true, ..Page::default() }
            }
            Ecran::Sac(2) => Page { titre: "Moi".into(), portrait: Some(self.portrait()), lignes: self.apparence(true), ..Page::default() },
            Ecran::Sac(onglet) => {
                let decor = |o: &Objet| matches!(o, Objet::Meuble(_) | Objet::Papier(_) | Objet::Parquet(_));
                self.liste = p.sac.keys().copied().filter(|o| decor(o) == (onglet == 1)).map(Some).collect();
                let detail = self.objet_choisi().map(|o| {
                    match o {
                        Objet::Fruit(_) => actes.push((Acte::Croquer(o), Action::premiere("Croquer"))),
                        Objet::Graine(_) | Objet::Fleur(_) => actes.push((Acte::Planter(o), Action::premiere("Planter ici").si(self.monde.lieu == Lieu::Dehors))),
                        Objet::Meuble(n) => {
                            let mur = MEUBLES[n as usize].genre == Genre::Mur;
                            let ici = self.monde.lieu == Lieu::Chez(0) || (self.monde.lieu == Lieu::Dehors && !mur);
                            actes.push((Acte::Placer(n), Action::premiere("Placer ici").si(ici)));
                        }
                        Objet::Papier(_) | Objet::Parquet(_) => actes.push((Acte::Tapisser(o), Action::premiere("Poser").si(self.monde.lieu == Lieu::Chez(0)))),
                        _ => {}
                    }
                    Detail { image: Some(o.icone()), nom: o.nom(), texte: maj(description(o)), coeurs: None }
                });
                let texte = if self.liste.is_empty() {
                    if onglet == 0 { "Ton sac est tout léger. L’île est pleine de choses à ramasser." } else { "Pas de meuble en réserve. Ficelle en sort de nouveaux chaque matin." }
                } else {
                    ""
                };
                Page { titre: "Sac".into(), grille: self.cases(&self.liste, |o| compte(p.combien(o))), detail, texte: texte.into(), ..Page::default() }
            }
            Ecran::Meubles => {
                let dehors = self.monde.lieu == Lieu::Dehors;
                self.liste = p.sac.keys().copied().filter(|o| matches!(o, Objet::Meuble(n) if !dehors || MEUBLES[*n as usize].genre != Genre::Mur)).map(Some).collect();
                let texte = if self.liste.is_empty() { "Pas de meuble en réserve. Ficelle en sort de nouveaux chaque matin." } else { "Lequel sort du sac ?" };
                Page { classe: "simple", titre: "Meubles".into(), grille: self.cases(&self.liste, |o| compte(p.combien(o))), texte: texte.into(), ..Page::default() }
            }
            Ecran::Offrir(v) => {
                self.liste = p.sac.keys().copied().filter(|o| o.trouvaille()).map(Some).collect();
                let detail = self.objet_choisi().map(|o| {
                    actes.push((Acte::Offrir(o), Action::premiere("Offrir")));
                    Detail { image: Some(o.icone()), nom: o.nom(), texte: maj(description(o)), coeurs: None }
                });
                Page { titre: format!("Pour {}", VOISINS[v].nom), grille: self.cases(&self.liste, |o| compte(p.combien(o))), detail, texte: if self.choisi.is_none() { "Qu’est-ce qui lui ferait plaisir ?".into() } else { String::new() }, ..Page::default() }
            }
            Ecran::Carnet(3) => {
                let n = self.choisi.unwrap_or(0).min(NB_VOISINS - 1);
                self.choisi = Some(n);
                let grille = (0..NB_VOISINS)
                    .map(|v| {
                        let connu = p.amities[v].bavarde != 0;
                        let i = vignette(&dessiner(&Corps::Bete(VOISINS[v].bete), &VOISINS[v].tenue, Pose::DEBOUT));
                        Case { image: if connu { i } else { i.silhouette() }, nom: if connu { VOISINS[v].nom.into() } else { "?".into() }, note: String::new(), choisi: v == n, neuf: false }
                    })
                    .collect();
                let (v, a) = (&VOISINS[n], &p.amities[n]);
                let connu = a.bavarde != 0;
                let image = dessiner(&Corps::Bete(v.bete), &v.tenue, Pose::DEBOUT).rogner().0;
                let texte = if let (true, Some(o)) = (connu, a.demande) {
                    format!("Aimerait bien {}.", o.article())
                } else if connu {
                    if a.coeurs() >= 1 { format!("{}. {}", v.gouts, v.mot) } else { v.mot.into() }
                } else {
                    "Vous ne vous êtes pas encore parlé.".into()
                };
                let detail = Detail { image: Some(if connu { image } else { image.silhouette() }), nom: if connu { format!("{}, {}", v.nom, v.espece) } else { "Quelqu’un…".into() }, texte, coeurs: connu.then(|| a.coeurs()) };
                Page { titre: "Carnet".into(), grille, detail: Some(detail), ..Page::default() }
            }
            Ecran::Carnet(onglet) => {
                let u = |n: usize| 0..n as u8;
                let tous: Vec<Objet> = match onglet {
                    0 => u(POISSONS.len()).map(Objet::Poisson).collect(),
                    1 => u(INSECTES.len()).map(Objet::Insecte).collect(),
                    _ => u(COQUILLAGES.len()).map(Objet::Coquillage).chain(u(FRUITS.len()).map(Objet::Fruit)).chain(u(FLEURS.len()).map(Objet::Fleur)).collect(),
                };
                let n = self.choisi.unwrap_or(0).min(tous.len() - 1);
                self.choisi = Some(n);
                let trouves = tous.iter().filter(|o| p.carnet.contains_key(o)).count();
                let grille = tous
                    .iter()
                    .enumerate()
                    .map(|(k, o)| {
                        let vu = p.carnet.contains_key(o);
                        Case { image: if vu { o.icone() } else { o.icone().silhouette() }, nom: if vu { o.nom() } else { "Pas encore trouvé".into() }, note: String::new(), choisi: k == n, neuf: false }
                    })
                    .collect();
                let o = tous[n];
                let detail = match p.carnet.get(&o) {
                    Some(k) => Detail { image: Some(o.icone()), nom: o.nom(), texte: format!("{} {k} en tout.", maj(description(o))), coeurs: None },
                    None => Detail { image: Some(o.icone().silhouette()), nom: "Pas encore trouvé".into(), texte: indice(o), coeurs: None },
                };
                Page { titre: format!("Carnet · {trouves}/{}", tous.len()), grille, detail: Some(detail), ..Page::default() }
            }
            Ecran::Boutique(2) => {
                let saison = self.monde.instant.saison;
                let grille = (0..TOITS.len())
                    .map(|t| Case { image: vignette(&batir(Maison::Chaumiere, saison, t as u8).image), nom: format!("Toit {}", t + 1), note: String::new(), choisi: self.choisi == Some(t), neuf: p.toit as usize == t })
                    .collect();
                if let Some(t) = self.choisi.filter(|t| *t != p.toit as usize) {
                    actes.push((Acte::Peindre(t as u8), Action::new("Repeindre").prix(PRIX_TOIT, p.boutons >= PRIX_TOIT)));
                }
                let texte = match MAISON.get(p.maison as usize + 1) {
                    Some((_, _, prix)) => {
                        actes.push((Acte::Agrandir, Action::premiere("Agrandir").prix(*prix, p.boutons >= *prix)));
                        "Une pièce plus grande, ou un toit d’une autre couleur ?"
                    }
                    None => "Ta maison est grande comme un cœur. On change la couleur du toit ?",
                };
                Page { titre: FICELLE.0.into(), grille, texte: if self.mot.is_empty() { texte.into() } else { self.mot.clone() }, ..Page::default() }
            }
            Ecran::Boutique(1) => {
                self.liste = a_vendre(p).into_iter().map(Some).collect();
                let detail = self.objet_choisi().map(|o| {
                    let n = p.combien(o);
                    actes.push((Acte::Vendre(o, 1), Action::premiere(if n > 1 { "Un seul" } else { "Vendre" }).prix(o.vente(), true)));
                    if n > 1 {
                        actes.push((Acte::Vendre(o, n), Action::new(&format!("Les {n}")).prix(o.vente() * n as u32, true)));
                    }
                    Detail { image: Some(o.icone()), nom: o.nom(), texte: maj(description(o)), coeurs: None }
                });
                let t = tresor(p);
                if detail.is_none() && t > 0 {
                    actes.push((Acte::ToutVendre, Action::new("Tout vendre").prix(t, true)));
                }
                let texte = if !self.mot.is_empty() { self.mot.clone() } else if self.liste.is_empty() { "Rien à vendre pour l’instant. Mais tu peux rester, il fait bon ici.".into() } else { "Qu’est-ce que tu me montres ?".into() };
                Page { titre: FICELLE.0.into(), grille: self.cases(&self.liste, |o| compte(p.combien(o))), detail, texte, ..Page::default() }
            }
            Ecran::Boutique(_) => {
                self.liste = etal(&self.monde.instant).into_iter().map(Some).collect();
                let detail = self.objet_choisi().map(|o| {
                    let deja = p.porte(o);
                    actes.push((Acte::Acheter(o), if deja { Action::new("Déjà dans ton armoire").si(false) } else { Action::premiere("Acheter").prix(o.prix(), p.boutons >= o.prix()) }));
                    Detail { image: Some(o.icone()), nom: o.nom(), texte: maj(description(o)), coeurs: None }
                });
                let mut grille = self.cases(&self.liste, |o| if p.porte(o) { String::new() } else { nombre(o.prix()) });
                for (c, o) in grille.iter_mut().zip(&self.liste) {
                    c.neuf = o.is_some_and(|o| p.porte(o));
                }
                Page { titre: FICELLE.0.into(), grille, detail, texte: if self.mot.is_empty() { "Mon étal du jour. Demain, tout change !".into() } else { self.mot.clone() }, ..Page::default() }
            }
            Ecran::Lettre => {
                let Some(l) = p.courrier.first().copied() else { return self.fermer() };
                let v = &VOISINS[l.de as usize % NB_VOISINS];
                let detail = l.cadeau.map(|o| Detail { image: Some(o.icone()), nom: maj(&o.nom()), texte: "Dans l’enveloppe, il y avait ça pour toi.".into(), coeurs: None });
                actes.push((Acte::Prendre, Action::premiere(if l.cadeau.is_some() { "Merci !" } else { "Ranger la lettre" })));
                Page { classe: "lettre", titre: format!("Pour {}", p.nom), texte: remplir(v.lettres[l.texte as usize % 5], &p.nom, None), signe: v.nom.into(), detail, ..Page::default() }
            }
            Ecran::Bouteille => {
                actes.push((Acte::Fermer, Action::premiere("Garder pour moi")));
                Page { classe: "lettre", titre: "Dans la bouteille".into(), texte: self.mot.clone(), signe: "Quelqu’un, quelque part".into(), ..Page::default() }
            }
            Ecran::Phare => {
                actes.push((Acte::Fermer, Action::premiere("Redescendre")));
                Page { classe: "carte", titre: "Du haut du phare".into(), portrait: Some(self.panorama()), texte: self.previsions(), ..Page::default() }
            }
            Ecran::Reglages(certain) => {
                let oui = |b: bool| Valeur::Mot(if b { "Oui" } else { "Non" }.into());
                let texte = if certain {
                    actes.push((Acte::Garder, Action::premiere("Non, je garde tout")));
                    actes.push((Acte::Effacer, Action::new("Oui")));
                    "Tout effacer et recommencer une nouvelle île, vraiment ?"
                } else {
                    actes.push((Acte::Recommencer, Action::new("Recommencer à zéro")));
                    "L’île suit ta montre et tes saisons. Tu peux aussi choisir un autre ciel."
                };
                Page {
                    titre: "Réglages".into(),
                    lignes: vec![
                        ("Musique", oui(self.audio.musique)),
                        ("Sons", oui(self.audio.sons)),
                        ("Saison", Valeur::Mot(self.saison.map_or("Vraie", |s| s.nom()).into())),
                        ("Ciel", Valeur::Mot(CIELS[self.ciel].0.into())),
                    ],
                    texte: texte.into(),
                    ..Page::default()
                }
            }
        };
        let (onglets, onglet): (&[&str], usize) = match self.ecran {
            Ecran::Sac(n) => (&["Trouvailles", "Maison", "Moi"], n),
            Ecran::Carnet(n) => (&["Poissons", "Bêtes", "Trésors", "Amis"], n),
            Ecran::Boutique(n) => (&["Acheter", "Vendre", "Maison"], n),
            _ => (&[], 0),
        };
        (page.onglets, page.onglet) = (onglets.to_vec(), onglet);
        (self.actes, page.actions) = actes.into_iter().unzip();
        self.ui.montrer(&page);
    }

    fn apparence(&self, garde_robe: bool) -> Vec<(&'static str, Valeur)> {
        let p = &self.monde.partie;
        let mut l = vec![
            ("Coiffure", Valeur::Mot(format!("{} sur {NB_COIFFURES}", p.corps.coiffure + 1))),
            ("Cheveux", Valeur::Teinte(CHEVEUX[p.corps.cheveux as usize])),
            ("Peau", Valeur::Teinte(PEAUX[p.corps.peau as usize])),
            ("Tenue", Valeur::Mot(TENUES[p.tenue as usize].nom.into())),
        ];
        if garde_robe {
            l.push(("Chapeau", Valeur::Mot(CHAPEAUX[p.chapeau as usize].0.into())));
        }
        l
    }

    /// Une flèche d'un choix : réglages ou apparence.
    fn regler(&mut self, n: usize, plus: bool) {
        self.audio.clic();
        let tour = |v: usize, max: usize| if plus { (v + 1) % max } else { (v + max - 1) % max };
        let garde = |cle: &str, v: String| {
            if let Some(s) = stockage(&self.fenetre) {
                let _ = s.set_item(cle, &v);
            }
        };
        if let Ecran::Reglages(_) = self.ecran {
            match n {
                0 | 1 => {
                    let (m, s) = (self.audio.musique ^ (n == 0), self.audio.sons ^ (n == 1));
                    garde(CLE_MUSIQUE, (m as u8).to_string());
                    garde(CLE_SONS, (s as u8).to_string());
                    self.audio.regler(m, s);
                }
                2 => {
                    let k = tour(self.saison.map_or(0, |s| s as usize + 1), 5);
                    self.saison = k.checked_sub(1).map(|k| SAISONS[k]);
                    garde(CLE_SAISON, self.saison.map_or(String::new(), |s| (s as usize).to_string()));
                }
                _ => {
                    self.ciel = tour(self.ciel, CIELS.len());
                    garde(CLE_CIEL, self.ciel.to_string());
                }
            }
            self.seconde = 0.0;
            return self.montrer();
        }
        let p = &mut self.monde.partie;
        match n {
            0 => p.corps.coiffure = tour(p.corps.coiffure as usize, NB_COIFFURES as usize) as u8,
            1 => p.corps.cheveux = tour(p.corps.cheveux as usize, CHEVEUX.len()) as u8,
            2 => p.corps.peau = tour(p.corps.peau as usize, PEAUX.len()) as u8,
            3 => loop {
                p.tenue = tour(p.tenue as usize, TENUES.len()) as u8;
                if p.porte(Objet::Tenue(p.tenue)) {
                    break;
                }
            },
            _ => loop {
                p.chapeau = tour(p.chapeau as usize, CHAPEAUX.len()) as u8;
                if p.porte(Objet::Chapeau(p.chapeau)) {
                    break;
                }
            },
        }
        self.montrer();
    }

    fn agir(&mut self, a: Acte) {
        match a {
            Acte::Croquer(o) => {
                self.fermer();
                self.monde.croquer(o);
            }
            Acte::Planter(o) => {
                if self.monde.planter(o) {
                    self.fermer();
                } else {
                    self.audio.non();
                    self.ui.annoncer(Some(&o.icone()), "Pas ici", "Il faut de l’herbe et un peu de place.", 2.4);
                }
            }
            Acte::Placer(n) => {
                let Some(rang) = self.monde.poser(n) else {
                    self.audio.non();
                    self.ui.annoncer(Some(&Objet::Meuble(n).icone()), "Pas de place ici", "Essaie un peu plus loin.", 2.4);
                    return;
                };
                self.fermer();
                if !self.atelier {
                    self.commencer_atelier();
                }
                self.audio.tombe();
                self.reprendre_choix(rang);
            }
            Acte::Tapisser(o) => {
                if self.monde.lieu != Lieu::Chez(0) || !self.monde.partie.retirer(o) {
                    return self.audio.non();
                }
                let p = &mut self.monde.partie;
                // L'ancien décor retourne dans le sac.
                let ancien = match o {
                    Objet::Papier(n) => Objet::Papier(std::mem::replace(&mut p.papier, n)),
                    Objet::Parquet(n) => Objet::Parquet(std::mem::replace(&mut p.parquet, n)),
                    _ => return,
                };
                p.ajouter(ancien, 1);
                self.monde.refaire_piece();
                self.audio.plante();
                self.fermer();
            }
            Acte::Acheter(o) => {
                if self.monde.partie.porte(o) || !self.monde.partie.payer(o.prix()) {
                    self.audio.non();
                    self.mot = "Il te manque quelques boutons. Je te le garde jusqu’à ce soir.".into();
                } else {
                    self.monde.partie.ajouter(o, 1);
                    self.audio.boutons();
                    self.mot = FICELLE_ACHAT[self.hasard.entier(3)].into();
                    self.sauver();
                }
                self.montrer();
            }
            Acte::Vendre(o, n) => {
                let mut gain = 0;
                for _ in 0..n {
                    if self.monde.partie.retirer(o) {
                        gain += o.vente();
                    }
                }
                self.encaisser(gain);
                if self.monde.partie.combien(o) == 0 {
                    self.choisi = None;
                }
                self.montrer();
            }
            Acte::ToutVendre => {
                let gain = tresor(&self.monde.partie);
                self.monde.partie.sac.retain(|o, _| !o.trouvaille());
                self.encaisser(gain);
                self.montrer();
            }
            Acte::Agrandir => {
                let p = &mut self.monde.partie;
                let Some((l, h, prix)) = MAISON.get(p.maison as usize + 1).copied() else { return };
                if !p.payer(prix) {
                    self.audio.non();
                    self.mot = format!("Il faut {} boutons. Prends ton temps, ta maison t’attend.", nombre(prix));
                } else {
                    p.maison += 1;
                    self.audio.coeur();
                    self.mot = format!("Et voilà ! Ta pièce fait maintenant {l} cases sur {h}. J’ai même balayé.");
                    self.sauver();
                }
                self.montrer();
            }
            Acte::Peindre(t) => {
                if self.monde.partie.payer(PRIX_TOIT) {
                    self.monde.partie.toit = t;
                    self.audio.plante();
                    self.mot = "Ravissant ! On le verra de loin, ce toit.".into();
                    self.sauver();
                } else {
                    self.audio.non();
                    self.mot = "Il te manque quelques boutons. Le toit ne s’envolera pas.".into();
                }
                self.montrer();
            }
            Acte::Offrir(o) => {
                if let Ecran::Offrir(v) = self.ecran {
                    self.ecran = Ecran::Rien;
                    self.ui.fermer();
                    self.offrir(v, o);
                }
            }
            Acte::Prendre => {
                if !self.monde.partie.courrier.is_empty() {
                    let Lettre { cadeau, .. } = self.monde.partie.courrier.remove(0);
                    if let Some(o) = cadeau {
                        self.monde.partie.ajouter(o, 1);
                        let ou = match o {
                            Objet::Tenue(_) | Objet::Chapeau(_) => "Dans ton armoire : sac, onglet Moi.",
                            _ => "Dans ton sac.",
                        };
                        self.ui.annoncer(Some(&o.icone()), &maj(&o.nom()), ou, 3.0);
                    }
                    self.audio.prise(false);
                }
                self.fermer();
            }
            Acte::Fermer => {
                self.audio.clic();
                self.fermer();
            }
            Acte::Commencer => self.commencer(),
            Acte::Recommencer => {
                self.audio.clic();
                self.ecran = Ecran::Reglages(true);
                self.montrer();
            }
            Acte::Garder => {
                self.audio.clic();
                self.ecran = Ecran::Reglages(false);
                self.montrer();
            }
            Acte::Effacer => {
                if let Some(s) = stockage(&self.fenetre) {
                    let _ = s.remove_item(CLE_PARTIE);
                }
                // Une nouvelle île, sans rien garder en mémoire.
                self.monde.partie.nom.clear();
                let _ = self.fenetre.location().reload();
            }
        }
    }

    fn encaisser(&mut self, gain: u32) {
        if gain > 0 {
            self.appris(VENDRE);
            self.monde.partie.boutons += gain;
            self.audio.boutons();
            self.mot = FICELLE_VENTE[self.hasard.entier(3)].into();
            self.sauver();
        }
    }

    /// Le joueur s'est présenté : Ficelle l'accueille.
    fn commencer(&mut self) {
        let nom = self.ui.nom();
        if nom.is_empty() {
            self.audio.non();
            self.ui.annoncer(None, "Un petit nom ?", "Celui que tu veux.", 2.4);
            return;
        }
        self.monde.partie.nom = nom.clone();
        self.ecran = Ecran::Rien;
        self.ui.fermer();
        self.ui.corps("creation", false);
        self.monde.regarder(FICELLE_ICI.0 as f32, FICELLE_ICI.1 as f32 + 8.0);
        self.audio.prise(false);
        self.dire(Qui::Ficelle, BIENVENUE.iter().map(|l| remplir(l, &nom, None)).collect(), vec![]);
        self.sauver();
    }

    // ---------- Le phare ----------

    /// La carte de l'île, avec les maisons et le joueur.
    fn panorama(&self) -> Image {
        const PAS: i32 = 6;
        let mut i = carte(&self.monde, PAS);
        for (n, m) in MAISONS.iter().enumerate() {
            let (x, y) = (m.x / PAS, m.y / PAS);
            let c = [TOITS[self.monde.partie.toit as usize % TOITS.len()], 0xE8707C, 0xB98F78, 0x8FC6E0, 0xF6A85E, 0xC48F4E, 0xE9D5C6, 0xF7B4C6, 0xC0A8E4, 0xFFFDF6][n];
            let mut b = Image::new(9, 9);
            b.rect(2, 4, 5, 4, 0xFFF6E4);
            b.rect(4, 5, 1, 3, 0x8F6A60);
            b.rect(1, 2, 7, 3, c);
            b.rect(2, 1, 5, 1, mele(c, 0xFFFFFF, 0.4));
            b.contour(0x5A4655);
            i.coller(&b, x - 4, y - 7);
        }
        i.contour(0x5A4655);
        i
    }

    /// D'en haut, on voit venir le temps.
    fn previsions(&self) -> String {
        let q = self.monde.instant;
        let plus = |h: f32| {
            let total = q.heure + h;
            let jour = q.jour + (total / 24.0) as i64;
            Instant { jour, heure: total % 24.0, date: date_du(jour), ..q }.meteo()
        };
        let nom = |m: Meteo| match m {
            Meteo::Soleil if q.nuit() > 0.5 => "un ciel plein d’étoiles",
            Meteo::Soleil => "du ciel bleu",
            Meteo::Nuages => "quelques nuages",
            Meteo::Pluie => "une petite pluie",
            Meteo::Neige => "de la neige",
        };
        if q.reveillon() {
            return "Au loin, les autres îles allument leurs lumières. Bonne fin d’année !".into();
        }
        let (a, b) = (plus(4.0), plus(12.0));
        if a == b { format!("À l’horizon, {}, et pour un moment.", nom(a)) } else { format!("À l’horizon, {}. Et derrière, {}.", nom(a), nom(b).replace("un ciel plein d’étoiles", "du ciel clair")) }
    }

    // ---------- Sauvegarde ----------

    pub fn sauver(&mut self) {
        self.sauvee = 0.0;
        if self.neuve() {
            return;
        }
        if let Some(s) = stockage(&self.fenetre) {
            let _ = s.set_item(CLE_PARTIE, &self.monde.partie.ecrire());
        }
    }

    pub fn endormir(&mut self) {
        self.sauver();
        self.tout_lacher();
        self.audio.endormir();
    }

    pub fn reveiller(&mut self) {
        self.avant = 0.0;
        self.seconde = 0.0;
        self.audio.reveiller();
    }
}

fn compte(n: u16) -> String {
    if n > 1 { n.to_string() } else { String::new() }
}

/// Ce qu'on en dit dans le carnet ou sur l'étal.
fn description(o: Objet) -> &'static str {
    match o {
        Objet::Poisson(n) => POISSONS[n as usize].2.mot,
        Objet::Insecte(n) => INSECTES[n as usize].1.mot,
        Objet::Fruit(_) => "Cueilli d’une petite secousse. Se croque, s’offre ou se vend.",
        Objet::Fleur(_) => "Se replante où tu veux. Elle ne fane jamais.",
        Objet::Graine(_) => "Une heure pour fleurir, moitié moins si tu l’arroses.",
        Objet::Coquillage(_) => "La mer l’a posé là, exprès.",
        Objet::Meuble(n) if MEUBLES[n as usize].jardin => "Se plaît au jardin, et à la maison aussi.",
        Objet::Meuble(n) if MEUBLES[n as usize].genre == Genre::Mur => "S’accroche au mur du fond.",
        Objet::Meuble(_) => "Pour ta maison, ou pour ton coin de jardin.",
        Objet::Papier(_) => "À poser chez toi, sur le mur.",
        Objet::Parquet(_) => "À dérouler chez toi, sur le sol.",
        Objet::Tenue(_) | Objet::Chapeau(_) => "À porter quand tu veux : sac, onglet Moi.",
    }
}

/// L'instant de l'île : la montre du joueur, sauf s'il a choisi un autre ciel.
fn instant(saison: Option<Saison>, ciel: usize) -> (Instant, f64) {
    let (jour, heure, s) = montre();
    let date = date_du(jour);
    let heure = if ciel == 0 { heure } else { CIELS[ciel].1 };
    (Instant { jour, heure, saison: saison.unwrap_or_else(|| saison_du(date.1)), date }, s)
}
