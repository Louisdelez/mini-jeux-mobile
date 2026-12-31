//! L'interface : compteur, étiquettes posées sur le monde, fiche d'un lieu, album, réglages, messages.
//! Toute la page est dans `index.html` ; ici on la remplit, et on n'y touche que lorsqu'elle change.

use std::collections::VecDeque;

use wasm_bindgen::{Clamped, JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, Document, FocusOptions, HtmlCanvasElement, HtmlElement, ImageData};

use crate::betes::BETES;
use crate::economie::{LIEUX, NB_LIEUX, NIVEAU_MAX, NOMS_ILES, Partie, gain, nombre, places};
use crate::logo::logo;
use crate::pixels::Image;
use crate::sdf::Rvb;

/// Durée d'un message (secondes).
const LECTURE: f32 = 3.2;
/// Les barres du téléphone suivent la couleur du ciel, par petites touches (secondes).
const TEINTE: f32 = 2.0;

/// Ce que demande un bouton, écrit dans son attribut `data-cmd`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Commande {
    Entrer,
    Album,
    Reglages,
    Fermer,
    Lieu(usize),
    Ile,
    Embellir,
    Precedent,
    Suivant,
    Copain(usize),
    Musique,
    Sons,
    Recommencer,
    Effacer,
    Garder,
    Merci,
}

