//! La page autour de l'île : barre, dialogues, et une « page » unique que le jeu remplit selon les
//! besoins (sac, carnet, boutique, lettre, réglages…).

use wasm_bindgen::{Clamped, JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, Document, Element, HtmlCanvasElement, HtmlElement, HtmlInputElement, ImageData};

use crate::icones::nommee;
use crate::logo::logo;
use crate::toile::{Couleur, Image};

/// Une case de la grille : un objet du sac, une découverte du carnet, un article.
pub struct Case {
    pub image: Image,
    pub nom: String,
    pub note: String,
    pub choisi: bool,
    pub neuf: bool,
}

pub struct Action {
    pub texte: String,
    /// Prix en boutons, affiché avec son dessin.
    pub prix: Option<u32>,
    pub premier: bool,
    pub possible: bool,
}

impl Action {
    pub fn new(texte: &str) -> Action {
        Action { texte: texte.into(), prix: None, premier: false, possible: true }
    }
    pub fn premiere(texte: &str) -> Action {
        Action { premier: true, ..Action::new(texte) }
    }
    pub fn prix(self, prix: u32, possible: bool) -> Action {
        Action { prix: Some(prix), possible, ..self }
    }
    pub fn si(self, possible: bool) -> Action {
        Action { possible, ..self }
    }
}

pub enum Valeur {
    Mot(String),
    Teinte(Couleur),
}

#[derive(Default)]
pub struct Detail {
    pub image: Option<Image>,
    pub nom: String,
    pub texte: String,
    /// Cœurs gagnés, sur cinq.
    pub coeurs: Option<usize>,
}

#[derive(Default)]
pub struct Page {
    /// Style de la page (classe CSS).
    pub classe: &'static str,
    pub titre: String,
    pub onglets: Vec<&'static str>,
    pub onglet: usize,
    pub portrait: Option<Image>,
    /// Choix à flèches : nom et valeur.
    pub lignes: Vec<(&'static str, Valeur)>,
    pub grille: Vec<Case>,
    pub texte: String,
    pub signe: String,
    pub detail: Option<Detail>,
    pub actions: Vec<Action>,
    /// On n'en sort que par ses boutons.
    pub fermee: bool,
}

pub struct Interface {
    doc: Document,
    corps: HtmlElement,
    ruban: f32,
    conseil: f32,
    dit: String,
    teintes: [Couleur; 2],
}

const CLASSES: [&str; 5] = ["carte", "lettre", "nommer", "fermee", "simple"];

/// Peint une image dans un canvas, à la taille des pixels d'art.
fn peindre(c: &HtmlCanvasElement, i: &Image) -> Result<(), JsValue> {
    c.set_width(i.w.max(1) as u32);
    c.set_height(i.h.max(1) as u32);
    let ctx: CanvasRenderingContext2d = c.get_context("2d")?.ok_or("pas de toile")?.dyn_into()?;
    let octets = i.octets();
    ctx.put_image_data(&ImageData::new_with_u8_clamped_array_and_sh(Clamped(&octets), i.w as u32, i.h as u32)?, 0.0, 0.0)?;
    let s = c.style();
    s.set_property("width", &format!("calc(var(--p) * {})", i.w))?;
    s.set_property("height", &format!("calc(var(--p) * {})", i.h))
}

impl Interface {
    pub fn new(doc: Document) -> Result<Interface, JsValue> {
        let corps = doc.body().ok_or("page vide")?;
        let ui = Interface { doc, corps, ruban: 0.0, conseil: 0.0, dit: String::new(), teintes: [0; 2] };
        let dessins = ui.doc.query_selector_all("[data-dessin]")?;
        for n in 0..dessins.length() {
            let e: Element = dessins.item(n).ok_or("dessin")?.dyn_into()?;
            if let Some(i) = e.get_attribute("data-dessin").and_then(|nom| nommee(&nom)) {
                e.append_child(&ui.toile(&i)?.into())?;
            }
        }
        peindre(&ui.el("logo").dyn_into::<HtmlCanvasElement>()?, &logo())?;
        Ok(ui)
    }

    fn el(&self, id: &str) -> HtmlElement {
        self.doc.get_element_by_id(id).unwrap_or_else(|| panic!("#{id} manque")).unchecked_into()
    }

