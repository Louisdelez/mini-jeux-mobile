//! Dessin : mise en page, table (peinte une fois), billes en relief qui roulent
//! vraiment (sphères calculées pixel par pixel), queue et ligne de visée.

use std::f64::consts::{PI, TAU};

use crate::physique::{BANDES, EPAISSEUR_BANDE, LARGEUR, LIGNE_CASSE, LONGUEUR, MOUCHE, NB, POCHES, RAYON, V2, v2};
use crate::regles::Rng;
use wasm_bindgen::{Clamped, JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, CanvasWindingRule, Document, HtmlCanvasElement, ImageData};

/// Du nez des bandes au bord extérieur du cadre en bois.
const BORD: f64 = EPAISSEUR_BANDE + 0.055;
/// Colonne de la jauge et de l'effet, à droite (px).
const COLONNE: f64 = 52.0;

pub const COULEURS: [[u8; 3]; 9] = [
    [250, 246, 235],
    [247, 197, 24],
    [32, 84, 200],
    [218, 42, 42],
    [112, 50, 158],
    [245, 125, 32],
    [14, 122, 72],
    [132, 32, 46],
    [26, 26, 30],
];

/// Zone rectangulaire de l'écran (px).
#[derive(Clone, Copy, Debug, Default)]
pub struct Zone {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Place de la table à l'écran. En paysage, elle est couchée.
#[derive(Clone, Copy, Debug)]
pub struct Vue {
    pub w: f64,
    pub h: f64,
    pub dpr: f64,
    /// Pixels par mètre.
    pub k: f64,
    ox: f64,
    oy: f64,
    pub couchee: bool,
    pub jauge: Zone,
    /// Centre et rayon du bouton d'effet.
    pub effet: (f64, f64, f64),
}

impl Vue {
    pub fn nouvelle(w: f64, h: f64, dpr: f64) -> Self {
        let couchee = w > h * 1.15;
        let (l, t) = (LARGEUR + 2.0 * BORD, LONGUEUR + 2.0 * BORD);
        let (tw, th) = if couchee { (t, l) } else { (l, t) };
        let k = ((w - COLONNE - 6.0) / tw).min((h - 10.0) / th);
        let (pw, ph) = (tw * k, th * k);
        let gauche = ((w - COLONNE - pw) / 2.0).max(3.0);
        let haut = (h - ph) / 2.0;
        // La jauge reste collée à la table, même sur un écran large.
        let cx = gauche + pw + COLONNE / 2.0;
        let r = 21.0;
        let haut_jauge = haut + ph * 0.04;
        let bas_jauge = haut + ph - 2.0 * r - 18.0;
        Self {
            w,
            h,
            dpr,
            k,
            ox: gauche + BORD * k,
            oy: haut + BORD * k,
            couchee,
            jauge: Zone { x: cx - 17.0, y: haut_jauge, w: 34.0, h: (bas_jauge - haut_jauge).min(460.0) },
            effet: (cx, haut + ph - r - 4.0, r),
        }
    }

    pub fn ecran(&self, p: V2) -> (f64, f64) {
        let (x, y) = if self.couchee { (p.y, LARGEUR - p.x) } else { (p.x, p.y) };
        (self.ox + x * self.k, self.oy + y * self.k)
    }

    pub fn monde(&self, x: f64, y: f64) -> V2 {
        let (x, y) = ((x - self.ox) / self.k, (y - self.oy) / self.k);
        if self.couchee { v2(LARGEUR - y, x) } else { v2(x, y) }
    }

    /// Direction de l'écran → direction sur la table.
    fn direction(&self, x: f64, y: f64) -> V2 {
        if self.couchee { v2(-y, x) } else { v2(x, y) }
    }

    /// Le contexte dessine alors directement en mètres.
    fn poser(&self, ctx: &CanvasRenderingContext2d) {
        let (k, d) = (self.k * self.dpr, self.dpr);
        let _ = if self.couchee {
            ctx.set_transform(0.0, -k, k, 0.0, self.ox * d, (self.oy + LARGEUR * self.k) * d)
        } else {
            ctx.set_transform(k, 0.0, 0.0, k, self.ox * d, self.oy * d)
        };
    }

    /// Retour aux pixels de la page.
    pub fn a_plat(&self, ctx: &CanvasRenderingContext2d) {
        let _ = ctx.set_transform(self.dpr, 0.0, 0.0, self.dpr, 0.0, 0.0);
    }

