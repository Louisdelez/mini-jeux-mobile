//! Peint le monde : range les objets du fond vers l'avant, puis le temps qu'il fait et les lumières.

use std::collections::HashMap;

use crate::couleurs::Saison;
use crate::icones::{self, Humeur, bulle, nommee, pastille, vol};
use crate::ile::{BOITE, COTE, Decor, Element, FEU, MAISONS, PHARE, PONTON, ROULOTTE};
use crate::maisons::{Batiment, batir, phare};
use crate::maths::{grain, rampe, suivre, trame};
use crate::meubles::{Genre, MEUBLES, Usage, meuble, papier, parquet};
use crate::monde::{Butin, Etat, Grain, Lieu, Monde, Peche, Phase};
use crate::nature::{ARBRE_PIED, Essence, arbre, buisson, coquillage, fleur, herbes, nenuphar, rocher, souche};
use crate::objets::Objet;
use crate::paroles::{FICELLE_BETE, FICELLE_TENUE, VOISINS};
use crate::partie::Place;
use crate::persos::{Bras, Corps, LARGE, PIEDS, Pose, Vue, Yeux, dessiner};
use crate::pieces::{CASE, MUR, porte};
use crate::rendu::{Cadre, Palette};
use crate::temps::Meteo;
use crate::toile::{Couleur, ENCRE, Image, lueur, mele};

/// Où se tient Ficelle, à côté de sa roulotte.
pub const FICELLE_ICI: (i32, i32) = (MAISONS[ROULOTTE].x + 35, MAISONS[ROULOTTE].y + 5);

/// Qui est dessiné : le joueur, un voisin, ou Ficelle.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Qui {
    Joueur,
    Voisin(usize),
    Ficelle,
}

/// Le meuble que l'on place, en train de décorer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Choix {
    pub rang: usize,
    /// Case où le doigt le tient, et si elle lui va.
    pub case: (i32, i32),
    pub ok: bool,
}

pub struct Scene {
    saison: Saison,
    palette: Palette,
    toit: u8,
    batiments: Vec<Batiment>,
    arbres: HashMap<(Essence, u8, u32), Image>,
    decors: HashMap<(Element, u32), Image>,
    fleurs: HashMap<(u8, u8), Image>,
    gens: HashMap<(Qui, Pose), Image>,
    meubles: HashMap<(u8, bool), (Image, (i32, i32))>,
    icones: HashMap<Objet, Image>,
    bulles: HashMap<Humeur, Image>,
    coquilles: Vec<Image>,
    betes: Vec<Image>,
    bouton: Image,
    boite: [Image; 2],
    bouteille: Image,
    barque: Image,
    /// Habits du joueur dans `gens`.
    habits: (crate::persos::Humain, u8, u8),
    /// Décalage de la vue (dialogue ouvert, décoration).
    pub decal: (f32, f32),
    pub vise: (f32, f32),
}

/// Ce qui se dresse sur le sol, à trier du fond vers l'avant.
enum Chose {
    Arbre(usize),
    Decor(usize),
    Plante(usize),
    Maison(usize),
    Voisin(usize),
    Ficelle,
    Joueur,
    Meuble(usize),
    Feu,
    Boite,
    Butin(usize),
    Laisse(i32, i32, u8),
    Bouteille(i32, i32),
    Bestiole(usize),
}

/// L'image brille d'elle-même, de jour comme de nuit.
fn luire(i: &Image) -> Image {
    let mut i = i.clone();
    i.teindre(|c, _, _| if c == 0 { 0 } else { lueur(c) });
    i
}

fn boite(lettre: bool) -> Image {
    let mut i = Image::new(17, 26);
    i.rect(7, 13, 3, 12, 0xD9AC80);
    i.rect(9, 13, 1, 12, 0xB4836A);
    i.galet(1, 4, 14, 10, 0xF7A9C2);
    i.rect(2, 4, 12, 2, 0xFFC9DA);
    i.rect(2, 12, 12, 1, 0xDE82A4);
    i.rect(4, 7, 5, 4, 0xFFFDF6);
    i.point(6, 9, 0xF08CA4);
    if lettre {
        i.rect(13, 0, 1, 8, 0xE8B45A);
        i.rect(10, 0, 3, 3, 0xFFE08A);
    }
    i.contour_doux();
    i
}

fn bouteille() -> Image {
    Image::depuis("...oo...\n...oo...\n..lLLl..\n..lwwL..\n.lwccwL.\n.lwccwL.\n.lwccwL.\n.lwwwwL.\n..LLLL..", |c| match c {
        'o' => 0xC48F4E,
        'l' => 0xC9F0EC,
        'L' => 0x7FB9C9,
        'w' => 0xE6FBF6,
        _ => 0xF0D9A8,
    })
}

fn barque() -> Image {
    let mut i = Image::new(26, 40);
    i.forme(13.0, 20.0, 9.5, 17.0, 2.6, |u, v, _, _| Some(if u.abs().max(v.abs()) > 0.78 || u.hypot(v) > 0.9 { 0xF7A9C2 } else if u < -0.3 { 0xDDB285 } else { 0xF0CFA2 }));
    for y in [11, 20, 28] {
        i.rect(5, y, 16, 3, 0xBE8E6C);
        i.rect(5, y, 16, 1, 0xDDB285);
    }
    i.contour_doux();
    i
}

/// Les petites bêtes, à leur taille dans l'herbe.
fn petite(n: usize) -> Image {
    let art = match n {
        3 => ".kk..\nkrrr.\nrrkrr\nrkrkr\n.rrr.",
        4 => ".ww.w..\n..www..\nkjkjk..\njkjkjkk\nkjkjkk.\n.kjkj..",
        5 => "ww...ww\n.www.w.\nllllllL\n.www.w.\nww...ww",
        6 => "...oo..\n..obbo.\nc.obob.\ncoobbo.\nccccccc",
        7 => ".jJj.\njjJjj\njjJjj\njwJjj\n.jJj.\n.k.k.",
        8 => "k....\n.v..v\nvvvvV\n.vvVv\nV..V.",
        9 => ".k.\nkkk\njjj\njjj",
        11 => "...cc..\n..cbbc.\nr.cbcb.\nrrcbbc.\n.rrrrr.\n.r.r.r.",
        12 => "......\nk.VV..\nvvv.vV\nvv..vv",
        _ => return vol(n, true),
    };
    let mut i = Image::depuis(art, |c| match c {
        'k' => 0x5A4655,
        'r' => 0xF07F7F,
        'w' => 0xF4FBFF,
        'j' => 0xFFE08A,
        'J' => 0xD9A548,
        'l' => 0x7FC6D8,
        'L' => 0x4F93B0,
        'o' => 0xB4836A,
        'b' => 0xE8C49A,
        'c' => 0xE9D2C0,
        'v' => 0xA8DB82,
        _ => 0x6BA97E,
    });
    if n == 9 {
        i.teindre(|c, _, y| if c == 0 { 0 } else if y >= 2 { lueur(0xFFF3A0) } else { c });
    }
    i
}

impl Scene {
    pub fn new(saison: Saison, toit: u8) -> Scene {
        let mut s = Scene {
            saison,
            palette: Palette::new(saison),
            toit: 255,
            batiments: Vec::new(),
            arbres: HashMap::new(),
            decors: HashMap::new(),
            fleurs: HashMap::new(),
            gens: HashMap::new(),
            meubles: HashMap::new(),
            icones: HashMap::new(),
            bulles: HashMap::new(),
            coquilles: (0..6).map(coquillage).collect(),
            betes: (0..icones::NB_INSECTES).map(petite).collect(),
            bouton: nommee("PetitBouton").unwrap_or_default(),
            boite: [boite(false), boite(true)],
            bouteille: bouteille(),
            barque: barque(),
            habits: (crate::persos::Humain { peau: 255, coiffure: 0, cheveux: 0 }, 0, 0),
            decal: (0.0, 0.0),
            vise: (0.0, 0.0),
        };
        s.changer(saison, toit);
        s
    }

