//! Mousseline : une petite île toute douce à habiter. On pêche, on cueille, on papote, on décore ;
//! il n'y a rien à perdre et rien ne presse.

pub mod boutique;
pub mod chemin;
pub mod couleurs;
pub mod icones;
pub mod ile;
pub mod logo;
pub mod maisons;
pub mod maths;
pub mod meubles;
pub mod monde;
pub mod musique;
pub mod nature;
pub mod objets;
pub mod paroles;
pub mod partie;
pub mod persos;
pub mod pieces;
pub mod rendu;
pub mod scene;
pub mod temps;
pub mod toile;
pub mod voisins;

mod audio;
mod interface;
mod jeu;

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::prelude::*;
use web_sys::{AddEventListenerOptions, Element, Event, EventTarget, HtmlCanvasElement, KeyboardEvent, PointerEvent, VisibilityState};

use jeu::Jeu;

type Partage = Rc<RefCell<Jeu>>;

#[wasm_bindgen(start)]
pub fn demarrer() -> Result<(), JsValue> {
    std::panic::set_hook(Box::new(|info| web_sys::console::error_1(&info.to_string().into())));
    let fenetre = web_sys::window().ok_or("pas de fenêtre")?;
    let doc = fenetre.document().ok_or("pas de page")?;
    let canvas: HtmlCanvasElement = doc.get_element_by_id("jeu").ok_or("#jeu manque")?.dyn_into()?;
    let jeu = Rc::new(RefCell::new(Jeu::new(fenetre.clone(), canvas.clone())?));

    // Boutons
    ecouter(&doc, "click", &jeu, |j, e: Event| {
        let bouton = e.target().and_then(|c| c.dyn_into::<Element>().ok()).and_then(|c| c.closest("[data-cmd]").ok()?);
        if let Some(b) = bouton {
            let n = b.get_attribute("data-n").and_then(|n| n.parse().ok()).unwrap_or(0);
            if let Some(cmd) = b.get_attribute("data-cmd") {
                j.commander(&cmd, n);
            }
        }
    });

    // Au doigt, le moteur de Safari n'envoie pas toujours de clic à un élément qui n'est ni un bouton ni
    // écouté directement : la bulle a donc sa propre écoute.
    let bulle = doc.get_element_by_id("bulle").ok_or("#bulle manque")?;
    ecouter(&bulle, "click", &jeu, |j, _: Event| j.commander("suite", 0));

    // Doigt, souris, stylet
    ecouter(&canvas, "pointerdown", &jeu, |j, e: PointerEvent| {
        if e.button() == 0 {
            j.poser_doigt(e.pointer_id(), e.client_x() as f32, e.client_y() as f32);
        }
    });
    ecouter(&fenetre, "pointermove", &jeu, |j, e: PointerEvent| j.bouger_doigt(e.pointer_id(), e.client_x() as f32, e.client_y() as f32));
    ecouter(&fenetre, "pointerup", &jeu, |j, e: PointerEvent| j.lever_doigt(e.pointer_id(), false));
    ecouter(&fenetre, "pointercancel", &jeu, |j, e: PointerEvent| j.lever_doigt(e.pointer_id(), true));
    ecouter(&doc, "keydown", &jeu, |j, e: KeyboardEvent| {
        if !e.meta_key() && !e.ctrl_key() && !e.alt_key() && !e.repeat() && j.touche(&e.key()) {
            e.prevent_default();
        }
    });
    ecouter(&doc, "keyup", &jeu, |j, e: KeyboardEvent| j.lacher(&e.key()));
    ecouter(&doc, "contextmenu", &jeu, |_, e: Event| e.prevent_default());

    // Fenêtre
    ecouter(&fenetre, "blur", &jeu, |j, _: Event| j.tout_lacher());
    ecouter(&fenetre, "pagehide", &jeu, |j, _: Event| j.sauver());
    let page = doc.clone();
    ecouter(&doc, "visibilitychange", &jeu, move |j, _: Event| {
        if page.visibility_state() == VisibilityState::Hidden { j.endormir() } else { j.reveiller() }
    });

    // La boucle
    let image: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
    let (suivante, f) = (image.clone(), fenetre.clone());
    *image.borrow_mut() = Some(Closure::new(move |t: f64| {
        if let Err(e) = jeu.borrow_mut().image(t) {
            web_sys::console::error_1(&e);
        }
        if let Some(c) = suivante.borrow().as_ref() {
            let _ = f.request_animation_frame(c.as_ref().unchecked_ref());
        }
    }));
    if let Some(c) = image.borrow().as_ref() {
        fenetre.request_animation_frame(c.as_ref().unchecked_ref())?;
    }
    Ok(())
}

/// Branche un évènement du navigateur sur le jeu.
fn ecouter<E: JsCast + 'static>(cible: &EventTarget, nom: &str, jeu: &Partage, mut f: impl FnMut(&mut Jeu, E) + 'static) {
    let jeu = jeu.clone();
    let c = Closure::<dyn FnMut(Event)>::new(move |e: Event| {
        // Un évènement déclenché pendant qu'on traite le précédent (perte du clavier…) est ignoré.
        if let Ok(mut j) = jeu.try_borrow_mut() {
            f(&mut j, e.unchecked_into());
        }
    });
    let options = AddEventListenerOptions::new();
    options.set_passive(false);
    let _ = cible.add_event_listener_with_callback_and_add_event_listener_options(nom, c.as_ref().unchecked_ref(), &options);
    c.forget();
}
