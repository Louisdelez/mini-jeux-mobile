//! Dessin sur le canvas : disposition des flacons, flacons inclinables avec
//! un liquide qui reste horizontal (et ballotte), filet de versement soumis à
//! la gravité, bouchons, étagères et particules (étincelles, gouttes, bulles).

use std::f64::consts::TAU;
use web_sys::CanvasRenderingContext2d;

/// Couleurs des potions (RVB).
pub const COULEURS: [[u8; 3]; 12] = [
    [232, 52, 63],   // rouge
    [255, 146, 28],  // orange
    [255, 214, 51],  // jaune
    [46, 196, 92],   // vert
    [38, 120, 240],  // bleu
    [151, 62, 230],  // violet
    [255, 92, 170],  // rose
    [28, 205, 214],  // turquoise
    [137, 84, 52],   // brun
    [168, 232, 72],  // vert pomme
    [40, 44, 160],   // indigo
    [238, 240, 246], // blanc nacré
];

pub fn couleur(c: u8) -> [u8; 3] {
    COULEURS[c as usize % COULEURS.len()]
}

pub fn rgba(c: [u8; 3], facteur: f64, alpha: f64) -> String {
    let m = |v: u8| -> u8 {
        let v = v as f64;
        let r = if facteur >= 1.0 { v + (255.0 - v) * (facteur - 1.0) } else { v * facteur };
        r.clamp(0.0, 255.0) as u8
    };
    format!("rgba({},{},{},{:.3})", m(c[0]), m(c[1]), m(c[2]), alpha)
}

/// Proportions d'un flacon (hauteur = RATIO × largeur).
pub const RATIO: f64 = 2.85;

#[derive(Clone, Copy, Debug)]
pub struct Geo {
    pub w: f64,
    pub h: f64,
}

impl Geo {
    pub fn col_w(&self) -> f64 {
        self.w * 0.56
    }
    pub fn col_h(&self) -> f64 {
        self.h * 0.11
    }
    pub fn epaule(&self) -> f64 {
        self.h * 0.21
    }
    /// Hauteur (locale) du liquide quand le flacon est plein : le haut du
    /// corps droit, pour que toutes les doses aient la même hauteur.
    pub fn haut_liquide(&self) -> f64 {
        self.epaule()
    }
    pub fn rayon_bas(&self) -> f64 {
        self.w * 0.34
    }
    /// Aire d'une dose.
    pub fn aire_dose(&self, capacite: usize) -> f64 {
        self.w * (self.h - self.haut_liquide()) / capacite as f64
    }
    /// Gravité et vitesse de sortie du liquide (px/s², px/s), à l'échelle du flacon.
    pub fn gravite(&self) -> f64 {
        self.h * 26.0
    }
    pub fn vitesse_sortie(&self) -> f64 {
        self.h * 1.1
    }
    /// Temps de chute libre sur `d` pixels depuis le goulot.
    pub fn temps_chute(&self, d: f64) -> f64 {
        let (v0, g) = (self.vitesse_sortie(), self.gravite());
        (-v0 + (v0 * v0 + 2.0 * g * d.max(0.0)).sqrt()) / g
    }
    pub fn distance_chute(&self, t: f64) -> f64 {
        let t = t.max(0.0);
        self.vitesse_sortie() * t + 0.5 * self.gravite() * t * t
    }
}

/// Position d'un flacon : point central du goulot (en px CSS) et angle.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub mx: f64,
    pub my: f64,
    pub angle: f64,
}

impl Pose {
    /// Coordonnées locales (origine coin haut-gauche du flacon) → écran.
    pub fn vers_ecran(&self, g: Geo, lx: f64, ly: f64) -> (f64, f64) {
        let (s, c) = self.angle.sin_cos();
        let x = lx - g.w / 2.0;
        (self.mx + x * c - ly * s, self.my + x * s + ly * c)
    }

    /// Bord du goulot le plus bas quand le flacon penche (côté du versement).
    pub fn levre(&self, g: Geo) -> (f64, f64) {
        let cote = if self.angle >= 0.0 { 1.0 } else { -1.0 };
        self.vers_ecran(g, g.w / 2.0 + cote * g.col_w() / 2.0, 0.0)
    }
}

