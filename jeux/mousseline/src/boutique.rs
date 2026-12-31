//! La roulotte de Ficelle : ce qu'elle sort chaque matin, et ce que demandent les voisins.

use crate::couleurs::Saison;
use crate::maths::{Hasard, hache};
use crate::meubles::{MEUBLES, NB_PAPIERS, NB_PARQUETS};
use crate::objets::{CHAPEAUX, FLEURS, INSECTES, Objet, POISSONS, TENUES};
use crate::partie::Partie;
use crate::temps::Instant;

pub const PRIX_TOIT: u32 = 150;

/// Meubles d'hiver : ils ne sortent du grenier qu'avec la neige.
const HIVER: [u8; 2] = [43, 44];

/// L'étal du jour : le même toute la journée.
pub fn etal(q: &Instant) -> Vec<Objet> {
    let mut h = Hasard::new(hache(q.jour as u64, 21));
    let mut choisir = |jardin: bool, n: usize| -> Vec<u8> {
        let mut v: Vec<u8> = (0..MEUBLES.len() as u8).filter(|m| MEUBLES[*m as usize].jardin == jardin && !HIVER.contains(m)).collect();
        h.melanger(&mut v);
        v.truncate(n);
        v
    };
    let mut l: Vec<Objet> = choisir(false, 5).into_iter().chain(choisir(true, 2)).map(Objet::Meuble).collect();
    if q.saison == Saison::Hiver {
        l.push(Objet::Meuble(HIVER[q.jour.rem_euclid(2) as usize]));
    }
    l.push(Objet::Papier(h.entier(NB_PAPIERS) as u8));
    l.push(Objet::Parquet(h.entier(NB_PARQUETS) as u8));
    l.push(Objet::Tenue(4 + h.entier(TENUES.len() - 4) as u8));
    l.push(Objet::Chapeau(1 + h.entier(CHAPEAUX.len() - 1) as u8));
    let g = h.entier(FLEURS.len());
    l.extend((0..3).map(|k| Objet::Graine(((g + k * 2) % FLEURS.len()) as u8)));
    l
}

/// Quelque chose que l'on peut trouver en ce moment, sans chercher midi à quatorze heures.
pub fn souhait(q: &Instant, h: &mut Hasard) -> Objet {
    match h.entier(5) {
        0 => Objet::Fruit(h.entier(4) as u8),
        1 => Objet::Coquillage(*h.choix(&[0, 1, 5])),
        2 => Objet::Fleur(h.entier(FLEURS.len()) as u8),
        3 => {
            let v: Vec<u8> = (0..POISSONS.len()).filter(|n| POISSONS[*n].2.nombre >= 5.0 && POISSONS[*n].2.sortie(q)).map(|n| n as u8).collect();
            if v.is_empty() { Objet::Fruit(0) } else { Objet::Poisson(*h.choix(&v)) }
        }
        _ => {
            let v: Vec<u8> = (0..INSECTES.len()).filter(|n| INSECTES[*n].1.nombre >= 5.0 && INSECTES[*n].1.sortie(q)).map(|n| n as u8).collect();
            if v.is_empty() { Objet::Fruit(2) } else { Objet::Insecte(*h.choix(&v)) }
        }
    }
}

/// Ce que l'on peut vendre : tout, sauf les graines (elles sont plus jolies en terre).
pub fn a_vendre(p: &Partie) -> Vec<Objet> {
    p.sac.keys().copied().filter(|o| !matches!(o, Objet::Graine(_))).collect()
}

/// Valeur de toutes les trouvailles du sac.
pub fn tresor(p: &Partie) -> u32 {
    p.sac.iter().filter(|(o, _)| o.trouvaille()).map(|(o, n)| o.vente() * *n as u32).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::couleurs::SAISONS;

    #[test]
    fn etal_du_jour() {
        let mut vus = std::collections::HashSet::new();
        for jour in 0..200 {
            let q = Instant { jour, heure: 12.0, saison: SAISONS[jour as usize / 3 % 4], date: (1, 1) };
            let l = etal(&q);
            assert_eq!(l, etal(&q));
            assert!(l.iter().enumerate().all(|(i, o)| !l[..i].contains(o)), "doublon : {l:?}");
            assert!(l.iter().any(|o| o.prix() <= 100), "rien à moins de cent boutons");
            vus.extend(l);
        }
        // Tout finit par passer sur l'étal.
        assert!((0..MEUBLES.len() as u8).all(|m| vus.contains(&Objet::Meuble(m))));
        for h in [43, 44] {
            assert!(MEUBLES[h].nom.contains("fête") || MEUBLES[h].nom.contains("neige"), "{}", MEUBLES[h].nom);
        }
    }

    #[test]
    fn souhaits_raisonnables() {
        let mut h = Hasard::new(3);
        for n in 0..400 {
            let q = Instant { jour: 3, heure: (n % 24) as f32, saison: SAISONS[n / 24 % 4], date: (1, 1) };
            let o = souhait(&q, &mut h);
            assert!(o.trouvaille() && o.vente() <= 60, "{}", o.nom());
        }
    }
}