    /// Épaisseur en mètres d'un trait de `px` pixels.
    fn trait_px(&self, px: f64) -> f64 {
        px / self.k
    }
}

fn css(c: [u8; 3], a: f64) -> String {
    format!("rgba({},{},{},{a})", c[0], c[1], c[2])
}

pub fn toile(doc: &Document, w: u32, h: u32) -> Result<(HtmlCanvasElement, CanvasRenderingContext2d), JsValue> {
    let c: HtmlCanvasElement = doc.create_element("canvas")?.dyn_into()?;
    c.set_width(w);
    c.set_height(h);
    let ctx = c.get_context("2d")?.ok_or("canvas 2d indisponible")?.dyn_into()?;
    Ok((c, ctx))
}

pub fn rond_rect(ctx: &CanvasRenderingContext2d, z: Zone, r: f64) {
    let (x, y, w, h) = (z.x, z.y, z.w, z.h);
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    ctx.begin_path();
    ctx.move_to(x + r, y);
    let _ = ctx.arc_to(x + w, y, x + w, y + h, r);
    let _ = ctx.arc_to(x + w, y + h, x, y + h, r);
    let _ = ctx.arc_to(x, y + h, x, y, r);
    let _ = ctx.arc_to(x, y, x + w, y, r);
    ctx.close_path();
}

fn disque(ctx: &CanvasRenderingContext2d, p: V2, r: f64) {
    ctx.begin_path();
    let _ = ctx.arc(p.x, p.y, r, 0.0, TAU);
}

fn sans_ombre(ctx: &CanvasRenderingContext2d) {
    ctx.set_shadow_color("rgba(0,0,0,0)");
    ctx.set_shadow_blur(0.0);
    ctx.set_shadow_offset_x(0.0);
    ctx.set_shadow_offset_y(0.0);
}

/// Peint la table vide. À refaire seulement quand l'écran change de taille.
pub fn peindre_table(ctx: &CanvasRenderingContext2d, vue: &Vue, rng: &mut Rng) {
    let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.clear_rect(0.0, 0.0, vue.w * vue.dpr, vue.h * vue.dpr);
    vue.poser(ctx);
    let zone = |m: f64| Zone { x: -m, y: -m, w: LARGEUR + 2.0 * m, h: LONGUEUR + 2.0 * m };
    let e = EPAISSEUR_BANDE;

    // Cadre en bois, avec ses veines.
    ctx.set_shadow_color("rgba(0,0,0,0.55)");
    ctx.set_shadow_blur(16.0 * vue.dpr);
    ctx.set_shadow_offset_y(5.0 * vue.dpr);
    ctx.set_fill_style_str("#6d3a1f");
    rond_rect(ctx, zone(BORD), 0.075);
    ctx.fill();
    sans_ombre(ctx);
    ctx.save();
    ctx.clip();
    for _ in 0..90 {
        let sombre = rng.reel() < 0.6;
        ctx.set_stroke_style_str(if sombre { "rgba(50,20,8,0.22)" } else { "rgba(230,160,100,0.13)" });
        ctx.set_line_width(0.001 + rng.reel() * 0.004);
        let le_long = rng.reel() < 0.68;
        let marge = -BORD + rng.reel() * (BORD - e);
        let cote = rng.reel() < 0.5;
        let (l, t) = if le_long { (LARGEUR, LONGUEUR) } else { (LONGUEUR, LARGEUR) };
        let m = if cote { marge } else { l - marge };
        let onde = (rng.reel() - 0.5) * 0.012;
        ctx.begin_path();
        for pas in 0..=8 {
            let s = -BORD + pas as f64 / 8.0 * (t + 2.0 * BORD);
            let d = m + (pas as f64 * 1.3).sin() * onde;
            if le_long { ctx.line_to(d, s) } else { ctx.line_to(s, d) }
        }
        ctx.stroke();
    }
    ctx.restore();
    ctx.set_stroke_style_str("rgba(255,205,150,0.35)");
    ctx.set_line_width(0.005);
    rond_rect(ctx, zone(BORD - 0.005), 0.07);
    ctx.stroke();

    // Repères de nacre.
    ctx.set_fill_style_str("#f4e8cd");
    let milieu = e + (BORD - e) / 2.0 + 0.001;
    for q in [0.25, 0.5, 0.75] {
        for y in [-milieu, LONGUEUR + milieu] {
            disque(ctx, v2(q, y), 0.0075);
            ctx.fill();
        }
        for y in [q, LONGUEUR - q] {
            for x in [-milieu, LARGEUR + milieu] {
                disque(ctx, v2(x, y), 0.0075);
                ctx.fill();
            }
        }
    }

    // Tapis, éclairé au centre.
    ctx.save();
    rond_rect(ctx, zone(e), 0.02);
    ctx.set_fill_style_str("#1f8d5e");
    ctx.fill();
    ctx.clip();
    if let Ok(g) = ctx.create_radial_gradient(0.5, 0.95, 0.1, 0.5, 1.0, 1.25) {
        let _ = g.add_color_stop(0.0, "rgba(190,255,205,0.20)");
        let _ = g.add_color_stop(0.55, "rgba(60,180,120,0.05)");
        let _ = g.add_color_stop(1.0, "rgba(0,30,25,0.42)");
        ctx.set_fill_style_canvas_gradient(&g);
        ctx.fill_rect(-e, -e, LARGEUR + 2.0 * e, LONGUEUR + 2.0 * e);
    }
    for i in 0..2600 {
        ctx.set_fill_style_str(if i % 2 == 0 { "rgba(255,255,255,0.045)" } else { "rgba(0,30,15,0.06)" });
        ctx.fill_rect(rng.reel() * LARGEUR, rng.reel() * LONGUEUR, 0.004, 0.004);
    }
    ctx.set_stroke_style_str("rgba(235,255,240,0.32)");
    ctx.set_line_width(vue.trait_px(1.2));
    ctx.begin_path();
    ctx.move_to(0.0, LIGNE_CASSE);
    ctx.line_to(LARGEUR, LIGNE_CASSE);
    ctx.stroke();
    ctx.set_fill_style_str("rgba(235,255,240,0.5)");
    disque(ctx, MOUCHE, 0.007);
    ctx.fill();

    // Bandes, avec leur ombre sur le tapis.
    for b in BANDES.iter() {
        ctx.set_shadow_color("rgba(0,25,15,0.55)");
        ctx.set_shadow_blur(0.02 * vue.k * vue.dpr);
        ctx.set_shadow_offset_x(0.006 * vue.k * vue.dpr);
        ctx.set_shadow_offset_y(0.010 * vue.k * vue.dpr);
        ctx.begin_path();
        ctx.move_to(b.a.x, b.a.y);
        for p in [b.b, b.fond_b, b.fond_a] {
            ctx.line_to(p.x, p.y);
        }
        ctx.close_path();
        ctx.set_fill_style_str("#17734b");
        ctx.fill();
        sans_ombre(ctx);
        ctx.set_stroke_style_str("#3fb583");
        ctx.set_line_width(0.0055);
        ctx.set_line_cap("round");
        ctx.begin_path();
        ctx.move_to(b.a.x, b.a.y);
        ctx.line_to(b.b.x, b.b.y);
        ctx.stroke();
    }
    ctx.restore();
    ctx.set_stroke_style_str("rgba(35,12,4,0.75)");
    ctx.set_line_width(0.006);
    rond_rect(ctx, zone(e), 0.02);
    ctx.stroke();

    // Poches : cerclage de laiton côté bois, puis le trou.
    for &(c, r) in &POCHES {
        ctx.save();
        ctx.begin_path();
        ctx.rect(-BORD, -BORD, LARGEUR + 2.0 * BORD, LONGUEUR + 2.0 * BORD);
        ctx.rect(0.0, 0.0, LARGEUR, LONGUEUR);
        ctx.clip_with_canvas_winding_rule(CanvasWindingRule::Evenodd);
        ctx.set_fill_style_str("#d9a94e");
        disque(ctx, c, r + 0.011);
        ctx.fill();
        ctx.set_stroke_style_str("#7c541c");
        ctx.set_line_width(0.003);
        ctx.stroke();
        ctx.restore();
        if let Ok(g) = ctx.create_radial_gradient(c.x, c.y + r * 0.2, r * 0.2, c.x, c.y, r) {
            let _ = g.add_color_stop(0.0, "#000000");
            let _ = g.add_color_stop(0.8, "#0b0807");
            let _ = g.add_color_stop(1.0, "#241812");
            ctx.set_fill_style_canvas_gradient(&g);
            disque(ctx, c, r);
            ctx.fill();
        }
    }
}

type Mat = [[f64; 3]; 3];

/// Rotation de vecteur `w` (axe × angle) appliquée à `m`.
fn tourner(m: &Mat, w: [f64; 3]) -> Mat {
    let a = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt();
    if a < 1e-9 {
        return *m;
    }
    let (x, y, z) = (w[0] / a, w[1] / a, w[2] / a);
    let (s, c) = a.sin_cos();
    let u = 1.0 - c;
    let r = [
        [c + x * x * u, x * y * u - z * s, x * z * u + y * s],
        [y * x * u + z * s, c + y * y * u, y * z * u - x * s],
        [z * x * u - y * s, z * y * u + x * s, c + z * z * u],
    ];
    std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| r[i][k] * m[k][j]).sum()))
}

