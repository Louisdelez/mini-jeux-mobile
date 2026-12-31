//! Tous les sons, fabriqués par le navigateur (Web Audio) : musique, eau, oiseaux et petits bruits
//! doux. Aucun fichier. Les notes des actions sont dans la gamme de la musique.

use web_sys::{
    AudioBuffer, AudioContext, AudioContextState, AudioNode, AudioScheduledSourceNode, BiquadFilterType, GainNode,
    OscillatorType,
};

use crate::maths::Hasard;
use crate::musique::{Compositeur, MESURE, Note, TEMPS, Timbre, frequence};

/// Gamme des petits bruits, du grave à l'aigu.
const PLINK: [i32; 11] = [72, 74, 77, 79, 81, 84, 86, 89, 91, 93, 96];
/// Avance prise sur l'horloge pour écrire la musique (secondes).
const AVANCE: f64 = 0.45;

struct Sortie {
    ctx: AudioContext,
    musique: GainNode,
    sons: GainNode,
    ambiance: GainNode,
    echo: GainNode,
    /// Départs vers la salle : celui de la musique se coupe avec elle.
    salle: GainNode,
    salle_musique: GainNode,
    bruit: AudioBuffer,
}

pub struct Audio {
    sortie: Option<Sortie>,
    pub musique: bool,
    pub sons: bool,
    compositeur: Compositeur,
    prochaine: f64,
    hasard: Hasard,
    /// Prochain oiseau, grillon ou clapotis.
    nature: f64,
    bulle: f64,
    /// Tout est coupé : heure à partir de laquelle le haut-parleur peut s'éteindre.
    coupure: f64,
}

impl Audio {
    pub fn new(musique: bool, sons: bool, graine: u64) -> Audio {
        Audio {
            sortie: None,
            musique,
            sons,
            compositeur: Compositeur::new(graine),
            prochaine: 0.0,
            hasard: Hasard::new(graine ^ 77),
            nature: 0.0,
            bulle: 0.0,
            coupure: 0.0,
        }
    }

    /// À appeler pendant un geste du joueur : les navigateurs refusent le son avant.
    pub fn activer(&mut self) {
        if self.sortie.is_none() && (self.musique || self.sons) {
            self.sortie = Sortie::new(&mut self.hasard);
            if let Some(s) = &self.sortie {
                let t = s.ctx.current_time();
                (self.prochaine, self.nature, self.bulle) = (t + 0.3, t + 4.0, t + 2.0);
                s.regler(self.musique, self.sons, 2.0);
            }
        }
        self.reveiller();
    }

    /// Relance le son s'il a été coupé (appel, verrouillage, autre application).
    pub fn reveiller(&self) {
        if let Some(s) = &self.sortie {
            if (self.musique || self.sons) && s.ctx.state() != AudioContextState::Running {
                let _ = s.ctx.resume();
            }
        }
    }

    pub fn endormir(&self) {
        if let Some(s) = &self.sortie {
            let _ = s.ctx.suspend();
        }
    }

    pub fn regler(&mut self, musique: bool, sons: bool) {
        (self.musique, self.sons) = (musique, sons);
        self.activer();
        if let Some(s) = &self.sortie {
            s.regler(musique, sons, 0.3);
            let t = s.ctx.current_time();
            self.prochaine = self.prochaine.max(t + 0.1);
            self.coupure = t + 0.6;
        }
    }

    /// À chaque image : écrit la suite de la musique et fait vivre la nature.
    pub fn avancer(&mut self, nuit: f32) {
        let Some(s) = &self.sortie else { return };
        let t = s.ctx.current_time();
        if s.ctx.state() != AudioContextState::Running {
            return;
        }
        if !self.musique && !self.sons {
            // Plus rien à jouer : le téléphone se repose, et la musique du joueur peut continuer.
            if t > self.coupure {
                let _ = s.ctx.suspend();
            }
            return;
        }
        if self.prochaine < t {
            self.prochaine = t + 0.05;
        }
        while self.musique && self.prochaine < t + AVANCE {
            for n in self.compositeur.mesure(nuit) {
                s.note(self.prochaine, &n);
            }
            self.prochaine += MESURE;
        }
        if !self.sons {
            return;
        }
        let h = &mut self.hasard;
        if t > self.nature {
            if nuit > 0.6 {
                s.grillon(t, h);
                self.nature = t + h.entre(1.6, 4.5) as f64;
            } else {
                s.oiseau(t, h);
                self.nature = t + h.entre(6.0, 15.0) as f64;
            }
        }
        if t > self.bulle {
            let f = h.entre(280.0, 520.0) as f64;
            s.glisse(&s.ambiance, t, (f, f * 1.9), 0.07, OscillatorType::Sine, 0.030);
            self.bulle = t + h.entre(0.5, 3.2) as f64;
        }
    }