    /// Suit la saison et la couleur du toit ; redessine ce qui en dépend.
    pub fn changer(&mut self, saison: Saison, toit: u8) {
        if saison != self.saison {
            self.arbres.clear();
            self.decors.clear();
            self.palette = Palette::new(saison);
        } else if toit == self.toit {
            return;
        }
        (self.saison, self.toit) = (saison, toit);
        self.batiments = MAISONS.iter().enumerate().map(|(n, m)| if n == PHARE { phare(saison) } else { batir(m.maison, saison, toit) }).collect();
    }

    fn perso(&mut self, m: &Monde, qui: Qui, pose: Pose) -> &Image {
        self.gens.entry((qui, pose)).or_insert_with(|| match qui {
            Qui::Joueur => dessiner(&Corps::Humain(m.partie.corps), &m.partie.habits(), pose),
            Qui::Voisin(v) => dessiner(&Corps::Bete(VOISINS[v].bete), &VOISINS[v].tenue, pose),
            Qui::Ficelle => dessiner(&Corps::Bete(FICELLE_BETE), &FICELLE_TENUE, pose),
        })
    }

    fn icone(&mut self, o: Objet) -> &Image {
        self.icones.entry(o).or_insert_with(|| luire(&o.icone()))
    }

    // ---------- Vue ----------

    /// Règle la vue sur le joueur. `decal` : place prise par les panneaux, en pixels d'art.
    pub fn viser(&mut self, m: &Monde, c: &mut Cadre, dt: f32) {
        self.decal.0 = suivre(self.decal.0, self.vise.0, 6.0, dt);
        self.decal.1 = suivre(self.decal.1, self.vise.1, 6.0, dt);
        let j = (m.joueur.x.round() as i32, m.joueur.y.round() as i32 - 14);
        let d = (self.decal.0.round() as i32, self.decal.1.round() as i32);
        let borne = |v: i32, taille: i32, vue: i32, marge: i32, d: i32| {
            if taille + 2 * marge <= vue { (taille - vue) / 2 + d } else { (v - vue / 2).clamp(-marge, taille + marge - vue) + d }
        };
        if let Some(p) = &m.piece {
            let (l, h) = (p.l * CASE, p.h * CASE);
            c.cx = borne(j.0, l, c.w, 14, d.0);
            // La pièce commence au-dessus du sol, avec le mur du fond.
            c.cy = borne(j.1 + MUR, h + MUR + 12, c.h, 30, d.1) - MUR;
        } else {
            c.cx = borne(j.0, COTE, c.w, 24, d.0);
            c.cy = borne(j.1, COTE, c.h, 24, d.1);
        }
    }

    // ---------- Peindre ----------

    pub fn peindre(&mut self, m: &Monde, c: &mut Cadre, choix: Option<Choix>) {
        let habits = (m.partie.corps, m.partie.tenue, m.partie.chapeau);
        if habits != self.habits {
            self.gens.retain(|k, _| k.0 != Qui::Joueur);
            self.habits = habits;
        }
        let nuit = m.instant.nuit();
        if m.piece.is_some() {
            self.piece(m, c, choix);
            let l = m.instant.lumiere(m.meteo);
            // Dedans, il fait toujours un peu plus doux.
            let ciel = std::array::from_fn(|i| (l[i] * 0.72 + [0.28, 0.255, 0.24][i]).min(1.0) * (1.0 - 0.06 * nuit));
            c.finir(ciel, nuit);
        } else {
            self.dehors(m, c, choix);
            c.finir(m.instant.lumiere(m.meteo), nuit);
        }
    }

