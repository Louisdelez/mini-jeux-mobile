//! Tous les sons, fabriqués par le navigateur (Web Audio) : musique, pluie, petite voix du pompon et
//! petits bruits. Aucun fichier.

use web_sys::{
    AudioBuffer, AudioContext, AudioContextState, AudioNode, AudioScheduledSourceNode, BiquadFilterType, GainNode,
    OscillatorType,
};

use crate::maths::Hasard;
use crate::monde::Son;
use crate::musique::{Compositeur, Disque, Note, Timbre, frequence};

/// Avance prise sur l'horloge pour écrire la musique (secondes).
const AVANCE: f64 = 0.5;

/// Ce que l'on entend autour de soi, de 0 à 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Alentours {
    /// L'eau du bain, qui clapote.
    pub bain: f32,
    pub pluie: f32,
    pub vent: f32,
    pub nuit: f32,
    pub dedans: bool,
    pub hiver: bool,
    /// La lampe est éteinte : tout se fait plus doux.
    pub dodo: bool,
}

struct Sortie {
    ctx: AudioContext,
    musique: GainNode,
    sons: GainNode,
    ambiance: GainNode,
    /// Départs vers la salle : celui de la musique se coupe avec elle.
    salle: GainNode,
    salle_musique: GainNode,
    bain: GainNode,
    vent: GainNode,
    pluie: GainNode,
    bruit: AudioBuffer,
}