    fn jouer(&self, f: impl FnOnce(&Sortie, f64)) {
        if let (true, Some(s)) = (self.sons, &self.sortie) {
            f(s, s.ctx.current_time() + 0.005);
        }
    }

    // ---------- Petits bruits ----------

    /// Un yuzu rejoint le compteur : de plus en plus aigu quand ils s'enchaînent.
    pub fn yuzu(&self, rang: usize, fort: bool) {
        let force = if fort { 0.20 } else { 0.05 };
        self.jouer(|s, t| s.kalimba(t, PLINK[rang.min(PLINK.len() - 1)], force));
    }

    pub fn caresse(&self, rang: usize) {
        self.jouer(|s, t| {
            s.glisse(&s.sons, t, (430.0, 690.0), 0.10, OscillatorType::Sine, 0.13);
            s.kalimba(t + 0.06, PLINK[4 + rang % 4], 0.09);
            s.kalimba(t + 0.15, PLINK[6 + rang % 4], 0.07);
        });
    }

    pub fn construire(&self, niveau: usize) {
        self.jouer(|s, t| {
            s.glisse(&s.sons, t, (150.0, 70.0), 0.20, OscillatorType::Sine, 0.30);
            for i in 0..4 + niveau.min(5) {
                s.kalimba(t + 0.05 + i as f64 * 0.075, PLINK[(i + niveau / 2).min(PLINK.len() - 1)], 0.15);
            }
        });
    }

    /// Les nuages s'écartent : une harpe qui monte.
    pub fn ile(&self) {
        self.jouer(|s, t| {
            s.souffle(t, (500.0, 1900.0), 1.5, 0.10);
            for i in 0..16 {
                let midi = 60 + [0, 2, 5, 7, 9][i % 5] + 12 * (i / 5) as i32;
                s.kalimba(t + 0.15 + i as f64 * 0.082, midi, 0.13);
            }
        });
    }

    pub fn clic(&self) {
        self.jouer(|s, t| s.glisse(&s.sons, t, (520.0, 760.0), 0.055, OscillatorType::Sine, 0.12));
    }

    /// Pas encore assez de yuzus : un petit « mm-mm », sans reproche.
    pub fn pas_encore(&self) {
        self.jouer(|s, t| {
            for (i, f) in [262.0, 233.0].into_iter().enumerate() {
                s.glisse(&s.sons, t + i as f64 * 0.13, (f, f * 0.97), 0.13, OscillatorType::Triangle, 0.11);
            }
        });
    }

    pub fn plouf(&mut self) {
        let f = self.hasard.entre(0.85, 1.2) as f64;
        self.jouer(|s, t| {
            s.souffle(t, (1500.0 * f, 380.0), 0.26, 0.085);
            s.glisse(&s.sons, t + 0.05, (240.0 * f, 620.0 * f), 0.09, OscillatorType::Sine, 0.075);
            s.glisse(&s.sons, t + 0.15, (330.0 * f, 760.0 * f), 0.06, OscillatorType::Sine, 0.045);
        });
    }

    pub fn copain(&self) {
        self.jouer(|s, t| {
            for (i, m) in [77, 81, 84, 89].into_iter().enumerate() {
                s.kalimba(t + i as f64 * 0.11, m, 0.13);
            }
        });
    }

    pub fn lanterne(&self) {
        self.jouer(|s, t| {
            s.kalimba(t, 81, 0.06);
            s.kalimba(t + 0.16, 88, 0.05);
        });
    }