    fn dehors(&mut self, m: &Monde, c: &mut Cadre, choix: Option<Choix>) {
        let (t, nuit) = (m.t, m.instant.nuit());
        c.sol(&m.ile, &self.palette, t);
        let vu = |x: i32, y: i32, cx: i32, cy: i32, w: i32, h: i32| x > cx - 50 && x < cx + w + 50 && y > cy - 20 && y < cy + h + 120;
        let (cx, cy, w, h) = (c.cx, c.cy, c.w, c.h);
        let ici = |x: i32, y: i32| vu(x, y, cx, cy, w, h);

        // À plat sur le sol.
        for o in &m.ombres {
            poisson(c, o.x, o.y, o.angle, o.taille, o.age);
        }
        for d in m.ile.decors.iter().filter(|d| matches!(d.quoi, Element::Nenuphar(_)) && ici(d.x, d.y)) {
            let bouge = ((t * 0.9 + d.x as f32).sin() > 0.4) as i32;
            let i = decor(&mut self.decors, d, self.saison);
            c.poser(i, d.x - i.w / 2, d.y - 10 + bouge);
        }
        let roulis = ((t * 1.1).sin() * 1.4).round() as i32;
        c.poser(&self.barque, PONTON.0 + 17, PONTON.1 - 34 + roulis);
        for (x, y, age) in &m.traces {
            let k = 0.26 * (1.0 - age / 9.0);
            for (a, b) in [(0, 0), (1, 0), (0, 1)] {
                c.voiler(*x as i32 + a, *y as i32 + b, 0x7A6A98, k);
            }
        }
        for (n, p) in m.partie.jardin.iter().enumerate() {
            if MEUBLES[p.meuble as usize].genre == Genre::Tapis {
                self.poser_meuble(c, p, choix.filter(|x| x.rang == n), 0);
            }
        }
        for g in m.grains.iter().filter(|g| matches!(g.genre, Grain::Rond | Grain::Cible) && g.age >= 0.0) {
            let k = g.age / g.vie;
            let (r, teinte) = if g.genre == Grain::Rond { (2.0 + k * 9.0, 0xFFFFFF) } else { (7.0 - k * 5.0, 0xFFFDF6) };
            anneau(c, g.x, g.y, r, teinte, 0.8 * (1.0 - k));
        }

        // Tout ce qui se dresse.
        let mut v: Vec<(f32, Chose)> = Vec::with_capacity(160);
        for (n, a) in m.ile.arbres.iter().enumerate().filter(|(_, a)| ici(a.x, a.y)) {
            c.ombre(a.x, a.y, 15.0, 5.0);
            v.push((a.y as f32, Chose::Arbre(n)));
        }
        for (n, d) in m.ile.decors.iter().enumerate() {
            if !matches!(d.quoi, Element::Nenuphar(_)) && ici(d.x, d.y) {
                v.push((d.y as f32, Chose::Decor(n)));
            }
        }
        for (n, p) in m.partie.plantes.iter().enumerate().filter(|(_, p)| ici(p.x, p.y)) {
            v.push((p.y as f32, Chose::Plante(n)));
        }
        for (n, b) in MAISONS.iter().enumerate().filter(|(_, b)| b.x > cx - 70 && b.x < cx + w + 70 && b.y > cy - 20 && b.y < cy + h + 160) {
            c.ombre(b.x, b.y - 4, self.batiments[n].image.w as f32 * 0.52, 9.0);
            v.push((b.y as f32, Chose::Maison(n)));
        }
        for (n, g) in m.voisins.gens.iter().enumerate().filter(|(_, g)| g.lieu == Lieu::Dehors && ici(g.x as i32, g.y as i32)) {
            c.ombre(g.x as i32, g.y as i32, 8.0, 3.0);
            v.push((g.y, Chose::Voisin(n)));
        }
        for (n, p) in m.partie.jardin.iter().enumerate() {
            let q = &MEUBLES[p.meuble as usize];
            if q.genre != Genre::Tapis && ici(p.x * CASE, p.y * CASE) {
                let y = choix.filter(|x| x.rang == n).map_or(p.y, |x| x.case.1);
                let x = choix.filter(|x| x.rang == n).map_or(p.x, |x| x.case.0);
                c.ombre(x * CASE + q.l * 8, (y + q.h) * CASE - 2, q.l as f32 * 8.0 + 1.0, 4.0);
                v.push(((y + q.h) as f32 * CASE as f32 - 1.0, Chose::Meuble(n)));
            }
        }
        for (n, o) in m.au_sol.iter().enumerate() {
            c.ombre(o.x as i32, o.y as i32, 4.0, 2.0);
            v.push((o.y, Chose::Butin(n)));
        }
        for l in m.laisses().into_iter().filter(|l| ici(l.1, l.2)) {
            v.push((l.2 as f32, Chose::Laisse(l.1, l.2, l.3)));
        }
        if let Some((x, y)) = m.bouteille() {
            v.push((y as f32, Chose::Bouteille(x, y)));
        }
        for (n, b) in m.bestioles.iter().enumerate() {
            if b.arbre.is_none() && b.z > 2.0 {
                c.ombre(b.x as i32, b.y as i32, 3.0, 1.5);
            }
            v.push((b.y + 1.0, Chose::Bestiole(n)));
        }
        v.push((FICELLE_ICI.1 as f32, Chose::Ficelle));
        v.push((FEU.1 as f32, Chose::Feu));
        v.push((BOITE.1 as f32, Chose::Boite));
        let assis = matches!(m.joueur.etat, Etat::Assis { .. } | Etat::Dort { .. });
        if !assis {
            c.ombre(m.joueur.x.round() as i32, m.joueur.y.round() as i32, 8.0, 3.0);
        }
        v.push((m.joueur.y + if assis { 0.5 } else { 0.0 }, Chose::Joueur));
        v.sort_by(|a, b| a.0.total_cmp(&b.0));

        let j = (m.joueur.x.round() as i32, m.joueur.y.round() as i32);
        // Un arbre ou une maison devant le joueur se laisse voir au travers.
        let cache = |x: i32, y: i32| ((x - j.0) as f32 / 15.0).hypot((y - j.1 + 15) as f32 / 20.0) >= 1.0 || (x + y) & 1 == 0;
        for (y, chose) in &v {
            let devant = *y > m.joueur.y;
            match chose {
                Chose::Arbre(n) => {
                    let a = m.ile.arbres[*n];
                    let fruits = if m.partie.fruits(*n, m.maintenant) { 3 } else { 0 };
                    let saison = self.saison;
                    let i = self.arbres.entry((a.essence, fruits, a.variante % 4)).or_insert_with(|| arbre(a.essence, saison, fruits, a.variante));
                    let secoue = m.secousse.filter(|s| s.0 == *n).map_or(0.0, |s| (s.1 * 38.0).sin() * 2.2 * (s.1 / 0.7));
                    let vent = (t * 1.1 + a.x as f32 * 0.021 + a.y as f32 * 0.013).sin();
                    let pousse = if vent > 0.55 { 1.0 } else { 0.0 };
                    let glisse = move |r: i32| if r > 44 { 0 } else { (secoue * (1.0 - r as f32 / 60.0) + if r < 26 { pousse } else { 0.0 }).round() as i32 };
                    c.poser_avec(i, a.x - ARBRE_PIED.0, a.y - ARBRE_PIED.1, glisse, |x, y| !devant || cache(x, y));
                }
                Chose::Decor(n) => {
                    let d = m.ile.decors[*n];
                    let saison = self.saison;
                    let i = decor(&mut self.decors, &d, saison);
                    let h = match d.quoi {
                        Element::Buisson => 24,
                        Element::Rocher => 22,
                        Element::Souche => 18,
                        Element::Herbes => 12,
                        Element::Nenuphar(_) => 10,
                    };
                    let penche = (d.quoi == Element::Herbes && (t * 1.4 + d.x as f32 * 0.03).sin() > 0.4) as i32;
                    c.poser_avec(i, d.x - i.w / 2, d.y - h, |r| if r < 6 { penche } else { 0 }, |_, _| true);
                }
                Chose::Plante(n) => {
                    let p = m.partie.plantes[*n];
                    let age = p.age(m.maintenant);
                    let i = self.fleurs.entry((p.espece, age)).or_insert_with(|| fleur(p.espece as usize, age));
                    if p.arrosee && age < 2 {
                        for k in -4..=4 {
                            c.voiler(p.x + k, p.y, 0x6B5264, 0.22);
                            c.voiler(p.x + k, p.y + 1, 0x6B5264, 0.22);
                        }
                    }
                    let penche = ((t * 1.7 + p.x as f32 * 0.05).sin() > 0.5) as i32;
                    c.poser_avec(i, p.x - 8, p.y - 18, |r| if r < 9 { penche } else { 0 }, |_, _| true);
                }
                Chose::Maison(n) => {
                    let (b, q) = (&self.batiments[*n], MAISONS[*n]);
                    c.poser_avec(&b.image, q.x - b.pied.0, q.y - b.pied.1, |_| 0, |x, y| !devant || cache(x, y));
                }
                Chose::Voisin(n) => self.voisin(m, c, *n),
                Chose::Ficelle => {
                    c.ombre(FICELLE_ICI.0, FICELLE_ICI.1, 8.0, 3.0);
                    let pres = (m.joueur.x - FICELLE_ICI.0 as f32).hypot(m.joueur.y - FICELLE_ICI.1 as f32) < 70.0;
                    let pose = Pose { yeux: clin(t, 9), bras: if pres && (t * 0.23).fract() < 0.3 { Bras::Coucou } else { Bras::Repos }, pas: souffle(t, 9), ..Pose::DEBOUT };
                    let i = self.perso(m, Qui::Ficelle, pose);
                    c.poser(i, FICELLE_ICI.0 - PIEDS.0, FICELLE_ICI.1 - PIEDS.1);
                }
                Chose::Joueur => self.joueur(m, c),
                Chose::Meuble(n) => {
                    let p = m.partie.jardin[*n];
                    self.poser_meuble(c, &p, choix.filter(|x| x.rang == *n), 0);
                }
                Chose::Feu => feu(c, t, nuit > 0.25, FEU.0, FEU.1),
                Chose::Boite => {
                    let lettre = !m.partie.courrier.is_empty();
                    c.ombre(BOITE.0, BOITE.1, 6.0, 2.0);
                    c.poser(&self.boite[lettre as usize], BOITE.0 - 8, BOITE.1 - 25);
                    if lettre {
                        let i = bulle_de(&mut self.bulles, Humeur::Coeur);
                        c.poser(i, BOITE.0 - 8, BOITE.1 - 46 + ((t * 3.0).sin() * 1.4).round() as i32);
                    }
                }
                Chose::Butin(n) => {
                    let o = m.au_sol[*n];
                    let (x, y) = (o.x.round() as i32, (o.y - o.z).round() as i32);
                    match o.butin {
                        Butin::Boutons(_) => c.poser(&self.bouton, x - self.bouton.w / 2, y - self.bouton.h + 2),
                        Butin::Objet(Objet::Fruit(e)) => {
                            let i = self.icones.entry(Objet::Coquillage(100 + e)).or_insert_with(|| {
                                let mut i = Image::new(12, 13);
                                crate::nature::fruit(&mut i, crate::nature::ESSENCES[e as usize], 1, 1);
                                i
                            });
                            c.poser(i, x - 6, y - 10);
                        }
                        Butin::Objet(b) => {
                            let i = self.icone(b);
                            c.poser(i, x - 11, y - 18);
                        }
                    }
                }
                Chose::Laisse(x, y, e) => {
                    let i = &self.coquilles[*e as usize];
                    c.poser(i, x - i.w / 2, y - i.h + 2);
                    scintille(c, t, *x, y - 7);
                }
                Chose::Bouteille(x, y) => {
                    c.poser(&self.bouteille, x - 4, y - 8);
                    scintille(c, t * 1.3, *x, y - 7);
                }
                Chose::Bestiole(n) => self.bestiole(m, c, *n),
            }
        }

        // La fumée des cheminées.
        for (n, b) in MAISONS.iter().enumerate() {
            let Some(f) = self.batiments[n].fumee else { continue };
            let eteint = n > 0 && m.voisins.gens.get(n - 1).is_some_and(|g| g.lieu == Lieu::Dehors) && self.saison == Saison::Ete;
            if eteint || !ici(b.x, b.y) {
                continue;
            }
            let (x, y) = (b.x - self.batiments[n].pied.0 + f.0, b.y - self.batiments[n].pied.1 + f.1);
            for k in 0..5 {
                let a = (t * 0.17 + k as f32 / 5.0 + n as f32 * 0.13).fract();
                let (fx, fy) = (x as f32 + (a * 7.0 + n as f32).sin() * 3.0 + a * 9.0, y as f32 - a * 30.0);
                rond(c, fx, fy, 2.0 + a * 4.0, 0xFFFFFF, 0.62 * (1.0 - a) * rampe(0.0, 0.1, a));
            }
        }
        self.grains(m, c);
        self.ciel(m, c);
        if m.decore {
            self.quadrillage(m, c);
        }

        // Lumières de la nuit.
        if nuit > 0.02 {
            for (n, b) in MAISONS.iter().enumerate().filter(|(_, b)| ici(b.x, b.y)) {
                let la = n == 0 || n >= ROULOTTE || m.voisins.gens[n - 1].lieu == Lieu::Dehors || !m.voisins.gens[n - 1].dort;
                c.lampe(b.x, b.y - 16, 58.0, nuit * if la { 0.9 } else { 0.35 });
            }
            c.lampe(FEU.0, FEU.1 - 4, 92.0 + (t * 9.0).sin() * 2.0 + (t * 5.3).sin() * 3.0, nuit);
            for p in &m.partie.jardin {
                self.eclairer(c, p, nuit);
            }
            // La petite lanterne que l'on porte à la ceinture.
            c.lampe(j.0, j.1 - 12, 40.0, nuit * 0.42);
            for b in m.bestioles.iter().filter(|b| b.espece == 9) {
                let k = ((t * 2.0 + b.id as f32).sin() * 0.5 + 0.5) * nuit;
                c.lampe(b.x as i32, (b.y - b.z) as i32, 13.0, k * 0.8);
            }
            for g in m.grains.iter().filter(|g| matches!(g.genre, Grain::Eclat(_)) && g.age < 0.5).step_by(9) {
                c.lampe(g.x as i32, g.y as i32, 60.0, 0.2 * nuit);
            }
            let p = MAISONS[PHARE];
            c.faisceau(p.x, p.y - 104, t * 0.5, nuit * 0.55);
        }
    }

