//! Le compositeur : deux petits airs écrits à la main — la chanson de Pompon et sa berceuse —, que
//! chaque moment de la journée rejoue à sa façon. Rien ici ne touche au navigateur : `audio.rs` joue
//! les notes.

use crate::maths::Hasard;
use crate::temps::Moment;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timbre {
    /// Boîte à musique.
    Boite,
    /// Lame de bois.
    Bois,
    /// Petite corde pincée.
    Corde,
    /// Une voix toute ronde qui fredonne.
    Voix,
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

/// Ce que l'on écoute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disque {
    Matin,
    Jour,
    Soir,
    Nuit,
    Dodo,
    Jeu,
}

impl Disque {
    pub fn du_moment(m: Moment) -> Disque {
        match m {
            Moment::Matin => Disque::Matin,
            Moment::Jour => Disque::Jour,
            Moment::Soir => Disque::Soir,
            Moment::Nuit => Disque::Nuit,
        }
    }
}

/// Les disques de la pochette, dans l'ordre du tourne-disque.
pub const POCHETTE: [(&str, Option<Disque>); 5] = [
    ("Selon l’heure", None),
    ("Petit déjeuner", Some(Disque::Matin)),
    ("Après-midi", Some(Disque::Jour)),
    ("Sous le plaid", Some(Disque::Soir)),
    ("Boîte à musique", Some(Disque::Nuit)),
];

/// Une mélodie de huit mesures : temps et degré de la gamme (0 : la tonique, 7 : l'octave).
type Chant = [&'static [(f64, i32)]; 8];

/// La chanson de Pompon, à quatre temps.
const CHANSON: Chant = [
    &[(0.0, 4), (1.0, 2), (1.5, 4), (2.0, 7)],
    &[(0.0, 6), (1.0, 4), (1.5, 2), (2.0, 4)],
    &[(0.0, 5), (1.0, 7), (1.5, 5), (2.0, 2)],
    &[(0.0, 3), (1.0, 5), (2.0, 4)],
    &[(0.0, 4), (1.0, 2), (1.5, 4), (2.0, 7), (3.0, 8)],
    &[(0.0, 9), (1.0, 7), (2.0, 5)],
    &[(0.0, 3), (0.5, 5), (1.0, 8), (2.0, 5), (3.0, 3)],
    &[(0.0, 4), (1.0, 1), (2.0, 4)],
];
/// Le degré qui porte chaque mesure.
const ACCORDS: [i32; 8] = [0, 2, 5, 3, 0, 5, 1, 4];

/// La berceuse, à trois temps.
const BERCEUSE: Chant = [
    &[(0.0, 2), (1.5, 4), (2.0, 4)],
    &[(0.0, 5), (2.0, 4)],
    &[(0.0, 2), (1.0, 0), (2.0, 2)],
    &[(0.0, 1)],
    &[(0.0, 7), (1.5, 6), (2.0, 5)],
    &[(0.0, 5), (2.0, 3)],
    &[(0.0, 4), (1.0, 3), (2.0, 1)],
    &[(0.0, 0)],
];
const BERCEAU: [i32; 8] = [0, 3, 0, 4, 5, 3, 4, 0];

/// La façon de jouer d'un moment.
struct Air {
    /// Battements par minute, et temps par mesure.
    tempo: f64,
    temps: usize,
    /// Numéro MIDI de la tonique, à l'octave de la mélodie.
    tonique: i32,
    chant: &'static Chant,
    accords: &'static [i32; 8],
    timbre: Timbre,
    /// Qui égrène l'accord, et dans quel ordre, un doigt par demi-temps (9 : silence).
    main: Timbre,
    doigts: &'static [usize],
    /// Force de la nappe.
    nappe: f64,
}

const MATIN: Air = Air { tempo: 96.0, temps: 4, tonique: 72, chant: &CHANSON, accords: &ACCORDS, timbre: Timbre::Bois, main: Timbre::Corde, doigts: &[0, 9, 2, 1, 3, 9, 2, 1], nappe: 0.35 };
const JOUR: Air = Air { tempo: 84.0, temps: 4, tonique: 70, chant: &CHANSON, accords: &ACCORDS, timbre: Timbre::Voix, main: Timbre::Corde, doigts: &[0, 1, 2, 9, 3, 2, 1, 9], nappe: 0.45 };
const SOIR: Air = Air { tempo: 70.0, temps: 4, tonique: 68, chant: &CHANSON, accords: &ACCORDS, timbre: Timbre::Voix, main: Timbre::Bois, doigts: &[0, 9, 1, 9, 2, 9, 3, 9], nappe: 0.7 };
const NUIT: Air = Air { tempo: 72.0, temps: 3, tonique: 72, chant: &BERCEUSE, accords: &BERCEAU, timbre: Timbre::Boite, main: Timbre::Corde, doigts: &[0, 9, 1, 9, 2, 9], nappe: 0.6 };
const DODO: Air = Air { tempo: 56.0, temps: 3, tonique: 67, chant: &BERCEUSE, accords: &BERCEAU, timbre: Timbre::Boite, main: Timbre::Boite, doigts: &[9, 9, 1, 9, 2, 9], nappe: 0.9 };
const JEU: Air = Air { tempo: 118.0, temps: 4, tonique: 74, chant: &CHANSON, accords: &ACCORDS, timbre: Timbre::Bois, main: Timbre::Corde, doigts: &[0, 2, 1, 3, 0, 2, 3, 1], nappe: 0.2 };

fn air(d: Disque) -> &'static Air {
    match d {
        Disque::Matin => &MATIN,
        Disque::Jour => &JOUR,
        Disque::Soir => &SOIR,
        Disque::Nuit => &NUIT,
        Disque::Dodo => &DODO,
        Disque::Jeu => &JEU,
    }
}

