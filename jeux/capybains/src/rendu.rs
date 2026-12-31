//! La carte graphique (WebGL 2). À chaque image, le jeu remplit une `Scene` ; ici on la dessine en
//! pixel art : objets en aplats dans une petite image, contours et couleurs de l'heure, petits
//! dessins, puis agrandissement à l'écran.

use std::collections::HashMap;

use js_sys::{Array, Date, Float32Array, Uint32Array};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlBuffer, WebGlFramebuffer, WebGlProgram, WebGlTexture,
    WebGlUniformLocation, WebGlVertexArrayObject,
};

use crate::camera::{Camera, GRAIN, avant, grille};
use crate::ciel::Ciel;
use crate::decor;
use crate::maths::{Pose, V3};
use crate::modeles::Mod;
use crate::pixels::{self, Cadre, Image};
use crate::sdf::{Chantier, Maillage, Rvb, nappe};

const TAILLE_OMBRES: i32 = 2048;
const MAX_LAMPES: usize = 12;
pub const MAX_ONDES: usize = 6;

/// Trait autour d'un objet.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Contour {
    Aucun = 0,
    /// Un ton plus foncé : nuages, verdure, petits objets.
    Leger = 1,
    #[default]
    Net = 2,
    /// Blanc : lieu choisi ou à construire.
    Choisi = 3,
}

#[derive(Clone, Copy)]
struct Instance {
    pose: Pose,
    teinte: Rvb,
    /// Lumière ajoutée (éclair doux quand un objet apparaît ou qu'on le touche).
    eclat: f32,
    /// Groupe, partie, contour, matière.
    marque: [f32; 4],
}

#[derive(Clone, Copy)]
pub enum Trace {
    Dessin(Image),
    /// Rayons en pixels d'art.
    Disque(f32, f32),
}

/// Petit dessin posé sur l'image, toujours aligné sur les pixels.
#[derive(Clone, Copy)]
pub struct Grain {
    pub forme: Trace,
    pub p: V3,
    pub couleur: Rvb,
    pub alpha: f32,
    /// Rapproché de l'œil d'autant (unités) : les yeux ne disparaissent pas dans la tête.
    pub devant: f32,
}

impl Grain {
    pub fn dessin(i: Image, p: V3) -> Grain {
        Grain { forme: Trace::Dessin(i), p, couleur: [1.0; 3], alpha: 1.0, devant: 0.0 }
    }

    pub fn disque(p: V3, rx: f32, ry: f32, couleur: Rvb, alpha: f32) -> Grain {
        Grain { forme: Trace::Disque(rx, ry), p, couleur, alpha, devant: 0.0 }
    }

    pub fn teint(self, couleur: Rvb, alpha: f32) -> Grain {
        Grain { couleur, alpha, ..self }
    }