    fn eclairer(&self, c: &mut Cadre, p: &Place, nuit: f32) {
        let q = &MEUBLES[p.meuble as usize];
        if let (Usage::Lampe(r), true) = (q.usage, p.allume) {
            c.lampe(p.x * CASE + q.l * 8, (p.y + q.h) * CASE - 14, r as f32, nuit);
        }
    }

    /// Dessine un meuble à sa place, ou là où le doigt le tient.
    fn poser_meuble(&mut self, c: &mut Cadre, p: &Place, choix: Option<Choix>, dy: i32) {
        let q = &MEUBLES[p.meuble as usize];
        let (i, pied) = self.meubles.entry((p.meuble, p.allume)).or_insert_with(|| meuble(p.meuble as usize, p.allume));
        let (x, y) = choix.map_or((p.x, p.y), |c| c.case);
        let bas = match q.genre {
            Genre::Mur => -11,
            _ => (y + q.h) * CASE - 1,
        };
        let dx = if p.miroir { i.w - 1 - pied.0 } else { pied.0 };
        let souleve = if choix.is_some() { 3 } else { 0 };
        if let Some(k) = choix {
            // La place visée, verte ou rose.
            let teinte = if k.ok { 0xBFF0B0 } else { 0xFF9DB5 };
            let (a, b, l, h) = if q.genre == Genre::Mur { (x * CASE, -38, q.l * CASE, 28) } else { (x * CASE, y * CASE, q.l * CASE, q.h * CASE) };
            for j in 0..h {
                for i in 0..l {
                    let bord = i == 0 || j == 0 || i == l - 1 || j == h - 1;
                    c.voiler(a + i, b + j, teinte, if bord { 0.95 } else { 0.45 });
                }
            }
        }
        c.poser_miroir(i, x * CASE + q.l * 8 - dx, bas - pied.1 + dy - souleve, p.miroir);
    }

    // ---------- Les gens ----------

    fn voisin(&mut self, m: &Monde, c: &mut Cadre, v: usize) {
        let g = &m.voisins.gens[v];
        let t = m.t;
        let (x, y) = (g.x.round() as i32, g.y.round() as i32);
        if g.dort {
            self.au_lit(m, c, Qui::Voisin(v), x, y);
        } else {
            let marche = g.marche >= 0.0;
            let pose = Pose {
                vue: g.vue,
                pas: if marche { (g.marche / 6.5) as u8 % 4 } else { souffle(t, v as i32) },
                yeux: if g.joie > 0.0 || m.voisins.parle == Some(v) && (t * 0.4).fract() < 0.3 { Yeux::Joie } else { clin(t, v as i32) },
                bras: if g.joie > 0.0 { Bras::Hourra } else if g.coucou > 0.0 { Bras::Coucou } else { Bras::Repos },
                assis: false,
            };
            let saut = if g.joie > 0.0 { ((t * 11.0).sin().abs() * 3.0) as i32 } else { 0 };
            let i = self.perso(m, Qui::Voisin(v), pose);
            c.poser_miroir(i, x - if g.gauche { LARGE - 1 - PIEDS.0 } else { PIEDS.0 }, y - PIEDS.1 - saut, g.gauche);
            // Nénu, elle, adore la pluie.
            if m.meteo == Meteo::Pluie && g.lieu == Lieu::Dehors && v != 2 {
                parapluie(c, x, y - saut, VOISINS[v].teinte);
            }
        }
        let demande = m.partie.amities[v].demande.is_some_and(|o| m.partie.combien(o) > 0);
        if let Some((h, _)) = g.bulle {
            let i = bulle_de(&mut self.bulles, h);
            c.poser(i, x - 8, y - 52 + ((t * 3.0).sin() * 1.2).round() as i32);
        } else if demande && m.voisins.parle != Some(v) {
            let i = luire(&pastille());
            c.poser(&i, x - 4, y - 47 + ((t * 4.0).sin() * 1.6).round() as i32);
        }
    }

    /// La tête sur l'oreiller, le reste sous la couette.
    fn au_lit(&mut self, m: &Monde, c: &mut Cadre, qui: Qui, x: i32, y: i32) {
        let pose = Pose { yeux: Yeux::Clos, ..Pose::DEBOUT };
        let (haut, bas) = (y - 10 - PIEDS.1, y - 21);
        let i = self.perso(m, qui, pose);
        c.poser_avec(i, x - PIEDS.0, haut, |_| 0, |_, py| py < bas);
    }

