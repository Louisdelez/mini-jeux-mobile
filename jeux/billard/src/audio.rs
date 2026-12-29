//! Bruits de billard synthétisés avec la Web Audio API (aucun fichier).

use web_sys::{AudioBuffer, AudioContext, BiquadFilterType, OscillatorType};

pub struct Audio {
    ctx: Option<AudioContext>,
    /// Bruit blanc très court : la matière des chocs.
    bruit: Option<AudioBuffer>,
    pub actif: bool,
}

impl Audio {
    pub fn new(actif: bool) -> Self {
        Self { ctx: None, bruit: None, actif }
    }

    /// À appeler pendant un geste de l'utilisateur (exigence iOS/Chrome).
    pub fn activer(&mut self) {
        if self.ctx.is_none() {
            self.ctx = AudioContext::new().ok();
            self.bruit = self.ctx.as_ref().and_then(|c| {
                let n = (c.sample_rate() * 0.12) as usize;
                let tampon = c.create_buffer(1, n as u32, c.sample_rate()).ok()?;
                let mut x = 0x2545_F491u32;
                let donnees: Vec<f32> = (0..n)
                    .map(|_| {
                        x ^= x << 13;
                        x ^= x >> 17;
                        x ^= x << 5;
                        x as f32 / u32::MAX as f32 * 2.0 - 1.0
                    })
                    .collect();
                tampon.copy_to_channel(&donnees, 0).ok()?;
                Some(tampon)
            });
        }
        if let Some(c) = &self.ctx {
            let _ = c.resume();
        }
    }

    fn note(&self, f0: f64, f1: f64, delai: f64, duree: f64, forme: OscillatorType, volume: f64) {
        if !self.actif || volume < 0.001 {
            return;
        }
        let Some(c) = &self.ctx else { return };
        let (Ok(osc), Ok(gain)) = (c.create_oscillator(), c.create_gain()) else { return };
        let t = c.current_time() + delai;
        osc.set_type(forme);
        let _ = osc.frequency().set_value_at_time(f0 as f32, t);
        let _ = osc.frequency().exponential_ramp_to_value_at_time(f1 as f32, t + duree);
        let g = gain.gain();
        let _ = g.set_value_at_time(0.0001, t);
        let _ = g.exponential_ramp_to_value_at_time(volume as f32, t + 0.003);
        let _ = g.exponential_ramp_to_value_at_time(0.0001, t + duree);
        let _ = osc.connect_with_audio_node(&gain);
        let _ = gain.connect_with_audio_node(&c.destination());
        let _ = osc.start_with_when(t);
        let _ = osc.stop_with_when(t + duree + 0.02);
    }

    /// Souffle filtré autour de `f`, qui s'éteint en `duree`.
    fn claquement(&self, f: f64, q: f64, duree: f64, volume: f64) {
        if !self.actif || volume < 0.001 {
            return;
        }
        let (Some(c), Some(bruit)) = (&self.ctx, &self.bruit) else { return };
        let (Ok(source), Ok(filtre), Ok(gain)) = (c.create_buffer_source(), c.create_biquad_filter(), c.create_gain()) else {
            return;
        };
        let t = c.current_time();
        source.set_buffer(Some(bruit));
        filtre.set_type(BiquadFilterType::Bandpass);
        filtre.frequency().set_value(f as f32);
        filtre.q().set_value(q as f32);
        let _ = gain.gain().set_value_at_time(volume as f32, t);
        let _ = gain.gain().exponential_ramp_to_value_at_time(0.0001, t + duree);
        let _ = source.connect_with_audio_node(&filtre);
        let _ = filtre.connect_with_audio_node(&gain);
        let _ = gain.connect_with_audio_node(&c.destination());
        let _ = source.start_with_when(t);
    }

    /// Deux billes s'entrechoquent, à `force` m/s.
    pub fn choc(&self, force: f64) {
        let v = (force / 3.0).clamp(0.0, 1.0).powf(0.7);
        self.claquement(3200.0 + 900.0 * v, 1.6, 0.035, 0.9 * v);
        self.note(2300.0, 1900.0, 0.0, 0.045, OscillatorType::Sine, 0.16 * v);
    }

    pub fn bande(&self, force: f64) {
        let v = (force / 3.0).clamp(0.0, 1.0).powf(0.8);
        self.claquement(260.0, 0.9, 0.09, 0.8 * v);
        self.note(130.0, 80.0, 0.0, 0.1, OscillatorType::Sine, 0.22 * v);
    }

    /// Coup de queue.
    pub fn queue(&self, puissance: f64) {
        self.claquement(1500.0, 1.2, 0.05, 0.25 + 0.6 * puissance);
        self.note(420.0, 240.0, 0.0, 0.06, OscillatorType::Triangle, 0.08 + 0.16 * puissance);
    }

    /// Une bille tombe dans une poche et roule au fond.
    pub fn poche(&self) {
        self.claquement(420.0, 0.8, 0.11, 0.8);
        for (i, f) in [190.0, 150.0, 170.0].iter().enumerate() {
            self.note(*f, f * 0.7, 0.02 + i as f64 * 0.07, 0.09, OscillatorType::Triangle, 0.2 / (i + 1) as f64);
        }
    }

    pub fn faute(&self) {
        self.note(240.0, 150.0, 0.0, 0.22, OscillatorType::Triangle, 0.12);
    }

    pub fn victoire(&self) {
        for (i, f) in [523.25, 659.25, 783.99, 1046.5, 1318.5].iter().enumerate() {
            self.note(*f, *f, i as f64 * 0.11, 0.35, OscillatorType::Triangle, 0.16);
        }
    }

    pub fn defaite(&self) {
        for (i, f) in [392.0, 330.0, 262.0].iter().enumerate() {
            self.note(*f, *f, i as f64 * 0.16, 0.3, OscillatorType::Triangle, 0.12);
        }
    }
}
