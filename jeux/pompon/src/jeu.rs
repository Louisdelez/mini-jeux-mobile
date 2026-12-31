//! Le jeu vu par le joueur : relie la maison, la page, les sons et la sauvegarde.

use js_sys::Date;
use wasm_bindgen::{Clamped, JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData, Storage, Window};

use crate::accueil::Accueil;
use crate::audio::{Alentours, Audio};
use crate::decor::{Cotes, Decoration, LIEUX, Lieu, Zone};
use crate::interface::{Action, Case, Detail, Interface, Page, Valeur};
use crate::maths::{Hasard, hache};
use crate::meubles::{Article, PAPIERS, SOLS, TAPIS, papier, sol, tapis};
use crate::minijeux::{self, MiniJeu};
use crate::monde::{self, Evenement, Monde, Son};
use crate::musique::{Disque, POCHETTE};
use crate::objets::{GRAINES, PLATS, POT, gouter, grande, nommee, pot};
use crate::paroles::{self, FACTEUR, HISTOIRES, LETTRES, NOMS, REVES, SOUFFLE, remplir};
use crate::partie::{Besoin, Habitude, Partie, Pompon};
use crate::pompon::{Allure, Bouche, Bras, CHAPEAUX, FORMES, Pose, Stade, TEINTES, Yeux, dessiner, oeuf};
use crate::rendu::Cadre;
use crate::scene::Scene;
use crate::temps::{Instant, Meteo, Saison, date_du, saison_du};
use crate::toile::Image;

const CLE_PARTIE: &str = "pompon/partie";
const CLE_MUSIQUE: &str = "pompon/musique";
const CLE_SONS: &str = "pompon/son";
const CLE_DISQUE: &str = "pompon/disque";

/// Les conseils, donnés une seule fois chacun (bits de `Partie::conseils`).
const CARESSER: u32 = 1;
const PIECES: u32 = 1 << 1;
const MANGER: u32 = 1 << 2;
const LAVER: u32 = 1 << 3;
const DORMIR: u32 = 1 << 4;
const PLANTER: u32 = 1 << 5;
const JOUER: u32 = 1 << 6;
const COURRIER: u32 = 1 << 7;
const REPOSER: u32 = 1 << 8;

/// Étoiles glissées dans l'enveloppe du jour, et offertes quand il grandit.
const TIMBRE: u32 = 10;
const FETE: u32 = 20;

#[derive(Clone, Copy, PartialEq)]
enum Etape {
    Attente,
    Accueil,
    Jeu,
}

/// Ce qui se passe quand l'image s'est refermée en rond, avant de se rouvrir.
#[derive(Clone, Copy, PartialEq)]
enum Rideau {
    Entrer,
    Adopter,
    Effacer,
}

#[derive(Clone, Copy, PartialEq)]
enum Ecran {
    Rien,
    Naissance,
    Renommer,
    Fiche,
    Menu,
    Frigo,
    Armoire,
    Maison(usize),
    Album,
    Reglages,
    Effacer,
    Coffre,
    Bravo(usize, u32),
    /// Histoire, et phrase en cours.
    Histoire(usize, usize),
    Disques,
    Graines(u8),
    Nid,
    Lettre,
    Copain(usize),
    Grandi(Stade),
}

/// Ce que fait un bouton du panneau.
#[derive(Clone, Copy, PartialEq)]
enum Acte {
    Fermer,
    Ouvrir(Ecran),
    Baptiser,
    Idee,
    Acheter(u8),
    Coiffer(u8),
    Poser(u8),
    Jouer(usize),
    Suite,
    Eteindre,
    Planter(u8),
    Adopter,
    Rentrer(usize),
    Effacer,
}

pub struct Jeu {
    fenetre: Window,
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    ui: Interface,
    audio: Audio,
    cadre: Cadre,
    scene: Scene,
    accueil: Accueil,
    monde: Monde,
    hasard: Hasard,
    etape: Etape,
    ecran: Ecran,
    rideau: Option<(Rideau, f32)>,
    /// Case choisie dans la grille, et ce que font les boutons.
    choisi: Option<usize>,
    actes: Vec<Acte>,
    /// Ce qu'il portait et l'allure de la maison avant d'essayer autre chose.
    garde: Option<(u8, Decoration)>,
    disque: usize,
    /// Histoires lues depuis l'ouverture du jeu.
    lues: usize,

    w: f32,
    h: f32,
    finesse: f32,
    large: bool,
    /// Taille d'un pixel d'art, en pixels CSS.
    p: f32,
    doigt: Option<i32>,

    avant: f64,
    seconde: f32,
    sauvee: f32,
    repit: f32,
}

fn stockage(f: &Window) -> Option<Storage> {
    f.local_storage().ok().flatten()
}

/// L'instant, à la montre du joueur, et les secondes écoulées depuis 1970.
fn instant() -> (Instant, f64) {
    let d = Date::new_0();
    let s = d.get_time() / 1000.0;
    let local = s - d.get_timezone_offset() * 60.0;
    let jour = (local / 86_400.0).floor() as i64;
    let date = date_du(jour);
    (Instant { jour, heure: (local.rem_euclid(86_400.0) / 3600.0) as f32, saison: saison_du(date.1), date }, s)
}

/// Une image réduite `k` fois, sans lissage.
fn reduire(i: &Image, k: i32) -> Image {
    let mut r = Image::new(i.w / k, i.h / k);
    for y in 0..r.h {
        for x in 0..r.w {
            r.px[(y * r.w + x) as usize] = i.lire(x * k + k / 2, y * k + k / 2);
        }
    }
    r
}

/// Un échantillon de papier peint ou de sol, aux coins arrondis.
fn echantillon(f: impl Fn(i32, i32) -> u32) -> Image {
    let (w, h) = (34, 25);
    let mut i = Image::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let coin = (x.min(w - 1 - x) + y.min(h - 1 - y)) < 2;
            if !coin {
                i.point(x, y, f(x - w / 2, y));
            }
        }
    }
    i
}

/// Le portrait d'un pompon, sans le vide autour.
fn portrait(a: Allure, pose: Pose) -> Image {
    dessiner(&a, &pose).rogner().0
}

fn age(p: &Pompon, jour: i64) -> String {
    match jour - p.ne_le {
        n if n <= 0 => "Né aujourd’hui".into(),
        1 => "Né hier".into(),
        n => format!("Né il y a {n} jours"),
    }
}

impl Jeu {
    pub fn new(fenetre: Window, canvas: HtmlCanvasElement) -> Result<Jeu, JsValue> {
        let doc = fenetre.document().ok_or("page absente")?;
        let ui = Interface::new(doc)?;
        let ctx: CanvasRenderingContext2d = canvas.get_context("2d")?.ok_or("pas de toile")?.dyn_into()?;
        let lu = |cle: &str| stockage(&fenetre).and_then(|s| s.get_item(cle).ok().flatten());
        let graine = Date::now() as u64;
        let audio = Audio::new(lu(CLE_MUSIQUE).as_deref() != Some("0"), lu(CLE_SONS).as_deref() != Some("0"), graine);
        let disque = lu(CLE_DISQUE).and_then(|d| d.parse().ok()).filter(|d| *d < POCHETTE.len()).unwrap_or(0);
        let (instant, maintenant) = instant();
        let mut partie = lu(CLE_PARTIE).as_deref().and_then(Partie::lire).unwrap_or_else(|| Partie::new(graine, maintenant));
        partie.passer(maintenant);
        let monde = Monde::new(partie, instant, maintenant, graine);
        let mut jeu = Jeu {
            ui,
            audio,
            cadre: Cadre::default(),
            scene: Scene::new(),
            accueil: Accueil::default(),
            monde,
            hasard: Hasard::new(graine ^ 3),
            etape: Etape::Attente,
            ecran: Ecran::Rien,
            rideau: None,
            choisi: None,
            actes: Vec::new(),
            garde: None,
            disque,
            lues: 0,
            w: 1.0,
            h: 1.0,
            finesse: 1.0,
            large: false,
            p: 2.0,
            doigt: None,
            avant: 0.0,
            seconde: 0.0,
            sauvee: 0.0,
            repit: 2.5,
            fenetre,
            canvas,
            ctx,
        };
        jeu.mesurer();
        jeu.rafraichir();
        jeu.ui.etoiles(jeu.monde.partie.etoiles, false);
        Ok(jeu)
    }

