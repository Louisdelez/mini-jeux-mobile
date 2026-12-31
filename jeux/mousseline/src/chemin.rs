//! Trouver son chemin : A* sur des cases de 8 pixels, puis on tend la corde pour marcher droit.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub const CASE: f32 = 8.0;

/// Peut-on marcher en ligne droite de `a` à `b` ?
pub fn droit(a: (f32, f32), b: (f32, f32), libre: &dyn Fn(f32, f32) -> bool) -> bool {
    let n = ((b.0 - a.0).hypot(b.1 - a.1) / 2.0).ceil().max(1.0);
    (1..=n as i32).all(|i| {
        let k = i as f32 / n;
        libre(a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)
    })
}

/// Point libre le plus proche, à moins de `rayon` pixels.
pub fn proche(p: (f32, f32), rayon: f32, libre: &dyn Fn(f32, f32) -> bool) -> Option<(f32, f32)> {
    if libre(p.0, p.1) {
        return Some(p);
    }
    let mut r = 3.0;
    while r <= rayon {
        let n = (r * 1.2) as i32 + 6;
        // Vers le bas d'abord : on préfère se tenir devant les choses.
        for i in 0..n {
            let demi = (i + 1) / 2;
            let a = std::f32::consts::FRAC_PI_2 + if i % 2 == 0 { demi } else { -demi } as f32 * std::f32::consts::TAU / n as f32;
            let q = (p.0 + a.cos() * r, p.1 + a.sin() * r);
            if libre(q.0, q.1) {
                return Some(q);
            }
        }
        r += 3.0;
    }
    None
}

/// Chemin de `depart` à `but` dans un monde de `taille` pixels. Si le but est hors d'atteinte, va au plus près.
pub fn chercher(depart: (f32, f32), but: (f32, f32), taille: (i32, i32), libre: &dyn Fn(f32, f32) -> bool) -> Vec<(f32, f32)> {
    if droit(depart, but, libre) {
        return vec![but];
    }
    let (w, h) = (taille.0 / CASE as i32, taille.1 / CASE as i32);
    let case = |p: (f32, f32)| (((p.0 / CASE) as i32).clamp(0, w - 1), ((p.1 / CASE) as i32).clamp(0, h - 1));
    let centre = |c: (i32, i32)| (c.0 as f32 * CASE + CASE / 2.0, c.1 as f32 * CASE + CASE / 2.0);
    let rang = |c: (i32, i32)| (c.1 * w + c.0) as usize;
    let (a, b) = (case(depart), case(but));
    let n = (w * h) as usize;
    let mut cout = vec![u32::MAX; n];
    let mut venu = vec![(-1, -1); n];
    let mut file = BinaryHeap::new();
    let reste = |c: (i32, i32)| {
        let (dx, dy) = ((c.0 - b.0).unsigned_abs(), (c.1 - b.1).unsigned_abs());
        10 * dx.max(dy) + 4 * dx.min(dy)
    };
    cout[rang(a)] = 0;
    file.push(Reverse((reste(a), a)));
    let (mut meilleur, mut score) = (a, reste(a));
    while let Some(Reverse((_, c))) = file.pop() {
        if c == b {
            meilleur = c;
            break;
        }
        let ici = cout[rang(c)];
        if reste(c) < score {
            (meilleur, score) = (c, reste(c));
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let v = (c.0 + dx, c.1 + dy);
            if v.0 < 0 || v.1 < 0 || v.0 >= w || v.1 >= h {
                continue;
            }
            let nouveau = ici + if dx != 0 && dy != 0 { 14 } else { 10 };
            if nouveau >= cout[rang(v)] {
                continue;
            }
            let (p, q) = (if c == a { depart } else { centre(c) }, centre(v));
            // Le but lui-même peut tomber au bord d'une case à moitié prise.
            let q = if v == b && !libre(q.0, q.1) { but } else { q };
            if !droit(p, q, libre) {
                continue;
            }
            cout[rang(v)] = nouveau;
            venu[rang(v)] = c;
            file.push(Reverse((nouveau + reste(v), v)));
        }
    }
    let mut points = Vec::new();
    let mut c = meilleur;
    while c != a {
        points.push(centre(c));
        c = venu[rang(c)];
    }
    points.reverse();
    if meilleur == b {
        points.pop();
        points.push(but);
    }
    // On tend la corde : on saute les étapes que l'on peut éviter.
    let mut chemin = Vec::new();
    let mut ici = depart;
    let mut i = 0;
    while i < points.len() {
        let mut j = (i + 12).min(points.len() - 1);
        while j > i && !droit(ici, points[j], libre) {
            j -= 1;
        }
        ici = points[j];
        chemin.push(ici);
        i = j + 1;
    }
    chemin
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ile::{COTE, Ile, MAISONS, PONTON};

    #[test]
    fn contourner_un_mur() {
        let libre = |x: f32, y: f32| (0.0..160.0).contains(&x) && (0.0..160.0).contains(&y) && !((70.0..90.0).contains(&x) && y > 30.0);
        let c = chercher((20.0, 120.0), (140.0, 120.0), (160, 160), &libre);
        assert_eq!(*c.last().unwrap(), (140.0, 120.0));
        let mut p = (20.0, 120.0);
        for q in c {
            assert!(droit(p, q, &libre));
            p = q;
        }
        // Derrière un mur sans porte : on va au plus près, sans planter.
        let ferme = |x: f32, y: f32| (0.0..160.0).contains(&y) && (0.0..70.0).contains(&x);
        chercher((20.0, 120.0), (140.0, 120.0), (160, 160), &ferme);
    }

    #[test]
    fn toute_l_ile_se_visite() {
        let ile = Ile::new();
        let libre = |x: f32, y: f32| ile.libre(x, y);
        let depart = (PONTON.0 as f32, PONTON.1 as f32 - 10.0);
        assert!(libre(depart.0, depart.1), "ponton inaccessible");
        let mut buts: Vec<(f32, f32)> = MAISONS.iter().map(|m| (m.x as f32, m.y as f32 + 8.0)).collect();
        buts.push((440.0, 520.0));
        for b in buts {
            let c = chercher(depart, b, (COTE, COTE), &libre);
            let fin = *c.last().expect("chemin vide");
            assert!((fin.0 - b.0).hypot(fin.1 - b.1) < 3.0, "{b:?} hors d'atteinte ({fin:?})");
        }
        // Presque tous les arbres se laissent secouer.
        let atteints = ile.arbres.iter().filter(|a| {
            let Some(p) = proche((a.x as f32, a.y as f32 + 9.0), 18.0, &libre) else { return false };
            let c = chercher(depart, p, (COTE, COTE), &libre);
            c.last().is_some_and(|f| (f.0 - p.0).hypot(f.1 - p.1) < 9.0)
        });
        assert!(atteints.count() * 10 >= ile.arbres.len() * 9);
    }
}