pub struct Disposition {
    pub geo: Geo,
    /// (centre x, haut y) de chaque flacon au repos.
    pub places: Vec<(f64, f64)>,
    /// (x début, x fin, y) de chaque étagère.
    pub etageres: Vec<(f64, f64, f64)>,
    pub cellule_w: f64,
}

pub fn disposer(n: usize, largeur: f64, hauteur: f64) -> Disposition {
    let marge = 10.0;
    let lw = (largeur - 2.0 * marge).max(50.0);
    let lh = (hauteur - 2.0 * marge).max(50.0);
    let n = n.max(1);

    let mut meilleur = (0.0, 1usize);
    for rangs in 1..=n {
        let cols = n.div_ceil(rangs);
        let cw = lw / cols as f64;
        let ch = lh / rangs as f64;
        let bw = (cw * 0.74).min(ch * 0.74 / RATIO).min(88.0);
        if bw > meilleur.0 + 0.5 {
            meilleur = (bw, rangs);
        }
    }
    let (bw, rangs) = meilleur;
    let geo = Geo { w: bw, h: bw * RATIO };
    let cols = n.div_ceil(rangs);
    let cw = (lw / cols as f64).min(bw * 1.7);
    let ch = (lh / rangs as f64).min(geo.h * 1.42);
    let y0 = marge + (lh - ch * rangs as f64) / 2.0;

    let mut places = Vec::with_capacity(n);
    let mut etageres = Vec::with_capacity(rangs);
    let base = n / rangs;
    let reste = n % rangs;
    for r in 0..rangs {
        let k = base + usize::from(r < reste);
        let largeur_rang = k as f64 * cw;
        let x0 = marge + (lw - largeur_rang) / 2.0;
        // Le flacon est calé en bas de sa cellule pour laisser la place de le soulever.
        let haut = y0 + r as f64 * ch + ch - geo.h - ch * 0.09;
        for j in 0..k {
            places.push((x0 + (j as f64 + 0.5) * cw, haut));
        }
        etageres.push((x0 + cw * 0.06, x0 + largeur_rang - cw * 0.06, haut + geo.h));
    }
    Disposition { geo, places, etageres, cellule_w: cw }
}

// ---------------------------------------------------------------------------
// Géométrie du liquide
// ---------------------------------------------------------------------------

fn quad(p0: (f64, f64), c: (f64, f64), p1: (f64, f64), t: f64) -> (f64, f64) {
    let u = 1.0 - t;
    (u * u * p0.0 + 2.0 * u * t * c.0 + t * t * p1.0, u * u * p0.1 + 2.0 * u * t * c.1 + t * t * p1.1)
}

/// Intérieur du flacon (repère local) : goulot, épaules, corps. Le fond est
/// carré pour que les doses gardent toutes la même hauteur.
pub fn polygone_liquide(g: Geo) -> Vec<(f64, f64)> {
    let (w, h) = (g.w, g.h);
    let cg = (w - g.col_w()) / 2.0;
    let cd = (w + g.col_w()) / 2.0;
    let mut p = vec![(cg, 0.0), (cg, g.col_h())];
    for k in 1..4 {
        p.push(quad((cg, g.col_h()), (0.0, g.col_h()), (0.0, g.epaule()), k as f64 / 4.0));
    }
    p.extend([(0.0, g.epaule()), (0.0, h), (w, h), (w, g.epaule())]);
    for k in 1..4 {
        p.push(quad((w, g.epaule()), (w, g.col_h()), (cd, g.col_h()), k as f64 / 4.0));
    }
    p.extend([(cd, g.col_h()), (cd, 0.0)]);
    p
}

pub fn polygone_ecran(g: Geo, pose: Pose) -> Vec<(f64, f64)> {
    polygone_liquide(g).iter().map(|&(x, y)| pose.vers_ecran(g, x, y)).collect()
}

