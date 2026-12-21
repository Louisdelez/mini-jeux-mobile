//! Petits effets sonores synthétisés avec la Web Audio API (aucun fichier).

use web_sys::{AudioContext, OscillatorType};

pub struct Audio {
    ctx: Option<AudioContext>,
    pub actif: bool,
}

impl Audio {
    pub fn new(actif: bool) -> Self {
        Self { ctx: None, actif }
    }

    /// À appeler pendant un geste de l'utilisateur (exigence iOS/Chrome).
    pub fn activer(&mut self) {
        if self.ctx.is_none() {
            self.ctx = AudioContext::new().ok();
        }
        if let Some(c) = &self.ctx {
            let _ = c.resume();
        }
    }

    fn note_glissee(&self, f0: f64, f1: f64, delai: f64, duree: f64, forme: OscillatorType, volume: f32) {
        if !self.actif {
            return;
        }
        let Some(c) = &self.ctx else { return };
        let (Ok(osc), Ok(gain)) = (c.create_oscillator(), c.create_gain()) else { return };
        let t = c.current_time() + delai;
        osc.set_type(forme);
        let _ = osc.frequency().set_value_at_time(f0 as f32, t);
        if (f1 - f0).abs() > 0.5 {
            let _ = osc.frequency().exponential_ramp_to_value_at_time(f1 as f32, t + duree);
        }
        let g = gain.gain();
        let _ = g.set_value_at_time(0.0001, t);
        let _ = g.exponential_ramp_to_value_at_time(volume, t + 0.012);
        let _ = g.exponential_ramp_to_value_at_time(0.0001, t + duree);
        let _ = osc.connect_with_audio_node(&gain);
        let _ = gain.connect_with_audio_node(&c.destination());
        let _ = osc.start_with_when(t);
        let _ = osc.stop_with_when(t + duree + 0.03);
    }

    fn note(&self, f: f64, delai: f64, duree: f64, forme: OscillatorType, volume: f32) {
        self.note_glissee(f, f, delai, duree, forme, volume);
    }

    /// Tuile posée dans une case.
    pub fn poser(&self) {
        self.note_glissee(420.0, 760.0, 0.0, 0.09, OscillatorType::Sine, 0.13);
    }

    /// Un coup de mandibule (très court et discret).
    pub fn croque(&self, hauteur: f64) {
        self.note_glissee(900.0 + hauteur, 500.0 + hauteur, 0.0, 0.035, OscillatorType::Square, 0.025);
    }

    /// Une tuile entièrement mangée.
    pub fn tuile_finie(&self) {
        for (i, f) in [660.0, 880.0].iter().enumerate() {
            self.note(*f, i as f64 * 0.06, 0.14, OscillatorType::Triangle, 0.12);
        }
    }

    pub fn bonus(&self) {
        self.note_glissee(300.0, 1200.0, 0.0, 0.25, OscillatorType::Sine, 0.12);
    }

    pub fn victoire(&self) {
        for (i, f) in [523.25, 659.25, 783.99, 1046.5, 1318.5].iter().enumerate() {
            self.note(*f, i as f64 * 0.11, 0.35, OscillatorType::Triangle, 0.16);
        }
    }

    pub fn bloque(&self) {
        for (i, f) in [392.0, 330.0, 262.0].iter().enumerate() {
            self.note(*f, i as f64 * 0.14, 0.25, OscillatorType::Triangle, 0.12);
        }
    }

    pub fn erreur(&self) {
        self.note_glissee(190.0, 120.0, 0.0, 0.14, OscillatorType::Square, 0.04);
    }
}
