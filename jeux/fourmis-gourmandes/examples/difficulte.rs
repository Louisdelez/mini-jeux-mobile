//! Mesure la difficulté : part de parties gagnées par un joueur qui choisit
//! ses tuiles au hasard (fourmis instantanées).
use fourmis_gourmandes::logique::{generer, Grille, Rng, Tuile, CASES_DEPART};

fn partie(n: u32, graine: u64) -> bool {
    let niv = generer(n);
    let mut g = Grille::new(&niv.image);
    let mut cols: Vec<Vec<Tuile>> = niv.colonnes.clone();
    let mut cases: Vec<Option<Tuile>> = vec![None; std::env::var("CASES").ok().and_then(|c| c.parse().ok()).unwrap_or(CASES_DEPART)];
    let mut rng = Rng::new(graine);
    loop {
        // Les fourmis mangent tout ce qu'elles peuvent.
        let mut bouge = true;
        while bouge {
            bouge = false;
            for c in cases.iter_mut() {
                if let Some(t) = c {
                    while t.nombre > 0 { match g.cible(t.couleur) { Some(i) => { g.manger(i); t.nombre -= 1; bouge = true; } None => break } }
                    if t.nombre == 0 { *c = None; }
                }
            }
        }
        if g.restants() == 0 { return true; }
        let Some(libre) = cases.iter().position(Option::is_none) else { return false };
        let non_vides: Vec<usize> = (0..cols.len()).filter(|&c| !cols[c].is_empty()).collect();
        if non_vides.is_empty() { return false; }
        let c = non_vides[rng.entier(non_vides.len())];
        cases[libre] = Some(cols[c].remove(0));
    }
}

fn main() {
    for n in [1u32, 2, 3, 5, 8, 10, 12, 15, 20, 25, 30, 40] {
        let gagnees = (0..200).filter(|&s| partie(n, s)).count();
        let niv = generer(n);
        println!("niveau {n:>2} ({:<18}) tuiles {:>3}  hasard gagne {:>3}%", niv.image.nom, niv.colonnes.iter().map(Vec::len).sum::<usize>(), gagnees / 2);
    }
}
