//! Rythme de la partie : quand un joueur tranquille peut-il s'offrir chaque étape ?
//! `cargo run -p capybains --release --example rythme`

use capybains::economie::{LIEUX, NB_LIEUX, NOMS_ILES, Partie, nombre};

/// Un joueur ne ramasse pas tout dans la seconde et regarde un peu le paysage.
const ATTENTION: f64 = 0.85;

fn main() {
    let mut p = Partie::default();
    let (mut t, mut dernier, mut attente_max) = (0.0f64, 0.0f64, 0.0f64);
    while !p.complet() {
        // Il achète ce qui coûte le moins cher parmi ce qu'il voit.
        let lieux = (0..NB_LIEUX).filter(|&l| LIEUX[l].ile < p.iles).filter_map(|l| Some((p.prix_lieu(l)?, Some(l))));
        let ile = p.ile_en_vue().and(p.prix_ile()).map(|prix| (prix, None));
        let Some((prix, choix)) = lieux.chain(ile).min_by(|a, b| a.0.total_cmp(&b.0)) else { break };
        if p.yuzus < prix {
            let attente = (prix - p.yuzus) / (p.revenu() * ATTENTION);
            t += attente;
            p.yuzus = prix;
        }
        match choix {
            Some(l) => {
                p.ameliorer(l);
                println!("{:>6.1} min  (+{:>4.0} s)  {:>9}  {} niveau {}", t / 60.0, t - dernier, nombre(prix), LIEUX[l].nom, p.niveaux[l]);
            }
            None => {
                p.decouvrir();
                println!("{:>6.1} min  (+{:>4.0} s)  {:>9}  ☁ {}", t / 60.0, t - dernier, nombre(prix), NOMS_ILES[p.iles - 1]);
            }
        }
        attente_max = attente_max.max(t - dernier);
        dernier = t;
    }
    println!("\nTout est fleuri après {:.0} min ; plus longue attente : {:.0} s ; revenu final : {}/min", t / 60.0, attente_max, nombre(p.revenu() * 60.0));
}