    fn nom(&self) -> String {
        self.monde.partie.moi().nom.clone()
    }

    /// Une phrase où `{nom}` est celui du pompon.
    fn dit(&self, texte: &str) -> String {
        remplir(texte, &self.monde.partie.moi().nom)
    }

    // ---------- Écran ----------

    fn taille(&self) -> (f32, f32) {
        (self.canvas.client_width().max(1) as f32, self.canvas.client_height().max(1) as f32)
    }

    /// Taille des pixels d'art : toujours un nombre entier de pixels réels.
    pub fn mesurer(&mut self) {
        let finesse = self.fenetre.device_pixel_ratio().max(1.0) as f32;
        let (w, h) = self.taille();
        let z = (w / 184.0).min(h / 300.0).max((w.min(h) / 230.0).min(2.0));
        self.p = (z * finesse + 0.02).floor().max(1.0) / finesse;
        (self.w, self.h, self.finesse) = (w, h, finesse);
        let (cw, ch) = ((w / self.p).ceil() as i32, (h / self.p).ceil() as i32);
        self.cadre.tailler(cw, ch);
        self.canvas.set_width(cw as u32);
        self.canvas.set_height(ch as u32);
        // Le canvas dépasse d'une fraction de pixel plutôt que d'être étiré.
        let s = self.canvas.style();
        let _ = s.set_property("width", &format!("{}px", cw as f32 * self.p));
        let _ = s.set_property("height", &format!("{}px", ch as f32 * self.p));
        self.ui.regler_pixel(self.p);
        self.large = cw >= 500;
        self.ui.corps("large", self.large);
        let bas = (self.ui.haut_des_pieces() / self.p) as i32;
        self.monde.cotes = Cotes::new(cw, ch, bas.clamp(ch / 2, ch));
        self.monde.inviter();
        self.elever();
    }

    fn fenetre_change(&self) -> bool {
        let corps = self.fenetre.document().and_then(|d| d.body());
        let Some(c) = corps else { return false };
        (c.client_width() as f32 - self.w).abs() > 0.5 || (c.client_height() as f32 - self.h).abs() > 0.5 || (self.fenetre.device_pixel_ratio().max(1.0) as f32 - self.finesse).abs() > 0.01
    }

    /// Le panneau ne cache jamais le pompon : la vue monte d'autant. Sur un écran large, il s'ouvre à côté.
    fn elever(&mut self) {
        let q = self.monde.cotes;
        self.scene.vise = if self.large || matches!(self.ecran, Ecran::Rien | Ecran::Naissance | Ecran::Renommer) {
            0.0
        } else {
            let haut = self.ui.haut_du_panneau() / self.p;
            ((q.sol + 16) as f32 - haut).clamp(0.0, (q.sol - 92).max(0) as f32).round()
        };
    }

    fn au_monde(&self, x: f32, y: f32) -> (f32, f32) {
        let q = self.monde.cotes;
        (x / self.p - q.cx as f32, y / self.p + self.cadre.cy as f32 - q.sol as f32)
    }

    // ---------- Une image ----------

    pub fn image(&mut self, t: f64) -> Result<(), JsValue> {
        // Écrans à 120 images par seconde : une sur deux suffit, et le téléphone chauffe moins.
        if t - self.avant < 10.0 && self.avant > 0.0 {
            return Ok(());
        }
        let dt = ((t - self.avant) / 1000.0).clamp(0.0, 0.05) as f32;
        self.avant = t;
        if self.fenetre_change() {
            self.canvas.style().remove_property("width")?;
            self.canvas.style().remove_property("height")?;
            self.mesurer();
        }
        self.seconde -= dt;
        if self.seconde <= 0.0 {
            self.seconde = 1.0;
            self.chaque_seconde();
        }
        self.tirer_rideau(dt);
        if self.etape == Etape::Jeu {
            self.monde.calme = self.ecran != Ecran::Rien;
            self.monde.avancer(dt);
            self.raconter();
            self.guider();
            self.conseiller(dt);
            self.sauvee += dt;
            if self.sauvee > 15.0 {
                self.sauver();
            }
        } else {
            self.monde.t += dt;
        }
        self.ui.avancer(dt);

        let milieu = if self.etape == Etape::Jeu {
            self.scene.peindre(&self.monde, &mut self.cadre, dt);
            let q = self.monde.cotes;
            (q.cx + self.monde.acteur.x as i32, q.sol - 28)
        } else {
            let bas = self.monde.cotes.bas - 4;
            let m = self.accueil.peindre(&self.monde, &mut self.cadre, bas);
            self.cadre.finir([1.0; 3], 0.0);
            m
        };
        if let Some((_, t)) = self.rideau {
            self.cadre.iris(milieu.0, milieu.1, ((t - 0.5).abs() * 2.0).powi(2));
        }
        let image = ImageData::new_with_u8_clamped_array_and_sh(Clamped(&self.cadre.sortie), self.cadre.w as u32, self.cadre.h as u32)?;
        self.ctx.put_image_data(&image, 0.0, 0.0)?;

        if self.etape == Etape::Attente {
            self.etape = Etape::Accueil;
            self.ui.corps("attente", false);
            self.ui.corps("accueil", true);
        }
        let disque = self.musique();
        let a = self.alentours();
        self.audio.avancer(disque, a);
        Ok(())
    }

    fn musique(&self) -> Disque {
        let m = &self.monde;
        if self.etape == Etape::Jeu {
            if m.jeu.is_some() {
                return Disque::Jeu;
            }
            if m.dort() || m.souffle().is_some() || matches!(self.ecran, Ecran::Histoire(..)) {
                return Disque::Dodo;
            }
        }
        POCHETTE[self.disque].1.unwrap_or_else(|| Disque::du_moment(m.instant.moment()))
    }

    fn alentours(&self) -> Alentours {
        let m = &self.monde;
        let jardin = m.lieu == Lieu::Jardin;
        Alentours {
            bain: (m.lieu == Lieu::Bain) as u8 as f32,
            pluie: (m.meteo == Meteo::Pluie) as u8 as f32,
            vent: match (m.instant.saison, m.meteo) {
                (Saison::Hiver, _) => 0.8,
                (_, Meteo::Pluie) => 0.6,
                _ => 0.4,
            },
            nuit: m.instant.nuit(),
            dedans: !jardin,
            hiver: m.instant.saison == Saison::Hiver,
            dodo: m.dort(),
        }
    }

    fn tirer_rideau(&mut self, dt: f32) {
        let Some((r, avant)) = self.rideau else { return };
        let t = avant + dt / 1.1;
        self.rideau = (t < 1.0).then_some((r, t));
        if avant < 0.5 && t >= 0.5 {
            match r {
                Rideau::Entrer => self.entrer(),
                Rideau::Adopter => {
                    let garde = self.monde.t;
                    self.monde.partie.adopter();
                    self.renouveler(garde);
                    self.sauver();
                }
                Rideau::Effacer => {
                    let (_, maintenant) = instant();
                    self.monde.partie = Partie::new(Date::now() as u64, maintenant);
                    self.renouveler(self.monde.t);
                    self.sauver();
                    self.ui.etoiles(self.monde.partie.etoiles, false);
                }
            }
        }
    }

