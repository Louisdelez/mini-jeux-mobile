//! Fourmis Gourmandes — des fourmis grignotent une image pixel par pixel.
//! Touche une tuile : elle va dans une case et les fourmis partent croquer
//! les pixels exposés de sa couleur. Il faut tout manger sans remplir les
//! cases de couleurs inaccessibles.
//!
//! Le moteur (logique.rs) est pur ; ce fichier relie le navigateur :
//! boucle d'animation, fourmis, interactions, interface HTML, sauvegarde.

mod audio;
pub mod logique;
pub mod niveaux;
mod rendu;

use std::cell::RefCell;
use std::f64::consts::PI;
use std::rc::Rc;

use logique::{CASES_DEPART, CASES_MAX, Grille, NB_COLONNES, Niveau, Rng};
use rendu::{Rgb, StyleTuile};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{
    CanvasRenderingContext2d, Document, HtmlButtonElement, HtmlCanvasElement, KeyboardEvent,
    PointerEvent, Window,
};

const CLE_NIVEAU: &str = "fourmis-gourmandes/niveau";
const CLE_SON: &str = "fourmis-gourmandes/son";
const CLE_BONUS: &str = "fourmis-gourmandes/bonus";
const CLE_VITESSE: &str = "fourmis-gourmandes/vitesse";
const CLE_SCORE: &str = "fourmis-gourmandes/score";

/// Score : points par pixel croqué, par tuile vidée (× combo) et bilan.
const POINTS_PIXEL: u64 = 10;
const POINTS_TUILE: u64 = 50;
/// Deux tuiles vidées à moins de ce délai (s de jeu) prolongent le combo.
const FENETRE_COMBO: f64 = 1.5;
const COMBO_MAX: u32 = 5;
const POINTS_IMAGE_PAR_PIXEL: u64 = 2;
const POINTS_SANS_BLOCAGE: u64 = 300;
const POINTS_SANS_BONUS: u64 = 300;

/// Bonus : + Case, Pince (prendre n'importe quelle tuile), Renvoyer.
const BONUS_CASE: usize = 0;
const BONUS_PINCE: usize = 1;
const BONUS_RENVOI: usize = 2;
const BONUS_DEPART: [u32; 3] = [2, 2, 2];
const NOMS_BONUS: [&str; 3] = ["+ Case", "Pince", "Renvoi"];

/// Délai entre deux départs de fourmis pour une même case (s).
const CADENCE: f64 = 0.1;
/// Fourmis en route au maximum pour une même case.
const FOURMIS_PAR_CASE: usize = 9;
/// Durée d'un coup de mandibules (s).
const T_CROQUE: f64 = 0.22;

#[derive(Clone, Debug)]
struct TuileJeu {
    id: u32,
    couleur: u8,
    /// Pixels que les fourmis doivent encore aller chercher.
    a_reclamer: u32,
    /// Nombre affiché : pixels pas encore croqués.
    affiche: u32,
    x: f64,
    y: f64,
    /// Petit rebond quand un pixel est croqué / secousse en cas d'erreur.
    rebond: f64,
    secousse: f64,
    arrivee: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Aller,
    Croque(f64),
    Retour,
}

struct Fourmi {
    x: f64,
    y: f64,
    pixel: usize,
    tuile: u32,
    /// Couleur de la tuile qui l'a envoyée (la fourmi en prend la teinte).
    couleur: u8,
    phase: Phase,
    angle: f64,
    pas: f64,
    vitesse: f64,
    /// Point de retour (entrée de la fourmilière, un peu décalée).
    maison: (f64, f64),
    ondulation: f64,
}

/// Texte qui s'envole (« +100 », « Combo ×3 »).
struct TexteFlottant {
    x: f64,
    y: f64,
    texte: String,
    couleur: &'static str,
    taille: f64,
    vie: f64,
    duree: f64,
}

/// 12345 → « 12 345 ».
fn formater(n: u64) -> String {
    let chiffres = n.to_string();
    let mut s = String::new();
    for (i, c) in chiffres.chars().enumerate() {
        if i > 0 && (chiffres.len() - i) % 3 == 0 {
            s.push('\u{202F}');
        }
        s.push(c);
    }
    s
}

struct Miette {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    vie: f64,
    couleur: Rgb,
    taille: f64,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Normal,
    Pince,
    Renvoi,
}

#[derive(Clone, Copy, PartialEq)]
enum Etat {
    EnJeu,
    /// Image entièrement mangée depuis cet instant.
    Gagne(f64),
    Fini,
}

/// Positions calculées à chaque redimensionnement.
#[derive(Clone, Copy, Default)]
struct Geo {
    w: f64,
    h: f64,
    /// Taille d'un pixel de l'image et coin haut-gauche de l'image.
    px: f64,
    ix: f64,
    iy: f64,
    nid_x: f64,
    nid_y: f64,
    nid_r: f64,
    cases_y: f64,
    case_t: f64,
    case_pas: f64,
    col_y0: f64,
    tuile_t: f64,
    col_pas: f64,
    ligne_pas: f64,
    fourmi_t: f64,
}

struct Jeu {
    fenetre: Window,
    doc: Document,
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    apercu: Option<(HtmlCanvasElement, CanvasRenderingContext2d)>,
    audio: audio::Audio,
    rng: Rng,

    niveau: Niveau,
    grille: Grille,
    /// Instant où chaque pixel a été croqué (négatif : encore là).
    croque: Vec<f64>,
    couleurs: Vec<Rgb>,
    colonnes: Vec<Vec<TuileJeu>>,
    cases: Vec<Option<TuileJeu>>,
    minuteurs: Vec<f64>,
    partantes: Vec<(TuileJeu, f64)>,
    fourmis: Vec<Fourmi>,
    miettes: Vec<Miette>,
    prochain_id: u32,

    bonus: [u32; 3],
    /// La fenêtre « Plus de place » est affichée.
    bloque_visible: bool,
    mode: Mode,
    etat: Etat,
    pause: bool,
    rapide: bool,
    dernier_croque_son: f64,
    toast_jusqua: f64,

    /// Score total des niveaux réussis (sauvegardé).
    score_total: u64,
    /// Points gagnés dans le niveau en cours.
    points_niveau: u64,
    score_affiche: f64,
    score_ecrit: u64,
    combo: u32,
    /// Temps de jeu (accéléré par ×2) et instant de la dernière tuile vidée.
    temps_jeu: f64,
    dernier_fini: f64,
    a_bloque: bool,
    bonus_utilise: bool,
    textes: Vec<TexteFlottant>,