    pub fn avance(self, devant: f32) -> Grain {
        Grain { devant, ..self }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FormeEau {
    Rond,
    Coeur,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Motif {
    Aucun = 0,
    Mousse = 1,
    Etoiles = 2,
}

pub struct Eau {
    pub forme: FormeEau,
    pub pose: Pose,
    pub fond: Rvb,
    pub clair: Rvb,
    pub motif: Motif,
    /// Ronds dans l'eau : x, z (monde), force, départ.
    pub ondes: Vec<[f32; 4]>,
}

/// Tout ce qu'il faut dessiner pour une image.
#[derive(Default)]
pub struct Scene {
    objets: Vec<Vec<Instance>>,
    pub eaux: Vec<Eau>,
    pub grains: Vec<Grain>,
    /// Lanternes : position et force.
    pub lampes: Vec<(V3, f32)>,
    groupe: u32,
    partie: u8,
    contour: Contour,
    matiere: Matiere,
}

/// Façon d'ombrer un ensemble.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
enum Matiere {
    #[default]
    Pleine = 0,
    /// Lieu à construire : on voit au travers.
    Silhouette = 1,
    Coton = 2,
    /// Éclairé même en pleine nuit : ce qu'on peut ramasser.
    Claire = 3,
}

impl Scene {
    pub fn vider(&mut self) {
        self.objets.resize_with(Mod::TOUS.len(), Vec::new);
        self.objets.iter_mut().for_each(Vec::clear);
        self.eaux.clear();
        self.grains.clear();
        self.lampes.clear();
        self.groupe = 0;
    }

    /// Les objets suivants forment un nouvel ensemble, cerné d'un même trait.
    pub fn groupe(&mut self, contour: Contour) {
        self.groupe = self.groupe % 200 + 1;
        (self.partie, self.contour, self.matiere) = (0, contour, Matiere::Pleine);
    }

    /// Un nuage : cerné légèrement, et jamais sali par une ombre portée.
    pub fn nuage(&mut self) {
        self.groupe(Contour::Leger);
        self.matiere = Matiere::Coton;
    }

    /// Un objet à ramasser, bien visible à toute heure.
    pub fn clair(&mut self) {
        self.groupe(Contour::Net);
        self.matiere = Matiere::Claire;
    }

    /// Silhouette d'un lieu à construire.
    pub fn silhouette(&mut self) {
        self.groupe(Contour::Choisi);
        self.matiere = Matiere::Silhouette;
    }

    /// Morceau d'un ensemble : un pli sépare la tête du corps.
    pub fn partie(&mut self, n: u8) {
        self.partie = n;
    }

    pub fn objet(&mut self, m: Mod, pose: Pose) {
        self.teinte(m, pose, [1.0; 3], 0.0);
    }

    pub fn teinte(&mut self, m: Mod, pose: Pose, teinte: Rvb, eclat: f32) {
        let marque = [self.groupe as f32, self.partie as f32, self.contour as u8 as f32, self.matiere as u8 as f32];
        self.objets[m as usize].push(Instance { pose, teinte, eclat, marque });
    }

    /// Objets demandés dans cette image (pour les modeler avant de les dessiner).
    pub fn utilises(&self) -> impl Iterator<Item = Mod> + '_ {
        self.objets.iter().zip(Mod::TOUS).filter(|(v, _)| !v.is_empty()).map(|(_, m)| *m)
    }
}

struct Programme {
    p: WebGlProgram,
    lieux: HashMap<String, WebGlUniformLocation>,
}

impl Programme {
    fn new(gl: &Gl, sommets: &str, fragments: &str) -> Result<Programme, JsValue> {
        let compiler = |genre: u32, source: &str| -> Result<web_sys::WebGlShader, JsValue> {
            let s = gl.create_shader(genre).ok_or("nuanceur refusé")?;
            gl.shader_source(&s, source);
            gl.compile_shader(&s);
            if gl.get_shader_parameter(&s, Gl::COMPILE_STATUS).as_bool() == Some(true) {
                Ok(s)
            } else {
                Err(JsValue::from_str(&gl.get_shader_info_log(&s).unwrap_or_default()))
            }
        };
        let p = gl.create_program().ok_or("programme refusé")?;
        gl.attach_shader(&p, &compiler(Gl::VERTEX_SHADER, sommets)?);
        gl.attach_shader(&p, &compiler(Gl::FRAGMENT_SHADER, fragments)?);
        gl.link_program(&p);
        if gl.get_program_parameter(&p, Gl::LINK_STATUS).as_bool() != Some(true) {
            return Err(JsValue::from_str(&gl.get_program_info_log(&p).unwrap_or_default()));
        }
        let nb = gl.get_program_parameter(&p, Gl::ACTIVE_UNIFORMS).as_f64().unwrap_or(0.0) as u32;
        let mut lieux = HashMap::new();
        for i in 0..nb {
            if let Some(info) = gl.get_active_uniform(&p, i) {
                // Les tableaux s'appellent « u_lampes[0] ».
                let nom = info.name().split('[').next().unwrap_or_default().to_string();
                if let Some(l) = gl.get_uniform_location(&p, &info.name()) {
                    lieux.insert(nom, l);
                }
            }
        }
        Ok(Programme { p, lieux })
    }

    fn f1(&self, gl: &Gl, nom: &str, v: f32) {
        gl.uniform1f(self.lieux.get(nom), v);
    }

    fn f2(&self, gl: &Gl, nom: &str, x: f32, y: f32) {
        gl.uniform2f(self.lieux.get(nom), x, y);
    }

    fn i1(&self, gl: &Gl, nom: &str, v: i32) {
        gl.uniform1i(self.lieux.get(nom), v);
    }

    fn f3(&self, gl: &Gl, nom: &str, v: Rvb) {
        gl.uniform3f(self.lieux.get(nom), v[0], v[1], v[2]);
    }

    fn f4(&self, gl: &Gl, nom: &str, v: &[f32]) {
        gl.uniform4fv_with_f32_array(self.lieux.get(nom), v);
    }

    fn matrice(&self, gl: &Gl, nom: &str, m: &[f32; 16]) {
        gl.uniform_matrix4fv_with_f32_array(self.lieux.get(nom), false, m);
    }
}

struct Forme {
    vao: WebGlVertexArrayObject,
    nb: i32,
}

/// Mémoire partagée avec la carte graphique, réutilisée d'une image à l'autre.
struct Tampon {
    gl: WebGlBuffer,
    js: Float32Array,
    place: u32,
}

impl Tampon {
    fn new(gl: &Gl) -> Result<Tampon, JsValue> {
        Ok(Tampon { gl: gl.create_buffer().ok_or("tampon refusé")?, js: Float32Array::new_with_length(0), place: 0 })
    }

    fn remplir(&mut self, gl: &Gl, v: &[f32]) {
        let n = v.len() as u32;
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.gl));
        if n > self.place {
            self.place = (n * 3 / 2).next_multiple_of(1024);
            self.js = Float32Array::new_with_length(self.place);
            gl.buffer_data_with_i32(Gl::ARRAY_BUFFER, self.place as i32 * 4, Gl::DYNAMIC_DRAW);
        }
        if n > 0 {
            let vue = self.js.subarray(0, n);
            vue.copy_from(v);
            gl.buffer_sub_data_with_i32_and_array_buffer_view(Gl::ARRAY_BUFFER, 0, &vue);
        }
    }
}