const GLYPHE: usize = 64;

/// Les images des billes, recalculées seulement quand elles tournent.
pub struct Boules {
    toile: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    ombre: HtmlCanvasElement,
    ombre_ctx: CanvasRenderingContext2d,
    /// Côté d'une case et rayon d'une bille, en pixels réels.
    case: usize,
    rayon: f64,
    pixels: Vec<u8>,
    /// Encre des numéros 1 à 15 (0 à 255).
    glyphes: Vec<Vec<u8>>,
    orientation: [Mat; NB],
    sales: [bool; NB],
}

impl Boules {
    pub fn new(doc: &Document) -> Result<Self, JsValue> {
        // Les numéros, côte à côte sur une seule toile relue en une fois.
        let (_, g) = toile(doc, (GLYPHE * NB) as u32, GLYPHE as u32)?;
        let cote = GLYPHE as f64;
        g.set_text_align("center");
        g.set_text_baseline("middle");
        g.set_fill_style_str("#fff");
        g.fill_rect(0.0, 0.0, cote * NB as f64, cote);
        g.set_fill_style_str("#000");
        for n in 1..NB {
            let x = (n - 1) as f64 * cote;
            g.set_font(&format!("900 {}px system-ui, -apple-system, Arial, sans-serif", if n < 10 { 52 } else { 40 }));
            let _ = g.fill_text(&n.to_string(), x + cote / 2.0, cote * 0.53);
            // On distingue le 6 du 9, quel que soit leur sens.
            if n == 6 || n == 9 {
                g.fill_rect(x + cote * 0.32, cote * 0.86, cote * 0.36, cote * 0.07);
            }
        }
        let image = g.get_image_data(0.0, 0.0, cote * NB as f64, cote)?.data();
        let encre = |n: usize, k: usize| 255 - image[(k / GLYPHE * GLYPHE * NB + (n - 1) * GLYPHE + k % GLYPHE) * 4];
        let glyphes = (1..NB).map(|n| (0..GLYPHE * GLYPHE).map(|k| encre(n, k)).collect()).collect();
        let (toile_billes, ctx) = toile(doc, 1, 1)?;
        let (ombre, ombre_ctx) = toile(doc, 1, 1)?;
        let droit = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        Ok(Self {
            toile: toile_billes,
            ctx,
            ombre,
            ombre_ctx,
            case: 0,
            rayon: 0.0,
            pixels: Vec::new(),
            glyphes,
            orientation: [droit; NB],
            sales: [true; NB],
        })
    }