    fn cree(&self, genre: &str, classe: &str) -> Result<HtmlElement, JsValue> {
        let e = self.doc.create_element(genre)?;
        if !classe.is_empty() {
            e.set_class_name(classe);
        }
        Ok(e.unchecked_into())
    }

    fn toile(&self, i: &Image) -> Result<HtmlCanvasElement, JsValue> {
        let c: HtmlCanvasElement = self.cree("canvas", "")?.dyn_into()?;
        peindre(&c, i)?;
        Ok(c)
    }

    fn bouton(&self, classe: &str, cmd: &str, n: usize) -> Result<HtmlElement, JsValue> {
        let b = self.cree("button", classe)?;
        b.set_attribute("data-cmd", cmd)?;
        b.set_attribute("data-n", &n.to_string())?;
        Ok(b)
    }

    pub fn regler_pixel(&self, p: f32) {
        if let Some(e) = self.doc.document_element() {
            let _ = e.unchecked_into::<HtmlElement>().style().set_property("--p", &format!("{p}px"));
        }
    }

    pub fn corps(&self, classe: &str, oui: bool) {
        let _ = self.corps.class_list().toggle_with_force(classe, oui);
    }

    pub fn a_classe(&self, classe: &str) -> bool {
        self.corps.class_list().contains(classe)
    }

    pub fn horloge(&self, heure: &str, date: &str) {
        self.ecrire("heure", heure);
        self.ecrire("date", date);
    }

    pub fn boutons(&self, n: u32, saute: bool) {
        self.ecrire("boutons", &nombre(n));
        if saute {
            relancer(&self.el("compteur"), "hop");
        }
    }

    fn ecrire(&self, id: &str, texte: &str) {
        let e = self.el(id);
        if e.text_content().as_deref() != Some(texte) {
            e.set_text_content(Some(texte));
        }
    }

    pub fn neuf(&self, id: &str, oui: bool) {
        let _ = self.el(id).class_list().toggle_with_force("neuf", oui);
    }

    /// Un meuble est-il choisi, dans l'atelier ?
    pub fn atelier(&self, choisi: bool) {
        for id in ["a-tourner", "a-ranger"] {
            let _ = self.el(id).set_attribute("aria-disabled", if choisi { "false" } else { "true" });
        }
    }

    /// Donne aux barres du téléphone la couleur du sol ou de la nuit.
    pub fn teindre(&mut self, haut: Couleur, bas: Couleur) {
        if self.teintes == [haut, bas] {
            return;
        }
        self.teintes = [haut, bas];
        let hexa = |c: Couleur| format!("#{:06x}", c & 0xFFFFFF);
        if let Ok(Some(m)) = self.doc.query_selector("meta[name=theme-color]") {
            let _ = m.set_attribute("content", &hexa(haut));
        }
        for (id, c) in [("bord-haut", haut), ("bord-bas", bas)] {
            // Safari ne regarde une bande que lorsqu'elle apparaît : il en faut une neuve à chaque nuance.
            let vieux = self.el(id);
            if let Ok(neuf) = vieux.clone_node().map(|n| n.unchecked_into::<HtmlElement>()) {
                let _ = neuf.style().set_property("background-color", &hexa(c));
                let _ = vieux.replace_with_with_node_1(&neuf);
            }
        }
    }

    // ---------- Messages ----------

    pub fn annoncer(&mut self, image: Option<&Image>, titre: &str, mot: &str, duree: f32) {
        let r = self.el("ruban");
        r.set_text_content(None);
        let faire = || -> Result<(), JsValue> {
            if let Some(i) = image {
                r.append_child(&self.toile(i)?.into())?;
            }
            let s = self.cree("span", "")?;
            let b = self.cree("b", "")?;
            b.set_text_content(Some(titre));
            s.append_child(&b)?;
            if !mot.is_empty() {
                let m = self.cree("small", "")?;
                m.set_text_content(Some(mot));
                s.append_child(&m)?;
            }
            r.append_child(&s)?;
            r.class_list().add_1("la")
        };
        let _ = faire();
        self.ruban = duree;
    }

    pub fn taire_ruban(&mut self) {
        self.ruban = self.ruban.min(0.01);
    }

