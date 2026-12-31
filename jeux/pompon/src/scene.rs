//! Peint la vue : le ciel derrière les fenêtres, la pièce, le pompon, ce qui passe devant, puis la
//! lumière du moment.

use std::f32::consts::TAU;

use crate::decor::{Cotes, Decoration, Etat, Fond, Lieu, Zone, dresser};
use crate::maths::{entre, grain, lisse, suivre, trame};
use crate::meubles::*;
use crate::minijeux::{self, Cache, Chant, Chute, MiniJeu, PLUIE, Partie3};
use crate::monde::{Action, Genre, Monde, Prise};
use crate::objets::{ASSIETTE, POT, bouton, gouter, nommee, pot};
use crate::partie::Besoin;
use crate::pompon::{Allure, Bouche, Bras, PIEDS, Pose, Stade, Yeux, coquilles, dessiner, oeuf};
use crate::rendu::Cadre;
use crate::temps::{Meteo, Saison};
use crate::toile::{Couleur, ENCRE, Image, lueur, mele, plein, tons};

type Cle = (Cotes, Decoration, Etat);

pub struct Scene {
    fonds: [Option<(Cle, Fond)>; 5],
    lumiere: [f32; 3],
    nuit: f32,
    /// Obscurité de la chambre, lampe éteinte.
    noir: f32,
    baignoire: [Image; 2],
    lit: [Image; 2],
    table: Image,
    pomme: Image,
    eponge: Image,
    canard: Image,
    coussin: Image,
    arrosoir: Image,
    nuages: [Image; 3],
    cachettes: [Image; 3],
    signes: Signes,
    /// La vue monte quand un panneau s'ouvre en bas.
    pub monte: f32,
    pub vise: f32,
}

struct Signes {
    coeur: Image,
    etoile: Image,
    grosse: Image,
    note: Image,
    bulle: Image,
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}

impl Scene {
    pub fn new() -> Scene {
        Scene {
            fonds: Default::default(),
            lumiere: [1.0; 3],
            nuit: 0.0,
            noir: 0.0,
            baignoire: baignoire(),
            lit: lit(0xB8C8F5),
            table: table(),
            pomme: pomme(),
            eponge: eponge(),
            canard: canard(),
            coussin: coussin(),
            arrosoir: arrosoir(),
            nuages: [0, 1, 2].map(nuage),
            cachettes: [0, 1, 2].map(cachette),
            signes: Signes {
                coeur: nommee("Coeur").unwrap_or_default(),
                etoile: nommee("PetiteEtoile").unwrap_or_default(),
                grosse: nommee("Etoile").unwrap_or_default(),
                note: Image::depuis("..####\n..#..#\n..#..#\n.##.##\n###.##\n##....", |_| 0xE9688A),
                bulle: Image::depuis("..####..\n.#wwbb#.\n#ww..bb#\n#w....b#\n#b....b#\n#bb..bb#\n.#bbbb#.\n..####..", |c| if c == 'w' { 0xFFFFFF } else if c == 'b' { 0xD6EEFA } else { 0x9CC9E4 }),
            },
            monte: 0.0,
            vise: 0.0,
        }
    }

    fn cle(m: &Monde) -> Cle {
        let etat = Etat {
            saison: m.instant.saison,
            lampe: !m.dort(),
            courrier: m.partie.courrier < m.instant.jour,
            oeuf: m.partie.oeuf,
            portrait: (m.partie.moi().stade != Stade::Oeuf).then(|| Allure { stade: Stade::Bebe, chapeau: 0, ..m.partie.moi().allure() }),
        };
        (m.cotes, m.partie.deco, etat)
    }

    /// Le décor d'une pièce, refait seulement quand quelque chose y change.
    fn fond(&mut self, l: Lieu, m: &Monde) -> &Fond {
        let cle = Self::cle(m);
        let f = &mut self.fonds[l.rang()];
        if f.as_ref().is_none_or(|(c, _)| *c != cle) {
            *f = Some((cle, dresser(l, &cle.0, &cle.1, &cle.2)));
        }
        &f.as_ref().expect("décor dressé").1
    }

    pub fn zones(&mut self, m: &Monde) -> Vec<(Zone, [i32; 4])> {
        self.fond(m.lieu, m).zones.clone()
    }

    pub fn peindre(&mut self, m: &Monde, c: &mut Cadre, dt: f32) {
        self.monte = suivre(self.monte, self.vise, 8.0, dt);
        c.remplir(0xFFF6EE);
        c.cy = self.monte.round() as i32;
        if let Some(j) = &m.jeu {
            self.jeu(j, m, c);
            c.cx = 0;
            self.grains(m, c);
            self.eclairer(m, c, dt, false);
            return;
        }
        // Une pièce, ou deux pendant le passage.
        let mut pieces = Vec::new();
        match m.glisse {
            Some((de, _)) => {
                let sens = if m.lieu.rang() > de.rang() { 1.0 } else { -1.0 };
                let k = m.passage();
                pieces.push((de, (-sens * k * c.w as f32).round() as i32));
                pieces.push((m.lieu, (sens * (1.0 - k) * c.w as f32).round() as i32));
            }
            None => pieces.push((m.lieu, 0)),
        }
        for &(l, dx) in &pieces {
            c.cx = -dx;
            self.derriere(l, m, c);
        }
        c.cx = 0;
        self.pompon(m, c);
        for &(l, dx) in &pieces {
            c.cx = -dx;
            self.devant(l, m, c);
        }
        c.cx = 0;
        self.grains(m, c);
        self.pensee(m, c);
        if m.lieu == Lieu::Jardin && m.glisse.is_none() {
            self.temps_qu_il_fait(m, c);
        }
        self.eclairer(m, c, dt, m.lieu == Lieu::Jardin);
    }

    fn eclairer(&mut self, m: &Monde, c: &mut Cadre, dt: f32, dehors: bool) {
        let nuit = m.instant.nuit();
        let l = m.instant.lumiere(m.meteo);
        // Dedans, la lumière est plus douce, et les lampes prennent le relais.
        const VEILLEE: [f32; 3] = [1.05, 0.96, 0.85];
        // La pluie d'étoiles a sa propre nuit, toujours claire.
        let but = if m.jeu.as_ref().is_some_and(|j| j.rang == 0) { [0.90, 0.88, 1.0] } else if dehors { l } else { std::array::from_fn(|i| entre(1.0, l[i], 0.40) * entre(1.0, VEILLEE[i], nuit)) };
        let noir = if m.dort() && m.lieu == Lieu::Chambre { 1.0 } else { 0.0 };
        self.noir = suivre(self.noir, noir, 4.0, dt);
        for (i, v) in self.lumiere.iter_mut().enumerate() {
            *v = suivre(*v, entre(but[i], [0.60, 0.57, 0.80][i], self.noir), 7.0, dt);
        }
        self.nuit = nuit;
        // La nuit, une petite lueur suit le pompon partout.
        if self.noir < 0.5 && m.jeu.is_none() {
            let (x, y) = (m.cotes.cx + m.acteur.x as i32, m.cotes.sol - 24);
            c.lampe(x, y, 58.0, nuit * if dehors { 0.62 } else { 0.42 });
        }
        if self.noir > 0.05 {
            self.projections(m, c);
        }
        c.finir(self.lumiere, nuit.max(self.noir));
    }

