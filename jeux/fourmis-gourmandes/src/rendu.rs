//! Dessin sur le canvas : tuiles, fourmis, fourmilière, décor de pelouse.

use std::f64::consts::PI;

use web_sys::CanvasRenderingContext2d as Ctx;

pub type Rgb = [u8; 3];

pub fn css(c: Rgb, facteur: f64, alpha: f64) -> String {
    let f = |v: u8| ((v as f64 * facteur).round().clamp(0.0, 255.0)) as u8;
    format!("rgba({},{},{},{:.3})", f(c[0]), f(c[1]), f(c[2]), alpha)
}

/// Couleur éclaircie vers le blanc (t entre 0 et 1).
pub fn clair(c: Rgb, t: f64, alpha: f64) -> String {
    let f = |v: u8| (v as f64 + (255.0 - v as f64) * t).round() as u8;
    format!("rgba({},{},{},{:.3})", f(c[0]), f(c[1]), f(c[2]), alpha)
}

pub fn rond_rect(ctx: &Ctx, x: f64, y: f64, w: f64, h: f64, r: f64) {
    ctx.begin_path();
    ajouter_rond_rect(ctx, x, y, w, h, r);
}

/// Ajoute un rectangle arrondi au tracé en cours (pour en remplir beaucoup
/// d'un coup, comme les pixels d'une même couleur).
pub fn ajouter_rond_rect(ctx: &Ctx, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    ctx.move_to(x + r, y);
    let _ = ctx.arc_to(x + w, y, x + w, y + h, r);
    let _ = ctx.arc_to(x + w, y + h, x, y + h, r);
    let _ = ctx.arc_to(x, y + h, x, y, r);
    let _ = ctx.arc_to(x, y, x + w, y, r);
    ctx.close_path();
}

pub fn disque(ctx: &Ctx, x: f64, y: f64, r: f64) {
    ctx.begin_path();
    let _ = ctx.arc(x, y, r.max(0.1), 0.0, 2.0 * PI);
}

pub fn ellipse(ctx: &Ctx, x: f64, y: f64, rx: f64, ry: f64, angle: f64) {
    ctx.begin_path();
    let _ = ctx.ellipse(x, y, rx.max(0.1), ry.max(0.1), angle, 0.0, 2.0 * PI);
}

/// Options d'affichage d'une tuile.
pub struct StyleTuile {
    pub alpha: f64,
    /// Tuile cachée sous celle du dessus : un peu assombrie.
    pub sombre: bool,
    /// Halo clignotant (mode bonus).
    pub halo: f64,
}

/// Tuile « en sucre » : un pavé coloré avec son épaisseur et son nombre.
pub fn tuile(ctx: &Ctx, cx: f64, cy: f64, t: f64, c: Rgb, nombre: u32, s: &StyleTuile) {
    if t < 2.0 {
        return;
    }
    ctx.save();
    ctx.set_global_alpha(s.alpha.clamp(0.0, 1.0));
    let x = cx - t / 2.0;
    let y = cy - t / 2.0;
    let ep = t * 0.13;
    let r = t * 0.22;
    let f = if s.sombre { 0.9 } else { 1.0 };

    // Ombre portée sur l'herbe.
    ctx.set_fill_style_str("rgba(20,40,10,0.28)");
    ellipse(ctx, cx, y + t + ep * 0.6, t * 0.48, ep * 0.9, 0.0);
    ctx.fill();

    if s.halo > 0.0 {
        ctx.set_fill_style_str(&format!("rgba(255,250,200,{:.3})", 0.85 * s.halo));
        rond_rect(ctx, x - 5.0, y - 5.0, t + 10.0, t + ep + 10.0, r + 5.0);
        ctx.fill();
    }

    // Épaisseur.
    ctx.set_fill_style_str(&css(c, 0.62 * f, 1.0));
    rond_rect(ctx, x, y + ep, t, t, r);
    ctx.fill();
    // Face.
    ctx.set_fill_style_str(&css(c, f, 1.0));
    rond_rect(ctx, x, y, t, t, r);
    ctx.fill();
    // Reflet en haut.
    ctx.set_fill_style_str(&clair(c, 0.35, 0.55 * f));
    rond_rect(ctx, x + t * 0.1, y + t * 0.07, t * 0.8, t * 0.2, t * 0.1);
    ctx.fill();

    // Nombre.
    let taille = if nombre >= 100 { t * 0.36 } else { t * 0.44 };
    ctx.set_font(&format!("900 {:.1}px system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif", taille));
    ctx.set_text_align("center");
    ctx.set_text_baseline("middle");
    ctx.set_line_join("round");
    ctx.set_line_width(t * 0.09);
    ctx.set_stroke_style_str("rgba(40,24,12,0.85)");
    let texte = nombre.to_string();
    let ty = cy + t * 0.04;
    let _ = ctx.stroke_text(&texte, cx, ty);
    ctx.set_fill_style_str(if s.sombre { "#e8e2da" } else { "#ffffff" });
    let _ = ctx.fill_text(&texte, cx, ty);
    ctx.restore();
}