    pub fn conseiller(&mut self, texte: &str, duree: f32) {
        self.ecrire("conseil", texte);
        let _ = self.el("conseil").class_list().add_1("la");
        self.conseil = duree;
    }

    pub fn conseil_ouvert(&self) -> bool {
        self.conseil > 0.0
    }

    pub fn taire_conseil(&mut self) {
        self.conseil = self.conseil.min(0.01);
    }

    pub fn avancer(&mut self, dt: f32) {
        for (id, reste) in [("ruban", &mut self.ruban), ("conseil", &mut self.conseil)] {
            if *reste > 0.0 {
                *reste -= dt;
                if *reste <= 0.0 {
                    if let Some(e) = self.doc.get_element_by_id(id) {
                        let _ = e.class_list().remove_1("la");
                    }
                }
            }
        }
    }

    // ---------- Dialogue ----------

    /// `n` : nombre de lettres déjà dites. Le reste garde sa place, invisible : rien ne saute.
    pub fn dire(&mut self, qui: &str, teinte: Couleur, texte: &str, n: usize) {
        self.ecrire("qui", qui);
        let _ = self.el("qui").style().set_property("--fond", &format!("#{:06x}", teinte & 0xFFFFFF));
        self.dit = texte.into();
        self.corps("parle", true);
        self.devoiler(n);
    }

    pub fn devoiler(&self, n: usize) {
        let coupe = self.dit.char_indices().nth(n).map_or(self.dit.len(), |c| c.0);
        self.ecrire("dit", &self.dit[..coupe]);
        self.ecrire("a-dire", &self.dit[coupe..]);
    }

    pub fn reponses(&self, choix: &[&str]) {
        let r = self.el("reponses");
        r.set_text_content(None);
        for (n, c) in choix.iter().enumerate() {
            if let Ok(b) = self.bouton(if n == 0 { "cadre premier" } else { "cadre" }, "repondre", n) {
                b.set_text_content(Some(c));
                let _ = r.append_child(&b);
            }
        }
    }

    pub fn se_taire(&self) {
        self.corps("parle", false);
        self.reponses(&[]);
    }

    // ---------- La page ----------

    pub fn montrer(&mut self, p: &Page) {
        if let Err(e) = self.remplir(p) {
            web_sys::console::error_1(&e);
        }
    }

