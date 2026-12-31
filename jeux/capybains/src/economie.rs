//! Les règles du jeu, sans affichage : lieux à construire, prix, gains, absence et sauvegarde.
//! Rien ne se perd et rien ne presse : le seul mouvement possible, c'est vers l'avant.

pub const NB_ILES: usize = 5;
pub const NB_LIEUX: usize = 10;
/// Cinq étapes par lieu, comme les cinq pétales d'une fleur de cerisier.
pub const NIVEAU_MAX: usize = 5;

/// De quoi construire le premier bain.
const DEPART: f64 = 10.0;
/// Pendant une absence, les yuzus s'accumulent de moins en moins vite : une longue nuit vaut une
/// demi-heure de jeu. Assez pour s'offrir quelque chose au retour, jamais de quoi sauter une île,
/// et personne n'a besoin de se lever pour ramasser ses yuzus.
const ABSENCE_PLEINE: f64 = 1800.0;
const ABSENCE_RYTHME: f64 = 5400.0;

pub struct Lieu {
    pub nom: &'static str,
    pub ile: usize,
    pub prix: f64,
    /// Yuzus laissés par un invité au premier niveau.
    pub gain: f64,
    /// Durée d'une visite (secondes).
    pub duree: f32,
    /// Places à chaque niveau.
    pub places: [usize; NIVEAU_MAX],
}

const BAIN: [usize; NIVEAU_MAX] = [2, 3, 3, 4, 5];
const PAUSE: [usize; NIVEAU_MAX] = [1, 2, 2, 3, 3];

pub const LIEUX: [Lieu; NB_LIEUX] = [
    Lieu { nom: "Bain aux yuzus", ile: 0, prix: 10.0, gain: 4.0, duree: 8.0, places: BAIN },
    Lieu { nom: "Kiosque à mochis", ile: 0, prix: 45.0, gain: 7.0, duree: 7.0, places: PAUSE },
    Lieu { nom: "Bain à la fraise", ile: 1, prix: 260.0, gain: 13.0, duree: 10.0, places: BAIN },
    Lieu { nom: "Coin sieste", ile: 1, prix: 520.0, gain: 30.0, duree: 13.0, places: PAUSE },
    Lieu { nom: "Bain matcha", ile: 2, prix: 2_600.0, gain: 60.0, duree: 10.0, places: BAIN },
    Lieu { nom: "Salon de thé", ile: 2, prix: 4_800.0, gain: 130.0, duree: 11.0, places: PAUSE },
    Lieu { nom: "Bain de lavande", ile: 3, prix: 19_000.0, gain: 260.0, duree: 11.0, places: BAIN },
    Lieu { nom: "Balançoires", ile: 3, prix: 34_000.0, gain: 560.0, duree: 11.0, places: PAUSE },
    Lieu { nom: "Bain de lune", ile: 4, prix: 120_000.0, gain: 1_050.0, duree: 12.0, places: BAIN },
    Lieu { nom: "Lanternes à vœux", ile: 4, prix: 210_000.0, gain: 2_300.0, duree: 10.0, places: PAUSE },
];

/// Prix pour découvrir chaque île (la première est déjà là).
const PRIX_ILES: [f64; NB_ILES] = [0.0, 160.0, 1_500.0, 11_000.0, 70_000.0];
pub const NOMS_ILES: [&str; NB_ILES] = ["Île Yuzu", "Île Fraise", "Île Matcha", "Île Lavande", "Île Lune"];

/// Prix d'un embellissement, en parts du prix du lieu, et gain par visite à chaque niveau.
const EMBELLIR: [f64; NIVEAU_MAX - 1] = [1.1, 2.4, 5.0, 9.0];
const GAINS: [f64; NIVEAU_MAX] = [1.0, 1.5, 2.4, 3.6, 6.0];

/// Temps moyen entre deux invités à la même place (mesuré dans `vie.rs`).
const ROTATION: f64 = 2.7;

#[derive(Clone, Debug, PartialEq)]
pub struct Partie {
    pub yuzus: f64,
    /// Nombre d'îles découvertes.
    pub iles: usize,
    /// Niveau de chaque lieu, 0 tant qu'il n'est pas construit.
    pub niveaux: [usize; NB_LIEUX],
    /// Bêtes déjà venues (un bit par espèce).
    pub copains: u16,
    /// Conseils déjà donnés (un bit par conseil).
    pub conseils: u16,
    /// Heure du jeu, de 0 (matin) à 1.
    pub heure: f32,
    pub caresses: u32,
}

impl Default for Partie {
    fn default() -> Self {
        Partie { yuzus: DEPART, iles: 1, niveaux: [0; NB_LIEUX], copains: 0, conseils: 0, heure: 0.04, caresses: 0 }
    }
}

/// Arrondi à deux chiffres significatifs : des prix faciles à lire.
fn joli(prix: f64) -> f64 {
    let pas = 10f64.powf((prix.log10() - 1.0).floor()).max(1.0);
    (prix / pas).round() * pas
}

