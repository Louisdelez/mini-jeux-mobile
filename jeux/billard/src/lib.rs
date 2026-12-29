//! Billard — jeu de la 8, en Rust/WebAssembly.
//! La physique, les règles et l'ordinateur sont purs ; ce fichier relie le
//! navigateur : déroulement des tours, gestes, interface HTML, sauvegarde.

mod audio;
pub mod entrainement;
pub mod ia;
pub mod physique;
pub mod regles;
mod rendu;

use std::cell::RefCell;
use std::rc::Rc;

use entrainement::{EXERCICES, Genre, Issue, PALIERS, Seance};
use ia::{Niveau, Projet, Reflexion};
use physique::{Compte, Evenement, LARGEUR, LIGNE_CASSE, LONGUEUR, POCHES, RAYON, Tir, V2, v2};
use regles::{Faute, Groupe, Main, Partie, Rng, Verdict};
use rendu::{Boules, Confetti, Guide, Vue};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{
    CanvasRenderingContext2d, Document, Element, HtmlCanvasElement, HtmlElement, KeyboardEvent, PointerEvent, Window,
};

const CLE_SON: &str = "billard/son";
const CLE_PARTIE: &str = "billard/partie";
const CLE_STATS: &str = "billard/stats";
const CLE_AIDE: &str = "billard/aide-vue";
const CLE_ETOILES: &str = "billard/entrainement";

/// Vitesse de la blanche à pleine puissance (m/s).
const VITESSE_MAX: f64 = 6.4;
/// En dessous, relâcher la jauge annule le coup.
const PUISSANCE_MIN: f64 = 0.04;
const RECUL_MAX: f64 = 0.22;
const T_FRAPPE: f64 = 0.07;
const T_CHUTE: f64 = 0.32;
/// Temps pour voir le résultat d'un coup d'entraînement avant de replacer les billes.
const T_RESULTAT: f64 = 1.3;
/// Étapes du tour de l'ordinateur : poser la blanche, tourner la queue, armer.
const T_POSE: f64 = 0.45;
const T_TOURNE: f64 = 0.7;
const T_ARME: f64 = 0.45;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Ordinateur(Niveau),
    ADeux,
    /// Seul, avec les exercices de `entrainement.rs`.
    Entrainement,
}

impl Mode {
    fn code(self) -> &'static str {
        match self {
            Mode::Ordinateur(Niveau::Facile) => "facile",
            Mode::Ordinateur(Niveau::Moyen) => "moyen",
            Mode::Ordinateur(Niveau::Difficile) => "difficile",
            Mode::ADeux => "deux",
            Mode::Entrainement => "entrainement",
        }
    }

    fn lire(code: &str) -> Option<Self> {
        let modes = Niveau::TOUS.map(Mode::Ordinateur).into_iter().chain([Mode::ADeux]);
        modes.into_iter().find(|m| m.code() == code)
    }
}

enum Phase {
    /// Rien en cours, le menu est ouvert.
    Menu,
    Visee,
    Reflexion { recherche: Box<Reflexion>, t: f64 },
    /// L'ordinateur met sa queue en place.
    Preparation { projet: Projet, angle: f64, place: V2, t: f64 },
    Frappe { tir: Tir, recul: f64, t: f64 },
    Mouvement,
    /// Entraînement : on regarde le résultat avant de replacer les billes.
    Resultat { reussi: bool, t: f64 },
    Fin { t: f64 },
}

#[derive(Clone, Copy, PartialEq)]
enum Geste {
    Aucun,
    Viser { x: f64, y: f64, bouge: bool },
    Placer { ecart: V2 },
    Puissance { y: f64 },
}

/// Une bille qui disparaît dans une poche.
struct Chute {
    bille: usize,
    poche: usize,
    p: V2,
    t: f64,
}

struct Jeu {
    fenetre: Window,
    doc: Document,
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    fond: HtmlCanvasElement,
    fond_ctx: CanvasRenderingContext2d,
    boules: Boules,
    audio: audio::Audio,
    rng: Rng,
    vue: Vue,

    mode: Mode,
    partie: Partie,
    phase: Phase,
    seance: Option<Seance>,
    /// Étoiles gagnées à chaque exercice.
    etoiles: [u32; EXERCICES.len()],
    /// Qui casse la prochaine partie.
    casseur: usize,
    compte: Compte,
    angle: f64,
    puissance: f64,
    effet: V2,
    geste: Geste,
    pointeur: Option<i32>,
    chutes: Vec<Chute>,
    /// Temps de jeu pas encore simulé.
    reste: f64,
    /// (victoires, parties) contre chaque niveau.
    stats: [(u32, u32); 3],
    confettis: Vec<Confetti>,
    pause: bool,
    debut_tour: f64,
    toast_jusqua: f64,
    temps: f64,
    sale: bool,
}

fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Petite vibration si le navigateur la propose (Safari sur iPhone ne l'a pas,
/// et l'appeler quand même lèverait une exception qui figerait le jeu).
fn vibrer(fenetre: &Window, ms: u32) {
    let nav = fenetre.navigator();
    let dispo = js_sys::Reflect::get(&nav, &JsValue::from_str("vibrate")).map(|f| f.is_function()).unwrap_or(false);
    if dispo {
        let _ = nav.vibrate_with_duration(ms);
    }
}

fn dessin_etoiles(n: u32) -> String {
    (0..3).map(|k| if k < n { '★' } else { '☆' }).collect()
}

fn nom_groupe(g: Groupe) -> &'static str {
    match g {
        Groupe::Pleines => "les pleines",
        Groupe::Rayees => "les rayées",
    }
}

/// Puissance (0 à 1) → vitesse : fine en bas de la jauge, forte en haut.
fn vitesse(puissance: f64) -> f64 {
    0.15 + (VITESSE_MAX - 0.15) * puissance.powf(1.6)
}

impl Jeu {
    fn stockage(&self) -> Option<web_sys::Storage> {
        self.fenetre.local_storage().ok().flatten()
    }

    fn lire(&self, cle: &str) -> Option<String> {
        self.stockage()?.get_item(cle).ok().flatten()
    }

    fn ecrire(&self, cle: &str, valeur: &str) {
        if let Some(s) = self.stockage() {
            let _ = s.set_item(cle, valeur);
        }
    }

    fn element(&self, id: &str) -> Option<Element> {
        self.doc.get_element_by_id(id)
    }

    fn texte(&self, id: &str, t: &str) {
        if let Some(e) = self.element(id) {
            e.set_text_content(Some(t));
        }
    }

    fn classe(&self, id: &str, classe: &str, active: bool) {
        if let Some(e) = self.element(id) {
            let l = e.class_list();
            let _ = if active { l.add_1(classe) } else { l.remove_1(classe) };
        }
    }

