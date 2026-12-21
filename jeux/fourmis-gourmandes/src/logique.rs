//! Logique pure du jeu, sans navigateur : l'image à grignoter, les pixels
//! accessibles aux fourmis et la génération des tuiles de chaque niveau.
//! Testable avec `cargo test -p fourmis-gourmandes`.
//!
//! Règle centrale : les fourmis arrivent par le bas. Elles ne peuvent
//! croquer qu'un pixel « exposé » : sur la rangée du bas de l'image ou à côté
//! d'un pixel déjà croqué. L'image se mange donc du bas vers le haut, en
//! creusant des galeries.

use crate::niveaux;

/// Nombre de colonnes de tuiles sous les cases.
pub const NB_COLONNES: usize = 4;
/// Cases disponibles au départ de chaque niveau.
pub const CASES_DEPART: usize = 5;
/// Nombre maximal de cases (avec le bonus « + Case »).
pub const CASES_MAX: usize = 7;

/// Petit générateur pseudo-aléatoire (SplitMix64) : même graine, même niveau.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(graine: u64) -> Self {
        Self(graine ^ 0x9E37_79B9_7F4A_7C15)
    }

    pub fn suivant(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Entier dans [0, n).
    pub fn entier(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.suivant() % n as u64) as usize }
    }

    /// Réel dans [0, 1).
    pub fn reel(&mut self) -> f64 {
        (self.suivant() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Image en pixels : un indice de palette par pixel, ligne par ligne.
#[derive(Clone, Debug)]
pub struct Image {
    pub l: usize,
    pub h: usize,
    pub pixels: Vec<u8>,
    pub palette: Vec<[u8; 3]>,
    pub nom: &'static str,
}

/// État logique de l'image pendant la partie : quels pixels sont réservés
/// (une fourmi est partie les croquer) ou déjà mangés.
#[derive(Clone, Debug)]
pub struct Grille {
    pub l: usize,
    pub h: usize,
    pub couleur: Vec<u8>,
    /// Vrai tant qu'aucune fourmi n'a réservé ce pixel.
    pub vivant: Vec<bool>,
    restants: usize,
}

impl Grille {
    pub fn new(image: &Image) -> Self {
        let n = image.l * image.h;
        Self { l: image.l, h: image.h, couleur: image.pixels.clone(), vivant: vec![true; n], restants: n }
    }

    pub fn restants(&self) -> usize {
        self.restants
    }

    /// Un pixel vivant est exposé s'il est sur la rangée du bas (côté
    /// fourmilière) ou s'il touche un pixel déjà mangé.
    pub fn expose(&self, i: usize) -> bool {
        if !self.vivant[i] {
            return false;
        }
        let (x, y) = (i % self.l, i / self.l);
        y + 1 == self.h
            || (x > 0 && !self.vivant[i - 1])
            || (x + 1 < self.l && !self.vivant[i + 1])
            || (y > 0 && !self.vivant[i - self.l])
            || !self.vivant[i + self.l]
    }

    /// Distance (au carré, en demi-pixels) à la fourmilière, placée sous
    /// le milieu de l'image : les fourmis visent le pixel le plus proche.
    fn distance(&self, i: usize) -> i64 {
        let (x, y) = ((i % self.l) as i64, (i / self.l) as i64);
        let dx = 2 * x + 1 - self.l as i64;
        let dy = 2 * y + 1 - 2 * self.h as i64 - 6;
        dx * dx + dy * dy
    }

    /// Prochain pixel de cette couleur qu'une fourmi peut croquer.
    /// Déterministe : la génération et la partie font le même choix.
    pub fn cible(&self, couleur: u8) -> Option<usize> {
        let mut meilleur: Option<(i64, usize)> = None;
        for i in 0..self.couleur.len() {
            if self.couleur[i] == couleur && self.expose(i) {
                let d = self.distance(i);
                if meilleur.is_none_or(|(dm, _)| d < dm) {
                    meilleur = Some((d, i));
                }
            }
        }
        meilleur.map(|(_, i)| i)
    }

    /// Réserve un pixel (il compte comme mangé pour la suite du jeu).
    pub fn manger(&mut self, i: usize) {
        if self.vivant[i] {
            self.vivant[i] = false;
            self.restants -= 1;
        }
    }

    /// Pixels de cette couleur atteignables en ne mangeant que cette couleur :
    /// remplissage à partir des pixels exposés, à travers la même couleur.
    pub fn atteignables(&self, couleur: u8) -> usize {
        let n = self.couleur.len();
        let mut vu = vec![false; n];
        let mut pile: Vec<usize> = (0..n).filter(|&i| self.couleur[i] == couleur && self.expose(i)).collect();
        for &i in &pile {
            vu[i] = true;
        }
        let mut total = 0;
        while let Some(i) = pile.pop() {
            total += 1;
            let (x, y) = (i % self.l, i / self.l);
            let mut voisins = [usize::MAX; 4];
            if x > 0 { voisins[0] = i - 1; }
            if x + 1 < self.l { voisins[1] = i + 1; }
            if y > 0 { voisins[2] = i - self.l; }
            if y + 1 < self.h { voisins[3] = i + self.l; }
            for v in voisins {
                if v != usize::MAX && !vu[v] && self.vivant[v] && self.couleur[v] == couleur {
                    vu[v] = true;
                    pile.push(v);
                }
            }
        }
        total
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tuile {
    pub couleur: u8,
    pub nombre: u32,
}

#[derive(Clone, Debug)]
pub struct Niveau {
    pub numero: u32,
    pub image: Image,
    /// `colonnes[c][0]` est la tuile du dessus, la seule qu'on peut toucher.
    pub colonnes: Vec<Vec<Tuile>>,
    /// Colonne de chaque tuile dans l'ordre de la solution (pour les tests).
    pub solution: Vec<usize>,
}

/// Taille des tuiles selon le niveau : (min, max).
fn tailles(numero: u32) -> (u32, u32) {
    match numero {
        1..=2 => (5, 12),
        3..=5 => (6, 18),
        6..=10 => (8, 25),
        11..=20 => (10, 32),
        _ => (12, 44),
    }
}

/// Rangement selon le niveau : (longueur des séries de tuiles posées dans
/// une même colonne, écart de hauteur toléré entre colonnes).
pub fn rangement(numero: u32) -> (usize, usize) {
    match numero {
        1..=3 => (1, 1),
        4..=8 => (2, 1),
        9..=20 => (3, 2),
        _ => (4, 2),
    }
}

/// Range la séquence dans les colonnes, par séries, en gardant l'ordre de
/// chaque colonne : la séquence reste une solution.
pub fn ranger(sequence: &[Tuile], serie: usize, ecart: usize, rng: &mut Rng) -> (Vec<Vec<Tuile>>, Vec<usize>) {
    let mut colonnes: Vec<Vec<Tuile>> = vec![Vec::new(); NB_COLONNES];
    let mut solution = Vec::with_capacity(sequence.len());
    let mut i = 0;
    while i < sequence.len() {
        let min = colonnes.iter().map(Vec::len).min().unwrap_or(0);
        let candidates: Vec<usize> = (0..NB_COLONNES).filter(|&c| colonnes[c].len() <= min + ecart).collect();
        let c = candidates[rng.entier(candidates.len())];
        let n = 1 + rng.entier(serie.max(1));
        for t in sequence.iter().skip(i).take(n) {
            colonnes[c].push(*t);
            solution.push(c);
        }
        i += n;
    }
    (colonnes, solution)
}

/// Construit le niveau : on mange l'image une tuile à la fois (comme un
/// joueur qui n'aurait qu'une case), puis on range ces tuiles dans les
/// colonnes en gardant leur ordre. Le niveau est donc toujours soluble.
pub fn generer(numero: u32) -> Niveau {
    let numero = numero.max(1);
    let image = niveaux::image(numero);
    let mut rng = Rng::new(numero as u64 * 7919 + 17);
    let (tmin, tmax) = tailles(numero);
    let nb_couleurs = image.palette.len();

    let mut g = Grille::new(&image);
    let mut sequence: Vec<Tuile> = Vec::new();
    while g.restants() > 0 {
        // Couleurs mangeables maintenant, pondérées par ce qu'on peut en atteindre.
        let poids: Vec<usize> = (0..nb_couleurs as u8).map(|c| g.atteignables(c)).collect();
        let somme: usize = poids.iter().sum();
        let mut tirage = rng.entier(somme);
        let mut couleur = 0u8;
        for (c, &p) in poids.iter().enumerate() {
            if tirage < p {
                couleur = c as u8;
                break;
            }
            tirage -= p;
        }
        let dispo = poids[couleur as usize] as u32;
        let mut voulu = tmin + rng.entier((tmax - tmin + 1) as usize) as u32;
        if rng.reel() < 0.55 {
            voulu = (voulu / 5).max(1) * 5; // nombres ronds, plus lisibles
        }
        // Pas de miettes : si le reste serait minuscule, on prend tout.
        let nombre = if dispo <= voulu || dispo - voulu < tmin.min(5) { dispo } else { voulu };
        for _ in 0..nombre {
            let i = g.cible(couleur).expect("pixel atteignable");
            g.manger(i);
        }
        // Deux tuiles consécutives de la même couleur et petites : on fusionne.
        if let Some(der) = sequence.last_mut() {
            if der.couleur == couleur && der.nombre + nombre <= tmax {
                der.nombre += nombre;
                continue;
            }
        }
        sequence.push(Tuile { couleur, nombre });
    }

    let (serie, ecart) = rangement(numero);
    let (colonnes, solution) = ranger(&sequence, serie, ecart, &mut rng);
    Niveau { numero, image, colonnes, solution }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposition_par_le_bas() {
        let image = Image { l: 3, h: 3, pixels: vec![0; 9], palette: vec![[0, 0, 0]], nom: "test" };
        let mut g = Grille::new(&image);
        assert!(g.expose(7), "la rangée du bas est exposée");
        assert!(!g.expose(0), "le haut est caché");
        assert!(!g.expose(4), "le centre est caché");
        g.manger(7);
        assert!(g.expose(4), "le centre est exposé une fois le pixel du dessous mangé");
    }

    #[test]
    fn les_niveaux_sont_complets_et_solubles() {
        for n in 1..=60 {
            let niv = generer(n);
            let total: u32 = niv.colonnes.iter().flatten().map(|t| t.nombre).sum();
            assert_eq!(total as usize, niv.image.l * niv.image.h, "niveau {n} : total des tuiles");
            assert!(niv.colonnes.iter().flatten().all(|t| t.nombre > 0));
            assert!(niv.image.palette.len() >= niv.image.pixels.iter().copied().max().unwrap() as usize + 1);

            // Rejoue la solution avec une seule case : chaque tuile doit se vider.
            let mut g = Grille::new(&niv.image);
            let mut cols: Vec<std::collections::VecDeque<Tuile>> =
                niv.colonnes.iter().map(|c| c.iter().copied().collect()).collect();
            for &c in &niv.solution {
                let t = cols[c].pop_front().expect("tuile au sommet");
                for _ in 0..t.nombre {
                    let i = g.cible(t.couleur).unwrap_or_else(|| panic!("niveau {n} bloqué"));
                    g.manger(i);
                }
            }
            assert_eq!(g.restants(), 0, "niveau {n} : image entièrement mangée");
        }
    }

    #[test]
    fn meme_numero_meme_niveau() {
        assert_eq!(generer(7).colonnes, generer(7).colonnes);
    }
}