    /// Repart de la partie, au salon : un nouvel œuf vient d'arriver.
    fn renouveler(&mut self, t: f32) {
        let (q, maintenant) = instant();
        let cotes = self.monde.cotes;
        let partie = self.monde.partie.clone();
        self.monde = Monde::new(partie, q, maintenant, self.hasard.entier(1 << 30) as u64);
        self.monde.cotes = cotes;
        self.monde.t = t;
        self.monde.inviter();
        self.repit = 1.5;
        self.rafraichir();
    }

    fn entrer(&mut self) {
        self.etape = Etape::Jeu;
        self.ui.corps("accueil", false);
        self.rafraichir();
        self.repit = 5.5;
        let p = self.monde.partie.moi();
        if p.stade == Stade::Oeuf {
            self.repit = 1.2;
        } else if p.nom.is_empty() {
            self.ouvrir(Ecran::Naissance);
        } else {
            let n = self.hasard.entier(12);
            let m = self.dit(paroles::bonjour(self.monde.instant.moment(), self.monde.dort(), n));
            self.ui.conseiller(&m, 5.0);
            self.monde.coeurs(3);
            self.audio.joue(Son::Couine(1.1));
        }
    }

    fn chaque_seconde(&mut self) {
        let (q, maintenant) = instant();
        self.monde.regler_heure(q, maintenant);
        self.rafraichir();
        if q.reveillon() && self.etape == Etape::Jeu && self.hasard.chance(if self.monde.lieu == Lieu::Jardin { 0.5 } else { 0.12 }) {
            self.audio.boum();
        }
        // Couleur des bords de l'écran, pour les barres du téléphone.
        let s = &self.cadre.sortie;
        let (w, h) = (self.cadre.w as usize, self.cadre.h as usize);
        if s.len() >= w * h * 4 && w > 8 {
            let bord = |y: usize| {
                let somme = (0..w).step_by(4).fold([0u32; 4], |a, x| {
                    let i = (y * w + x) * 4;
                    [a[0] + s[i] as u32, a[1] + s[i + 1] as u32, a[2] + s[i + 2] as u32, a[3] + 1]
                });
                // Arrondi : la nuance ne change pas sans cesse.
                let [r, v, b] = [0, 1, 2].map(|k| (somme[k] / somme[3]) & 0xF0 | 8);
                r << 16 | v << 8 | b
            };
            let (a, b) = (bord(0), bord(h - 1));
            if s[3] == 255 {
                self.ui.teindre(a, b);
            }
        }
    }

    /// Met à jour ce que montrent la barre et les boutons.
    fn rafraichir(&mut self) {
        let m = &self.monde;
        let p = m.partie.moi();
        let b = |b: Besoin| p.besoin(b);
        self.ui.niveaux([b(Besoin::Ventre), b(Besoin::Propre), b(Besoin::Joie), b(Besoin::Repos), 1.0, b(Besoin::Calin)]);
        self.ui.prenom(&p.nom);
        self.ui.piece(m.lieu.rang());
        self.ui.corps("oeuf", m.oeuf());
        self.ui.corps("anonyme", p.nom.is_empty());
        self.ui.corps("jeu", m.jeu.is_some() || m.souffle().is_some());
        let attend = m.partie.courrier < m.instant.jour || m.partie.oeuf.is_some() || m.partie.pots.iter().any(|p| p.mur());
        self.ui.neuf("p-4", attend && m.lieu != Lieu::Jardin);
    }

    /// Le mot du haut pendant un petit jeu ou le souffle.
    fn guider(&mut self) {
        let mot = if let Some((phase, _, _)) = self.monde.souffle() {
            SOUFFLE[phase].to_string()
        } else if let Some(j) = &self.monde.jeu {
            match j.rang {
                0 => format!("{} étoile{}", j.score, if j.score > 1 { "s" } else { "" }),
                1 => if j.score == 0 { "Écoute…".into() } else { format!("{} notes", j.score) },
                _ => format!("Trouvé {} fois", j.score),
            }
        } else {
            return;
        };
        self.ui.guider(&mot);
    }

    // ---------- Ce qui vient d'arriver ----------

    fn raconter(&mut self) {
        for e in std::mem::take(&mut self.monde.evenements) {
            match e {
                Evenement::Son(s) => {
                    self.audio.joue(s);
                    if matches!(s, Son::Ronron | Son::Craque) {
                        self.vibrer(8);
                    }
                }
                Evenement::Toucher(z) => self.toucher(z),
                Evenement::Recolte(g) => {
                    let g = &GRAINES[g as usize];
                    if let Some(p) = g.plat {
                        self.ui.annoncer(Some(&gouter(p)), "Belle récolte !", &format!("{} × {}", PLATS[p as usize].nom, g.nombre), 2.6);
                    }
                    self.sauver();
                }
                Evenement::Copain(n) => self.ouvrir(Ecran::Copain(n)),
                Evenement::Arrive(l) => {
                    self.ui.taire_conseil();
                    self.ui.piece(l.rang());
                    self.repit = 1.2;
                    self.rafraichir();
                }
                Evenement::Eclos => {
                    self.monde.partie.etoiles += FETE;
                    self.ui.etoiles(self.monde.partie.etoiles, true);
                    self.rafraichir();
                    self.sauver();
                    self.ouvrir(Ecran::Naissance);
                }
                Evenement::Grandi(s) => {
                    self.monde.partie.etoiles += FETE;
                    self.ui.etoiles(self.monde.partie.etoiles, true);
                    self.ouvrir(Ecran::Grandi(s));
                    self.sauver();
                }
                Evenement::Gagne(_) => {
                    self.ui.etoiles(self.monde.partie.etoiles, true);
                    self.audio.joue(Son::Etoile);
                }
                Evenement::Prefere(p) => {
                    let mot = self.dit("Le goûter préféré de {nom}");
                    self.ui.annoncer(Some(&gouter(p)), PLATS[p as usize].nom, &mot, 3.6);
                }
                Evenement::Rassasie => {
                    let mot = self.dit("{nom} a le ventre bien rond. Plus tard !");
                    self.ui.conseiller(&mot, 2.6);
                }
                Evenement::Propre => {
                    let mot = self.dit("{nom} est tout propre, et tout gonflé !");
                    self.ui.conseiller(&mot, 2.8);
                    self.sauver();
                }
                Evenement::Endormi => {
                    if self.monde.partie.conseils & REPOSER == 0 {
                        self.monde.partie.conseils |= REPOSER;
                        let mot = self.dit("Bonne nuit, {nom}. Tu peux rester, ou revenir demain : la lampe le réveille.");
                        self.ui.conseiller(&mot, 6.0);
                    } else {
                        let mot = self.dit("Bonne nuit, {nom}…");
                        self.ui.conseiller(&mot, 2.6);
                    }
                    self.sauver();
                }
                Evenement::Reveil(repose) => {
                    if repose {
                        let n = self.hasard.entier(REVES.len());
                        let mot = self.dit(REVES[n]);
                        self.ui.conseiller(&mot, 4.5);
                    }
                    self.sauver();
                }
                Evenement::SouffleFini => {
                    self.rafraichir();
                    self.ui.conseiller("Voilà. C’était bien, de respirer ensemble.", 4.0);
                }
                Evenement::JeuFini(rang, score) => {
                    self.rafraichir();
                    self.ouvrir(Ecran::Bravo(rang, score));
                    self.sauver();
                }
                Evenement::Oeuf => {
                    if let (Etape::Jeu, Some(t)) = (self.etape, self.monde.partie.oeuf) {
                        self.ui.annoncer(Some(&reduire(&oeuf(t, 0, 0.0, 0.0).rogner().0, 2)), "Oh ! Un œuf !", "Il attend dans le nid, au jardin.", 5.0);
                        self.audio.joue(Son::Eclosion);
                    }
                }
            }
        }
    }

