//! Planches de dessins, pour les regarder sans navigateur :
//! `cargo run -p mousseline --release --example apercu -- persos sortie.png`
mod commun;
use mousseline::couleurs::*;
use mousseline::maisons::*;
use mousseline::meubles::*;
use mousseline::nature::*;
use mousseline::persos::*;
use mousseline::persos::Pose;
use mousseline::ile::*;
use mousseline::rendu::*;
use mousseline::temps::*;
use mousseline::toile::Image;

fn grille(images: &[Image], colonnes: usize) -> Image {
    let (w, h) = (images.iter().map(|i| i.w).max().unwrap() + 2, images.iter().map(|i| i.h).max().unwrap() + 2);
    let mut g = Image::new(w * colonnes as i32, h * images.len().div_ceil(colonnes) as i32);
    for (n, i) in images.iter().enumerate() {
        g.coller(i, (n % colonnes) as i32 * w + (w - i.w) / 2, (n / colonnes) as i32 * h + h - i.h - 1);
    }
    g
}

fn persos() -> Image {
    let t = |coupe, couleur, seconde, chapeau| Tenue { coupe, couleur, seconde, chapeau };
    let b = |oreilles, queue, poil, clair, detail, bec| Corps::Bete(Bete { oreilles, queue, poil, clair, detail, joues: 0xF9A9A6, bec });
    let h = |peau, coiffure, cheveux| Corps::Humain(Humain { peau, coiffure, cheveux });
    let gens = [
        (b(Oreilles::Lapin, Queue::Pompon, 0xF6DCC2, 0xFFF9F0, 0xF9B4B8, false), t(Coupe::Tablier, 0xF4A9B8, 0xFFF9F0, Chapeau::Aucun)),
        (b(Oreilles::Ours, Queue::Pompon, 0xB98A6A, 0xE8CBA8, 0xE8CBA8, false), t(Coupe::Echarpe, 0x9CC7A0, 0xE88F7A, Chapeau::Aucun)),
        (b(Oreilles::Grenouille, Queue::Aucune, 0x9FD68E, 0xE4F4C4, 0xFFFFFF, false), t(Coupe::Raye, 0xFFF9F0, 0x7FA8D8, Chapeau::Beret)),
        (b(Oreilles::Chat, Queue::Fine, 0x6E6480, 0xBFB2C8, 0xF4A9B8, false), t(Coupe::Pull, 0xF6CB66, 0xFFFFFF, Chapeau::Aucun)),
        (b(Oreilles::Renard, Queue::Touffue, 0xF0A060, 0xFFF6E8, 0xFFF6E8, false), t(Coupe::Salopette, 0x7FB6C9, 0xFFFFFF, Chapeau::Aucun)),
        (b(Oreilles::Aigrettes, Queue::Aucune, 0xA88BB8, 0xF3E6F2, 0xF6BE57, true), t(Coupe::Carreaux, 0x6F86B8, 0xF6DE9A, Chapeau::Aucun)),
        (b(Oreilles::Loutre, Queue::Epaisse, 0x9C7B6B, 0xEBD9C6, 0xC9A28D, false), t(Coupe::Cire, 0xFFD96B, 0xFFFDF6, Chapeau::Aucun)),
        (b(Oreilles::Souris, Queue::Fine, 0xC9C2D6, 0xF6F1F6, 0xF9B4C4, false), t(Coupe::Robe, 0xB79BE0, 0xFFF9F0, Chapeau::Noeud)),
        (h(0, 0, 0), t(Coupe::Pull, 0xF08C94, 0xFFFFFF, Chapeau::Aucun)),
        (h(1, 1, 3), t(Coupe::Robe, 0xA9DCC4, 0xFFFFFF, Chapeau::Aucun)),
        (h(2, 2, 1), t(Coupe::Raye, 0xFFF9F0, 0xE88F9A, Chapeau::Aucun)),
        (h(3, 3, 2), t(Coupe::Salopette, 0xF6B26B, 0xFFFFFF, Chapeau::Aucun)),
        (h(4, 4, 1), t(Coupe::Coeur, 0xB9A7F0, 0xFFFFFF, Chapeau::Aucun)),
        (h(5, 5, 6), t(Coupe::Cire, 0xFFD96B, 0xFFFFFF, Chapeau::Aucun)),
        (h(1, 6, 8), t(Coupe::Carreaux, 0xE88F7A, 0xFFE6B0, Chapeau::Aucun)),
        (h(4, 7, 0), t(Coupe::Echarpe, 0x8FB8E8, 0xFFE08A, Chapeau::Aucun)),
        (h(0, 1, 5), t(Coupe::Pull, 0x9FD0A8, 0xFFFFFF, Chapeau::Paille)),
        (h(1, 2, 0), t(Coupe::Raye, 0xFFF9F0, 0x7FA8D8, Chapeau::Beret)),
        (h(2, 0, 1), t(Coupe::Echarpe, 0xF08C94, 0xFFF3DE, Chapeau::Bonnet)),
        (h(3, 1, 4), t(Coupe::Robe, 0xFFC4D2, 0xFFFFFF, Chapeau::Fleurs)),
        (h(1, 3, 7), t(Coupe::Pull, 0xFFF3DE, 0xFFFFFF, Chapeau::Champignon)),
        (h(0, 2, 2), t(Coupe::Cire, 0xA6D98F, 0xFFFFFF, Chapeau::Grenouille)),
        (h(4, 5, 0), t(Coupe::Coeur, 0xFFF9F0, 0xEF7D7D, Chapeau::Pomme)),
        (h(5, 7, 1), t(Coupe::Salopette, 0x9FC4E8, 0xFFFFFF, Chapeau::Etoile)),
    ];
    let p = Pose::DEBOUT;
    let poses = [
        p,
        Pose { vue: Vue::Cote, ..p },
        Pose { vue: Vue::Cote, pas: 0, ..p },
        Pose { vue: Vue::Dos, ..p },
        Pose { pas: 0, yeux: Yeux::Joie, bras: Bras::Coucou, ..p },
        Pose { assis: true, yeux: Yeux::Clos, ..p },
    ];
    let v: Vec<Image> = gens.iter().flat_map(|(c, t)| poses.iter().map(|q| dessiner(c, t, *q))).collect();
    grille(&v, 24)
}