    fn joueur(&mut self, m: &Monde, c: &mut Cadre) {
        let j = &m.joueur;
        let t = m.t;
        let (mut x, mut y) = (j.x.round() as i32, j.y.round() as i32);
        let mut pose = Pose { vue: j.vue, pas: if j.marche >= 0.0 { (j.marche / 8.0) as u8 % 4 } else { souffle(t, 3) }, yeux: clin(t, 3), bras: Bras::Repos, assis: false };
        match j.etat {
            Etat::Libre => {}
            Etat::Secoue(a) => {
                pose.bras = Bras::Devant;
                x += ((a * 40.0).sin() * 1.3) as i32;
            }
            Etat::Filet(_) | Etat::Peche(_) | Etat::Arrose(_) => pose.bras = Bras::Devant,
            Etat::Montre(..) => (pose.bras, pose.yeux) = (Bras::Hourra, Yeux::Joie),
            Etat::Croque(_, a) => {
                pose.bras = Bras::Devant;
                pose.yeux = if a > 0.3 { Yeux::Joie } else { Yeux::Ouverts };
            }
            Etat::Salue(_) => (pose.bras, pose.yeux) = (if (t * 5.0) as i32 % 2 == 0 { Bras::Coucou } else { Bras::Repos }, Yeux::Joie),
            Etat::Assis { haut, .. } => {
                pose.assis = true;
                pose.pas = souffle(t, 3);
                y -= haut;
            }
            Etat::Dort { .. } => {
                self.au_lit(m, c, Qui::Joueur, x, y);
                let i = bulle_de(&mut self.bulles, Humeur::Dodo);
                c.poser(i, x - 8, y - 56 + ((t * 2.0).sin() * 1.4).round() as i32);
                return;
            }
        }
        let derriere = j.vue == Vue::Dos;
        if derriere {
            self.outil(m, c, x, y);
        }
        let i = self.perso(m, Qui::Joueur, pose);
        c.poser_miroir(i, x - if j.gauche { LARGE - 1 - PIEDS.0 } else { PIEDS.0 }, y - PIEDS.1, j.gauche);
        if !derriere {
            self.outil(m, c, x, y);
        }
        if m.meteo == Meteo::Pluie && m.lieu == Lieu::Dehors && matches!(j.etat, Etat::Libre | Etat::Assis { .. }) {
            parapluie(c, x, y, 0x8FC98C);
        }
        match j.etat {
            Etat::Montre(o, reste) => {
                let k = ((2.0 - reste) * 5.0).min(1.0);
                let i = self.icone(o);
                c.poser(i, x - 11, y - 40 - (k * 16.0) as i32);
            }
            Etat::Peche(p) if p.phase == Phase::Plonge => {
                let i = bulle_de(&mut self.bulles, Humeur::Surprise);
                c.poser(i, x - 8, y - 54);
            }
            _ => {}
        }
    }

    fn outil(&mut self, m: &Monde, c: &mut Cadre, x: i32, y: i32) {
        let j = &m.joueur;
        let cote = match (j.vue, j.gauche) {
            (Vue::Cote, true) => -1,
            _ => 1,
        };
        match j.etat {
            Etat::Peche(p) => canne(c, x, y, cote, j.vue, &p, m.t),
            Etat::Filet(a) => {
                let k = rampe(0.0, 0.25, a);
                let angle = if j.vue == Vue::Dos { -2.4 + k * 1.3 } else { -2.0 + k * 2.3 };
                let (px, py) = (x + cote * 7, y - 12);
                let (qx, qy) = (px as f32 + angle.cos() * 17.0 * cote as f32, py as f32 + angle.sin() * 17.0);
                trait_(c, (px as f32, py as f32), (qx, qy), 0xC48F4E, 1.0);
                let (fx, fy) = (qx + angle.cos() * 5.0 * cote as f32, qy + angle.sin() * 5.0);
                rond(c, fx, fy, 5.5, 0xF4FBFF, 0.6);
                anneau(c, fx, fy, 6.0, 0xFFFDF6, 1.0);
            }
            Etat::Arrose(a) => {
                let penche = (a > 0.15) as i32;
                let i = Image::depuis("...bbb...\n..b...b..\nb.bbbbb..\n.bbwbbbb.\n..bbbbbb.\n..bbbbBB.\n..BBBBB..", |k| match k { 'b' => 0x8FB8E8, 'B' => 0x6E93C9, _ => 0xDDEBFB });
                let droite = cote > 0;
                c.poser_miroir(&i, x + if droite { 6 } else { -15 }, y - 17 + penche, droite);
            }
            Etat::Croque(o, a) => {
                if a < 1.0 {
                    let i = self.icone(o);
                    let reste = (22.0 * (1.0 - a * 0.75)) as i32;
                    c.poser_avec(i, x - 11, y - 28 + (a * 3.0) as i32, |_| 0, |px, _| px - x + 11 < reste);
                }
            }
            _ => {}
        }
    }

    fn bestiole(&mut self, m: &Monde, c: &mut Cadre, n: usize) {
        let b = &m.bestioles[n];
        let t = m.t + b.id as f32 * 0.7;
        let vole = matches!(b.espece, 0 | 1 | 2 | 4 | 5 | 9 | 10 | 13);
        let (dx, dy) = if vole && b.arbre.is_none() { ((t * 1.9).sin() * 3.0, (t * 3.1).sin() * 2.5) } else { (0.0, 0.0) };
        let (x, y) = ((b.x + dx).round() as i32, (b.y - b.z + dy).round() as i32);
        if matches!(b.espece, 0 | 1 | 2 | 10 | 13) {
            let ouvert = (t * 7.0).fract() < 0.6;
            let i = vol(b.espece as usize, ouvert);
            c.poser(&i, x - i.w / 2, y - i.h / 2);
        } else if b.espece != 9 || (t * 2.0).sin() > -0.55 {
            let i = &self.betes[b.espece as usize];
            c.poser_miroir(i, x - i.w / 2, y - i.h / 2 - (b.z < 2.0) as i32 * 2, (b.id & 1) == 0);
        }
    }

    // ---------- Particules et ciel ----------

    fn grains(&mut self, m: &Monde, c: &mut Cadre) {
        for g in m.grains.iter().filter(|g| g.age >= 0.0) {
            let k = g.age / g.vie;
            let (x, y) = (g.x.round() as i32, g.y.round() as i32);
            match g.genre {
                Grain::Feuille(e) => {
                    let teinte = feuille(e, self.saison);
                    c.point(x, y, teinte);
                    if (g.age * 6.0) as i32 % 2 == 0 { c.point(x + 1, y, teinte) } else { c.point(x, y + 1, mele(teinte, ENCRE, 0.2)) }
                }
                Grain::Poussiere => rond(c, g.x, g.y, 1.4 + k * 1.6, 0xFFFFFF, 0.6 * (1.0 - k)),
                Grain::Goutte => {
                    c.point(x, y, 0xD9F4F6);
                    c.point(x, y - 1, 0xA0DDE4);
                }
                Grain::Etincelle => etoile(c, x, y, if k < 0.5 { 2 } else { 1 }, 0xFFF3B0),
                Grain::Coeur => {
                    let i = Image::depuis(".r.r.\nrrrrr\nrrrrr\n.rrr.\n..r..", |_| lueur(0xF7879F));
                    if k < 0.75 || (g.age * 14.0) as i32 % 2 == 0 {
                        c.poser(&i, x - 2 + ((g.age * 5.0).sin() * 1.5) as i32, y - 2);
                    }
                }
                Grain::Note => {
                    let i = Image::depuis("..rr\n..r.\n..r.\nrrr.\nrr..", |_| lueur(0xFFFDF6));
                    if k < 0.75 || (g.age * 14.0) as i32 % 2 == 0 {
                        c.poser(&i, x - 2 + ((g.age * 5.0).sin() * 2.0) as i32, y - 2);
                    }
                }
                Grain::Eclat(teinte) => {
                    if k < 0.6 || grain(x, (g.age * 20.0) as i32, 5) > k {
                        let vif = lueur(if k < 0.12 { mele(teinte, 0xFFFFFF, 0.6) } else { teinte });
                        c.point(x, y, vif);
                        if k < 0.5 {
                            // Un éclat dodu, et sa traînée.
                            for (a, b) in [(1, 0), (0, 1), (1, 1)] {
                                c.point(x + a, y + b, vif);
                            }
                            for d in [0.06, 0.12] {
                                c.point((g.x - g.vx * d) as i32, (g.y - g.vy * d) as i32, lueur(teinte));
                            }
                        }
                    }
                }
                Grain::Rond | Grain::Cible => {}
            }
        }
    }

