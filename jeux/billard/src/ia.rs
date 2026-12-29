//! L'ordinateur : il cherche les billes empochables, simule chaque coup avec la
//! vraie physique, garde le meilleur, puis vise avec plus ou moins de précision.

use crate::physique::{Compte, LARGEUR, LIGNE_CASSE, LONGUEUR, POCHES, RAYON, Table, Tir, V2, v2};
use crate::regles::{Main, Partie, Rng};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Niveau {
    Facile,
    Moyen,
    Difficile,
}

impl Niveau {
    pub const TOUS: [Niveau; 3] = [Niveau::Facile, Niveau::Moyen, Niveau::Difficile];

    /// Tremblement de la visée (écart-type, en degrés).
    fn tremblement(self) -> f64 {
        match self {
            Niveau::Facile => 1.9,
            Niveau::Moyen => 0.45,
            Niveau::Difficile => 0.1,
        }
    }

    /// Tient-il compte de la place où la blanche s'arrête ?
    fn prevoit(self) -> bool {
        self != Niveau::Facile
    }
}

/// Un coup envisagé, avec la place de la blanche s'il l'a en main.
#[derive(Clone, Copy, Debug)]
pub struct Projet {
    pub place: Option<V2>,
    pub tir: Tir,
    /// Chance d'empocher estimée par la géométrie (0 à 1).
    chance: f64,
    note: f64,
}

/// Point visé dans chaque poche : un peu devant le trou.
fn bouche(poche: usize) -> V2 {
    let (c, _) = POCHES[poche];
    let centre = v2(LARGEUR / 2.0, c.y.clamp(LARGEUR / 2.0, LONGUEUR - LARGEUR / 2.0));
    c + (centre - c).unite() * 0.045
}

/// Coup direct de la blanche (en `blanche`) sur `cible` vers `poche` :
/// direction de tir et chance de réussite, si le chemin est libre.
fn coup_direct(table: &Table, blanche: V2, cible: usize, poche: usize) -> Option<(f64, f64)> {
    let b = table.billes[cible].p;
    let but = bouche(poche);
    let vers = but - b;
    let d = vers.unite();
    let fantome = b - d * (2.0 * RAYON);
    let trajet = fantome - blanche;
    let e = trajet.unite();
    let coupe = e.dot(d);
    // Poche du milieu : inaccessible trop en biais.
    let entree = if poche >= 4 { d.x.abs() } else { 1.0 };
    if coupe < 0.2 || entree < 0.45 || trajet.norme() < 1e-6 {
        return None;
    }
    if !table.place_valable(cible, fantome, false) && fantome_hors_table(fantome) {
        return None;
    }
    if !table.passage_libre(b, but, [0, cible]) || !table.passage_libre(blanche, fantome, [0, cible]) {
        return None;
    }
    // Erreur de visée tolérée (en radians), ramenée à une chance.
    let jeu = 0.04 * entree / vers.norme().max(0.05);
    let tolerance = jeu * (2.0 * RAYON / trajet.norme().max(0.06)) * coupe;
    Some((e.angle(), tolerance / (tolerance + 0.004)))
}

fn fantome_hors_table(p: V2) -> bool {
    p.x < RAYON * 0.9 || p.x > LARGEUR - RAYON * 0.9 || p.y < RAYON * 0.9 || p.y > LONGUEUR - RAYON * 0.9
}

/// Meilleure chance d'empocher pour le joueur au tir, depuis la place de la blanche.
fn meilleure_chance(partie: &Partie) -> f64 {
    if partie.main == Main::Partout {
        return 0.9;
    }
    let blanche = partie.table.billes[0].p;
    let mut chances: Vec<f64> = partie
        .cibles()
        .into_iter()
        .flat_map(|b| (0..POCHES.len()).map(move |k| (b, k)))
        .filter_map(|(b, k)| coup_direct(&partie.table, blanche, b, k).map(|c| c.1))
        .collect();
    chances.sort_by(|a, b| b.total_cmp(a));
    chances.first().map_or(0.0, |c| c * 0.85 + chances.get(1).unwrap_or(&0.0) * 0.15)
}