/// Une fourmi vue de dessus, de la couleur `teinte` (celle de sa tuile).
/// `pas` fait bouger les pattes, `miette` est la couleur du morceau de pixel
/// qu'elle transporte.
#[allow(clippy::too_many_arguments)]
pub fn fourmi(ctx: &Ctx, x: f64, y: f64, angle: f64, s: f64, pas: f64, teinte: Rgb, miette: Option<Rgb>, alpha: f64) {
    ctx.save();
    ctx.set_global_alpha(alpha.clamp(0.0, 1.0));
    ctx.translate(x, y).ok();
    ctx.rotate(angle).ok();

    let corps = "#2b160c";
    // Pattes : trois paires, en tripode alterné.
    ctx.set_stroke_style_str(corps);
    ctx.set_line_width((s * 0.075).max(1.0));
    ctx.set_line_cap("round");
    for (i, base) in [-0.12f64, 0.0, 0.12].iter().enumerate() {
        for cote in [-1.0f64, 1.0] {
            let phase = if (i % 2 == 0) == (cote > 0.0) { 0.0 } else { PI };
            let balance = (pas + phase).sin() * s * 0.14;
            let bx = base * s;
            ctx.begin_path();
            ctx.move_to(bx, 0.0);
            ctx.line_to(bx + balance * 0.5, cote * s * 0.2);
            ctx.line_to(bx + balance + (i as f64 - 1.0) * s * 0.16, cote * s * 0.36);
            ctx.stroke();
        }
    }
    // Antennes.
    for cote in [-1.0f64, 1.0] {
        ctx.begin_path();
        ctx.move_to(s * 0.38, cote * s * 0.04);
        ctx.line_to(s * 0.52, cote * s * 0.12);
        ctx.line_to(s * 0.64, cote * s * 0.1 + (pas * 0.5).sin() * s * 0.02);
        ctx.stroke();
    }
    // Abdomen, thorax, tête : couleur de la tuile, cernés de sombre pour
    // rester visibles même sur des pixels de la même couleur.
    ctx.set_fill_style_str(&css(teinte, 1.0, 1.0));
    ctx.set_line_width((s * 0.07).max(1.0));
    ellipse(ctx, -s * 0.34, 0.0, s * 0.26, s * 0.18, 0.0);
    ctx.fill();
    ctx.stroke();
    ellipse(ctx, 0.0, 0.0, s * 0.15, s * 0.09, 0.0);
    ctx.fill();
    ctx.stroke();
    disque(ctx, s * 0.3, 0.0, s * 0.12);
    ctx.fill();
    ctx.stroke();
    // Yeux et reflets.
    ctx.set_fill_style_str(corps);
    for cote in [-1.0f64, 1.0] {
        disque(ctx, s * 0.36, cote * s * 0.06, s * 0.03);
        ctx.fill();
    }
    ctx.set_fill_style_str("rgba(255,255,255,0.45)");
    ellipse(ctx, -s * 0.38, -s * 0.07, s * 0.1, s * 0.05, 0.0);
    ctx.fill();
    disque(ctx, s * 0.33, -s * 0.05, s * 0.035);
    ctx.fill();

    if let Some(c) = miette {
        let m = s * 0.3;
        ctx.set_fill_style_str(&css(c, 1.0, 1.0));
        ctx.fill_rect(s * 0.44, -m / 2.0, m, m);
        ctx.set_stroke_style_str("rgba(0,0,0,0.35)");
        ctx.set_line_width(1.0);
        ctx.stroke_rect(s * 0.44, -m / 2.0, m, m);
    }
    ctx.restore();
}

/// La fourmilière : un monticule de terre et son trou.
pub fn fourmiliere(ctx: &Ctx, x: f64, y: f64, r: f64) {
    ctx.set_fill_style_str("rgba(20,50,10,0.25)");
    ellipse(ctx, x, y + r * 0.25, r * 1.55, r * 0.55, 0.0);
    ctx.fill();
    let g = ctx.create_radial_gradient(x - r * 0.3, y - r * 0.4, r * 0.1, x, y, r * 1.5);
    if let Ok(g) = g {
        let _ = g.add_color_stop(0.0, "#c99863");
        let _ = g.add_color_stop(1.0, "#7a4d2a");
        ctx.set_fill_style_canvas_gradient(&g);
    }
    ctx.begin_path();
    let _ = ctx.ellipse(x, y + r * 0.2, r * 1.4, r * 0.85, 0.0, PI, 2.0 * PI);
    ctx.close_path();
    ctx.fill();
    // Grains de terre.
    ctx.set_fill_style_str("rgba(90,55,25,0.55)");
    for k in 0..9 {
        let a = k as f64 * 2.4;
        let d = 0.35 + (k % 3) as f64 * 0.22;
        disque(ctx, x + a.cos() * r * d * 1.1, y - r * 0.2 + a.sin().abs() * r * 0.25 * d, r * 0.06);
        ctx.fill();
    }
    // Trou.
    ctx.set_fill_style_str("#2a1609");
    ellipse(ctx, x, y - r * 0.38, r * 0.42, r * 0.2, 0.0);
    ctx.fill();
}