    fn toucher(&mut self, z: Zone) {
        match z {
            Zone::Coffre => self.ouvrir(Ecran::Coffre),
            Zone::Disque => self.ouvrir(Ecran::Disques),
            Zone::Frigo => self.ouvrir(Ecran::Frigo),
            Zone::Armoire => self.ouvrir(Ecran::Armoire),
            Zone::Livres => {
                let n = (hache(self.monde.instant.jour as u64, 12) as usize + self.lues) % HISTOIRES.len();
                if !self.monde.dort() {
                    self.monde.acteur.action = monde::Action::Ecoute(0.0);
                }
                self.ouvrir(Ecran::Histoire(n, 0));
            }
            Zone::Veilleuse => {
                self.monde.souffler();
                self.commencer();
                self.ui.annoncer(None, "Respire avec lui", "Il se gonfle : inspire. Il s’aplatit : souffle.", 4.0);
            }
            Zone::Pot(n) => self.ouvrir(Ecran::Graines(n)),
            Zone::Nid if self.monde.partie.oeuf.is_some() => self.ouvrir(Ecran::Nid),
            Zone::Nid => self.ui.conseiller("Un nid douillet, tout vide. Quand on s’aime fort, il s’y passe des choses.", 4.5),
            Zone::Boite => {
                let jour = self.monde.instant.jour;
                if self.monde.partie.courrier < jour {
                    self.monde.partie.courrier = jour;
                    self.monde.partie.etoiles += TIMBRE;
                    self.ui.etoiles(self.monde.partie.etoiles, true);
                    self.audio.joue(Son::Coeur);
                }
                self.ouvrir(Ecran::Lettre);
            }
            Zone::Lampe => {}
        }
    }

    /// Un petit jeu ou le souffle commence : la page s'efface.
    fn commencer(&mut self) {
        self.ui.taire_conseil();
        self.guider();
        self.rafraichir();
    }

    fn vibrer(&self, ms: u32) {
        // Un petit frisson, sur les téléphones qui savent le faire.
        let n = self.fenetre.navigator();
        if let Ok(f) = js_sys::Reflect::get(&n, &"vibrate".into()) {
            if let Some(f) = f.dyn_ref::<js_sys::Function>().filter(|_| self.audio.sons) {
                let _ = f.call1(&n, &(ms as f64).into());
            }
        }
    }

    // ---------- Conseils ----------

    /// Un mot d'aide, une seule fois, quand il peut servir.
    fn conseiller(&mut self, dt: f32) {
        if self.ecran != Ecran::Rien || self.ui.conseil_ouvert() || self.monde.jeu.is_some() || self.monde.occupe() || self.rideau.is_some() {
            return;
        }
        self.repit -= dt;
        if self.repit > 0.0 {
            return;
        }
        let m = &self.monde;
        if m.oeuf() {
            // Pour l'œuf, le mot revient tant qu'on n'a pas compris.
            if m.partie.moi().chaleur < 0.15 {
                self.ui.conseiller("Un œuf ! Caresse sa coquille, pour lui tenir chaud.", 6.0);
            }
            self.repit = 9.0;
            return;
        }
        let ici = |l: Lieu| m.lieu == l && !m.dort();
        let liste = [
            (CARESSER, ici(Lieu::Salon), "Passe ton doigt sur son poil, encore et encore. Il adore ça."),
            (PIECES, ici(Lieu::Salon), "En bas, les pièces de la maison. Leur dessin pâlit quand vient une petite envie."),
            (MANGER, ici(Lieu::Cuisine), "Touche un goûter pour le servir. Les fraises ne manquent jamais."),
            (LAVER, ici(Lieu::Bain), "Frotte-le avec l’éponge, puis rince la mousse avec la douche."),
            (DORMIR, ici(Lieu::Chambre), "La lampe champignon éteint la lumière. Les livres sont pleins d’histoires."),
            (COURRIER, ici(Lieu::Jardin) && m.partie.courrier < m.instant.jour, "Il y a du courrier ! Touche la boîte rose."),
            (PLANTER, ici(Lieu::Jardin), "Touche un pot pour y planter une graine, puis touche-le encore pour l’arroser."),
            (JOUER, ici(Lieu::Salon), "Lance-lui le ballon, ou ouvre le coffre à jouets : il y a trois petits jeux."),
        ];
        let conseils = m.partie.conseils;
        if let Some((bit, _, texte)) = liste.into_iter().find(|(b, quand, _)| *quand && conseils & b == 0) {
            self.monde.partie.conseils |= bit;
            self.ui.conseiller(texte, 6.5);
            self.repit = 7.0;
        } else {
            self.repit = 1.0;
        }
    }

    // ---------- Doigts et clavier ----------

    pub fn poser_doigt(&mut self, id: i32, x: f32, y: f32) {
        self.audio.activer();
        if self.doigt.is_some() || self.rideau.is_some() {
            return;
        }
        match self.etape {
            Etape::Attente => {}
            Etape::Accueil => self.commander("entrer", 0),
            Etape::Jeu if self.ecran != Ecran::Rien => self.fermer(),
            Etape::Jeu => {
                self.doigt = Some(id);
                self.ui.taire_conseil();
                let zones = self.scene.zones(&self.monde);
                let (x, y) = self.au_monde(x, y);
                self.monde.poser(x, y, &zones);
            }
        }
    }

    pub fn bouger_doigt(&mut self, id: i32, x: f32, y: f32) {
        if self.doigt == Some(id) {
            let (x, y) = self.au_monde(x, y);
            self.monde.bouger(x, y);
        }
    }

    pub fn lever_doigt(&mut self, id: i32, annule: bool) {
        if self.doigt == Some(id) {
            self.doigt = None;
            if annule { self.monde.oublier() } else { self.monde.lever() }
        }
    }

    pub fn tout_lacher(&mut self) {
        self.doigt = None;
        self.monde.oublier();
    }

    /// Renvoie vrai si la touche a servi.
    pub fn touche(&mut self, cle: &str) -> bool {
        self.audio.activer();
        if self.ui.ecrit() {
            if cle == "Enter" {
                self.agir(Acte::Baptiser);
                return true;
            }
            return false;
        }
        if self.rideau.is_some() {
            return false;
        }
        match (self.etape, cle) {
            (Etape::Accueil, "Enter" | " ") => self.commander("entrer", 0),
            (Etape::Jeu, "Escape") if self.monde.jeu.is_some() || self.monde.souffle().is_some() => self.commander("quitter", 0),
            (Etape::Jeu, "Escape") => self.fermer(),
            (Etape::Jeu, "ArrowLeft" | "ArrowRight") if self.ecran == Ecran::Rien => {
                let n = self.monde.lieu.rang() + if cle == "ArrowRight" { 1 } else { LIEUX.len() - 1 };
                if n % LIEUX.len() != 0 || cle == "ArrowLeft" && self.monde.lieu.rang() == 1 {
                    self.monde.aller(LIEUX[n % LIEUX.len()]);
                }
            }
            _ => return false,
        }
        true
    }