fn nature() -> Image {
    let mut v = Vec::new();
    for s in SAISONS {
        for (n, e) in ESSENCES.into_iter().enumerate() {
            v.push(arbre(e, s, 3, n as u32));
        }
        v.push(buisson(s, 0));
        v.push(buisson(s, 1));
        v.push(rocher(s, 0));
        v.push(rocher(s, 1));
        v.push(herbes(s));
        v.push(souche());
    }
    for age in 0..3 {
        v.extend((0..NB_FLEURS).map(|f| fleur(f, age)));
    }
    v.extend((0..NB_COQUILLAGES).map(coquillage));
    v.push(nenuphar(true));
    v.push(nenuphar(false));
    grille(&v, 12)
}

fn maisons() -> Image {
    use Maison::*;
    let mut v = Vec::new();
    for s in [Saison::Ete, Saison::Hiver] {
        v.extend([Chaumiere, Champignon, Souche, Theiere, Citrouille, Gland, Yourte, Coquillage, Roulotte].map(|m| batir(m, s, 0).image));
        v.push(phare(s).image);
    }
    grille(&v, 5)
}

/// Toute l'île d'un coup, objets compris, sans le jeu.
fn ile(s: Saison, heure: f32, zone: Option<(i32, i32, i32, i32)>) -> Image {
    let ile = Ile::new();
    let (cx, cy, w, h) = zone.unwrap_or((0, 0, COTE, COTE));
    let mut c = Cadre::new();
    c.tailler(w, h);
    (c.cx, c.cy) = (cx, cy);
    c.sol(&ile, &Palette::new(s), 3.0);
    let mut v: Vec<(i32, Image, i32, i32)> = Vec::new();
    for a in &ile.arbres {
        c.ombre(a.x, a.y, 15.0, 5.0);
        v.push((a.y, arbre(a.essence, s, 3, a.variante), a.x - ARBRE_PIED.0, a.y - ARBRE_PIED.1));
    }
    for d in &ile.decors {
        let (i, h) = match d.quoi {
            Element::Buisson => (buisson(s, d.variante), 24),
            Element::Rocher => (rocher(s, d.variante), 22),
            Element::Souche => (souche(), 18),
            Element::Herbes => (herbes(s), 12),
            Element::Nenuphar(f) => (nenuphar(f), 10),
        };
        let l = i.w / 2;
        v.push((d.y, i, d.x - l, d.y - h));
    }
    for f in &ile.fleurs {
        v.push((f.1, fleur(f.2 as usize, 2), f.0 - 8, f.1 - 18));
    }
    for m in MAISONS {
        let b = if m.maison == Maison::Phare { phare(s) } else { batir(m.maison, s, 0) };
        c.ombre(m.x, m.y - 4, b.image.w as f32 * 0.52, 9.0);
        v.push((m.y, b.image, m.x - b.pied.0, m.y - b.pied.1));
    }
    v.sort_by_key(|o| o.0);
    for (_, i, x, y) in &v {
        c.poser(i, *x, *y);
    }
    let q = Instant { jour: 20_000, heure, saison: s, date: (1, 1) };
    for m in MAISONS {
        c.lampe(m.x, m.y - 16, 62.0, q.nuit());
    }
    c.lampe(FEU.0, FEU.1, 90.0, q.nuit());
    c.finir(q.lumiere(Meteo::Soleil), q.nuit());
    c.image()
}