    pub fn fete(&self) {
        self.jouer(|s, t| {
            for (i, m) in [65, 69, 72, 77, 81, 84, 89, 93, 96].into_iter().enumerate() {
                s.kalimba(t + i as f64 * 0.14, m, 0.15);
                s.kalimba(t + 1.6 + i as f64 * 0.05, m, 0.07);
            }
        });
    }
}

impl Sortie {
    fn new(h: &mut Hasard) -> Option<Sortie> {
        let ctx = AudioContext::new().ok()?;
        let gain = |v: f32| {
            let g = ctx.create_gain().ok()?;
            g.gain().set_value(v);
            Some(g)
        };
        let relie = |a: &AudioNode, b: &AudioNode| a.connect_with_audio_node(b).ok().map(|_| ());
        let maitre = gain(1.4)?;
        let calme = ctx.create_dynamics_compressor().ok()?;
        calme.threshold().set_value(-15.0);
        calme.ratio().set_value(4.0);
        relie(&maitre, &calme)?;
        relie(&calme, &ctx.destination())?;

        let (musique, sons, ambiance) = (gain(0.0)?, gain(0.0)?, gain(0.0)?);
        // La musique passe derrière un voile : c'est ce qui la rend « lo-fi ».
        let voile = ctx.create_biquad_filter().ok()?;
        voile.set_type(BiquadFilterType::Lowpass);
        voile.frequency().set_value(2900.0);
        voile.q().set_value(0.4);
        relie(&musique, &voile)?;
        for n in [voile.as_ref() as &AudioNode, &sons, &ambiance] {
            relie(n, &maitre)?;
        }

        // Salle : écho d'une grande pièce douce, calculé à partir de souffle qui s'éteint.
        let taux = ctx.sample_rate();
        let n = (taux * 2.6) as usize;
        let reponse = ctx.create_buffer(2, n as u32, taux).ok()?;
        for canal in 0..2 {
            let mut lisse = 0.0;
            let v: Vec<f32> = (0..n)
                .map(|i| {
                    let k = i as f32 / n as f32;
                    // De plus en plus sourd en s'éteignant.
                    let a = 0.55 - 0.45 * k;
                    lisse += a * (h.entre(-1.0, 1.0) - lisse);
                    lisse * (1.0 - k).powf(3.2) * (i as f32 / (taux * 0.012)).min(1.0)
                })
                .collect();
            reponse.copy_to_channel(&v, canal).ok()?;
        }
        let convolution = ctx.create_convolver().ok()?;
        convolution.set_buffer(Some(&reponse));
        let (salle, salle_musique, retour) = (gain(1.0)?, gain(0.0)?, gain(0.55)?);
        relie(&salle, &convolution)?;
        relie(&salle_musique, &convolution)?;
        relie(&convolution, &retour)?;
        relie(&retour, &maitre)?;

        // Écho de la boîte à musique, une croche pointée plus tard.
        let echo = gain(1.0)?;
        let retard = ctx.create_delay_with_max_delay_time(2.0).ok()?;
        retard.delay_time().set_value((0.75 * TEMPS) as f32);
        let boucle = gain(0.30)?;
        relie(&echo, &retard)?;
        relie(&retard, &boucle)?;
        relie(&boucle, &retard)?;
        relie(&boucle, &musique)?;

        // Eau qui court : un souffle grave en boucle, raccordé sans couture.
        let m = (taux * 6.0) as usize;
        let couture = (taux * 0.8) as usize;
        let mut brun = 0.0f32;
        let mut v: Vec<f32> = (0..m + couture)
            .map(|_| {
                brun = brun * 0.985 + h.entre(-1.0, 1.0) * 0.10;
                brun
            })
            .collect();
        for i in 0..couture {
            let k = i as f32 / couture as f32;
            v[i] = v[i] * k.sqrt() + v[m + i] * (1.0 - k).sqrt();
        }
        v.truncate(m);
        let eau = ctx.create_buffer(1, m as u32, taux).ok()?;
        eau.copy_to_channel(&v, 0).ok()?;
        let source = ctx.create_buffer_source().ok()?;
        source.set_buffer(Some(&eau));
        source.set_loop(true);
        let bande = ctx.create_biquad_filter().ok()?;
        bande.set_type(BiquadFilterType::Bandpass);
        bande.frequency().set_value(620.0);
        bande.q().set_value(0.45);
        let filet = gain(0.075)?;
        relie(&source, &bande)?;
        relie(&bande, &filet)?;
        relie(&filet, &ambiance)?;
        source.start().ok()?;

        // Souffle court pour les ploufs.
        let l = (taux * 1.6) as usize;
        let bruit = ctx.create_buffer(1, l as u32, taux).ok()?;
        let v: Vec<f32> = (0..l).map(|_| h.entre(-1.0, 1.0)).collect();
        bruit.copy_to_channel(&v, 0).ok()?;
        Some(Sortie { ctx, musique, sons, ambiance, echo, salle, salle_musique, bruit })
    }

