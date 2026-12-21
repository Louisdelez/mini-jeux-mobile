//! Logique pure du jeu, sans navigateur : flacons, versements, génération
//! des niveaux et solveur. Testable avec `cargo test -p tri-potions`.

use std::collections::HashSet;

/// Nombre de doses dans un flacon.
pub const CAPACITE: usize = 4;
/// Nombre de couleurs différentes disponibles.
pub const NB_COULEURS_MAX: usize = 12;
/// Flacons vides au départ de chaque niveau.
pub const FLACONS_VIDES: usize = 2;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Flacon {
    pub capacite: usize,
    /// Doses du fond vers le haut.
    pub contenu: Vec<u8>,
}

impl Flacon {
    pub fn vide(capacite: usize) -> Self {
        Self { capacite, contenu: Vec::with_capacity(capacite) }
    }

    pub fn sommet(&self) -> Option<u8> {
        self.contenu.last().copied()
    }

    pub fn est_vide(&self) -> bool {
        self.contenu.is_empty()
    }

    pub fn place_libre(&self) -> usize {
        self.capacite - self.contenu.len()
    }

    /// Nombre de doses identiques consécutives au sommet.
    pub fn bloc_sommet(&self) -> usize {
        match self.sommet() {
            None => 0,
            Some(c) => self.contenu.iter().rev().take_while(|&&x| x == c).count(),
        }
    }

    /// Non vide et d'une seule couleur.
    pub fn est_uni(&self) -> bool {
        match self.contenu.first() {
            None => false,
            Some(&c) => self.contenu.iter().all(|&x| x == c),
        }
    }