    // ---------- Boutons de la page ----------

    pub fn commander(&mut self, cmd: &str, n: usize) {
        self.audio.activer();
        if self.rideau.is_some() {
            return;
        }
        match cmd {
            "entrer" if self.etape == Etape::Accueil => {
                self.audio.joue(Son::Trouve);
                self.rideau = Some((Rideau::Entrer, 0.0));
            }
            _ if self.etape != Etape::Jeu => {}
            "aller" => {
                if let Some(l) = LIEUX.get(n) {
                    self.monde.aller(*l);
                }
            }
            "fiche" => self.ouvrir(Ecran::Fiche),
            "menu" => self.ouvrir(Ecran::Menu),
            "fermer" => self.fermer(),
            "quitter" => {
                self.audio.clic();
                self.monde.jeu = None;
                self.monde.acteur.x = 0.0;
                self.monde.arreter();
                self.rafraichir();
            }
            "onglet" => {
                self.audio.clic();
                self.rendre();
                if let Ecran::Maison(_) = self.ecran {
                    self.ecran = Ecran::Maison(n);
                }
                self.choisi = None;
                self.montrer();
            }
            "case" => self.choisir(n),
            "action" => {
                if let Some(a) = self.actes.get(n) {
                    self.agir(*a);
                }
            }
            "ligne" | "moins" | "plus" => self.regler(n, cmd),
            _ => {}
        }
    }

    // ---------- Le panneau ----------

    fn ouvrir(&mut self, e: Ecran) {
        self.tout_lacher();
        self.audio.page();
        self.ui.taire_ruban();
        self.ui.taire_conseil();
        self.rendre();
        self.ecran = e;
        self.choisi = None;
        match e {
            Ecran::Naissance => self.ui.regler_nom(""),
            Ecran::Renommer => self.ui.regler_nom(&self.nom()),
            Ecran::Maison(_) if self.monde.lieu == Lieu::Jardin => self.monde.aller(Lieu::Salon),
            _ => {}
        }
        if matches!(e, Ecran::Armoire | Ecran::Maison(_)) {
            self.garde = Some((self.monde.partie.moi().chapeau, self.monde.partie.deco));
        }
        self.montrer();
    }

    /// Ce qu'on essayait sans l'avoir acheté retourne au magasin.
    fn rendre(&mut self) {
        if let Some((chapeau, deco)) = self.garde {
            self.monde.partie.moi_mut().chapeau = chapeau;
            self.monde.partie.deco = deco;
        }
    }

    fn fermer(&mut self) {
        if matches!(self.ecran, Ecran::Naissance | Ecran::Rien) {
            return;
        }
        self.rendre();
        self.garde = None;
        if matches!(self.ecran, Ecran::Histoire(..)) {
            self.monde.arreter();
        }
        self.ecran = Ecran::Rien;
        self.ui.fermer();
        self.scene.vise = 0.0;
        self.repit = self.repit.max(1.5);
        self.rafraichir();
        self.sauver();
    }

    /// Le rayon de décoration ouvert : articles, ce qu'on a déjà, ce qui est posé.
    fn rayon(&self, onglet: usize) -> (&'static [Article], u32, u8) {
        let p = &self.monde.partie;
        let n = Decoration::piece(self.monde.lieu).unwrap_or(0);
        match onglet {
            0 => (&PAPIERS, p.papiers, p.deco.papiers[n]),
            1 => (&SOLS, p.sols, p.deco.sols[n]),
            _ => (&TAPIS, p.tapis, p.deco.tapis[(n == 3) as usize]),
        }
    }