fn meubles() -> Image {
    let mut v: Vec<Image> = (0..MEUBLES.len()).map(|n| meuble(n, MEUBLES[n].prix % 40 != 0 || n > 4).0).collect();
    for n in 0..NB_PAPIERS {
        let mut i = Image::new(48, 48);
        for y in 0..48 {
            for x in 0..48 {
                i.point(x, y, if y < 24 { papier(n, x, y) } else { parquet(n, x, y) });
            }
        }
        v.push(i);
    }
    grille(&v, 11)
}

fn icones() -> Image {
    use mousseline::icones::*;
    let mut v: Vec<Image> = (0..NB_POISSONS).map(poisson).collect();
    v.extend((0..NB_INSECTES).map(insecte));
    v.extend((0..6).map(fruit));
    v.extend((0..6).map(mousseline::icones::fleur));
    v.extend((0..6).map(mousseline::icones::coquillage));
    v.extend((0..6).map(graines));
    v.extend((0..4).map(|n| rouleau(move |x, y| papier(n, x, y), false)));
    v.extend((0..4).map(|n| rouleau(move |x, y| parquet(n, x, y), true)));
    v.extend((0..16).map(|n| vignette(&meuble(n * 2, true).0)));
    v.extend(["Sac", "Carnet", "Rouage", "Bouton", "PetitBouton", "Coeur", "CoeurVide", "Croix", "Droite", "Coche", "Tourner", "Ranger", "Lettre", "Decorer"].map(|n| nommee(n).unwrap()));
    v.extend([Humeur::Coeur, Humeur::Note, Humeur::Surprise, Humeur::Points, Humeur::Dodo, Humeur::Soleil, Humeur::Fleur, Humeur::Idee].map(bulle));
    v.extend([0, 1, 2, 10, 13].map(|n| vol(n, true)));
    v.push(vol(0, false));
    v.push(pastille());
    grille(&v, 16)
}