/// Recherche étalée sur plusieurs images, pour ne pas figer l'écran.
pub struct Reflexion {
    partie: Partie,
    niveau: Niveau,
    projets: Vec<Projet>,
    i: usize,
    secours: bool,
    /// Projets retenus pour la vérification avec une visée tremblante.
    finale: Option<usize>,
}

impl Reflexion {
    pub fn nouvelle(partie: &Partie, niveau: Niveau, rng: &mut Rng) -> Self {
        let projets = if partie.casse { casses(rng) } else { projets(partie, niveau) };
        Self { partie: partie.clone(), niveau, projets, i: 0, secours: false, finale: None }
    }

    /// Simule au plus `n` coups. Rend le coup choisi quand la recherche est finie.
    pub fn avancer(&mut self, n: usize, rng: &mut Rng) -> Option<Projet> {
        for _ in 0..n {
            if let Some(fin) = self.finale {
                if self.i >= fin {
                    return Some(self.choisir(rng));
                }
                self.verifier(self.i);
                self.i += 1;
            } else if self.i < self.projets.len() {
                let p = self.projets[self.i];
                self.projets[self.i].note = self.noter(&p, 0.0);
                self.i += 1;
            } else if !self.secours && !self.partie.casse && self.projets.iter().all(|p| p.note < 40.0) {
                // Rien d'empochable : on cherche au moins un coup sans faute.
                self.secours = true;
                self.projets.extend(balayage(&self.partie));
            } else {
                self.projets.sort_by(|a, b| b.note.total_cmp(&a.note));
                self.i = 0;
                self.finale = Some(if self.niveau == Niveau::Difficile { self.projets.len().min(10) } else { 0 });
            }
        }
        None
    }

    fn noter(&self, projet: &Projet, ecart: f64) -> f64 {
        let mut p = self.partie.clone();
        let moi = p.joueur;
        if let Some(place) = projet.place {
            p.table.billes[0].p = place;
        }
        let compte: Compte = p.table.simuler(&Tir { angle: projet.tir.angle + ecart, ..projet.tir });
        let verdict = p.conclure(&compte);
        if let Some(g) = verdict.gagnant {
            return if g == moi { 1000.0 } else { -1000.0 };
        }
        let mut note = projet.chance * 25.0;
        if verdict.faute.is_some() {
            note -= 150.0;
        }
        if verdict.rejoue {
            note += 100.0;
        }
        for &b in compte.empochees.iter().filter(|&&b| b != 0) {
            note += if p.groupe(moi).is_some_and(|g| crate::regles::Groupe::de(b) == Some(g.autre())) { -12.0 } else { 6.0 };
        }
        if self.niveau.prevoit() {
            let suite = meilleure_chance(&p);
            note += if p.joueur == moi { 60.0 * suite } else { -60.0 * suite };
        }
        note
    }

    /// Refait le coup avec une petite erreur de chaque côté : un coup qui ne
    /// passe qu'au millimètre perd sa place.
    fn verifier(&mut self, i: usize) {
        let p = self.projets[i];
        let e = self.niveau.tremblement().to_radians();
        self.projets[i].note = (p.note + self.noter(&p, e) + self.noter(&p, -e)) / 3.0;
    }

    fn choisir(&mut self, rng: &mut Rng) -> Projet {
        self.projets.sort_by(|a, b| b.note.total_cmp(&a.note));
        let mut p = self.projets[0];
        // À la casse, tout le monde tape au même endroit.
        let e = if self.partie.casse { 0.3 } else { self.niveau.tremblement() };
        p.tir.angle += (rng.cloche() * e).to_radians();
        p.tir.vitesse *= 1.0 + rng.cloche() * 0.03;
        p
    }
}

fn projet(place: Option<V2>, angle: f64, vitesse: f64, effet_y: f64, chance: f64) -> Projet {
    Projet { place, tir: Tir { angle, vitesse, effet: v2(0.0, effet_y) }, chance, note: f64::MIN }
}

fn casses(rng: &mut Rng) -> Vec<Projet> {
    (0..5)
        .map(|_| {
            let place = v2(0.5 + (rng.reel() - 0.5) * 0.5, LIGNE_CASSE + 0.04);
            let angle = (crate::physique::MOUCHE - place).angle();
            projet(Some(place), angle, 6.0 + rng.reel() * 0.4, 0.0, 0.0)
        })
        .collect()
}

