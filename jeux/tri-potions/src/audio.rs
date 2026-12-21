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

    pub fn selection(&self) {
        self.note_glissee(480.0, 720.0, 0.0, 0.08, OscillatorType::Sine, 0.12);
    }

    /// « Glou-glou » calé sur l'arrivée du liquide, dont la hauteur monte à
    /// mesure que le flacon se remplit.
    pub fn versement(&self, doses: usize, debut: f64, duree: f64) {
        let n = doses * 3 + 2;
        for k in 0..n {
            let f = 200.0 + k as f64 * 38.0;
            let instant = debut + duree * k as f64 / n as f64;
            self.note_glissee(f, f * 1.4, instant, 0.06, OscillatorType::Triangle, 0.09);
        }
    }

    pub fn complet(&self) {
        for (i, f) in [784.0, 988.0, 1319.0].iter().enumerate() {
            self.note(*f, i as f64 * 0.07, 0.18, OscillatorType::Sine, 0.14);
        }
    }

    pub fn victoire(&self) {
        for (i, f) in [523.25, 659.25, 783.99, 1046.5, 1318.5].iter().enumerate() {
            self.note(*f, i as f64 * 0.11, 0.35, OscillatorType::Triangle, 0.16);
        }
    }

    pub fn erreur(&self) {
        self.note_glissee(190.0, 120.0, 0.0, 0.14, OscillatorType::Square, 0.04);
    }
}