    pub fn redimensionner(&mut self, vue: &Vue) {
        self.rayon = RAYON * vue.k * vue.dpr;
        self.case = (2.0 * self.rayon).ceil() as usize + 4;
        self.toile.set_width((self.case * NB) as u32);
        self.toile.set_height(self.case as u32);
        self.pixels = vec![0; self.case * self.case * 4];
        self.sales = [true; NB];
        let cote = (self.rayon * 3.2).ceil();
        self.ombre.set_width(cote as u32);
        self.ombre.set_height(cote as u32);
        let m = cote / 2.0;
        if let Ok(g) = self.ombre_ctx.create_radial_gradient(m, m, self.rayon * 0.35, m, m, m) {
            let _ = g.add_color_stop(0.0, "rgba(0,20,12,0.62)");
            let _ = g.add_color_stop(0.45, "rgba(0,20,12,0.42)");
            let _ = g.add_color_stop(1.0, "rgba(0,20,12,0)");
            self.ombre_ctx.set_fill_style_canvas_gradient(&g);
            self.ombre_ctx.fill_rect(0.0, 0.0, cote, cote);
        }
    }

    /// Numéros vers le joueur, un peu de travers comme sur une vraie table.
    pub fn melanger(&mut self, vue: &Vue, rng: &mut Rng) {
        for m in &mut self.orientation {
            let bas = vue.direction(0.0, 1.0);
            // Colonnes : axes de la bille (x : numéro, y : bas du numéro).
            let face = [[0.0, bas.x, -bas.y], [0.0, bas.y, bas.x], [1.0, 0.0, 0.0]];
            let a = rng.reel() * TAU;
            let t = 0.2 + rng.reel() * 0.45;
            *m = tourner(&face, [a.cos() * t, a.sin() * t, (rng.reel() - 0.5) * 1.2]);
        }
        self.sales = [true; NB];
    }