    fn montrer(&mut self) {
        let mut actes: Vec<(Acte, Action)> = Vec::new();
        let p = &self.monde.partie;
        let moi = p.moi();
        let riche = |prix: u32| p.etoiles >= prix;
        let case = |n: usize, image: Image, nom: &str, note: String| Case { image, nom: nom.into(), note, choisi: self.choisi == Some(n), marque: None };
        let mut page = match self.ecran {
            Ecran::Rien => return,
            Ecran::Naissance => {
                actes.push((Acte::Idee, Action::new("Une idée ?")));
                actes.push((Acte::Baptiser, Action::premiere("C’est son nom !")));
                Page { classe: "nommer", titre: "Bonjour, toi !".into(), texte: "Comment s’appelle ce petit pompon ?".into(), fermee: true, ..Page::default() }
            }
            Ecran::Renommer => {
                actes.push((Acte::Idee, Action::new("Une idée ?")));
                actes.push((Acte::Baptiser, Action::premiere("Voilà")));
                Page { classe: "nommer", titre: "Un autre nom ?".into(), ..Page::default() }
            }
            Ecran::Fiche => {
                let quoi = match moi.stade {
                    Stade::Oeuf => "Un œuf",
                    Stade::Bebe => "Bébé pompon",
                    Stade::Petit => "Petit pompon",
                    Stade::Grand => paroles::forme(moi.forme).0,
                };
                let mut texte = format!("{quoi} · {}\n{}\nGoûter préféré : ", TEINTES[moi.teinte as usize].nom.to_lowercase(), age(moi, self.monde.instant.jour));
                texte.push_str(&if moi.devine { PLATS[moi.prefere as usize].nom.to_lowercase() } else { "mystère…".into() });
                let grand = moi.stade == Stade::Grand;
                Page {
                    titre: moi.nom.clone(),
                    detail: Some(Detail {
                        image: Some(portrait(moi.allure(), Pose { bouche: Bouche::Ouverte, bras: Bras::Coucou, ..Pose::DEBOUT })),
                        nom: if grand { "Votre amitié".into() } else { "Il grandit…".into() },
                        coeurs: grand.then(|| moi.coeurs()),
                        chemin: (!grand || moi.coeurs() < 5).then(|| moi.chemin()),
                        texte,
                    }),
                    ..Page::default()
                }
            }
            Ecran::Menu => {
                let liste = ["Décorer", "Album", "Réglages"];
                let grille = liste.iter().enumerate().map(|(n, nom)| case(n, grande(n), nom, String::new())).collect();
                Page { classe: "menu", titre: "Pompon".into(), grille, ..Page::default() }
            }
            Ecran::Frigo => {
                let vendus: Vec<u8> = (0..PLATS.len() as u8).filter(|n| PLATS[*n as usize].prix > 0).collect();
                let grille = vendus
                    .iter()
                    .enumerate()
                    .map(|(n, plat)| {
                        let q = &PLATS[*plat as usize];
                        let reste = p.garde_manger[*plat as usize];
                        Case { marque: (moi.devine && moi.prefere == *plat).then_some("Coeur"), ..case(n, gouter(*plat), q.nom, if reste > 0 { reste.to_string() } else { String::new() }) }
                    })
                    .collect();
                let plat = self.choisi.and_then(|n| vendus.get(n)).copied();
                if let Some(n) = plat {
                    actes.push((Acte::Acheter(n), Action::premiere("Acheter").prix(PLATS[n as usize].prix, riche(PLATS[n as usize].prix))));
                }
                Page { titre: "Le frigo".into(), grille, detail: Some(plat.map_or(Detail { texte: "Le garde-manger se remplit ici, avec les étoiles gagnées ensemble.".into(), ..Detail::default() }, |n| fiche_plat(n, p.garde_manger[n as usize]))), ..Page::default() }
            }
            Ecran::Armoire => {
                let a = moi.allure();
                let grille = (0..CHAPEAUX.len())
                    .map(|n| {
                        let c = &CHAPEAUX[n];
                        let tete = portrait(Allure { stade: Stade::Bebe, chapeau: n as u8, ..a }, Pose::DEBOUT);
                        Case { choisi: moi.chapeau == n as u8, ..case(n, tete, c.nom, if p.chapeaux >> n & 1 == 1 { String::new() } else { c.prix.to_string() }) }
                    })
                    .collect();
                let n = moi.chapeau as usize;
                let c = &CHAPEAUX[n];
                let acquis = p.chapeaux >> n & 1 == 1;
                if !acquis {
                    actes.push((Acte::Coiffer(n as u8), Action::premiere("Le prendre").prix(c.prix, riche(c.prix))));
                }
                Page { classe: "tetes", titre: "L’armoire".into(), grille, detail: Some(Detail { nom: c.nom.into(), texte: if acquis { "Ça lui va si bien.".into() } else { "Il l’essaie devant le miroir…".into() }, ..Detail::default() }), ..Page::default() }
            }
            Ecran::Maison(onglet) => {
                let l = self.monde.lieu;
                let avec_tapis = matches!(l, Lieu::Salon | Lieu::Chambre);
                let onglet = if avec_tapis { onglet } else { onglet.min(1) };
                let (articles, acquis, pose) = self.rayon(onglet);
                let grille = articles
                    .iter()
                    .enumerate()
                    .map(|(n, a)| {
                        let i = match onglet {
                            0 => echantillon(|x, y| papier(n as u8, x, y - 24)),
                            1 => echantillon(|x, y| sol(n as u8, x, y + 14)),
                            _ => reduire(&tapis(n as u8), 4),
                        };
                        Case { choisi: pose == n as u8, ..case(n, i, a.nom, if acquis >> n & 1 == 1 { String::new() } else { a.prix.to_string() }) }
                    })
                    .collect();
                let a = &articles[pose as usize];
                let deja = acquis >> pose & 1 == 1;
                if !deja {
                    actes.push((Acte::Poser(pose), Action::premiere("Le prendre").prix(a.prix, riche(a.prix))));
                }
                Page {
                    titre: "La maison".into(),
                    onglets: if avec_tapis { vec!["Papiers", "Sols", "Tapis"] } else { vec!["Papiers", "Sols"] },
                    onglet,
                    lignes: vec![("Pièce", Valeur::Mot(["Cuisine", "Bain", "Salon", "Chambre", "Jardin"][l.rang()].into()))],
                    grille,
                    detail: Some(Detail { nom: a.nom.into(), ..Detail::default() }),
                    ..Page::default()
                }
            }
            Ecran::Album => {
                let vu = |n: usize| p.formes >> n & 1 == 1;
                let grille = FORMES
                    .iter()
                    .enumerate()
                    .map(|(n, f)| {
                        let teinte = p.pompons.iter().find(|q| q.stade == Stade::Grand && q.forme == *f).map_or(n as u8 % 6, |q| q.teinte);
                        let i = portrait(Allure { stade: Stade::Grand, forme: *f, teinte, chapeau: 0 }, Pose { yeux: if self.choisi == Some(n) { Yeux::Joie } else { Yeux::Ouverts }, ..Pose::DEBOUT });
                        case(n, if vu(n) { i } else { i.silhouette() }, if vu(n) { paroles::forme(*f).0 } else { "Mystère" }, String::new())
                    })
                    .collect();
                let combien = (0..FORMES.len()).filter(|n| vu(*n)).count();
                let detail = match self.choisi {
                    Some(n) if vu(n) => {
                        let f = FORMES[n];
                        let amis: Vec<&str> = p.pompons.iter().filter(|q| q.stade == Stade::Grand && q.forme == f).map(|q| q.nom.as_str()).collect();
                        let mut texte: String = paroles::forme(f).1.into();
                        if !amis.is_empty() {
                            texte.push_str(&format!("\nAvec toi : {}.", amis.join(", ")));
                        }
                        Detail { nom: paroles::forme(f).0.into(), texte, ..Detail::default() }
                    }
                    Some(n) => Detail { nom: "Mystère…".into(), texte: paroles::indice(FORMES[n]).into(), ..Detail::default() },
                    None => Detail { nom: format!("{combien} rencontre{} sur {}", if combien > 1 { "s" } else { "" }, FORMES.len()), texte: "Ce que devient un pompon dépend de ce que vous aimez faire ensemble.".into(), ..Detail::default() },
                };
                Page { classe: "album", titre: "L’album".into(), grille, detail: Some(detail), ..Page::default() }
            }
            Ecran::Reglages => {
                if !moi.nom.is_empty() {
                    actes.push((Acte::Ouvrir(Ecran::Renommer), Action::new("Changer son nom")));
                }
                actes.push((Acte::Ouvrir(Ecran::Effacer), Action::new("Recommencer")));
                Page { titre: "Réglages".into(), lignes: vec![("Musique", Valeur::Bascule(self.audio.musique)), ("Sons", Valeur::Bascule(self.audio.sons))], ..Page::default() }
            }
            Ecran::Effacer => {
                actes.push((Acte::Effacer, Action::new("Tout effacer")));
                actes.push((Acte::Fermer, Action::premiere("Les garder")));
                Page { titre: "Repartir d’un œuf ?".into(), texte: if p.pompons.len() > 1 { "Tes pompons, tes étoiles et ta maison seront effacés pour toujours.".into() } else { self.dit("{nom}, tes étoiles et ta maison seront effacés pour toujours.") }, ..Page::default() }
            }
            Ecran::Coffre => {
                let grille = (0..3).map(|n| case(n, vignette(n), minijeux::NOMS[n], String::new())).collect();
                let detail = match self.choisi {
                    Some(n) => {
                        actes.push((Acte::Jouer(n), Action::premiere("Jouer")));
                        let r = p.records[n];
                        let record = match (r, n) {
                            (0, _) => String::new(),
                            (_, 0) => format!("\nVotre plus belle pluie : {r}."),
                            (_, 1) => format!("\nVotre plus longue chanson : {r} notes."),
                            _ => format!("\nTrouvé jusqu’à {r} fois."),
                        };
                        Detail { nom: minijeux::NOMS[n].into(), texte: format!("{}{record}", minijeux::REGLES[n]), ..Detail::default() }
                    }
                    None => Detail { texte: self.dit("À quoi joue-t-on, avec {nom} ?"), ..Detail::default() },
                };
                Page { classe: "trois", titre: "Le coffre à jouets".into(), grille, detail: Some(detail), ..Page::default() }
            }
            Ecran::Bravo(rang, score) => {
                actes.push((Acte::Jouer(rang), Action::new("Encore !")));
                actes.push((Acte::Fermer, Action::premiere("C’était bien")));
                let mot = match rang {
                    0 => format!("{score} étoile{} dans vos petites pattes.", if score > 1 { "s" } else { "" }),
                    1 => format!("Une chanson de {score} notes, rien qu’à vous deux."),
                    _ if score >= 5 => format!("Tu l’as retrouvé {score} fois. Quel œil !"),
                    _ => format!("Tu l’as retrouvé {score} fois. Il se cache si bien !"),
                };
                Page { titre: "Bravo, vous deux !".into(), texte: format!("{mot}\nVous gagnez {} étoiles à dépenser.", MiniJeu::gain(rang, score)), ..Page::default() }
            }
            Ecran::Histoire(n, k) => {
                let (titre, phrases) = &HISTOIRES[n];
                if k + 1 < phrases.len() {
                    actes.push((Acte::Suite, Action::premiere("Et puis ?")));
                } else if self.monde.dort() {
                    actes.push((Acte::Fermer, Action::premiere("Fin")));
                } else {
                    actes.push((Acte::Fermer, Action::new("Fin")));
                    actes.push((Acte::Eteindre, Action::premiere("Éteindre la lampe")));
                }
                Page { classe: "histoire", titre: (*titre).into(), texte: phrases[k].into(), ..Page::default() }
            }
            Ecran::Disques => Page {
                titre: "Le tourne-disque".into(),
                lignes: vec![("Musique", Valeur::Bascule(self.audio.musique)), ("Disque", Valeur::Mot(POCHETTE[self.disque].0.into()))],
                ..Page::default()
            },
            Ecran::Graines(_) => {
                let grille = GRAINES.iter().enumerate().map(|(n, g)| case(n, plante(n as u8), g.nom, String::new())).collect();
                let detail = match self.choisi.and_then(|n| GRAINES.get(n).map(|g| (n, g))) {
                    Some((k, g)) => {
                        actes.push((Acte::Planter(k as u8), Action::premiere("Planter")));
                        let temps = match g.minutes as u32 {
                            m if m < 60 => format!("{m} minutes"),
                            60 => "une heure".into(),
                            m => format!("{} heures", m / 60),
                        };
                        let donne = g.plat.map_or(format!("{} étoiles", g.nombre), |p| format!("{} × {}", PLATS[p as usize].nom, g.nombre));
                        Detail { nom: g.nom.into(), texte: format!("Pousse en {temps}, deux fois plus vite si tu l’arroses.\nDonne : {}.", donne.to_lowercase()), ..Detail::default() }
                    }
                    None => Detail { texte: "Que planter dans ce pot ? Les graines sont offertes.".into(), ..Detail::default() },
                };
                Page { classe: "trois", titre: "Une petite graine".into(), grille, detail: Some(detail), ..Page::default() }
            }
            Ecran::Nid => {
                actes.push((Acte::Fermer, Action::new("Plus tard")));
                actes.push((Acte::Adopter, Action::premiere("Le ramener")));
                let t = p.oeuf.unwrap_or(0);
                Page {
                    titre: "Un œuf dans le nid".into(),
                    detail: Some(Detail {
                        image: Some(oeuf(t, 0, 0.0, 0.0).rogner().0),
                        texte: self.dit("Si tu le ramènes à la maison, {nom} s’installera au jardin, avec les papillons. Tu pourras l’inviter à rentrer quand tu voudras."),
                        ..Detail::default()
                    }),
                    ..Page::default()
                }
            }
            Ecran::Lettre => {
                let n = hache(self.monde.instant.jour as u64, 3) as usize % LETTRES.len();
                actes.push((Acte::Fermer, Action::premiere("Merci")));
                Page { classe: "lettre", titre: "Une carte pour toi".into(), texte: LETTRES[n].into(), signe: FACTEUR.into(), ..Page::default() }
            }
            Ecran::Copain(n) => {
                let Some(q) = p.pompons.get(n) else { return };
                actes.push((Acte::Fermer, Action::new("Coucou !")));
                actes.push((Acte::Rentrer(n), Action::premiere("Rentrer ensemble")));
                Page {
                    titre: q.nom.clone(),
                    detail: Some(Detail {
                        image: Some(portrait(q.allure(), Pose { yeux: Yeux::Joie, bouche: Bouche::Ouverte, bras: Bras::Coucou, ..Pose::DEBOUT })),
                        nom: if q.stade == Stade::Grand { paroles::forme(q.forme).0.into() } else { "Petit pompon".into() },
                        coeurs: (q.stade == Stade::Grand).then(|| q.coeurs()),
                        texte: format!("Il est heureux au jardin. S’il rentre avec toi, {} viendra y jouer à sa place.", moi.nom),
                        ..Detail::default()
                    }),
                    ..Page::default()
                }
            }
            Ecran::Grandi(s) => {
                actes.push((Acte::Fermer, Action::premiere(if s == Stade::Grand { "Que tu es beau !" } else { "Bravo !" })));
                let (titre, texte) = if s == Stade::Grand {
                    let (nom, mot) = paroles::forme(moi.forme);
                    (format!("{} est un {} !", moi.nom, nom.to_lowercase()), mot.to_string())
                } else {
                    (format!("{} a grandi !", moi.nom), "Le voilà petit pompon. Ce qu’il deviendra dépend de ce que vous aimez faire ensemble.".into())
                };
                Page { titre, texte, fermee: true, ..Page::default() }
            }
        };
        (self.actes, page.actions) = actes.into_iter().unzip();
        self.ui.montrer(&page);
        self.elever();
    }