    geo: Geo,
    dpr: f64,
    temps: f64,
    /// Touffes d'herbe du décor : (x, y, taille) en fractions de l'écran.
    herbe: Vec<(f64, f64, f64)>,
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

impl Jeu {
    // ---------- Navigateur ----------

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

    fn element(&self, id: &str) -> Option<web_sys::Element> {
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

    fn bouton_actif(&self, id: &str, actif: bool) {
        if let Some(b) = self.element(id).and_then(|e| e.dyn_into::<HtmlButtonElement>().ok()) {
            b.set_disabled(!actif);
        }
    }

    fn toast(&mut self, message: &str) {
        self.texte("toast", message);
        self.classe("toast", "visible", true);
        self.toast_jusqua = self.temps + 2.4;
    }

    fn masquer_bloque(&mut self) {
        self.bloque_visible = false;
        self.classe("bloque", "visible", false);
    }

    fn sauver_bonus(&self) {
        let s = self.bonus.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
        self.ecrire(CLE_BONUS, &s);
    }

    fn maj_interface(&self) {
        self.texte("niveau", &self.niveau.numero.to_string());
        self.texte("nom-image", self.niveau.image.nom);
        for (i, id) in ["nb-case", "nb-pince", "nb-renvoi"].iter().enumerate() {
            self.texte(id, &self.bonus[i].to_string());
        }
        let jouable = self.etat == Etat::EnJeu;
        self.bouton_actif("btn-case", jouable && self.bonus[BONUS_CASE] > 0 && self.cases.len() < CASES_MAX);
        self.bouton_actif("btn-pince", jouable && self.bonus[BONUS_PINCE] > 0);
        self.bouton_actif("btn-renvoi", jouable && self.bonus[BONUS_RENVOI] > 0);
        self.classe("btn-pince", "arme", self.mode == Mode::Pince);
        self.classe("btn-renvoi", "arme", self.mode == Mode::Renvoi);
        self.classe("btn-vitesse", "actif", self.rapide);
        self.classe("btn-son", "coupe", !self.audio.actif);
        let consigne = match self.mode {
            Mode::Pince => "Touche n'importe quelle tuile pour la prendre",
            Mode::Renvoi => "Touche une tuile dans une case pour la renvoyer",
            Mode::Normal => "",
        };
        self.texte("consigne", consigne);
        self.classe("consigne", "visible", self.mode != Mode::Normal);
    }

    // ---------- Niveaux ----------

    fn charger_niveau(&mut self, numero: u32) {
        let niveau = logique::generer(numero);
        self.grille = Grille::new(&niveau.image);
        self.croque = vec![-1.0; niveau.image.l * niveau.image.h];
        self.couleurs = niveau.image.palette.clone();
        self.prochain_id = 0;
        let colonnes: Vec<Vec<TuileJeu>> = niveau
            .colonnes
            .iter()
            .map(|col| {
                col.iter()
                    .map(|t| {
                        self.prochain_id += 1;
                        TuileJeu {
                            id: self.prochain_id,
                            couleur: t.couleur,
                            a_reclamer: t.nombre,
                            affiche: t.nombre,
                            x: 0.0,
                            y: 0.0,
                            rebond: 0.0,
                            secousse: 0.0,
                            arrivee: false,
                        }
                    })
                    .collect()
            })
            .collect();
        self.colonnes = colonnes;
        self.niveau = niveau;
        self.cases = vec![None; CASES_DEPART];
        self.minuteurs = vec![0.0; CASES_DEPART];
        self.partantes.clear();
        self.fourmis.clear();
        self.miettes.clear();
        self.bloque_visible = false;
        self.points_niveau = 0;
        self.score_affiche = self.score_total as f64;
        self.combo = 0;
        self.temps_jeu = 0.0;
        self.dernier_fini = -100.0;
        self.a_bloque = false;
        self.bonus_utilise = false;
        self.textes.clear();
        self.mode = Mode::Normal;
        self.etat = Etat::EnJeu;
        self.pause = false;
        self.ecrire(CLE_NIVEAU, &numero.to_string());
        self.classe("victoire", "visible", false);
        self.masquer_bloque();
        self.classe("pause", "visible", false);
        self.disposer();
        // Les tuiles démarrent à leur place, en glissant depuis le bas.
        let g = self.geo;
        for (c, col) in self.colonnes.iter_mut().enumerate() {
            for (r, t) in col.iter_mut().enumerate() {
                let (x, y) = position_colonne(&g, c, r);
                t.x = x;
                t.y = y + g.h * 0.5 + r as f64 * 20.0;
            }
        }
        self.maj_interface();
    }

    fn recommencer(&mut self) {
        let n = self.niveau.numero;
        self.charger_niveau(n);
    }

    fn niveau_suivant(&mut self) {
        let n = self.niveau.numero + 1;
        self.charger_niveau(n);
    }

    // ---------- Mise en page ----------

    fn redimensionner(&mut self) {
        let parent = self.canvas.parent_element();
        let (w, h) = parent
            .map(|p| (p.client_width() as f64, p.client_height() as f64))
            .unwrap_or((360.0, 640.0));
        self.dpr = self.fenetre.device_pixel_ratio().clamp(1.0, 3.0);
        self.canvas.set_width((w * self.dpr).round() as u32);
        self.canvas.set_height((h * self.dpr).round() as u32);
        self.geo.w = w;
        self.geo.h = h;
        self.disposer();
    }

    fn disposer(&mut self) {
        let (w, h) = (self.geo.w.max(200.0), self.geo.h.max(300.0));
        let (il, ih) = (self.niveau.image.l.max(1) as f64, self.niveau.image.h.max(1) as f64);
        let n_cases = self.cases.len().max(1) as f64;

        let tuile_t = ((w - 32.0) / 4.0 * 0.74).min(66.0).min(h * 0.085);
        let col_pas = tuile_t * 1.26;
        let ligne_pas = tuile_t * 1.24;
        let case_pas = ((w - 20.0) / n_cases).min(tuile_t * 1.22);
        let case_t = case_pas * 0.8;
        // Hauteurs : image, fourmilière, cases, au moins 2,6 rangées de tuiles.
        let bas = tuile_t + ligne_pas * 1.6 + 8.0;
        let milieu = 56.0 + case_t + 30.0;
        let place = (h - bas - milieu - 16.0).max(80.0);
        let px = ((w - 28.0) / il).min(place / ih).max(2.0);
        let px = if px > 6.0 { px.floor() } else { px };
        let ix = ((w - px * il) / 2.0).round();
        // Espace restant réparti entre le haut et les colonnes.
        let libre = (place - px * ih).max(0.0);
        let iy = 12.0 + libre * 0.25;
        let nid_r = (tuile_t * 0.42).clamp(16.0, 26.0);
        let nid_y = iy + px * ih + 14.0 + nid_r + libre * 0.15;
        let cases_y = nid_y + nid_r * 0.4 + 14.0 + case_t / 2.0;
        let col_y0 = cases_y + case_t / 2.0 + 26.0 + tuile_t / 2.0 + libre * 0.1;
        self.geo = Geo {
            w,
            h,
            px,
            ix,
            iy,
            nid_x: w / 2.0,
            nid_y,
            nid_r,
            cases_y,
            case_t,
            case_pas,
            col_y0,
            tuile_t,
            col_pas,
            ligne_pas,
            fourmi_t: (px * 1.7).clamp(11.0, 18.0),
        };
    }

    fn position_case(&self, i: usize) -> (f64, f64) {
        let g = &self.geo;
        let n = self.cases.len() as f64;
        (g.w / 2.0 + (i as f64 - (n - 1.0) / 2.0) * g.case_pas, g.cases_y)
    }

    fn centre_pixel(&self, i: usize) -> (f64, f64) {
        let l = self.niveau.image.l;
        let g = &self.geo;
        (g.ix + ((i % l) as f64 + 0.5) * g.px, g.iy + ((i / l) as f64 + 0.5) * g.px)
    }

    // ---------- Interactions ----------

    fn toucher(&mut self, x: f64, y: f64) {
        self.audio.activer();
        if self.pause || matches!(self.etat, Etat::Gagne(_) | Etat::Fini) {
            return;
        }
        let g = self.geo;
        if self.mode == Mode::Renvoi {
            for i in 0..self.cases.len() {
                let (cx, cy) = self.position_case(i);
                if self.cases[i].is_some() && (x - cx).abs() < g.case_pas / 2.0 && (y - cy).abs() < g.case_t * 0.75 {
                    self.renvoyer(i);
                    return;
                }
            }
            self.mode = Mode::Normal;
            self.maj_interface();
            return;
        }
        for c in 0..NB_COLONNES {
            let n = self.colonnes[c].len();
            let rangs = if self.mode == Mode::Pince { n } else { n.min(1) };
            for r in 0..rangs {
                let (cx, cy) = position_colonne(&g, c, r);
                if (x - cx).abs() < g.col_pas / 2.0 && (y - cy).abs() < g.ligne_pas / 2.0 {
                    self.prendre(c, r);
                    return;
                }
            }
        }
        if self.mode == Mode::Pince {
            self.mode = Mode::Normal;
            self.maj_interface();
        }
    }

    /// Met la tuile (colonne c, rang r) dans la première case libre.
    fn prendre(&mut self, c: usize, r: usize) {
        if r >= self.colonnes[c].len() {
            return;
        }
        let Some(libre) = self.cases.iter().position(Option::is_none) else {
            self.colonnes[c][r].secousse = 1.0;
            self.audio.erreur();
            self.toast("Toutes les cases sont pleines !");
            return;
        };
        if r > 0 {
            // Pince : on consomme le bonus.
            self.bonus[BONUS_PINCE] = self.bonus[BONUS_PINCE].saturating_sub(1);
            self.bonus_utilise = true;
            self.sauver_bonus();
            self.audio.bonus();
        }
        self.mode = Mode::Normal;
        let mut t = self.colonnes[c].remove(r);
        t.arrivee = false;
        self.cases[libre] = Some(t);
        self.minuteurs[libre] = 0.0;
        self.audio.poser();
        self.masquer_bloque();
        self.maj_interface();
    }

    fn renvoyer(&mut self, i: usize) {
        let Some(t) = self.cases[i].take() else { return };
        if t.a_reclamer == 0 {
            self.cases[i] = Some(t);
            self.toast("Les fourmis ont presque fini cette tuile !");
            return;
        }
        self.bonus[BONUS_RENVOI] = self.bonus[BONUS_RENVOI].saturating_sub(1);
        self.bonus_utilise = true;
        self.sauver_bonus();
        // Les fourmis déjà parties terminent leur trajet sans compter.
        self.fourmis.iter_mut().filter(|f| f.tuile == t.id).for_each(|f| f.tuile = 0);
        self.prochain_id += 1;
        let neuve = TuileJeu { id: self.prochain_id, affiche: t.a_reclamer, ..t };
        // Elle revient en tête de la colonne la plus courte.
        let c = (0..NB_COLONNES).min_by_key(|&c| self.colonnes[c].len()).unwrap_or(0);
        self.colonnes[c].insert(0, neuve);
        self.mode = Mode::Normal;
        self.masquer_bloque();
        self.audio.bonus();
        self.maj_interface();
    }

    fn bonus_case(&mut self) {
        if self.bonus[BONUS_CASE] == 0 || self.cases.len() >= CASES_MAX {
            return;
        }
        self.audio.activer();
        self.bonus[BONUS_CASE] -= 1;
        self.bonus_utilise = true;
        self.sauver_bonus();
        self.cases.push(None);
        self.minuteurs.push(0.0);
        self.disposer();
        for i in 0..self.cases.len() {
            if let Some(t) = &mut self.cases[i] {
                t.arrivee = false;
            }
        }
        self.masquer_bloque();
        self.audio.bonus();
        self.maj_interface();
    }

    fn bonus_pince(&mut self) {
        self.audio.activer();
        self.masquer_bloque();
        self.mode = if self.mode == Mode::Pince || self.bonus[BONUS_PINCE] == 0 { Mode::Normal } else { Mode::Pince };
        self.maj_interface();
    }

    fn bonus_renvoi(&mut self) {
        self.audio.activer();
        self.masquer_bloque();
        self.mode = if self.mode == Mode::Renvoi || self.bonus[BONUS_RENVOI] == 0 { Mode::Normal } else { Mode::Renvoi };
        self.maj_interface();
    }

    fn basculer_vitesse(&mut self) {
        self.rapide = !self.rapide;
        self.ecrire(CLE_VITESSE, if self.rapide { "2" } else { "1" });
        self.maj_interface();
    }

    fn basculer_son(&mut self) {
        self.audio.activer();
        self.audio.actif = !self.audio.actif;
        self.ecrire(CLE_SON, if self.audio.actif { "1" } else { "0" });
        self.maj_interface();
    }

    fn ouvrir_pause(&mut self) {
        if matches!(self.etat, Etat::Gagne(_) | Etat::Fini) {
            return;
        }
        self.pause = true;
        self.classe("pause", "visible", true);
    }

    fn fermer_pause(&mut self) {
        self.pause = false;
        self.classe("pause", "visible", false);
    }

    fn recommencer_depuis_menu(&mut self) {
        self.recommencer();
    }

    // ---------- Simulation ----------

    fn avancer(&mut self, dt_reel: f64) {
        self.temps += dt_reel;
        if self.toast_jusqua > 0.0 && self.temps > self.toast_jusqua {
            self.toast_jusqua = 0.0;
            self.classe("toast", "visible", false);
        }
        if self.pause {
            return;
        }
        let dt = if self.rapide { dt_reel * 2.0 } else { dt_reel };
        self.temps_jeu += dt;
        let g = self.geo;

        // Tuiles des colonnes et des cases : glissement vers leur place.
        let k = 1.0 - (-16.0 * dt_reel).exp();
        for c in 0..NB_COLONNES {
            for r in 0..self.colonnes[c].len() {
                let (x, y) = position_colonne(&g, c, r);
                let t = &mut self.colonnes[c][r];
                t.x = lerp(t.x, x, k);
                t.y = lerp(t.y, y, k);
                t.secousse = (t.secousse - dt_reel * 3.0).max(0.0);
            }
        }
        for i in 0..self.cases.len() {
            let (x, y) = self.position_case(i);
            if let Some(t) = &mut self.cases[i] {
                t.x = lerp(t.x, x, k * 0.9);
                t.y = lerp(t.y, y, k * 0.9);
                t.rebond = (t.rebond - dt_reel * 5.0).max(0.0);
                if (t.x - x).abs() < 3.0 && (t.y - y).abs() < 3.0 {
                    t.arrivee = true;
                }
            }
        }
        for p in &mut self.partantes {
            p.1 += dt_reel;
        }
        self.partantes.retain(|p| p.1 < 0.4);

        // Départ des fourmis.
        for i in 0..self.cases.len() {
            let Some(t) = &self.cases[i] else { continue };
            if !t.arrivee || t.a_reclamer == 0 {
                continue;
            }
            self.minuteurs[i] += dt;
            if self.minuteurs[i] < CADENCE {
                continue;
            }
            let id = t.id;
            let couleur = t.couleur;
            let en_route = self.fourmis.iter().filter(|f| f.tuile == id && f.phase == Phase::Aller).count();
            if en_route >= FOURMIS_PAR_CASE {
                continue;
            }
            let Some(p) = self.grille.cible(couleur) else { continue };
            self.minuteurs[i] = 0.0;
            self.grille.manger(p);
            if let Some(t) = &mut self.cases[i] {
                t.a_reclamer -= 1;
            }
            let a = self.rng.reel() * 2.0 * PI;
            let d = self.rng.reel() * g.nid_r * 0.25;
            let (hx, hy) = (g.nid_x + a.cos() * d, g.nid_y - g.nid_r * 0.38 + a.sin() * d * 0.4);
            self.fourmis.push(Fourmi {
                x: hx,
                y: hy,
                pixel: p,
                tuile: id,
                couleur,
                phase: Phase::Aller,
                angle: -PI / 2.0,
                pas: self.rng.reel() * 6.0,
                vitesse: (g.h * 0.34).max(150.0) * (0.85 + self.rng.reel() * 0.3),
                maison: (hx, hy),
                ondulation: self.rng.reel() * 6.0,
            });
        }

        // Fourmis.
        let mut croques: Vec<(usize, u32)> = Vec::new();
        for f in &mut self.fourmis {
            match f.phase {
                Phase::Aller | Phase::Retour => {
                    let (tx, ty) = if f.phase == Phase::Aller {
                        let l = self.niveau.image.l;
                        (g.ix + ((f.pixel % l) as f64 + 0.5) * g.px, g.iy + ((f.pixel / l) as f64 + 0.5) * g.px)
                    } else {
                        f.maison
                    };
                    let (dx, dy) = (tx - f.x, ty - f.y);
                    let dist = (dx * dx + dy * dy).sqrt();
                    let pas = f.vitesse * dt;
                    f.pas += dt * 26.0;
                    if dist <= pas.max(0.5) {
                        f.x = tx;
                        f.y = ty;
                        if f.phase == Phase::Aller {
                            f.phase = Phase::Croque(0.0);
                            croques.push((f.pixel, f.tuile));
                        } else {
                            f.vitesse = -1.0; // rentrée : à supprimer
                        }
                    } else {
                        let cible = dy.atan2(dx) + (f.pas * 0.15 + f.ondulation).sin() * 0.18;
                        let mut da = cible - f.angle;
                        while da > PI {
                            da -= 2.0 * PI;
                        }
                        while da < -PI {
                            da += 2.0 * PI;
                        }
                        f.angle += da * (1.0 - (-14.0 * dt).exp());
                        let dir = dy.atan2(dx);
                        f.x += dir.cos() * pas;
                        f.y += dir.sin() * pas;
                    }
                }
                Phase::Croque(t) => {
                    let t = t + dt;
                    f.pas += dt * 8.0;
                    f.phase = if t >= T_CROQUE { Phase::Retour } else { Phase::Croque(t) };
                }
            }
        }
        self.fourmis.retain(|f| f.vitesse >= 0.0);

        for (p, tuile) in croques {
            self.croque[p] = self.temps;
            let (x, y) = self.centre_pixel(p);
            let c = self.couleurs[self.grille.couleur[p] as usize];
            for _ in 0..3 {
                let a = self.rng.reel() * 2.0 * PI;
                let v = 20.0 + self.rng.reel() * 50.0;
                self.miettes.push(Miette {
                    x,
                    y,
                    vx: a.cos() * v,
                    vy: a.sin() * v - 20.0,
                    vie: 0.35 + self.rng.reel() * 0.2,
                    couleur: c,
                    taille: (g.px * 0.3).clamp(1.5, 4.0),
                });
            }
            if self.temps - self.dernier_croque_son > 0.045 {
                self.dernier_croque_son = self.temps;
                self.audio.croque(self.rng.reel() * 200.0);
            }
            self.points_niveau += POINTS_PIXEL;
            if let Some(i) = self.cases.iter().position(|t| t.as_ref().is_some_and(|t| t.id == tuile)) {
                let mut fini = false;
                if let Some(t) = &mut self.cases[i] {
                    t.affiche = t.affiche.saturating_sub(1);
                    t.rebond = 1.0;
                    fini = t.affiche == 0 && t.a_reclamer == 0;
                }
                if fini {
                    if let Some(t) = self.cases[i].take() {
                        let (x, y) = (t.x, t.y);
                        self.partantes.push((t, 0.0));
                        self.tuile_videe(x, y);
                    }
                    self.audio.tuile_finie();
                }
            }
        }

        for m in &mut self.miettes {
            m.x += m.vx * dt;
            m.y += m.vy * dt;
            m.vy += 160.0 * dt;
            m.vie -= dt;
        }
        self.miettes.retain(|m| m.vie > 0.0);
        for t in &mut self.textes {
            t.vie += dt_reel;
            t.y -= 38.0 * dt_reel;
        }
        self.textes.retain(|t| t.vie < t.duree);
        self.animer_score(dt_reel);

        self.verifier_fin();
    }

    fn verifier_fin(&mut self) {
        match self.etat {
            Etat::EnJeu => {
                if self.grille.restants() == 0 && self.fourmis.is_empty() {
                    self.etat = Etat::Gagne(self.temps);
                    self.mode = Mode::Normal;
                    self.audio.victoire();
                    self.feu_de_miettes();
                    self.maj_interface();
                    return;
                }
                let plein = self.cases.iter().all(Option::is_some);
                let calme = self.fourmis.is_empty() && self.cases.iter().flatten().all(|t| t.arrivee);
                let possible = self
                    .cases
                    .iter()
                    .flatten()
                    .any(|t| t.a_reclamer > 0 && self.grille.cible(t.couleur).is_some());
                let coince = plein && calme && !possible;
                if !coince && self.bloque_visible {
                    self.masquer_bloque();
                }
                if coince && self.mode == Mode::Normal && !self.bloque_visible {
                    self.bloque_visible = true;
                    self.a_bloque = true;
                    self.audio.bloque();
                    self.texte("bloque-renvoi-nb", &self.bonus[BONUS_RENVOI].to_string());
                    self.texte("bloque-case-nb", &self.bonus[BONUS_CASE].to_string());
                    self.bouton_actif("bloque-renvoi", self.bonus[BONUS_RENVOI] > 0);
                    self.bouton_actif("bloque-case", self.bonus[BONUS_CASE] > 0 && self.cases.len() < CASES_MAX);
                    self.classe("bloque", "visible", true);
                    self.maj_interface();
                }
            }
            Etat::Gagne(depuis) if self.temps - depuis > 1.1 => {
                self.etat = Etat::Fini;
                self.afficher_victoire();
            }
            _ => {}
        }
    }

    /// Une tuile vient d'être vidée en (x, y) : points × combo.
    fn tuile_videe(&mut self, x: f64, y: f64) {
        self.combo = if self.temps_jeu - self.dernier_fini <= FENETRE_COMBO { (self.combo + 1).min(COMBO_MAX) } else { 1 };
        self.dernier_fini = self.temps_jeu;
        let points = POINTS_TUILE * self.combo as u64;
        self.points_niveau += points;
        let t = self.geo.case_t;
        self.textes.push(TexteFlottant {
            x,
            y: y - t * 0.7,
            texte: format!("+{points}"),
            couleur: "#ffe14d",
            taille: (t * 0.36).max(16.0),
            vie: 0.0,
            duree: 1.1,
        });
        if self.combo >= 2 {
            self.textes.push(TexteFlottant {
                x,
                y: y - t * 1.15,
                texte: format!("Combo ×{}", self.combo),
                couleur: "#ffffff",
                taille: (t * 0.3).max(14.0),
                vie: 0.0,
                duree: 1.3,
            });
        }
    }

    /// Le compteur du haut rattrape le score réel en douceur.
    fn animer_score(&mut self, dt: f64) {
        let cible = (self.score_total + self.points_niveau) as f64;
        if self.score_affiche < cible {
            let pas = ((cible - self.score_affiche) * 8.0 * dt).max(60.0 * dt);
            self.score_affiche = (self.score_affiche + pas).min(cible);
        } else {
            self.score_affiche = cible;
        }
        let n = self.score_affiche.round() as u64;
        if n != self.score_ecrit {
            self.score_ecrit = n;
            self.texte("score", &formater(n));
        }
    }

    fn feu_de_miettes(&mut self) {
        let g = self.geo;
        let (l, h) = (self.niveau.image.l as f64, self.niveau.image.h as f64);
        let (cx, cy) = (g.ix + l * g.px / 2.0, g.iy + h * g.px / 2.0);
        for _ in 0..90 {
            let c = self.couleurs[self.rng.entier(self.couleurs.len())];
            let a = self.rng.reel() * 2.0 * PI;
            let v = 80.0 + self.rng.reel() * 260.0;
            self.miettes.push(Miette {
                x: cx,
                y: cy,
                vx: a.cos() * v,
                vy: a.sin() * v - 120.0,
                vie: 0.8 + self.rng.reel() * 0.8,
                couleur: c,
                taille: 3.0 + self.rng.reel() * 4.0,
            });
        }
    }

    fn afficher_victoire(&mut self) {
        // Un bonus gagné à chaque niveau, à tour de rôle.
        let gagne = (self.niveau.numero as usize + 1) % 3;
        self.bonus[gagne] += 1;
        self.sauver_bonus();
        self.ecrire(CLE_NIVEAU, &(self.niveau.numero + 1).to_string());

        // Bilan du niveau.
        let pixels = (self.niveau.image.l * self.niveau.image.h) as u64;
        let lignes: [(&str, Option<u64>); 4] = [
            ("Grignotage et combos", Some(self.points_niveau)),
            ("Image dévorée", Some(pixels * POINTS_IMAGE_PAR_PIXEL)),
            ("Sans blocage", (!self.a_bloque).then_some(POINTS_SANS_BLOCAGE)),
            ("Sans bonus", (!self.bonus_utilise).then_some(POINTS_SANS_BONUS)),
        ];
        let gain: u64 = lignes.iter().filter_map(|l| l.1).sum();
        let etoiles = 3 - self.a_bloque as u32 - self.bonus_utilise as u32;
        if let Some(ul) = self.element("bilan") {
            ul.set_inner_html("");
            for (nom, points) in lignes {
                if let Ok(li) = self.doc.create_element("li") {
                    let _ = li.class_list().toggle_with_force("rate", points.is_none());
                    let span = self.doc.create_element("span").ok();
                    let b = self.doc.create_element("b").ok();
                    if let (Some(span), Some(b)) = (span, b) {
                        span.set_text_content(Some(nom));
                        b.set_text_content(Some(&points.map_or("—".to_string(), |p| format!("+{}", formater(p)))));
                        let _ = li.append_child(&span);
                        let _ = li.append_child(&b);
                    }
                    let _ = ul.append_child(&li);
                }
            }
        }
        for k in 0..3 {
            self.classe(&format!("etoile-{k}"), "allumee", (k as u32) < etoiles);
        }
        self.score_total += gain;
        self.points_niveau = 0;
        self.ecrire(CLE_SCORE, &self.score_total.to_string());
        self.texte("victoire-points", &formater(gain));
        self.texte("victoire-score", &formater(self.score_total));

        self.texte("victoire-nom", self.niveau.image.nom);
        self.texte("victoire-niveau", &self.niveau.numero.to_string());
        self.texte("victoire-bonus", NOMS_BONUS[gagne]);
        self.dessiner_apercu();
        self.classe("victoire", "visible", true);
        self.maj_interface();
    }

    /// Miniature de l'image dévorée, dans la carte de victoire.
    fn dessiner_apercu(&self) {
        let Some((canvas, ctx)) = &self.apercu else { return };
        let img = &self.niveau.image;
        let p = (160.0 / img.l as f64).min(100.0 / img.h as f64).floor().max(2.0);
        canvas.set_width((img.l as f64 * p) as u32);
        canvas.set_height((img.h as f64 * p) as u32);
        for (i, &c) in img.pixels.iter().enumerate() {
            ctx.set_fill_style_str(&rendu::css(img.palette[c as usize], 1.0, 1.0));
            ctx.fill_rect((i % img.l) as f64 * p, (i / img.l) as f64 * p, p, p);
        }
    }

    // ---------- Dessin ----------

    fn dessiner(&self) {
        let ctx = &self.ctx;
        let g = &self.geo;
        let _ = ctx.set_transform(self.dpr, 0.0, 0.0, self.dpr, 0.0, 0.0);
        ctx.clear_rect(0.0, 0.0, g.w, g.h);

        // Touffes d'herbe.
        ctx.set_stroke_style_str("rgba(40,110,30,0.35)");
        ctx.set_line_width(2.0);
        ctx.set_line_cap("round");
        for &(fx, fy, s) in &self.herbe {
            let (x, y) = (fx * g.w, fy * g.h);
            ctx.begin_path();
            for k in -1..=1 {
                ctx.move_to(x + k as f64 * s * 0.4, y);
                ctx.line_to(x + k as f64 * s * 0.8, y - s * (1.0 - 0.25 * (k as f64).abs()));
            }
            ctx.stroke();
        }

        self.dessiner_image();
        rendu::fourmiliere(ctx, g.nid_x, g.nid_y, g.nid_r);
        self.dessiner_cases();
        self.dessiner_colonnes();

        // Fourmis qui rentrent sous celles qui partent.
        for f in &self.fourmis {
            let miette = match f.phase {
                Phase::Retour => Some(self.couleurs[self.grille.couleur[f.pixel] as usize]),
                _ => None,
            };
            let (x, y) = (f.x, f.y);
            // Disparaît en entrant dans le trou.
            let alpha = if f.phase == Phase::Retour {
                let d = ((x - f.maison.0).powi(2) + (y - f.maison.1).powi(2)).sqrt();
                (d / (g.nid_r * 0.8)).clamp(0.0, 1.0)
            } else {
                let d = ((x - f.maison.0).powi(2) + (y - f.maison.1).powi(2)).sqrt();
                (d / (g.nid_r * 0.5)).clamp(0.0, 1.0)
            };
            let mord = if let Phase::Croque(t) = f.phase { (t * 40.0).sin() * 0.6 } else { 0.0 };
            let teinte = self.couleurs[f.couleur as usize];
            rendu::fourmi(ctx, x, y, f.angle, g.fourmi_t, f.pas + mord, teinte, miette, alpha);
        }

        for m in &self.miettes {
            ctx.set_fill_style_str(&rendu::css(m.couleur, 1.0, (m.vie * 3.0).min(1.0)));
            ctx.fill_rect(m.x - m.taille / 2.0, m.y - m.taille / 2.0, m.taille, m.taille);
        }

        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");
        ctx.set_line_join("round");
        for t in &self.textes {
            let k = t.vie / t.duree;
            let alpha = if k < 0.7 { 1.0 } else { 1.0 - (k - 0.7) / 0.3 };
            let echelle = if k < 0.15 { 0.6 + k / 0.15 * 0.4 } else { 1.0 };
            ctx.set_global_alpha(alpha.clamp(0.0, 1.0));
            ctx.set_font(&format!("900 {:.1}px system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif", t.taille * echelle));
            ctx.set_line_width(t.taille * 0.22);
            ctx.set_stroke_style_str("rgba(60,30,10,0.9)");
            let _ = ctx.stroke_text(&t.texte, t.x, t.y);
            ctx.set_fill_style_str(t.couleur);
            let _ = ctx.fill_text(&t.texte, t.x, t.y);
        }
        ctx.set_global_alpha(1.0);
    }

    fn dessiner_image(&self) {
        let ctx = &self.ctx;
        let g = &self.geo;
        let img = &self.niveau.image;
        let (w, h) = (img.l as f64 * g.px, img.h as f64 * g.px);
        // Planche de pique-nique sous l'image.
        let bord = (g.px * 0.9).clamp(6.0, 12.0);
        ctx.set_fill_style_str("rgba(20,50,10,0.3)");
        rendu::rond_rect(ctx, g.ix - bord + 3.0, g.iy - bord + 6.0, w + 2.0 * bord, h + 2.0 * bord, bord * 1.4);
        ctx.fill();
        ctx.set_fill_style_str("#c98b52");
        rendu::rond_rect(ctx, g.ix - bord, g.iy - bord, w + 2.0 * bord, h + 2.0 * bord, bord * 1.4);
        ctx.fill();
        // Fond sombre : il apparaît dans les joints entre les pixels et là
        // où l'image a été mangée.
        ctx.set_fill_style_str("#5e3a1f");
        ctx.fill_rect(g.ix, g.iy, w, h);
        // Espace autour de chaque pixel, comme des perles posées sur un plateau.
        let joint = (g.px * 0.14).clamp(1.0, 3.0);
        let cote = g.px - joint;
        let coin = |i: usize| {
            let (x, y) = ((i % img.l) as f64, (i / img.l) as f64);
            (g.ix + x * g.px + joint / 2.0, g.iy + y * g.px + joint / 2.0)
        };
        // Emplacements vides (pixels mangés) : un creux discret.
        ctx.set_fill_style_str("rgba(255,225,180,0.10)");
        ctx.begin_path();
        for i in 0..self.croque.len() {
            if self.croque[i] >= 0.0 {
                let (x, y) = coin(i);
                rendu::ajouter_rond_rect(ctx, x, y, cote, cote, cote * 0.24);
            }
        }
        ctx.fill();
        // Taille de chaque pixel restant (rétrécit quand il est croqué).
        let taille: Vec<f64> = self
            .croque
            .iter()
            .map(|&t| if t < 0.0 { cote } else { cote * (1.0 - (self.temps - t) / 0.2).max(0.0) })
            .collect();
        // Pixels encore là, couleur par couleur, aux coins arrondis.
        let arrondi = 0.24;
        for (c, &rgb) in self.couleurs.iter().enumerate() {
            ctx.set_fill_style_str(&rendu::css(rgb, 1.0, 1.0));
            ctx.begin_path();
            for i in 0..self.croque.len() {
                let s = taille[i];
                if self.grille.couleur[i] as usize != c || s <= 0.0 {
                    continue;
                }
                let (x, y) = coin(i);
                let d = (cote - s) / 2.0;
                rendu::ajouter_rond_rect(ctx, x + d, y + d, s, s, s * arrondi);
            }
            ctx.fill();
        }
        // Relief de chaque pixel : reflet en haut, ombre en bas.
        if cote >= 5.0 {
            for (style, haut) in [("rgba(255,255,255,0.30)", true), ("rgba(0,0,0,0.16)", false)] {
                ctx.set_fill_style_str(style);
                ctx.begin_path();
                for i in 0..self.croque.len() {
                    let s = taille[i];
                    if s <= 0.0 {
                        continue;
                    }
                    let (x, y) = coin(i);
                    let d = (cote - s) / 2.0;
                    let (bx, bw, bh) = (x + d + s * 0.14, s * 0.72, s * 0.17);
                    let by = if haut { y + d + s * 0.1 } else { y + d + s * 0.76 };
                    rendu::ajouter_rond_rect(ctx, bx, by, bw, bh, bh / 2.0);
                }
                ctx.fill();
            }
        }
    }

    fn dessiner_cases(&self) {
        let ctx = &self.ctx;
        let g = &self.geo;
        let n = self.cases.len();
        let (x0, _) = self.position_case(0);
        let (x1, _) = self.position_case(n - 1);
        let marge = (g.case_pas - g.case_t) / 2.0 + 6.0;
        // Plateau en bois.
        let (bx, by, bw, bh) = (
            x0 - g.case_t / 2.0 - marge,
            g.cases_y - g.case_t / 2.0 - 9.0,
            x1 - x0 + g.case_t + 2.0 * marge,
            g.case_t + 26.0,
        );
        ctx.set_fill_style_str("rgba(20,50,10,0.3)");
        rendu::rond_rect(ctx, bx + 2.0, by + 6.0, bw, bh, 16.0);
        ctx.fill();
        ctx.set_fill_style_str("#a8703f");
        rendu::rond_rect(ctx, bx, by, bw, bh, 16.0);
        ctx.fill();
        ctx.set_fill_style_str("#bf8551");
        rendu::rond_rect(ctx, bx, by, bw, bh - 6.0, 16.0);
        ctx.fill();
        for i in 0..n {
            let (cx, cy) = self.position_case(i);
            ctx.set_fill_style_str("#7d4f2a");
            rendu::rond_rect(ctx, cx - g.case_t / 2.0, cy - g.case_t / 2.0, g.case_t, g.case_t + 4.0, g.case_t * 0.22);
            ctx.fill();
            ctx.set_fill_style_str("#6a4122");
            rendu::rond_rect(ctx, cx - g.case_t / 2.0, cy - g.case_t / 2.0, g.case_t, g.case_t * 0.3, g.case_t * 0.2);
            ctx.fill();
        }
        let halo = if self.mode == Mode::Renvoi { 0.5 + 0.5 * (self.temps * 6.0).sin() } else { 0.0 };
        for t in self.cases.iter().flatten() {
            let s = g.case_t * (1.0 + 0.08 * t.rebond);
            let style = StyleTuile { alpha: 1.0, sombre: false, halo };
            rendu::tuile(ctx, t.x, t.y - g.case_t * 0.06, s, self.couleurs[t.couleur as usize], t.affiche, &style);
        }
        for (t, age) in &self.partantes {
            let k = age / 0.4;
            let style = StyleTuile { alpha: 1.0 - k, sombre: false, halo: 0.0 };
            rendu::tuile(ctx, t.x, t.y - k * 30.0, g.case_t * (1.0 + 0.5 * k), self.couleurs[t.couleur as usize], 0, &style);
        }
    }

    fn dessiner_colonnes(&self) {
        let ctx = &self.ctx;
        let g = &self.geo;
        let halo = if self.mode == Mode::Pince { 0.5 + 0.5 * (self.temps * 6.0).sin() } else { 0.0 };
        for (c, col) in self.colonnes.iter().enumerate() {
            // Du fond vers le dessus, pour que la tuile du dessus soit devant.
            for r in (0..col.len()).rev() {
                let t = &col[r];
                if t.y - g.tuile_t > g.h {
                    continue;
                }
                let dx = (t.secousse * 30.0).sin() * t.secousse * 8.0;
                let style = StyleTuile { alpha: 1.0, sombre: r > 0, halo: if r == 0 || self.mode == Mode::Pince { halo } else { 0.0 } };
                rendu::tuile(ctx, t.x + dx, t.y, g.tuile_t, self.couleurs[t.couleur as usize], t.affiche, &style);
            }
            // Nombre de tuiles restantes dans la colonne.
            if col.len() > 1 {
                let (x, y) = position_colonne(g, c, 0);
                ctx.set_font("800 12px system-ui, sans-serif");
                ctx.set_text_align("center");
                ctx.set_fill_style_str("rgba(255,255,255,0.85)");
                let _ = ctx.fill_text(&format!("{}", col.len()), x, y - g.tuile_t / 2.0 - 8.0);
            }
        }
    }
}

fn position_colonne(g: &Geo, c: usize, r: usize) -> (f64, f64) {
    (g.w / 2.0 + (c as f64 - (NB_COLONNES as f64 - 1.0) / 2.0) * g.col_pas, g.col_y0 + r as f64 * g.ligne_pas)
}

fn sur_clic(doc: &Document, id: &str, jeu: &Rc<RefCell<Jeu>>, action: fn(&mut Jeu)) -> Result<(), JsValue> {
    let Some(el) = doc.get_element_by_id(id) else { return Ok(()) };
    let j = jeu.clone();
    let cb = Closure::<dyn FnMut()>::new(move || action(&mut j.borrow_mut()));
    el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref())?;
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
    let apercu = doc
        .get_element_by_id("apercu")
        .and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok())
        .and_then(|c| {
            let ctx = c.get_context("2d").ok().flatten()?.dyn_into::<CanvasRenderingContext2d>().ok()?;
            Some((c, ctx))
        });