    /// Fait tourner une bille selon son roulement et son effet pendant `dt`.
    pub fn rouler(&mut self, i: usize, r: V2, s: f64, dt: f64) {
        let k = dt / RAYON;
        let w = [-r.y * k, r.x * k, s * k];
        if w.iter().any(|c| c.abs() > 1e-6) {
            self.orientation[i] = tourner(&self.orientation[i], w);
            self.sales[i] = true;
        }
    }

    fn peindre(&mut self, i: usize, vue: &Vue) {
        let (n, r) = (self.case, self.rayon);
        let c = n as f64 / 2.0;
        let m = self.orientation[i];
        let fond = COULEURS[if i > 8 { i - 8 } else { i }].map(f64::from);
        let creme = COULEURS[0].map(f64::from);
        let lisse = 1.3 / r;
        // 0 → 1 quand `x` passe zéro, sur une largeur d'environ un pixel.
        let seuil = |x: f64| (x / lisse + 0.5).clamp(0.0, 1.0);
        let lumiere = [-0.42, -0.56, 0.714];
        let reflet = [-0.227, -0.302, 0.926];
        for py in 0..n {
            for px in 0..n {
                let (x, y) = ((px as f64 + 0.5 - c) / r, (py as f64 + 0.5 - c) / r);
                let d = x.hypot(y);
                let couvre = ((1.0 - d) * r + 0.5).clamp(0.0, 1.0);
                let o = (py * n + px) * 4;
                if couvre <= 0.0 {
                    self.pixels[o + 3] = 0;
                    continue;
                }
                let z = (1.0 - d * d).max(0.0).sqrt();
                let w = vue.direction(x, y);
                let w = [w.x, w.y, z];
                let l: [f64; 3] = std::array::from_fn(|j| (0..3).map(|k| m[k][j] * w[k]).sum());
                // Couleur de la peinture à cet endroit de la bille.
                let mut teinte = fond;
                let mut meler = |autre: [f64; 3], part: f64| {
                    teinte = std::array::from_fn(|k| teinte[k] + (autre[k] - teinte[k]) * part);
                };
                if i == 0 {
                    // Six points rouges : on voit la blanche tourner.
                    let axe = l.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
                    meler([214.0, 40.0, 40.0], seuil(0.13 - (1.0 - axe * axe).max(0.0).sqrt()));
                } else {
                    if i > 8 {
                        meler(creme, seuil(l[1].abs() - 0.58));
                    }
                    let bord = l[1].hypot(l[2]);
                    meler(creme, seuil(0.47 - bord));
                    if bord < 0.4 {
                        let (u, v) = (-l[0].signum() * l[2], l[1]);
                        let pos = |t: f64| ((t / 0.42 * 0.5 + 0.5) * GLYPHE as f64 - 0.5).clamp(0.0, GLYPHE as f64 - 1.001);
                        let (gx, gy) = (pos(u), pos(v));
                        let (ix, iy) = (gx as usize, gy as usize);
                        let (fx, fy) = (gx - ix as f64, gy - iy as f64);
                        let g = &self.glyphes[i - 1];
                        let e = |a: usize, b: usize| g[b * GLYPHE + a] as f64 / 255.0;
                        let encre = (e(ix, iy) * (1.0 - fx) + e(ix + 1, iy) * fx) * (1.0 - fy)
                            + (e(ix, iy + 1) * (1.0 - fx) + e(ix + 1, iy + 1) * fx) * fy;
                        meler([22.0, 20.0, 24.0], encre);
                    }
                }
                let clair = (x * lumiere[0] + y * lumiere[1] + z * lumiere[2]).max(0.0);
                let ombre = (0.40 + 0.72 * clair) * (0.80 + 0.20 * z);
                let brille = (x * reflet[0] + y * reflet[1] + z * reflet[2]).max(0.0).powi(70) * 0.85;
                // Le vert du tapis se reflète sous la bille.
                let tapis = (1.0 - z) * (0.5 + 0.5 * y).max(0.0) * 0.22;
                for (k, vert) in [20.0, 110.0, 70.0].into_iter().enumerate() {
                    let base = teinte[k] * ombre;
                    let v = base + (vert - base) * tapis;
                    self.pixels[o + k] = (v + (255.0 - v) * brille).clamp(0.0, 255.0) as u8;
                }
                self.pixels[o + 3] = (couvre * 255.0) as u8;
            }
        }
        if let Ok(image) = ImageData::new_with_u8_clamped_array_and_sh(Clamped(&self.pixels), n as u32, n as u32) {
            let _ = self.ctx.put_image_data(&image, (i * n) as f64, 0.0);
        }
        self.sales[i] = false;
    }