    /// Pluie, neige, pétales et ombres des nuages.
    fn ciel(&mut self, m: &Monde, c: &mut Cadre) {
        let (t, w, h) = (m.t, c.w, c.h);
        let nuit = m.instant.nuit();
        if m.meteo != Meteo::Soleil || nuit < 0.5 {
            c.nuages(t, if m.meteo == Meteo::Soleil { 0.62 } else { 0.5 }, 0.13 * (1.0 - nuit * 0.7));
        }
        // Chaque flocon suit sa route dans le monde ; l'écran n'en montre qu'un pan qui se répète.
        let (bw, bh) = (w + 24, h + 24);
        let ecran = |x: f32, y: f32, cx: i32, cy: i32| ((x as i32 - cx).rem_euclid(bw) - 12 + cx, (y as i32 - cy).rem_euclid(bh) - 12 + cy);
        let (cx, cy) = (c.cx, c.cy);
        let hasard = |i: i32, k: u32| grain(i, 91, k);
        match m.meteo {
            Meteo::Pluie => {
                for i in 0..w * h / 620 {
                    let v = 230.0 + hasard(i, 3) * 70.0;
                    let (x, y) = ecran(hasard(i, 1) * 4000.0 - t * v * 0.16, hasard(i, 2) * 4000.0 + t * v, cx, cy);
                    for k in 0..5 {
                        c.voiler(x + (k < 2) as i32, y + k, 0xEAF5FF, 0.7);
                    }
                }
                for i in 0..w * h / 2600 {
                    let vie = t * 1.8 + hasard(i, 6);
                    let (n, a) = (vie.floor() as i32, vie.fract());
                    let (x, y) = ecran(grain(i, n, 7) * 4000.0, grain(i, n, 8) * 4000.0, cx, cy);
                    anneau(c, x as f32, y as f32, 1.0 + a * 3.0, 0xFFFFFF, 0.42 * (1.0 - a));
                }
            }
            Meteo::Neige => {
                for i in 0..w * h / 420 {
                    let v = 15.0 + hasard(i, 3) * 17.0;
                    let (x, y) = ecran(hasard(i, 1) * 4000.0 + (t * 0.7 + i as f32).sin() * 7.0 - t * 5.0, hasard(i, 2) * 4000.0 + t * v, cx, cy);
                    // La nuit, les flocons gardent un peu de lune.
                    let teinte = lueur(mele(0xFFFFFF, 0xC3C6F2, nuit));
                    c.point(x, y, teinte);
                    if i % 3 == 0 {
                        c.rect(x, y, 2, 2, teinte);
                    }
                }
            }
            _ => {
                let (n, teintes): (i32, [Couleur; 2]) = match self.saison {
                    Saison::Printemps => (w * h / 6500, [0xFFD3E0, 0xFFB3CB]),
                    Saison::Automne => (w * h / 8000, [0xF6B26B, 0xE88F6A]),
                    Saison::Ete => (w * h / 11000, [0xFFFFFF, 0xFFFBE0]),
                    Saison::Hiver => (0, [0xFFFFFF; 2]),
                };
                for i in 0..n {
                    let v = 11.0 + hasard(i, 3) * 9.0;
                    let (x, y) = ecran(hasard(i, 1) * 4000.0 - t * v * 0.9 + (t * 1.3 + i as f32).sin() * 9.0, hasard(i, 2) * 4000.0 + t * v, cx, cy);
                    let plat = ((t * 2.2 + i as f32) as i32) % 2 == 0;
                    c.point(x, y, teintes[0]);
                    if self.saison != Saison::Ete {
                        if plat { c.point(x + 1, y, teintes[1]) } else { c.point(x, y + 1, teintes[1]) }
                    }
                }
            }
        }
    }

    // ---------- Dedans ----------

