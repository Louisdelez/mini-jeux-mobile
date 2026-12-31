//! Le compositeur : de petites ritournelles écrites mesure par mesure, une couleur par moment de la
//! journée. Rien ici ne touche au navigateur : `audio.rs` joue les notes.

use crate::maths::Hasard;
use crate::temps::Moment;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timbre {
    /// Guitare pincée, toute proche.
    Guitare,
    /// Lame de bois.
    Marimba,
    /// Quelqu'un sifflote.
    Sifflet,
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

/// Le style d'un moment de la journée.
struct Air {
    /// Battements par minute, et temps par mesure.
    tempo: f64,
    temps: usize,
    /// Basse et quatre notes de chaque accord (numéros MIDI).
    grille: [(i32, [i32; 4]); 8],
    /// Notes de la mélodie, du grave à l'aigu.
    gamme: [i32; 8],
    chant: Timbre,
    /// Ordre dans lequel la guitare égrène l'accord, un doigt par demi-temps (9 : silence).
    doigts: &'static [usize],
    /// Part des mesures chantées.
    bavard: f32,
}

/// Matin : une valse claire en sol.
const MATIN: Air = Air {
    tempo: 104.0,
    temps: 3,
    grille: [
        (43, [59, 62, 67, 71]),
        (40, [59, 62, 64, 67]),
        (36, [60, 64, 67, 71]),
        (38, [57, 62, 66, 69]),
        (43, [59, 62, 67, 71]),
        (47, [57, 62, 66, 69]),
        (45, [60, 64, 67, 69]),
        (38, [60, 62, 66, 69]),
    ],
    gamme: [71, 74, 76, 79, 81, 83, 86, 88],
    chant: Timbre::Marimba,
    doigts: &[0, 2, 1, 3, 2, 1],
    bavard: 0.72,
};

/// Journée : une balade en do.
const JOUR: Air = Air {
    tempo: 92.0,
    temps: 4,
    grille: [
        (36, [60, 64, 67, 71]),
        (45, [60, 64, 67, 69]),
        (38, [60, 62, 65, 69]),
        (43, [59, 62, 65, 67]),
        (40, [59, 62, 64, 67]),
        (45, [57, 60, 64, 67]),
        (41, [57, 60, 64, 65]),
        (43, [57, 60, 62, 67]),
    ],
    gamme: [67, 69, 72, 74, 76, 79, 81, 84],
    chant: Timbre::Sifflet,
    doigts: &[0, 9, 2, 1, 9, 3, 2, 1],
    bavard: 0.66,
};

/// Soir : le feu, en fa.
const SOIR: Air = Air {
    tempo: 74.0,
    temps: 4,
    grille: [
        (41, [57, 60, 64, 67]),
        (40, [55, 60, 62, 64]),
        (38, [57, 60, 62, 65]),
        (36, [55, 60, 64, 67]),
        (34, [57, 58, 62, 65]),
        (45, [55, 60, 64, 67]),
        (43, [58, 62, 65, 69]),
        (36, [58, 60, 65, 67]),
    ],
    gamme: [65, 67, 69, 72, 74, 77, 79, 81],
    chant: Timbre::Sifflet,
    doigts: &[0, 1, 2, 3, 9, 2, 1, 9],
    bavard: 0.5,
};

/// Nuit : une berceuse en ré.
const NUIT: Air = Air {
    tempo: 66.0,
    temps: 3,
    grille: [
        (38, [57, 61, 62, 66]),
        (47, [57, 59, 62, 66]),
        (43, [59, 62, 66, 67]),
        (45, [57, 59, 61, 64]),
        (42, [57, 61, 64, 66]),
        (47, [57, 59, 62, 66]),
        (40, [59, 62, 64, 67]),
        (45, [57, 61, 62, 64]),
    ],
    gamme: [69, 71, 74, 76, 78, 81, 83, 86],
    chant: Timbre::Boite,
    doigts: &[0, 9, 2, 9, 1, 9],
    bavard: 0.55,
};

fn air(m: Moment) -> &'static Air {
    match m {
        Moment::Matin => &MATIN,
        Moment::Jour => &JOUR,
        Moment::Soir => &SOIR,
        Moment::Nuit => &NUIT,
    }
}

/// Rythmes de la mélodie, en temps ; ceux qui dépassent la mesure sont laissés de côté.
const RYTHMES: [&[f64]; 7] = [
    &[0.0, 1.0, 1.5, 2.0],
    &[0.0, 0.5, 1.0, 2.0, 3.0],
    &[0.5, 1.0, 2.0, 2.5],
    &[0.0, 1.5, 2.0, 3.0],
    &[0.0, 0.5, 1.5, 2.5],
    &[1.0, 1.5, 2.0, 3.5],
    &[0.0, 2.0, 2.5],
];

pub struct Compositeur {
    hasard: Hasard,
    mesure: usize,
    moment: Moment,
    /// Motif en cours : moments (temps) et degrés de la gamme.
    motif: Vec<(f64, i32)>,
}

impl Compositeur {
    pub fn new(graine: u64) -> Compositeur {
        Compositeur { hasard: Hasard::new(graine), mesure: 0, moment: Moment::Jour, motif: Vec::new() }
    }