pub struct Audio {
    sortie: Option<Sortie>,
    pub musique: bool,
    pub sons: bool,
    compositeur: Compositeur,
    prochaine: f64,
    hasard: Hasard,
    /// Prochain oiseau ou grillon.
    nature: f64,
    /// Tout est coupé : heure à partir de laquelle le haut-parleur peut s'éteindre.
    coupure: f64,
    alentours: f64,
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
            coupure: 0.0,
            alentours: 0.0,
        }
    }

    /// À appeler pendant un geste du joueur : les navigateurs refusent le son avant.
    pub fn activer(&mut self) {
        if self.sortie.is_none() && (self.musique || self.sons) {
            self.sortie = Sortie::new(&mut self.hasard);
            if let Some(s) = &self.sortie {
                let t = s.ctx.current_time();
                (self.prochaine, self.nature) = (t + 0.3, t + 3.0);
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

    /// À chaque image : écrit la suite de la musique et fait vivre les alentours.
    pub fn avancer(&mut self, disque: Disque, a: Alentours) {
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
            let (notes, duree) = self.compositeur.mesure(disque);
            for n in notes {
                s.note(self.prochaine, &n);
            }
            self.prochaine += duree;
        }
        if t > self.alentours {
            self.alentours = t + 0.25;
            if self.musique {
                s.volume(&s.musique, if a.dodo { 0.62 } else { 1.0 }, 2.0);
            }
            if self.sons {
                let houle = 0.6 + 0.4 * (t * 0.8).sin() as f32;
                s.volume(&s.bain, a.bain * houle * 0.05, 1.0);
                s.volume(&s.vent, a.vent * houle * 0.10 * if a.dedans { 0.3 } else { 1.0 }, 1.8);
                s.volume(&s.pluie, a.pluie * 0.11 * if a.dedans { 0.45 } else { 1.0 }, 1.5);
            }
        }
        if !self.sons {
            return;
        }
        let h = &mut self.hasard;
        if t > self.nature {
            if a.nuit > 0.6 {
                if !a.hiver && !a.dedans {
                    s.grillon(t, h);
                }
                self.nature = t + h.entre(1.6, 4.5) as f64;
            } else {
                if a.pluie == 0.0 && !a.dedans {
                    s.oiseau(t, h);
                }
                self.nature = t + if a.hiver { h.entre(14.0, 30.0) } else { h.entre(4.0, 10.0) } as f64;
            }
        }
    }

    fn jouer(&self, f: impl FnOnce(&Sortie, f64)) {
        if let (true, Some(s)) = (self.sons, &self.sortie) {
            f(s, s.ctx.current_time() + 0.005);
        }
    }

    // ---------- Petits bruits ----------

    pub fn clic(&self) {
        self.jouer(|s, t| s.glisse(&s.sons, t, (520.0, 760.0), 0.05, OscillatorType::Sine, 0.10));
    }

    pub fn page(&self) {
        self.jouer(|s, t| s.souffle(t, (1300.0, 2900.0), 0.11, 0.05));
    }

    /// Quelque chose de neuf : chapeau, papier, goûter…
    pub fn achat(&self) {
        self.jouer(|s, t| {
            for (d, m) in [(0.0, 79), (0.08, 84), (0.18, 88)] {
                s.lamelle(t + d, m, 0.11);
            }
        });
    }

    /// Une syllabe de la petite voix : elle monte puis retombe.
    fn couine(&mut self, ton: f64) {
        let k = ton * self.hasard.entre(0.96, 1.05) as f64;
        let deux = self.hasard.chance(0.45);
        self.jouer(|s, t| {
            let dire = |quand: f64, f: f64, monte: f64, duree: f64| {
                s.onde(&[&s.sons, &s.salle], t + quand, (f, f * monte), OscillatorType::Triangle, 0.012, duree, 0.10);
                s.onde(&[&s.sons], t + quand, (f * 2.0, f * 2.0 * monte), OscillatorType::Sine, 0.012, duree * 0.8, 0.035);
            };
            dire(0.0, 560.0 * k, 1.42, 0.10);
            if deux {
                dire(0.12, 700.0 * k, 1.25, 0.12);
            }
        });
    }

    pub fn joue(&mut self, son: Son) {
        use OscillatorType::{Sine, Triangle};
        let k = self.hasard.entre(0.9, 1.12) as f64;
        if let Son::Couine(ton) = son {
            return self.couine(ton as f64);
        }
        self.jouer(|s, t| match son {
            Son::Couine(_) => {}
            // De petits « rrr » : le même souffle grave, répété très vite.
            Son::Ronron => {
                for i in 0..7 {
                    let f = 150.0 * k * (1.0 + 0.03 * i as f64);
                    s.onde(&[&s.sons], t + i as f64 * 0.042, (f, f * 0.94), Triangle, 0.006, 0.034, 0.10);
                }
            }
            Son::Croque => {
                s.souffle(t, (2400.0 * k, 1100.0), 0.07, 0.12);
                s.souffle(t + 0.05, (1500.0 * k, 700.0), 0.05, 0.06);
            }
            Son::Avale => {
                s.glisse(&s.sons, t, (300.0, 190.0), 0.09, Sine, 0.12);
                s.lamelle(t + 0.12, 84, 0.08);
            }
            Son::Bulle => s.glisse(&s.sons, t, (620.0 * k, 1250.0 * k), 0.045, Sine, 0.055),
            Son::Eau => s.souffle(t, (2600.0, 1700.0), 0.35, 0.05),
            Son::Secoue => {
                for i in 0..8 {
                    s.souffle(t + i as f64 * 0.09, (1700.0, 3300.0), 0.07, 0.055 * (1.0 - i as f64 / 9.0));
                }
            }
            Son::Etincelle => {
                for (i, m) in [88, 91, 95].into_iter().enumerate() {
                    s.lamelle(t + i as f64 * 0.06, m, 0.05);
                }
            }
            Son::Boing(f) => {
                let v = f as f64;
                s.onde(&[&s.sons], t, (190.0 * k, 330.0 * k), Sine, 0.006, 0.10, 0.06 + 0.10 * v);
            }
            Son::Coin => {
                // Coin coin.
                for d in [0.0, 0.17] {
                    s.onde(&[&s.sons], t + d, (640.0, 430.0), OscillatorType::Sawtooth, 0.01, 0.10, 0.035);
                    s.onde(&[&s.sons], t + d, (1280.0, 860.0), Sine, 0.01, 0.08, 0.05);
                }
            }
            Son::Lampe(allume) => {
                s.glisse(&s.sons, t, (900.0, 700.0), 0.02, Triangle, 0.08);
                s.lamelle(t + 0.03, if allume { 86 } else { 74 }, 0.05);
            }
            Son::Craque => {
                s.souffle(t, (3200.0 * k, 1500.0), 0.035, 0.12);
                s.souffle(t + 0.04, (2500.0 * k, 1200.0), 0.03, 0.07);
            }
            Son::Eclosion => {
                s.souffle(t, (2600.0, 900.0), 0.14, 0.14);
                for (d, m) in [(0.08, 72), (0.18, 76), (0.28, 79), (0.40, 84), (0.56, 88)] {
                    s.lamelle(t + d, m, 0.12);
                }
            }
            // La lumière monte, monte…
            Son::Lumiere => {
                for i in 0..12 {
                    let m = [72, 74, 76, 79, 81, 84, 86, 88, 91, 93, 96, 98][i];
                    s.lamelle(t + i as f64 * 0.20, m, 0.03 + 0.005 * i as f64);
                }
            }
            Son::Grandi => {
                for (d, m) in [(0.0, 72), (0.0, 76), (0.0, 79), (0.18, 79), (0.32, 84), (0.32, 76), (0.55, 88), (0.55, 79), (0.55, 84)] {
                    s.lamelle(t + d, m, 0.09);
                }
            }
            Son::Coeur => {
                for (i, m) in [76, 79, 84, 88].into_iter().enumerate() {
                    s.lamelle(t + i as f64 * 0.09, m, 0.10);
                }
            }
            Son::Plante => {
                s.souffle(t, (600.0, 300.0), 0.12, 0.08);
                s.lamelle(t + 0.12, 79, 0.08);
            }
            Son::Arrose => {
                for i in 0..11 {
                    let f = [980.0, 1420.0, 1130.0, 1760.0, 1250.0][i % 5] * k;
                    s.glisse(&s.sons, t + i as f64 * 0.085, (f, f * 1.5), 0.04, Sine, 0.035);
                }
            }
            Son::Recolte => {
                s.glisse(&s.sons, t, (300.0, 720.0), 0.09, Sine, 0.13);
                for (d, m) in [(0.08, 79), (0.17, 83), (0.26, 86)] {
                    s.lamelle(t + d, m, 0.11);
                }
            }
            Son::Prend => s.glisse(&s.sons, t, (420.0 * k, 640.0 * k), 0.05, Sine, 0.09),
            Son::Pose => s.glisse(&s.sons, t, (440.0 * k, 300.0 * k), 0.05, Sine, 0.10),
            // « Mm-mm », sans reproche.
            Son::Non => {
                for (i, f) in [392.0, 349.0].into_iter().enumerate() {
                    s.glisse(&s.sons, t + i as f64 * 0.13, (f, f * 0.97), 0.13, Triangle, 0.10);
                }
            }
            Son::Note(n) => {
                let m = [72, 76, 79, 84][n % 4];
                s.lamelle(t, m, 0.20);
                s.onde(&[&s.sons, &s.salle], t, (frequence(m - 12), frequence(m - 12)), Sine, 0.004, 0.7, 0.07);
            }
            Son::Etoile => s.lamelle(t, [84, 86, 88, 91][(k * 40.0) as usize % 4], 0.09),
            Son::Mouille => {
                s.souffle(t, (1500.0, 380.0), 0.2, 0.08);
                s.glisse(&s.sons, t + 0.04, (240.0, 620.0), 0.09, Sine, 0.08);
            }
            Son::Glisse => s.souffle(t, (700.0, 2100.0), 0.24, 0.045),
            Son::Trouve => {
                for (d, m) in [(0.0, 79), (0.10, 84), (0.22, 88)] {
                    s.lamelle(t + d, m, 0.12);
                }
            }
            Son::Vide => s.glisse(&s.sons, t, (420.0, 330.0), 0.12, Triangle, 0.09),
        });
    }

    /// Un feu d'artifice, au loin, étouffé par la neige.
    pub fn boum(&mut self) {
        let f = self.hasard.entre(0.85, 1.15) as f64;
        self.jouer(|s, t| {
            s.glisse(&s.sons, t, (150.0 * f, 60.0), 0.32, OscillatorType::Sine, 0.07);
            for i in 0..6 {
                s.souffle(t + 0.12 + i as f64 * 0.06, (3600.0, 2200.0), 0.04, 0.010);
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
        let maitre = gain(2.0)?;
        let calme = ctx.create_dynamics_compressor().ok()?;
        calme.threshold().set_value(-15.0);
        calme.ratio().set_value(4.0);
        relie(&maitre, &calme)?;
        relie(&calme, &ctx.destination())?;

        let (musique, sons, ambiance) = (gain(0.0)?, gain(0.0)?, gain(0.0)?);
        // La musique passe derrière un voile : elle reste au second plan.
        let voile = ctx.create_biquad_filter().ok()?;
        voile.set_type(BiquadFilterType::Lowpass);
        voile.frequency().set_value(3400.0);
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
        // Trois airs tirés du même souffle : le bain, le vent et la pluie.
        let courant = |genre: BiquadFilterType, hz: f32, q: f32, vitesse: f32| {
            let source = ctx.create_buffer_source().ok()?;
            source.set_buffer(Some(&eau));
            source.set_loop(true);
            source.playback_rate().set_value(vitesse);
            let bande = ctx.create_biquad_filter().ok()?;
            bande.set_type(genre);
            bande.frequency().set_value(hz);
            bande.q().set_value(q);
            let filet = gain(0.0)?;
            relie(&source, &bande)?;
            relie(&bande, &filet)?;
            relie(&filet, &ambiance)?;
            source.start().ok()?;
            Some(filet)
        };
        let bain = courant(BiquadFilterType::Bandpass, 820.0, 0.6, 1.5)?;
        let vent = courant(BiquadFilterType::Bandpass, 380.0, 0.5, 0.8)?;
        let pluie = courant(BiquadFilterType::Highpass, 1700.0, 0.2, 5.0)?;

        // Souffle court pour les ploufs.
        let l = (taux * 1.6) as usize;
        let bruit = ctx.create_buffer(1, l as u32, taux).ok()?;
        let v: Vec<f32> = (0..l).map(|_| h.entre(-1.0, 1.0)).collect();
        bruit.copy_to_channel(&v, 0).ok()?;
        Some(Sortie { ctx, musique, sons, ambiance, salle, salle_musique, bain, vent, pluie, bruit })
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
        let salle: &AudioNode = &self.salle_musique;
        match n.timbre {
            Timbre::Corde => {
                let v = 0.078 * n.force;
                self.onde(&[sec, salle], t, (f, f), OscillatorType::Triangle, 0.004, n.duree * 0.8, v);
                self.onde(&[sec], t, (f * 2.0, f * 2.0), OscillatorType::Sine, 0.003, n.duree * 0.3, v * 0.5);
                self.onde(&[sec], t, (f * 3.0, f * 3.0), OscillatorType::Sine, 0.002, 0.12, v * 0.25);
            }
            Timbre::Bois => {
                let v = 0.10 * n.force;
                self.onde(&[sec, salle], t, (f, f), OscillatorType::Sine, 0.003, 0.75, v);
                self.onde(&[sec], t, (f * 4.0, f * 4.0), OscillatorType::Sine, 0.002, 0.08, v * 0.28);
            }
            Timbre::Voix => {
                // Elle arrive par en dessous, comme quand on fredonne.
                let v = 0.058 * n.force;
                self.onde(&[sec, salle], t, (f * 0.98, f), OscillatorType::Sine, 0.06, n.duree, v);
                self.onde(&[sec, salle], t, (f * 1.004, f * 1.002), OscillatorType::Triangle, 0.08, n.duree * 0.8, v * 0.35);
            }
            Timbre::Boite => {
                let v = 0.062 * n.force;
                self.onde(&[sec, salle], t, (f, f), OscillatorType::Sine, 0.004, n.duree * 1.5, v);
                self.onde(&[sec], t, (f * 3.0, f * 3.0), OscillatorType::Sine, 0.003, 0.35, v * 0.22);
                self.onde(&[sec], t, (f * 5.4, f * 5.4), OscillatorType::Sine, 0.002, 0.08, v * 0.12);
            }
            Timbre::Basse => {
                let v = 0.15 * n.force;
                self.onde(&[sec], t, (f, f), OscillatorType::Sine, 0.020, n.duree, v);
                self.onde(&[sec], t, (f * 2.0, f * 2.0), OscillatorType::Triangle, 0.012, n.duree * 0.5, v * 0.18);
            }
            Timbre::Nappe => {
                for ecart in [0.997, 1.004] {
                    self.tenue(t, f * ecart, n.duree, 0.009 * n.force);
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

    /// Lamelle de métal pincée : le son des trouvailles.
    fn lamelle(&self, t: f64, midi: i32, force: f64) {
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
        let monte = if h.chance(0.5) { 1.0 } else { -1.0 };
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