    fn toast(&mut self, message: &str, duree: f64) {
        self.texte("toast", message);
        self.classe("toast", "visible", true);
        self.toast_jusqua = self.temps + duree;
    }

    fn cacher_toast(&mut self) {
        self.toast_jusqua = 0.0;
        self.classe("toast", "visible", false);
    }

    // ----- Joueurs et interface -----

    fn humain(&self, joueur: usize) -> bool {
        joueur == 0 || self.mode == Mode::ADeux
    }

    fn nom(&self, joueur: usize) -> &'static str {
        match (self.mode, joueur) {
            (Mode::ADeux, 0) => "Joueur 1",
            (Mode::ADeux, _) => "Joueur 2",
            (_, 0) => "Toi",
            _ => "Ordinateur",
        }
    }

    /// « Tu as », « L'ordinateur a », « Joueur 1 a ».
    fn a(&self, joueur: usize) -> String {
        match (self.mode, joueur) {
            (Mode::ADeux, j) => format!("Joueur {} a", j + 1),
            (_, 0) => "Tu as".into(),
            _ => "L'ordinateur a".into(),
        }
    }

    /// Billes que le joueur peut toucher en premier.
    fn permise(&self, bille: usize) -> bool {
        match &self.seance {
            Some(s) => s.permise(&self.partie.table, bille),
            None => self.partie.cibles().contains(&bille),
        }
    }

    /// Billes à mettre en valeur au début du tour.
    fn a_viser(&self) -> Vec<usize> {
        match &self.seance {
            Some(s) => s.a_rentrer(&self.partie.table),
            None => self.partie.cibles(),
        }
    }

    /// Bandeau du haut pendant l'entraînement : exercice, étoiles et série en cours.
    fn maj_seance(&self, s: &Seance) {
        let etoiles = self.etoiles[s.n];
        let (compte, detail) = match s.exercice().genre {
            Genre::Coup(_) => {
                let suivant = PALIERS.get(etoiles as usize).map(|p| match p {
                    1 => "★ dès la première".to_string(),
                    p => format!("{} à {p} de suite", "★".repeat(etoiles as usize + 1)),
                });
                (format!("Série : {}", s.serie), suivant.unwrap_or("Maîtrisé !".into()))
            }
            Genre::Suite { .. } => (format!("Ratés : {}", s.rates), "★★★ sans rater".to_string()),
            Genre::Libre => ("Sans règle".to_string(), "Joue comme tu veux".to_string()),
        };
        self.texte("nom-0", s.exercice().nom);
        self.texte("nom-1", &compte);
        let petit = |id: &str, classe: &str, t: &str| {
            if let Some(e) = self.element(id) {
                e.set_inner_html(&format!("<small class=\"{classe}\">{t}</small>"));
            }
        };
        petit("billes-1", "", &detail);
        if s.exercice().genre == Genre::Libre {
            petit("billes-0", "", "Entraînement");
        } else {
            petit("billes-0", "etoiles", &dessin_etoiles(etoiles));
        }
        for j in 0..2 {
            self.classe(&format!("joueur-{j}"), "actif", true);
        }
    }

    fn maj_interface(&self) {
        self.classe("btn-son", "coupe", !self.audio.actif);
        let seul = self.seance.is_some();
        self.texte("btn-menu", if seul { "Choisir un exercice" } else { "Changer d'adversaire" });
        self.texte("btn-fin-menu", if seul { "Choisir un exercice" } else { "Changer d'adversaire" });
        self.texte("btn-recommencer", if seul { "Recommencer" } else { "Nouvelle partie" });
        self.texte("btn-rejouer", if seul { "Recommencer" } else { "Rejouer" });
        self.classe("btn-exercice-suivant", "cache", !seul);
        self.classe("btn-rejouer", "principal", !seul);
        self.classe("btn-rejouer", "secondaire", seul);
        self.classe("fin-titre", "etoiles", seul);
        if let Some(s) = &self.seance {
            self.maj_seance(s);
            return;
        }
        for j in 0..2 {
            self.texte(&format!("nom-{j}"), self.nom(j));
            let actif = self.partie.joueur == j && !matches!(self.phase, Phase::Menu | Phase::Fin { .. });
            self.classe(&format!("joueur-{j}"), "actif", actif);
            let html = match self.partie.groupe(j) {
                None => "<small>Table ouverte</small>".to_string(),
                Some(g) => {
                    let restantes = self.partie.restantes(j);
                    if restantes == [8] {
                        "<i class=\"mini b8\"></i><small>La 8 !</small>".to_string()
                    } else {
                        let numeros = if g == Groupe::Pleines { 1..=7 } else { 9..=15 };
                        numeros
                            .map(|b| if restantes.contains(&b) { format!("<i class=\"mini b{b}\"></i>") } else { "<i class=\"mini\"></i>".into() })
                            .collect()
                    }
                }
            };
            if let Some(e) = self.element(&format!("billes-{j}")) {
                e.set_inner_html(&html);
            }
        }
    }

    fn maj_exercices(&self) {
        let total: u32 = self.etoiles.iter().sum();
        let sur = 3 * EXERCICES.iter().filter(|e| e.genre != Genre::Libre).count();
        self.texte("stats-entrainement", &format!("{total} ★ sur {sur}"));
        for (n, e) in EXERCICES.iter().enumerate() {
            let etoiles = if e.genre == Genre::Libre { String::new() } else { dessin_etoiles(self.etoiles[n]) };
            self.texte(&format!("etoiles-{n}"), &etoiles);
        }
    }

    /// Remplit une fois pour toutes la liste des exercices.
    fn creer_exercices(&self) {
        let lignes: String = EXERCICES
            .iter()
            .enumerate()
            .map(|(n, e)| {
                format!(
                    "<button id=\"btn-exercice-{n}\" class=\"exercice\"><b>{}</b><span id=\"etoiles-{n}\" class=\"etoiles\"></span><small>{}</small></button>",
                    e.nom, e.but
                )
            })
            .collect();
        if let Some(e) = self.element("liste-exercices") {
            e.set_inner_html(&lignes);
        }
    }

    fn maj_menu(&self) {
        self.maj_exercices();
        self.classe("btn-continuer", "cache", self.partie_sauvee().is_none());
        for (n, (v, p)) in self.stats.iter().enumerate() {
            let texte = match (v, p) {
                (_, 0) => "Pas encore joué".to_string(),
                (0 | 1, p) => format!("{v} victoire sur {p}"),
                (v, p) => format!("{v} victoires sur {p}"),
            };
            self.texte(&format!("stats-{n}"), &texte);
        }
    }

    fn maj_effet(&self) {
        let point = self.element("effet-point").and_then(|e| e.dyn_into::<HtmlElement>().ok());
        if let Some(p) = point {
            let _ = p.style().set_property("left", &format!("{:.1}%", 50.0 + self.effet.x * 30.0));
            let _ = p.style().set_property("top", &format!("{:.1}%", 50.0 - self.effet.y * 30.0));
        }
        let mut mots = Vec::new();
        if self.effet.y > 0.15 {
            mots.push("la blanche suit la bille");
        } else if self.effet.y < -0.15 {
            mots.push("la blanche revient");
        }
        if self.effet.x > 0.15 {
            mots.push("rebondit vers la droite");
        } else if self.effet.x < -0.15 {
            mots.push("rebondit vers la gauche");
        }
        self.texte("effet-texte", &if mots.is_empty() { "Au centre : pas d'effet.".to_string() } else { format!("Effet : {}.", mots.join(" et ")) });
    }

    // ----- Partie -----

    fn sauver(&self) {
        // S'entraîner n'efface pas la partie commencée.
        if self.seance.is_some() {
            return;
        }
        let en_cours = !matches!(self.phase, Phase::Menu) && self.partie.gagnant.is_none();
        let texte = if en_cours { format!("{}#{}#{}", self.mode.code(), self.casseur, self.partie.ecrire()) } else { String::new() };
        self.ecrire(CLE_PARTIE, &texte);
    }

    fn partie_sauvee(&self) -> Option<(Mode, usize, Partie)> {
        let texte = self.lire(CLE_PARTIE)?;
        let mut champs = texte.splitn(3, '#');
        let mode = Mode::lire(champs.next()?)?;
        let casseur = champs.next()?.parse().ok().filter(|&c: &usize| c < 2)?;
        Some((mode, casseur, Partie::lire(champs.next()?)?))
    }

    fn vider_table(&mut self) {
        self.chutes.clear();
        self.confettis.clear();
        self.compte = Compte::default();
        self.reste = 0.0;
        self.geste = Geste::Aucun;
        self.pointeur = None;
        self.pause = false;
        for voile in ["menu", "exercices", "pause", "fin", "effet"] {
            self.classe(voile, "visible", false);
        }
        self.cacher_toast();
        self.boules.melanger(&self.vue, &mut self.rng);
        self.sale = true;
    }

    fn nouvelle_partie(&mut self, mode: Mode) {
        self.audio.activer();
        if mode != self.mode {
            self.casseur = 0;
        }
        self.mode = mode;
        self.seance = None;
        self.partie = Partie::nouvelle(&mut self.rng, self.casseur);
        self.vider_table();
        self.commencer_tour();
        let message = match (self.humain(self.casseur), self.lire(CLE_AIDE).is_some()) {
            (true, false) => "Vise en glissant sur la table, puis tire la queue à droite vers le bas et relâche.".to_string(),
            (true, true) if mode == Mode::ADeux => format!("{} casse !", self.nom(self.casseur)),
            (true, true) => "À toi de casser !".to_string(),
            _ => "L'ordinateur casse.".to_string(),
        };
        self.toast(&message, if self.lire(CLE_AIDE).is_some() { 2.0 } else { 7.0 });
    }

    fn rejouer(&mut self) {
        match self.seance.as_ref().map(|s| s.n) {
            Some(n) => self.commencer_exercice(n),
            None => self.nouvelle_partie(self.mode),
        }
    }

    // ----- Entraînement -----

    fn commencer_exercice(&mut self, n: usize) {
        self.audio.activer();
        self.mode = Mode::Entrainement;
        self.seance = Some(Seance::nouvelle(n, &mut self.rng));
        self.vider_table();
        self.replacer();
        self.toast(EXERCICES[n].but, 9.0);
    }

    fn exercice_suivant(&mut self) {
        let n = self.seance.as_ref().map_or(0, |s| s.n + 1);
        self.commencer_exercice(n % EXERCICES.len());
    }

    /// Remet les billes de l'exercice à leur départ.
    fn replacer(&mut self) {
        let Some(s) = &self.seance else { return };
        self.partie = Partie { table: s.table(), joueur: 0, groupe0: None, casse: false, main: Main::Non, gagnant: None };
        self.boules.melanger(&self.vue, &mut self.rng);
        self.tour_exercice(true);
    }

    fn tour_exercice(&mut self, debut: bool) {
        let Some(s) = &self.seance else { return };
        self.partie.main = if s.en_main(debut) { Main::Partout } else { Main::Non };
        self.commencer_tour();
        // La visée proposée tombe à côté : c'est au joueur de la régler.
        if self.seance.as_ref().is_some_and(|s| s.exercice().genre != Genre::Libre) {
            self.angle += (6.0 + self.rng.reel() * 8.0).to_radians() * if self.rng.entier(2) == 0 { 1.0 } else { -1.0 };
        }
    }

    fn juger_exercice(&mut self, compte: &Compte) {
        let Some(s) = &mut self.seance else { return };
        let n = s.n;
        let coup = matches!(s.exercice().genre, Genre::Coup(_));
        let issue = s.juger(&mut self.partie.table, compte);
        let (serie, rates) = (s.serie, s.rates);
        match issue {
            Issue::Continue(raison) => {
                let blanche_tombee = compte.empochees.contains(&0);
                if self.a_viser().is_empty() {
                    // Table libre vidée : on remet un triangle.
                    self.rejouer();
                    return;
                }
                self.tour_exercice(false);
                if blanche_tombee {
                    self.partie.main = Main::Partout;
                }
                if let Some(r) = raison {
                    self.audio.faute();
                    self.toast(&format!("Raté : {r}"), 2.2);
                }
            }
            Issue::Rate(raison) => {
                self.audio.faute();
                self.toast(&format!("Raté : {raison}"), T_RESULTAT + 1.4);
                self.phase = Phase::Resultat { reussi: false, t: 0.0 };
                self.maj_interface();
            }
            Issue::Reussi(etoiles) => {
                let gagnee = etoiles > self.etoiles[n];
                if gagnee {
                    self.etoiles[n] = etoiles;
                    self.ecrire_etoiles();
                    self.lancer_confettis();
                }
                self.audio.victoire();
                // Un coup unique s'enchaîne ; la fenêtre ne s'ouvre qu'une fois maîtrisé.
                if coup && !(gagnee && etoiles == 3) {
                    let message = match (gagnee, serie) {
                        (true, _) => format!("Réussi ! {}", dessin_etoiles(etoiles)),
                        (false, 1) => "Réussi !".to_string(),
                        _ => format!("Réussi, {serie} de suite !"),
                    };
                    self.toast(&message, T_RESULTAT);
                    self.phase = Phase::Resultat { reussi: true, t: 0.0 };
                } else {
                    self.texte("fin-titre", &dessin_etoiles(etoiles));
                    let raison = match (coup, rates) {
                        (true, _) => format!("{serie} de suite : exercice maîtrisé !"),
                        (_, 0) => "Terminé sans rater un coup !".to_string(),
                        (_, 1) => "Terminé avec un seul raté.".to_string(),
                        (_, r) => format!("Terminé avec {r} ratés."),
                    };
                    self.texte("fin-raison", &raison);
                    self.texte("fin-bilan", "");
                    self.phase = Phase::Fin { t: 0.0 };
                }
                self.maj_interface();
            }
        }
    }

    fn ecrire_etoiles(&self) {
        let texte: Vec<String> = EXERCICES.iter().zip(self.etoiles).map(|(e, n)| format!("{}:{n}", e.code)).collect();
        self.ecrire(CLE_ETOILES, &texte.join(","));
    }

    fn lire_etoiles(&mut self) {
        for (code, n) in self.lire(CLE_ETOILES).unwrap_or_default().split(',').filter_map(|t| t.split_once(':')) {
            if let Some(i) = EXERCICES.iter().position(|e| e.code == code) {
                self.etoiles[i] = n.parse().unwrap_or(0).min(3);
            }
        }
    }

    fn ouvrir_exercices(&mut self) {
        self.quitter_table();
        self.maj_exercices();
        self.classe("exercices", "visible", true);
    }

    /// Bouton des menus de pause et de fin : autre exercice ou autre adversaire.
    fn changer(&mut self) {
        if self.seance.is_some() { self.ouvrir_exercices() } else { self.ouvrir_menu() }
    }

    fn continuer(&mut self) {
        self.audio.activer();
        let Some((mode, casseur, partie)) = self.partie_sauvee() else { return };
        (self.mode, self.casseur, self.partie) = (mode, casseur, partie);
        self.seance = None;
        self.vider_table();
        self.commencer_tour();
        self.annoncer_tour("");
    }

    fn quitter_table(&mut self) {
        self.lacher_geste();
        self.phase = Phase::Menu;
        self.pause = false;
        for voile in ["menu", "exercices", "pause", "fin"] {
            self.classe(voile, "visible", false);
        }
        self.cacher_toast();
    }

    fn ouvrir_menu(&mut self) {
        self.quitter_table();
        if self.seance.take().is_some() {
            self.mode = Mode::Ordinateur(Niveau::Facile);
        }
        self.maj_menu();
        self.maj_interface();
        self.classe("menu", "visible", true);
        self.sale = true;
    }

    fn commencer_tour(&mut self) {
        self.puissance = 0.0;
        self.effet = V2::default();
        self.geste = Geste::Aucun;
        self.compte = Compte::default();
        self.debut_tour = self.temps;
        self.angle = self.angle_propose();
        self.phase = if self.humain(self.partie.joueur) {
            Phase::Visee
        } else {
            let Mode::Ordinateur(niveau) = self.mode else { return };
            Phase::Reflexion { recherche: Box::new(Reflexion::nouvelle(&self.partie, niveau, &mut self.rng)), t: 0.0 }
        };
        self.sauver();
        self.maj_interface();
        self.maj_effet();
        self.sale = true;
    }

    /// Visée de départ : la bille permise la plus proche.
    fn angle_propose(&self) -> f64 {
        let blanche = self.partie.table.billes[0].p;
        let vers = |b: usize| self.partie.table.billes[b].p - blanche;
        let proche = self.a_viser().into_iter().min_by(|&a, &b| vers(a).norme().total_cmp(&vers(b).norme()));
        proche.map_or(-std::f64::consts::FRAC_PI_2, |b| vers(b).angle())
    }

    fn annoncer_tour(&mut self, avant: &str) {
        let j = self.partie.joueur;
        let main = self.partie.main == Main::Partout;
        let tour = match (self.humain(j), main) {
            (true, true) if self.mode == Mode::ADeux => format!("{} : place la blanche où tu veux.", self.nom(j)),
            (true, true) => "Place la blanche où tu veux.".to_string(),
            (true, false) if self.mode == Mode::ADeux => format!("Au tour de {}.", self.nom(j)),
            (true, false) => "À toi !".to_string(),
            (false, true) => "L'ordinateur place la blanche.".to_string(),
            (false, false) => "Au tour de l'ordinateur.".to_string(),
        };
        let message = if avant.is_empty() { tour } else { format!("{avant} {tour}") };
        let duree = if avant.is_empty() { 1.4 } else { 2.8 };
        self.toast(&message, duree);
    }

    fn conclure_coup(&mut self) {
        self.partie.table.arreter();
        let compte = std::mem::take(&mut self.compte);
        if self.seance.is_some() {
            self.juger_exercice(&compte);
            return;
        }
        let v = self.partie.conclure(&compte);
        if let Some(gagnant) = v.gagnant {
            self.terminer(gagnant, &v);
            return;
        }
        self.commencer_tour();
        if let Some(f) = v.faute {
            self.audio.faute();
            let raison = match f {
                Faute::BlancheTombee => "Faute : la blanche est tombée.".to_string(),
                Faute::AucuneTouchee => "Faute : aucune bille touchée.".to_string(),
                Faute::MauvaiseBille(8) => "Faute : la 8 touchée en premier.".to_string(),
                Faute::MauvaiseBille(b) => format!("Faute : la {b} touchée en premier."),
            };
            self.annoncer_tour(&raison);
        } else if let Some(g) = v.groupe {
            let message = format!("{} {} !", self.a(v.joueur), nom_groupe(g));
            self.toast(&message, 2.4);
        } else if v.huit_remise {
            self.annoncer_tour("La 8 revient sur la mouche.");
        } else if !v.rejoue {
            self.annoncer_tour("");
        } else if self.partie.restantes(v.joueur) == [8] {
            let sujet = match (self.mode, v.joueur) {
                (Mode::ADeux, j) => format!("{} n'a", self.nom(j)),
                (_, 0) => "Tu n'as".to_string(),
                _ => "L'ordinateur n'a".to_string(),
            };
            let message = format!("{sujet} plus que la 8 à rentrer !");
            self.toast(&message, 2.2);
        }
    }

    fn terminer(&mut self, gagnant: usize, v: &Verdict) {
        self.phase = Phase::Fin { t: 0.0 };
        self.casseur = 1 - self.casseur;
        self.sauver();
        self.maj_interface();
        let fautif = gagnant != v.joueur;
        let raison = match (fautif, v.faute) {
            (false, _) => "La 8 est rentrée au bon moment.",
            (true, Some(Faute::BlancheTombee)) => "La blanche est tombée avec la 8.",
            (true, Some(_)) => "La 8 est tombée sur une faute.",
            (true, None) => "La 8 est tombée trop tôt.",
        };
        self.texte("fin-raison", raison);
        let titre = match (self.mode, gagnant) {
            (Mode::ADeux, j) => format!("{} gagne !", self.nom(j)),
            (_, 0) => "Gagné !".to_string(),
            _ => "Perdu…".to_string(),
        };
        self.texte("fin-titre", &titre);
        let mut bilan = String::new();
        if let Mode::Ordinateur(n) = self.mode {
            let s = &mut self.stats[n as usize];
            s.1 += 1;
            s.0 += (gagnant == 0) as u32;
            let (v, p) = *s;
            let niveau = ["facile", "moyen", "difficile"][n as usize];
            bilan = format!("Niveau {niveau} : {v} victoire{} sur {p}", if v > 1 { "s" } else { "" });
            let texte: Vec<String> = self.stats.iter().map(|s| format!("{},{}", s.0, s.1)).collect();
            self.ecrire(CLE_STATS, &texte.join(";"));
        }
        self.texte("fin-bilan", &bilan);
        if self.humain(gagnant) {
            self.audio.victoire();
            self.lancer_confettis();
        } else {
            self.audio.defaite();
        }
    }

    fn lancer_confettis(&mut self) {
        for _ in 0..110 {
            self.confettis.push(Confetti {
                x: self.rng.reel() * self.vue.w,
                y: -20.0 - self.rng.reel() * self.vue.h * 0.6,
                vx: (self.rng.reel() - 0.5) * 90.0,
                vy: 110.0 + self.rng.reel() * 130.0,
                rot: self.rng.reel() * 6.0,
                vrot: (self.rng.reel() - 0.5) * 12.0,
                taille: 7.0 + self.rng.reel() * 6.0,
                couleur: 1 + self.rng.entier(7),
            });
        }
    }

    // ----- Menus -----

    fn ouvrir_pause(&mut self) {
        if matches!(self.phase, Phase::Menu | Phase::Fin { .. }) {
            return;
        }
        self.lacher_geste();
        self.fermer_effet();
        self.pause = true;
        self.classe("pause", "visible", true);
    }

    fn fermer_pause(&mut self) {
        self.pause = false;
        self.classe("pause", "visible", false);
    }

    fn basculer_son(&mut self) {
        self.audio.actif = !self.audio.actif;
        self.audio.activer();
        self.ecrire(CLE_SON, if self.audio.actif { "1" } else { "0" });
        self.maj_interface();
    }

    fn effet_ouvert(&self) -> bool {
        self.element("effet").is_some_and(|e| e.class_list().contains("visible"))
    }

    fn ouvrir_effet(&mut self) {
        if matches!(self.phase, Phase::Visee) && !self.pause {
            self.classe("effet", "visible", true);
        }
    }

    fn fermer_effet(&mut self) {
        self.classe("effet", "visible", false);
    }

    fn centrer_effet(&mut self) {
        self.regler_effet(V2::default());
    }

    fn regler_effet(&mut self, e: V2) {
        let n = e.norme();
        self.effet = if n > 1.0 { e * (1.0 / n) } else { e };
        self.maj_effet();
        self.sale = true;
    }

    // ----- Gestes -----

    fn appuyer(&mut self, id: i32, x: f64, y: f64) {
        self.audio.activer();
        if !matches!(self.phase, Phase::Visee) || self.pause || self.pointeur.is_some() {
            return;
        }
        let (ex, ey, er) = self.vue.effet;
        let z = self.vue.jauge;
        if (x - ex).hypot(y - ey) <= er + 8.0 {
            self.ouvrir_effet();
            return;
        }
        // Le message masque la ligne de visée : il s'efface dès qu'on touche la table.
        self.cacher_toast();
        self.pointeur = Some(id);
        let blanche = self.partie.table.billes[0].p;
        let (bx, by) = self.vue.ecran(blanche);
        self.geste = if x >= z.x - 9.0 && x <= z.x + z.w + 12.0 {
            Geste::Puissance { y }
        } else if self.partie.main != Main::Non && (x - bx).hypot(y - by) <= (RAYON * self.vue.k * 2.0).max(30.0) {
            Geste::Placer { ecart: blanche - self.vue.monde(x, y) }
        } else {
            Geste::Viser { x, y, bouge: false }
        };
        self.sale = true;
    }

    fn glisser(&mut self, id: i32, x: f64, y: f64) {
        if self.pointeur != Some(id) {
            return;
        }
        self.sale = true;
        match self.geste {
            Geste::Aucun => {}
            Geste::Puissance { y: y0 } => {
                self.puissance = ((y - y0) / (self.vue.jauge.h - 30.0).max(60.0)).clamp(0.0, 1.0);
            }
            Geste::Placer { ecart } => {
                let casse = self.partie.main == Main::Casse;
                let p = self.vue.monde(x, y) + ecart;
                let haut = if casse { LIGNE_CASSE } else { RAYON };
                let p = v2(p.x.clamp(RAYON, LARGEUR - RAYON), p.y.clamp(haut, LONGUEUR - RAYON));
                if self.partie.table.place_valable(0, p, casse) {
                    self.partie.table.billes[0].p = p;
                }
            }
            Geste::Viser { x: x0, y: y0, bouge } => {
                let pas = (x - x0).hypot(y - y0);
                if !bouge && pas < 5.0 {
                    return;
                }
                // La visée suit la rotation du doigt autour de la blanche ;
                // un geste lent la fait tourner plus finement.
                let c = self.partie.table.billes[0].p;
                let (a, b) = (self.vue.monde(x0, y0) - c, self.vue.monde(x, y) - c);
                if bouge && a.norme() > RAYON && b.norme() > RAYON {
                    let tour = (a.x * b.y - a.y * b.x).atan2(a.dot(b));
                    self.angle += tour * (0.3 + pas / 9.0).min(1.0);
                }
                self.geste = Geste::Viser { x, y, bouge: true };
            }
        }
    }

    fn relacher(&mut self, id: i32) {
        if self.pointeur != Some(id) {
            return;
        }
        match self.geste {
            Geste::Puissance { .. } => self.tirer(),
            Geste::Viser { x, y, bouge: false } => self.viser_point(self.vue.monde(x, y)),
            _ => {}
        }
        self.lacher_geste();
    }

    fn lacher_geste(&mut self) {
        self.pointeur = None;
        self.geste = Geste::Aucun;
        if matches!(self.phase, Phase::Visee) {
            self.puissance = 0.0;
        }
        self.sale = true;
    }

    /// Toucher un point : la queue vise droit dessus (au centre d'une bille touchée).
    fn viser_point(&mut self, p: V2) {
        let billes = &self.partie.table.billes;
        let touchee = billes.iter().skip(1).filter(|b| b.en_jeu).map(|b| b.p).find(|&b| (b - p).norme() < RAYON * 1.5);
        let vers = touchee.unwrap_or(p) - billes[0].p;
        if vers.norme() > RAYON {
            self.angle = vers.angle();
        }
        self.sale = true;
    }

    fn tirer(&mut self) {
        if !matches!(self.phase, Phase::Visee) || self.puissance < PUISSANCE_MIN {
            return;
        }
        let tir = Tir { angle: self.angle, vitesse: vitesse(self.puissance), effet: self.effet };
        self.phase = Phase::Frappe { tir, recul: self.puissance * RECUL_MAX, t: 0.0 };
        self.ecrire(CLE_AIDE, "1");
        self.cacher_toast();
    }

    fn touche(&mut self, touche: &str, maj: bool) -> bool {
        if self.effet_ouvert() {
            match touche {
                "Escape" | "Enter" | "e" | "E" => self.fermer_effet(),
                _ => return false,
            }
            return true;
        }
        if matches!(touche, "p" | "P" | "Escape") {
            if self.pause { self.fermer_pause() } else { self.ouvrir_pause() }
            return true;
        }
        if self.pause || !matches!(self.phase, Phase::Visee) {
            return false;
        }
        let pas = if maj { 3.0_f64 } else { 0.25 }.to_radians();
        match touche {
            "ArrowLeft" => self.angle -= pas,
            "ArrowRight" => self.angle += pas,
            "ArrowDown" => self.puissance = (self.puissance + 0.04).min(1.0),
            "ArrowUp" => self.puissance = (self.puissance - 0.04).max(0.0),
            " " | "Enter" => {
                self.audio.activer();
                self.tirer();
            }
            "e" | "E" => self.ouvrir_effet(),
            _ => return false,
        }
        self.sale = true;
        true
    }

    // ----- Animation -----

    fn avancer(&mut self, dt: f64) {
        if self.pause {
            return;
        }
        self.temps += dt;
        if self.toast_jusqua > 0.0 && self.temps > self.toast_jusqua {
            self.cacher_toast();
        }
        if !self.confettis.is_empty() {
            for c in &mut self.confettis {
                c.x += c.vx * dt;
                c.y += c.vy * dt;
                c.rot += c.vrot * dt;
            }
            let bas = self.vue.h + 20.0;
            self.confettis.retain(|c| c.y < bas);
            self.sale = true;
        }
        if !self.chutes.is_empty() {
            self.chutes.iter_mut().for_each(|c| c.t += dt);
            self.chutes.retain(|c| c.t < T_CHUTE);
            self.sale = true;
        }

        match std::mem::replace(&mut self.phase, Phase::Mouvement) {
            Phase::Mouvement => self.bouger(dt),
            Phase::Reflexion { mut recherche, t } => {
                // Quelques millisecondes de calcul par image, pas plus.
                let limite = js_sys::Date::now() + 6.0;
                let mut choix = None;
                while choix.is_none() && js_sys::Date::now() < limite {
                    choix = recherche.avancer(1, &mut self.rng);
                }
                self.phase = match choix {
                    Some(projet) => Phase::Preparation { projet, angle: self.angle, place: self.partie.table.billes[0].p, t: -(0.7 - t).max(0.0) },
                    None => Phase::Reflexion { recherche, t: t + dt },
                };
            }
            Phase::Preparation { projet, angle, place, t } => self.preparer(projet, angle, place, t + dt),
            Phase::Frappe { tir, recul, t } => {
                let t = t + dt;
                self.puissance = recul / RECUL_MAX * (1.0 - t / T_FRAPPE).max(0.0);
                if t >= T_FRAPPE {
                    self.puissance = 0.0;
                    self.audio.queue((tir.vitesse / VITESSE_MAX).min(1.0));
                    vibrer(&self.fenetre, 10);
                    self.partie.table.frapper(&tir);
                    self.reste = 0.0;
                } else {
                    self.phase = Phase::Frappe { tir, recul, t };
                }
                self.sale = true;
            }
            Phase::Resultat { reussi, t } if t >= T_RESULTAT => {
                if reussi {
                    if let Some(s) = &mut self.seance {
                        s.varier(&mut self.rng);
                    }
                }
                self.phase = Phase::Resultat { reussi, t };
                self.replacer();
            }
            Phase::Resultat { reussi, t } => self.phase = Phase::Resultat { reussi, t: t + dt },
            Phase::Fin { t } => {
                if t < 1.1 && t + dt >= 1.1 {
                    self.classe("fin", "visible", true);
                }
                self.phase = Phase::Fin { t: t + dt };
            }
            Phase::Visee => {
                // Anneaux du début de tour et flèches de la bille en main.
                self.sale |= self.temps - self.debut_tour < 2.6 || self.partie.main != Main::Non;
                self.phase = Phase::Visee;
            }
            Phase::Menu => self.phase = Phase::Menu,
        }
    }

    fn preparer(&mut self, projet: Projet, angle: f64, place: V2, t: f64) {
        self.sale = true;
        let mut reste = t;
        if let Some(but) = projet.place {
            self.partie.table.billes[0].p = place + (but - place) * ease(reste / T_POSE);
            reste -= T_POSE;
        }
        let tour = projet.tir.angle - angle;
        let tour = tour.sin().atan2(tour.cos());
        self.angle = angle + tour * ease(reste / T_TOURNE);
        reste -= T_TOURNE + 0.1;
        let force = ((projet.tir.vitesse - 0.15) / (VITESSE_MAX - 0.15)).clamp(0.0, 1.0).powf(1.0 / 1.6);
        self.puissance = force * ease(reste / T_ARME);
        self.phase = if reste >= T_ARME + 0.08 {
            Phase::Frappe { tir: projet.tir, recul: force * RECUL_MAX, t: 0.0 }
        } else {
            Phase::Preparation { projet, angle, place, t }
        };
    }

    fn bouger(&mut self, dt: f64) {
        self.sale = true;
        self.reste += dt;
        let mut evts = Vec::new();
        while self.reste > 0.0 && self.partie.table.en_mouvement() {
            let pas = self.partie.table.pas(&mut evts);
            self.reste -= pas;
            for (i, b) in self.partie.table.billes.iter().enumerate().filter(|(_, b)| b.en_jeu) {
                self.boules.rouler(i, b.r, b.s, pas);
            }
        }
        // Les chocs les plus forts d'abord ; au-delà de quelques-uns, on n'entend plus la différence.
        let mut chocs: Vec<f64> = Vec::new();
        let mut bande = 0.0_f64;
        for e in &evts {
            self.compte.noter(e);
            match *e {
                Evenement::Choc { force, .. } => chocs.push(force),
                Evenement::Bande { force, .. } => bande = bande.max(force),
                Evenement::Empochee { bille, poche, p, .. } => {
                    self.chutes.push(Chute { bille, poche, p, t: 0.0 });
                    self.audio.poche();
                    vibrer(&self.fenetre, 25);
                }
            }
        }
        chocs.sort_by(|a, b| b.total_cmp(a));
        chocs.iter().take(3).for_each(|&f| self.audio.choc(f));
        self.audio.bande(bande);
        if !self.partie.table.en_mouvement() && self.chutes.is_empty() {
            self.conclure_coup();
        }
    }

    // ----- Dessin -----

    fn redimensionner(&mut self) {
        let (w, h) = match self.canvas.parent_element() {
            Some(p) => (p.client_width() as f64, p.client_height() as f64),
            None => (360.0, 640.0),
        };
        let couchee = self.vue.couchee;
        self.vue = Vue::nouvelle(w.max(160.0), h.max(160.0), self.fenetre.device_pixel_ratio().clamp(1.0, 3.0));
        for c in [&self.canvas, &self.fond] {
            c.set_width((self.vue.w * self.vue.dpr) as u32);
            c.set_height((self.vue.h * self.vue.dpr) as u32);
        }
        rendu::peindre_table(&self.fond_ctx, &self.vue, &mut Rng::new(8));
        self.boules.redimensionner(&self.vue);
        if couchee != self.vue.couchee {
            self.boules.melanger(&self.vue, &mut self.rng);
        }
        self.lacher_geste();
    }

    fn guide(&self) -> Guide {
        let table = &self.partie.table;
        let dir = V2::depuis_angle(self.angle);
        let visee = table.viser(dir);
        let depart = table.billes[0].p;
        let Some(b) = visee.bille else {
            return Guide { depart, arrivee: visee.arrivee, bille: None, blanche: V2::default(), permis: true };
        };
        let p = table.billes[b].p;
        // La bille part dans l'axe des centres ; la blanche garde le reste.
        let n = (p - visee.arrivee).unite();
        let transmis = dir.dot(n).max(0.0);
        let blanche = dir - n * transmis;
        Guide {
            depart,
            arrivee: visee.arrivee,
            bille: Some((p, n * (0.05 + 0.25 * transmis))),
            blanche: blanche * 0.16,
            permis: self.permise(b),
        }
    }

    fn dessiner(&mut self) {
        if !self.sale {
            return;
        }
        self.sale = false;
        let (ctx, vue) = (&self.ctx, &self.vue);
        let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        ctx.clear_rect(0.0, 0.0, vue.w * vue.dpr, vue.h * vue.dpr);
        let _ = ctx.draw_image_with_html_canvas_element(&self.fond, 0.0, 0.0);
        vue.a_plat(ctx);

        for c in &self.chutes {
            let k = c.t / T_CHUTE;
            let p = c.p + (POCHES[c.poche].0 - c.p) * ease(k * 2.0);
            ctx.set_global_alpha(1.0 - ease((k - 0.35) / 0.65));
            self.boules.dessiner(ctx, vue, c.bille, p, 1.0 - 0.35 * ease(k));
        }
        ctx.set_global_alpha(1.0);

        if let Some((c, r)) = self.seance.as_ref().and_then(Seance::zone) {
            rendu::zone(ctx, vue, c, r);
        }

        let table = &self.partie.table;
        let places: Vec<(usize, V2)> = table.billes.iter().enumerate().filter(|(_, b)| b.en_jeu).map(|(i, b)| (i, b.p)).collect();
        for &(_, p) in &places {
            self.boules.dessiner_ombre(ctx, vue, p);
        }

        let blanche = table.billes[0].p;
        let vise = matches!(self.phase, Phase::Visee);
        if vise {
            let age = self.temps - self.debut_tour;
            if age < 2.5 && !self.partie.casse {
                let a = (age * 5.0).sin().abs() * (1.0 - ease((age - 1.9) / 0.6));
                for b in self.a_viser() {
                    let couleur = format!("rgba(255,226,120,{:.2})", a * 0.9);
                    rendu::anneau(ctx, vue, table.billes[b].p, RAYON * 1.28, &couleur, 2.0);
                }
            }
        }
        let montre_guide = vise && !matches!(self.geste, Geste::Placer { .. });
        if montre_guide {
            rendu::dessiner_guide(ctx, vue, &self.guide());
        }
        for &(i, p) in &places {
            self.boules.dessiner(ctx, vue, i, p, 1.0);
        }
        if vise && self.partie.main != Main::Non {
            rendu::fleches(ctx, vue, blanche, (self.temps * 5.0).sin());
        }
        let queue = montre_guide || matches!(self.phase, Phase::Preparation { .. } | Phase::Frappe { .. } | Phase::Reflexion { .. });
        if queue {
            rendu::dessiner_queue(ctx, vue, blanche, self.angle, self.puissance * RECUL_MAX);
        }
        rendu::dessiner_jauge(ctx, vue, self.puissance, vise);
        rendu::dessiner_bouton_effet(ctx, vue, self.effet, vise);
        for c in &self.confettis {
            c.dessiner(ctx, vue);
        }
    }
}