/// Le vrai jeu, à la taille d'un téléphone.
fn scenes() -> Image {
    use mousseline::monde::{Etat, Intention, Lieu, Monde};
    use mousseline::objets::Objet;
    use mousseline::partie::Partie;
    use mousseline::scene::Scene;
    let voir = |heure: f32, saison: Saison, date: (u32, u32), meteo: Meteo, p: (f32, f32), chez: Option<usize>, faire: &dyn Fn(&mut Monde)| {
        let ile = Ile::new();
        let mut partie = Partie::new(&ile);
        partie.corps = Humain { peau: 1, coiffure: 2, cheveux: 5 };
        partie.jour = 20_600;
        let mut m = Monde::new(ile, partie, Instant { jour: 20_630, heure, saison, date }, 1.78e9, 9);
        m.meteo = meteo;
        (m.joueur.x, m.joueur.y) = p;
        if let Some(n) = chez {
            m.entrer(n);
        }
        for _ in 0..318 {
            m.avancer(1.0 / 30.0);
        }
        faire(&mut m);
        let mut c = Cadre::new();
        c.tailler(187, 300);
        let mut s = Scene::new(saison, 0);
        s.viser(&m, &mut c, 1.0);
        s.peindre(&m, &mut c, None);
        let _ = (Lieu::Dehors, Intention::Sortir, Etat::Libre);
        c.image()
    };
    let passer = |m: &mut Monde, s: f32| (0..(s * 30.0) as i32).for_each(|_| m.avancer(1.0 / 30.0));
    let v = vec![
        voir(14.0, Saison::Ete, (3, 7), Meteo::Soleil, (300.0, 500.0), None, &|_| ()),
        voir(20.5, Saison::Hiver, (31, 12), Meteo::Neige, (440.0, 540.0), None, &|_| ()),
        voir(16.0, Saison::Printemps, (3, 4), Meteo::Pluie, (510.0, 480.0), None, &|_| ()),
        voir(10.0, Saison::Automne, (3, 10), Meteo::Soleil, (230.0, 640.0), None, &|m| {
            m.toucher(196.0, 590.0);
            passer(m, 4.0);
        }),
        voir(15.0, Saison::Ete, (3, 7), Meteo::Soleil, (300.0, 500.0), Some(0), &|_| ()),
        voir(21.0, Saison::Hiver, (3, 1), Meteo::Soleil, (300.0, 500.0), Some(1), &|_| ()),
        voir(23.5, Saison::Ete, (3, 7), Meteo::Soleil, (300.0, 500.0), Some(2), &|_| ()),
        voir(12.0, Saison::Ete, (3, 7), Meteo::Soleil, (480.0, 860.0), None, &|m| {
            m.partie.ajouter(Objet::Fruit(0), 1);
            m.croquer(Objet::Fruit(0));
            passer(m, 0.5);
        }),
    ];
    if std::env::args().nth(3).as_deref() == Some("4") {
        return grille(&v[1..3], 2);
    }
    grille(&v, 4)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let planche = match a[1].as_str() {
        "persos" => persos(),
        "icones" => icones(),
        "meubles" => meubles(),
        "ile" => ile(Saison::Ete, 13.0, None),
        "ile_hiver" => ile(Saison::Hiver, 13.0, None),
        "ecrans" => {
            let z = [(340, 330, 190, 400), (560, 300, 190, 400), (100, 420, 190, 400), (400, 560, 190, 400)];
            let v: Vec<Image> = z.iter().zip([(Saison::Ete, 13.0), (Saison::Automne, 18.7), (Saison::Printemps, 9.0), (Saison::Hiver, 21.0)]).map(|(z, (s, h))| ile(s, h, Some(*z))).collect();
    grille(&v, 4)
        }
        "maisons" => maisons(),
        "scenes" => scenes(),
        "logo" => logo(),
        "nature" => nature(),
        autre => panic!("planche inconnue : {autre}"),
    };
    let zoom = a.get(3).and_then(|z| z.parse().ok()).unwrap_or(2);
    commun::png(&a[2], &planche, zoom, 0xBFE3B0);
}

fn logo() -> Image {
    let l = mousseline::logo::logo();
    let mut i = Image::new(l.w + 16, l.h + 16);
    i.teindre(|_, _, _| 0xFF8FCB8A);
    i.coller(&l, 8, 8);
    i
}