    fn piece(&mut self, m: &Monde, c: &mut Cadre, choix: Option<Choix>) {
        let Some(p) = &m.piece else { return };
        let (l, h) = (p.l * CASE, p.h * CASE);
        let nuit = m.instant.nuit();
        const DEHORS: Couleur = 0x54425E;
        c.remplir(DEHORS);
        // Un fond à petits pois, très discret.
        for y in 0..c.h {
            for x in 0..c.w {
                let (wx, wy) = (x + c.cx, y + c.cy);
                if (wx + (wy.div_euclid(8) & 1) * 8).rem_euclid(16) == 0 && wy.rem_euclid(8) == 0 {
                    c.point(wx, wy, 0x614E6C);
                }
            }
        }
        const POUTRE: [Couleur; 3] = [0xDDB285, 0xBE8E6C, 0x8F6A60];
        // Murs et charpente.
        for y in -MUR..0 {
            for x in 0..l {
                c.point(x, y, papier(p.papier as usize, x, y + MUR));
            }
        }
        for y in 0..h {
            for x in 0..l {
                c.point(x, y, parquet(p.parquet as usize, x, y));
            }
        }
        // Plinthe, et l'ombre douce qu'elle fait.
        c.rect(0, -4, l, 3, 0xFFFBF4);
        c.rect(0, -1, l, 1, 0xCDB3B0);
        for x in 0..l {
            for (y, k) in [(0, 0.20), (1, 0.14), (2, 0.08)] {
                c.voiler(x, y, 0x5B4C8C, k);
            }
        }
        for y in 0..h {
            c.voiler(0, y, 0x5B4C8C, 0.12);
            c.voiler(l - 1, y, 0x5B4C8C, 0.12);
        }
        c.rect(-5, -MUR - 6, l + 10, 6, POUTRE[1]);
        c.rect(-5, -MUR - 6, l + 10, 1, POUTRE[0]);
        c.rect(-5, -MUR - 1, l + 10, 1, POUTRE[2]);
        for x in [-5, l] {
            c.rect(x, -MUR, 5, h + MUR, POUTRE[1]);
            c.rect(x, -MUR, 1, h + MUR, POUTRE[0]);
            c.rect(x + 4, -MUR, 1, h + MUR, POUTRE[2]);
        }
        let d = porte(p.l) * CASE;
        c.rect(-5, h, l + 10, 5, POUTRE[1]);
        c.rect(-5, h, l + 10, 1, POUTRE[0]);
        c.rect(-5, h + 4, l + 10, 2, POUTRE[2]);
        // La porte ouverte et son paillasson.
        for y in h..h + 11 {
            for x in d + 1..d + 31 {
                let bord = x < d + 3 || x > d + 28;
                c.point(x, y, if bord { POUTRE[2] } else { mele(0xFFF6DC, DEHORS, ((y - h) as f32 / 11.0 + (trame(x, y) - 0.5) * 0.2).clamp(0.0, 1.0)) });
            }
        }
        for y in 0..8 {
            for x in 0..24 {
                let bord = y == 0 || y == 7 || x == 0 || x == 23;
                c.point(d + 4 + x, h - 10 + y, if bord { 0xDE82A4 } else if (x + y) % 6 == 0 { 0xFFE3EA } else { 0xF7A9C2 });
            }
        }

        let places = &p.places;
        for (n, q) in places.iter().enumerate().filter(|(_, q)| MEUBLES[q.meuble as usize].genre == Genre::Mur) {
            self.poser_meuble(c, q, choix.filter(|x| x.rang == n), 0);
            // Le jour entre par les fenêtres.
            if q.meuble as usize == crate::meubles::FENETRE && nuit < 0.9 {
                for j in 0..26 {
                    for i in 0..14 {
                        if i != 6 && j != 12 {
                            c.voiler(q.x * CASE + 1 + i + j / 3, 4 + j, 0xFFF6C8, 0.30 * (1.0 - nuit));
                        }
                    }
                }
            }
        }
        for (n, q) in places.iter().enumerate().filter(|(_, q)| MEUBLES[q.meuble as usize].genre == Genre::Tapis) {
            self.poser_meuble(c, q, choix.filter(|x| x.rang == n), 0);
        }
        for g in m.grains.iter().filter(|g| g.genre == Grain::Cible) {
            anneau(c, g.x, g.y, 7.0 - g.age * 10.0, 0xFFFDF6, 0.8 * (1.0 - g.age / g.vie));
        }
        let mut v: Vec<(f32, Chose)> = Vec::new();
        for (n, q) in places.iter().enumerate() {
            let e = &MEUBLES[q.meuble as usize];
            if e.genre == Genre::Sol {
                let (x, y) = choix.filter(|x| x.rang == n).map_or((q.x, q.y), |x| x.case);
                c.ombre(x * CASE + e.l * 8, (y + e.h) * CASE - 2, e.l as f32 * 8.0 + 1.0, 4.0);
                v.push(((y + e.h) as f32 * CASE as f32 - 1.0, Chose::Meuble(n)));
            }
        }
        for (n, g) in m.voisins.gens.iter().enumerate().filter(|(_, g)| g.lieu == m.lieu) {
            if !g.dort {
                c.ombre(g.x as i32, g.y as i32, 8.0, 3.0);
            }
            v.push((g.y, Chose::Voisin(n)));
        }
        let assis = matches!(m.joueur.etat, Etat::Assis { .. } | Etat::Dort { .. });
        if !assis {
            c.ombre(m.joueur.x.round() as i32, m.joueur.y.round() as i32, 8.0, 3.0);
        }
        v.push((m.joueur.y + if assis { 0.5 } else { 0.0 }, Chose::Joueur));
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, chose) in &v {
            match chose {
                Chose::Meuble(n) => {
                    let q = places[*n];
                    self.poser_meuble(c, &q, choix.filter(|x| x.rang == *n), 0);
                }
                Chose::Voisin(n) => self.voisin(m, c, *n),
                _ => self.joueur(m, c),
            }
        }
        self.grains(m, c);
        if m.decore {
            self.quadrillage(m, c);
        }
        let sombre = nuit.max(if m.meteo == Meteo::Pluie { 0.25 } else { 0.0 });
        if sombre > 0.02 {
            c.lampe(l / 2, h / 2 - 8, l as f32 * 0.72, sombre * 0.36);
            for q in places {
                self.eclairer(c, q, sombre);
            }
        }
    }

    /// Les cases, quand on décore.
    fn quadrillage(&self, m: &Monde, c: &mut Cadre) {
        let (x0, y0, x1, y1) = match &m.piece {
            Some(p) => (0, 0, p.l * CASE, p.h * CASE),
            None => (c.cx, c.cy, c.cx + c.w, c.cy + c.h),
        };
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (a, b) = (x.rem_euclid(CASE), y.rem_euclid(CASE));
                if (a == 0 && (b < 3 || b > 13)) || (b == 0 && (a < 3 || a > 13)) {
                    c.voiler(x, y, 0xFFFFFF, 0.5);
                }
            }
        }
    }
}

fn decor<'a>(cache: &'a mut HashMap<(Element, u32), Image>, d: &Decor, s: Saison) -> &'a Image {
    cache.entry((d.quoi, d.variante % 4)).or_insert_with(|| match d.quoi {
        Element::Buisson => buisson(s, d.variante),
        Element::Rocher => rocher(s, d.variante),
        Element::Souche => souche(),
        Element::Herbes => herbes(s),
        Element::Nenuphar(f) => nenuphar(f),
    })
}

fn bulle_de(cache: &mut HashMap<Humeur, Image>, h: Humeur) -> &Image {
    cache.entry(h).or_insert_with(|| luire(&bulle(h)))
}

/// Cligne des yeux de temps en temps, chacun à son rythme.
fn clin(t: f32, n: i32) -> Yeux {
    let k = (t * 0.27 + n as f32 * 0.37).fract();
    if k < 0.035 || (0.07..0.095).contains(&k) { Yeux::Clos } else { Yeux::Ouverts }
}

fn souffle(t: f32, n: i32) -> u8 {
    if (t * 0.55 + n as f32 * 0.31).fract() < 0.5 { 4 } else { 5 }
}

fn feuille(e: u8, s: Saison) -> Couleur {
    match (e, s) {
        (5, _) => 0x7FB894,
        (_, Saison::Hiver) => 0xFFFFFF,
        (3, Saison::Printemps) => 0xFFC4D6,
        (_, Saison::Automne) => [0xF6B26B, 0xEFC25F, 0xE88F6A, 0xF29C8A, 0xDDA05A][e as usize % 5],
        _ => 0xA3D78E,
    }
}

// ---------- Petits traits ----------

fn rond(c: &mut Cadre, x: f32, y: f32, r: f32, teinte: Couleur, k: f32) {
    let n = r.ceil() as i32;
    for j in -n..=n {
        for i in -n..=n {
            if (i as f32).hypot(j as f32) <= r {
                c.voiler(x.round() as i32 + i, y.round() as i32 + j, teinte, k);
            }
        }
    }
}

/// Anneau vu de biais, comme posé par terre.
fn anneau(c: &mut Cadre, x: f32, y: f32, r: f32, teinte: Couleur, k: f32) {
    let n = r.ceil() as i32 + 1;
    for j in -n..=n {
        for i in -n..=n {
            let d = (i as f32).hypot(j as f32 * 1.6);
            if (d - r).abs() < 0.62 {
                c.voiler(x.round() as i32 + i, y.round() as i32 + j, teinte, k);
            }
        }
    }
}

fn trait_(c: &mut Cadre, a: (f32, f32), b: (f32, f32), teinte: Couleur, k: f32) {
    let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.0) as i32;
    for i in 0..=n {
        let u = i as f32 / n as f32;
        c.voiler((a.0 + (b.0 - a.0) * u).round() as i32, (a.1 + (b.1 - a.1) * u).round() as i32, teinte, k);
    }
}

fn etoile(c: &mut Cadre, x: i32, y: i32, r: i32, teinte: Couleur) {
    for k in -r..=r {
        c.point(x + k, y, lueur(teinte));
        c.point(x, y + k, lueur(teinte));
    }
}

/// Un éclat, de temps en temps : ici, il y a quelque chose à ramasser.
fn scintille(c: &mut Cadre, t: f32, x: i32, y: i32) {
    let k = (t * 0.45 + grain(x, y, 2)).fract();
    if k < 0.09 {
        etoile(c, x + 3, y - 2, if k > 0.03 && k < 0.06 { 2 } else { 1 }, 0xFFFFFF);
    }
}

fn poisson(c: &mut Cadre, x: f32, y: f32, angle: f32, taille: i32, age: f32) {
    let (l, e) = [(5.0, 2.4), (8.0, 3.4), (11.5, 4.8)][taille.clamp(0, 2) as usize];
    let (s, k) = angle.sin_cos();
    let n = l as i32 + 6;
    let bat = (age * 5.0).sin() * 0.25;
    let force = 0.34 * rampe(0.0, 1.0, age);
    for j in -n..=n {
        for i in -n..=n {
            let (u, v) = (i as f32 * k + j as f32 * s, -(i as f32) * s + j as f32 * k);
            let corps = (u / l).powi(2) + (v / e).powi(2) < 1.0;
            let q = -u - l * 0.8;
            let queue = q > 0.0 && q < l * 0.5 && (v - bat * q * 2.0).abs() < 0.6 + q * 0.75;
            if corps || queue {
                c.voiler(x.round() as i32 + i, y.round() as i32 + j, 0x3E5C8E, force);
            }
        }
    }
}