/// Les petites images intermédiaires. Agrandies au besoin, jamais réduites.
struct Toiles {
    taille: (i32, i32),
    /// Objets : couleur, marques et profondeur.
    objets: WebGlFramebuffer,
    couleur: WebGlTexture,
    marque: WebGlTexture,
    profondeur: WebGlTexture,
    /// Image finie, avant agrandissement.
    finie: WebGlFramebuffer,
    image: WebGlTexture,
}

/// Nombres par objet et par petit dessin envoyés à la carte graphique.
const PAR_INSTANCE: usize = 20;
const PAR_GRAIN: usize = 12;

pub struct Rendu {
    gl: Gl,
    canvas: HtmlCanvasElement,
    p_objet: Programme,
    p_ombre: Programme,
    p_eau: Programme,
    p_composer: Programme,
    p_grain: Programme,
    p_agrandir: Programme,
    formes: Vec<Option<Forme>>,
    /// Objets en train d'être modelés.
    chantiers: Vec<(Mod, Chantier)>,
    eaux: [Forme; 2],
    vide: WebGlVertexArrayObject,
    quad: WebGlVertexArrayObject,
    instances: Tampon,
    grains: Tampon,
    ombres: (WebGlFramebuffer, WebGlTexture),
    toiles: Option<Toiles>,
    planche: WebGlTexture,
    cadres: Vec<Cadre>,
    /// Pixels réels par pixel CSS.
    pub finesse: f32,
}

