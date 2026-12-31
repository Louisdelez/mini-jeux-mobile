//! Le compositeur : une musique lo-fi en fa majeur, écrite mesure par mesure, qui ne se répète jamais
//! tout à fait. Rien ici ne touche au navigateur : `audio.rs` joue les notes.

use crate::maths::Hasard;

/// Durée d'un temps, puis d'une mesure (secondes) : 66 battements par minute, un cœur au repos.
pub const TEMPS: f64 = 60.0 / 66.0;
pub const MESURE: f64 = 4.0 * TEMPS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timbre {
    /// Piano électrique, rond et feutré.
    Piano,
    /// Boîte à musique.
    Boite,
    Basse,
    /// Souffle tenu derrière les accords.
    Nappe,
}

#[derive(Clone, Copy, Debug)]
pub struct Note {
    /// Début dans la mesure et durée (secondes).
    pub debut: f64,
    pub duree: f64,
    pub midi: i32,
    /// De 0 à 1.
    pub force: f64,
    pub timbre: Timbre,
}

/// Basse et quatre notes de chaque accord (numéros MIDI).
const GRILLE: [(i32, [i32; 4]); 8] = [
    (41, [57, 60, 64, 67]), // fa majeur 9
    (38, [53, 57, 60, 64]), // ré mineur 9
    (34, [57, 60, 62, 65]), // si bémol majeur 9
    (36, [58, 62, 65, 67]), // do suspendu
    (33, [55, 60, 64, 67]), // la mineur 7
    (38, [57, 60, 64, 65]), // ré mineur 9
    (31, [53, 57, 58, 62]), // sol mineur 9
    (36, [58, 62, 64, 67]), // do 9
];

/// Gamme pentatonique de fa : toutes ses notes vont avec tous les accords.
const GAMME: [i32; 9] = [69, 72, 74, 77, 79, 81, 84, 86, 89];

const RYTHMES: [&[f64]; 6] = [
    &[0.0, 1.0, 1.5, 2.5],
    &[0.5, 1.0, 2.0, 3.0],
    &[0.0, 0.5, 1.0, 2.5],
    &[1.0, 1.5, 2.5],
    &[0.0, 1.5, 3.0],
    &[0.5, 1.5, 2.0, 3.5],
];

pub struct Compositeur {
    hasard: Hasard,
    mesure: usize,
    /// Motif en cours : moments (temps) et degrés de la gamme.
    motif: Vec<(f64, i32)>,
}

impl Compositeur {
    pub fn new(graine: u64) -> Compositeur {
        Compositeur { hasard: Hasard::new(graine), mesure: 0, motif: Vec::new() }
    }

    fn nouveau_motif(&mut self) {
        let h = &mut self.hasard;
        let rythme = RYTHMES[h.entier(RYTHMES.len())];
        let mut degre = 3 + h.entier(4) as i32;
        self.motif = rythme
            .iter()
            .map(|t| {
                let ici = (*t, degre);
                degre = (degre + [-2, -1, -1, 1, 1, 2][h.entier(6)]).clamp(0, GAMME.len() as i32 - 1);
                ici
            })
            .collect();
    }