    let mut rng = Rng::new(js_sys::Date::now() as u64);
    let herbe = (0..70).map(|_| (rng.reel(), rng.reel(), 5.0 + rng.reel() * 7.0)).collect();
    let niveau = logique::generer(1);
    let grille = Grille::new(&niveau.image);
    let jeu = Rc::new(RefCell::new(Jeu {
        fenetre: fenetre.clone(),
        doc: doc.clone(),
        canvas: canvas.clone(),
        ctx,
        apercu,
        audio: audio::Audio::new(true),
        rng,
        niveau,
        grille,
        croque: Vec::new(),
        couleurs: Vec::new(),
        colonnes: Vec::new(),
        cases: Vec::new(),
        minuteurs: Vec::new(),
        partantes: Vec::new(),
        fourmis: Vec::new(),
        miettes: Vec::new(),
        prochain_id: 0,
        bonus: BONUS_DEPART,
        bloque_visible: false,
        mode: Mode::Normal,
        etat: Etat::EnJeu,
        pause: false,
        rapide: false,
        dernier_croque_son: 0.0,
        toast_jusqua: 0.0,
        score_total: 0,
        points_niveau: 0,
        score_affiche: 0.0,
        score_ecrit: u64::MAX,
        combo: 0,
        temps_jeu: 0.0,
        dernier_fini: -100.0,
        a_bloque: false,
        bonus_utilise: false,
        textes: Vec::new(),
        geo: Geo::default(),
        dpr: 1.0,
        temps: 0.0,
        herbe,
    }));