impl Rendu {
    pub fn new(canvas: &HtmlCanvasElement) -> Result<Rendu, JsValue> {
        let options = js_sys::Object::new();
        for (cle, v) in [("alpha", false), ("antialias", false), ("depth", false), ("stencil", false)] {
            js_sys::Reflect::set(&options, &cle.into(), &v.into())?;
        }
        let gl: Gl =
            canvas.get_context_with_context_options("webgl2", &options)?.ok_or("WebGL 2 indisponible")?.dyn_into()?;

        let eclaire = |source: &str| format!("#version 300 es\n{}{source}", include_str!("nuanceurs/lumiere.glsl"));
        let plein = include_str!("nuanceurs/plein.vert");
        let p_objet =
            Programme::new(&gl, include_str!("nuanceurs/objet.vert"), &eclaire(include_str!("nuanceurs/objet.frag")))?;
        let p_eau =
            Programme::new(&gl, include_str!("nuanceurs/eau.vert"), &eclaire(include_str!("nuanceurs/eau.frag")))?;
        let p_ombre = Programme::new(&gl, include_str!("nuanceurs/ombre.vert"), include_str!("nuanceurs/ombre.frag"))?;
        let p_composer = Programme::new(&gl, plein, include_str!("nuanceurs/composer.frag"))?;
        let p_grain = Programme::new(&gl, include_str!("nuanceurs/grain.vert"), include_str!("nuanceurs/grain.frag"))?;
        let p_agrandir = Programme::new(&gl, plein, include_str!("nuanceurs/agrandir.frag"))?;

        // Carte des ombres : une image de profondeurs vue depuis la lumière.
        let texture = texture(&gl, Gl::DEPTH_COMPONENT24, TAILLE_OMBRES, TAILLE_OMBRES, Gl::NEAREST)?;
        let toile = cadre(&gl, &[(Gl::DEPTH_ATTACHMENT, &texture)])?;
        gl.draw_buffers(&Array::of1(&Gl::NONE.into()));
        gl.read_buffer(Gl::NONE);

        // Planche des petits dessins.
        let p = pixels::planche();
        let planche = crate::rendu::texture(&gl, Gl::RGBA8, p.largeur as i32, p.hauteur as i32, Gl::NEAREST)?;
        gl.tex_sub_image_2d_with_i32_and_i32_and_u32_and_type_and_opt_u8_array(
            Gl::TEXTURE_2D,
            0,
            0,
            0,
            p.largeur as i32,
            p.hauteur as i32,
            Gl::RGBA,
            Gl::UNSIGNED_BYTE,
            Some(&p.octets),
        )?;

        let quad = gl.create_vertex_array().ok_or("vao refusé")?;
        gl.bind_vertex_array(Some(&quad));
        let coins = gl.create_buffer().ok_or("tampon refusé")?;
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&coins));
        let c = Float32Array::from(&[0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0][..]);
        gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &c, Gl::STATIC_DRAW);
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_with_i32(0, 2, Gl::FLOAT, false, 0, 0);
        for i in 1..4 {
            gl.enable_vertex_attrib_array(i);
            gl.vertex_attrib_divisor(i, 1);
        }

        let rond = forme_eau(&gl, &|_| 1.0)?;
        let coeur = forme_eau(&gl, &|a| {
            // Du centre vers l'extérieur, jusqu'au bord du cœur.
            let (s, c) = a.sin_cos();
            let mut r = 0.0;
            while r < 3.0 && decor::contour_coeur(s * r, c * r) < -0.10 {
                r += 0.01;
            }
            r
        })?;
        let (instances, grains) = (Tampon::new(&gl)?, Tampon::new(&gl)?);
        Ok(Rendu {
            vide: gl.create_vertex_array().ok_or("vao refusé")?,
            canvas: canvas.clone(),
            p_objet,
            p_ombre,
            p_eau,
            p_composer,
            p_grain,
            p_agrandir,
            formes: Mod::TOUS.iter().map(|_| None).collect(),
            chantiers: Vec::new(),
            eaux: [rond, coeur],
            quad,
            instances,
            grains,
            ombres: (toile, texture),
            toiles: None,
            planche,
            cadres: p.cadres,
            finesse: 1.0,
            gl,
        })
    }

    pub fn redimensionner(&mut self, w: f32, h: f32, finesse: f32) {
        self.finesse = finesse;
        self.canvas.set_width((w * finesse).round().max(1.0) as u32);
        self.canvas.set_height((h * finesse).round().max(1.0) as u32);
    }

    pub fn pret(&self, m: Mod) -> bool {
        self.formes[m as usize].is_some()
    }

    /// Le téléphone a repris la carte graphique : plus rien ne se dessine avant qu'il la rende.
    pub fn perdu(&self) -> bool {
        self.gl.is_context_lost()
    }

    /// Modèle un objet et l'envoie à la carte graphique, en s'arrêtant à l'heure `fin` (ms) pour
    /// continuer à l'image suivante. Vrai quand il est prêt.
    pub fn charger(&mut self, m: Mod, fin: f64) -> Result<bool, JsValue> {
        if self.pret(m) {
            return Ok(true);
        }
        let i = self.chantiers.iter().position(|c| c.0 == m).unwrap_or_else(|| {
            self.chantiers.push((m, Chantier::default()));
            self.chantiers.len() - 1
        });
        let Some(maillage) = self.chantiers[i].1.avancer(Date::now, fin, || m.construire()) else { return Ok(false) };
        self.chantiers.swap_remove(i);
        self.formes[m as usize] = Some(forme(&self.gl, &maillage)?);
        Ok(true)
    }

    /// Images intermédiaires assez grandes pour `lw` × `lh` pixels d'art.
    fn preparer(&mut self, lw: i32, lh: i32) -> Result<(), JsValue> {
        let (aw, ah) = self.toiles.as_ref().map_or((0, 0), |t| t.taille);
        if lw <= aw && lh <= ah {
            return Ok(());
        }
        let arrondi = |v: i32| (v + 31) / 32 * 32;
        let (w, h) = (arrondi(lw.max(aw)), arrondi(lh.max(ah)));
        let gl = &self.gl;
        if let Some(t) = self.toiles.take() {
            for x in [&t.couleur, &t.marque, &t.profondeur, &t.image] {
                gl.delete_texture(Some(x));
            }
            gl.delete_framebuffer(Some(&t.objets));
            gl.delete_framebuffer(Some(&t.finie));
        }
        let couleur = texture(gl, Gl::RGBA8, w, h, Gl::NEAREST)?;
        let marque = texture(gl, Gl::RGBA8, w, h, Gl::NEAREST)?;
        let profondeur = texture(gl, Gl::DEPTH_COMPONENT24, w, h, Gl::NEAREST)?;
        let image = texture(gl, Gl::RGBA8, w, h, Gl::LINEAR)?;
        let objets = cadre(
            gl,
            &[(Gl::COLOR_ATTACHMENT0, &couleur), (Gl::COLOR_ATTACHMENT1, &marque), (Gl::DEPTH_ATTACHMENT, &profondeur)],
        )?;
        gl.draw_buffers(&Array::of2(&Gl::COLOR_ATTACHMENT0.into(), &Gl::COLOR_ATTACHMENT1.into()));
        let finie = cadre(gl, &[(Gl::COLOR_ATTACHMENT0, &image)])?;
        self.toiles = Some(Toiles { taille: (w, h), objets, couleur, marque, profondeur, finie, image });
        Ok(())
    }

    /// Dessine une image complète à l'écran.
    pub fn dessiner(&mut self, scene: &Scene, cam: &Camera, ciel: &Ciel, temps: f32) -> Result<(), JsValue> {
        self.composer(scene, cam, ciel, temps, true)?;
        let (gl, p) = (&self.gl, &self.p_agrandir);
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        gl.viewport(0, 0, self.canvas.width() as i32, self.canvas.height() as i32);
        gl.use_program(Some(&p.p));
        gl.active_texture(Gl::TEXTURE0);
        gl.bind_texture(Gl::TEXTURE_2D, self.toiles.as_ref().map(|t| &t.image));
        p.i1(gl, "u_image", 0);
        p.f2(gl, "u_reste", cam.reste.0, cam.reste.1);
        p.f1(gl, "u_facteur", self.canvas.width() as f32 / cam.w * cam.zoom);
        gl.bind_vertex_array(Some(&self.vide));
        gl.draw_arrays(Gl::TRIANGLES, 0, 3);
        gl.bind_vertex_array(None);
        Ok(())
    }

    /// Dessine une petite scène sans ciel et renvoie ses pixels, de haut en bas (pour l'album).
    pub fn portrait(&mut self, scene: &Scene, cam: &Camera, ciel: &Ciel) -> Result<Vec<u8>, JsValue> {
        self.composer(scene, cam, ciel, 0.0, false)?;
        let rang = cam.lw as usize * 4;
        let mut brut = vec![0; rang * cam.lh as usize];
        self.gl.read_pixels_with_opt_u8_array(0, 0, cam.lw, cam.lh, Gl::RGBA, Gl::UNSIGNED_BYTE, Some(&mut brut))?;
        Ok(brut.chunks(rang).rev().flatten().copied().collect())
    }

    /// Compose la petite image. Sans `fond`, ce qui est vide reste transparent.
    fn composer(&mut self, scene: &Scene, cam: &Camera, ciel: &Ciel, temps: f32, fond: bool) -> Result<(), JsValue> {
        self.preparer(cam.lw, cam.lh)?;
        let gl = self.gl.clone();
        // Toutes les instances dans un seul tampon.
        let mut donnees = Vec::with_capacity(scene.objets.iter().map(Vec::len).sum::<usize>() * PAR_INSTANCE);
        let mut lots: Vec<(usize, i32, i32)> = Vec::new();
        for (m, liste) in scene.objets.iter().enumerate() {
            if !liste.is_empty() && self.formes[m].is_some() {
                lots.push((m, (donnees.len() / PAR_INSTANCE) as i32, liste.len() as i32));
                for i in liste {
                    donnees.extend_from_slice(&i.pose.0);
                    donnees.extend_from_slice(&[i.teinte[0], i.teinte[1], i.teinte[2], i.eclat]);
                    donnees.extend_from_slice(&i.marque);
                }
            }
        }
        self.instances.remplir(&gl, &donnees);
        let mut grains = Vec::with_capacity(scene.grains.len() * PAR_GRAIN);
        scene.grains.iter().for_each(|g| self.pousser_grain(&mut grains, g, cam));
        self.grains.remplir(&gl, &grains);

        let lumiere = vue_lumiere(cam, ciel.vers);
        gl.disable(Gl::BLEND);
        gl.enable(Gl::DEPTH_TEST);
        gl.enable(Gl::CULL_FACE);
        gl.depth_mask(true);
        gl.depth_func(Gl::LEQUAL);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);

        // 1. Ombres portées.
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.ombres.0));
        gl.viewport(0, 0, TAILLE_OMBRES, TAILLE_OMBRES);
        gl.clear(Gl::DEPTH_BUFFER_BIT);
        gl.enable(Gl::POLYGON_OFFSET_FILL);
        gl.polygon_offset(1.5, 2.0);
        gl.use_program(Some(&self.p_ombre.p));
        self.p_ombre.matrice(&gl, "u_vers_lumiere", &lumiere);
        lots.iter().for_each(|l| self.lot(*l));
        gl.disable(Gl::POLYGON_OFFSET_FILL);

        // 2. Objets et eau, en aplats.
        let Some(t) = &self.toiles else { return Ok(()) };
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&t.objets));
        gl.viewport(0, 0, cam.lw, cam.lh);
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        gl.active_texture(Gl::TEXTURE0);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&self.ombres.1));
        self.eclairer(&self.p_objet, scene, cam, ciel, &lumiere);
        lots.iter().for_each(|l| self.lot(*l));
        if !scene.eaux.is_empty() {
            gl.disable(Gl::CULL_FACE);
            self.eclairer(&self.p_eau, scene, cam, ciel, &lumiere);
            let p = &self.p_eau;
            p.f1(&gl, "u_temps", (temps * 8.0).floor() / 8.0);
            p.f2(&gl, "u_origine", cam.x0 as f32, cam.y0 as f32);
            for (i, e) in scene.eaux.iter().enumerate() {
                for l in 0..3 {
                    p.f4(&gl, ["u_l0", "u_l1", "u_l2"][l], &e.pose.0[l * 4..l * 4 + 4]);
                }
                p.f3(&gl, "u_fond", e.fond);
                p.f3(&gl, "u_clair", e.clair);
                p.f1(&gl, "u_motif", e.motif as u8 as f32);
                p.f1(&gl, "u_groupe", 201.0 + (i % 50) as f32);
                let ondes: Vec<f32> = e.ondes.iter().take(MAX_ONDES).flatten().copied().collect();
                p.i1(&gl, "u_nb_ondes", ondes.len() as i32 / 4);
                if !ondes.is_empty() {
                    p.f4(&gl, "u_ondes", &ondes);
                }
                let f = &self.eaux[e.forme as usize];
                gl.bind_vertex_array(Some(&f.vao));
                gl.draw_elements_with_i32(Gl::TRIANGLES, f.nb, Gl::UNSIGNED_INT, 0);
            }
        }

        // 3. Ciel, contours et couleurs de l'heure.
        gl.disable(Gl::DEPTH_TEST);
        gl.disable(Gl::CULL_FACE);
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&t.finie));
        gl.use_program(Some(&self.p_composer.p));
        for (i, (nom, texture)) in
            [("u_couleur", &t.couleur), ("u_marque", &t.marque), ("u_profondeur", &t.profondeur)].into_iter().enumerate()
        {
            gl.active_texture(Gl::TEXTURE0 + i as u32);
            gl.bind_texture(Gl::TEXTURE_2D, Some(texture));
            self.p_composer.i1(&gl, nom, i as i32);
        }
        let p = &self.p_composer;
        p.f3(&gl, "u_haut", ciel.haut);
        p.f3(&gl, "u_bas", ciel.bas);
        p.f3(&gl, "u_ambiance", ciel.ambiance);
        p.f1(&gl, "u_nuit", ciel.nuit);
        p.f1(&gl, "u_temps", (temps * 6.0).floor() / 6.0);
        p.f2(&gl, "u_origine", cam.x0 as f32, cam.y0 as f32);
        p.f2(&gl, "u_taille", cam.lw as f32, cam.lh as f32);
        p.i1(&gl, "u_fond", fond as i32);
        gl.bind_vertex_array(Some(&self.vide));
        gl.draw_arrays(Gl::TRIANGLES, 0, 3);

        // 4. Visages, vapeur, cœurs…
        if !scene.grains.is_empty() {
            gl.enable(Gl::BLEND);
            gl.blend_func(Gl::ONE, Gl::ONE_MINUS_SRC_ALPHA);
            let p = &self.p_grain;
            gl.use_program(Some(&p.p));
            gl.active_texture(Gl::TEXTURE0);
            gl.bind_texture(Gl::TEXTURE_2D, Some(&self.planche));
            p.i1(&gl, "u_planche", 0);
            p.i1(&gl, "u_profondeur", 2);
            p.f2(&gl, "u_taille", cam.lw as f32, cam.lh as f32);
            // Moins teintés que le reste : les visages restent lisibles la nuit.
            p.f3(&gl, "u_ambiance", ciel.ambiance.map(|v| v + (1.0 - v) * 0.35));
            gl.bind_vertex_array(Some(&self.quad));
            gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.grains.gl));
            for i in 0..3 {
                let pas = PAR_GRAIN as i32 * 4;
                gl.vertex_attrib_pointer_with_i32(1 + i, 4, Gl::FLOAT, false, pas, i as i32 * 16);
            }
            gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, scene.grains.len() as i32);
            gl.disable(Gl::BLEND);
        }
        gl.bind_vertex_array(None);
        Ok(())
    }

    fn pousser_grain(&self, v: &mut Vec<f32>, g: &Grain, cam: &Camera) {
        let (x, y) = grille(g.p);
        let (genre, image, w, h) = match g.forme {
            Trace::Dessin(i) => {
                let c = self.cadres[i as usize];
                (0.0, (c[0] as f32, c[1] as f32), c[2] as f32, c[3] as f32)
            }
            Trace::Disque(rx, ry) => (1.0, (0.0, 0.0), (rx * 2.0).round().max(1.0), (ry * 2.0).round().max(1.0)),
        };
        let gauche = (x - w * 0.5).round() - cam.x0 as f32;
        let bas = (y - h * 0.5).round() - cam.y0 as f32;
        let prof = (g.p - cam.cible).scalaire(avant()) - g.devant;
        v.extend_from_slice(&[gauche, bas, profondeur(prof), genre]);
        v.extend_from_slice(&[g.couleur[0], g.couleur[1], g.couleur[2], g.alpha]);
        v.extend_from_slice(&[image.0, image.1, w, h]);
    }

    /// Réglages de lumière communs aux objets et à l'eau.
    fn eclairer(&self, p: &Programme, scene: &Scene, cam: &Camera, ciel: &Ciel, lumiere: &[f32; 16]) {
        let gl = &self.gl;
        gl.use_program(Some(&p.p));
        p.matrice(gl, "u_vue", &cam.vue);
        p.matrice(gl, "u_vers_lumiere", lumiere);
        p.f3(gl, "u_soleil", [ciel.vers.x, ciel.vers.y, ciel.vers.z]);
        p.i1(gl, "u_carte", 0);
        // Seules les lanternes les plus proches du centre de l'image éclairent autour d'elles.
        let mut lampes: Vec<&(V3, f32)> = scene.lampes.iter().filter(|l| l.1 > 0.01).collect();
        let loin = |l: &(V3, f32)| (l.0 - cam.cible).norme();
        lampes.sort_by(|a, b| loin(a).total_cmp(&loin(b)));
        lampes.truncate(MAX_LAMPES);
        p.i1(gl, "u_nb_lampes", lampes.len() as i32);
        if !lampes.is_empty() {
            let v: Vec<f32> = lampes.iter().flat_map(|(q, f)| [q.x, q.y, q.z, *f]).collect();
            p.f4(gl, "u_lampes", &v);
        }
    }

    /// Dessine `n` exemplaires d'un objet, à partir du rang `premier` dans le tampon.
    fn lot(&self, (m, premier, n): (usize, i32, i32)) {
        let (gl, Some(f)) = (&self.gl, &self.formes[m]) else { return };
        gl.bind_vertex_array(Some(&f.vao));
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.instances.gl));
        let pas = PAR_INSTANCE as i32 * 4;
        for i in 0..5 {
            gl.vertex_attrib_pointer_with_i32(3 + i, 4, Gl::FLOAT, false, pas, premier * pas + i as i32 * 16);
        }
        gl.draw_elements_instanced_with_i32(Gl::TRIANGLES, f.nb, Gl::UNSIGNED_INT, 0, n);
    }
}