/// Une grande feuille en guise de parapluie.
fn parapluie(c: &mut Cadre, x: i32, y: i32, teinte: Couleur) {
    let (clair, sombre) = (mele(teinte, 0xFFFFFF, 0.35), mele(teinte, ENCRE, 0.28));
    c.rect(x + 8, y - 34, 1, 24, 0x8E6E58);
    for j in 0..9 {
        let demi: i32 = [5, 8, 10, 12, 13, 14, 14, 15, 15][j as usize];
        for i in -demi..=demi {
            let bord = i.abs() == demi || j == 0 || (j == 8 && (i + 15) % 6 != 0);
            if j == 8 && (i + 15) % 6 == 0 {
                continue;
            }
            let nervure = (i.abs() * 2 / 3 + 1 == j) || i == 0;
            c.point(x + 4 + i, y - 43 + j, if bord { sombre } else if nervure { clair } else if i < -4 && j < 4 { clair } else { teinte });
        }
    }
}

fn canne(c: &mut Cadre, x: i32, y: i32, cote: i32, vue: Vue, p: &Peche, t: f32) {
    let main = (x as f32 + 6.0 * cote as f32, y as f32 - 12.0);
    let (vx, vy) = match vue {
        Vue::Cote => (17.0 * cote as f32, -15.0),
        Vue::Dos => (5.0, -26.0),
        Vue::Face => (9.0, -9.0),
    };
    let plie = if p.phase == Phase::Plonge { 4.0 + (t * 30.0).sin() } else { 0.0 };
    let bout = (main.0 + vx, main.1 + vy + plie);
    trait_(c, main, bout, 0xA9764E, 1.0);
    trait_(c, (main.0, main.1 - 1.0), (main.0 + vx * 0.4, main.1 + vy * 0.4 - 1.0), 0xDDB285, 1.0);
    let k = if p.phase == Phase::Lance { 1.0 - (p.t / 0.45).clamp(0.0, 1.0) } else { 1.0 };
    let arc = if p.phase == Phase::Lance { (k * std::f32::consts::PI).sin() * 22.0 } else { 0.0 };
    let bouge = match p.phase {
        Phase::Tremble(_) => (t * 26.0).sin().max(0.0) * 1.6,
        Phase::Plonge => 3.0,
        _ => (t * 2.2).sin() * 0.8,
    };
    let f = (bout.0 + (p.flotteur.0 - bout.0) * k, bout.1 + (p.flotteur.1 - bout.1) * k - arc + bouge);
    // La ligne pend un peu.
    let creux = if p.phase == Phase::Plonge { 0.0 } else { 7.0 };
    let mut avant = bout;
    for i in 1..=10 {
        let u = i as f32 / 10.0;
        let q = (bout.0 + (f.0 - bout.0) * u, bout.1 + (f.1 - bout.1) * u + (u * std::f32::consts::PI).sin() * creux);
        trait_(c, avant, q, 0xFFFFFF, 0.75);
        avant = q;
    }
    let (fx, fy) = (f.0.round() as i32, f.1.round() as i32);
    if p.phase == Phase::Plonge {
        c.rect(fx - 1, fy, 3, 1, 0xF07F7F);
        return;
    }
    c.rect(fx - 1, fy - 3, 3, 2, 0xF07F7F);
    c.rect(fx - 1, fy - 1, 3, 2, 0xFFFDF6);
    c.point(fx, fy - 4, 0x5A4655);
}

/// Le foyer : pierres, bûches, et des flammes le soir.
fn feu(c: &mut Cadre, t: f32, allume: bool, x: i32, y: i32) {
    c.ombre(x, y + 2, 13.0, 6.0);
    for k in 0..10 {
        let a = k as f32 * std::f32::consts::TAU / 10.0;
        let (px, py) = ((x as f32 + a.cos() * 10.5).round() as i32, (y as f32 + a.sin() * 5.0).round() as i32);
        c.rect(px - 2, py - 2, 5, 4, 0xB89A98);
        c.rect(px - 2, py - 2, 4, 2, 0xE9D5C6);
        c.rect(px - 2, py + 1, 5, 1, 0x987C88);
    }
    for (a, b) in [((-6, 0), (5, -4)), ((6, 0), (-5, -4))] {
        for e in 0..3 {
            let teinte = [0xDDB285, 0xBE8E6C, 0x8F6A60][e as usize];
            trait_(c, ((x + a.0) as f32, (y + a.1 + e - 1) as f32), ((x + b.0) as f32, (y + b.1 + e - 1) as f32), teinte, 1.0);
        }
    }
    if !allume {
        for k in 0..3 {
            let a = (t * 0.12 + k as f32 / 3.0).fract();
            rond(c, x as f32 + (a * 6.0).sin() * 3.0, y as f32 - 6.0 - a * 20.0, 1.0 + a * 2.5, 0xFFFFFF, 0.35 * (1.0 - a));
        }
        return;
    }
    for j in 0..20 {
        let v = j as f32 / 20.0;
        let large = (1.0 - v).powf(0.8) * 7.0 * (0.4 + (v * 5.0).min(0.6));
        let danse = (t * 7.0 + v * 6.0).sin() * v * 2.6 + (t * 11.0 + v * 9.0).sin() * v;
        for i in -8..=8 {
            let u = (i as f32 - danse).abs() / large.max(0.1);
            if u < 1.0 {
                let chaud = (1.0 - u) * (1.0 - v * 0.75) + (trame(x + i, y - j) - 0.5) * 0.12;
                let teinte = if chaud > 0.62 { 0xFFF6C8 } else if chaud > 0.38 { 0xFFD774 } else if chaud > 0.16 { 0xFFAE6B } else { 0xF58A78 };
                c.point(x + i, y - 2 - j, lueur(teinte));
            }
        }
    }
    for k in 0..4 {
        let a = (t * 0.6 + k as f32 / 4.0).fract();
        c.point(x + ((a * 9.0 + k as f32 * 2.0).sin() * 6.0) as i32, y - 14 - (a * 26.0) as i32, lueur(0xFFD774));
    }
}

/// L'île entière, vue du phare : une petite carte où chaque point est un carré de `pas` pixels.
pub fn carte(m: &Monde, pas: i32) -> Image {
    let p = Palette::new(m.instant.saison);
    let n = COTE / pas;
    let mut i = Image::new(n, n);
    for y in 0..n {
        for x in 0..n {
            let (wx, wy) = (x * pas + pas / 2, y * pas + pas / 2);
            let k = m.ile.matiere(wx, wy);
            i.point(x, y, match k {
                crate::ile::mat::MER => if m.ile.dist[crate::ile::rang(wx, wy)] < 14 { 0xC4F1E6 } else { 0x9CDDE2 },
                crate::ile::mat::RIVIERE | crate::ile::mat::CHUTE => 0x8CCEE0,
                _ => p.sol[k as usize],
            });
        }
    }
    for a in &m.ile.arbres {
        let (x, y) = (a.x / pas, a.y / pas);
        let teinte = feuille(a.essence as u8, if m.instant.saison == Saison::Hiver { Saison::Ete } else { m.instant.saison });
        i.rect(x - 1, y - 3, 3, 3, mele(teinte, 0x4E8A6E, 0.35));
        i.rect(x - 1, y - 3, 2, 1, teinte);
    }
    i
}