    /// Lampes et fenêtre allumée : seulement quand il fait sombre.
    fn lampes(&self, f: &Fond, l: Lieu, m: &Monde, c: &mut Cadre) {
        let k = if l == Lieu::Jardin { m.instant.nuit() } else { m.instant.nuit().max(self.noir) };
        for (x, y, r, force) in &f.lampes {
            c.lampe(*x, *y, *r, force * k);
        }
    }

    // ---------- Le ciel ----------

    /// Le ciel dans un cadre. `jardin` : pas de collines, elles sont dans le décor.
    fn ciel(&self, m: &Monde, c: &mut Cadre, r: [i32; 4], jardin: bool) {
        let [x0, y0, w, h] = r;
        // Ne peint que ce qu'on voit.
        let (gauche, droite) = (x0.max(c.cx), (x0 + w).min(c.cx + c.w));
        if gauche >= droite {
            return;
        }
        let [haut, bas] = m.instant.ciel(m.meteo);
        let nuit = m.instant.nuit();
        let bandes: Vec<Couleur> = (0..=12).map(|n| lueur(mele(haut, bas, n as f32 / 12.0))).collect();
        for y in y0..y0 + h {
            let k = (y - y0) as f32 / h as f32 * 12.0;
            for x in gauche..droite {
                let n = (k + trame(x, y)).floor().min(12.0) as usize;
                c.point(x, y, bandes[n]);
            }
        }
        let dedans = |x: i32, y: i32| x >= x0 && y >= y0 && x < x0 + w && y < y0 + h;
        if nuit > 0.4 && matches!(m.meteo, Meteo::Soleil | Meteo::Nuages) {
            for n in 0..(w * h / 260).min(90) {
                let (x, y) = (x0 + (grain(n, 1, 77) * w as f32) as i32, y0 + (grain(n, 2, 77).powf(1.4) * h as f32 * 0.86) as i32);
                let vie = (m.t * (0.7 + grain(n, 3, 77) * 1.5) + n as f32).sin();
                if vie > -0.5 {
                    let t = lueur(mele(haut, 0xFFF6D8, (nuit - 0.4) * if vie > 0.4 { 1.6 } else { 0.9 }));
                    c.point(x, y, t);
                    if n % 7 == 0 && vie > 0.3 {
                        for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            if dedans(x + a, y + b) {
                                c.point(x + a, y + b, lueur(mele(haut, 0xFFF6D8, 0.45)));
                            }
                        }
                    }
                }
            }
        }
        // Soleil ou lune.
        let (k, haut_du_soleil) = m.instant.soleil();
        let astre = |c: &mut Cadre, cx: f32, cy: f32, r: f32, f: &dyn Fn(f32, f32) -> Option<Couleur>| {
            for y in (cy - r) as i32 - 1..=(cy + r) as i32 + 1 {
                for x in (cx - r) as i32 - 1..=(cx + r) as i32 + 1 {
                    if dedans(x, y) {
                        if let Some(t) = f((x as f32 + 0.5 - cx) / r, (y as f32 + 0.5 - cy) / r) {
                            c.point(x, y, lueur(t));
                        }
                    }
                }
            }
        };
        let rayon = if jardin { 13.0 } else { 9.0 };
        let voile = matches!(m.meteo, Meteo::Pluie | Meteo::Neige);
        if (0.0..=1.0).contains(&k) && !voile {
            let (x, y) = (x0 as f32 + w as f32 * (0.14 + k * 0.72), y0 as f32 + h as f32 * (0.80 - haut_du_soleil * if jardin { 0.42 } else { 0.55 }));
            astre(c, x, y, rayon + 3.0, &|u, v| (u.hypot(v) < 1.0).then(|| mele(mele(haut, bas, 0.4), 0xFFF3C0, 0.55)));
            astre(c, x, y, rayon, &|u, v| (u.hypot(v) < 1.0).then_some(if u.hypot(v) < 0.8 { 0xFFEFB0 } else { 0xFFE28C }));
        }
        if nuit > 0.5 && !voile {
            let (x, y) = (x0 as f32 + w as f32 * 0.70, y0 as f32 + h as f32 * if jardin { 0.40 } else { 0.24 });
            // La lune change un peu chaque jour.
            let phase = ((m.instant.jour as f32 + 6.0) % 29.5) / 29.5;
            astre(c, x, y, rayon, &|u, v| {
                let bord = (1.0 - v * v).max(0.0).sqrt();
                let eclaire = if phase < 0.5 { u > bord * (1.0 - phase * 4.0).clamp(-1.0, 0.9) } else { u < bord * (3.0 - phase * 4.0).clamp(-0.9, 1.0) };
                (u.hypot(v) < 1.0).then(|| if !eclaire { mele(haut, 0xFFF6D8, 0.14) } else if (u - 0.3).hypot(v + 0.2) < 0.22 || (u + 0.2).hypot(v - 0.35) < 0.16 { 0xF1DFB4 } else { 0xFFF3CC })
            });
        }
        // Nuages qui passent.
        let n = match m.meteo {
            Meteo::Soleil => 2,
            Meteo::Nuages => 4,
            _ => 5,
        } * if jardin { 1 + w / 220 } else { 1 };
        let large = w + 90;
        for k in 0..n {
            let i = &self.nuages[(k as usize * 2 + 1) % 3];
            let x = x0 - 80 + ((grain(k, 5, 9) + k as f32 / n as f32) * large as f32 + m.t * (1.6 + grain(k, 6, 9) * 2.6)).rem_euclid(large as f32) as i32;
            let y = y0 + if jardin { 60 } else { 3 } + (grain(k, 7, 9) * h as f32 * if jardin { 0.42 } else { 0.34 }) as i32;
            for (n, p) in i.px.iter().enumerate() {
                let (a, b) = (x + n as i32 % i.w, y + n as i32 / i.w);
                if *p != 0 && dedans(a, b) {
                    let clair = mele(mele(*p & 0xFFFFFF, bas, 0.18), mele(haut, 0x9A93CC, 0.6), nuit * 0.86);
                    c.point(a, b, lueur(clair));
                }
            }
        }
        if m.instant.reveillon() {
            self.artifice(m, c, r.map(|v| v as f32), &dedans);
        }
        if !jardin {
            // Une colline au loin, à la couleur de la saison et du moment.
            let v = verdure(m.instant.saison);
            let l = m.instant.lumiere(m.meteo);
            let teinte = |t: Couleur| lueur([16, 8, 0].iter().zip(l).fold(0, |a, (d, k)| a | ((((t >> d & 255) as f32) * k).min(255.0) as u32) << d));
            for x in gauche..droite {
                let u = (x - x0) as f32;
                let (a, b) = (h - 13 - ((u * 0.075 + 1.0).sin() * 5.0) as i32, h - 7 - ((u * 0.11 + 3.0).sin() * 3.0) as i32);
                for y in a..h {
                    c.point(x, y0 + y, teinte(if y < b { v.loin[0] } else { v.loin[1] }));
                }
            }
            self.chutes(m, c, r, 1.0);
        }
    }

    /// Pluie, neige, pétales ou feuilles, dans un cadre.
    fn chutes(&self, m: &Monde, c: &mut Cadre, r: [i32; 4], densite: f32) {
        let [x0, y0, w, h] = r;
        let n = |parmi: i32| (w * h / parmi) as f32 * densite;
        match m.meteo {
            Meteo::Pluie => {
                for k in 0..n(300) as i32 {
                    let v = 150.0 + grain(k, 1, 4) * 70.0;
                    let y = (grain(k, 2, 4) * h as f32 + m.t * v).rem_euclid(h as f32) as i32;
                    let x = (grain(k, 3, 4) * w as f32 - y as f32 * 0.12).rem_euclid(w as f32) as i32;
                    for d in 0..4 {
                        if y + d < h {
                            c.voiler(x0 + x, y0 + y + d, 0xE8F4FF, 0.55);
                        }
                    }
                }
            }
            Meteo::Neige => {
                for k in 0..n(230) as i32 {
                    let v = 9.0 + grain(k, 1, 4) * 12.0;
                    let y = (grain(k, 2, 4) * h as f32 + m.t * v).rem_euclid(h as f32);
                    let x = (grain(k, 3, 4) * w as f32 + (m.t * 0.7 + k as f32).sin() * 5.0).rem_euclid(w as f32) as i32;
                    c.point(x0 + x, y0 + y as i32, lueur(0xFFFFFF));
                    if k % 3 == 0 && x + 1 < w && y as i32 + 1 < h {
                        c.point(x0 + x + 1, y0 + y as i32, lueur(0xF1F5FD));
                        c.point(x0 + x, y0 + y as i32 + 1, lueur(0xF1F5FD));
                    }
                }
            }
            _ => {}
        }
    }

    /// Feux d'artifice du réveillon.
    fn artifice(&self, m: &Monde, c: &mut Cadre, r: [f32; 4], dedans: &dyn Fn(i32, i32) -> bool) {
        for k in 0..3 {
            let t = m.t / 2.4 + k as f32 / 3.0;
            let (n, p) = (t.floor() as i32, t.fract());
            let (x, y) = (r[0] + r[2] * (0.15 + 0.7 * grain(n, k, 41)), r[1] + r[3] * (0.12 + 0.34 * grain(n, k, 42)));
            let teinte = [0xFFD877, 0xF9A3B8, 0x9CE0F0, 0xC9B8F5, 0xA8E6B8][(grain(n, k, 43) * 5.0) as usize % 5];
            let grand = (r[3] * 0.18).clamp(12.0, 46.0);
            if p < 0.22 {
                let y = entre(r[1] + r[3], y, lisse(p / 0.22));
                for d in 0..3 {
                    if dedans(x as i32, y as i32 + d) {
                        c.point(x as i32, y as i32 + d, lueur(0xFFF3C0));
                    }
                }
                continue;
            }
            let q = (p - 0.22) / 0.78;
            for a in 0..18 {
                let (s, co) = (a as f32 * TAU / 18.0).sin_cos();
                for (part, taille) in [(1.0, 1), (0.6, 0)] {
                    let d = grand * part * (1.0 - (1.0 - q).powi(3));
                    if q > 0.6 && (a + (m.t * 14.0) as i32) % 3 == 0 {
                        continue;
                    }
                    let (px, py) = ((x + co * d) as i32, (y + s * d + q * q * 9.0) as i32);
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1)].into_iter().take(1 + taille * 2) {
                        if dedans(px + dx, py + dy) && q < 0.94 {
                            c.point(px + dx, py + dy, lueur(mele(teinte, 0xFFFFFF, if q < 0.3 { 0.5 } else { 0.1 })));
                        }
                    }
                }
            }
        }
    }

    // ---------- Les pièces ----------

    fn derriere(&mut self, l: Lieu, m: &Monde, c: &mut Cadre) {
        self.fond(l, m);
        let f = self.fonds[l.rang()].take().expect("décor dressé");
        for v in &f.1.vues {
            self.ciel(m, c, *v, l == Lieu::Jardin);
        }
        c.poser(&f.1.image, 0, 0);
        // Au-dessus et au-dessous quand la vue monte.
        for y in c.h..c.h + c.cy.max(0) {
            for x in 0..c.w {
                let k = f.1.image.lire(x, c.h - 1 - (y - c.h) % 40);
                c.point(x, y, k);
            }
        }
        self.lampes(&f.1, l, m, c);
        self.reflets(&f.1, l, m, c);
        self.fonds[l.rang()] = Some(f);
        let (cx, sol) = (m.cotes.cx, m.cotes.sol);
        match l {
            Lieu::Bain => {
                c.ombre(cx, sol + 11, 58.0, 5.0);
                self.pose_a(c, &self.baignoire[0], cx, sol + 12);
            }
            Lieu::Chambre => {
                let b = mobile(m.t);
                c.poser(&b, cx - 76 - b.w / 2 + 76 + 62, (m.cotes.mur - 238).max(2));
                c.ombre(cx, sol + 17, 58.0, 5.0);
                self.pose_a(c, &self.lit[0], cx, sol + 18);
                if !m.dort() {
                    self.pose_a(c, &self.lit[1], cx, sol + 18);
                }
            }
            Lieu::Jardin => self.copains(m, c),
            Lieu::Salon if m.oeuf() => self.pose_a(c, &self.coussin, cx, sol + 12),
            _ => {}
        }
    }

    fn pose_a(&self, c: &mut Cadre, i: &Image, cx: i32, base: i32) {
        c.poser(i, cx - i.w / 2, base - i.h + 1);
    }

    /// Un petit éclat glisse de temps en temps sur ce qu'on peut toucher.
    fn reflets(&self, f: &Fond, l: Lieu, m: &Monde, c: &mut Cadre) {
        if m.oeuf() || m.dort() {
            return;
        }
        for (n, (z, r)) in f.zones.iter().enumerate() {
            if matches!(z, Zone::Pot(_)) {
                continue;
            }
            let k = (m.t + n as f32 * 1.7 + l.rang() as f32) % 6.0;
            if k < 0.55 {
                let (x, y) = (r[0] + r[2] * 4 / 5, r[1] + r[3] / 5);
                self.eclat(c, x, y, if k < 0.15 || k > 0.4 { 1 } else { 3 });
            }
        }
    }

    fn eclat(&self, c: &mut Cadre, x: i32, y: i32, r: i32) {
        for d in -r..=r {
            let t = lueur(if d == 0 { 0xFFFFFF } else { 0xFFF6CE });
            c.point(x + d, y, t);
            c.point(x, y + d, t);
        }
    }

    fn copains(&self, m: &Monde, c: &mut Cadre) {
        let nuit = m.instant.nuit() > 0.8;
        let mut v: Vec<_> = m.copains.iter().collect();
        v.sort_by(|a, b| a.z.total_cmp(&b.z));
        for k in v {
            let p = &m.partie.pompons[k.qui.min(m.partie.pompons.len() - 1)];
            let (x, y) = (m.cotes.cx + k.x.round() as i32, m.cotes.sol + m.copain_y(k).round() as i32);
            c.ombre(x, y, 19.0, 3.4);
            let souffle = (m.t * if nuit { 1.4 } else { 2.2 } + k.qui as f32 * 1.3).sin() * 0.025;
            let (yeux, bouche, bras) = if k.joie > 0.0 { (Yeux::Joie, Bouche::Ouverte, Bras::Hourra) } else if nuit { (Yeux::Clos, Bouche::Petite, Bras::Repos) } else if (m.t + k.qui as f32 * 2.1) % 4.3 < 0.14 { (Yeux::Clos, Bouche::Sourire, Bras::Repos) } else { (Yeux::Ouverts, Bouche::Sourire, Bras::Repos) };
            let pose = Pose { etire: souffle + (k.vh * 0.0012).clamp(-0.1, 0.12) - if nuit { 0.09 } else { 0.0 }, yeux, bouche, bras, oreilles: (-k.vh * 0.004).clamp(-0.8, 0.8), regard: (((k.x * 0.1 + m.t * 0.4).sin()) * 0.8, 0.0), queue: (m.t * 2.6 + k.qui as f32).sin(), ..Pose::DEBOUT };
            c.poser(&dessiner(&p.allure(), &pose), x - PIEDS.0, y - PIEDS.1 - k.haut as i32);
        }
    }

    fn devant(&mut self, l: Lieu, m: &Monde, c: &mut Cadre) {
        let (cx, sol) = (m.cotes.cx, m.cotes.sol);
        match l {
            Lieu::Salon if !m.oeuf() => {
                let b = &m.ballon;
                let haut = (8.0 - b.y).max(0.0);
                c.ombre(cx + b.x as i32, sol + 9, (8.0 - haut * 0.04).max(3.0), 2.4);
                c.poser(&ballon(b.tour), cx + b.x.round() as i32 - 10, sol + b.y.round() as i32 - 18);
            }
            Lieu::Cuisine => {
                let (base, plat) = Monde::table();
                c.ombre(cx, sol + base - 1, 40.0, 4.0);
                self.pose_a(c, &self.table, cx, sol + base);
                if let Some(i) = m.bouchees() {
                    c.poser(&i, cx - ASSIETTE / 2, sol + plat - ASSIETTE + 1);
                }
                self.etal(m, c);
            }
            Lieu::Bain => {
                self.pose_a(c, &self.baignoire[1], cx, sol + 12);
                // Un bord de mousse, puis le canard qui flotte.
                for k in 0..13 {
                    let u = (k as f32 - 6.0) / 6.0;
                    let y = sol - 45 + 14 + ((1.0 - u * u).max(0.0).sqrt() * 8.0) as i32;
                    let r = 2.6 + grain(k, 2, 6) * 2.6;
                    bulle_de_mousse(c, cx as f32 + u * 50.0, y as f32 - 1.0 + (m.t * 1.3 + k as f32).sin(), r);
                }
                let saut = (m.canard / 0.7 * std::f32::consts::PI).sin().max(0.0) * 9.0;
                c.poser(&self.canard, cx + 34, sol - 55 + (m.t * 1.6).sin().round() as i32 - saut as i32);
                self.pose_c(c, &self.eponge, cx as f32 + m.eponge.0, sol as f32 + m.eponge.1);
                self.pose_c(c, &self.pomme, cx as f32 + m.pomme.0, sol as f32 + m.pomme.1);
            }
            Lieu::Chambre if m.dort() => self.pose_a(c, &self.lit[1], cx, sol + 18),
            Lieu::Jardin => self.pots(m, c),
            _ => {}
        }
    }

    fn pose_c(&self, c: &mut Cadre, i: &Image, x: f32, y: f32) {
        c.poser(i, x.round() as i32 - i.w / 2, y.round() as i32 - i.h / 2);
    }

    fn pots(&self, m: &Monde, c: &mut Cadre) {
        let (cx, sol) = (m.cotes.cx, m.cotes.sol);
        for (n, p) in m.partie.pots.iter().enumerate() {
            let x = cx + (n as i32 - 1) * 60;
            let vent = (m.t * 1.4 + n as f32 * 1.9).sin() * if p.mur() { 1.4 } else { 0.8 };
            let i = pot(p.graine.map(|g| (g, p.pousse)), p.humide > m.maintenant, vent);
            let saut = if p.mur() { ((m.t * 2.0 + n as f32).sin().max(0.0) * 2.0) as i32 } else { 0 };
            c.poser(&i, x - POT.0 / 2, sol + 52 - POT.1 - saut);
            if p.mur() && (m.t + n as f32 * 0.7) % 1.8 < 0.4 {
                self.eclat(c, x + 13, sol + 2, 2);
            }
            if p.graine.is_none() {
                // Un petit plus, pour dire qu'on peut y planter.
                let y = sol + 20 + (m.t * 2.2 + n as f32).sin().round() as i32;
                c.rect(x - 4, y - 1, 9, 3, 0xFFFDF6);
                c.rect(x - 1, y - 4, 3, 9, 0xFFFDF6);
                c.rect(x - 3, y, 7, 1, 0x86CB82);
                c.rect(x, y - 3, 1, 7, 0x86CB82);
            }
        }
        if let Some((n, t)) = m.arrose {
            let x = cx + (n as i32 - 1) * 60;
            let k = lisse(t / 0.35) * (1.0 - lisse((t - 1.2) / 0.3));
            let (ax, ay) = (x + 12, sol - 24 - ((1.0 - k) * 14.0) as i32);
            c.poser_avec(&self.arrosoir, ax, ay, |_| 0, |a, b| k > trame(a, b));
            if (0.35..1.25).contains(&t) {
                for d in 0..9 {
                    let q = (m.t * 2.6 + d as f32 / 9.0).fract();
                    let (gx, gy) = (ax + 4 - (q * 9.0) as i32 - (d % 3) * 2, ay + 10 + (q * q * 34.0) as i32);
                    c.rect(gx, gy, 1, 2, 0xB8E2F8);
                }
            }
        }
    }

    fn etal(&self, m: &Monde, c: &mut Cadre) {
        let (cx, y) = (m.cotes.cx, m.cotes.sol + m.etal_y() as i32);
        let v = m.plateau();
        let (avant, apres) = m.etal_pages();
        let demi = (v.last().map_or(0.0, |p| p.1) as i32 + 24).max(60) + if avant || apres { 14 } else { 0 };
        let demi = demi.min(c.w / 2 - 4);
        // La planche, avec son épaisseur.
        let bois = tons(0xF0C79C);
        for j in -6..19 {
            for i in -demi..=demi {
                let coin = i.abs() > demi - 3 && !(-4..=16).contains(&j) || i.abs() == demi && !(-2..=14).contains(&j);
                if !coin {
                    let bord = i.abs() == demi || j == -6 || j == 18 || (i.abs() > demi - 3 && !(-3..=15).contains(&j));
                    c.point(cx + i, y + j, if bord { mele(0xF0C79C, ENCRE, 0.74) } else if j > 12 { bois[2] } else if (i + j * 3).rem_euclid(37) < 9 && j % 4 == 0 { mele(bois[1], bois[2], 0.35) } else if j < -3 { bois[0] } else { bois[1] });
                }
            }
        }
        for (p, x) in v {
            let x = cx + x as i32;
            if m.prise == Prise::Plat(p) {
                continue;
            }
            c.ombre(x, y + 9, 9.0, 2.4);
            c.poser(&gouter(p), x - ASSIETTE / 2, y - 13);
            if let Some(n) = m.partie.reste(p) {
                nombre(c, n, x + 13, y + 8);
            }
        }
        for (oui, nom, x) in [(avant, "Gauche", cx - demi + 6), (apres, "Droite", cx + demi - 11)] {
            if let (true, Some(i)) = (oui, nommee(nom)) {
                c.poser(&i, x + ((m.t * 3.0).sin()) as i32, y - 1);
            }
        }
        if let Prise::Plat(p) = m.prise {
            c.poser(&gouter(p), cx + m.doigt.0 as i32 - ASSIETTE / 2, m.cotes.sol + m.doigt.1 as i32 - ASSIETTE + 2);
        }
    }

    // ---------- Le pompon ----------

    fn pompon(&self, m: &Monde, c: &mut Cadre) {
        let a = &m.acteur;
        let p = m.partie.moi();
        let (x, y) = (m.cotes.cx + a.x.round() as i32, m.cotes.sol + (a.y - a.haut).round() as i32);
        let coin = (x - PIEDS.0, y - PIEDS.1);
        let mut allure = p.allure();
        if p.stade == Stade::Oeuf {
            let t = if let Action::Eclot(t) = a.action { t } else { 0.0 };
            let fente = if t > 0.0 { 3 } else { (p.chaleur * 3.0) as u8 };
            // De temps en temps, ça bouge là-dedans.
            let remue = if (m.t % 4.2) < 0.5 { (m.t * 26.0).sin() * 2.2 } else { 0.0 };
            let penche = if t > 0.0 { (t * 42.0).sin() * (1.0 + t * 3.0) } else { a.penche + remue };
            if t > 0.9 {
                self.halo(c, x, y - 18, (t - 0.9) * 60.0, m.t);
            }
            c.poser(&oeuf(p.teinte, fente, penche, a.etire * 0.5), coin.0, coin.1 + 3);
            return;
        }
        if matches!(m.lieu, Lieu::Salon | Lieu::Cuisine | Lieu::Jardin) {
            let r = m.plan().rx * 0.86;
            c.ombre(x, m.cotes.sol, (r - a.haut * 0.12).max(6.0), 4.4);
        }
        let pose = m.pose();
        if let Action::Grandit(t, fait) = a.action {
            self.halo(c, x, y - 24, (t * 22.0).min(58.0) * (1.0 - lisse((t - 2.9) / 0.8)), m.t);
            if !fait {
                // L'ancienne et la nouvelle silhouette alternent, de plus en plus vite.
                let futur = if p.stade == Stade::Bebe { Stade::Petit } else { Stade::Grand };
                let suivant = t > 0.9 && ((t * t * 3.4) as i32) & 1 == 1;
                if suivant {
                    allure.stade = futur;
                    allure.forme = p.destin(m.partie.formes);
                }
                allure.chapeau = 0;
                let mut i = dessiner(&allure, &pose);
                let blanc = lisse((t - 0.2) / 0.7);
                i.teindre(|k, _, _| lueur(mele(k & 0xFFFFFF, 0xFFFBEA, blanc)));
                c.poser(&i, coin.0, coin.1);
                return;
            }
        }
        c.poser(&dessiner(&allure, &pose), coin.0, coin.1);
        // La mousse du bain.
        if !m.mousse.is_empty() {
            let q = m.plan();
            for s in &m.mousse {
                bulle_de_mousse(c, x as f32 + s.u * q.rx, y as f32 - q.ry + s.v * q.ry, s.r);
            }
        }
    }

    /// Des rayons doux, derrière lui.
    fn halo(&self, c: &mut Cadre, x: i32, y: i32, r: f32, t: f32) {
        if r < 2.0 {
            return;
        }
        for j in -(r as i32)..=r as i32 {
            for i in -(r as i32)..=r as i32 {
                let d = (i as f32).hypot(j as f32) / r;
                let rayon = ((j as f32).atan2(i as f32) * 5.0 + t * 1.6).sin();
                let k = (1.0 - d) * if rayon > 0.0 { 1.0 } else { 0.6 };
                if d < 1.0 && k > trame(x + i, y + j) * 0.8 {
                    c.voiler(x + i, y + j, 0xFFF6CE, 0.72);
                }
            }
        }
    }

    fn pensee(&self, m: &Monde, c: &mut Cadre) {
        let Some((b, t)) = m.envie else { return };
        let p = m.plan();
        let k = (lisse((5.0 - t) / 0.25) * lisse(t / 0.25)).clamp(0.0, 1.0);
        let (x, y) = (m.cotes.cx + (m.acteur.x + p.rx + 12.0) as i32, m.cotes.sol + (m.acteur.y - p.ry * 2.0 - 10.0) as i32 + (m.t * 2.0).sin().round() as i32);
        let mut i = Image::new(38, 40);
        let r = 13.0 * k;
        i.boule_carree(20.0, 15.0, r, r, 2.4, [0xFFFFFF, 0xFFFDF8, 0xF1E8F2]);
        i.ovale(8.0, 30.0, 3.4 * k, 3.0 * k, 0xFFFDF8);
        i.ovale(3.0, 36.0, 1.8 * k, 1.8 * k, 0xFFFDF8);
        i.contour(ENCRE);
        if k > 0.8 {
            let d = match b {
                Besoin::Ventre => bouton("cuisine", 1.0),
                Besoin::Propre => bouton("bain", 1.0),
                Besoin::Joie => bouton("salon", 1.0),
                Besoin::Repos => bouton("chambre", 1.0),
                Besoin::Calin => self.signes.coeur.clone(),
            };
            i.coller(&d, 20 - d.w / 2, 15 - d.h / 2);
        }
        c.poser(&i, x - 20, y - 15);
    }

    // ---------- Ce qui vole ----------

    fn grains(&self, m: &Monde, c: &mut Cadre) {
        let (cx, sol) = (m.cotes.cx, m.cotes.sol);
        for g in &m.grains {
            let (x, y) = (cx + g.x.round() as i32, sol + g.y.round() as i32);
            let k = g.age / g.duree;
            // Ce qui s'efface se clairseme, sans devenir transparent.
            let voir = |a: i32, b: i32| k < 0.7 || (1.0 - k) / 0.3 > trame(a, b);
            let mut poser = |i: &Image| c.poser_avec(i, x - i.w / 2, y - i.h / 2, |_| 0, voir);
            match g.genre {
                Genre::Coeur => poser(&self.signes.coeur),
                Genre::Etoile => poser(&self.signes.etoile),
                Genre::Note => poser(&self.signes.note),
                Genre::Bulle => {
                    if k < 0.93 {
                        poser(&self.signes.bulle);
                    } else {
                        self.eclat(c, x, y, 2);
                    }
                }
                Genre::Goutte => c.rect(x, y, 1, 3, 0xBFE8FA),
                Genre::Miette(t) => c.rect(x, y, 2, 2, t),
                Genre::Confetti(t) => {
                    let plat = ((g.age * 9.0 + g.duree * 20.0).sin() > 0.0) as i32;
                    if voir(x, y) {
                        c.rect(x, y, 2 + plat, 3 - plat, t);
                    }
                }
                Genre::Eclat => self.eclat(c, x, y, if (0.25..0.7).contains(&k) { 2 } else { 1 }),
                Genre::Zzz => {
                    let art = if k < 0.35 { "####\n..#.\n.#..\n####" } else { "######\n....#.\n...#..\n..#...\n.#....\n######" };
                    let mut i = Image::depuis(art, |_| lueur(0xF1EAFF));
                    i.contour(0x6F62A8);
                    c.poser_avec(&i, x, y, |_| 0, voir);
                }
                Genre::Vapeur => {
                    let r = 1.6 + k * 3.4;
                    for j in -4..=4 {
                        for i in -5..=5 {
                            if (i as f32).hypot(j as f32) < r && (1.0 - k) > trame(x + i, y + j) * 0.9 {
                                c.voiler(x + i, y + j, 0xFFFFFF, 0.6);
                            }
                        }
                    }
                }
                Genre::Poussiere => c.voiler(x, y, 0xFFFFFF, 0.5),
                Genre::Coquille(bas) => {
                    let i = &coquilles(m.partie.moi().teinte)[if bas { 0 } else { 1 }];
                    let y = if bas { y.min(sol + 4) } else { y };
                    c.poser_avec(i, x - PIEDS.0, y - PIEDS.1 + 3, |_| 0, voir);
                }
            }
        }
    }

    /// La veilleuse promène des étoiles sur les murs.
    fn projections(&self, m: &Monde, c: &mut Cadre) {
        let mur = m.cotes.mur;
        for n in 0..c.w / 9 {
            let x = (grain(n, 1, 55) * c.w as f32 + m.t * (1.0 + grain(n, 4, 55) * 1.6)).rem_euclid(c.w as f32) as i32;
            let y = (grain(n, 2, 55) * mur as f32 * 0.96) as i32;
            let vie = ((m.t * 0.6 + n as f32 * 1.9).sin() * 0.5 + 0.5) * self.noir;
            if vie < 0.2 {
                continue;
            }
            let t = [0xFFE9A8, 0xD6CBFF, 0xBFE4FF][(n % 3) as usize];
            let r = if n % 4 == 0 { 2 } else { 1 };
            for d in -r..=r {
                for (a, b) in [(d, 0), (0, d)] {
                    let k = vie * if d == 0 { 0.9 } else { 0.5 };
                    c.voiler(x + a, y + b, t, k);
                }
            }
        }
    }

    /// Au jardin : pluie, neige, pétales, feuilles, papillons ou lucioles.
    fn temps_qu_il_fait(&self, m: &Monde, c: &mut Cadre) {
        let plein_ecran = [0, 0, c.w, c.h + c.cy.max(0)];
        self.chutes(m, c, plein_ecran, 0.7);
        let calme = matches!(m.meteo, Meteo::Soleil | Meteo::Nuages);
        let nuit = m.instant.nuit();
        let (w, h) = (c.w as f32, c.h as f32);
        let teintes: Option<[Couleur; 3]> = match m.instant.saison {
            Saison::Printemps => Some([0xFFD3E0, 0xFFC0D3, 0xFFE9F0]),
            Saison::Automne => Some([0xF7B26A, 0xE98F5C, 0xFFD58A]),
            _ => None,
        };
        if let Some(t) = teintes {
            for k in 0..(c.w / 14) {
                let y = (grain(k, 1, 6) * h + m.t * (11.0 + grain(k, 2, 6) * 9.0)).rem_euclid(h);
                let x = (grain(k, 3, 6) * w + (m.t * 0.9 + k as f32 * 2.0).sin() * 12.0 + m.t * 6.0).rem_euclid(w);
                let plat = (m.t * 3.0 + k as f32).sin() > 0.0;
                c.rect(x as i32, y as i32, if plat { 3 } else { 2 }, if plat { 1 } else { 2 }, t[(k % 3) as usize]);
            }
        }
        if nuit > 0.5 && m.instant.saison != Saison::Hiver {
            for k in 0..(c.w / 13) {
                let vie = (m.t * (0.8 + grain(k, 1, 12)) + k as f32 * 2.4).sin();
                if vie > 0.0 && calme {
                    let x = grain(k, 2, 12) * w + (m.t * 0.35 + k as f32).sin() * 16.0;
                    let y = h * (0.46 + grain(k, 3, 12) * 0.42) + (m.t * 0.5 + k as f32 * 1.7).cos() * 9.0;
                    let (x, y) = (x as i32, y as i32);
                    c.lampe(x, y, 11.0, 0.5 * vie);
                    c.rect(x, y, 2, 2, lueur(if vie > 0.5 { 0xFFF9C4 } else { 0xE9E48A }));
                }
            }
        } else if calme && nuit < 0.2 && m.instant.saison != Saison::Hiver {
            for k in 0..3 {
                let t = m.t * 0.32 + k as f32 * 2.1;
                let (x, y) = (w * (0.5 + 0.42 * (t + k as f32).sin()), h * (0.60 + 0.10 * (t * 1.7).sin()) + (m.t * 5.0 + k as f32).sin() * 2.0);
                let (x, y) = (x as i32, y as i32);
                let teinte = [0xFFB3C6, 0xFFF0A8, 0xBFD8FF][k];
                if (m.t * 7.0 + k as f32).sin() > 0.0 {
                    for (dx, dy) in [(-3, -1), (-2, -2), (-2, -1), (-2, 0), (2, -2), (2, -1), (2, 0), (3, -1), (-1, -1), (1, -1), (-2, 1), (2, 1)] {
                        c.point(x + dx, y + dy, teinte);
                    }
                } else {
                    for (dx, dy) in [(-1, -2), (1, -2), (-1, -1), (1, -1), (-1, 0), (1, 0)] {
                        c.point(x + dx, y + dy, teinte);
                    }
                }
                c.rect(x, y - 1, 1, 3, ENCRE);
            }
        }
    }

    // ---------- Petits jeux ----------

    fn jeu(&mut self, j: &MiniJeu, m: &Monde, c: &mut Cadre) {
        let (cx, sol) = (m.cotes.cx, m.cotes.sol);
        let large = c.w as f32;
        match &j.etat {
            Partie3::Pluie { chutes, mouille, .. } => {
                self.nuit_etoilee(j, m, c);
                for (k, x, y, _) in chutes {
                    let (x, y) = (cx + *x as i32, sol + *y as i32);
                    match k {
                        Chute::Petite | Chute::Grosse => {
                            // Une traînée.
                            for d in 1..if *k == Chute::Grosse { 7 } else { 4 } {
                                c.voiler(x, y - 5 - d * 3, 0xFFF3C0, 0.5 - d as f32 * 0.06);
                                c.voiler(x, y - 6 - d * 3, 0xFFF3C0, 0.5 - d as f32 * 0.06);
                            }
                            let mut i = if *k == Chute::Grosse { veilleuse() } else { self.signes.grosse.clone() };
                            i.teindre(|t, _, _| lueur(t));
                            self.pose_c(c, &i, x as f32, y as f32);
                        }
                        Chute::Coeur => self.pose_c(c, &self.signes.coeur, x as f32, y as f32),
                        Chute::Nuage => {
                            let mut i = self.nuages[1].clone();
                            i.teindre(|t, _, _| mele(t, 0x8FA6D8, 0.42));
                            i.contour(0x5C639C);
                            let (a, b) = (i.w / 2, 9);
                            i.rect(a - 5, b, 2, 2, ENCRE);
                            i.rect(a + 3, b, 2, 2, ENCRE);
                            i.rect(a - 1, b + 3, 2, 1, ENCRE);
                            self.pose_c(c, &i, x as f32, y as f32);
                        }
                    }
                }
                let a = &m.acteur;
                let x = cx + j.x.round() as i32;
                c.ombre(x, sol, m.plan().rx * 0.86, 4.0);
                let mut pose = m.pose();
                pose.regard = (0.0, -0.8);
                if *mouille > 0.0 {
                    pose.oreilles = -1.0;
                }
                c.poser(&dessiner(&m.partie.moi().allure(), &pose), x - PIEDS.0, sol - PIEDS.1 - a.haut as i32);
            }
            Partie3::Chanson { air, etat, allume } => {
                self.derriere(Lieu::Salon, m, c);
                let a = &m.acteur;
                c.ombre(cx, sol, m.plan().rx * 0.86, 4.0);
                c.poser(&dessiner(&m.partie.moi().allure(), &m.pose()), cx - PIEDS.0, sol - PIEDS.1 - a.haut as i32);
                for n in 0..4 {
                    let x = cx + MiniJeu::colonne(n, 4, large) as i32;
                    let on = allume.is_some_and(|(k, _)| k == n);
                    let base = (m.cotes.bas + 14).min(sol + 92);
                    c.ombre(x, base - 1, 12.0, 3.0);
                    let balance = if matches!(etat, Chant::Repete(_)) { ((m.t * 3.0 + n as f32).sin() * 1.4) as i32 } else { 0 };
                    c.poser(&clochette(n, on), x - 22, base - 62 - balance - if on { 3 } else { 0 });
                }
                // Une perle par note, qui se remplit quand on la rejoue.
                let faits = match etat {
                    Chant::Repete(n) => *n,
                    Chant::Bravo(_) => air.len(),
                    _ => 0,
                };
                let y = sol - m.plan().ry as i32 * 2 - 40;
                for k in 0..air.len() {
                    let x = cx + ((k as f32 - (air.len() as f32 - 1.0) / 2.0) * 11.0) as i32;
                    let mut i = Image::new(9, 9);
                    i.boule(4.5, 4.5, 3.4, 3.4, if k < faits { tons(0xF58CA6) } else { tons(0xFFF6EE) });
                    i.contour(ENCRE);
                    c.poser(&i, x - 4, y);
                }
            }
            Partie3::Cache { etat, ou, places, .. } => {
                self.derriere(Lieu::Salon, m, c);
                let mut ordre = [0, 1, 2].map(|n| (n, minijeux::panier(places, etat, n, large)));
                ordre.sort_by(|a, b| a.1.1.total_cmp(&b.1.1));
                let visible = match etat {
                    Cache::Montre(t) => *t < 1.45,
                    Cache::Leve(..) => true,
                    _ => false,
                };
                let a = &m.acteur;
                if visible {
                    let x = cx + j.x.round() as i32;
                    c.ombre(x, sol, m.plan().rx * 0.86, 4.0);
                    c.poser(&dessiner(&m.partie.moi().allure(), &m.pose()), x - PIEDS.0, sol - PIEDS.1 - a.haut as i32);
                }
                for (n, (x, avance)) in ordre {
                    let leve = match etat {
                        // Le panier descend sur lui.
                        Cache::Montre(t) if n == *ou => (1.0 - lisse((t - 1.0) / 0.5)) * 92.0,
                        Cache::Leve(k, t) if n == *k => lisse(t / 0.3) * 86.0,
                        // Raté : le bon panier se soulève à son tour.
                        Cache::Leve(k, t) if n == *ou && k != ou => lisse((t - 0.6) / 0.3) * 86.0,
                        Cache::Cherche => (m.t * 3.0 + n as f32 * 1.4).sin().max(0.0) * 1.5,
                        _ => 0.0,
                    };
                    let (x, y) = (cx + x.round() as i32, sol + avance.round() as i32 + 3);
                    c.ombre(x, y, 27.0, 4.0);
                    self.pose_a(c, &self.cachettes[n], x, y - leve as i32);
                }
            }
        }
    }

    /// La colline d'où l'on regarde pleuvoir les étoiles. La lune traverse le ciel : à droite, c'est fini.
    fn nuit_etoilee(&self, j: &MiniJeu, m: &Monde, c: &mut Cadre) {
        let sol = m.cotes.sol;
        let bandes: Vec<Couleur> = (0..=12).map(|n| lueur(mele(0x4A4B8E, 0xF0B4CC, (n as f32 / 12.0).powf(1.5)))).collect();
        for y in 0..c.h {
            for x in 0..c.w {
                let k = y as f32 / (sol - 20) as f32 * 12.0;
                c.point(x, y, bandes[((k + trame(x, y)) as usize).min(12)]);
            }
        }
        for n in 0..c.w * c.h / 1300 {
            let (x, y) = ((grain(n, 1, 31) * c.w as f32) as i32, (grain(n, 2, 31).powf(1.3) * sol as f32 * 0.8) as i32);
            if (m.t * (0.8 + grain(n, 3, 31)) + n as f32).sin() > -0.4 {
                c.point(x, y, lueur(0xE9E2FF));
            }
        }
        let k = (j.t / PLUIE).min(1.0);
        let (lx, ly) = (c.w as f32 * (0.08 + 0.84 * k), sol as f32 * 0.42 - (k * std::f32::consts::PI).sin() * sol as f32 * 0.16);
        for y in -14..=14i32 {
            for x in -14..=14i32 {
                let d = (x as f32 + 0.5).hypot(y as f32 + 0.5);
                if d < 13.0 {
                    let creux = (x as f32 - 4.0).hypot(y as f32 + 3.0) < 3.0 || (x as f32 + 5.0).hypot(y as f32 - 4.0) < 2.2;
                    c.point(lx as i32 + x, ly as i32 + y, lueur(if d > 11.5 { 0xF3DDA6 } else if creux { 0xF1DDB0 } else { 0xFFF3CC }));
                }
            }
        }
        for (n, i) in self.nuages.iter().enumerate() {
            let x = ((n as f32 * 0.37 * c.w as f32 + m.t * (2.0 + n as f32)) % (c.w as f32 + 80.0)) as i32 - 70;
            for (p, t) in i.px.iter().enumerate() {
                if *t != 0 {
                    c.point(x + p as i32 % i.w, sol * (3 + n as i32) / 9 + p as i32 / i.w, lueur(mele(*t, 0xA99AD8, 0.62)));
                }
            }
        }
        for y in sol - 40..c.h + c.cy.max(0) {
            for x in 0..c.w {
                let u = (x - m.cotes.cx) as f32;
                let loin = sol as f32 - 26.0 - (u * 0.024 + 1.0).sin() * 9.0;
                let pres = sol as f32 - 9.0 + u * u * 0.0003;
                if y as f32 > pres {
                    let k = grain(x / 2, y / 2, 3);
                    c.point(x, y, lueur(if (y as f32) < pres + 2.0 { 0xA7CFA8 } else if k < 0.06 { 0x6FA08E } else if k > 0.95 { 0xA2CBA8 } else { 0x86B79C }));
                } else if y as f32 > loin {
                    c.point(x, y, lueur(0x8C93C4));
                }
            }
        }
        for n in 0..c.w / 12 {
            let (x, y) = ((grain(n, 1, 71) * c.w as f32) as i32, sol + 14 + (grain(n, 2, 71) * (c.h - sol - 20) as f32) as i32);
            let t = [0xFFFFFF, 0xFFC4D8, 0xFFE9A8][(n % 3) as usize];
            for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                c.point(x + a, y + b, lueur(t));
            }
            c.point(x, y, lueur(0xF7C877));
        }
    }
}