/// Profondeur (0 devant, 1 au fond) d'un point situé à `d` unités derrière la cible.
fn profondeur(d: f32) -> f32 {
    d / crate::camera::PROFONDEUR * 0.5 + 0.5
}

/// Cadre de la carte d'ombres : il couvre ce que voit la caméra et avance par pas entiers, pour que
/// les ombres ne scintillent pas quand la vue glisse.
fn vue_lumiere(cam: &Camera, vers: V3) -> [f32; 16] {
    let (large, haut) = (cam.lw as f32 / GRAIN, cam.lh as f32 / GRAIN);
    let demi = ((large.max(haut) * 0.52 + 3.0) * 2.0).ceil() * 0.5;
    let x = V3::HAUT.croix(vers).unitaire();
    let y = vers.croix(x);
    let pas = 2.0 * demi / TAILLE_OMBRES as f32;
    let cale = |v: f32| (v / pas).round() * pas;
    let (cx, cy, cz) = (cale(cam.cible.scalaire(x)), cale(cam.cible.scalaire(y)), cam.cible.scalaire(vers));
    let (k, kz) = (1.0 / demi, 1.0 / 32.0);
    let mut m = [0.0; 16];
    for (i, (vx, vy, vz)) in [(x.x, y.x, vers.x), (x.y, y.y, vers.y), (x.z, y.z, vers.z)].into_iter().enumerate() {
        m[i * 4] = vx * k;
        m[i * 4 + 1] = vy * k;
        m[i * 4 + 2] = -vz * kz;
    }
    m[12] = -cx * k;
    m[13] = -cy * k;
    m[14] = cz * kz;
    m[15] = 1.0;
    m
}