    /// Plein et d'une seule couleur : le flacon est bouché.
    pub fn est_complet(&self) -> bool {
        self.contenu.len() == self.capacite && self.est_uni()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Coup {
    pub de: usize,
    pub vers: usize,
    pub couleur: u8,
    pub quantite: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plateau {
    pub flacons: Vec<Flacon>,
}

impl Plateau {
    /// Doses qui couleraient de `de` vers `vers` (0 si interdit).
    pub fn quantite_versable(&self, de: usize, vers: usize) -> usize {
        let n = self.flacons.len();
        if de == vers || de >= n || vers >= n {
            return 0;
        }
        let a = &self.flacons[de];
        let b = &self.flacons[vers];
        let Some(c) = a.sommet() else { return 0 };
        if a.est_complet() || b.place_libre() == 0 {
            return 0;
        }
        if let Some(cb) = b.sommet() {
            if cb != c {
                return 0;
            }
        }
        a.bloc_sommet().min(b.place_libre())
    }

    pub fn verser(&mut self, de: usize, vers: usize) -> Option<Coup> {
        let quantite = self.quantite_versable(de, vers);
        if quantite == 0 {
            return None;
        }
        let couleur = self.flacons[de].sommet()?;
        for _ in 0..quantite {
            let x = self.flacons[de].contenu.pop()?;
            self.flacons[vers].contenu.push(x);
        }
        Some(Coup { de, vers, couleur, quantite })
    }

    pub fn annuler(&mut self, coup: &Coup) {
        for _ in 0..coup.quantite {
            if let Some(x) = self.flacons[coup.vers].contenu.pop() {
                self.flacons[coup.de].contenu.push(x);
            }
        }
    }

    pub fn est_gagne(&self) -> bool {
        self.flacons.iter().all(|f| f.est_vide() || f.est_complet())
    }

    /// Un coup qui change vraiment quelque chose (verser un flacon uni
    /// entier dans un flacon vide ne sert à rien).
    fn coup_utile(&self, de: usize, vers: usize) -> bool {
        self.quantite_versable(de, vers) > 0
            && !(self.flacons[de].est_uni() && self.flacons[vers].est_vide())
    }

    pub fn a_des_coups(&self) -> bool {
        let n = self.flacons.len();
        (0..n).any(|de| (0..n).any(|vers| self.coup_utile(de, vers)))
    }

    /// Clé canonique (indépendante de l'ordre des flacons) pour le solveur.
    fn cle(&self) -> Vec<u8> {
        let mut tries: Vec<&Flacon> = self.flacons.iter().collect();
        tries.sort_by(|a, b| (a.capacite, &a.contenu).cmp(&(b.capacite, &b.contenu)));
        let mut cle = Vec::with_capacity(self.flacons.len() * (CAPACITE + 1));
        for f in tries {
            cle.extend_from_slice(&f.contenu);
            cle.push(0xF0 | f.capacite as u8);
        }
        cle
    }

    /// Coups à essayer, les plus prometteurs d'abord.
    fn coups_candidats(&self) -> Vec<(usize, usize)> {
        let n = self.flacons.len();
        let mut coups: Vec<(i32, usize, usize)> = Vec::new();
        for de in 0..n {
            let mut capacites_vides_vues: Vec<usize> = Vec::new();
            for vers in 0..n {
                if !self.coup_utile(de, vers) {
                    continue;
                }
                let a = &self.flacons[de];
                let b = &self.flacons[vers];
                let score = if b.est_vide() {
                    // Tous les flacons vides de même capacité se valent.
                    if capacites_vides_vues.contains(&b.capacite) {
                        continue;
                    }
                    capacites_vides_vues.push(b.capacite);
                    0
                } else {
                    let q = self.quantite_versable(de, vers);
                    let mut s = 10;
                    if b.contenu.len() + q == b.capacite && b.est_uni() {
                        s += 20; // complète un flacon
                    }
                    if q == a.bloc_sommet() {
                        s += 5; // déplace le bloc entier
                    }
                    if b.est_uni() {
                        s += 3;
                    }
                    s
                };
                coups.push((score, de, vers));
            }
        }
        coups.sort_by(|x, y| y.0.cmp(&x.0));
        coups.into_iter().map(|(_, de, vers)| (de, vers)).collect()
    }

    /// Cherche une solution (profondeur d'abord). `limite` borne le nombre
    /// d'états visités ; `None` si aucune solution trouvée dans la limite.
    pub fn resoudre(&self, limite: usize) -> Option<Vec<(usize, usize)>> {
        let mut p = self.clone();
        let mut vus = HashSet::new();
        let mut chemin = Vec::new();
        let mut noeuds = 0;
        if dfs(&mut p, &mut vus, &mut chemin, &mut noeuds, limite) {
            Some(chemin)
        } else {
            None
        }
    }
}

fn dfs(
    p: &mut Plateau,
    vus: &mut HashSet<Vec<u8>>,
    chemin: &mut Vec<(usize, usize)>,
    noeuds: &mut usize,
    limite: usize,
) -> bool {
    if p.est_gagne() {
        return true;
    }
    *noeuds += 1;
    if *noeuds > limite || !vus.insert(p.cle()) {
        return false;
    }
    for (de, vers) in p.coups_candidats() {
        let Some(coup) = p.verser(de, vers) else { continue };
        chemin.push((de, vers));
        if dfs(p, vus, chemin, noeuds, limite) {
            return true;
        }
        chemin.pop();
        p.annuler(&coup);
    }
    false
}

/// Générateur pseudo-aléatoire SplitMix64 (déterministe par niveau).
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(graine: u64) -> Self {
        Self(graine)
    }

    pub fn suivant(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn sous(&mut self, n: usize) -> usize {
        (self.suivant() % n as u64) as usize
    }

    pub fn reel(&mut self) -> f64 {
        (self.suivant() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn melanger<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.sous(i + 1);
            v.swap(i, j);
        }
    }
}

/// Nombre de couleurs du niveau : 3, 4, 4, 5, 5, 6… jusqu'à 12.
pub fn nb_couleurs(niveau: u32) -> usize {
    match niveau {
        0 | 1 => 3,
        n => (3 + n as usize / 2).min(NB_COULEURS_MAX),
    }
}

/// Génère le niveau `niveau` : mélange aléatoire (toujours le même pour un
/// niveau donné), vérifié soluble par le solveur.
pub fn generer(niveau: u32) -> Plateau {
    let n = nb_couleurs(niveau);
    let mut graine = 0x5EED_u64 ^ (niveau as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    loop {
        let mut rng = Rng::new(graine);
        let mut palette: Vec<u8> = (0..NB_COULEURS_MAX as u8).collect();
        rng.melanger(&mut palette);
        let mut doses: Vec<u8> = (0..n)
            .flat_map(|i| std::iter::repeat_n(palette[i], CAPACITE))
            .collect();
        rng.melanger(&mut doses);
        let mut flacons: Vec<Flacon> = doses
            .chunks(CAPACITE)
            .map(|c| Flacon { capacite: CAPACITE, contenu: c.to_vec() })
            .collect();
        flacons.extend((0..FLACONS_VIDES).map(|_| Flacon::vide(CAPACITE)));
        let plateau = Plateau { flacons };

        // Évite les mélanges trop faciles (doses voisines déjà assorties).
        let paires: usize = plateau
            .flacons
            .iter()
            .map(|f| f.contenu.windows(2).filter(|w| w[0] == w[1]).count())
            .sum();
        let trop_facile = paires > n / 3 + 1 || plateau.flacons.iter().any(|f| f.est_complet());

        if !trop_facile && plateau.resoudre(200_000).is_some() {
            return plateau;
        }
        graine = rng.suivant();
    }
}

// ---------------------------------------------------------------------------
// Score
// ---------------------------------------------------------------------------

/// Points pour chaque flacon bouché (multipliés par le combo).
pub const POINTS_FLACON: u32 = 100;

/// Points d'un coup qui vient d'être joué (`apres` = plateau après le coup).
/// Boucher un flacon rapporte 100 × combo ; le combo grandit tant que les
/// coups successifs bouchent chacun un flacon. Renvoie (points, combo).
pub fn points_du_coup(apres: &Plateau, coup: &Coup, combo_precedent: u32) -> (u32, u32) {
    if apres.flacons[coup.vers].est_complet() {
        let combo = combo_precedent + 1;
        (POINTS_FLACON * combo, combo)
    } else {
        (0, 0)
    }
}

/// Récapitulatif des points gagnés à la fin d'un niveau.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bilan {
    /// Points des flacons bouchés (combos compris).
    pub flacons: u32,
    /// Niveau réussi : 50 par couleur.
    pub reussite: u32,
    /// Peu de coups par rapport à l'objectif : jusqu'à 40 par couleur.
    pub efficacite: u32,
    /// Sans indice : 25 par couleur.
    pub sans_indice: u32,
    /// Sans flacon bonus : 25 par couleur.
    pub sans_bonus: u32,
    /// De 1 à 3.
    pub etoiles: u8,
}

impl Bilan {
    pub fn total(&self) -> u32 {
        self.flacons + self.reussite + self.efficacite + self.sans_indice + self.sans_bonus
    }
}

/// `objectif` : nombre de coups de la solution trouvée par le solveur.
pub fn bilan(couleurs: usize, points_flacons: u32, coups: usize, objectif: usize, indices: u32, bonus: bool) -> Bilan {
    let c = couleurs as u32;
    let ratio = coups as f64 / objectif.max(1) as f64;
    // Pleins points jusqu'à l'objectif, plus rien au double de l'objectif.
    let efficacite = (40.0 * c as f64 * (2.0 - ratio).clamp(0.0, 1.0)).round() as u32;
    let mut etoiles: i32 = 3;
    if ratio > 1.0 {
        etoiles -= 1;
    }
    if ratio > 1.5 {
        etoiles -= 1;
    }
    if indices > 0 {
        etoiles -= 1;
    }
    if bonus {
        etoiles -= 1;
    }
    Bilan {
        flacons: points_flacons,
        reussite: 50 * c,
        efficacite,
        sans_indice: if indices == 0 { 25 * c } else { 0 },
        sans_bonus: if bonus { 0 } else { 25 * c },
        etoiles: etoiles.max(1) as u8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(contenu: &[u8]) -> Flacon {
        Flacon { capacite: CAPACITE, contenu: contenu.to_vec() }
    }

    #[test]
    fn versement_simple_et_annulation() {
        let mut p = Plateau { flacons: vec![f(&[1, 2, 2]), f(&[3, 2]), f(&[])] };
        assert_eq!(p.quantite_versable(0, 1), 2);
        let coup = p.verser(0, 1).unwrap();
        assert_eq!(p.flacons[0].contenu, vec![1]);
        assert_eq!(p.flacons[1].contenu, vec![3, 2, 2, 2]);
        p.annuler(&coup);
        assert_eq!(p.flacons[0].contenu, vec![1, 2, 2]);
        assert_eq!(p.flacons[1].contenu, vec![3, 2]);
    }

    #[test]
    fn versement_limite_par_la_place() {
        let mut p = Plateau { flacons: vec![f(&[2, 2, 2]), f(&[1, 1, 2])] };
        let coup = p.verser(0, 1).unwrap();
        assert_eq!(coup.quantite, 1);
        assert_eq!(p.flacons[0].contenu, vec![2, 2]);
    }

    #[test]
    fn versements_interdits() {
        let p = Plateau { flacons: vec![f(&[1]), f(&[2]), f(&[3, 3, 3, 3]), f(&[])] };
        assert_eq!(p.quantite_versable(0, 1), 0); // couleurs différentes
        assert_eq!(p.quantite_versable(2, 3), 0); // flacon bouché
        assert_eq!(p.quantite_versable(3, 0), 0); // source vide
        assert_eq!(p.quantite_versable(0, 0), 0);
    }

    #[test]
    fn victoire() {
        let p = Plateau { flacons: vec![f(&[1, 1, 1, 1]), f(&[]), f(&[2, 2, 2, 2])] };
        assert!(p.est_gagne());
        let p = Plateau { flacons: vec![f(&[1, 1]), f(&[1, 1])] };
        assert!(!p.est_gagne());
    }

    #[test]
    fn solveur_trouve_une_solution_valide() {
        let p = Plateau { flacons: vec![f(&[1, 2, 1, 2]), f(&[2, 1, 2, 1]), f(&[]), f(&[])] };
        let sol = p.resoudre(100_000).expect("soluble");
        let mut q = p.clone();
        for (de, vers) in sol {
            q.verser(de, vers).expect("coup valide");
        }
        assert!(q.est_gagne());
    }

    #[test]
    fn niveaux_generes_solubles_et_deterministes() {
        for niveau in 1..=40 {
            let p = generer(niveau);
            assert_eq!(p, generer(niveau));
            let n = nb_couleurs(niveau);
            assert_eq!(p.flacons.len(), n + FLACONS_VIDES);
            let total: usize = p.flacons.iter().map(|f| f.contenu.len()).sum();
            assert_eq!(total, n * CAPACITE);
            let sol = p.resoudre(500_000).expect("niveau soluble");
            let mut q = p.clone();
            for (de, vers) in sol {
                q.verser(de, vers).unwrap();
            }
            assert!(q.est_gagne(), "niveau {niveau}");
        }
    }

    #[test]
    fn combo_quand_on_bouche_plusieurs_flacons_daffilee() {
        let mut p = Plateau { flacons: vec![f(&[1, 1, 1]), f(&[1]), f(&[2, 2, 2]), f(&[2])] };
        let c1 = p.verser(1, 0).unwrap();
        assert_eq!(points_du_coup(&p, &c1, 0), (100, 1));
        let c2 = p.verser(3, 2).unwrap();
        assert_eq!(points_du_coup(&p, &c2, 1), (200, 2));
        let mut q = Plateau { flacons: vec![f(&[1]), f(&[])] };
        let c3 = q.verser(0, 1).unwrap();
        assert_eq!(points_du_coup(&q, &c3, 2), (0, 0));
    }

    #[test]
    fn bilan_recompense_lefficacite_et_lautonomie() {
        let parfait = bilan(4, 400, 10, 10, 0, false);
        assert_eq!(parfait.etoiles, 3);
        assert_eq!(parfait.total(), 400 + 200 + 160 + 100 + 100);
        let moyen = bilan(4, 400, 13, 10, 0, false);
        assert_eq!(moyen.etoiles, 2);
        assert!(moyen.efficacite < parfait.efficacite);
        let aide = bilan(4, 400, 25, 10, 2, true);
        assert_eq!(aide.etoiles, 1);
        assert_eq!((aide.efficacite, aide.sans_indice, aide.sans_bonus), (0, 0, 0));
        assert!(aide.total() > 0);
    }
}
