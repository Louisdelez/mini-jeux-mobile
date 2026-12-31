//! Les personnages : habitants de l'île et joueur, dessinés par morceaux (queue, corps, bras, tête…),
//! chacun avec son trait. Trois vues (face, dos, côté) ; le côté gauche est le reflet du droit.

use crate::toile::{Couleur, ENCRE, Image, mele, ton, tons};

/// Taille de la planche d'un personnage, et place de ses pieds.
pub const LARGE: i32 = 40;
pub const HAUT: i32 = 48;
pub const PIEDS: (i32, i32) = (20, 44);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Vue {
    Face,
    Dos,
    /// Tourné vers la droite.
    Cote,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Yeux {
    Ouverts,
    Clos,
    Joie,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bras {
    Repos,
    /// Un bras levé : coucou !
    Coucou,
    /// Les deux bras en l'air.
    Hourra,
    /// Bras tendus devant : canne à pêche, filet, objet porté.
    Devant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Pose {
    pub vue: Vue,
    /// Pas de marche : 0 à 3 ; 4 : immobile ; 5 : immobile, qui respire.
    pub pas: u8,
    pub yeux: Yeux,
    pub bras: Bras,
    pub assis: bool,
}

impl Pose {
    pub const DEBOUT: Pose = Pose { vue: Vue::Face, pas: 4, yeux: Yeux::Ouverts, bras: Bras::Repos, assis: false };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Oreilles {
    Lapin,
    Ours,
    Chat,
    Renard,
    Souris,
    Loutre,
    Aigrettes,
    /// Les yeux de la grenouille, posés sur la tête.
    Grenouille,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Queue {
    Aucune,
    Pompon,
    Fine,
    Touffue,
    Epaisse,
}

/// Le pelage d'un animal.
#[derive(Clone, Copy, Debug)]
pub struct Bete {
    pub oreilles: Oreilles,
    pub queue: Queue,
    pub poil: Couleur,
    /// Museau, ventre, intérieur clair.
    pub clair: Couleur,
    /// Intérieur des oreilles, bec ou bout de la queue.
    pub detail: Couleur,
    pub joues: Couleur,
    pub bec: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Humain {
    pub peau: u8,
    pub coiffure: u8,
    pub cheveux: u8,
}

pub const PEAUX: [Couleur; 6] = [0xFFE3CC, 0xFBD0AE, 0xEDB48A, 0xCF9068, 0xA66B4C, 0x7C4E3C];
pub const CHEVEUX: [Couleur; 10] =
    [0x6B4A45, 0x43363F, 0xA8693F, 0xE0A054, 0xF6DD93, 0xE27E5F, 0xF6A9BC, 0xA9A0E6, 0x93CFE0, 0xEDE6E6];
pub const NB_COIFFURES: u8 = 8;

#[derive(Clone, Copy, Debug)]
pub enum Corps {
    Bete(Bete),
    Humain(Humain),
}

/// Coupe du vêtement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Coupe {
    /// Pull uni.
    Pull,
    /// Marinière.
    Raye,
    /// Salopette par-dessus un haut clair.
    Salopette,
    /// Robe évasée.
    Robe,
    /// Imperméable à boutons.
    Cire,
    /// Pull et écharpe.
    Echarpe,
    /// Tablier.
    Tablier,
    /// Pull à cœur.
    Coeur,
    /// Gilet à carreaux.
    Carreaux,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Chapeau {
    Aucun,
    Paille,
    Beret,
    Bonnet,
    Fleurs,
    Champignon,
    Grenouille,
    Pomme,
    Noeud,
    Etoile,
}

#[derive(Clone, Copy, Debug)]
pub struct Tenue {
    pub coupe: Coupe,
    pub couleur: Couleur,
    pub seconde: Couleur,
    pub chapeau: Chapeau,
}

const BLANC: Couleur = 0xFFFDF6;
const NEZ: Couleur = 0x6B4550;

/// Une partie du corps : dessinée à part, entourée, puis collée.
fn couche(i: &mut Image, dessin: impl FnOnce(&mut Image)) {
    let mut c = Image::new(LARGE, HAUT);
    dessin(&mut c);
    c.contour_doux();
    i.coller(&c, 0, 0);
}

/// Dessine un personnage. Ses pieds sont en `PIEDS`.
pub fn dessiner(corps: &Corps, tenue: &Tenue, pose: Pose) -> Image {
    let mut i = Image::new(LARGE, HAUT);
    let p = Plan::new(pose);
    let peau = match corps {
        Corps::Bete(b) => b.poil,
        Corps::Humain(h) => PEAUX[h.peau as usize % PEAUX.len()],
    };
    // De l'arrière vers l'avant.
    if pose.vue != Vue::Dos {
        if let Corps::Bete(b) = corps {
            queue(&mut i, b, &p);
        }
    }
    if let Corps::Humain(h) = corps {
        cheveux_derriere(&mut i, h, &p);
    }
    if pose.vue == Vue::Cote {
        bras(&mut i, tenue, peau, &p, false);
    }
    jambes(&mut i, corps, tenue, peau, &p);
    buste(&mut i, corps, tenue, &p);
    match pose.vue {
        Vue::Dos => {
            bras(&mut i, tenue, peau, &p, false);
            bras(&mut i, tenue, peau, &p, true);
            if let Corps::Bete(b) = corps {
                queue(&mut i, b, &p);
            }
        }
        Vue::Face => {
            bras(&mut i, tenue, peau, &p, false);
            bras(&mut i, tenue, peau, &p, true);
        }
        Vue::Cote => {}
    }
    match corps {
        Corps::Bete(b) => tete_bete(&mut i, b, &p),
        Corps::Humain(h) => tete_humaine(&mut i, h, tenue.chapeau, &p),
    }
    chapeau(&mut i, tenue, corps, &p);
    if pose.vue == Vue::Cote || (pose.bras != Bras::Repos && pose.vue == Vue::Face) {
        bras(&mut i, tenue, peau, &p, true);
    }
    i
}

/// Un vêtement seul, pour la boutique : manches écartées.
pub fn habit(tenue: &Tenue) -> Image {
    let mut i = Image::new(LARGE, HAUT);
    let p = Plan::new(Pose::DEBOUT);
    let corps = Corps::Humain(Humain { peau: 0, coiffure: 0, cheveux: 0 });
    bras(&mut i, tenue, tenue.couleur, &p, false);
    bras(&mut i, tenue, tenue.couleur, &p, true);
    buste(&mut i, &corps, tenue, &p);
    i
}

/// Un chapeau seul.
pub fn coiffe(c: Chapeau) -> Image {
    let mut i = Image::new(LARGE, HAUT);
    let corps = Corps::Humain(Humain { peau: 0, coiffure: 0, cheveux: 0 });
    let tenue = Tenue { coupe: Coupe::Pull, couleur: 0, seconde: 0, chapeau: c };
    chapeau(&mut i, &tenue, &corps, &Plan::new(Pose::DEBOUT));
    i
}

/// Repères de la pose : milieu de la tête et du corps, balancement.
struct Plan {
    pose: Pose,
    /// Milieu de la tête.
    tx: f32,
    ty: f32,
    /// Milieu du corps.
    cx: f32,
    cy: f32,
    /// Balancement des pieds et des bras : -1, 0 ou 1.
    pas: i32,
    sol: i32,
}

impl Plan {
    fn new(pose: Pose) -> Plan {
        let saute = matches!(pose.pas, 0 | 2) as i32;
        let respire = (pose.pas == 5) as i32;
        let sol = PIEDS.1 - if pose.assis { 0 } else { saute };
        let bas = if pose.assis { 2 } else { 0 };
        Plan {
            pose,
            tx: 20.0 + if pose.vue == Vue::Cote { 1.0 } else { 0.0 },
            ty: (sol - 17 + bas + respire) as f32,
            cx: 20.0,
            cy: (sol - 6 + bas) as f32,
            pas: match pose.pas {
                0 => 1,
                2 => -1,
                _ => 0,
            },
            sol,
        }
    }
    fn cote(&self) -> bool {
        self.pose.vue == Vue::Cote
    }
    fn dos(&self) -> bool {
        self.pose.vue == Vue::Dos
    }
}

fn jambes(i: &mut Image, corps: &Corps, tenue: &Tenue, peau: Couleur, p: &Plan) {
    let humain = matches!(corps, Corps::Humain(_));
    let pied = if humain { 0xB07A62 } else { peau };
    let jambe = if humain && tenue.coupe != Coupe::Robe { 0x8391BF } else { peau };
    let t = tons(pied);
    let sol = PIEDS.1;
    couche(i, |i| {
        if p.pose.assis {
            // Les pieds dépassent devant.
            let xs: &[i32] = if p.cote() { &[24] } else { &[15, 21] };
            for x in xs {
                i.galet(*x, sol - 2, 4, 3, t[1]);
                i.point(x + 1, sol - 2, t[0]);
            }
            return;
        }
        if p.cote() {
            for (k, devant) in [(-1, false), (1, true)] {
                let x = 18 + p.pas * k * 2 + if p.pas == 0 { k } else { 0 };
                let y = sol - 3 - if p.pas * k < 0 { 1 } else { 0 };
                i.rect(x, y - 2, 3, 3, if devant { jambe } else { tons(jambe)[2] });
                i.galet(x, y + 1, 5, 3, if devant { t[1] } else { t[2] });
            }
        } else {
            for (k, x) in [(1, 15), (-1, 21)] {
                let y = sol - 3 - if p.pas * k > 0 { 2 } else { 0 };
                i.rect(x, y - 2, 4, 3, jambe);
                i.galet(x, y + 1, 4, 3, t[1]);
                i.point(x + 1, y + 1, t[0]);
            }
        }
    });
}

fn buste(i: &mut Image, corps: &Corps, tenue: &Tenue, p: &Plan) {
    let t = tons(tenue.couleur);
    let s = tons(tenue.seconde);
    let (cx, cy) = (p.cx, p.cy);
    let rx = if p.cote() { 5.0 } else { 6.0 };
    let clair = match corps {
        Corps::Bete(b) => b.clair,
        Corps::Humain(_) => 0xFFF6E8,
    };
    couche(i, |i| {
        let robe = tenue.coupe == Coupe::Robe || tenue.coupe == Coupe::Cire;
        i.forme(cx, cy, rx, 6.5, 2.6, |u, v, x, y| {
            let ton = ton(u, v);
            let rang = y - (cy as i32 - 6);
            Some(match tenue.coupe {
                Coupe::Raye if rang % 3 == 2 => s[ton.max(1)],
                Coupe::Salopette if rang < 6 && !((u.abs() < 0.62 && rang >= 5) || (u.abs() > 0.3 && u.abs() < 0.55)) => tons(clair)[ton],
                Coupe::Carreaux if (x + y) % 4 == 0 || (x - y).rem_euclid(4) == 0 => s[ton],
                _ => t[ton],
            })
        });
        if robe {
            // Le bas s'évase.
            let y = cy as i32 + 2;
            let (g, d) = if p.cote() { (15, 25) } else { (13, 27) };
            for k in 0..4 {
                for x in g + 1 - k / 2..d - 1 + k / 2 {
                    i.point(x, y + k, if x > d - 4 { t[2] } else if x < g + 3 { t[0] } else { t[1] });
                }
            }
            if tenue.coupe == Coupe::Robe {
                for x in g - 1..d + 1 {
                    i.sur(x, y + 3, s[1]);
                }
            }
        }
    });
    let (x, y) = (cx as i32, cy as i32);
    if !p.dos() {
        let devant = if p.cote() { 2 } else { 0 };
        match tenue.coupe {
            Coupe::Cire => {
                for k in 0..3 {
                    i.point(x + devant, y - 2 + k * 2 + 1, s[1]);
                }
            }
            Coupe::Tablier => {
                for j in 0..7 {
                    for k in -3 + devant..3 + devant {
                        if !(p.cote() && k > 3) {
                            i.point(x + k, y - 1 + j.min(5), if k == 2 + devant { s[2] } else { s[1] });
                        }
                    }
                }
            }
            Coupe::Coeur if !p.cote() => {
                for (dx, dy) in [(-2, 0), (-1, 0), (1, 0), (0, 0), (-2, 1), (-1, 1), (0, 1), (1, 1), (-1, 2), (0, 2)] {
                    i.point(x + dx, y + dy, s[1]);
                }
                i.point(x - 1, y - 1, t[1]);
            }
            _ => {}
        }
    }
    if tenue.coupe == Coupe::Echarpe {
        couche(i, |i| {
            let l = if p.cote() { 4 } else { 6 };
            i.galet(x - l, y - 6, l * 2, 4, s[1]);
            for k in -l + 1..l - 1 {
                i.point(x + k, y - 6, s[0]);
            }
            let bout = if p.dos() || p.cote() { -4 } else { 2 };
            i.rect(x + bout, y - 3, 3, 5, s[1]);
            i.rect(x + bout, y + 1, 3, 1, s[2]);
        });
    }
}

fn bras(i: &mut Image, tenue: &Tenue, peau: Couleur, p: &Plan, devant: bool) {
    let sans_manche = matches!(tenue.coupe, Coupe::Tablier | Coupe::Salopette | Coupe::Robe);
    let manche = if tenue.coupe == Coupe::Salopette { 0xFFF6E8 } else if sans_manche && tenue.coupe == Coupe::Tablier { peau } else { tenue.couleur };
    let (t, m) = (tons(manche), tons(peau));
    let y = p.cy as i32 - 4;
    couche(i, |i| {
        let trace = |i: &mut Image, a: (i32, i32), b: (i32, i32)| {
            i.ligne(a, b, t[1]);
            i.ligne((a.0 + 1, a.1), (b.0 + 1, b.1), t[1]);
            i.rect(b.0, b.1, 2, 2, m[1]);
        };
        if p.cote() {
            let x = 19;
            match p.pose.bras {
                Bras::Repos => {
                    let k = if devant { -p.pas } else { p.pas };
                    if devant || p.pas != 0 {
                        trace(i, (x, y + 1), (x + k * 3, y + 5 - k.abs()));
                    }
                }
                Bras::Devant => trace(i, (x + 1, y + 1), (x + 6, y + if devant { 2 } else { 1 })),
                Bras::Hourra => trace(i, (x + if devant { 0 } else { 2 }, y + 1), (x + if devant { -1 } else { 7 }, y - 7)),
                Bras::Coucou if devant => trace(i, (x + 2, y + 1), (x + 8, y - 5)),
                Bras::Coucou => {}
            }
            return;
        }
        let k = if devant { 1 } else { -1 };
        let x = if devant { 25 } else { 13 };
        match p.pose.bras {
            Bras::Hourra => trace(i, (x, y + 2), (x + k * 5, y - 5)),
            Bras::Coucou if devant => trace(i, (x, y + 2), (x + k * 5, y - 5)),
            Bras::Devant if !p.dos() => trace(i, (x, y + 1), (x - k * 3, y + 4)),
            _ => {
                let bouge = p.pas * k;
                trace(i, (x, y + 1), (x + if bouge == 0 { k.min(0).max(-1) + (k > 0) as i32 } else { 0 }, y + 5 - bouge.max(0)));
            }
        }
    });
}

// ---------- Têtes ----------

const RX: f32 = 9.5;
const RY: f32 = 8.0;

/// La boule de la tête, un peu carrée : c'est ce qui la rend moelleuse.
fn boule_tete(i: &mut Image, p: &Plan, c: Couleur) {
    let t = tons(c);
    // Le reflet reste discret : c'est un visage, pas une bille.
    let reflet = mele(c, t[0], 0.25);
    i.forme(p.tx, p.ty, RX, RY, 2.5, |u, v, _, _| Some([reflet, c, t[2]][ton(u, v * 0.96 + 0.04)]));
}

fn yeux(i: &mut Image, p: &Plan, fond: Couleur, ecart: i32, dy: i32) {
    let (x, y) = (p.tx as i32, p.ty as i32 + dy);
    // Sur un visage foncé, un trait plus sombre reste lisible.
    let vert = fond >> 8 & 255;
    let encre = if vert < 0x78 { 0x2C2030 } else { ENCRE };
    let mut oeil = |x: i32| match p.pose.yeux {
        Yeux::Ouverts => {
            i.rect(x, y, 2, 3, encre);
            i.point(x, y, BLANC);
        }
        Yeux::Clos => {
            i.point(x - 1, y + 1, encre);
            i.rect(x, y + 2, 2, 1, encre);
            i.point(x + 2, y + 1, encre);
        }
        Yeux::Joie => {
            i.point(x - 1, y + 2, encre);
            i.rect(x, y + 1, 2, 1, encre);
            i.point(x + 2, y + 2, encre);
        }
    };
    if p.cote() {
        oeil(x + 3);
    } else {
        oeil(x - ecart - 2);
        oeil(x + ecart);
    }
}

fn joues(i: &mut Image, p: &Plan, c: Couleur, dy: i32) {
    let (x, y) = (p.tx as i32, p.ty as i32 + dy);
    if p.cote() {
        i.rect(x, y, 3, 2, c);
    } else {
        i.rect(x - 8, y, 3, 2, c);
        i.rect(x + 5, y, 3, 2, c);
    }
}

fn tete_bete(i: &mut Image, b: &Bete, p: &Plan) {
    let t = tons(b.poil);
    let (tx, ty) = (p.tx, p.ty);
    let (x, y) = (tx as i32, ty as i32);
    oreilles(i, b, p, false);
    couche(i, |i| {
        boule_tete(i, p, b.poil);
        if b.oreilles == Oreilles::Grenouille {
            for k in if p.cote() { &[2.0f32][..] } else { &[-5.5, 5.5] } {
                i.boule(tx + k, ty - 7.0, 3.8, 3.8, t);
            }
        }
        if p.cote() && !b.bec && b.oreilles != Oreilles::Grenouille {
            // Le museau pointe.
            i.boule_carree(tx + 8.0, ty + 3.0, 3.6, 3.2, 2.2, tons(b.clair));
        }
    });
    if b.oreilles != Oreilles::Grenouille {
        oreilles(i, b, p, true);
    }
    if p.dos() {
        return;
    }
    match b.oreilles {
        Oreilles::Grenouille => {
            let xs: &[i32] = if p.cote() { &[x + 2] } else { &[x - 7, x + 4] };
            for &ox in xs {
                let oy = y - 9;
                match p.pose.yeux {
                    Yeux::Ouverts => {
                        i.galet(ox - 1, oy, 5, 5, BLANC);
                        i.rect(ox + 1, oy + 1, 2, 3, ENCRE);
                        i.point(ox + 1, oy + 1, BLANC);
                    }
                    Yeux::Clos => i.rect(ox - 1, oy + 3, 4, 1, ENCRE),
                    Yeux::Joie => {
                        i.rect(ox, oy + 2, 2, 1, ENCRE);
                        i.point(ox - 1, oy + 3, ENCRE);
                        i.point(ox + 2, oy + 3, ENCRE);
                    }
                }
            }
            // Le ventre clair remonte jusqu'au menton, et un grand sourire.
            i.forme(tx + if p.cote() { 3.0 } else { 0.0 }, ty + 4.6, if p.cote() { 5.6 } else { 7.0 }, 2.9, 2.2, |_, _, _, _| Some(b.clair));
            let (g, d) = if p.cote() { (x + 1, x + 8) } else { (x - 4, x + 3) };
            i.ligne((g, y + 3), (d, y + 3), ENCRE);
            i.point(g - 1, y + 2, ENCRE);
            if !p.cote() {
                i.point(d + 1, y + 2, ENCRE);
            }
            joues(i, p, b.joues, 1);
        }
        _ if b.bec => {
            // Disque clair autour des yeux.
            if p.cote() {
                i.boule_carree(tx + 4.0, ty + 1.5, 4.6, 5.0, 2.0, [b.clair; 3]);
            } else {
                i.boule_carree(tx - 4.0, ty + 1.0, 4.8, 5.0, 2.0, [b.clair; 3]);
                i.boule_carree(tx + 4.0, ty + 1.0, 4.8, 5.0, 2.0, [b.clair; 3]);
            }
            yeux(i, p, b.clair, 2, -1);
            joues(i, p, b.joues, 3);
            let bx = if p.cote() { x + 8 } else { x - 1 };
            let j = tons(b.detail);
            i.rect(bx, y + 2, 2, 2, j[1]);
            i.point(bx, y + 4, j[2]);
            if !p.cote() {
                i.point(bx + 1, y + 4, j[2]);
            } else {
                i.point(bx + 2, y + 3, j[2]);
            }
        }
        _ => {
            if b.oreilles == Oreilles::Renard && !p.cote() {
                // Les joues claires du renard.
                i.forme(tx - 5.0, ty + 4.0, 4.6, 3.8, 2.0, |_, _, _, _| Some(b.clair));
                i.forme(tx + 5.0, ty + 4.0, 4.6, 3.8, 2.0, |_, _, _, _| Some(b.clair));
            }
            if !p.cote() {
                i.forme(tx, ty + 4.0, 4.4, 3.1, 2.2, |_, _, _, _| Some(b.clair));
            }
            yeux(i, p, b.poil, 4, -1);
            joues(i, p, b.joues, 2);
            if p.cote() {
                i.rect(x + 10, y + 1, 2, 2, NEZ);
                i.point(x + 8, y + 5, NEZ);
                i.point(x + 9, y + 4, NEZ);
            } else {
                i.rect(x - 1, y + 2, 2, 1, NEZ);
                i.point(x - 1, y + 3, mele(NEZ, b.clair, 0.35));
                i.point(x, y + 3, mele(NEZ, b.clair, 0.35));
                if p.pose.yeux == Yeux::Joie {
                    i.rect(x - 1, y + 5, 2, 2, 0xE98A93);
                    i.point(x - 2, y + 4, NEZ);
                    i.point(x + 1, y + 4, NEZ);
                } else {
                    i.point(x - 2, y + 4, NEZ);
                    i.rect(x - 1, y + 5, 2, 1, NEZ);
                    i.point(x + 1, y + 4, NEZ);
                }
            }
            if matches!(b.oreilles, Oreilles::Chat | Oreilles::Loutre | Oreilles::Souris) && !p.cote() {
                // Moustaches.
                let m = mele(b.poil, ENCRE, 0.45);
                for k in [-1, 1] {
                    i.point(x + if k < 0 { -11 } else { 10 }, y + 3, m);
                    i.point(x + if k < 0 { -11 } else { 10 }, y + 5, m);
                }
            }
        }
    }
    // Marques du pelage.
    match b.oreilles {
        Oreilles::Chat if !p.cote() => {
            for k in [-2, 0, 2] {
                i.point(x + k, y - 6, t[2]);
                i.point(x + k, y - 7, t[2]);
            }
        }
        _ => {}
    }
}

/// `devant` : la passe d'après la tête ; ne sert qu'à la vue de côté et à la racine des oreilles.
fn oreilles(i: &mut Image, b: &Bete, p: &Plan, devant: bool) {
    let t = tons(b.poil);
    let (tx, ty) = (p.tx, p.ty);
    let (x, y) = (tx as i32, ty as i32);
    let dedans = if p.dos() { t[1] } else { b.detail };
    let bat = p.pas.abs();
    match b.oreilles {
        Oreilles::Lapin => {
            if devant {
                return;
            }
            couche(i, |i| {
                let xs: &[f32] = if p.cote() { &[-3.0, 1.0] } else { &[-4.5, 4.5] };
                for &k in xs {
                    i.boule_carree(tx + k, ty - 11.0 + bat as f32, 2.8, 7.5, 2.2, t);
                    i.forme(tx + k, ty - 10.5 + bat as f32, 1.1, 5.0, 2.0, |_, _, _, _| Some(dedans));
                }
            });
        }
        Oreilles::Ours | Oreilles::Loutre => {
            if devant {
                return;
            }
            let r = if b.oreilles == Oreilles::Ours { 3.6 } else { 2.6 };
            couche(i, |i| {
                let xs: &[f32] = if p.cote() { &[-4.0] } else { &[-7.0, 7.0] };
                for &k in xs {
                    let h = if b.oreilles == Oreilles::Ours { 6.6 } else { 5.6 };
                    i.boule(tx + k, ty - h, r, r, t);
                    i.ovale(tx + k, ty - h + 0.4, r - 1.7, r - 1.7, dedans);
                }
            });
        }
        Oreilles::Souris => {
            if devant {
                return;
            }
            couche(i, |i| {
                let xs: &[f32] = if p.cote() { &[-4.5] } else { &[-8.0, 8.0] };
                for &k in xs {
                    i.boule(tx + k, ty - 7.0, 5.2, 5.2, t);
                    i.ovale(tx + k, ty - 6.6, 3.2, 3.2, dedans);
                }
            });
        }
        Oreilles::Chat | Oreilles::Renard => {
            if devant {
                return;
            }
            let h = if b.oreilles == Oreilles::Renard { 9 } else { 8 };
            couche(i, |i| {
                let mut pointe = |bx: i32, vers: i32| {
                    for j in 0..h {
                        // Triangle : large en bas, qui penche vers l'extérieur.
                        let l = (j * 7 / h).max(1);
                        let px = bx + vers * (h - j) / 5;
                        for k in 0..l {
                            let gx = px - l / 2 + k;
                            let interieur = j > 2 && k > 0 && k < l - 1 && !p.dos();
                            let sombre = b.oreilles == Oreilles::Renard && j < 3;
                            i.point(gx, y - 6 - h + 2 + j, if sombre { mele(b.poil, ENCRE, 0.6) } else if interieur { dedans } else { t[1] });
                        }
                    }
                };
                if p.cote() {
                    pointe(x - 4, -1);
                } else {
                    pointe(x - 6, -1);
                    pointe(x + 6, 1);
                }
            });
        }
        Oreilles::Aigrettes => {
            if devant {
                return;
            }
            couche(i, |i| {
                let s = mele(b.poil, ENCRE, 0.25);
                let mut pointe = |bx: i32, k: i32| {
                    for j in 0..5 {
                        for m in 0..=j {
                            i.point(bx + k * (4 - j) + k * m - k * j / 2, y - 11 + j, if j < 2 { s } else { t[1] });
                        }
                    }
                };
                if p.cote() {
                    pointe(x - 3, -1);
                } else {
                    pointe(x - 5, -1);
                    pointe(x + 4, 1);
                }
            });
        }
        Oreilles::Grenouille => {}
    }
}

fn queue(i: &mut Image, b: &Bete, p: &Plan) {
    let t = tons(b.poil);
    let sol = p.sol;
    let bat = p.pas as f32;
    couche(i, |i| match (b.queue, p.pose.vue) {
        (Queue::Aucune, _) => {}
        (Queue::Pompon, Vue::Face) => {}
        (Queue::Pompon, Vue::Dos) => i.boule(20.0, sol as f32 - 4.5, 3.0, 3.0, tons(b.clair)),
        (Queue::Pompon, Vue::Cote) => i.boule(14.5, sol as f32 - 5.0, 2.6, 2.6, tons(b.clair)),
        (Queue::Fine, v) => {
            let (dx, sens) = if v == Vue::Cote { (14, -1) } else { (26, 1) };
            let pts = [(0, -4), (2, -5), (4, -7), (5, -9), (5, -11), (4, -13)];
            for w in pts.windows(2) {
                let f = |q: (i32, i32)| (dx + sens * q.0 + bat as i32, sol + q.1);
                i.ligne(f(w[0]), f(w[1]), t[1]);
                i.ligne((f(w[0]).0 + 1, f(w[0]).1), (f(w[1]).0 + 1, f(w[1]).1), t[1]);
            }
        }
        (Queue::Touffue, v) => {
            let (x, s) = if v == Vue::Cote { (11.0, -1.0) } else { (28.0, 1.0) };
            i.boule(x + bat * 0.5, sol as f32 - 6.0, 4.2, 4.0, t);
            i.boule(x + s * 2.0 + bat, sol as f32 - 10.5, 3.6, 4.6, t);
            i.boule(x + s * 2.5 + bat, sol as f32 - 14.5, 2.2, 2.6, tons(b.detail));
        }
        (Queue::Epaisse, v) => {
            let (x, s) = if v == Vue::Cote { (13.0, -1.0) } else { (27.0, 1.0) };
            i.boule(x, sol as f32 - 4.0, 3.4, 2.4, t);
            i.boule(x + s * 3.0, sol as f32 - 3.0 + bat * 0.5, 3.0, 1.9, t);
        }
    });
}

fn cheveux_derriere(i: &mut Image, h: &Humain, p: &Plan) {
    let c = CHEVEUX[h.cheveux as usize % CHEVEUX.len()];
    let t = tons(c);
    let (tx, ty) = (p.tx, p.ty);
    couche(i, |i| match h.coiffure {
        // Longs, au carré, couettes : la masse passe derrière les épaules.
        1 => i.boule_carree(tx - if p.cote() { 2.0 } else { 0.0 }, ty + 3.5, if p.cote() { 8.5 } else { 10.5 }, 11.0, 2.6, t),
        2 => i.boule_carree(tx - if p.cote() { 2.0 } else { 0.0 }, ty + 1.5, if p.cote() { 8.5 } else { 10.5 }, 9.0, 3.0, t),
        3 if !p.cote() => {
            i.boule(tx - 11.0, ty + 3.5, 3.4, 5.6, t);
            i.boule(tx + 11.0, ty + 3.5, 3.4, 5.6, t);
        }
        3 => i.boule(tx - 9.0, ty + 3.5, 3.4, 5.6, t),
        4 if p.cote() => i.boule(tx - 9.5, ty - 4.0, 4.0, 4.0, t),
        4 => i.boule(tx, ty - 9.0, 4.4, 4.0, t),
        7 => {
            for k in 0..7 {
                let a = k as f32 * 0.9 - 2.7;
                i.boule(tx - if p.cote() { 2.0 } else { 0.0 } + a.sin() * 9.5, ty - a.cos() * 8.0, 4.0, 4.0, t);
            }
        }
        _ => {}
    });
}

fn tete_humaine(i: &mut Image, h: &Humain, chapeau: Chapeau, p: &Plan) {
    let peau = PEAUX[h.peau as usize % PEAUX.len()];
    let t = tons(CHEVEUX[h.cheveux as usize % CHEVEUX.len()]);
    let (tx, ty) = (p.tx, p.ty);
    let (x, y) = (tx as i32, ty as i32);
    couche(i, |i| {
        boule_tete(i, p, peau);
        if !p.dos() && !p.cote() {
            i.rect(x - 11, y + 1, 2, 3, peau);
            i.rect(x + 9, y + 1, 2, 3, tons(peau)[2]);
        }
    });
    if !p.dos() {
        yeux(i, p, peau, 3, 0);
        joues(i, p, mele(peau, 0xF2777F, 0.38), 3);
        if p.cote() {
            i.point(x + 7, y + 5, NEZ);
        } else if p.pose.yeux == Yeux::Joie {
            i.rect(x - 1, y + 4, 2, 2, 0xE27A80);
        } else {
            i.rect(x - 1, y + 5, 2, 1, mele(peau, NEZ, 0.75));
        }
    }
    // La chevelure : une calotte, moins une fenêtre pour le visage.
    let grand = matches!(chapeau, Chapeau::Bonnet | Chapeau::Champignon | Chapeau::Grenouille);
    couche(i, |i| {
        let volume = if grand { 0.0 } else { 1.0 };
        i.forme(tx, ty - 1.0, RX + 0.8, RY + volume, 2.5, |u, v, px, py| {
            let (dx, dy) = (px - x, py - y);
            let visage = match (p.pose.vue, h.coiffure) {
                (Vue::Dos, 0 | 5 | 6) => dy > 4,
                (Vue::Dos, _) => dy > 7,
                (Vue::Cote, 0 | 5) => dx > 1 && dy > -2 - (dx > 4) as i32 || dy > 1 && dx > -3 || dy > 3,
                (Vue::Cote, _) => dx > 1 && dy > -2 - (dx > 4) as i32 || dy > 1 && dx > -1 || dy > 6,
                // Frange droite, mèche de côté, ou raie au milieu.
                (Vue::Face, 0) => dy > -2 + (dx > 2) as i32 - (dx > -4 && dx <= 0) as i32 && dx.abs() < 8 || dy > 1,
                (Vue::Face, 1) => dy > -5 + (dx.abs() * 2 / 3) && dx.abs() < 8 || dy > 6,
                (Vue::Face, 2) => dy > -2 && dx.abs() < 7 || dy > 6,
                (Vue::Face, 3) => dy > -4 + dx.abs() / 3 && dx.abs() < 8 || dy > 2,
                (Vue::Face, 4) => dy > -5 + dx.abs() / 2 && dx.abs() < 8 || dy > 0,
                (Vue::Face, 5) => dy > -4 && dx.abs() < 9 || dy > -1,
                (Vue::Face, 6) => dy > -3 + (dx + 8) / 5 && dx.abs() < 8 || dy > 3,
                (Vue::Face, _) => dy > -4 && dx.abs() < 8 || dy > 3,
            };
            if visage {
                return None;
            }
            // Une mèche claire, en arc, et l'ombre vers la nuque.
            let arc = (u + 0.1).hypot(v + 0.05);
            Some(if v < -0.25 && u < 0.35 && (0.62..0.80).contains(&arc) { t[0] } else if (u + 0.25).hypot(v + 0.45) > 1.0 { t[2] } else { t[1] })
        });
        match h.coiffure {
            // Épis.
            0 if !grand => {
                for (dx, dy) in [(-1, -10), (0, -11), (1, -11), (0, -10), (1, -10), (2, -10)] {
                    i.point(x + dx, y + dy, t[1]);
                }
            }
            5 if !grand => {
                for k in -3..=3 {
                    i.point(x + k * 3 - 1, y - 9 + k.abs() / 2, t[1]);
                    i.point(x + k * 3, y - 10 + k.abs() / 2, t[1]);
                    i.point(x + k * 3, y - 9 + k.abs() / 2, t[1]);
                }
            }
            _ => {}
        }
    });
    if h.coiffure == 3 && !p.dos() {
        // Élastiques des couettes.
        for k in if p.cote() { &[-7][..] } else { &[-10, 9] } {
            i.rect(x + k, y, 2, 2, 0xF79DB5);
        }
    }
}

// ---------- Chapeaux ----------

fn chapeau(i: &mut Image, tenue: &Tenue, corps: &Corps, p: &Plan) {
    let (tx, ty) = (p.tx, p.ty);
    let (x, y) = (tx as i32, ty as i32);
    // Chez les bêtes à grandes oreilles, le chapeau se pose entre elles.
    let etroit = if matches!(corps, Corps::Bete(_)) { 0.72 } else { 1.0 };
    match tenue.chapeau {
        Chapeau::Aucun => {}
        Chapeau::Paille => {
            let t = tons(0xF3D28C);
            couche(i, |i| {
                i.boule_carree(tx, ty - 5.0, 13.0 * etroit, 3.2, 2.2, t);
                i.boule_carree(tx, ty - 8.5, 7.5 * etroit, 4.8, 2.6, t);
            });
            let l = (7.0 * etroit) as i32;
            i.rect(x - l, y - 7, l * 2, 2, 0xF08C94);
        }
        Chapeau::Beret => couche(i, |i| {
            let t = tons(0xE27F7F);
            i.boule_carree(tx - 1.0, ty - 7.5, 9.5 * etroit, 4.0, 2.2, t);
            i.rect(x - 2, y - 13, 2, 2, t[1]);
        }),
        Chapeau::Bonnet => {
            let t = tons(0x8FB8E8);
            couche(i, |i| {
                i.boule_carree(tx, ty - 5.5, 10.0 * etroit, 6.0, 2.5, t);
                i.boule(tx, ty - 12.5, 3.0, 2.8, tons(0xFFFDF6));
            });
            couche(i, |i| i.galet(x - (10.5 * etroit) as i32, y - 5, (21.0 * etroit) as i32, 4, 0xFFF3DE));
            for k in (-9..9).step_by(3) {
                i.sur(x + (k as f32 * etroit) as i32, y - 4, 0xE9D9CB);
                i.sur(x + (k as f32 * etroit) as i32, y - 3, 0xE9D9CB);
            }
        }
        Chapeau::Fleurs => {
            let l = (9.0 * etroit) as i32;
            for (n, dx) in (-l..=l).step_by(3).enumerate() {
                let dy = -8 + (dx * dx) / (l * l / 4 + 8);
                let c = [0xFFB7C8, 0xFFFDF6, 0xFFE08A, 0xC9B7F5][n % 4];
                couche(i, |i| {
                    i.rect(x + dx - 1, y + dy, 3, 1, c);
                    i.rect(x + dx, y + dy - 1, 1, 3, c);
                });
                i.point(x + dx, y + dy, if n % 4 == 2 { 0xF08C94 } else { 0xF6C64F });
            }
        }
        Chapeau::Champignon => {
            let t = tons(0xE98083);
            couche(i, |i| {
                i.forme(tx, ty - 3.5, 13.0 * etroit, 11.0, 2.3, |u, v, _, _| {
                    (v < 0.0).then_some(if v > -0.18 { t[2] } else { t[ton(u, v * 1.4 + 0.4)] })
                });
            });
            for (dx, dy, r) in [(-6.0, -8.0, 1.9), (1.0, -10.5, 2.2), (7.0, -7.0, 1.7), (-1.0, -6.0, 1.3)] {
                i.ovale(tx + dx * etroit, ty + dy, r, r, 0xFFF6E8);
            }
        }
        Chapeau::Grenouille => {
            let t = tons(0xA6D98F);
            couche(i, |i| {
                i.forme(tx, ty - 2.5, 10.8 * etroit, 8.6, 2.5, |u, v, _, _| {
                    (v < 0.0).then_some(if v > -0.14 { t[2] } else { t[ton(u, v * 1.4 + 0.4)] })
                });
                for k in if p.cote() { &[1.0f32][..] } else { &[-5.0, 5.0] } {
                    i.boule(tx + k * etroit, ty - 11.0, 3.2, 3.2, t);
                }
            });
            if !p.dos() {
                for k in if p.cote() { &[1.0f32][..] } else { &[-5.0, 5.0] } {
                    i.rect((tx + k * etroit) as i32 - 1, y - 12, 2, 2, ENCRE);
                }
            }
        }
        Chapeau::Pomme => couche(i, |i| {
            i.boule(tx, ty - 11.0, 4.2, 3.8, tons(0xEF7D7D));
            i.rect(x, y - 17, 1, 3, 0x8B6353);
            i.rect(x + 1, y - 17, 3, 2, 0x9BD08A);
        }),
        Chapeau::Noeud => couche(i, |i| {
            let t = tons(0xF79DB5);
            let bx = if p.cote() { x - 3 } else { x + 4 };
            i.boule(bx as f32 - 3.0, ty - 8.0, 3.0, 2.6, t);
            i.boule(bx as f32 + 3.0, ty - 8.0, 3.0, 2.6, t);
            i.rect(bx - 1, y - 9, 2, 3, t[2]);
        }),
        Chapeau::Etoile => couche(i, |i| {
            for (j, (a, b)) in [(0, 0), (-1, 1), (-4, 4), (-3, 3), (-2, 2), (-3, 3), (-3, -2), (2, 3)].iter().enumerate() {
                let j = if j == 7 { 6 } else { j as i32 };
                i.rect(x + a, y - 16 + j, b - a + 1, 1, 0xFFDC7A);
            }
            i.rect(x - 1, y - 13, 1, 2, 0xFFF3C4);
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toile::VIDE;

    #[test]
    fn personnages_dans_leur_cadre() {
        let h = |coiffure| Corps::Humain(Humain { peau: 1, coiffure, cheveux: 2 });
        for coiffure in 0..NB_COIFFURES {
            for vue in [Vue::Face, Vue::Dos, Vue::Cote] {
                for bras in [Bras::Repos, Bras::Coucou, Bras::Hourra, Bras::Devant] {
                    for pas in 0..6 {
                        let tenue = Tenue { coupe: Coupe::Robe, couleur: 0xFFAAAA, seconde: 0xFFFFFF, chapeau: Chapeau::Champignon };
                        let i = dessiner(&h(coiffure), &tenue, Pose { vue, pas, yeux: Yeux::Ouverts, bras, assis: false });
                        for x in 0..LARGE {
                            assert_eq!((i.lire(x, 0), i.lire(x, HAUT - 1)), (VIDE, VIDE));
                        }
                    }
                }
            }
        }
    }
}