fn projets(partie: &Partie, niveau: Niveau) -> Vec<Projet> {
    let table = &partie.table;
    let cibles = partie.cibles();
    // (place, direction, chance, distance à parcourir)
    let mut coups: Vec<(Option<V2>, f64, f64, f64)> = Vec::new();
    for &b in &cibles {
        for k in 0..POCHES.len() {
            let distance = (bouche(k) - table.billes[b].p).norme();
            let mut essayer = |place: Option<V2>| {
                let blanche = place.unwrap_or(table.billes[0].p);
                if let Some((angle, chance)) = coup_direct(table, blanche, b, k) {
                    coups.push((place, angle, chance, distance + (table.billes[b].p - blanche).norme()));
                }
            };
            if partie.main == Main::Partout {
                // Bille en main : derrière la bille, presque dans l'axe.
                let d = (bouche(k) - table.billes[b].p).unite();
                for biais in [-0.35_f64, 0.0, 0.35] {
                    let recul = V2::depuis_angle(d.angle() + biais) * 0.28;
                    let place = table.billes[b].p - recul;
                    if table.place_valable(0, place, false) {
                        essayer(Some(place));
                    }
                }
            } else {
                essayer(None);
            }
        }
    }
    coups.sort_by(|a, b| b.2.total_cmp(&a.2));
    coups.truncate(14);
    let effets: &[f64] = if niveau == Niveau::Difficile { &[0.0, -0.8, 0.7] } else { &[0.0] };
    let forces: &[f64] = if niveau == Niveau::Facile { &[1.5] } else { &[1.0, 1.4, 2.1] };
    let mut projets = Vec::new();
    for (place, angle, chance, distance) in coups {
        for f in forces {
            for &e in effets {
                projets.push(projet(place, angle, (f * (0.75 + 0.55 * distance)).min(4.5), e, chance));
            }
        }
    }
    projets
}

/// Coups dans toutes les directions, à deux forces.
fn balayage(partie: &Partie) -> Vec<Projet> {
    let place = (partie.main == Main::Partout).then_some(partie.table.billes[0].p);
    (0..120)
        .flat_map(|k| {
            let angle = k as f64 * std::f64::consts::TAU / 120.0;
            [1.4, 2.8].map(|v| projet(place, angle, v, 0.0, 0.0))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physique::{Bille, NB};
    use crate::regles::Groupe;

    fn jouer(partie: &Partie, niveau: Niveau) -> Projet {
        let mut rng = Rng::new(5);
        let mut r = Reflexion::nouvelle(partie, niveau, &mut rng);
        (0..2000).find_map(|_| r.avancer(8, &mut rng)).expect("la réflexion se termine")
    }

    #[test]
    fn empoche_un_coup_facile() {
        let mut p = Partie::nouvelle(&mut Rng::new(1), 0);
        p.casse = false;
        p.main = Main::Non;
        p.groupe0 = Some(Groupe::Pleines);
        p.table.billes = [Bille::default(); NB];
        for (b, x, y) in [(0, 0.5, 0.6), (2, 0.25, 0.25), (8, 0.8, 1.7), (12, 0.7, 1.0)] {
            p.table.billes[b] = Bille { p: v2(x, y), en_jeu: true, ..Bille::default() };
        }
        let coup = jouer(&p, Niveau::Difficile);
        assert_eq!(p.table.simuler(&coup.tir).empochees, vec![2]);
    }

    #[test]
    fn la_place_choisie_est_valable() {
        for graine in 0..12 {
            let mut p = Partie::nouvelle(&mut Rng::new(graine), 0);
            let casse = jouer(&p, Niveau::Moyen);
            let place = casse.place.expect("la casse se joue bille en main");
            assert!(p.table.place_valable(0, place, true));
            assert!(casse.tir.vitesse > 5.0, "la casse est franche");
            p.table.billes[0].p = place;
            let compte = p.table.simuler(&casse.tir);
            assert!(compte.premiere.is_some(), "la casse touche le triangle");
            p.conclure(&compte);
            p.main = Main::Partout;
            if let Some(place) = jouer(&p, Niveau::Moyen).place {
                assert!(p.table.place_valable(0, place, false));
            }
        }
    }
}