    /// Écrit la mesure suivante ; `nuit` de 0 à 1 : plus grave et plus clairsemé.
    pub fn mesure(&mut self, nuit: f32) -> Vec<Note> {
        let n = self.mesure;
        self.mesure += 1;
        let (basse, accord) = GRILLE[n % 8];
        let mut notes = Vec::new();
        let h = &mut self.hasard;
        // Les doubles croches traînent un peu, et rien n'est tout à fait à l'heure.
        let place = |t: f64, h: &mut Hasard| {
            let swing = if (t * 2.0).rem_euclid(2.0) == 1.0 { 0.10 } else { 0.0 };
            ((t + swing) * TEMPS + h.entre(-0.010, 0.014) as f64).max(0.0)
        };

        for midi in accord {
            notes.push(Note { debut: 0.0, duree: MESURE * 1.15, midi, force: 0.5, timbre: Timbre::Nappe });
        }
        // Basse : la fondamentale, puis un rappel.
        notes.push(Note { debut: place(0.0, h), duree: 2.2 * TEMPS, midi: basse, force: 0.95, timbre: Timbre::Basse });
        let rappel = if h.reel() < 0.5 { basse + 7 } else { basse + 12 };
        notes.push(Note { debut: place(2.5, h), duree: 1.3 * TEMPS, midi: rappel, force: 0.5, timbre: Timbre::Basse });

        // Accords : posés, repris, ou égrenés.
        let egrene = h.reel() < 0.28;
        for (i, midi) in accord.into_iter().enumerate() {
            let t = if egrene { i as f64 * 0.5 } else { 0.0 };
            let etale = if egrene { 0.0 } else { i as f64 * 0.022 };
            let force = h.entre(0.62, 0.80) as f64;
            notes.push(Note { debut: place(t, h) + etale, duree: 3.4 * TEMPS, midi, force, timbre: Timbre::Piano });
        }
        let reprises: &[f64] = match h.entier(4) {
            0 => &[2.5],
            1 => &[1.5, 3.0],
            2 => &[2.0],
            _ => &[],
        };
        for t in reprises.iter().filter(|t| !egrene || **t > 2.2) {
            for (i, midi) in accord.into_iter().skip(1).enumerate() {
                let force = h.entre(0.30, 0.44) as f64;
                let debut = place(*t, h) + i as f64 * 0.018;
                notes.push(Note { debut, duree: 1.9 * TEMPS, midi, force, timbre: Timbre::Piano });
            }
        }

        // Mélodie : un motif, sa réponse, puis on laisse respirer.
        let dans_phrase = n % 4;
        if dans_phrase == 0 {
            self.nouveau_motif();
        }
        let chante = match dans_phrase {
            0 | 2 => true,
            1 => self.hasard.reel() < 0.8,
            _ => self.hasard.reel() < 0.25,
        };
        // La première phrase laisse la musique s'installer ; une phrase sur trois reste sans mélodie.
        let phrase = n / 4;
        if chante && phrase % 3 != 0 && self.hasard.reel() > 0.35 * nuit {
            let decale = if dans_phrase == 1 { [-1, 1][self.hasard.entier(2)] } else { 0 };
            let motif = self.motif.clone();
            for (i, (t, degre)) in motif.iter().enumerate() {
                if nuit > 0.5 && i % 2 == 1 {
                    continue;
                }
                let d = (degre + decale).clamp(0, GAMME.len() as i32 - 1);
                let grave = if nuit > 0.5 { 12 } else { 0 };
                let h = &mut self.hasard;
                let force = h.entre(0.45, 0.72) as f64;
                let debut = place(*t, h);
                notes.push(Note { debut, duree: 1.8 * TEMPS, midi: GAMME[d as usize] - grave, force, timbre: Timbre::Boite });
            }
        }
        notes.sort_by(|a, b| a.debut.total_cmp(&b.debut));
        notes
    }
}

/// Fréquence d'une note MIDI (la 3 = 69 = 440 Hz).
pub fn frequence(midi: i32) -> f64 {
    440.0 * 2f64.powf((midi - 69) as f64 / 12.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn musique_douce_et_juste() {
        let mut c = Compositeur::new(4);
        let mut melodies = 0;
        for n in 0..400 {
            let nuit = if n > 200 { 1.0 } else { 0.0 };
            let notes = c.mesure(nuit);
            assert!(notes.iter().any(|x| x.timbre == Timbre::Piano && x.debut < 0.2), "mesure {n} sans accord");
            assert!(notes.len() < 40, "mesure {n} trop chargée");
            for x in &notes {
                assert!((0.0..MESURE).contains(&x.debut) && x.duree > 0.2 && x.force <= 1.0);
                assert!((28..=92).contains(&x.midi));
                // Fa majeur : aucune note étrangère.
                assert!([0, 2, 4, 5, 7, 9, 10].contains(&x.midi.rem_euclid(12)), "fausse note {}", x.midi);
            }
            melodies += notes.iter().any(|x| x.timbre == Timbre::Boite) as usize;
        }
        // Il y a une mélodie, mais elle laisse de la place au silence.
        assert!((80..240).contains(&melodies), "{melodies} mesures chantées sur 400");
        assert!((frequence(69) - 440.0).abs() < 1e-9);
    }
}