    /// Allume ou coupe la musique et les sons, en fondu.
    fn regler(&self, musique: bool, sons: bool, duree: f64) {
        let v = |oui: bool| if oui { 1.0 } else { 0.0 };
        self.volume(&self.musique, v(musique), duree);
        self.volume(&self.salle_musique, v(musique), duree);
        self.volume(&self.sons, v(sons), 0.05);
        self.volume(&self.ambiance, v(sons), duree);
    }

    fn volume(&self, g: &GainNode, v: f32, duree: f64) {
        let t = self.ctx.current_time();
        let p = g.gain();
        let _ = p.cancel_scheduled_values(t);
        let _ = p.set_target_at_time(v, t, duree / 3.0);
    }

    /// Une onde qui naît en `attaque` et s'éteint en `duree`.
    #[allow(clippy::too_many_arguments)]
    fn onde(&self, vers: &[&AudioNode], t: f64, f: (f64, f64), forme: OscillatorType, attaque: f64, duree: f64, force: f64) {
        let (Ok(osc), Ok(gain)) = (self.ctx.create_oscillator(), self.ctx.create_gain()) else { return };
        osc.set_type(forme);
        let _ = osc.frequency().set_value_at_time(f.0 as f32, t);
        if f.0 != f.1 {
            let _ = osc.frequency().exponential_ramp_to_value_at_time(f.1 as f32, t + duree);
        }
        let g = gain.gain();
        let _ = g.set_value_at_time(0.0, t);
        let _ = g.linear_ramp_to_value_at_time(force as f32, t + attaque);
        let _ = g.exponential_ramp_to_value_at_time(0.0001, t + attaque + duree);
        let _ = osc.connect_with_audio_node(&gain);
        for v in vers {
            let _ = gain.connect_with_audio_node(v);
        }
        let _ = osc.start_with_when(t);
        let _ = osc.stop_with_when(t + attaque + duree + 0.05);
    }

    fn glisse(&self, vers: &AudioNode, t: f64, f: (f64, f64), duree: f64, forme: OscillatorType, force: f64) {
        self.onde(&[vers], t, f, forme, 0.008, duree, force);
    }

    fn note(&self, mesure: f64, n: &Note) {
        let t = mesure + n.debut;
        let f = frequence(n.midi);
        let sec: &AudioNode = &self.musique;
        match n.timbre {
            Timbre::Piano => {
                let v = 0.085 * n.force;
                self.onde(&[sec, &self.salle_musique], t, (f, f), OscillatorType::Sine, 0.012, n.duree, v);
                self.onde(&[sec], t, (f * 2.0, f * 2.0), OscillatorType::Sine, 0.006, n.duree * 0.35, v * 0.30);
                self.onde(&[sec], t, (f * 1.003, f * 1.003), OscillatorType::Triangle, 0.012, n.duree * 0.6, v * 0.16);
            }
            Timbre::Boite => {
                let v = 0.060 * n.force;
                self.onde(&[sec, &self.echo, &self.salle_musique], t, (f, f), OscillatorType::Sine, 0.004, n.duree, v);
                self.onde(&[sec], t, (f * 3.0, f * 3.0), OscillatorType::Sine, 0.003, 0.35, v * 0.22);
            }
            Timbre::Basse => {
                let v = 0.17 * n.force;
                self.onde(&[sec], t, (f, f), OscillatorType::Sine, 0.030, n.duree, v);
                self.onde(&[sec], t, (f * 2.0, f * 2.0), OscillatorType::Sine, 0.030, n.duree * 0.6, v * 0.22);
            }
            Timbre::Nappe => {
                for ecart in [0.997, 1.004] {
                    self.tenue(t, f * ecart, n.duree, 0.011 * n.force);
                }
            }
        }
    }