/// Une touffe de mousse : un rond blanc, bordé de bleu en bas.
fn bulle_de_mousse(c: &mut Cadre, x: f32, y: f32, r: f32) {
    for j in (y - r) as i32 - 1..=(y + r) as i32 + 1 {
        for i in (x - r) as i32 - 1..=(x + r) as i32 + 1 {
            let (u, v) = ((i as f32 + 0.5 - x) / r, (j as f32 + 0.5 - y) / r);
            let d = u.hypot(v);
            if d < 1.0 {
                c.point(i, j, if (u + 0.35).hypot(v + 0.4) < 0.28 { 0xFFFFFF } else if d > 0.74 && u + v > 0.2 { 0xBFDDF0 } else if d > 0.86 { 0xD9ECF7 } else { 0xF4FBFF });
            }
        }
    }
}

/// De tout petits chiffres, cernés de blanc, calés à droite.
fn nombre(c: &mut Cadre, n: u32, x: i32, y: i32) {
    const CHIFFRES: [&str; 10] = [
        "###\n#.#\n#.#\n#.#\n###",
        ".#.\n##.\n.#.\n.#.\n###",
        "###\n..#\n###\n#..\n###",
        "###\n..#\n.##\n..#\n###",
        "#.#\n#.#\n###\n..#\n..#",
        "###\n#..\n###\n..#\n###",
        "###\n#..\n###\n#.#\n###",
        "###\n..#\n..#\n.#.\n.#.",
        "###\n#.#\n###\n#.#\n###",
        "###\n#.#\n###\n..#\n###",
    ];
    let s = n.min(99).to_string();
    let w = s.len() as i32 * 4 + 1;
    let mut i = Image::new(w + 2, 9);
    for (k, d) in s.bytes().enumerate() {
        i.lettres(2 + k as i32 * 4, 2, CHIFFRES[(d - b'0') as usize], |_| ENCRE);
    }
    i.contour(0xFFFDF6);
    let avec = i.clone();
    for b in 0..i.h {
        for a in 0..i.w {
            // Les coins aussi, pour rester lisible sur le bois.
            if avec.lire(a, b) == 0 && [(1, 1), (-1, 1), (1, -1), (-1, -1)].iter().any(|(p, q)| avec.lire(a + p, b + q) == plein(ENCRE)) {
                i.point(a, b, 0xFFFDF6);
            }
        }
    }
    c.poser(&i, x - i.w, y - 1);
}
