//! Tri de Potions — jeu de tri de liquides colorés, en Rust/WebAssembly.
//! Le moteur (logique.rs) est pur ; ce fichier relie le navigateur :
//! boucle d'animation, interactions, interface HTML, sauvegarde.

mod audio;
pub mod logique;
mod rendu;

use std::cell::RefCell;
use std::rc::Rc;

use logique::{CAPACITE, Coup, Flacon, Plateau, Rng};
use rendu::{Disposition, Filet, Genre, Geo, Particule, Pose, StyleFlacon, Surface, COULEURS};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    CanvasRenderingContext2d, Document, HtmlButtonElement, HtmlCanvasElement, KeyboardEvent,
    PointerEvent, Window,
};

/// Durées (s) de l'approche du flacon et de son retour à sa place.
const T_APPROCHE: f64 = 0.32;
const T_RETOUR: f64 = 0.34;
const INDICES_PAR_NIVEAU: u32 = 3;
const CLE_NIVEAU: &str = "tri-potions/niveau";
const CLE_SON: &str = "tri-potions/son";
const CLE_SCORE: &str = "tri-potions/score";

struct Versement {
    de: usize,
    vers: usize,
    couleur: u8,
    quantite: usize,
    t: f64,
    levee_depart: f64,
    /// Doses dans la source et dans la cible avant le versement.
    doses_avant: f64,
    doses_cible_avant: f64,
    sens: f64,
    duree_versement: f64,
    /// Temps de chute du filet jusqu'au liquide de la cible.
    t_chute: f64,
    signale: bool,
    /// Points du coup (affichés quand le flacon cible se bouche).
    points: u32,
    combo: u32,
    // État recalculé à chaque image.
    pose: Pose,
    part_source: f64,
    part_cible: f64,
    filet: Option<Filet>,
}

impl Versement {
    fn duree_totale(&self) -> f64 {
        T_APPROCHE + self.duree_versement + T_RETOUR.max(self.t_chute + 0.15)
    }
}

/// Texte qui s'envole au-dessus d'un flacon (« +100 », « Combo ×2 »).
struct TexteFlottant {
    x: f64,
    y: f64,
    texte: String,
    couleur: &'static str,
    taille: f64,
    vie: f64,
    duree: f64,
}

/// Compteur animé du bilan de victoire : (score avant, points gagnés, début).
type Compteur = (u64, u32, f64);