fn sur_clic(doc: &Document, id: &str, jeu: &Rc<RefCell<Jeu>>, action: impl Fn(&mut Jeu) + 'static) -> Result<(), JsValue> {
    let Some(el) = doc.get_element_by_id(id) else { return Ok(()) };
    let j = jeu.clone();
    let cb = Closure::<dyn FnMut()>::new(move || action(&mut j.borrow_mut()));
    el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref())?;
    cb.forget();
    Ok(())
}

/// Écoute un évènement de pointeur ; `action` reçoit la position dans l'élément.
fn sur_pointeur(
    el: &Element,
    nom: &str,
    jeu: &Rc<RefCell<Jeu>>,
    action: impl Fn(&mut Jeu, &PointerEvent, f64, f64) + 'static,
) -> Result<(), JsValue> {
    let (j, cible) = (jeu.clone(), el.clone());
    let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
        e.prevent_default();
        if e.type_() == "pointerdown" {
            // Le geste continue même si le doigt sort de l'élément.
            let _ = cible.set_pointer_capture(e.pointer_id());
        }
        let r = cible.get_bounding_client_rect();
        action(&mut j.borrow_mut(), &e, e.client_x() as f64 - r.left(), e.client_y() as f64 - r.top());
    });
    el.add_event_listener_with_callback(nom, cb.as_ref().unchecked_ref())?;
    cb.forget();
    Ok(())
}