    {
        let mut j = jeu.borrow_mut();
        j.audio.actif = j.lire(CLE_SON).as_deref() != Some("0");
        j.rapide = j.lire(CLE_VITESSE).as_deref() == Some("2");
        if let Some(s) = j.lire(CLE_BONUS) {
            let v: Vec<u32> = s.split(',').filter_map(|x| x.parse().ok()).collect();
            if v.len() == 3 {
                j.bonus = [v[0], v[1], v[2]];
            }
        }
        j.score_total = j.lire(CLE_SCORE).and_then(|s| s.parse().ok()).unwrap_or(0);
        j.score_affiche = j.score_total as f64;
        let niveau = j.lire(CLE_NIVEAU).and_then(|s| s.parse().ok()).unwrap_or(1);
        j.redimensionner();
        j.charger_niveau(niveau);
    }

    // Toucher / clic sur le plateau.
    {
        let j = jeu.clone();
        let c = canvas.clone();
        let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
            e.prevent_default();
            let r = c.get_bounding_client_rect();
            j.borrow_mut().toucher(e.client_x() as f64 - r.left(), e.client_y() as f64 - r.top());
        });
        canvas.add_event_listener_with_callback("pointerdown", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    sur_clic(&doc, "btn-pause", &jeu, Jeu::ouvrir_pause)?;
    sur_clic(&doc, "btn-reprendre", &jeu, Jeu::fermer_pause)?;
    sur_clic(&doc, "btn-recommencer", &jeu, Jeu::recommencer_depuis_menu)?;
    sur_clic(&doc, "btn-son", &jeu, Jeu::basculer_son)?;
    sur_clic(&doc, "btn-vitesse", &jeu, Jeu::basculer_vitesse)?;
    sur_clic(&doc, "btn-case", &jeu, Jeu::bonus_case)?;
    sur_clic(&doc, "btn-pince", &jeu, Jeu::bonus_pince)?;
    sur_clic(&doc, "btn-renvoi", &jeu, Jeu::bonus_renvoi)?;
    sur_clic(&doc, "btn-suivant", &jeu, Jeu::niveau_suivant)?;
    sur_clic(&doc, "bloque-renvoi", &jeu, Jeu::bonus_renvoi)?;
    sur_clic(&doc, "bloque-case", &jeu, Jeu::bonus_case)?;
    sur_clic(&doc, "bloque-recommencer", &jeu, Jeu::recommencer)?;

    // Raccourcis clavier (PC) : 1-4 prennent la tuile du dessus d'une colonne.
    {
        let j = jeu.clone();
        let cb = Closure::<dyn FnMut(KeyboardEvent)>::new(move |e: KeyboardEvent| {
            let mut j = j.borrow_mut();
            match e.key().as_str() {
                k @ ("1" | "2" | "3" | "4") => {
                    let c = k.parse::<usize>().unwrap_or(1) - 1;
                    if !j.pause && j.etat == Etat::EnJeu && !j.colonnes[c].is_empty() {
                        j.audio.activer();
                        j.prendre(c, 0);
                    }
                }
                "r" | "R" => j.recommencer(),
                "p" | "P" | "Escape" => {
                    if j.pause { j.fermer_pause() } else { j.ouvrir_pause() }
                }
                "Enter" | " " if j.etat == Etat::Fini => j.niveau_suivant(),
                _ => return,
            }
            e.prevent_default();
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