/// Petite vibration si le navigateur la propose. Safari sur iPhone n'a pas
/// `navigator.vibrate` : l'appeler quand même lève une exception JS qui casse
/// le jeu (l'état reste emprunté et plus rien ne répond).
fn vibrer(fenetre: &web_sys::Window, ms: u32) {
    let nav = fenetre.navigator();
    let dispo = js_sys::Reflect::get(&nav, &JsValue::from_str("vibrate")).map(|f| f.is_function()).unwrap_or(false);
    if dispo {
        let _ = nav.vibrate_with_duration(ms);
    }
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

/// Mouvement de la surface du liquide d'un flacon.
#[derive(Clone, Copy, Default)]
struct Ballottement {
    pente: f64,
    vitesse: f64,
    vagues: f64,
    /// Position x, vitesse x et angle à l'image précédente.
    prec: Option<(f64, f64, f64)>,
}

struct Jeu {
    fenetre: Window,
    doc: Document,
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    audio: audio::Audio,
    rng: Rng,

    niveau: u32,
    initial: Plateau,
    plateau: Plateau,
    historique: Vec<Coup>,
    /// (points, combo) de chaque coup de l'historique.
    points_coups: Vec<(u32, u32)>,
    /// Nombre de coups de la solution du solveur (pour les étoiles).
    objectif: usize,
    score_total: u64,
    score_affiche: f64,
    compteur: Option<Compteur>,
    textes: Vec<TexteFlottant>,
    selection: Option<usize>,
    levee: Vec<f64>,
    secousse: Vec<f64>,
    ballot: Vec<Ballottement>,
    versements: Vec<Versement>,
    particules: Vec<Particule>,
    indice: Option<(usize, f64)>,
    indices_restants: u32,
    bonus_utilise: bool,
    gagne_depuis: Option<f64>,
    victoire_affichee: bool,
    toast_jusqua: f64,

    disp: Disposition,
    largeur: f64,
    hauteur: f64,
    dpr: f64,
    temps: f64,
    sale: bool,
}

fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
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
        self.toast_jusqua = self.temps + 2.6;
    }

    fn maj_interface(&self) {
        self.texte("niveau", &self.niveau.to_string());
        self.texte("coups", &self.historique.len().to_string());
        self.texte("objectif", &self.objectif.to_string());
        self.classe("coups-boite", "depasse", self.historique.len() > self.objectif);
        self.texte("nb-indices", &self.indices_restants.to_string());
        self.bouton_actif("btn-annuler", !self.historique.is_empty());
        self.bouton_actif("btn-indice", self.indices_restants > 0);
        self.bouton_actif("btn-bonus", !self.bonus_utilise);
        self.classe("btn-son", "coupe", !self.audio.actif);
    }

    // ----- Niveaux -----

    fn charger_niveau(&mut self, niveau: u32) {
        self.niveau = niveau.max(1);
        self.ecrire(CLE_NIVEAU, &self.niveau.to_string());
        self.initial = logique::generer(self.niveau);
        self.objectif = self.initial.resoudre(300_000).map_or(0, |s| s.len());
        self.recommencer();
    }

    fn recommencer(&mut self) {
        self.plateau = self.initial.clone();
        self.historique.clear();
        self.points_coups.clear();
        self.textes.clear();
        self.compteur = None;
        self.selection = None;
        self.versements.clear();
        self.indice = None;
        self.indices_restants = INDICES_PAR_NIVEAU;
        self.bonus_utilise = false;
        self.gagne_depuis = None;
        self.victoire_affichee = false;
        self.classe("victoire", "visible", false);
        self.adapter_tailles();
        self.maj_interface();
    }

    fn adapter_tailles(&mut self) {
        let n = self.plateau.flacons.len();
        self.levee.resize(n, 0.0);
        self.secousse.resize(n, 0.0);
        self.ballot.resize(n, Ballottement::default());
        self.ballot.iter_mut().for_each(|b| *b = Ballottement::default());
        self.particules.retain(|p| !matches!(p.genre, Genre::Bulle(_)));
        self.levee.iter_mut().for_each(|l| *l = 0.0);
        self.disp = rendu::disposer(n, self.largeur, self.hauteur);
        self.sale = true;
    }

    fn redimensionner(&mut self) {
        let parent = self.canvas.parent_element();
        let (w, h) = match parent {
            Some(p) => (p.client_width() as f64, p.client_height() as f64),
            None => (360.0, 640.0),
        };
        self.dpr = self.fenetre.device_pixel_ratio().clamp(1.0, 3.0);
        self.largeur = w.max(100.0);
        self.hauteur = h.max(100.0);
        self.canvas.set_width((self.largeur * self.dpr) as u32);
        self.canvas.set_height((self.hauteur * self.dpr) as u32);
        let n = self.plateau.flacons.len();
        self.disp = rendu::disposer(n, self.largeur, self.hauteur);
        self.ballot.iter_mut().for_each(|b| b.prec = None);
        self.particules.retain(|p| !matches!(p.genre, Genre::Bulle(_) | Genre::Goutte));
        self.sale = true;
    }

    // ----- Interactions -----

    fn flacon_sous(&self, x: f64, y: f64) -> Option<usize> {
        let g = self.disp.geo;
        let demi = self.disp.cellule_w / 2.0;
        self.disp.places.iter().position(|&(cx, haut)| {
            (x - cx).abs() <= demi && y >= haut - g.h * 0.25 && y <= haut + g.h * 1.08
        })
    }

    fn selectionnable(&self, i: usize) -> bool {
        let f = &self.plateau.flacons[i];
        !f.est_vide() && !f.est_complet()
    }

    fn secouer(&mut self, i: usize) {
        self.secousse[i] = 1.0;
        self.ballot[i].vagues = self.disp.geo.h * 0.02;
        self.audio.erreur();
        self.sale = true;
    }

    fn toucher(&mut self, x: f64, y: f64) {
        self.audio.activer();
        if self.victoire_affichee || self.gagne_depuis.is_some() {
            return;
        }
        self.sale = true;
        self.indice = None;
        let Some(i) = self.flacon_sous(x, y) else {
            self.selection = None;
            return;
        };
        match self.selection {
            None => {
                if self.selectionnable(i) {
                    self.selectionner(i);
                } else {
                    self.secouer(i);
                }
            }
            Some(s) if s == i => self.selection = None,
            Some(s) => {
                if self.plateau.quantite_versable(s, i) > 0 {
                    self.jouer(s, i);
                } else if self.selectionnable(i) {
                    self.selectionner(i);
                } else {
                    self.selection = None;
                    self.secouer(i);
                }
            }
        }
    }

    fn selectionner(&mut self, i: usize) {
        // Un flacon en plein versement termine son animation d'un coup.
        self.versements.retain(|v| v.de != i && v.vers != i);
        self.selection = Some(i);
        self.ballot[i].vagues = self.ballot[i].vagues.max(self.disp.geo.h * 0.018);
        self.audio.selection();
    }

    fn jouer(&mut self, de: usize, vers: usize) {
        self.versements.retain(|v| v.de != de && v.de != vers && v.vers != de && v.vers != vers);
        let Some(coup) = self.plateau.verser(de, vers) else { return };
        self.historique.push(coup);
        let combo_precedent = self.points_coups.last().map_or(0, |p| p.1);
        let (points, combo) = logique::points_du_coup(&self.plateau, &coup, combo_precedent);
        self.points_coups.push((points, combo));
        let g = self.disp.geo;
        let q = coup.quantite as f64;
        let doses_avant = self.plateau.flacons[de].contenu.len() as f64 + q;
        let doses_cible_avant = self.plateau.flacons[vers].contenu.len() as f64 - q;
        let sens = self.sens_versement(de, vers);
        // Temps de chute estimé à mi-versement (lèvre → surface de la cible).
        let cap = self.plateau.flacons[de].capacite;
        let a_milieu = sens * rendu::angle_seuil(g, cap, doses_avant - q / 2.0);
        let levre = self.levre(self.pose_verse(vers, a_milieu, sens), sens);
        let t_chute = g.temps_chute(self.surface_repos(vers, doses_cible_avant + q / 2.0) - levre.1);
        let duree_versement = 0.22 + 0.11 * q;
        let pose = self.pose_repos(de, self.levee[de]);
        self.versements.push(Versement {
            de,
            vers,
            couleur: coup.couleur,
            quantite: coup.quantite,
            t: 0.0,
            levee_depart: self.levee[de],
            doses_avant,
            doses_cible_avant,
            sens,
            duree_versement,
            t_chute,
            signale: false,
            points,
            combo,
            pose,
            part_source: 0.0,
            part_cible: 0.0,
            filet: None,
        });
        self.levee[de] = 0.0;
        self.selection = None;
        self.audio.versement(coup.quantite, T_APPROCHE + t_chute, duree_versement);
        self.maj_interface();
        if self.plateau.est_gagne() {
            self.gagne_depuis = Some(self.temps);
        } else if !self.plateau.a_des_coups() {
            self.toast("Plus aucun coup possible : annule ou recommence.");
        }
    }

    fn annuler(&mut self) {
        if self.victoire_affichee {
            return;
        }
        let Some(coup) = self.historique.pop() else { return };
        self.points_coups.pop();
        self.versements.clear();
        self.plateau.annuler(&coup);
        self.selection = None;
        self.indice = None;
        self.gagne_depuis = None;
        self.sale = true;
        self.maj_interface();
    }

    fn donner_indice(&mut self) {
        if self.victoire_affichee || self.gagne_depuis.is_some() || self.indices_restants == 0 {
            return;
        }
        self.versements.clear();
        match self.plateau.resoudre(300_000) {
            Some(chemin) if !chemin.is_empty() => {
                let (de, vers) = chemin[0];
                self.indices_restants -= 1;
                self.selection = Some(de);
                self.indice = Some((vers, self.temps));
                self.audio.selection();
            }
            _ => self.toast("Plus de solution depuis ici : annule quelques coups ou recommence."),
        }
        self.sale = true;
        self.maj_interface();
    }

    fn ajouter_flacon(&mut self) {
        if self.bonus_utilise || self.victoire_affichee {
            return;
        }
        self.versements.clear();
        self.bonus_utilise = true;
        self.plateau.flacons.push(Flacon::vide(CAPACITE));
        let selection = self.selection;
        self.adapter_tailles();
        self.selection = selection;
        self.toast("Un flacon vide en plus pour ce niveau !");
        self.maj_interface();
    }

    fn niveau_suivant(&mut self) {
        self.charger_niveau(self.niveau + 1);
    }

    fn basculer_son(&mut self) {
        self.audio.actif = !self.audio.actif;
        self.audio.activer();
        self.ecrire(CLE_SON, if self.audio.actif { "1" } else { "0" });
        self.maj_interface();
    }

    // ----- Animation -----

    fn pose_repos(&self, i: usize, levee: f64) -> Pose {
        let (cx, haut) = self.disp.places[i];
        let g = self.disp.geo;
        let s = self.secousse.get(i).copied().unwrap_or(0.0);
        let dx = (s * 38.0).sin() * s * g.w * 0.12;
        Pose { mx: cx + dx, my: haut - levee * g.h * 0.14, angle: 0.0 }
    }

    /// Pose actuelle de n'importe quel flacon (en vol s'il verse).
    fn pose_flacon(&self, i: usize) -> Pose {
        match self.versements.iter().find(|v| v.de == i) {
            Some(v) => v.pose,
            None => self.pose_repos(i, self.levee[i]),
        }
    }

    /// Hauteur écran de la surface d'un flacon droit contenant `doses`.
    fn surface_repos(&self, i: usize, doses: f64) -> f64 {
        let g = self.disp.geo;
        let p = self.pose_repos(i, self.levee[i]);
        let cap = self.plateau.flacons[i].capacite as f64;
        p.my + g.haut_liquide() + (g.h - g.haut_liquide()) * (1.0 - doses / cap)
    }

    /// -1 : le corps du flacon part vers la droite ; +1 : vers la gauche.
    /// On part du côté d'où vient le flacon, sauf s'il sortirait de l'écran.
    fn sens_versement(&self, de: usize, vers: usize) -> f64 {
        let g = self.disp.geo;
        let (cx_de, _) = self.disp.places[de];
        let (cx_vers, _) = self.disp.places[vers];
        let mut sens = if cx_de > cx_vers || (cx_de == cx_vers && de > vers) { -1.0 } else { 1.0 };
        let place_gauche = cx_vers;
        let place_droite = self.largeur - cx_vers;
        let besoin = g.h * 0.95;
        if sens < 0.0 && place_droite < besoin && place_gauche > place_droite {
            sens = 1.0;
        } else if sens > 0.0 && place_gauche < besoin && place_droite > place_gauche {
            sens = -1.0;
        }
        sens
    }

    /// Pose du flacon qui verse, incliné de `angle` : sa lèvre est placée
    /// au-dessus du goulot cible, et le flacon ne descend jamais dans la cible.
    fn pose_verse(&self, vers: usize, angle: f64, sens: f64) -> Pose {
        let g = self.disp.geo;
        let (cx, _) = self.disp.places[vers];
        let haut = self.pose_repos(vers, self.levee[vers]).my;
        let p0 = Pose { mx: 0.0, my: 0.0, angle };
        let levre = p0.vers_ecran(g, g.w / 2.0 + sens * g.col_w() / 2.0, 0.0);
        let bas = [(0.0, g.h), (g.w, g.h), (0.0, g.epaule()), (g.w, g.epaule())]
            .iter()
            .map(|&(x, y)| p0.vers_ecran(g, x, y).1)
            .fold(f64::MIN, f64::max);
        let hauteur = (bas - levre.1 + g.h * 0.05).max(g.h * 0.16);
        let cible = (cx - sens * g.w * 0.07, haut - hauteur);
        Pose { mx: cible.0 - levre.0, my: cible.1 - levre.1, angle }
    }

    fn levre(&self, pose: Pose, sens: f64) -> (f64, f64) {
        let g = self.disp.geo;
        pose.vers_ecran(g, g.w / 2.0 + sens * g.col_w() / 2.0, 0.0)
    }

    /// Calcule l'état d'un versement à son instant `t` :
    /// approche → inclinaison pilotée par le volume restant (le liquide
    /// affleure toujours la lèvre) → retour. Le flacon cible reçoit le
    /// liquide après le temps de chute du filet.
    fn calculer_versement(&self, v: &Versement) -> (Pose, f64, f64, f64, Option<Filet>) {
        let g = self.disp.geo;
        let cap = self.plateau.flacons[v.de].capacite;
        let q = v.quantite as f64;
        let (ta, tv, t) = (T_APPROCHE, v.duree_versement, v.t);
        let a0 = v.sens * rendu::angle_seuil(g, cap, v.doses_avant);
        let a1 = v.sens * rendu::angle_seuil(g, cap, v.doses_avant - q);
        let depart = self.pose_repos(v.de, v.levee_depart);
        let retour = self.pose_repos(v.de, 0.0);

        let (pose, part_source, debit) = if t < ta {
            let k = ease(t / ta);
            let pv = self.pose_verse(v.vers, a0, v.sens);
            (Pose { mx: lerp(depart.mx, pv.mx, k), my: lerp(depart.my, pv.my, k), angle: a0 * k }, 0.0, 0.0)
        } else if t < ta + tv {
            let u = (t - ta) / tv;
            let part = ease(u);
            let a = v.sens * rendu::angle_seuil(g, cap, v.doses_avant - q * part);
            (self.pose_verse(v.vers, a, v.sens), part, 6.0 * u * (1.0 - u) / 1.5)
        } else {
            let k = ease((t - ta - tv) / T_RETOUR);
            let pv = self.pose_verse(v.vers, a1, v.sens);
            (Pose { mx: lerp(pv.mx, retour.mx, k), my: lerp(pv.my, retour.my, k), angle: a1 * (1.0 - k) }, 1.0, 0.0)
        };
        let part_cible = ease((t - ta - v.t_chute) / tv);

        let filet = if t > ta {
            let origine = if t < ta + tv { self.levre(pose, v.sens) } else { self.levre(self.pose_verse(v.vers, a1, v.sens), v.sens) };
            let surface = self.surface_repos(v.vers, v.doses_cible_avant + q * part_cible);
            let y_tete = origine.1 + g.distance_chute(t - ta);
            let y_queue = if t > ta + tv { origine.1 + g.distance_chute(t - ta - tv) } else { origine.1 };
            (y_queue < surface).then(|| Filet {
                ox: origine.0,
                oy: origine.1,
                vx: v.sens * g.w * 0.07 / v.t_chute.max(0.05),
                y_haut: y_queue,
                y_bas: y_tete.min(surface),
                largeur: (g.w * 0.17 * (0.35 + 0.65 * debit)).max(2.0),
                impact: y_tete >= surface,
                couleur: v.couleur,
            })
        } else {
            None
        };
        (pose, part_source, part_cible, debit, filet)
    }

    /// Contenu affiché d'un flacon, en tenant compte des versements en cours.
    fn doses_affichees(&self, i: usize) -> Vec<(u8, f64)> {
        let mut doses: Vec<(u8, f64)> = Vec::new();
        for &c in &self.plateau.flacons[i].contenu {
            match doses.last_mut() {
                Some(d) if d.0 == c => d.1 += 1.0,
                _ => doses.push((c, 1.0)),
            }
        }
        for v in &self.versements {
            if v.de == i {
                doses.push((v.couleur, v.quantite as f64 * (1.0 - v.part_source)));
            }
            if v.vers == i {
                let mut a_retirer = v.quantite as f64 * (1.0 - v.part_cible);
                while a_retirer > 1e-9 {
                    let Some(d) = doses.last_mut() else { break };
                    let q = d.1.min(a_retirer);
                    d.1 -= q;
                    a_retirer -= q;
                    if d.1 <= 1e-9 {
                        doses.pop();
                    }
                }
            }
        }
        doses
    }

    fn etincelles(&mut self, i: usize) {
        let (cx, haut) = self.disp.places[i];
        let couleur = self.plateau.flacons[i].sommet().map_or([255, 255, 255], rendu::couleur);
        for _ in 0..22 {
            let a = self.rng.reel() * std::f64::consts::TAU;
            let v = 60.0 + self.rng.reel() * 160.0;
            self.particules.push(Particule {
                x: cx,
                y: haut,
                vx: a.cos() * v,
                vy: a.sin() * v - 120.0,
                vie: 0.0,
                duree: 0.6 + self.rng.reel() * 0.5,
                couleur,
                taille: 2.0 + self.rng.reel() * 3.0,
                rot: 0.0,
                vrot: 0.0,
                genre: Genre::Etincelle,
            });
        }
    }

    fn confettis(&mut self) {
        for _ in 0..140 {
            let couleur = COULEURS[self.rng.sous(COULEURS.len())];
            self.particules.push(Particule {
                x: self.rng.reel() * self.largeur,
                y: -20.0 - self.rng.reel() * self.hauteur * 0.5,
                vx: (self.rng.reel() - 0.5) * 120.0,
                vy: 40.0 + self.rng.reel() * 80.0,
                vie: 0.0,
                duree: 3.2 + self.rng.reel() * 1.5,
                couleur,
                taille: 7.0 + self.rng.reel() * 6.0,
                rot: self.rng.reel() * 6.0,
                vrot: (self.rng.reel() - 0.5) * 12.0,
                genre: Genre::Confetti,
            });
        }
    }

    /// Gouttes projetées et bulles là où le filet tombe dans le liquide.
    fn remous(&mut self, vers: usize, filet: Filet, debit: f64, dt: f64) {
        let g = self.disp.geo;
        let couleur = rendu::couleur(filet.couleur);
        let (x, y) = (filet.profil(g, filet.y_bas, self.temps).0, filet.y_bas);
        let b = &mut self.ballot[vers];
        b.vagues = b.vagues.max(g.h * (0.012 + 0.02 * debit));
        b.vitesse += (self.rng.reel() - 0.5) * dt * 4.0;

        if self.rng.reel() < dt * (10.0 + 40.0 * debit) {
            let vy = -(0.6 + self.rng.reel() * 0.8) * g.h;
            self.particules.push(Particule {
                x: x + (self.rng.reel() - 0.5) * filet.largeur,
                y,
                vx: (self.rng.reel() - 0.5) * g.w * 2.5,
                vy,
                vie: 0.0,
                duree: 2.0 * -vy / 1600.0,
                couleur,
                taille: (g.w * (0.03 + self.rng.reel() * 0.04)).max(1.0),
                rot: 0.0,
                vrot: 0.0,
                genre: Genre::Goutte,
            });
        }
        let (cx, haut) = self.disp.places[vers];
        let fond = haut + g.h * 0.93;
        if fond - y > 6.0 && self.rng.reel() < dt * (8.0 + 30.0 * debit) {
            self.particules.push(Particule {
                x: (x + (self.rng.reel() - 0.5) * g.w * 0.4).clamp(cx - g.w * 0.36, cx + g.w * 0.36),
                y: y + (fond - y) * (0.2 + self.rng.reel() * 0.7),
                vx: 0.0,
                vy: -20.0,
                vie: 0.0,
                duree: 2.5,
                couleur,
                taille: (g.w * (0.025 + self.rng.reel() * 0.04)).max(1.0),
                rot: self.rng.reel() * 6.0,
                vrot: 0.0,
                genre: Genre::Bulle(vers),
            });
        }
    }

    fn avancer(&mut self, dt: f64) {
        self.temps += dt;

        // Versements : état de chaque animation à cet instant.
        for v in &mut self.versements {
            v.t += dt;
        }
        let etats: Vec<_> = self.versements.iter().map(|v| self.calculer_versement(v)).collect();
        let mut complets = Vec::new();
        let mut impacts = Vec::new();
        for (v, (pose, ps, pc, debit, filet)) in self.versements.iter_mut().zip(etats) {
            v.pose = pose;
            v.part_source = ps;
            v.part_cible = pc;
            v.filet = filet;
            if let Some(f) = filet.filter(|f| f.impact) {
                impacts.push((v.vers, f, debit));
            }
            if !v.signale && pc >= 1.0 {
                v.signale = true;
                complets.push((v.vers, v.points, v.combo));
            }
        }
        for (vers, f, debit) in impacts {
            self.remous(vers, f, debit, dt);
        }
        for (vers, points, combo) in complets {
            if points > 0 {
                self.texte_points(vers, points, combo);
            }
            if self.plateau.flacons[vers].est_complet() {
                self.etincelles(vers);
                self.audio.complet();
                vibrer(&self.fenetre, 25);
            }
        }
        if !self.versements.is_empty() {
            self.versements.retain(|v| v.t < v.duree_totale());
            self.sale = true;
        }

        for (i, l) in self.levee.iter_mut().enumerate() {
            let cible = if self.selection == Some(i) { 1.0 } else { 0.0 };
            if (*l - cible).abs() > 0.001 {
                *l += (cible - *l) * (dt * 16.0).min(1.0);
                self.sale = true;
            } else {
                *l = cible;
            }
        }
        for s in &mut self.secousse {
            if *s > 0.0 {
                *s = (*s - dt * 2.6).max(0.0);
                self.sale = true;
            }
        }

        // Ballottement : la surface se comporte comme un pendule amorti,
        // poussé par les accélérations et rotations du flacon.
        if dt > 0.0 {
            let g = self.disp.geo;
            for i in 0..self.plateau.flacons.len() {
                let p = self.pose_flacon(i);
                let b = &mut self.ballot[i];
                if let Some((mx0, vx0, a0)) = b.prec {
                    let vx = (p.mx - mx0) / dt;
                    let ax = ((vx - vx0) / dt).clamp(-g.h * 60.0, g.h * 60.0);
                    let rotation = ((p.angle - a0) / dt).clamp(-12.0, 12.0);
                    let equilibre = ((ax / (g.h * 90.0)).atan() + 0.012 * rotation).clamp(-0.12, 0.12);
                    b.vitesse += (-130.0 * (b.pente - equilibre) - 4.2 * b.vitesse) * dt;
                    b.pente = (b.pente + b.vitesse * dt).clamp(-0.16, 0.16);
                    b.prec = Some((p.mx, vx, p.angle));
                } else {
                    b.prec = Some((p.mx, 0.0, p.angle));
                }
                b.vagues *= (-2.4 * dt).exp();
                if b.pente.abs() > 0.002 || b.vitesse.abs() > 0.02 || b.vagues > 0.08 {
                    self.sale = true;
                }
            }
        }

        if !self.particules.is_empty() {
            for p in &mut self.particules {
                p.avancer(dt);
            }
            // Les bulles éclatent en arrivant à la surface.
            let surfaces: Vec<f64> = (0..self.plateau.flacons.len())
                .map(|i| {
                    let total: f64 = self.doses_affichees(i).iter().map(|d| d.1).sum();
                    self.surface_repos(i, total)
                })
                .collect();
            let h = self.hauteur;
            self.particules.retain(|p| {
                let vivante = p.vie < p.duree && p.y < h + 40.0;
                match p.genre {
                    Genre::Bulle(i) => vivante && surfaces.get(i).is_some_and(|&s| p.y > s + p.taille),
                    _ => vivante,
                }
            });
            self.sale = true;
        }

        self.animer_score(dt);
        if !self.textes.is_empty() {
            for t in &mut self.textes {
                t.vie += dt;
                t.y -= dt * 55.0;
            }
            self.textes.retain(|t| t.vie < t.duree);
            self.sale = true;
        }

        if let Some((_, t0)) = self.indice {
            if self.temps - t0 > 4.0 {
                self.indice = None;
            }
            self.sale = true;
        }

        if self.toast_jusqua > 0.0 && self.temps > self.toast_jusqua {
            self.toast_jusqua = 0.0;
            self.classe("toast", "visible", false);
        }

        if let Some(t0) = self.gagne_depuis {
            if !self.victoire_affichee && self.versements.is_empty() && self.temps - t0 > 1.0 {
                self.victoire_affichee = true;
                self.afficher_bilan();
                self.classe("victoire", "visible", true);
                self.confettis();
                self.audio.victoire();
            }
        }
    }

    // ----- Score -----

    fn points_niveau(&self) -> u32 {
        self.points_coups.iter().map(|p| p.0).sum()
    }

    /// Score affiché en haut : total + points du niveau en cours (les points
    /// d'un flacon comptent quand le liquide est arrivé et qu'il se bouche).
    fn score_cible(&self) -> u64 {
        if self.victoire_affichee {
            return self.score_total;
        }
        let en_attente: u32 = self.versements.iter().filter(|v| !v.signale).map(|v| v.points).sum();
        self.score_total + self.points_niveau().saturating_sub(en_attente) as u64
    }

    fn animer_score(&mut self, dt: f64) {
        let cible = self.score_cible() as f64;
        if (self.score_affiche - cible).abs() >= 0.5 {
            if cible < self.score_affiche {
                // Annuler / recommencer : on retire les points sans animation.
                self.score_affiche = cible;
            } else {
                let pas = ((cible - self.score_affiche) * (dt * 5.0).min(1.0)).max(dt * 400.0);
                self.score_affiche = (self.score_affiche + pas).min(cible);
            }
            let texte = formater(self.score_affiche.round() as u64);
            self.texte("score", &texte);
            self.classe("score-boite", "monte", self.score_affiche < cible);
        } else {
            self.classe("score-boite", "monte", false);
        }

        if let Some((ancien, gain, t0)) = self.compteur {
            let k = ease((self.temps - t0 - 0.45) / 1.3);
            let partiel = (gain as f64 * k).round() as u64;
            self.texte("victoire-points", &formater(partiel));
            self.texte("victoire-score", &formater(ancien + partiel));
            if k >= 1.0 {
                self.compteur = None;
            }
        }
    }

    fn texte_points(&mut self, vers: usize, points: u32, combo: u32) {
        let g = self.disp.geo;
        let (cx, haut) = self.disp.places[vers];
        let taille = (g.w * 0.42).clamp(16.0, 30.0);
        self.textes.push(TexteFlottant {
            x: cx,
            y: haut - g.h * 0.12,
            texte: format!("+{points}"),
            couleur: "#ffd84a",
            taille,
            vie: 0.0,
            duree: 1.3,
        });
        if combo > 1 {
            self.textes.push(TexteFlottant {
                x: cx,
                y: haut - g.h * 0.12 - taille * 1.05,
                texte: format!("Combo ×{combo}"),
                couleur: "#ff7ad9",
                taille: taille * 0.72,
                vie: 0.0,
                duree: 1.3,
            });
        }
    }

    fn afficher_bilan(&mut self) {
        let couleurs = self.initial.flacons.iter().map(|f| f.contenu.len()).sum::<usize>() / CAPACITE;
        let indices = INDICES_PAR_NIVEAU - self.indices_restants;
        let b = logique::bilan(couleurs, self.points_niveau(), self.historique.len(), self.objectif, indices, self.bonus_utilise);
        let ancien = self.score_total;
        self.score_total += b.total() as u64;
        self.ecrire(CLE_SCORE, &self.score_total.to_string());

        let mut lignes = String::new();
        for (libelle, points) in [
            ("Flacons bouchés", b.flacons),
            ("Niveau réussi", b.reussite),
            ("Efficacité", b.efficacite),
            ("Sans indice", b.sans_indice),
            ("Sans flacon bonus", b.sans_bonus),
        ] {
            if points > 0 {
                lignes.push_str(&format!("<li><span>{libelle}</span><b>+{}</b></li>", formater(points as u64)));
            }
        }
        if let Some(e) = self.element("bilan") {
            e.set_inner_html(&lignes);
        }
        for k in 0..3u8 {
            self.classe(&format!("etoile-{k}"), "allumee", k < b.etoiles);
        }
        let titre = match b.etoiles {
            3 => "Parfait !",
            2 => "Bravo !",
            _ => "Réussi !",
        };
        self.texte("victoire-titre", titre);
        self.texte("victoire-niveau", &self.niveau.to_string());
        self.texte("victoire-coups", &self.historique.len().to_string());
        self.texte("victoire-points", "0");
        self.texte("victoire-score", &formater(ancien));
        self.compteur = Some((ancien, b.total(), self.temps));
    }

    fn surface_de(&self, i: usize) -> Surface {
        let b = self.ballot[i];
        Surface { pente: b.pente, vagues: b.vagues, temps: self.temps }
    }

    fn dessiner(&mut self) {
        if !self.sale {
            return;
        }
        self.sale = false;
        let ctx = &self.ctx;
        let dpr = self.dpr;
        let g: Geo = self.disp.geo;
        rendu::effacer(ctx, self.largeur * dpr, self.hauteur * dpr);

        for &(x1, x2, y) in &self.disp.etageres {
            rendu::dessiner_etagere(ctx, dpr, x1, x2, y, (g.w * 0.22).max(6.0));
        }

        let sources: Vec<usize> = self.versements.iter().map(|v| v.de).collect();
        let cibles: Vec<usize> = self.versements.iter().map(|v| v.vers).collect();

        for i in 0..self.plateau.flacons.len() {
            if sources.contains(&i) {
                continue;
            }
            let f = &self.plateau.flacons[i];
            let halo = match self.indice {
                Some((cible, t0)) if cible == i => 0.6 + 0.4 * ((self.temps - t0) * 6.0).sin(),
                _ if self.selection == Some(i) => 0.8,
                _ => 0.0,
            };
            let couleur_halo = if self.indice.is_some_and(|(c, _)| c == i) { "#ffe066" } else { "#ffffff" };
            let style = StyleFlacon { bouchon: f.est_complet() && !cibles.contains(&i), halo, couleur_halo };
            let doses = self.doses_affichees(i);
            rendu::dessiner_flacon(ctx, dpr, g, self.pose_repos(i, self.levee[i]), f.capacite, &doses, &style, self.surface_de(i));
        }

        // Les bulles sont dans le liquide, sous les filets et les flacons en vol.
        for p in self.particules.iter().filter(|p| matches!(p.genre, Genre::Bulle(_))) {
            p.dessiner(ctx, dpr);
        }
        for v in &self.versements {
            if let Some(f) = v.filet {
                f.dessiner(ctx, dpr, g, self.temps);
            }
        }
        for v in &self.versements {
            let doses = self.doses_affichees(v.de);
            let style = StyleFlacon { bouchon: false, halo: 0.0, couleur_halo: "#ffffff" };
            let mut surface = self.surface_de(v.de);
            // En vol, le liquide affleure souvent la lèvre : ballottement atténué.
            surface.pente *= 0.35;
            rendu::dessiner_flacon(ctx, dpr, g, v.pose, self.plateau.flacons[v.de].capacite, &doses, &style, surface);
        }

        for p in self.particules.iter().filter(|p| !matches!(p.genre, Genre::Bulle(_))) {
            p.dessiner(ctx, dpr);
        }

        let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");
        ctx.set_line_join("round");
        for t in &self.textes {
            let k = t.vie / t.duree;
            let echelle = if k < 0.15 { 0.6 + 0.4 * ease(k / 0.15) * 1.15 } else { 1.0 };
            let alpha = if k > 0.7 { 1.0 - (k - 0.7) / 0.3 } else { 1.0 };
            ctx.set_global_alpha(alpha.clamp(0.0, 1.0));
            ctx.set_font(&format!("900 {:.0}px system-ui, -apple-system, 'Segoe UI', sans-serif", t.taille * echelle));
            ctx.set_line_width(t.taille * 0.22);
            ctx.set_stroke_style_str("rgba(40,18,80,0.85)");
            let _ = ctx.stroke_text(&t.texte, t.x, t.y);
            ctx.set_fill_style_str(t.couleur);
            let _ = ctx.fill_text(&t.texte, t.x, t.y);
        }
        ctx.set_global_alpha(1.0);
    }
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

    let graine = js_sys::Date::now() as u64;
    let vide = Plateau { flacons: Vec::new() };
    let jeu = Rc::new(RefCell::new(Jeu {
        fenetre: fenetre.clone(),
        doc: doc.clone(),
        canvas: canvas.clone(),
        ctx,
        audio: audio::Audio::new(true),
        rng: Rng::new(graine),
        niveau: 1,
        initial: vide.clone(),
        plateau: vide,
        historique: Vec::new(),
        points_coups: Vec::new(),
        objectif: 0,
        score_total: 0,
        score_affiche: 0.0,
        compteur: None,
        textes: Vec::new(),
        selection: None,
        levee: Vec::new(),
        secousse: Vec::new(),
        ballot: Vec::new(),
        versements: Vec::new(),
        particules: Vec::new(),
        indice: None,
        indices_restants: INDICES_PAR_NIVEAU,
        bonus_utilise: false,
        gagne_depuis: None,
        victoire_affichee: false,
        toast_jusqua: 0.0,
        disp: rendu::disposer(1, 100.0, 100.0),
        largeur: 100.0,
        hauteur: 100.0,
        dpr: 1.0,
        temps: 0.0,
        sale: true,
    }));

    {
        let mut j = jeu.borrow_mut();
        j.audio.actif = j.lire(CLE_SON).as_deref() != Some("0");
        let niveau = j.lire(CLE_NIVEAU).and_then(|s| s.parse().ok()).unwrap_or(1);
        j.score_total = j.lire(CLE_SCORE).and_then(|s| s.parse().ok()).unwrap_or(0);
        j.score_affiche = j.score_total as f64;
        let texte = formater(j.score_total);
        j.texte("score", &texte);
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

    sur_clic(&doc, "btn-recommencer", &jeu, Jeu::recommencer)?;
    sur_clic(&doc, "btn-annuler", &jeu, Jeu::annuler)?;
    sur_clic(&doc, "btn-indice", &jeu, Jeu::donner_indice)?;
    sur_clic(&doc, "btn-bonus", &jeu, Jeu::ajouter_flacon)?;
    sur_clic(&doc, "btn-suivant", &jeu, Jeu::niveau_suivant)?;
    sur_clic(&doc, "btn-son", &jeu, Jeu::basculer_son)?;

    // Raccourcis clavier (PC).
    {
        let j = jeu.clone();
        let cb = Closure::<dyn FnMut(KeyboardEvent)>::new(move |e: KeyboardEvent| {
            let mut j = j.borrow_mut();
            match e.key().as_str() {
                "z" | "Z" | "Backspace" => j.annuler(),
                "r" | "R" => j.recommencer(),
                "h" | "H" | "i" | "I" => j.donner_indice(),
                "Enter" | " " if j.victoire_affichee => j.niveau_suivant(),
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