    fn nouveau_motif(&mut self, a: &Air) {
        let h = &mut self.hasard;
        let rythme = RYTHMES[h.entier(RYTHMES.len())];
        let mut degre = 2 + h.entier(4) as i32;
        self.motif = rythme
            .iter()
            .filter(|t| **t < a.temps as f64)
            .map(|t| {
                let ici = (*t, degre);
                degre = (degre + [-2, -1, -1, 1, 1, 2, 3][h.entier(7)]).clamp(0, a.gamme.len() as i32 - 1);
                ici
            })
            .collect();
    }

    /// Écrit la mesure suivante. Renvoie aussi sa durée (secondes).
    pub fn mesure(&mut self, moment: Moment) -> (Vec<Note>, f64) {
        // On change d'air entre deux phrases, jamais au milieu.
        if moment != self.moment && self.mesure % 4 == 0 {
            (self.moment, self.mesure) = (moment, 0);
        }
        let a = air(self.moment);
        let n = self.mesure;
        self.mesure += 1;
        let temps = 60.0 / a.tempo;
        let duree = temps * a.temps as f64;
        let (basse, accord) = a.grille[n % 8];
        let mut notes = Vec::new();
        let h = &mut self.hasard;
        // Rien n'est tout à fait à l'heure : ce sont des pattes qui jouent.
        let place = |t: f64, h: &mut Hasard| {
            let swing = if (t * 2.0).rem_euclid(2.0) == 1.0 { 0.07 } else { 0.0 };
            ((t + swing) * temps + h.entre(-0.008, 0.012) as f64).max(0.0)
        };

        for midi in accord.into_iter().skip(1) {
            notes.push(Note { debut: 0.0, duree: duree * 1.12, midi, force: 0.5, timbre: Timbre::Nappe });
        }
        notes.push(Note { debut: place(0.0, h), duree: 1.8 * temps, midi: basse, force: 0.9, timbre: Timbre::Basse });
        if a.temps == 4 {
            let quinte = if h.chance(0.6) { basse + 7 } else { basse + 12 };
            // La quinte reste dans la gamme de l'air.
            let quinte = if a.grille.iter().any(|g| g.0.rem_euclid(12) == quinte.rem_euclid(12)) { quinte } else { basse + 12 };
            notes.push(Note { debut: place(2.0, h), duree: 1.3 * temps, midi: quinte, force: 0.55, timbre: Timbre::Basse });
        }
        for (k, doigt) in a.doigts.iter().enumerate() {
            if *doigt < 4 && (k == 0 || !h.chance(0.12)) {
                let force = h.entre(0.5, 0.72) as f64 * if k == 0 { 1.15 } else { 1.0 };
                notes.push(Note { debut: place(k as f64 * 0.5, h), duree: 1.7 * temps, midi: accord[*doigt], force, timbre: Timbre::Guitare });
            }
        }

        // Mélodie : un motif, sa réponse, puis on laisse respirer.
        let dans_phrase = n % 4;
        if dans_phrase == 0 {
            self.nouveau_motif(a);
        }
        let envie = a.bavard + [0.25, 0.12, 0.2, -0.4][dans_phrase];
        if (n / 4) % 3 != 2 && n >= 4 && self.hasard.chance(envie) {
            let decale = if dans_phrase == 1 { [-1, 1][self.hasard.entier(2)] } else { 0 };
            for (t, degre) in self.motif.clone() {
                let d = (degre + decale).clamp(0, a.gamme.len() as i32 - 1);
                let h = &mut self.hasard;
                let force = h.entre(0.5, 0.75) as f64;
                notes.push(Note { debut: place(t, h), duree: 1.1 * temps, midi: a.gamme[d as usize], force, timbre: a.chant });
            }
        }
        notes.sort_by(|a, b| a.debut.total_cmp(&b.debut));
        (notes, duree)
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
        // Sol, do, fa et ré majeur.
        for (moment, tonique) in [(Moment::Matin, 7), (Moment::Jour, 0), (Moment::Soir, 5), (Moment::Nuit, 2)] {
            let mut c = Compositeur::new(4);
            let mut chantees = 0;
            for n in 0..240 {
                let (notes, duree) = c.mesure(moment);
                assert!((1.5..4.0).contains(&duree));
                assert!(notes.iter().any(|x| x.timbre == Timbre::Guitare), "mesure {n} sans guitare");
                assert!(notes.len() < 24, "mesure {n} trop chargée");
                for x in &notes {
                    assert!((0.0..duree).contains(&x.debut) && x.duree > 0.2 && x.force <= 1.0, "{x:?}");
                    assert!((28..=92).contains(&x.midi));
                    assert!([0, 2, 4, 5, 7, 9, 11].contains(&(x.midi - tonique).rem_euclid(12)), "{moment:?} : fausse note {}", x.midi);
                }
                chantees += notes.iter().any(|x| matches!(x.timbre, Timbre::Marimba | Timbre::Sifflet | Timbre::Boite)) as usize;
            }
            // Il y a une mélodie, mais elle laisse de la place au silence.
            assert!((50..150).contains(&chantees), "{moment:?} : {chantees} mesures chantées sur 240");
        }
        assert!((frequence(69) - 440.0).abs() < 1e-9);
    }
}
