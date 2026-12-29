//! Mesure la force de l'ordinateur : il joue des parties entières contre lui-même.
//! `cargo run -p billard --release --example duel`
use billard::ia::{Niveau, Reflexion};
use billard::regles::{Partie, Rng};
use std::time::{Duration, Instant};

#[derive(Default)]
struct Bilan {
    victoires: [u32; 2],
    coups: [u32; 2],
    reussis: [u32; 2],
    fautes: [u32; 2],
    abandon: u32,
    image_max: Duration,
    reflexion_max: Duration,
}

fn partie(niveaux: [Niveau; 2], graine: u64, b: &mut Bilan) {
    let mut rng = Rng::new(graine);
    let mut p = Partie::nouvelle(&mut rng, (graine % 2) as usize);
    for _ in 0..300 {
        let j = p.joueur;
        let debut = Instant::now();
        let mut r = Reflexion::nouvelle(&p, niveaux[j], &mut rng);
        let projet = loop {
            let t = Instant::now();
            let choix = r.avancer(1, &mut rng);
            b.image_max = b.image_max.max(t.elapsed());
            if let Some(c) = choix {
                break c;
            }
        };
        b.reflexion_max = b.reflexion_max.max(debut.elapsed());
        if let Some(place) = projet.place {
            p.table.billes[0].p = place;
        }
        let compte = p.table.simuler(&projet.tir);
        let v = p.conclure(&compte);
        b.coups[j] += 1;
        b.reussis[j] += v.rejoue as u32;
        b.fautes[j] += v.faute.is_some() as u32;
        if let Some(g) = v.gagnant {
            b.victoires[g] += 1;
            return;
        }
    }
    b.abandon += 1;
}

fn main() {
    use Niveau::*;
    let n = 40;
    let duels = [[Facile, Facile], [Moyen, Moyen], [Difficile, Difficile], [Facile, Moyen], [Moyen, Difficile]];
    // Un fil par duel : la mesure complète tient en quelques secondes.
    std::thread::scope(|s| {
        let fils = duels.map(|duel| {
            s.spawn(move || {
                let mut b = Bilan::default();
                (0..n).for_each(|g| partie(duel, g, &mut b));
                (duel, b)
            })
        });
        for (duel, b) in fils.map(|f| f.join().expect("duel")) {
            println!("{:?} contre {:?} : {:?} victoires, {} sans fin", duel[0], duel[1], b.victoires, b.abandon);
            for j in 0..2 {
                let pour_cent = |x: u32| 100.0 * x as f64 / b.coups[j].max(1) as f64;
                println!(
                    "   {:<10} {:>4.1} coups/partie, {:>3.0} % rejoue, {:>3.0} % fautes",
                    format!("{:?}", duel[j]),
                    b.coups[j] as f64 / n as f64,
                    pour_cent(b.reussis[j]),
                    pour_cent(b.fautes[j])
                );
            }
            println!("   simulation la plus longue {:?}, réflexion la plus longue {:?}", b.image_max, b.reflexion_max);
        }
    });
}