const GAMME: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

/// Demi-tons au-dessus de la tonique.
fn degre(d: i32) -> i32 {
    GAMME[d.rem_euclid(7) as usize] + 12 * d.div_euclid(7)
}

/// Ramène une note entre `bas` et `bas + 11`.
fn replier(midi: i32, bas: i32) -> i32 {
    bas + (midi - bas).rem_euclid(12)
}

pub struct Compositeur {
    hasard: Hasard,
    mesure: usize,
    disque: Disque,
    /// Ce que fait la mélodie pendant ces huit mesures.
    tour: Tour,
}

#[derive(Clone, Copy, PartialEq)]
enum Tour {
    /// L'air, tel quel.
    Chante,
    /// L'air, avec une seconde voix une tierce plus bas.
    Duo,
    /// Une note de-ci, de-là : on laisse respirer.
    Reve,
    Silence,
}

impl Compositeur {
    pub fn new(graine: u64) -> Compositeur {
        Compositeur { hasard: Hasard::new(graine), mesure: 0, disque: Disque::Jour, tour: Tour::Silence }
    }

    /// Écrit la mesure suivante. Renvoie aussi sa durée (secondes).
    pub fn mesure(&mut self, disque: Disque) -> (Vec<Note>, f64) {
        // On change d'air entre deux phrases, jamais au milieu ; pour jouer ou dormir, tout de suite.
        let presse = matches!(disque, Disque::Jeu | Disque::Dodo) || matches!(self.disque, Disque::Jeu | Disque::Dodo);
        if disque != self.disque && (self.mesure % 4 == 0 || presse) {
            (self.disque, self.mesure) = (disque, 0);
        }
        let a = air(self.disque);
        let n = self.mesure;
        self.mesure += 1;
        if n % 8 == 0 {
            self.tour = match n / 8 {
                // Pour la berceuse et les jeux, l'air vient sans attendre.
                0 if presse => Tour::Chante,
                0 => Tour::Silence,
                1 => Tour::Chante,
                k => match (k % 4, self.hasard.chance(0.5)) {
                    (0, _) => Tour::Silence,
                    (1, _) => Tour::Chante,
                    (2, true) => Tour::Duo,
                    _ => Tour::Reve,
                },
            };
        }
        let temps = 60.0 / a.tempo;
        let duree = temps * a.temps as f64;
        let h = &mut self.hasard;
        // Rien n'est tout à fait à l'heure : ce sont de petites pattes qui jouent.
        let place = |t: f64, h: &mut Hasard| {
            let swing = if (t * 2.0).rem_euclid(2.0) == 1.0 { 0.06 } else { 0.0 };
            ((t + swing) * temps + h.entre(-0.007, 0.012) as f64).max(0.0)
        };
        let racine = a.accords[n % 8];
        // La fin d'un tour sur deux se pose sur la tonique.
        let repos = a.temps == 4 && n % 16 == 15;
        let racine = if repos { 0 } else { racine };
        let accord = [0, 2, 4, if repos { 7 } else { 6 }].map(|d| replier(a.tonique + degre(racine + d), 57));
        let mut accord = accord;
        accord.sort_unstable();
        let mut notes = Vec::new();

        for midi in accord.into_iter().take(3) {
            notes.push(Note { debut: 0.0, duree: duree * 1.12, midi, force: a.nappe, timbre: Timbre::Nappe });
        }
        let basse = replier(a.tonique + degre(racine), 36);
        notes.push(Note { debut: place(0.0, h), duree: 1.8 * temps, midi: basse, force: 0.85, timbre: Timbre::Basse });
        if a.temps == 4 && h.chance(0.7) {
            let quinte = replier(a.tonique + degre(racine + 4), basse);
            notes.push(Note { debut: place(2.0, h), duree: 1.2 * temps, midi: quinte, force: 0.5, timbre: Timbre::Basse });
        }
        for (k, doigt) in a.doigts.iter().enumerate() {
            if *doigt < 4 && !(k > 0 && h.chance(0.10)) {
                let force = h.entre(0.42, 0.62) as f64;
                notes.push(Note { debut: place(k as f64 * 0.5, h), duree: 1.6 * temps, midi: accord[*doigt], force, timbre: a.main });
            }
        }

        let chant: &[(f64, i32)] = if repos { &[(0.0, 2), (1.0, 1), (2.0, 0)] } else { a.chant[n % 8] };
        for (k, (t, d)) in chant.iter().enumerate() {
            let joue = match self.tour {
                Tour::Chante | Tour::Duo => true,
                Tour::Reve => k == 0 && n % 2 == 0 || h.chance(0.22),
                Tour::Silence => false,
            };
            if !joue {
                continue;
            }
            let quand = place(*t, h);
            // La note tient jusqu'à la suivante.
            let fin = chant.get(k + 1).map_or(a.temps as f64, |s| s.0);
            let duree = (fin - t + 0.35) * temps;
            let force = h.entre(0.62, 0.80) as f64 * if self.tour == Tour::Reve { 0.7 } else { 1.0 };
            let timbre = if self.tour == Tour::Reve { Timbre::Boite } else { a.timbre };
            notes.push(Note { debut: quand, duree, midi: a.tonique + degre(*d), force, timbre });
            if self.tour == Tour::Duo && k % 2 == 0 {
                notes.push(Note { debut: quand + 0.012, duree, midi: a.tonique + degre(d - 2), force: force * 0.5, timbre });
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
        for d in [Disque::Matin, Disque::Jour, Disque::Soir, Disque::Nuit, Disque::Dodo, Disque::Jeu] {
            let mut c = Compositeur::new(4);
            let a = air(d);
            let mut chantees = 0;
            for n in 0..240 {
                let (notes, duree) = c.mesure(d);
                assert!((1.5..4.0).contains(&duree));
                assert!(notes.len() < 26, "mesure {n} trop chargée");
                for x in &notes {
                    assert!((0.0..duree).contains(&x.debut) && x.duree > 0.2 && x.force <= 1.0, "{d:?} {x:?}");
                    assert!((36..=92).contains(&x.midi), "{x:?}");
                    assert!(GAMME.contains(&(x.midi - a.tonique).rem_euclid(12)), "{d:?} : fausse note {}", x.midi);
                }
                chantees += (c.tour != Tour::Silence) as usize;
            }
            // Il y a un air, mais il laisse aussi de la place au silence.
            assert!((120..220).contains(&chantees), "{d:?} : {chantees} mesures chantées sur 240");
        }
        assert!((frequence(69) - 440.0).abs() < 1e-9);
    }

    #[test]
    fn la_berceuse_vient_tout_de_suite() {
        let mut c = Compositeur::new(9);
        for _ in 0..3 {
            c.mesure(Disque::Jour);
        }
        let (notes, _) = c.mesure(Disque::Dodo);
        assert!(notes.iter().any(|n| n.timbre == Timbre::Boite));
        assert_eq!(c.disque, Disque::Dodo);
    }
}