#[wasm_bindgen(start)]
pub fn demarrer() -> Result<(), JsValue> {
    std::panic::set_hook(Box::new(|info| {
        web_sys::console::error_1(&info.to_string().into());
    }));

    let fenetre = web_sys::window().ok_or("pas de fenêtre")?;
    let doc = fenetre.document().ok_or("pas de document")?;
    let canvas: HtmlCanvasElement = doc.get_element_by_id("jeu").ok_or("canvas #jeu manquant")?.dyn_into()?;
    let ctx: CanvasRenderingContext2d = canvas.get_context("2d")?.ok_or("canvas 2d indisponible")?.dyn_into()?;
    let (fond, fond_ctx) = rendu::toile(&doc, 1, 1)?;

    let mut rng = Rng::new(js_sys::Date::now() as u64);
    let partie = Partie::nouvelle(&mut rng, 0);
    let jeu = Rc::new(RefCell::new(Jeu {
        boules: Boules::new(&doc)?,
        fenetre: fenetre.clone(),
        doc: doc.clone(),
        canvas: canvas.clone(),
        ctx,
        fond,
        fond_ctx,
        audio: audio::Audio::new(true),
        rng,
        vue: Vue::nouvelle(360.0, 640.0, 1.0),
        mode: Mode::Ordinateur(Niveau::Facile),
        partie,
        phase: Phase::Menu,
        seance: None,
        etoiles: [0; EXERCICES.len()],
        casseur: 0,
        compte: Compte::default(),
        angle: 0.0,
        puissance: 0.0,
        effet: V2::default(),
        geste: Geste::Aucun,
        pointeur: None,
        chutes: Vec::new(),
        reste: 0.0,
        stats: [(0, 0); 3],
        confettis: Vec::new(),
        pause: false,
        debut_tour: 0.0,
        toast_jusqua: 0.0,
        temps: 0.0,
        sale: true,
    }));

    {
        let mut j = jeu.borrow_mut();
        j.audio.actif = j.lire(CLE_SON).as_deref() != Some("0");
        if let Some(s) = j.lire(CLE_STATS) {
            for (stat, texte) in j.stats.iter_mut().zip(s.split(';')) {
                if let Some((v, p)) = texte.split_once(',') {
                    *stat = (v.parse().unwrap_or(0), p.parse().unwrap_or(0));
                }
            }
        }
        j.lire_etoiles();
        j.creer_exercices();
        j.redimensionner();
        let vue = j.vue;
        let mut rng = Rng::new(js_sys::Date::now() as u64);
        j.boules.melanger(&vue, &mut rng);
        j.ouvrir_menu();
    }

    sur_pointeur(&canvas, "pointerdown", &jeu, |j, e, x, y| j.appuyer(e.pointer_id(), x, y))?;
    sur_pointeur(&canvas, "pointermove", &jeu, |j, e, x, y| j.glisser(e.pointer_id(), x, y))?;
    sur_pointeur(&canvas, "pointerup", &jeu, |j, e, _, _| j.relacher(e.pointer_id()))?;
    sur_pointeur(&canvas, "pointercancel", &jeu, |j, _, _, _| j.lacher_geste())?;

    // Choix de l'effet : on touche ou on glisse sur la grosse blanche.
    if let Some(boule) = doc.get_element_by_id("effet-boule") {
        for nom in ["pointerdown", "pointermove"] {
            let b = boule.clone();
            sur_pointeur(&boule, nom, &jeu, move |j, e, x, y| {
                if e.buttons() != 0 {
                    let r = b.client_width() as f64 / 2.0;
                    j.regler_effet(v2((x - r) / (r * 0.6), (r - y) / (r * 0.6)));
                }
            })?;
        }
    }

    for n in Niveau::TOUS {
        sur_clic(&doc, &format!("btn-niveau-{}", n as usize), &jeu, move |j| j.nouvelle_partie(Mode::Ordinateur(n)))?;
    }
    sur_clic(&doc, "btn-deux", &jeu, |j| j.nouvelle_partie(Mode::ADeux))?;
    for n in 0..EXERCICES.len() {
        sur_clic(&doc, &format!("btn-exercice-{n}"), &jeu, move |j| j.commencer_exercice(n))?;
    }
    sur_clic(&doc, "btn-entrainement", &jeu, Jeu::ouvrir_exercices)?;
    sur_clic(&doc, "btn-exercices-retour", &jeu, Jeu::ouvrir_menu)?;
    sur_clic(&doc, "btn-exercice-suivant", &jeu, Jeu::exercice_suivant)?;
    sur_clic(&doc, "btn-continuer", &jeu, Jeu::continuer)?;
    sur_clic(&doc, "btn-pause", &jeu, Jeu::ouvrir_pause)?;
    sur_clic(&doc, "btn-reprendre", &jeu, Jeu::fermer_pause)?;
    sur_clic(&doc, "btn-recommencer", &jeu, Jeu::rejouer)?;
    sur_clic(&doc, "btn-menu", &jeu, Jeu::changer)?;
    sur_clic(&doc, "btn-son", &jeu, Jeu::basculer_son)?;
    sur_clic(&doc, "btn-rejouer", &jeu, Jeu::rejouer)?;
    sur_clic(&doc, "btn-fin-menu", &jeu, Jeu::changer)?;
    sur_clic(&doc, "btn-effet-centre", &jeu, Jeu::centrer_effet)?;
    sur_clic(&doc, "btn-effet-ok", &jeu, Jeu::fermer_effet)?;

    // Raccourcis clavier (PC).
    {
        let j = jeu.clone();
        let cb = Closure::<dyn FnMut(KeyboardEvent)>::new(move |e: KeyboardEvent| {
            if j.borrow_mut().touche(&e.key(), e.shift_key()) {
                e.prevent_default();
            }
        });
        fenetre.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    // Redimensionnement / rotation.
    {
        let j = jeu.clone();
        let cb = Closure::<dyn FnMut()>::new(move || j.borrow_mut().redimensionner());
        fenetre.add_event_listener_with_callback("resize", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    if let Some(e) = doc.get_element_by_id("chargement") {
        e.remove();
    }

    // Boucle d'animation.
    let boucle: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
    let boucle2 = boucle.clone();
    let mut dernier: Option<f64> = None;
    let fen = fenetre.clone();
    // Option de développement : `?ralenti=6` passe le jeu au ralenti.
    let ralenti: f64 = fenetre
        .location()
        .search()
        .ok()
        .and_then(|q| q.split("ralenti=").nth(1).and_then(|v| v.split('&').next()?.parse().ok()))
        .unwrap_or(1.0_f64)
        .clamp(1.0, 50.0);
    *boucle2.borrow_mut() = Some(Closure::new(move |t_ms: f64| {
        let t = t_ms / 1000.0;
        let dt = dernier.map_or(0.016, |d| (t - d).clamp(0.0, 0.05)) / ralenti;
        dernier = Some(t);
        {
            let mut j = jeu.borrow_mut();
            j.avancer(dt);
            j.dessiner();
        }
        if let Some(cb) = boucle.borrow().as_ref() {
            let _ = fen.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }));
    if let Some(cb) = boucle2.borrow().as_ref() {
        fenetre.request_animation_frame(cb.as_ref().unchecked_ref())?;
    }
    Ok(())
}