fn texture(gl: &Gl, format: u32, w: i32, h: i32, filtre: u32) -> Result<WebGlTexture, JsValue> {
    let t = gl.create_texture().ok_or("texture refusée")?;
    gl.bind_texture(Gl::TEXTURE_2D, Some(&t));
    gl.tex_storage_2d(Gl::TEXTURE_2D, 1, format, w, h);
    for (cle, v) in [
        (Gl::TEXTURE_MIN_FILTER, filtre),
        (Gl::TEXTURE_MAG_FILTER, filtre),
        (Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE),
        (Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE),
    ] {
        gl.tex_parameteri(Gl::TEXTURE_2D, cle, v as i32);
    }
    Ok(t)
}

fn cadre(gl: &Gl, attaches: &[(u32, &WebGlTexture)]) -> Result<WebGlFramebuffer, JsValue> {
    let f = gl.create_framebuffer().ok_or("cadre refusé")?;
    gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&f));
    for (ou, t) in attaches {
        gl.framebuffer_texture_2d(Gl::FRAMEBUFFER, *ou, Gl::TEXTURE_2D, Some(t), 0);
    }
    Ok(f)
}

fn forme(gl: &Gl, m: &Maillage) -> Result<Forme, JsValue> {
    let vao = gl.create_vertex_array().ok_or("vao refusé")?;
    gl.bind_vertex_array(Some(&vao));
    let sommets = gl.create_buffer().ok_or("tampon refusé")?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&sommets));
    gl.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, &m.octets(), Gl::STATIC_DRAW);
    let pas = Maillage::OCTETS as i32;
    gl.vertex_attrib_pointer_with_i32(0, 3, Gl::FLOAT, false, pas, 0);
    gl.vertex_attrib_pointer_with_i32(1, 4, Gl::BYTE, true, pas, 12);
    gl.vertex_attrib_pointer_with_i32(2, 4, Gl::UNSIGNED_BYTE, true, pas, 16);
    for i in 0..8 {
        gl.enable_vertex_attrib_array(i);
        gl.vertex_attrib_divisor(i, if i < 3 { 0 } else { 1 });
    }
    indices(gl, &m.indices)?;
    gl.bind_vertex_array(None);
    Ok(Forme { vao, nb: m.indices.len() as i32 })
}