    pub fn dessiner_ombre(&self, ctx: &CanvasRenderingContext2d, vue: &Vue, p: V2) {
        let (x, y) = vue.ecran(p);
        let t = self.ombre.width() as f64 / vue.dpr;
        let r = self.rayon / vue.dpr;
        let _ = ctx.draw_image_with_html_canvas_element_and_dw_and_dh(&self.ombre, x + r * 0.28 - t / 2.0, y + r * 0.42 - t / 2.0, t, t);
    }

    /// Dessine la bille `i` (contexte à plat), à l'échelle voulue.
    pub fn dessiner(&mut self, ctx: &CanvasRenderingContext2d, vue: &Vue, i: usize, p: V2, echelle: f64) {
        if self.sales[i] {
            self.peindre(i, vue);
        }
        let (x, y) = vue.ecran(p);
        let n = self.case as f64;
        let t = n / vue.dpr * echelle;
        let _ = ctx.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
            &self.toile, i as f64 * n, 0.0, n, n, x - t / 2.0, y - t / 2.0, t, t,
        );
    }
}

/// Ce que montre la ligne de visée.
pub struct Guide {
    pub depart: V2,
    pub arrivee: V2,
    /// Direction de la bille touchée, puis de la blanche (longueurs selon la force transmise).
    pub bille: Option<(V2, V2)>,
    pub blanche: V2,
    pub permis: bool,
}

pub fn dessiner_guide(ctx: &CanvasRenderingContext2d, vue: &Vue, g: &Guide) {
    vue.poser(ctx);
    let dir = (g.arrivee - g.depart).unite();
    let ligne = |a: V2, b: V2| {
        ctx.begin_path();
        ctx.move_to(a.x, a.y);
        ctx.line_to(b.x, b.y);
        ctx.stroke();
    };
    ctx.set_line_cap("round");
    ctx.set_line_width(vue.trait_px(1.6));
    ctx.set_stroke_style_str("rgba(255,255,255,0.85)");
    if (g.arrivee - g.depart).norme() > 2.2 * RAYON {
        ligne(g.depart + dir * (RAYON * 1.2), g.arrivee - dir * RAYON);
    }
    // Blanche fantôme au point de contact.
    let couleur = if g.permis { "rgba(255,255,255,0.9)" } else { "rgba(255,92,80,0.95)" };
    ctx.set_stroke_style_str(couleur);
    disque(ctx, g.arrivee, RAYON);
    ctx.stroke();
    if !g.permis {
        let d = RAYON * 0.45;
        ligne(g.arrivee + v2(-d, -d), g.arrivee + v2(d, d));
        ligne(g.arrivee + v2(-d, d), g.arrivee + v2(d, -d));
    }
    if let Some((p, d)) = g.bille {
        ctx.set_line_width(vue.trait_px(2.2));
        ligne(p + d.unite() * (RAYON * 1.15), p + d.unite() * (RAYON * 1.15) + d);
    }
    if g.blanche.norme() > 0.01 {
        ctx.set_line_width(vue.trait_px(1.4));
        ctx.set_stroke_style_str("rgba(255,255,255,0.5)");
        ligne(g.arrivee + g.blanche.unite() * RAYON, g.arrivee + g.blanche.unite() * RAYON + g.blanche);
    }
    vue.a_plat(ctx);
}