    fn remplir(&mut self, p: &Page) -> Result<(), JsValue> {
        let page = self.el("page");
        let ouverte = self.a_classe("page");
        self.ecrire("page-titre", &p.titre);
        for c in CLASSES {
            page.class_list().toggle_with_force(c, c == p.classe || (c == "fermee" && p.fermee))?;
        }

        let o = self.el("onglets");
        o.set_text_content(None);
        for (n, nom) in p.onglets.iter().enumerate() {
            let b = self.bouton("", "onglet", n)?;
            b.set_attribute("role", "tab")?;
            b.set_attribute("aria-selected", if n == p.onglet { "true" } else { "false" })?;
            b.set_text_content(Some(nom));
            o.append_child(&b)?;
        }
        let r = self.el("portrait");
        r.set_text_content(None);
        if let Some(i) = &p.portrait {
            r.append_child(&self.toile(i)?.into())?;
        }

        let l = self.el("lignes");
        l.set_text_content(None);
        for (n, (nom, valeur)) in p.lignes.iter().enumerate() {
            let e = self.cree("div", "ligne")?;
            let s = self.cree("span", "")?;
            s.set_text_content(Some(nom));
            let v = self.cree("b", "")?;
            match valeur {
                Valeur::Mot(m) => v.set_text_content(Some(m)),
                Valeur::Teinte(c) => {
                    let t = self.cree("div", "teinte")?;
                    t.style().set_property("background", &format!("#{:06x}", c & 0xFFFFFF))?;
                    v.append_child(&t)?;
                }
            }
            e.append_child(&s)?;
            for (cmd, dessin, mot) in [("moins", "Gauche", "avant"), ("", "", ""), ("plus", "Droite", "après")] {
                if cmd.is_empty() {
                    e.append_child(&v)?;
                    continue;
                }
                let b = self.bouton("", cmd, n)?;
                b.set_attribute("aria-label", &format!("{nom}, {mot}"))?;
                if let Some(i) = nommee(dessin) {
                    b.append_child(&self.toile(&i)?.into())?;
                }
                e.append_child(&b)?;
            }
            l.append_child(&e)?;
        }

        let g = self.el("grille");
        let haut = g.scroll_top();
        g.set_text_content(None);
        for (n, c) in p.grille.iter().enumerate() {
            let b = self.bouton("case", "case", n)?;
            b.set_attribute("aria-label", &c.nom)?;
            b.set_attribute("aria-pressed", if c.choisi { "true" } else { "false" })?;
            b.append_child(&self.toile(&c.image)?.into())?;
            if !c.note.is_empty() {
                let s = self.cree("small", "")?;
                s.set_text_content(Some(&c.note));
                b.append_child(&s)?;
            }
            if c.neuf {
                let s = self.cree("span", "neuf")?;
                if let Some(i) = nommee("Coche") {
                    s.append_child(&self.toile(&i)?.into())?;
                }
                b.append_child(&s)?;
            }
            g.append_child(&b)?;
        }
        g.set_scroll_top(if ouverte { haut } else { 0 });

        self.ecrire("texte", &p.texte);
        self.ecrire("signe", &p.signe);
        let d = self.el("detail");
        d.set_text_content(None);
        if let Some(q) = &p.detail {
            if let Some(i) = &q.image {
                d.append_child(&self.toile(i)?.into())?;
            }
            let t = self.cree("div", "")?;
            let h = self.cree("h3", "")?;
            h.set_text_content(Some(&q.nom));
            t.append_child(&h)?;
            if let Some(n) = q.coeurs {
                let c = self.cree("div", "coeurs")?;
                for k in 0..5 {
                    if let Some(i) = nommee(if k < n { "Coeur" } else { "CoeurVide" }) {
                        c.append_child(&self.toile(&i)?.into())?;
                    }
                }
                t.append_child(&c)?;
            }
            let m = self.cree("p", "")?;
            m.set_text_content(Some(&q.texte));
            t.append_child(&m)?;
            d.append_child(&t)?;
        }
        let a = self.el("actions");
        a.set_text_content(None);
        for (n, q) in p.actions.iter().enumerate() {
            let b = self.bouton(if q.premier { "cadre premier" } else { "cadre" }, "action", n)?;
            b.set_attribute("aria-disabled", if q.possible { "false" } else { "true" })?;
            let s = self.cree("span", "")?;
            s.set_text_content(Some(&q.texte));
            b.append_child(&s)?;
            if let Some(prix) = q.prix {
                if let Some(i) = nommee("PetitBouton") {
                    b.append_child(&self.toile(&i)?.into())?;
                }
                let s = self.cree("b", "")?;
                s.set_text_content(Some(&nombre(prix)));
                b.append_child(&s)?;
            }
            a.append_child(&b)?;
        }
        self.corps("page", true);
        if !ouverte {
            let _ = page.focus();
        }
        Ok(())
    }

    pub fn fermer(&self) {
        self.corps("page", false);
        if let Some(e) = self.doc.active_element() {
            let _ = e.unchecked_into::<HtmlElement>().blur();
        }
    }

    pub fn nom(&self) -> String {
        self.el("nom").unchecked_into::<HtmlInputElement>().value().trim().chars().take(12).collect()
    }

    pub fn regler_nom(&self, nom: &str) {
        self.el("nom").unchecked_into::<HtmlInputElement>().set_value(nom);
    }

    /// Ouvre le champ du nom, avec le clavier du téléphone.
    pub fn viser_nom(&self) {
        let _ = self.el("nom").focus();
    }

    /// Le joueur est en train d'écrire : les touches sont pour le champ.
    pub fn ecrit(&self) -> bool {
        self.doc.active_element().is_some_and(|e| e.id() == "nom")
    }
}

/// Relance une animation CSS.
fn relancer(e: &HtmlElement, classe: &str) {
    let _ = e.class_list().remove_1(classe);
    let _ = e.offset_width();
    let _ = e.class_list().add_1(classe);
}

/// 12 500 : des espaces fines entre les milliers.
pub fn nombre(n: u32) -> String {
    let s = n.to_string();
    let mut r = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            r.push('\u{202f}');
        }
        r.push(c);
    }
    r
}