impl Commande {
    pub fn lire(texte: &str) -> Option<Commande> {
        let (nom, rang) = texte.split_once('-').unwrap_or((texte, "0"));
        let rang: usize = rang.parse().ok()?;
        Some(match nom {
            "entrer" => Commande::Entrer,
            "album" => Commande::Album,
            "reglages" => Commande::Reglages,
            "fermer" => Commande::Fermer,
            "lieu" if rang < NB_LIEUX => Commande::Lieu(rang),
            "ile" => Commande::Ile,
            "embellir" => Commande::Embellir,
            "precedent" => Commande::Precedent,
            "suivant" => Commande::Suivant,
            "copain" if rang < BETES.len() => Commande::Copain(rang),
            "musique" => Commande::Musique,
            "sons" => Commande::Sons,
            "recommencer" => Commande::Recommencer,
            "effacer" => Commande::Effacer,
            "garder" => Commande::Garder,
            "merci" => Commande::Merci,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panneau {
    Fiche,
    Album,
    Reglages,
    Retour,
}

impl Panneau {
    fn id(self) -> &'static str {
        match self {
            Panneau::Fiche => "fiche",
            Panneau::Album => "album",
            Panneau::Reglages => "reglages",
            Panneau::Retour => "retour",
        }
    }
}

/// Dessin prêt à poser sur la page : largeur, hauteur, pixels.
pub type Dessin = (usize, usize, Vec<u8>);

/// Portraits d'une bête : un petit pour la grille, un grand pour sa page.
pub struct Portraits {
    pub petit: Dessin,
    pub grand: Dessin,
}

/// Ce que montre une étiquette.
#[derive(Clone, Copy, PartialEq)]
pub enum Contenu {
    /// Prix à payer, et part déjà réunie (0 à 1).
    Prix(f64, f32),
    /// Un lieu bâti peut encore s'embellir.
    Bourgeon,
}

struct Etiquette {
    ancre: HtmlElement,
    bouton: HtmlElement,
    /// Le dessin, suivi du prix s'il y en a un.
    ligne: HtmlElement,
    texte: HtmlElement,
    place: Option<(i32, i32)>,
    contenu: Option<Contenu>,
}

/// Annonce en haut de l'écran.
enum Message {
    Titre(&'static str),
    /// Une bête jamais vue vient d'arriver.
    Copain(usize),
}

/// Rang de l'étiquette de la prochaine île, après celles des lieux.
pub const ETIQUETTE_ILE: usize = NB_LIEUX;

pub struct Interface {
    doc: Document,
    corps: HtmlElement,
    compteur: HtmlElement,
    nombre: HtmlElement,
    main: HtmlElement,
    dernier_nombre: f64,
    miam: bool,
    etiquettes: Vec<Etiquette>,
    pub ouvert: Option<Panneau>,
    /// Élément qui avait le clavier avant l'ouverture d'un panneau.
    avant: Option<HtmlElement>,
    /// Portraits de l'album, dessinés peu à peu.
    portraits: Vec<Option<Portraits>>,
    messages: VecDeque<Message>,
    message: f32,
    /// Bas du dernier message affiché (pixels CSS).
    bas_message: f32,
    conseil: Option<&'static str>,
    main_ici: Option<(i32, i32, bool)>,
    /// Bandes en haut et en bas de la page, dont Safari prend la couleur pour ses barres.
    bords: [HtmlElement; 2],
    /// Dernières couleurs données aux barres, et temps avant la prochaine touche.
    teintes: ([Rvb; 2], f32),
    /// Taille d'un pixel d'art (pixels CSS) et finesse de l'écran.
    pixel: f32,
    finesse: f32,
}

impl Interface {
    pub fn new(doc: Document) -> Result<Interface, JsValue> {
        let el = |id: &str| -> Result<HtmlElement, JsValue> {
            Ok(doc.get_element_by_id(id).ok_or_else(|| JsValue::from_str(&format!("#{id} manque")))?.dyn_into()?)
        };
        let corps = doc.body().ok_or("page sans corps")?;
        let (compteur, nombre, main) = (el("compteur")?, el("nombre")?, el("main")?);
        let bords = [el("bord-haut")?, el("bord-bas")?];
        let mut ui = Interface {
            corps,
            compteur,
            nombre,
            main,
            dernier_nombre: -1.0,
            miam: false,
            etiquettes: Vec::new(),
            ouvert: None,
            avant: None,
            portraits: BETES.iter().map(|_| None).collect(),
            messages: VecDeque::new(),
            message: 0.0,
            bas_message: 0.0,
            conseil: None,
            main_ici: None,
            bords,
            teintes: ([[0.0; 3]; 2], 0.0),
            pixel: 2.0,
            finesse: 1.0,
            doc,
        };
        // Les dessins de la page : <i data-dessin="Yuzu"></i>.
        let icones = ui.doc.query_selector_all("[data-dessin]")?;
        for i in 0..icones.length() {
            let Some(e) = icones.get(i).and_then(|n| n.dyn_into::<HtmlElement>().ok()) else { continue };
            let nom = e.get_attribute("data-dessin").unwrap_or_default();
            if let Some(image) = Image::nommee(&nom) {
                ajouter(&e, ui.dessin(&image.pixels())?)?;
            }
        }
        peindre(&ui.canvas("logo"), &logo())?;
        ui.creer_etiquettes()?;
        for e in 0..BETES.len() {
            let b = ui.creer("button", "")?;
            b.set_attribute("data-cmd", &format!("copain-{e}"))?;
            ajouter(&b, ui.creer("canvas", "")?)?;
            ui.el("grille").append_child(&b)?;
        }
        Ok(ui)
    }

    // ---------- Petits outils ----------

    fn el(&self, id: &str) -> HtmlElement {
        self.doc.get_element_by_id(id).expect("élément de la page").unchecked_into()
    }

    fn canvas(&self, id: &str) -> HtmlCanvasElement {
        self.el(id).unchecked_into()
    }

    fn creer(&self, balise: &str, classe: &str) -> Result<HtmlElement, JsValue> {
        let e: HtmlElement = self.doc.create_element(balise)?.unchecked_into();
        if !classe.is_empty() {
            e.set_class_name(classe);
        }
        Ok(e)
    }

    fn dessin(&self, d: &Dessin) -> Result<HtmlElement, JsValue> {
        let c = self.creer("canvas", "")?;
        peindre(c.unchecked_ref(), d)?;
        Ok(c)
    }

    fn classe(&self, e: &HtmlElement, classe: &str, oui: bool) {
        let _ = e.class_list().toggle_with_force(classe, oui);
    }

    pub fn corps(&self, classe: &str, oui: bool) {
        self.classe(&self.corps, classe, oui);
    }

    pub fn voile(&self, oui: bool) {
        self.classe(&self.el("voile"), "la", oui);
    }

    /// Accorde les barres du téléphone au ciel du moment.
    pub fn teindre(&mut self, haut: Rvb, bas: Rvb, dt: f32) {
        self.teintes.1 -= dt;
        if self.teintes.1 > 0.0 || self.teintes.0 == [haut, bas] {
            return;
        }
        self.teintes = ([haut, bas], TEINTE);
        if let Ok(Some(barre)) = self.doc.query_selector("meta[name=theme-color]") {
            let _ = barre.set_attribute("content", &hexa(haut));
        }
        for (bord, couleur) in self.bords.iter_mut().zip([haut, bas]) {
            // Safari ne regarde une bande que lorsqu'elle apparaît : il en faut une neuve à chaque nuance.
            let Ok(neuf) = bord.clone_node().map(|n| n.unchecked_into::<HtmlElement>()) else { continue };
            let _ = neuf.style().set_property("background-color", &hexa(couleur));
            if bord.replace_with_with_node_1(&neuf).is_ok() {
                *bord = neuf;
            }
        }
    }

    /// Accorde la taille des pixels de l'interface à celle du monde.
    pub fn regler_pixel(&mut self, pixel: f32, finesse: f32) {
        (self.pixel, self.finesse) = (pixel, finesse);
        if let Some(racine) = self.doc.document_element().and_then(|e| e.dyn_into::<HtmlElement>().ok()) {
            let _ = racine.style().set_property("--p", &format!("{pixel}px"));
        }
        for i in 0..self.etiquettes.len() {
            if self.etiquettes[i].place.take().is_some() {
                self.classe(&self.etiquettes[i].ancre, "la", false);
            }
        }
    }

    /// Centre du compteur à l'écran, là où volent les yuzus : sa place dans la barre dépliée, même
    /// quand elle est encore cachée (écran d'accueil).
    pub fn centre_compteur(&self) -> (f32, f32) {
        let (barre, c) = (self.el("barre"), &self.compteur);
        let (x, y) = (barre.offset_left() + c.offset_left(), barre.offset_top() + c.offset_top());
        (x as f32 + c.offset_width() as f32 * 0.5, y as f32 + c.offset_height() as f32 * 0.5)
    }

    pub fn bas_barre(&self) -> f32 {
        let barre = self.el("barre");
        (barre.offset_top() + barre.offset_height()) as f32
    }

    /// Bas de la barre du haut et haut de la fiche ouverte : entre les deux, le monde se voit.
    pub fn vue_libre(&self, hauteur: f32) -> (f32, f32) {
        let bas = if self.ouvert == Some(Panneau::Fiche) { self.el("fiche").offset_height() as f32 + 8.0 * self.pixel } else { 0.0 };
        (self.bas_barre(), hauteur - bas)
    }

    // ---------- Compteur ----------

    pub fn compter(&mut self, n: f64, monte: bool) {
        let n = n.floor();
        if n == self.dernier_nombre {
            return;
        }
        self.dernier_nombre = n;
        self.nombre.set_text_content(Some(&nombre(n)));
        if monte {
            self.classe(&self.compteur, if self.miam { "miam-1" } else { "miam-0" }, false);
            self.miam = !self.miam;
            self.classe(&self.compteur, if self.miam { "miam-1" } else { "miam-0" }, true);
        }
    }

    // ---------- Étiquettes ----------

    fn creer_etiquettes(&mut self) -> Result<(), JsValue> {
        for i in 0..=NB_LIEUX {
            let ancre = self.creer("div", "ancre")?;
            let bouton = self.creer("button", "etiquette cadre")?;
            let ligne = self.creer("span", "")?;
            ajouter(&ligne, self.dessin(&Image::PetitYuzu.pixels())?)?;
            let texte = self.creer("b", "")?;
            ligne.append_child(&texte)?;
            if i == ETIQUETTE_ILE {
                ajouter(&bouton, self.creer("small", "")?)?;
                bouton.set_attribute("data-cmd", "ile")?;
            } else {
                bouton.set_attribute("data-cmd", &format!("lieu-{i}"))?;
            }
            bouton.append_child(&ligne)?;
            ancre.append_child(&bouton)?;
            self.el("etiquettes").append_child(&ancre)?;
            self.etiquettes.push(Etiquette { ancre, bouton, ligne, texte, place: None, contenu: None });
        }
        Ok(())
    }

    /// Place une étiquette (bas au milieu, en pixels CSS), ou la cache.
    pub fn etiqueter(&mut self, i: usize, partie: &Partie, vue: Option<(f32, f32, Contenu)>) {
        let finesse = self.finesse;
        let Some((x, y, contenu)) = vue else {
            if self.etiquettes[i].place.take().is_some() {
                self.classe(&self.etiquettes[i].ancre, "la", false);
            }
            return;
        };
        if self.etiquettes[i].contenu != Some(contenu) {
            let _ = self.remplir(i, partie, contenu);
        }
        let e = &mut self.etiquettes[i];
        // Calée sur les pixels de l'écran, elle reste nette.
        let place = ((x * finesse).round() as i32, (y * finesse).round() as i32);
        if e.place != Some(place) {
            let (x, y) = (place.0 as f32 / finesse, place.1 as f32 / finesse);
            let _ = e.ancre.style().set_property("transform", &format!("translate3d({x}px,{y}px,0)"));
            if e.place.is_none() {
                let _ = e.ancre.class_list().add_1("la");
            }
            e.place = Some(place);
        }
    }

    fn remplir(&mut self, i: usize, partie: &Partie, contenu: Contenu) -> Result<(), JsValue> {
        let e = &self.etiquettes[i];
        let nom = if i == ETIQUETTE_ILE { NOMS_ILES[partie.iles.min(NOMS_ILES.len() - 1)] } else { LIEUX[i].nom };
        let genre = |c: Option<Contenu>| c.map(|c| matches!(c, Contenu::Bourgeon));
        if genre(e.contenu) != genre(Some(contenu)) {
            // Un bourgeon à la place du prix, ou l'inverse.
            let bourgeon = contenu == Contenu::Bourgeon;
            self.classe(&e.bouton, "bourgeon", bourgeon);
            e.ligne.set_text_content(None);
            let image = if bourgeon { Image::Fleur } else { Image::PetitYuzu };
            let i = self.creer("i", "")?;
            ajouter(&i, self.dessin(&image.pixels())?)?;
            e.ligne.append_child(&i)?;
            if !bourgeon {
                e.ligne.append_child(&e.texte)?;
            }
        }
        match contenu {
            Contenu::Prix(prix, part) => {
                e.texte.set_text_content(Some(&nombre(prix)));
                let pret = part >= 1.0;
                self.classe(&e.ancre, "pret", pret);
                e.bouton.style().set_property("--part", &format!("{:.0}%", part * 100.0))?;
                e.bouton.set_attribute("aria-label", &format!("{nom}, {} yuzus{}", nombre(prix), if pret { "" } else { ", pas encore" }))?;
                if i == ETIQUETTE_ILE {
                    if let Some(titre) = e.bouton.first_element_child() {
                        titre.set_text_content(Some(nom));
                    }
                }
            }
            Contenu::Bourgeon => {
                self.classe(&e.ancre, "pret", true);
                e.bouton.set_attribute("aria-label", &format!("Embellir : {nom}"))?;
            }
        }
        self.etiquettes[i].contenu = Some(contenu);
        Ok(())
    }

    /// « Pas encore » : l'étiquette fait non de la tête.
    pub fn refuser(&self, i: usize) {
        self.secouer(&self.etiquettes[i].ancre);
    }

    pub fn refuser_embellir(&self) {
        self.secouer(&self.el("embellir"));
    }

    fn secouer(&self, e: &HtmlElement) {
        self.classe(e, "non", false);
        let _ = e.offset_width(); // relance l'animation
        self.classe(e, "non", true);
    }

    // ---------- Panneaux ----------

    pub fn ouvrir(&mut self, p: Panneau) {
        if self.ouvert == Some(p) {
            return;
        }
        let avant = self.doc.active_element().and_then(|e| e.dyn_into::<HtmlElement>().ok());
        self.replier();
        self.avant = avant;
        self.ouvert = Some(p);
        let e = self.el(p.id());
        self.classe(&e, "ouvert", true);
        self.corps("fiche", p == Panneau::Fiche);
        viser(&e);
    }

    pub fn fermer(&mut self) {
        if self.ouvert.is_some() {
            self.replier();
            if let Some(e) = self.avant.take() {
                viser(&e);
            }
        }
    }

    fn replier(&mut self) {
        if let Some(p) = self.ouvert.take() {
            self.classe(&self.el(p.id()), "ouvert", false);
            self.corps("fiche", false);
        }
        self.certain(false);
    }

    /// Remplit la fiche d'un lieu bâti. `neuve` : une fleur vient d'éclore.
    pub fn fiche(&self, lieu: usize, partie: &Partie, neuve: bool) -> Result<(), JsValue> {
        let n = partie.niveaux[lieu];
        self.el("fiche-nom").set_text_content(Some(LIEUX[lieu].nom));
        let fleurs = self.el("fleurs");
        fleurs.set_text_content(None);
        fleurs.set_attribute("aria-label", &format!("{n} fleurs sur {NIVEAU_MAX}"))?;
        for i in 0..NIVEAU_MAX {
            let e = self.creer("i", if neuve && i + 1 == n { "neuve" } else { "" })?;
            let image = if i < n { Image::Fleur } else { Image::FleurVide };
            ajouter(&e, self.dessin(&image.pixels())?)?;
            fleurs.append_child(&e)?;
        }
        let effet = self.el("fiche-effet");
        effet.set_text_content(None);
        let detail = |image: Image, texte: &str| -> Result<(), JsValue> {
            let s = self.creer("span", "")?;
            ajouter(&s, self.dessin(&image.pixels())?)?;
            let t = self.creer("span", "")?;
            t.set_text_content(Some(texte));
            s.append_child(&t)?;
            effet.append_child(&s)?;
            Ok(())
        };
        let ici = nombre(gain(lieu, n));
        self.classe(&self.el("fiche"), "complet", n == NIVEAU_MAX);
        if n < NIVEAU_MAX {
            detail(Image::PetitYuzu, &format!("{ici} → {}", nombre(gain(lieu, n + 1))))?;
            if places(lieu, n + 1) > places(lieu, n) {
                detail(Image::Patte, "+1 place")?;
            }
        } else {
            detail(Image::PetitYuzu, &format!("{ici} par visite"))?;
        }
        if let Some(prix) = partie.prix_lieu(lieu) {
            self.el("fiche-prix").set_text_content(Some(&nombre(prix)));
        }
        Ok(())
    }

    /// Part du prix déjà réunie : à 1, le bouton s'allume.
    pub fn part_fiche(&self, part: f32) {
        let b = self.el("embellir");
        let etat = if part >= 1.0 { "false" } else { "true" };
        if b.get_attribute("aria-disabled").as_deref() != Some(etat) {
            let _ = b.set_attribute("aria-disabled", etat);
        }
        let _ = b.style().set_property("--part", &format!("{:.0}%", part * 100.0));
    }

    pub fn reglages(&self, musique: bool, sons: bool) {
        for (id, oui) in [("r-musique", musique), ("r-sons", sons)] {
            let _ = self.el(id).set_attribute("aria-checked", if oui { "true" } else { "false" });
        }
    }

    /// Demande confirmation avant de tout effacer.
    pub fn certain(&self, oui: bool) {
        self.classe(&self.el("reglages"), "certain", oui);
    }

    pub fn retour(&mut self, gain: f64) {
        self.el("retour-gain").set_text_content(Some(&nombre(gain)));
        self.ouvrir(Panneau::Retour);
    }

    // ---------- Album ----------

    pub fn portrait_pret(&self, bete: usize) -> bool {
        self.portraits[bete].is_some()
    }

    pub fn recevoir_portrait(&mut self, bete: usize, portraits: Portraits) {
        self.portraits[bete] = Some(portraits);
    }

    /// Montre l'album, ouvert à la page d'une bête.
    pub fn album(&self, partie: &Partie, page: usize) -> Result<(), JsValue> {
        let vu = |e: usize| partie.copains & (1 << e) != 0;
        let boutons = self.doc.query_selector_all("#grille button")?;
        for (e, p) in self.portraits.iter().enumerate() {
            let Some(b) = boutons.get(e as u32).and_then(|b| b.dyn_into::<HtmlElement>().ok()) else { continue };
            b.set_attribute("aria-label", if vu(e) { BETES[e].nom } else { "Pas encore venu" })?;
            b.set_attribute("aria-pressed", if e == page { "true" } else { "false" })?;
            if let (Some(c), Some(p)) = (b.first_element_child(), p) {
                peindre(c.unchecked_ref(), &if vu(e) { p.petit.clone() } else { silhouette(&p.petit) })?;
            }
        }
        if let Some(p) = &self.portraits[page] {
            peindre(&self.canvas("copain-image"), &if vu(page) { p.grand.clone() } else { silhouette(&p.grand) })?;
        }
        self.el("copain-nom").set_text_content(Some(if vu(page) { BETES[page].nom } else { "???" }));
        let mot = if vu(page) {
            BETES[page].mot.replace('\'', "’")
        } else {
            format!("On dit qu’il aime l’{}.", NOMS_ILES[page / 2].replacen('Î', "î", 1))
        };
        self.el("copain-mot").set_text_content(Some(&mot));
        Ok(())
    }

    pub fn nouveau_copain(&self, oui: bool) {
        self.classe(&self.el("b-album"), "nouveau", oui);
    }

    // ---------- Messages ----------

    pub fn annoncer(&mut self, titre: &'static str) {
        self.messages.push_back(Message::Titre(titre));
    }

    /// Annonce une bête jamais vue, avec son portrait.
    pub fn presenter(&mut self, bete: usize) {
        self.messages.push_back(Message::Copain(bete));
    }

    /// Bas du message affiché sous la barre du haut (pixels CSS), ou 0.
    pub fn bas_annonce(&self) -> f32 {
        if self.message > 0.0 { self.bas_message } else { 0.0 }
    }

    /// Une autre partie commence : plus rien à dire de la précédente.
    pub fn oublier(&mut self) {
        self.messages.clear();
        self.message = 0.0;
        self.classe(&self.el("ruban"), "la", false);
        self.nouveau_copain(false);
    }

    pub fn conseiller(&mut self, texte: Option<&'static str>) {
        if self.conseil != texte {
            self.conseil = texte;
            let e = self.el("conseil");
            if let Some(t) = texte {
                e.set_text_content(Some(t));
            }
            self.classe(&e, "la", texte.is_some());
        }
    }

    /// La petite main qui montre où toucher ; `glisse` : elle montre un geste vers le bas.
    pub fn montrer(&mut self, ou: Option<(f32, f32)>, glisse: bool) {
        let ou = ou.map(|(x, y)| (x.round() as i32, y.round() as i32, glisse));
        if ou == self.main_ici {
            return;
        }
        if let Some((x, y, glisse)) = ou {
            let _ = self.main.style().set_property("transform", &format!("translate3d({x}px,{y}px,0)"));
            self.classe(&self.main, "glisse", glisse);
        }
        self.classe(&self.main, "la", ou.is_some());
        self.main_ici = ou;
    }

    pub fn avancer(&mut self, dt: f32) {
        if self.message > 0.0 {
            self.message -= dt;
            if self.message <= 0.0 {
                self.classe(&self.el("ruban"), "la", false);
                self.message = -0.45;
            }
        } else if self.message < 0.0 {
            self.message = (self.message + dt).min(0.0);
        } else if let Some(m) = self.messages.pop_front() {
            let _ = self.derouler(m);
            self.message = LECTURE;
        }
    }

    fn derouler(&mut self, message: Message) -> Result<(), JsValue> {
        let e = self.el("ruban");
        e.set_text_content(None);
        let texte = self.creer("span", "")?;
        match message {
            Message::Titre(titre) => texte.set_text_content(Some(titre)),
            Message::Copain(b) => {
                if let Some(p) = &self.portraits[b] {
                    ajouter(&e, self.dessin(&p.petit)?)?;
                }
                for (balise, t) in [("small", "Nouveau copain !"), ("span", BETES[b].nom)] {
                    let ligne = self.creer(balise, "")?;
                    ligne.set_text_content(Some(t));
                    ajouter(&texte, ligne)?;
                }
            }
        }
        ajouter(&e, texte)?;
        self.classe(&e, "la", true);
        self.bas_message = (e.offset_top() + e.offset_height()) as f32;
        Ok(())
    }
}

/// Donne le clavier à un élément, sans que la page se décale pour aller le chercher hors de l'écran.
fn viser(e: &HtmlElement) {
    let sur_place = FocusOptions::new();
    sur_place.set_prevent_scroll(true);
    let _ = e.focus_with_options(&sur_place);
}

fn hexa(c: Rvb) -> String {
    let [r, v, b] = c.map(|x| (x * 255.0).round() as u8);
    format!("#{r:02x}{v:02x}{b:02x}")
}

fn ajouter(parent: &HtmlElement, enfant: HtmlElement) -> Result<(), JsValue> {
    parent.append_child(&enfant).map(|_| ())
}

/// Pose un dessin sur une toile, à la taille des pixels d'art.
fn peindre(c: &HtmlCanvasElement, (w, h, octets): &Dessin) -> Result<(), JsValue> {
    c.set_width(*w as u32);
    c.set_height(*h as u32);
    c.style().set_property("width", &format!("calc(var(--p) * {w})"))?;
    c.style().set_property("height", &format!("calc(var(--p) * {h})"))?;
    let ctx: CanvasRenderingContext2d = c.get_context("2d")?.ok_or("dessin impossible")?.dyn_into()?;
    let image = ImageData::new_with_u8_clamped_array_and_sh(Clamped(octets), *w as u32, *h as u32)?;
    ctx.put_image_data(&image, 0.0, 0.0)
}

/// Ombre chinoise d'une bête pas encore rencontrée.
fn silhouette((w, h, octets): &Dessin) -> Dessin {
    let teinte = |p: &[u8]| if p[3] > 0 { [0xD8, 0xC9, 0xDE, 255] } else { [0; 4] };
    (*w, *h, octets.chunks(4).flat_map(teinte).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commandes_de_la_page() {
        // Chaque bouton de la page est compris, et chaque dessin demandé existe.
        let page = include_str!("../web/index.html");
        for morceau in page.split("data-cmd=\"").skip(1) {
            let nom = morceau.split('"').next().unwrap();
            assert!(Commande::lire(nom).is_some(), "commande inconnue : {nom}");
        }
        for morceau in page.split("data-dessin=\"").skip(1) {
            let nom = morceau.split('"').next().unwrap();
            assert!(Image::nommee(nom).is_some(), "dessin inconnu : {nom}");
        }
        assert_eq!(Commande::lire("lieu-9"), Some(Commande::Lieu(9)));
        assert_eq!(Commande::lire("lieu-10"), None);
        assert_eq!(Commande::lire("n'importe quoi"), None);
        // Les règles strictes de la page : ni style ni script en ligne.
        assert!(!page.contains("style=\"") && !page.contains("<script>") && !page.contains(" onclick"));
    }

    #[test]
    fn page_complete() {
        let page = include_str!("../web/index.html");
        for id in [
            "jeu", "etiquettes", "barre", "b-album", "compteur", "nombre", "ruban", "main", "conseil", "fiche", "fiche-nom",
            "fleurs", "fiche-effet", "embellir", "fiche-prix", "album", "copain-image", "copain-nom", "copain-mot", "grille",
            "reglages", "r-musique", "r-sons", "retour", "retour-gain", "titre", "logo", "voile", "chargement",
            "bord-haut", "bord-bas",
        ] {
            assert_eq!(page.matches(&format!("id=\"{id}\"")).count(), 1, "#{id}");
        }
    }
}