/// Queue de billard derrière la blanche, reculée de `recul` mètres.
pub fn dessiner_queue(ctx: &CanvasRenderingContext2d, vue: &Vue, p: V2, angle: f64, recul: f64) {
    let ombre = vue.direction(0.010, 0.022);
    for (decalage, est_ombre) in [(ombre, true), (V2::default(), false)] {
        vue.poser(ctx);
        let _ = ctx.translate(p.x + decalage.x, p.y + decalage.y);
        let _ = ctx.rotate(angle + PI);
        let x0 = RAYON + 0.010 + recul;
        let troncon = |a: f64, b: f64, couleur: &str| {
            let demi = |t: f64| 0.0075 + 0.0085 * t / 1.3;
            ctx.set_fill_style_str(couleur);
            ctx.begin_path();
            ctx.move_to(x0 + a, -demi(a));
            ctx.line_to(x0 + b, -demi(b));
            ctx.line_to(x0 + b, demi(b));
            ctx.line_to(x0 + a, demi(a));
            ctx.close_path();
            ctx.fill();
        };
        if est_ombre {
            troncon(0.0, 1.3, "rgba(0,20,12,0.28)");
            continue;
        }
        troncon(0.0, 0.012, "#3f7fc4");
        troncon(0.012, 0.045, "#f7f2e4");
        troncon(0.045, 0.80, "#e3b778");
        troncon(0.80, 0.83, "#f7f2e4");
        troncon(0.83, 1.16, "#3b1a22");
        troncon(1.16, 1.18, "#d9a94e");
        troncon(1.18, 1.3, "#1d1013");
        // Reflet le long du bois.
        ctx.set_fill_style_str("rgba(255,255,255,0.28)");
        ctx.fill_rect(x0 + 0.05, -0.0045, 1.2, 0.003);
    }
    vue.a_plat(ctx);
}

/// Cercle où la blanche doit s'arrêter (entraînement).
pub fn zone(ctx: &CanvasRenderingContext2d, vue: &Vue, c: V2, r: f64) {
    let (x, y) = vue.ecran(c);
    ctx.set_fill_style_str("rgba(255,210,63,0.20)");
    ctx.begin_path();
    let _ = ctx.arc(x, y, r * vue.k, 0.0, TAU);
    ctx.fill();
    ctx.set_stroke_style_str("rgba(255,226,120,0.9)");
    ctx.set_line_width(2.0);
    ctx.stroke();
}

/// Anneau autour d'une bille (billes à viser, blanche à placer).
pub fn anneau(ctx: &CanvasRenderingContext2d, vue: &Vue, p: V2, r: f64, couleur: &str, epaisseur: f64) {
    let (x, y) = vue.ecran(p);
    ctx.set_stroke_style_str(couleur);
    ctx.set_line_width(epaisseur);
    ctx.begin_path();
    let _ = ctx.arc(x, y, r * vue.k, 0.0, TAU);
    ctx.stroke();
}

/// Quatre flèches autour de la blanche : elle peut être déplacée.
pub fn fleches(ctx: &CanvasRenderingContext2d, vue: &Vue, p: V2, battement: f64) {
    let (x, y) = vue.ecran(p);
    let d = RAYON * vue.k + 9.0 + 2.5 * battement;
    ctx.set_fill_style_str("#ffd23f");
    ctx.set_stroke_style_str("rgba(40,20,10,0.6)");
    ctx.set_line_width(1.0);
    for q in 0..4 {
        let (s, c) = (q as f64 * PI / 2.0).sin_cos();
        let point = |u: f64, v: f64| (x + c * u - s * v, y + s * u + c * v);
        ctx.begin_path();
        for (u, v) in [(d + 7.0, 0.0), (d, -5.5), (d, 5.5)] {
            let (a, b) = point(u, v);
            ctx.line_to(a, b);
        }
        ctx.close_path();
        ctx.fill();
        ctx.stroke();
    }
}