/// Aire d'un polygone située sous l'horizontale `y` (y vers le bas).
fn aire_sous(poly: &[(f64, f64)], y: f64) -> f64 {
    let mut pts: Vec<(f64, f64)> = Vec::with_capacity(poly.len() + 4);
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        let a_dedans = a.1 >= y;
        let b_dedans = b.1 >= y;
        if a_dedans {
            pts.push(a);
        }
        if a_dedans != b_dedans {
            let t = (y - a.1) / (b.1 - a.1);
            pts.push((a.0 + t * (b.0 - a.0), y));
        }
    }
    let mut s = 0.0;
    for i in 0..pts.len() {
        let (x1, y1) = pts[i];
        let (x2, y2) = pts[(i + 1) % pts.len()];
        s += x1 * y2 - x2 * y1;
    }
    s.abs() / 2.0
}

/// Hauteur écran de la surface d'un volume `v` dans le polygone.
pub fn niveau_pour_volume(poly: &[(f64, f64)], v: f64) -> f64 {
    let ymin = poly.iter().map(|p| p.1).fold(f64::MAX, f64::min);
    let ymax = poly.iter().map(|p| p.1).fold(f64::MIN, f64::max);
    if v <= 0.0 {
        return ymax;
    }
    let (mut lo, mut hi) = (ymin, ymax);
    for _ in 0..30 {
        let mid = (lo + hi) / 2.0;
        if aire_sous(poly, mid) > v {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}

/// Étendue horizontale du polygone à la hauteur `y`.
fn etendue_a(poly: &[(f64, f64)], y: f64) -> Option<(f64, f64)> {
    let mut xs: Vec<f64> = Vec::new();
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        if (a.1 - y) * (b.1 - y) <= 0.0 && (a.1 - b.1).abs() > 1e-9 {
            let t = (y - a.1) / (b.1 - a.1);
            xs.push(a.0 + t * (b.0 - a.0));
        }
    }
    let min = xs.iter().copied().fold(f64::MAX, f64::min);
    let max = xs.iter().copied().fold(f64::MIN, f64::max);
    (min <= max).then_some((min, max))
}

/// Inclinaison (valeur absolue, en radians) à partir de laquelle `doses`
/// de liquide atteignent le bord du goulot et commencent à couler.
pub fn angle_seuil(g: Geo, capacite: usize, doses: f64) -> f64 {
    let local = polygone_liquide(g);
    let v = doses.max(0.06) * g.aire_dose(capacite);
    let ecart = |a: f64| -> f64 {
        let p = Pose { mx: 0.0, my: 0.0, angle: a };
        let poly: Vec<(f64, f64)> = local.iter().map(|&(x, y)| p.vers_ecran(g, x, y)).collect();
        p.levre(g).1 - niveau_pour_volume(&poly, v)
    };
    if ecart(0.0) >= 0.0 {
        return 0.0;
    }
    let (mut lo, mut hi) = (0.0, 2.5);
    if ecart(hi) < 0.0 {
        return hi;
    }
    for _ in 0..26 {
        let mid = (lo + hi) / 2.0;
        if ecart(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}

// ---------------------------------------------------------------------------
// Dessin
// ---------------------------------------------------------------------------

fn chemin_flacon(ctx: &CanvasRenderingContext2d, g: Geo) {
    let (w, h) = (g.w, g.h);
    let cg = (w - g.col_w()) / 2.0;
    let cd = (w + g.col_w()) / 2.0;
    let r = g.rayon_bas();
    ctx.begin_path();
    ctx.move_to(cg, 0.0);
    ctx.line_to(cg, g.col_h());
    ctx.quadratic_curve_to(0.0, g.col_h(), 0.0, g.epaule());
    ctx.line_to(0.0, h - r);
    ctx.quadratic_curve_to(0.0, h, r, h);
    ctx.line_to(w - r, h);
    ctx.quadratic_curve_to(w, h, w, h - r);
    ctx.line_to(w, g.epaule());
    ctx.quadratic_curve_to(w, g.col_h(), cd, g.col_h());
    ctx.line_to(cd, 0.0);
    ctx.close_path();
}

pub fn rect_arrondi(ctx: &CanvasRenderingContext2d, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w / 2.0).min(h / 2.0);
    ctx.begin_path();
    ctx.move_to(x + r, y);
    ctx.line_to(x + w - r, y);
    ctx.quadratic_curve_to(x + w, y, x + w, y + r);
    ctx.line_to(x + w, y + h - r);
    ctx.quadratic_curve_to(x + w, y + h, x + w - r, y + h);
    ctx.line_to(x + r, y + h);
    ctx.quadratic_curve_to(x, y + h, x, y + h - r);
    ctx.line_to(x, y + r);
    ctx.quadratic_curve_to(x, y, x + r, y);
    ctx.close_path();
}

fn repere_local(ctx: &CanvasRenderingContext2d, dpr: f64, g: Geo, p: Pose) {
    let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
    let _ = ctx.translate(p.mx, p.my);
    let _ = ctx.rotate(p.angle);
    let _ = ctx.translate(-g.w / 2.0, 0.0);
}

fn repere_ecran(ctx: &CanvasRenderingContext2d, dpr: f64) {
    let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
}

pub struct StyleFlacon {
    pub bouchon: bool,
    /// Halo (0 = aucun) et sa couleur.
    pub halo: f64,
    pub couleur_halo: &'static str,
}

/// État de la surface du liquide.
#[derive(Clone, Copy, Default)]
pub struct Surface {
    /// Inclinaison de la surface due au ballottement (radians).
    pub pente: f64,
    /// Amplitude des vaguelettes (px).
    pub vagues: f64,
    /// Temps (s), pour animer les vaguelettes.
    pub temps: f64,
}

/// Dessine un flacon. `doses` : (couleur, quantité en doses) du fond vers le haut.
/// Renvoie la hauteur écran de la surface du liquide au centre.
#[allow(clippy::too_many_arguments)]
pub fn dessiner_flacon(
    ctx: &CanvasRenderingContext2d,
    dpr: f64,
    g: Geo,
    pose: Pose,
    capacite: usize,
    doses: &[(u8, f64)],
    style: &StyleFlacon,
    surface: Surface,
) -> f64 {
    ctx.save();
    repere_local(ctx, dpr, g, pose);

    // Halo de sélection / d'indice.
    if style.halo > 0.0 {
        ctx.save();
        ctx.set_shadow_color(style.couleur_halo);
        ctx.set_shadow_blur(18.0 * style.halo * dpr);
        ctx.set_stroke_style_str(style.couleur_halo);
        ctx.set_global_alpha(style.halo.min(1.0));
        ctx.set_line_width(3.0);
        chemin_flacon(ctx, g);
        ctx.stroke();
        ctx.restore();
    }

    // Verre (fond légèrement teinté).
    chemin_flacon(ctx, g);
    ctx.set_fill_style_str("rgba(255,255,255,0.10)");
    ctx.fill();

    // Liquide : couches horizontales dans le repère de l'écran, découpées
    // par la forme du flacon. La surface ballotte (pente) et ondule (vagues).
    let poly = polygone_ecran(g, pose);
    let xmin = poly.iter().map(|p| p.0).fold(f64::MAX, f64::min) - 6.0;
    let xmax = poly.iter().map(|p| p.0).fold(f64::MIN, f64::max) + 6.0;
    let ybas = poly.iter().map(|p| p.1).fold(f64::MIN, f64::max) + 8.0;
    let aire = g.aire_dose(capacite);
    let pente = surface.pente.clamp(-0.4, 0.4).tan();

    let mut couches: Vec<(u8, f64, f64)> = Vec::new(); // (couleur, niveau, centre x)
    let mut cumul = 0.0;
    for &(c, q) in doses {
        if q <= 0.001 {
            continue;
        }
        cumul += q;
        let niveau = niveau_pour_volume(&poly, cumul * aire);
        let centre = etendue_a(&poly, niveau).map_or(pose.mx, |(a, b)| (a + b) / 2.0);
        match couches.last_mut() {
            Some(d) if d.0 == c => {
                d.1 = niveau;
                d.2 = centre;
            }
            _ => couches.push((c, niveau, centre)),
        }
    }

    let mut surface_centre = ybas;
    ctx.save();
    chemin_flacon(ctx, g);
    ctx.clip();
    repere_ecran(ctx, dpr);
    if let Some(&(c_haut, n_haut, x_haut)) = couches.last() {
        // Épaisseur de la couche du dessus : borne l'amplitude des vagues.
        let dessous = if couches.len() >= 2 { couches[couches.len() - 2].1 } else { ybas };
        let amp = surface.vagues.min((dessous - n_haut) * 0.45).max(0.0);
        let k = TAU / (g.w * 0.75);
        let t = surface.temps;
        let ligne_haut = |x: f64| -> f64 {
            let dx = x - x_haut;
            n_haut + pente * dx + amp * (0.65 * (k * dx - 7.0 * t).sin() + 0.35 * (1.9 * k * dx + 11.0 * t).sin())
        };
        surface_centre = ligne_haut(pose.mx);

        // Du haut vers le bas : chaque couche recouvre ce qui est sous elle.
        let pas = 18;
        for (i, &(c, niveau, centre)) in couches.iter().enumerate().rev() {
            ctx.begin_path();
            if i == couches.len() - 1 {
                for s in 0..=pas {
                    let x = xmin + (xmax - xmin) * s as f64 / pas as f64;
                    if s == 0 {
                        ctx.move_to(x, ligne_haut(x));
                    } else {
                        ctx.line_to(x, ligne_haut(x));
                    }
                }
            } else {
                ctx.move_to(xmin, niveau + pente * (xmin - centre));
                ctx.line_to(xmax, niveau + pente * (xmax - centre));
            }
            ctx.line_to(xmax, ybas);
            ctx.line_to(xmin, ybas);
            ctx.close_path();
            ctx.set_fill_style_str(&rgba(couleur(c), 1.0, 1.0));
            ctx.fill();
        }

        // Ombre douce vers le fond pour donner du volume au liquide.
        let d = ctx.create_linear_gradient(0.0, n_haut, 0.0, ybas);
        let _ = d.add_color_stop(0.0, "rgba(0,0,0,0)");
        let _ = d.add_color_stop(1.0, "rgba(0,0,0,0.16)");
        ctx.set_fill_style_canvas_gradient(&d);
        ctx.fill_rect(xmin, n_haut - 4.0, xmax - xmin, ybas - n_haut + 4.0);

        // Ménisque : reflet clair qui suit la surface.
        let trace_surface = |decalage: f64| {
            ctx.begin_path();
            for s in 0..=pas {
                let x = xmin + (xmax - xmin) * s as f64 / pas as f64;
                let y = ligne_haut(x) + decalage;
                if s == 0 {
                    ctx.move_to(x, y);
                } else {
                    ctx.line_to(x, y);
                }
            }
        };
        let col = couleur(c_haut);
        let ep = (g.h * 0.022).max(1.5);
        ctx.set_line_join("round");
        trace_surface(ep * 1.6);
        ctx.set_stroke_style_str(&rgba(col, 1.2, 0.45));
        ctx.set_line_width(ep * 2.2);
        ctx.stroke();
        trace_surface(ep * 0.5);
        ctx.set_stroke_style_str(&rgba(col, 1.5, 0.95));
        ctx.set_line_width(ep);
        ctx.stroke();
    }

    // Reflet cylindrique sur tout le flacon.
    repere_local(ctx, dpr, g, pose);
    let degrade = ctx.create_linear_gradient(0.0, 0.0, g.w, 0.0);
    let _ = degrade.add_color_stop(0.0, "rgba(255,255,255,0.10)");
    let _ = degrade.add_color_stop(0.22, "rgba(255,255,255,0.28)");
    let _ = degrade.add_color_stop(0.45, "rgba(255,255,255,0.0)");
    let _ = degrade.add_color_stop(0.85, "rgba(0,0,0,0.10)");
    let _ = degrade.add_color_stop(1.0, "rgba(0,0,0,0.24)");
    ctx.set_fill_style_canvas_gradient(&degrade);
    ctx.fill_rect(0.0, 0.0, g.w, g.h);
    ctx.restore();

    // Contour du verre et trait de lumière.
    repere_local(ctx, dpr, g, pose);
    chemin_flacon(ctx, g);
    ctx.set_stroke_style_str("rgba(255,255,255,0.55)");
    ctx.set_line_width((g.w * 0.035).max(1.5));
    ctx.stroke();
    rect_arrondi(ctx, g.w * 0.14, g.epaule() + g.h * 0.06, g.w * 0.08, g.h * 0.5, g.w * 0.04);
    ctx.set_fill_style_str("rgba(255,255,255,0.30)");
    ctx.fill();

    // Lèvre du goulot.
    let lw = g.col_w() * 1.18;
    rect_arrondi(ctx, (g.w - lw) / 2.0, -g.h * 0.012, lw, g.h * 0.04, g.h * 0.02);
    ctx.set_fill_style_str("rgba(225,235,255,0.75)");
    ctx.fill();

    // Bouchon de liège.
    if style.bouchon {
        let bw = g.col_w() * 0.96;
        let bh = g.h * 0.12;
        let x = (g.w - bw) / 2.0;
        let y = -bh * 0.55;
        let d = ctx.create_linear_gradient(x, 0.0, x + bw, 0.0);
        let _ = d.add_color_stop(0.0, "#c98a4e");
        let _ = d.add_color_stop(0.35, "#f0b877");
        let _ = d.add_color_stop(1.0, "#9c6232");
        ctx.set_fill_style_canvas_gradient(&d);
        rect_arrondi(ctx, x, y, bw, bh, bw * 0.22);
        ctx.fill();
        ctx.set_fill_style_str("rgba(90,50,20,0.35)");
        for k in 1..3 {
            ctx.fill_rect(x + bw * 0.12, y + bh * k as f64 / 3.0, bw * 0.76, (bh * 0.06).max(1.0));
        }
    }
    ctx.restore();
    surface_centre
}

pub fn dessiner_etagere(ctx: &CanvasRenderingContext2d, dpr: f64, x1: f64, x2: f64, y: f64, ep: f64) {
    repere_ecran(ctx, dpr);
    ctx.set_fill_style_str("rgba(0,0,0,0.25)");
    rect_arrondi(ctx, x1 + 3.0, y + 4.0, x2 - x1, ep, ep * 0.5);
    ctx.fill();
    let d = ctx.create_linear_gradient(0.0, y - ep * 0.2, 0.0, y + ep);
    let _ = d.add_color_stop(0.0, "#8c6ad8");
    let _ = d.add_color_stop(1.0, "#4b3593");
    ctx.set_fill_style_canvas_gradient(&d);
    rect_arrondi(ctx, x1, y - ep * 0.2, x2 - x1, ep, ep * 0.5);
    ctx.fill();
}

/// Filet de liquide en chute libre depuis le goulot.
#[derive(Clone, Copy, Debug)]
pub struct Filet {
    /// Point de sortie (lèvre du goulot).
    pub ox: f64,
    pub oy: f64,
    /// Vitesse horizontale (px/s).
    pub vx: f64,
    /// Haut (queue) et bas (tête ou surface d'arrivée) du filet.
    pub y_haut: f64,
    pub y_bas: f64,
    /// Largeur à la sortie du goulot.
    pub largeur: f64,
    /// La tête du filet a atteint la surface du flacon cible.
    pub impact: bool,
    pub couleur: u8,
}

impl Filet {
    /// Position horizontale et demi-largeur à la hauteur `y`.
    pub fn profil(&self, g: Geo, y: f64, temps: f64) -> (f64, f64) {
        let d = (y - self.oy).max(0.0);
        let tau = g.temps_chute(d);
        let v0 = g.vitesse_sortie();
        // Conservation du débit : le filet s'affine en accélérant.
        let affinement = (v0 / (v0 * v0 + 2.0 * g.gravite() * d).sqrt()).sqrt();
        let ondule = (y * 0.11 - temps * 26.0).sin() * self.largeur * 0.07 * (d / g.h).min(1.0);
        (self.ox + self.vx * tau + ondule, (self.largeur / 2.0 * affinement).max(0.8))
    }

    pub fn dessiner(&self, ctx: &CanvasRenderingContext2d, dpr: f64, g: Geo, temps: f64) {
        if self.y_bas <= self.y_haut + 0.5 {
            return;
        }
        repere_ecran(ctx, dpr);
        let col = couleur(self.couleur);
        let n = 16;
        let pts: Vec<(f64, f64, f64)> = (0..=n)
            .map(|i| {
                let y = self.y_haut + (self.y_bas - self.y_haut) * i as f64 / n as f64;
                let (x, demi) = self.profil(g, y, temps);
                (x, y, demi)
            })
            .collect();

        ctx.begin_path();
        for (i, &(x, y, d)) in pts.iter().enumerate() {
            if i == 0 {
                ctx.move_to(x - d, y);
            } else {
                ctx.line_to(x - d, y);
            }
        }
        for &(x, y, d) in pts.iter().rev() {
            ctx.line_to(x + d, y);
        }
        ctx.close_path();
        ctx.set_fill_style_str(&rgba(col, 1.0, 1.0));
        ctx.fill();

        // Extrémités arrondies : goutte de tête et queue qui se détache.
        let (xb, yb, db) = pts[n];
        if !self.impact {
            ctx.begin_path();
            let _ = ctx.arc(xb, yb, db * 1.15, 0.0, TAU);
            ctx.fill();
        }
        let (xh, yh, dh) = pts[0];
        if (yh - self.oy).abs() > 1.0 {
            ctx.begin_path();
            let _ = ctx.arc(xh, yh, dh, 0.0, TAU);
            ctx.fill();
        }

        // Reflet le long du filet.
        ctx.begin_path();
        for (i, &(x, y, d)) in pts.iter().enumerate() {
            if i == 0 {
                ctx.move_to(x - d * 0.35, y);
            } else {
                ctx.line_to(x - d * 0.35, y);
            }
        }
        ctx.set_line_cap("round");
        ctx.set_stroke_style_str(&rgba(col, 1.55, 0.7));
        ctx.set_line_width((dh.min(db) * 0.5).max(0.8));
        ctx.stroke();

        // Écume à l'arrivée dans le liquide.
        if self.impact {
            ctx.set_fill_style_str(&rgba(col, 1.45, 0.85));
            ctx.begin_path();
            let _ = ctx.ellipse(xb, yb, db * 2.4, db * 0.75, 0.0, 0.0, TAU);
            ctx.fill();
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Genre {
    Etincelle,
    Confetti,
    /// Goutte projetée par le filet.
    Goutte,
    /// Bulle qui remonte dans le flacon donné.
    Bulle(usize),
}

pub struct Particule {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub vie: f64,
    pub duree: f64,
    pub couleur: [u8; 3],
    pub taille: f64,
    pub rot: f64,
    pub vrot: f64,
    pub genre: Genre,
}

impl Particule {
    pub fn avancer(&mut self, dt: f64) {
        self.vie += dt;
        match self.genre {
            Genre::Confetti => {
                self.vy += 260.0 * dt;
                self.vx *= 1.0 - 1.2 * dt;
                self.vy = self.vy.min(170.0);
            }
            Genre::Etincelle => self.vy += 420.0 * dt,
            Genre::Goutte => self.vy += 1600.0 * dt,
            Genre::Bulle(_) => {
                self.vy = (self.vy - 140.0 * dt).max(-90.0);
                self.vx = (self.vie * 14.0 + self.rot).sin() * 10.0;
            }
        }
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        self.rot += self.vrot * dt;
    }

    pub fn dessiner(&self, ctx: &CanvasRenderingContext2d, dpr: f64) {
        let a = (1.0 - self.vie / self.duree).clamp(0.0, 1.0);
        match self.genre {
            Genre::Confetti => {
                let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
                let _ = ctx.translate(self.x, self.y);
                let _ = ctx.rotate(self.rot);
                ctx.set_fill_style_str(&rgba(self.couleur, 1.0, a.min(0.95)));
                let large = self.taille * (0.35 + 0.65 * (self.rot * 2.0).cos().abs());
                ctx.fill_rect(-large / 2.0, -self.taille * 0.3, large, self.taille * 0.6);
            }
            Genre::Etincelle => {
                repere_ecran(ctx, dpr);
                ctx.set_fill_style_str(&rgba(self.couleur, 1.4, a));
                ctx.begin_path();
                let _ = ctx.arc(self.x, self.y, self.taille * (0.4 + 0.6 * a), 0.0, TAU);
                ctx.fill();
            }
            Genre::Goutte => {
                repere_ecran(ctx, dpr);
                ctx.set_fill_style_str(&rgba(self.couleur, 1.1, 1.0));
                ctx.begin_path();
                let _ = ctx.arc(self.x, self.y, self.taille, 0.0, TAU);
                ctx.fill();
            }
            Genre::Bulle(_) => {
                repere_ecran(ctx, dpr);
                ctx.begin_path();
                let _ = ctx.arc(self.x, self.y, self.taille, 0.0, TAU);
                ctx.set_fill_style_str(&rgba(self.couleur, 1.5, 0.35));
                ctx.fill();
                ctx.set_stroke_style_str("rgba(255,255,255,0.7)");
                ctx.set_line_width(1.0);
                ctx.stroke();
            }
        }
    }
}

pub fn effacer(ctx: &CanvasRenderingContext2d, largeur_px: f64, hauteur_px: f64) {
    let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.clear_rect(0.0, 0.0, largeur_px, hauteur_px);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn niveau_liquide_droit() {
        let poly = [(0.0, 0.0), (10.0, 0.0), (10.0, 100.0), (0.0, 100.0)];
        let y = niveau_pour_volume(&poly, 250.0); // un quart
        assert!((y - 75.0).abs() < 0.01, "{y}");
    }

    #[test]
    fn doses_de_meme_hauteur_au_repos() {
        let g = Geo { w: 40.0, h: 114.0 };
        let poly = polygone_ecran(g, Pose { mx: 20.0, my: 0.0, angle: 0.0 });
        let a = g.aire_dose(4);
        let niveaux: Vec<f64> = (0..=4).map(|k| niveau_pour_volume(&poly, k as f64 * a)).collect();
        let pas = (g.h - g.haut_liquide()) / 4.0;
        for k in 1..=4 {
            assert!((niveaux[k - 1] - niveaux[k] - pas).abs() < 0.05, "{niveaux:?}");
        }
    }

    #[test]
    fn niveau_liquide_incline_conserve_le_volume() {
        let g = Geo { w: 40.0, h: 114.0 };
        let poly = polygone_ecran(g, Pose { mx: 100.0, my: 100.0, angle: 1.1 });
        let v = g.aire_dose(4) * 1.5;
        let y = niveau_pour_volume(&poly, v);
        assert!((aire_sous(&poly, y) - v).abs() < 0.5);
    }

    #[test]
    fn il_faut_pencher_davantage_un_flacon_moins_rempli() {
        let g = Geo { w: 40.0, h: 114.0 };
        let plein = angle_seuil(g, 4, 4.0);
        let moitie = angle_seuil(g, 4, 2.0);
        let presque_vide = angle_seuil(g, 4, 0.3);
        assert!(plein > 0.2 && plein < moitie && moitie < presque_vide, "{plein} {moitie} {presque_vide}");
        assert!(presque_vide > std::f64::consts::FRAC_PI_2, "{presque_vide}");
    }

    #[test]
    fn disposition_contient_tous_les_flacons() {
        for n in 1..=16 {
            let d = disposer(n, 390.0, 600.0);
            assert_eq!(d.places.len(), n);
            for &(x, y) in &d.places {
                assert!(x > 0.0 && x < 390.0 && y >= 0.0 && y + d.geo.h <= 600.0, "n={n}");
            }
        }
    }
}