fn forme_eau(gl: &Gl, rayon: &dyn Fn(f32) -> f32) -> Result<Forme, JsValue> {
    let (sommets, ind) = nappe(rayon);
    let vao = gl.create_vertex_array().ok_or("vao refusé")?;
    gl.bind_vertex_array(Some(&vao));
    let b = gl.create_buffer().ok_or("tampon refusé")?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&b));
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &Float32Array::from(&sommets[..]), Gl::STATIC_DRAW);
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer_with_i32(0, 4, Gl::FLOAT, false, 0, 0);
    indices(gl, &ind)?;
    gl.bind_vertex_array(None);
    Ok(Forme { vao, nb: ind.len() as i32 })
}

fn indices(gl: &Gl, ind: &[u32]) -> Result<(), JsValue> {
    let b = gl.create_buffer().ok_or("tampon refusé")?;
    gl.bind_buffer(Gl::ELEMENT_ARRAY_BUFFER, Some(&b));
    gl.buffer_data_with_array_buffer_view(Gl::ELEMENT_ARRAY_BUFFER, &Uint32Array::from(ind), Gl::STATIC_DRAW);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maths::v3;

    #[test]
    fn cadre_des_ombres() {
        let cam = Camera::viser(v3(0.0, 0.0, 0.0), 2.0, 0.0, 390.0, 844.0);
        let vers = v3(-0.4, 0.86, 0.46).unitaire();
        let m = vue_lumiere(&cam, vers);
        let point = |p: V3| -> [f32; 3] { std::array::from_fn(|l| m[l] * p.x + m[4 + l] * p.y + m[8 + l] * p.z + m[12 + l]) };
        // Un point plus haut vers la lumière est plus proche d'elle (profondeur plus petite).
        assert!(point(vers * 3.0)[2] < point(V3::ZERO)[2]);
        for p in [v3(4.0, 0.0, 3.0), v3(-4.0, 3.2, -6.5), v3(4.0, 0.0, -3.0)] {
            let q = point(p);
            assert!(q.iter().all(|v| v.abs() <= 1.0), "{p:?} hors du cadre : {q:?}");
        }
    }
}