/// Jauge de puissance : on tire la queue vers le bas, on relâche pour jouer.
pub fn dessiner_jauge(ctx: &CanvasRenderingContext2d, vue: &Vue, puissance: f64, active: bool) {
    let z = vue.jauge;
    ctx.set_global_alpha(if active { 1.0 } else { 0.4 });
    ctx.set_fill_style_str("rgba(20,8,14,0.6)");
    rond_rect(ctx, z, z.w / 2.0);
    ctx.fill();
    ctx.save();
    ctx.clip();
    let course = z.h - 30.0;
    let y = z.y + puissance * course;
    if puissance > 0.0 {
        let g = ctx.create_linear_gradient(0.0, z.y, 0.0, z.y + z.h);
        let _ = g.add_color_stop(0.0, "#4fc36b");
        let _ = g.add_color_stop(0.5, "#ffd23f");
        let _ = g.add_color_stop(1.0, "#ef4136");
        ctx.set_fill_style_canvas_gradient(&g);
        ctx.fill_rect(z.x, z.y, z.w, y - z.y + 14.0);
    }
    // Queue miniature.
    let cx = z.x + z.w / 2.0;
    for (haut, bas, l, couleur) in [
        (0.0, 5.0, 3.4, "#3f7fc4"),
        (5.0, 15.0, 3.8, "#f7f2e4"),
        (15.0, z.h * 0.6, 4.6, "#e3b778"),
        (z.h * 0.6, z.h * 1.5, 6.0, "#3b1a22"),
    ] {
        ctx.set_fill_style_str(couleur);
        ctx.fill_rect(cx - l, y + 12.0 + haut, 2.0 * l, bas - haut);
    }
    ctx.restore();
    ctx.set_stroke_style_str("rgba(255,240,215,0.55)");
    ctx.set_line_width(1.5);
    rond_rect(ctx, z, z.w / 2.0);
    ctx.stroke();
    ctx.set_stroke_style_str("rgba(255,240,215,0.4)");
    for q in 1..4 {
        let t = z.y + 14.0 + course * q as f64 / 4.0;
        ctx.begin_path();
        ctx.move_to(z.x + 3.0, t);
        ctx.line_to(z.x + 8.0, t);
        ctx.move_to(z.x + z.w - 8.0, t);
        ctx.line_to(z.x + z.w - 3.0, t);
        ctx.stroke();
    }
    ctx.set_global_alpha(1.0);
}

/// Bouton d'effet : la blanche et l'endroit où la queue la frappe.
pub fn dessiner_bouton_effet(ctx: &CanvasRenderingContext2d, vue: &Vue, effet: V2, actif: bool) {
    let (x, y, r) = vue.effet;
    ctx.set_global_alpha(if actif { 1.0 } else { 0.4 });
    let cercle = |x: f64, y: f64, r: f64| {
        ctx.begin_path();
        let _ = ctx.arc(x, y, r, 0.0, TAU);
    };
    if let Ok(g) = ctx.create_radial_gradient(x - r * 0.35, y - r * 0.4, r * 0.1, x, y, r) {
        let _ = g.add_color_stop(0.0, "#ffffff");
        let _ = g.add_color_stop(0.7, "#efe7d6");
        let _ = g.add_color_stop(1.0, "#b7a98f");
        ctx.set_fill_style_canvas_gradient(&g);
        cercle(x, y, r);
        ctx.fill();
    }
    ctx.set_fill_style_str("#d62828");
    cercle(x + effet.x * r * 0.6, y - effet.y * r * 0.6, r * 0.2);
    ctx.fill();
    ctx.set_global_alpha(1.0);
}

pub struct Confetti {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub rot: f64,
    pub vrot: f64,
    pub taille: f64,
    pub couleur: usize,
}

impl Confetti {
    pub fn dessiner(&self, ctx: &CanvasRenderingContext2d, vue: &Vue) {
        let _ = ctx.translate(self.x, self.y);
        let _ = ctx.rotate(self.rot);
        let _ = ctx.scale(1.0, (self.rot * 1.7).cos().abs().max(0.15));
        ctx.set_fill_style_str(&css(COULEURS[self.couleur], 1.0));
        ctx.fill_rect(-self.taille / 2.0, -self.taille / 3.0, self.taille, self.taille * 0.66);
        vue.a_plat(ctx);
    }
}