pub fn gain(lieu: usize, niveau: usize) -> f64 {
    (LIEUX[lieu].gain * GAINS[niveau.clamp(1, NIVEAU_MAX) - 1]).round()
}

pub fn places(lieu: usize, niveau: usize) -> usize {
    if niveau == 0 { 0 } else { LIEUX[lieu].places[niveau.min(NIVEAU_MAX) - 1] }
}

impl Partie {
    /// Prix de la prochaine étape d'un lieu : le construire, puis l'embellir.
    pub fn prix_lieu(&self, lieu: usize) -> Option<f64> {
        match self.niveaux[lieu] {
            0 => Some(LIEUX[lieu].prix),
            n if n < NIVEAU_MAX => Some(joli(LIEUX[lieu].prix * EMBELLIR[n - 1])),
            _ => None,
        }
    }

    pub fn prix_ile(&self) -> Option<f64> {
        PRIX_ILES.get(self.iles).copied()
    }

    /// L'île suivante se laisse deviner dès qu'un lieu est construit sur la dernière.
    pub fn ile_en_vue(&self) -> Option<usize> {
        let derniere = self.iles - 1;
        let habitee = LIEUX.iter().zip(&self.niveaux).any(|(l, n)| l.ile == derniere && *n > 0);
        (habitee && self.iles < NB_ILES).then_some(self.iles)
    }

    fn payer(&mut self, prix: Option<f64>) -> bool {
        match prix {
            Some(p) if self.yuzus >= p => {
                self.yuzus -= p;
                true
            }
            _ => false,
        }
    }

    /// Construit ou embellit un lieu. Renvoie `false` s'il manque des yuzus.
    pub fn ameliorer(&mut self, lieu: usize) -> bool {
        let ok = LIEUX[lieu].ile < self.iles && self.payer(self.prix_lieu(lieu));
        if ok {
            self.niveaux[lieu] += 1;
        }
        ok
    }

    pub fn decouvrir(&mut self) -> bool {
        let ok = self.ile_en_vue().is_some() && self.payer(self.prix_ile());
        if ok {
            self.iles += 1;
        }
        ok
    }

    pub fn places(&self, lieu: usize) -> usize {
        places(lieu, self.niveaux[lieu])
    }

    pub fn gain(&self, lieu: usize) -> f64 {
        gain(lieu, self.niveaux[lieu])
    }

    /// Yuzus gagnés par seconde quand tout tourne.
    pub fn revenu(&self) -> f64 {
        (0..NB_LIEUX)
            .filter(|&l| self.niveaux[l] > 0)
            .map(|l| self.places(l) as f64 * self.gain(l) / (LIEUX[l].duree as f64 + ROTATION))
            .sum()
    }

    /// Ce que les invités ont laissé pendant une absence de `secondes`.
    pub fn absence(&self, secondes: f64) -> f64 {
        let temps = ABSENCE_PLEINE * (1.0 - (-secondes.max(0.0) / ABSENCE_RYTHME).exp());
        (self.revenu() * temps).floor()
    }

    /// Tout est construit et fleuri.
    pub fn complet(&self) -> bool {
        self.iles == NB_ILES && self.niveaux.iter().all(|n| *n == NIVEAU_MAX)
    }

    // ---------- Sauvegarde ----------

    /// Une ligne de texte ; `instant` : date de la sauvegarde (secondes).
    pub fn ecrire(&self, instant: f64) -> String {
        let niveaux: Vec<String> = self.niveaux.iter().map(usize::to_string).collect();
        format!(
            "1;{:.0};{};{};{};{};{:.4};{};{:.0}",
            self.yuzus.floor(),
            self.iles,
            niveaux.join(","),
            self.copains,
            self.conseils,
            self.heure,
            self.caresses,
            instant
        )
    }

    /// Relit une sauvegarde et sa date. Un texte abîmé donne `None` : on repart d'une partie neuve.
    pub fn lire(texte: &str) -> Option<(Partie, f64)> {
        let c: Vec<&str> = texte.split(';').collect();
        if c.len() != 9 || c[0] != "1" {
            return None;
        }
        let yuzus: f64 = c[1].parse().ok()?;
        let iles: usize = c[2].parse().ok()?;
        let lus: Vec<usize> = c[3].split(',').map(|n| n.parse().ok()).collect::<Option<_>>()?;
        let mut niveaux: [usize; NB_LIEUX] = lus.try_into().ok()?;
        if !yuzus.is_finite() || yuzus < 0.0 || !(1..=NB_ILES).contains(&iles) {
            return None;
        }
        for (n, l) in niveaux.iter_mut().zip(&LIEUX) {
            *n = if l.ile < iles { (*n).min(NIVEAU_MAX) } else { 0 };
        }
        let partie = Partie {
            yuzus,
            iles,
            niveaux,
            copains: c[4].parse().ok()?,
            conseils: c[5].parse().ok()?,
            heure: c[6].parse::<f32>().ok().filter(|h| h.is_finite())?.rem_euclid(1.0),
            caresses: c[7].parse().ok()?,
        };
        Some((partie, c[8].parse().ok()?))
    }
}