    /// Son tenu, qui entre et sort lentement.
    fn tenue(&self, t: f64, f: f64, duree: f64, force: f64) {
        let (Ok(osc), Ok(gain)) = (self.ctx.create_oscillator(), self.ctx.create_gain()) else { return };
        osc.set_type(OscillatorType::Triangle);
        osc.frequency().set_value(f as f32);
        let g = gain.gain();
        let _ = g.set_value_at_time(0.0, t);
        let _ = g.linear_ramp_to_value_at_time(force as f32, t + duree * 0.4);
        let _ = g.linear_ramp_to_value_at_time(0.0, t + duree);
        let _ = osc.connect_with_audio_node(&gain);
        let _ = gain.connect_with_audio_node(&self.musique);
        let _ = osc.start_with_when(t);
        let _ = osc.stop_with_when(t + duree + 0.05);
    }

    /// Lamelle de métal pincée : le son des yuzus et des achats.
    fn kalimba(&self, t: f64, midi: i32, force: f64) {
        let f = frequence(midi);
        self.onde(&[&self.sons, &self.salle], t, (f, f), OscillatorType::Sine, 0.003, 0.55, force);
        self.onde(&[&self.sons], t, (f * 2.76, f * 2.76), OscillatorType::Sine, 0.002, 0.12, force * 0.28);
    }

    /// Souffle filtré qui glisse d'une hauteur à l'autre.
    fn souffle(&self, t: f64, f: (f64, f64), duree: f64, force: f64) {
        let c = &self.ctx;
        let (Ok(source), Ok(filtre), Ok(gain)) = (c.create_buffer_source(), c.create_biquad_filter(), c.create_gain()) else {
            return;
        };
        source.set_buffer(Some(&self.bruit));
        filtre.set_type(BiquadFilterType::Bandpass);
        filtre.q().set_value(0.8);
        let _ = filtre.frequency().set_value_at_time(f.0 as f32, t);
        let _ = filtre.frequency().exponential_ramp_to_value_at_time(f.1 as f32, t + duree);
        let g = gain.gain();
        let _ = g.set_value_at_time(0.0, t);
        let _ = g.linear_ramp_to_value_at_time(force as f32, t + duree * 0.15);
        let _ = g.exponential_ramp_to_value_at_time(0.0001, t + duree);
        let _ = source.connect_with_audio_node(&filtre);
        let _ = filtre.connect_with_audio_node(&gain);
        let _ = gain.connect_with_audio_node(&self.sons);
        let _ = source.start_with_when(t);
        let _ = AudioScheduledSourceNode::stop_with_when(&source, t + duree + 0.05);
    }

    /// Quelques pépiements, au loin.
    fn oiseau(&self, t: f64, h: &mut Hasard) {
        let base = h.entre(2300.0, 3300.0) as f64;
        let monte = h.signe() as f64;
        for i in 0..2 + h.entier(4) {
            let f = base * (1.0 + 0.05 * i as f64);
            let quand = t + i as f64 * h.entre(0.10, 0.16) as f64;
            let cible = f * (1.0 + 0.16 * monte);
            self.onde(&[&self.ambiance], quand, (f, cible), OscillatorType::Sine, 0.012, 0.07, 0.016);
        }
    }

    fn grillon(&self, t: f64, h: &mut Hasard) {
        let f = h.entre(3900.0, 4300.0) as f64;
        for i in 0..4 + h.entier(5) {
            self.onde(&[&self.ambiance], t + i as f64 * 0.058, (f, f), OscillatorType::Sine, 0.008, 0.028, 0.0055);
        }
    }
}