    /// Une case de la grille.
    fn choisir(&mut self, n: usize) {
        self.audio.clic();
        match self.ecran {
            Ecran::Menu => {
                if let Some(e) = [Ecran::Maison(0), Ecran::Album, Ecran::Reglages].get(n) {
                    self.ouvrir(*e);
                }
                return;
            }
            Ecran::Armoire if n < CHAPEAUX.len() => {
                self.monde.partie.moi_mut().chapeau = n as u8;
                self.monde.acteur.mimer(Yeux::Joie, Bouche::Sourire, Bras::Hourra, 1.0);
                self.monde.acteur.rebondir(2.4);
                if self.monde.partie.chapeaux >> n & 1 == 1 {
                    self.garde = Some((n as u8, self.monde.partie.deco));
                }
            }
            Ecran::Maison(onglet) => {
                let acquis = self.rayon(onglet).1;
                self.tapisser(onglet, n as u8);
                if acquis >> n & 1 == 1 {
                    self.garde = Some((self.monde.partie.moi().chapeau, self.monde.partie.deco));
                }
            }
            _ => self.choisi = if self.choisi == Some(n) && matches!(self.ecran, Ecran::Album) { None } else { Some(n) },
        }
        self.montrer();
    }

    fn tapisser(&mut self, onglet: usize, n: u8) {
        // Un seul essai à la fois : les autres reprennent leur place.
        self.rendre();
        let k = Decoration::piece(self.monde.lieu).unwrap_or(0);
        let d = &mut self.monde.partie.deco;
        match onglet {
            0 => d.papiers[k] = n,
            1 => d.sols[k] = n,
            _ => d.tapis[(k == 3) as usize] = n,
        }
    }

    fn regler(&mut self, n: usize, cmd: &str) {
        self.audio.clic();
        match (self.ecran, n) {
            (Ecran::Reglages | Ecran::Disques, 0) => {
                self.audio.regler(!self.audio.musique, self.audio.sons);
                self.garder(CLE_MUSIQUE, if self.audio.musique { "1" } else { "0" });
            }
            (Ecran::Reglages, _) => {
                self.audio.regler(self.audio.musique, !self.audio.sons);
                self.garder(CLE_SONS, if self.audio.sons { "1" } else { "0" });
            }
            (Ecran::Disques, _) => {
                self.disque = (self.disque + if cmd == "plus" { 1 } else { POCHETTE.len() - 1 }) % POCHETTE.len();
                self.garder(CLE_DISQUE, &self.disque.to_string());
                if !self.audio.musique {
                    self.audio.regler(true, self.audio.sons);
                    self.garder(CLE_MUSIQUE, "1");
                }
            }
            (Ecran::Maison(_), _) => {
                self.rendre();
                // Les quatre pièces à murs, en boucle.
                let k = self.monde.lieu.rang().min(3);
                self.monde.aller(LIEUX[(k + if cmd == "plus" { 1 } else { 3 }) % 4]);
            }
            _ => {}
        }
        self.montrer();
    }

    fn garder(&self, cle: &str, valeur: &str) {
        if let Some(s) = stockage(&self.fenetre) {
            let _ = s.set_item(cle, valeur);
        }
    }

