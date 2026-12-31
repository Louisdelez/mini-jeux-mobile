//! La page autour de la maison : la barre, les cinq pièces, et un panneau unique que le jeu remplit selon
//! les besoins (frigo, armoire, album, histoire, réglages…).

use wasm_bindgen::{Clamped, JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, Document, Element, HtmlCanvasElement, HtmlElement, HtmlInputElement, ImageData};

use crate::decor::LIEUX;
use crate::objets::{bouton, nommee};
use crate::toile::{Couleur, Image, mele};

/// Une case de la grille : un goûter, un chapeau, un pompon de l'album.
pub struct Case {
    pub image: Image,
    pub nom: String,
    pub note: String,
    pub choisi: bool,
    /// Petit dessin posé dans le coin.
    pub marque: Option<&'static str>,
}

pub struct Action {
    pub texte: String,
    /// Prix en étoiles, affiché avec son dessin.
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
}

pub enum Valeur {
    /// Choix à flèches.
    Mot(String),
    /// Oui ou non.
    Bascule(bool),
}

#[derive(Default)]
pub struct Detail {
    pub image: Option<Image>,
    pub nom: String,
    pub texte: String,
    /// Cœurs gagnés, sur cinq.
    pub coeurs: Option<usize>,
    /// Part du chemin parcouru, de 0 à 1.
    pub chemin: Option<f32>,
}

#[derive(Default)]
pub struct Page {
    /// Style de la page (classe CSS).
    pub classe: &'static str,
    pub titre: String,
    pub onglets: Vec<&'static str>,
    pub onglet: usize,
    /// Réglages : nom et valeur.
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
    teintes: [Couleur; 2],
    /// Remplissage affiché des cinq boutons et du cœur, en pixels.
    niveaux: [i32; 6],
}

const CLASSES: [&str; 8] = ["lettre", "nommer", "histoire", "menu", "trois", "tetes", "album", "fermee"];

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
        let ui = Interface { doc, corps, ruban: 0.0, conseil: 0.0, teintes: [0; 2], niveaux: [-1; 6] };
        let dessins = ui.doc.query_selector_all("[data-dessin]")?;
        for n in 0..dessins.length() {
            let e: Element = dessins.item(n).ok_or("dessin")?.dyn_into()?;
            if let Some(i) = e.get_attribute("data-dessin").and_then(|nom| nommee(&nom)) {
                e.append_child(&ui.toile(&i)?.into())?;
            }
        }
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

    pub fn etoiles(&self, n: u32, saute: bool) {
        self.ecrire("etoiles", &nombre(n));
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

    pub fn prenom(&self, nom: &str) {
        self.ecrire("prenom", nom);
    }

    /// Ce qu'il reste de chaque besoin se lit dans le dessin des boutons : il pâlit par le haut.
    /// Les cinq premiers : les pièces, de gauche à droite ; le dernier : la tendresse.
    pub fn niveaux(&mut self, n: [f32; 6]) {
        const NOMS: [&str; 5] = ["cuisine", "bain", "salon", "chambre", "jardin"];
        for (k, v) in n.into_iter().enumerate() {
            let pas = (v.clamp(0.0, 1.0) * 18.0).round() as i32;
            if self.niveaux[k] == pas {
                continue;
            }
            self.niveaux[k] = pas;
            let (id, image) = match NOMS.get(k) {
                Some(nom) => (format!("n-{nom}"), bouton(nom, pas as f32 / 18.0)),
                None => ("coeur".into(), coeur(pas as f32 / 18.0)),
            };
            if let Ok(c) = self.el(&id).dyn_into::<HtmlCanvasElement>() {
                let _ = peindre(&c, &image);
            }
        }
    }

    /// Montre dans quelle pièce on est.
    pub fn piece(&self, rang: usize) {
        for k in 0..LIEUX.len() {
            let _ = self.el(&format!("p-{k}")).set_attribute("aria-pressed", if k == rang { "true" } else { "false" });
        }
    }

    /// Un point sur un bouton : il s'y passe quelque chose.
    pub fn neuf(&self, id: &str, oui: bool) {
        let _ = self.el(id).class_list().toggle_with_force("neuf", oui);
    }

    /// Le mot du souffle, ou le score d'un petit jeu.
    pub fn guider(&self, texte: &str) {
        self.ecrire("guide", texte);
    }

    /// Haut du premier élément posé en bas de l'écran (pixels CSS).
    pub fn haut_des_pieces(&self) -> f32 {
        self.el("pieces").offset_top() as f32
    }

    /// Haut du panneau, une fois ouvert (pixels CSS).
    pub fn haut_du_panneau(&self) -> f32 {
        self.el("page").offset_top() as f32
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
        let l = self.el("lignes");
        l.set_text_content(None);
        for (n, (nom, valeur)) in p.lignes.iter().enumerate() {
            let s = self.cree("span", "")?;
            s.set_text_content(Some(nom));
            let e = match valeur {
                Valeur::Bascule(oui) => {
                    let e = self.bouton("ligne bascule", "ligne", n)?;
                    e.set_attribute("role", "switch")?;
                    e.set_attribute("aria-checked", if *oui { "true" } else { "false" })?;
                    e.append_child(&s)?;
                    e.append_child(&self.cree("i", "")?.into())?;
                    e
                }
                Valeur::Mot(m) => {
                    let e = self.cree("div", "ligne")?;
                    e.append_child(&s)?;
                    let v = self.cree("b", "")?;
                    v.set_text_content(Some(m));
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
                    e
                }
            };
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
            if matches!(p.classe, "menu" | "trois") {
                let s = self.cree("span", "mot")?;
                s.set_text_content(Some(&c.nom));
                b.append_child(&s)?;
            }
            if let Some(marque) = c.marque {
                let s = self.cree("span", "marque")?;
                if let Some(i) = nommee(marque) {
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
            if let Some(k) = q.chemin {
                let j = self.cree("div", "jauge")?;
                let r = self.cree("i", "")?;
                r.style().set_property("width", &format!("calc(var(--p) * {})", (k * 72.0).round()))?;
                j.append_child(&r)?;
                t.append_child(&j)?;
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
                if let Some(i) = nommee("PetiteEtoile") {
                    b.append_child(&self.toile(&i)?.into())?;
                }
                let s = self.cree("b", "")?;
                s.set_text_content(Some(&nombre(prix)));
                b.append_child(&s)?;
            }
            a.append_child(&b)?;
        }
        self.corps("page", true);
        self.corps("nommer", p.classe == "nommer");
        if !ouverte {
            let _ = page.focus();
        }
        Ok(())
    }

    pub fn fermer(&self) {
        self.corps("page", false);
        self.corps("nommer", false);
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

    /// Le joueur est en train d'écrire : les touches sont pour le champ.
    pub fn ecrit(&self) -> bool {
        self.doc.active_element().is_some_and(|e| e.id() == "nom")
    }
}

/// Le cœur de la barre : il se remplit de rose par le bas, à mesure des câlins.
fn coeur(plein: f32) -> Image {
    let mut i = nommee("Coeur").unwrap_or_default();
    let vide = ((1.0 - plein) * i.h as f32).round() as i32;
    let source = i.clone();
    i.teindre(|c, x, y| {
        let bord = [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().any(|(a, b)| source.lire(x + a, y + b) == 0);
        if y < vide && !bord { mele(mele(c, 0xFFFBF4, 0.62), 0xEADDE6, 0.3) } else { c }
    });
    i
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