/// 1240 → « 1 240 », 1 250 000 → « 1,25 M ».
pub fn nombre(n: f64) -> String {
    let n = n.max(0.0).floor();
    if n >= 1e6 {
        let m = (n / 1e4).floor() / 100.0;
        let texte = if m >= 100.0 { format!("{:.0}", m.floor()) } else { format!("{m:.2}") };
        let texte = if texte.contains('.') { texte.trim_end_matches('0').trim_end_matches('.').to_string() } else { texte };
        return format!("{}\u{202F}M", texte.replace('.', ","));
    }
    let chiffres = format!("{n:.0}");
    let mut s = String::new();
    for (i, c) in chiffres.chars().enumerate() {
        if i > 0 && (chiffres.len() - i) % 3 == 0 {
            s.push('\u{202F}');
        }
        s.push(c);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nombres_lisibles() {
        assert_eq!(nombre(0.0), "0");
        assert_eq!(nombre(999.9), "999");
        assert_eq!(nombre(1240.0), "1\u{202F}240");
        assert_eq!(nombre(999_999.0), "999\u{202F}999");
        assert_eq!(nombre(1_000_000.0), "1\u{202F}M");
        assert_eq!(nombre(1_250_000.0), "1,25\u{202F}M");
        assert_eq!(nombre(12_300_000.0), "12,3\u{202F}M");
        assert_eq!(nombre(230_000_000.0), "230\u{202F}M");
    }

    #[test]
    fn chaque_etape_rapporte_plus() {
        for l in 0..NB_LIEUX {
            let mut p = Partie { iles: NB_ILES, yuzus: 1e12, ..Partie::default() };
            let mut avant = (0.0, 0.0);
            while let Some(prix) = p.prix_lieu(l) {
                assert!(p.ameliorer(l));
                let apres = (prix, p.revenu());
                assert!(apres.1 > avant.1, "{} : le revenu stagne", LIEUX[l].nom);
                assert!(p.niveaux[l] == 1 || apres.0 >= avant.0, "{} : prix en baisse", LIEUX[l].nom);
                avant = apres;
            }
            assert_eq!(p.niveaux[l], NIVEAU_MAX);
            assert!(!p.ameliorer(l), "un lieu complet ne s'achète plus");
        }
    }

    #[test]
    fn on_ne_peut_pas_se_bloquer() {
        // Au départ, on a exactement de quoi construire le premier bain, et rien d'autre.
        let p = Partie::default();
        assert!(p.yuzus >= p.prix_lieu(0).unwrap() && p.yuzus < p.prix_lieu(1).unwrap());
        assert_eq!(p.ile_en_vue(), None);
        // Une île pas encore découverte n'accepte aucun achat.
        let mut riche = Partie { yuzus: 1e9, ..Partie::default() };
        assert!(!riche.ameliorer(2) && !riche.decouvrir());
        assert_eq!(riche.yuzus, 1e9);
        assert!(riche.ameliorer(0) && riche.decouvrir() && riche.ameliorer(2));
    }

    #[test]
    fn absence_mesuree() {
        let mut p = Partie::default();
        assert_eq!(p.absence(3600.0), 0.0);
        p.ameliorer(0);
        assert!(p.absence(3600.0) > 0.0);
        assert!(p.absence(8.0 * 3600.0) > 1.9 * p.absence(3600.0));
        assert!(p.absence(1e9) <= p.revenu() * ABSENCE_PLEINE);
        assert_eq!(p.absence(-50.0), 0.0);
        // Partir ne rapporte jamais plus que rester.
        assert!([5.0, 60.0, 3600.0].iter().all(|&t| p.absence(t) < 0.4 * p.revenu() * t));
    }

    #[test]
    fn sauvegarde_aller_retour() {
        let mut p = Partie { yuzus: 123_456.0, iles: 3, copains: 0b101, conseils: 3, heure: 0.625, caresses: 42, ..Partie::default() };
        p.niveaux = [5, 4, 3, 2, 1, 0, 0, 0, 0, 0];
        assert_eq!(Partie::lire(&p.ecrire(1_700_000_000.0)), Some((p.clone(), 1_700_000_000.0)));
        for abime in ["", "1;2", "2;0;1;0,0,0,0,0,0,0,0,0,0;0;0;0;0;0", "1;NaN;1;0,0,0,0,0,0,0,0,0,0;0;0;0;0;0", "1;5;9;0;0;0;0;0;0"] {
            assert_eq!(Partie::lire(abime), None, "{abime}");
        }
        // Un lieu sur une île inconnue est ignoré plutôt que de casser la partie.
        let (q, _) = Partie::lire("1;5;1;1,9,3,0,0,0,0,0,0,0;0;0;0.5;0;0").unwrap();
        assert_eq!(q.niveaux, [1, 5, 0, 0, 0, 0, 0, 0, 0, 0]);
    }
}