    fn agir(&mut self, a: Acte) {
        match a {
            Acte::Fermer => {
                self.audio.clic();
                self.fermer();
            }
            Acte::Ouvrir(e) => self.ouvrir(e),
            Acte::Idee => {
                self.audio.clic();
                let n = self.hasard.entier(NOMS.len());
                self.ui.regler_nom(NOMS[n]);
            }
            Acte::Baptiser => {
                let premier = self.ecran == Ecran::Naissance;
                let ecrit = self.ui.nom();
                let nom = if ecrit.is_empty() { if premier { NOMS[self.hasard.entier(NOMS.len())].to_string() } else { self.nom() } } else { ecrit };
                self.monde.partie.moi_mut().nom = nom.split_whitespace().collect::<Vec<_>>().join(" ");
                self.ecran = Ecran::Renommer;
                self.fermer();
                self.audio.joue(Son::Coeur);
                self.monde.coeurs(6);
                self.monde.acteur.sauter(150.0);
                self.monde.acteur.mimer(Yeux::Etoiles, Bouche::Ouverte, Bras::Hourra, 1.8);
                if premier {
                    let mot = self.dit("Bienvenue, {nom} !");
                    self.ui.annoncer(None, &mot, "", 2.6);
                    self.repit = 3.4;
                }
            }
            Acte::Acheter(n) => {
                if self.payer(PLATS[n as usize].prix) {
                    self.monde.partie.garde_manger[n as usize] += 1;
                }
                self.montrer();
            }
            Acte::Coiffer(n) => {
                if self.payer(CHAPEAUX[n as usize].prix) {
                    self.monde.partie.chapeaux |= 1 << n;
                    self.garde = Some((n, self.monde.partie.deco));
                    self.monde.acteur.mimer(Yeux::Etoiles, Bouche::Ouverte, Bras::Hourra, 1.6);
                    self.monde.acteur.sauter(140.0);
                }
                self.montrer();
            }
            Acte::Poser(n) => {
                let Ecran::Maison(onglet) = self.ecran else { return };
                if self.payer(self.rayon(onglet).0[n as usize].prix) {
                    let p = &mut self.monde.partie;
                    match onglet {
                        0 => p.papiers |= 1 << n,
                        1 => p.sols |= 1 << n,
                        _ => p.tapis |= 1 << n,
                    }
                    self.garde = Some((p.moi().chapeau, p.deco));
                    self.monde.feter(12);
                }
                self.montrer();
            }
            Acte::Jouer(rang) => {
                self.fermer();
                self.audio.joue(Son::Trouve);
                self.monde.envie = None;
                self.monde.jeu = Some(MiniJeu::new(rang, self.hasard.entier(1 << 30) as u64));
                self.commencer();
                self.ui.annoncer(None, minijeux::NOMS[rang], minijeux::REGLES[rang], 3.6);
            }
            Acte::Suite => {
                if let Ecran::Histoire(n, k) = self.ecran {
                    self.audio.page();
                    self.ecran = Ecran::Histoire(n, k + 1);
                    if k + 2 == HISTOIRES[n].1.len() {
                        // L'histoire est finie : un câlin, un peu de repos.
                        self.lues += 1;
                        let v = self.monde.veillee();
                        let p = self.monde.partie.moi_mut();
                        p.soigner(Besoin::Calin, 0.15, Habitude::Dodos, v);
                        p.soigner(Besoin::Repos, 0.08, Habitude::Dodos, v);
                        self.monde.partie.etoiles += 2;
                        self.ui.etoiles(self.monde.partie.etoiles, true);
                    }
                    self.montrer();
                }
            }
            Acte::Eteindre => {
                self.fermer();
                self.monde.coucher();
            }
            Acte::Planter(g) => {
                if let Ecran::Graines(n) = self.ecran {
                    self.fermer();
                    self.monde.planter(n, g);
                    self.sauver();
                }
            }
            Acte::Adopter => {
                self.fermer();
                self.audio.joue(Son::Coeur);
                self.rideau = Some((Rideau::Adopter, 0.0));
            }
            Acte::Rentrer(n) => {
                self.fermer();
                if n < self.monde.partie.pompons.len() {
                    self.monde.partie.ici = n;
                    self.monde.inviter();
                    self.monde.feter(14);
                    self.monde.acteur.sauter(150.0);
                    self.audio.joue(Son::Coeur);
                    let mot = self.dit("{nom} revient à la maison !");
                    self.ui.conseiller(&mot, 3.4);
                    self.rafraichir();
                    self.sauver();
                }
            }
            Acte::Effacer => {
                self.fermer();
                self.rideau = Some((Rideau::Effacer, 0.0));
            }
        }
    }

    /// Dépense des étoiles, ou explique gentiment.
    fn payer(&mut self, prix: u32) -> bool {
        if self.monde.partie.payer(prix) {
            self.audio.achat();
            self.ui.etoiles(self.monde.partie.etoiles, true);
            return true;
        }
        self.audio.joue(Son::Non);
        let manque = prix - self.monde.partie.etoiles;
        self.ui.annoncer(None, &format!("Encore {manque} étoile{}", if manque > 1 { "s" } else { "" }), "Elles viennent en jouant et en prenant soin de lui.", 3.0);
        false
    }

    // ---------- Sauvegarde ----------

    pub fn sauver(&mut self) {
        self.sauvee = 0.0;
        // Ce qu'on ne fait qu'essayer n'est pas gardé.
        let mut p = self.monde.partie.clone();
        if let Some((chapeau, deco)) = self.garde {
            p.moi_mut().chapeau = chapeau;
            p.deco = deco;
        }
        self.garder(CLE_PARTIE, &p.ecrire());
    }

    pub fn endormir(&mut self) {
        self.sauver();
        self.tout_lacher();
        self.audio.endormir();
    }

    pub fn reveiller(&mut self) {
        self.avant = 0.0;
        self.seconde = 0.0;
        self.audio.reveiller();
    }
}

fn fiche_plat(n: u8, reste: u32) -> Detail {
    let q = &PLATS[n as usize];
    let effet = if q.joie >= 0.16 { "Un vrai petit bonheur." } else if q.ventre >= 0.40 { "De quoi bien remplir un petit ventre." } else { "Juste ce qu’il faut pour le goûter." };
    let stock = match reste {
        0 => String::new(),
        1 => "\nIl t’en reste un.".into(),
        r => format!("\nIl t’en reste {r}."),
    };
    Detail { nom: q.nom.into(), texte: format!("{effet}{stock}"), ..Detail::default() }
}

/// Une plante, telle qu'elle sera une fois grande.
fn plante(n: u8) -> Image {
    let i = pot(Some((n, 1.0)), false, 0.0);
    debug_assert_eq!((i.w, i.h), POT);
    i.rogner().0
}

/// Le dessin d'un petit jeu.
fn vignette(n: usize) -> Image {
    use crate::meubles::{cachette, clochette};
    match n {
        0 => {
            let mut i = Image::new(40, 34);
            let (e, p) = (nommee("Etoile").unwrap_or_default(), nommee("PetiteEtoile").unwrap_or_default());
            i.coller(&p, 3, 2);
            i.coller(&e, 14, 12);
            i.coller(&p, 29, 5);
            i.coller(&p, 30, 24);
            i
        }
        1 => reduire_en_haut(&clochette(0, true).rogner().0, 34),
        _ => reduire(&cachette(0), 2),
    }
}

fn reduire_en_haut(i: &Image, h: i32) -> Image {
    i.couper(0, 0, i.w, h.min(i.h))
}
