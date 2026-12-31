//! Planches de dessins, pour regarder sans navigateur :
//! `cargo run -p pompon --example apercu -- <planche> <fichier.png>`
mod commun;

use pompon::decor::*;
use pompon::objets::*;
use pompon::pompon::*;
use pompon::maths::Hasard;
use pompon::minijeux::MiniJeu;
use pompon::monde::*;
use pompon::partie::*;
use pompon::rendu::Cadre;
use pompon::scene::Scene;
use pompon::temps::{Instant, Saison};
use pompon::toile::Image;

fn planche(images: &[Image], colonnes: i32, w: i32, h: i32) -> Image {
    let lignes = (images.len() as i32 + colonnes - 1) / colonnes;
    let mut p = Image::new(colonnes * w, lignes * h);
    for (n, i) in images.iter().enumerate() {
        let n = n as i32;
        p.coller(i, n % colonnes * w + (w - i.w) / 2, n / colonnes * h + (h - i.h) / 2);
    }
    p
}

/// Une vraie partie, à une heure et dans un lieu donnés.
fn vue(w: i32, h: i32, heure: f32, saison: Saison, l: Lieu, stade: Stade, forme: Forme, teinte: u8, regler: impl FnOnce(&mut Monde)) -> Image {
    let date = match saison { Saison::Hiver => (31, 12), Saison::Ete => (5, 7), Saison::Printemps => (5, 4), _ => (5, 10) };
    let q = Instant { jour: 20_818, heure, saison, date };
    let mut p = Partie::new(5, 0.0);
    *p.moi_mut() = Pompon { nom: "Mochi".into(), stade, forme, teinte, besoins: [0.8; 5], ..Pompon::oeuf(teinte, &mut Hasard::new(3)) };
    let mut m = Monde::new(p, q, 0.0, 5);
    m.cotes = Cotes::new(w, h, h - 45);
    m.lieu = l;
    let mut c = Cadre::default();
    c.tailler(w, h);
    let mut s = Scene::new();
    for _ in 0..90 {
        m.avancer(1.0 / 30.0);
    }
    regler(&mut m);
    for _ in 0..12 {
        m.avancer(1.0 / 30.0);
        s.peindre(&m, &mut c, 1.0);
    }
    c.image()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (quoi, ou) = (a.get(1).map_or("pompons", |s| s), a.get(2).map_or("apercu.png", |s| s));
    let (image, zoom) = match quoi {
        "pompons" => {
            let mut v = Vec::new();
            for f in FORMES {
                for (n, pose) in [
                    Pose::DEBOUT,
                    Pose { yeux: Yeux::Joie, bouche: Bouche::Ouverte, bras: Bras::Hourra, oreilles: 1.0, etire: 0.12, ..Pose::DEBOUT },
                    Pose { yeux: Yeux::Clos, bouche: Bouche::Petite, oreilles: -1.0, etire: -0.18, ..Pose::DEBOUT },
                ].into_iter().enumerate() {
                    let _ = n;
                    v.push(dessiner(&Allure { stade: Stade::Grand, forme: f, teinte: (FORMES.iter().position(|x| *x == f).unwrap() % 7) as u8, chapeau: 0 }, &pose));
                }
            }
            (planche(&v, 6, 104, 104), 3)
        }
        "petits" => {
            let mut v = Vec::new();
            for t in 0..7 {
                v.push(oeuf(t, 0, 0.0, 0.0));
                for (stade, pose) in [(Stade::Bebe, Pose::DEBOUT), (Stade::Petit, Pose::DEBOUT), (Stade::Petit, Pose { yeux: Yeux::Coeurs, bouche: Bouche::Ouverte, regard: (1.0, -0.5), ..Pose::DEBOUT }), (Stade::Grand, Pose::DEBOUT)] {
                    v.push(dessiner(&Allure { stade, forme: FORMES[t as usize], teinte: t, chapeau: 0 }, &pose));
                }
            }
            (planche(&v, 10, 80, 100), 2)
        }
        "chapeaux" => {
            let v: Vec<Image> = (0..CHAPEAUX.len() as u8).map(|c| dessiner(&Allure { stade: if c % 3 == 2 { Stade::Petit } else { Stade::Grand }, forme: FORMES[c as usize % 8], teinte: c % 7, chapeau: c }, &Pose::DEBOUT)).collect();
            (planche(&v, 7, 104, 112), 2)
        }
        "objets" => {
            let mut v: Vec<Image> = (0..PLATS.len() as u8).map(gouter).collect();
            for g in 0..GRAINES.len() as u8 {
                for k in [0.0, 0.3, 0.7, 1.0] {
                    v.push(pot(Some((g, k)), k > 0.5, 0.0));
                }
            }
            for n in ["salon", "cuisine", "bain", "chambre", "jardin"] {
                v.push(bouton(n, 1.0));
                v.push(bouton(n, 0.4));
            }
            for n in ["Etoile", "PetiteEtoile", "Coeur", "CoeurVide", "Menu", "Croix", "Gauche", "Droite", "Coche", "Sac", "Cintre", "Pot", "Album", "Rouage", "Manette", "Livre", "Souffle", "Arrosoir", "Maison"] {
                v.push(nommee(n).unwrap());
            }
            v.extend((0..3).map(grande));
            (planche(&v, 14, 50, 66), 2)
        }
        "fonds" => {
            let q = Cotes::new(196, 426, 381);
            let v: Vec<Image> = LIEUX.iter().map(|l| {
                let f = dresser(*l, &q, &Decoration::DEPART, &Etat { saison: Saison::Ete, lampe: true, courrier: true, oeuf: Some(1), portrait: Some(Allure { stade: Stade::Petit, forme: Forme::Ours, teinte: 0, chapeau: 0 }) });
                let mut i = Image::new(q.w, q.h);
                i.rect(0, 0, q.w, q.h, 0xB4E0F4);
                i.coller(&f.image, 0, 0);
                i
            }).collect();
            (planche(&v, 5, 200, 430), 2)
        }
        "scenes" => {
            let (w, h) = (196, 426);
            let v = vec![
                vue(w, h, 13.0, Saison::Ete, Lieu::Salon, Stade::Oeuf, Forme::Ours, 0, |m| m.partie.moi_mut().chaleur = 0.5),
                vue(w, h, 13.0, Saison::Printemps, Lieu::Salon, Stade::Grand, Forme::Lapin, 5, |m| m.envie = Some((Besoin::Ventre, 4.0))),
                vue(w, h, 9.0, Saison::Ete, Lieu::Cuisine, Stade::Petit, Forme::Ours, 1, |m| { m.partie.garde_manger = [3; 14]; m.servir(11); m.avancer(0.4); m.avancer(0.01); }),
                vue(w, h, 15.0, Saison::Ete, Lieu::Bain, Stade::Grand, Forme::Renard, 0, |m| { let mut h = Hasard::new(2); for _ in 0..22 { let a = h.entre(0.0, 6.28); m.mousse.push(Mousse { u: a.cos() * 0.86, v: a.sin() * 0.8, r: h.entre(4.0, 7.0) }); } }),
                vue(w, h, 23.0, Saison::Hiver, Lieu::Chambre, Stade::Grand, Forme::Mouton, 2, |m| { m.coucher(); for _ in 0..90 { m.avancer(0.04); } }),
                vue(w, h, 11.0, Saison::Printemps, Lieu::Jardin, Stade::Grand, Forme::Chat, 3, |m| {
                    for (f, t) in [(Forme::Ours, 1), (Forme::Dragon, 4)] { let mut h = Hasard::new(3); m.partie.pompons.push(Pompon { stade: Stade::Grand, forme: f, teinte: t, nom: "A".into(), ..Pompon::oeuf(t, &mut h) }); }
                    m.inviter();
                    m.partie.pots = [Pot { graine: Some(1), pousse: 1.0, humide: 0.0 }, Pot { graine: Some(2), pousse: 0.7, humide: 9.0 }, Pot::default()];
                    m.arrose = Some((1, 0.4));
                }),
            ];
            (planche(&v, 6, 200, 430), 2)
        }
        "scenes2" => {
            let (w, h) = (196, 426);
            let v = vec![
                vue(w, h, 20.0, Saison::Automne, Lieu::Salon, Stade::Bebe, Forme::Lapin, 4, |_| {}),
                vue(w, h, 13.0, Saison::Ete, Lieu::Chambre, Stade::Petit, Forme::Ours, 3, |_| {}),
                vue(w, h, 22.0, Saison::Hiver, Lieu::Jardin, Stade::Grand, Forme::Axolotl, 5, |m| m.partie.oeuf = Some(6)),
                vue(w, h, 13.0, Saison::Ete, Lieu::Salon, Stade::Grand, Forme::Grenouille, 1, |m| { m.jeu = Some(MiniJeu::new(0, 3)); for _ in 0..500 { m.avancer(0.03); m.bouger((m.t * 2.0).sin() * 60.0, 0.0); } }),
                vue(w, h, 13.0, Saison::Ete, Lieu::Salon, Stade::Grand, Forme::Chat, 6, |m| { m.jeu = Some(MiniJeu::new(1, 3)); for _ in 0..34 { m.avancer(0.03); } }),
                vue(w, h, 13.0, Saison::Ete, Lieu::Salon, Stade::Grand, Forme::Dragon, 2, |m| { m.jeu = Some(MiniJeu::new(2, 3)); for _ in 0..24 { m.avancer(0.03); } }),
            ];
            (planche(&v, 6, 200, 430), 2)
        }
        "accueil" => {
            let vue = |w: i32, h: i32, stade: Stade| {
                let mut p = Partie::new(5, 0.0);
                p.moi_mut().stade = stade;
                let mut m = Monde::new(p, Instant { jour: 20_818, heure: 14.0, saison: Saison::Ete, date: (1, 7) }, 0.0, 5);
                m.t = 4.2;
                let mut c = Cadre::default();
                c.tailler(w, h);
                pompon::accueil::Accueil::default().peindre(&m, &mut c, h - 52);
                c.finir([1.0; 3], 0.0);
                c.image()
            };
            (planche(&[vue(196, 426, Stade::Oeuf), vue(196, 426, Stade::Petit), vue(520, 330, Stade::Grand)], 3, 524, 430), 2)
        }
        "large" => {
            let (w, h) = (520, 330);
            let v: Vec<Image> = LIEUX.iter().map(|l| vue(w, h, 17.0, Saison::Automne, *l, Stade::Grand, Forme::Renard, 3, |_| {})).collect();
            (planche(&v, 2, 524, 334), 1)
        }
        _ => panic!("planche inconnue"),
    };
    commun::png(ou, &image, zoom, 0xF6E9DE);
}
