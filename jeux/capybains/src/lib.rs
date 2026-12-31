//! Capybains : un tycoon tout doux. On ouvre des bains pastel sur des îles dans les nuages, et des
//! petites bêtes viennent s'y détendre. Pas de chrono, pas de client fâché, rien à perdre.

mod audio;
mod betes;
mod camera;
mod ciel;
mod decor;
pub mod economie;
mod effets;
mod interface;
mod jeu;
mod lieux;
mod logo;
mod maths;
mod modeles;
mod musique;
mod pixels;
mod rendu;
mod scene;
mod sdf;
mod vie;

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::prelude::*;
use web_sys::{AddEventListenerOptions, Event, EventTarget, HtmlCanvasElement, KeyboardEvent, PointerEvent, VisibilityState, WheelEvent};

use jeu::Jeu;

type Partage = Rc<RefCell<Jeu>>;

#[wasm_bindgen(start)]
pub fn demarrer() -> Result<(), JsValue> {
    std::panic::set_hook(Box::new(|info| web_sys::console::error_1(&info.to_string().into())));
    let fenetre = web_sys::window().ok_or("pas de fenêtre")?;
    let doc = fenetre.document().ok_or("pas de page")?;
    let canvas: HtmlCanvasElement = doc.get_element_by_id("jeu").ok_or("#jeu manque")?.dyn_into()?;
    let jeu = Rc::new(RefCell::new(Jeu::new(fenetre.clone(), canvas.clone())?));

    // Boutons et étiquettes
    ecouter(&doc, "click", &jeu, |j, e: Event| {
        if let Some(c) = jeu::commande_de(e.target()) {
            j.cliquer(c, e.time_stamp());
        }
    });

    // Doigt, souris, stylet
    let toile: EventTarget = canvas.clone().into();
    let monde = move |e: &PointerEvent| e.target().is_some_and(|c| c == toile);
    ecouter(&doc, "pointerdown", &jeu, move |j, e: PointerEvent| {
        let etiquette = e.target().and_then(|c| c.dyn_into::<web_sys::Element>().ok()).and_then(|c| c.closest(".etiquette").ok()?);
        if e.button() == 0 && (monde(&e) || etiquette.is_some()) {
            j.poser_doigt(e.pointer_id(), e.client_x() as f32, e.client_y() as f32, etiquette.is_none(), e.time_stamp());
        }
    });
    ecouter(&fenetre, "pointermove", &jeu, |j, e: PointerEvent| {
        j.bouger();
        j.bouger_doigt(e.pointer_id(), e.client_x() as f32, e.client_y() as f32, e.time_stamp());
    });
    ecouter(&fenetre, "pointerup", &jeu, |j, e: PointerEvent| j.lever_doigt(e.pointer_id(), false, e.time_stamp()));
    ecouter(&fenetre, "pointercancel", &jeu, |j, e: PointerEvent| j.lever_doigt(e.pointer_id(), true, e.time_stamp()));
    ecouter(&fenetre, "wheel", &jeu, |j, e: WheelEvent| {
        let pas = if e.delta_mode() == WheelEvent::DOM_DELTA_PIXEL { 1.0 } else { 30.0 };
        j.rouler((e.delta_y() * pas) as f32);
    });
    ecouter(&doc, "keydown", &jeu, |j, e: KeyboardEvent| {
        if !e.repeat() && !e.meta_key() && !e.ctrl_key() && !e.alt_key() && j.touche(&e.key()) {
            e.prevent_default();
        }
    });
    ecouter(&doc, "contextmenu", &jeu, |_, e: Event| e.prevent_default());

    // Fenêtre
    ecouter(&fenetre, "resize", &jeu, |j, _: Event| j.mesurer());
    ecouter(&fenetre, "pagehide", &jeu, |j, _: Event| j.sauver());
    let page = doc.clone();
    ecouter(&doc, "visibilitychange", &jeu, move |j, _: Event| {
        if page.visibility_state() == VisibilityState::Hidden { j.endormir() } else { j.reveiller() }
    });
    ecouter(&canvas, "webglcontextlost", &jeu, |_, e: Event| e.prevent_default());
    ecouter(&canvas, "webglcontextrestored", &jeu, |j, _: Event| {
        if let Err(e) = j.reprendre_dessin() {
            web_sys::console::error_1(&e);
        }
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
