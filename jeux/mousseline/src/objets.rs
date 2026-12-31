//! Tout ce qui tient dans un sac : noms, prix, dessins, et où l'on trouve chaque prise.

use crate::couleurs::Saison;
use crate::icones;
use crate::maths::Hasard;
use crate::meubles::{MEUBLES, PAPIERS, PARQUETS, meuble, papier, parquet};
use crate::persos::{Chapeau, Coupe};
use crate::temps::{Instant, Meteo};
use crate::toile::{Couleur, Image};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Objet {
    Fruit(u8),
    Fleur(u8),
    Graine(u8),
    Coquillage(u8),
    Poisson(u8),
    Insecte(u8),
    Meuble(u8),
    Papier(u8),
    Parquet(u8),
    Tenue(u8),
    Chapeau(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Eau {
    Mer,
    Riviere,
    Mare,
    Partout,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coin {
    /// Volette de fleur en fleur.
    Fleurs,
    Arbre,
    Herbe,
    Plage,
    Rive,
    /// Tourne autour des lampes.
    Lampes,
}

/// Quand et où l'on trouve une bête.
#[derive(Clone, Copy, Debug)]
pub struct Prise {
    pub nom: &'static str,
    pub prix: u32,
    pub mot: &'static str,
    /// Heures de sortie ; de 20 à 5 : la nuit.
    pub heures: (f32, f32),
    /// Saisons, de printemps à hiver.
    pub saisons: [bool; 4],
    /// Plus c'est grand, plus on en voit.
    pub nombre: f32,
}

impl Prise {
    pub fn sortie(&self, q: &Instant) -> bool {
        let (a, b) = self.heures;
        let ici = if a <= b { q.heure >= a && q.heure < b } else { q.heure >= a || q.heure < b };
        ici && self.saisons[q.saison as usize]
    }
}

const TOUTES: [bool; 4] = [true; 4];
const DOUCES: [bool; 4] = [true, true, true, false];
const TOUJOURS: (f32, f32) = (0.0, 24.0);
const JOUR: (f32, f32) = (6.0, 19.0);
const NUIT: (f32, f32) = (18.0, 6.0);

const fn p(nom: &'static str, prix: u32, heures: (f32, f32), saisons: [bool; 4], nombre: f32, mot: &'static str) -> Prise {
    Prise { nom, prix, mot, heures, saisons, nombre }
}

pub const POISSONS: [(Eau, i32, Prise); icones::NB_POISSONS] = [
    (Eau::Mer, 0, p("une sardine", 14, TOUJOURS, TOUTES, 10.0, "Elle voyage toujours avec trois cents amies.")),
    (Eau::Mer, 1, p("une daurade", 38, TOUJOURS, TOUTES, 6.0, "Rose de naissance, coquette par choix.")),
    (Eau::Mer, 1, p("une sole", 44, TOUJOURS, TOUTES, 5.0, "La championne du monde de cache-cache.")),
    (Eau::Mer, 0, p("un hippocampe", 92, JOUR, DOUCES, 2.2, "Il se tient droit, même quand personne ne regarde.")),
    (Eau::Mer, 0, p("un poisson-clown", 68, JOUR, [false, true, true, false], 3.5, "Il connaît une blague. Une seule.")),
    (Eau::Mer, 2, p("une pieuvre", 110, NUIT, TOUTES, 2.2, "Huit bras, donc quatre câlins à la fois.")),
    (Eau::Mer, 2, p("une raie", 130, TOUJOURS, DOUCES, 1.6, "Elle ne nage pas, elle plane.")),
    (Eau::Mer, 2, p("un poisson-lune", 160, JOUR, TOUTES, 1.0, "Il flotte sans se presser. Un modèle à suivre.")),
    (Eau::Riviere, 0, p("un gardon", 12, TOUJOURS, TOUTES, 10.0, "Frais comme lui-même.")),
    (Eau::Riviere, 1, p("une truite", 34, TOUJOURS, TOUTES, 6.0, "Ses pois sont tous différents. Elle les a comptés.")),
    (Eau::Riviere, 2, p("un saumon", 80, TOUJOURS, [false, false, true, true], 3.5, "Il remonte la rivière pour revoir sa maison.")),
    (Eau::Riviere, 0, p("une écrevisse", 42, NUIT, TOUTES, 4.0, "Elle marche à reculons pour admirer le chemin parcouru.")),
    (Eau::Mare, 2, p("une carpe koï", 120, TOUJOURS, TOUTES, 2.4, "Elle vient quand on lui parle gentiment.")),
    (Eau::Mare, 0, p("un poisson rouge", 28, TOUJOURS, TOUTES, 7.0, "Il est orange, mais n’insistons pas.")),
    (Eau::Mare, 0, p("un têtard", 10, TOUJOURS, [true, true, false, false], 7.0, "Nénu l’appelle « mon petit ». On ne pose pas de question.")),
    (Eau::Partout, 1, p("une théière perdue", 25, TOUJOURS, TOUTES, 0.8, "Elle est encore tiède.")),
];

pub const INSECTES: [(Coin, Prise); icones::NB_INSECTES] = [
    (Coin::Fleurs, p("une piéride", 14, JOUR, DOUCES, 10.0, "Un petit bout de nuage qui a trouvé des ailes.")),
    (Coin::Fleurs, p("un citron", 18, JOUR, DOUCES, 8.0, "Un papillon, pas un fruit. Il ne pique pas les yeux.")),
    (Coin::Fleurs, p("un morpho bleu", 96, JOUR, [false, true, true, false], 1.4, "Il porte un morceau de ciel sur le dos.")),
    (Coin::Fleurs, p("une coccinelle", 20, JOUR, DOUCES, 6.0, "Elle porte bonheur, surtout à elle-même.")),
    (Coin::Fleurs, p("un bourdon", 22, JOUR, DOUCES, 6.0, "Trop rond pour voler. Personne ne le lui a dit.")),
    (Coin::Rive, p("une libellule", 40, JOUR, DOUCES, 5.0, "Elle se regarde dans l’eau en passant.")),
    (Coin::Herbe, p("un escargot", 16, TOUJOURS, DOUCES, 3.0, "Jamais en retard : il est déjà chez lui.")),
    (Coin::Arbre, p("un scarabée doré", 86, (17.0, 7.0), [false, true, true, false], 1.8, "Il brille même quand il boude.")),
    (Coin::Herbe, p("une sauterelle", 18, JOUR, DOUCES, 6.0, "Elle s’entraîne pour toucher la lune.")),
    (Coin::Herbe, p("une luciole", 46, (19.5, 5.0), [true, true, false, false], 8.0, "Une étoile qui avait envie de compagnie.")),
    (Coin::Lampes, p("un papillon de nuit", 26, NUIT, TOUTES, 6.0, "Il est tombé en amour avec une lanterne.")),
    (Coin::Plage, p("un bernard-l’ermite", 35, TOUJOURS, TOUTES, 4.0, "Il déménage souvent. Il a un très bon carton.")),
    (Coin::Arbre, p("une chenille", 12, JOUR, DOUCES, 5.0, "Elle a de grands projets.")),
    (Coin::Fleurs, p("un papillon de givre", 60, TOUJOURS, [false, false, false, true], 6.0, "Il fond si on le fixe. Alors on le regarde un tout petit peu.")),
];

pub const FRUITS: [(&str, u32); 6] =
    [("une pomme", 10), ("une poire", 10), ("une pêche", 12), ("des cerises", 12), ("un gland", 6), ("une pomme de pin", 6)];
pub const FLEURS: [(&str, u32); 6] =
    [("une tulipe", 8), ("une marguerite", 8), ("un bleuet", 9), ("un tournesol", 9), ("un coquelicot", 8), ("un brin de lavande", 9)];
pub const COQUILLAGES: [(&str, u32); 6] =
    [("une coque", 8), ("un bigorneau", 12), ("une étoile de mer", 26), ("une conque rose", 34), ("un corail", 30), ("un verre poli", 18)];

pub struct Vetement {
    pub nom: &'static str,
    pub coupe: Coupe,
    pub couleur: Couleur,
    pub seconde: Couleur,
    pub prix: u32,
}
const fn v(nom: &'static str, coupe: Coupe, couleur: Couleur, seconde: Couleur, prix: u32) -> Vetement {
    Vetement { nom, coupe, couleur, seconde, prix }
}
/// Les quatre premières tenues sont offertes à l'arrivée.
pub const TENUES: [Vetement; 14] = [
    v("Pull framboise", Coupe::Pull, 0xF08C94, 0xFFFFFF, 60),
    v("Marinière", Coupe::Raye, 0xFFF9F0, 0x7FA8D8, 60),
    v("Salopette pêche", Coupe::Salopette, 0xF6B26B, 0xFFFFFF, 60),
    v("Robe menthe", Coupe::Robe, 0xA9DCC4, 0xFFFFFF, 60),
    v("Ciré jaune", Coupe::Cire, 0xFFD96B, 0xFFFDF6, 140),
    v("Pull à cœur", Coupe::Coeur, 0xFFF6EA, 0xF08CA4, 150),
    v("Pull et écharpe", Coupe::Echarpe, 0x8FB8E8, 0xFFE08A, 180),
    v("Tablier fleuri", Coupe::Tablier, 0xC0A8E4, 0xFFF9F0, 120),
    v("Gilet à carreaux", Coupe::Carreaux, 0xE88F7A, 0xFFE6B0, 160),
    v("Robe lavande", Coupe::Robe, 0xC7B4F0, 0xFFF9F0, 160),
    v("Salopette ciel", Coupe::Salopette, 0x9FC4E8, 0xFFFFFF, 150),
    v("Ciré grenouille", Coupe::Cire, 0xA6D98F, 0xFFFDF6, 170),
    v("Rayures bonbon", Coupe::Raye, 0xFFF9F0, 0xF29CB0, 120),
    v("Écharpe d’hiver", Coupe::Echarpe, 0xFFF3DE, 0xE27F7F, 180),
];
pub const TENUES_OFFERTES: u32 = 0b1111;

pub const CHAPEAUX: [(&str, Chapeau, u32); 10] = [
    ("Tête nue", Chapeau::Aucun, 1),
    ("Chapeau de paille", Chapeau::Paille, 120),
    ("Béret", Chapeau::Beret, 110),
    ("Bonnet à pompon", Chapeau::Bonnet, 130),
    ("Couronne de fleurs", Chapeau::Fleurs, 160),
    ("Chapeau champignon", Chapeau::Champignon, 240),
    ("Capuche grenouille", Chapeau::Grenouille, 260),
    ("Pomme en équilibre", Chapeau::Pomme, 90),
    ("Gros nœud", Chapeau::Noeud, 100),
    ("Étoile tombée", Chapeau::Etoile, 320),
];

fn majuscule(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|p| p.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// Sans l'article : « une pomme » → « Pomme ».
fn sans_article(s: &str) -> String {
    majuscule(s.split_once(' ').map_or(s, |(_, n)| n))
}

impl Objet {
    /// Nom avec son article, ou nom propre pour un meuble.
    pub fn article(self) -> String {
        match self {
            Objet::Fruit(n) => FRUITS[n as usize].0.into(),
            Objet::Fleur(n) => FLEURS[n as usize].0.into(),
            Objet::Coquillage(n) => COQUILLAGES[n as usize].0.into(),
            Objet::Poisson(n) => POISSONS[n as usize].2.nom.into(),
            Objet::Insecte(n) => INSECTES[n as usize].1.nom.into(),
            _ => self.nom(),
        }
    }

    pub fn nom(self) -> String {
        match self {
            Objet::Graine(n) => format!("Graines de {}", sans_article(FLEURS[n as usize].0).to_lowercase().replace("brin de ", "")),
            Objet::Meuble(n) => MEUBLES[n as usize].nom.into(),
            Objet::Papier(n) => format!("Papier {}", PAPIERS[n as usize].to_lowercase()),
            Objet::Parquet(n) => format!("Sol {}", PARQUETS[n as usize].to_lowercase()),
            Objet::Tenue(n) => TENUES[n as usize].nom.into(),
            Objet::Chapeau(n) => CHAPEAUX[n as usize].0.into(),
            _ => sans_article(&self.article()),
        }
    }

    /// Prix chez Ficelle ; elle en rend un quart pour ce qui vient de chez elle.
    pub fn prix(self) -> u32 {
        match self {
            Objet::Graine(_) => 12,
            Objet::Meuble(n) => MEUBLES[n as usize].prix,
            Objet::Papier(_) | Objet::Parquet(_) => 160,
            Objet::Tenue(n) => TENUES[n as usize].prix,
            Objet::Chapeau(n) => CHAPEAUX[n as usize].2,
            _ => self.vente(),
        }
    }

    pub fn vente(self) -> u32 {
        match self {
            Objet::Fruit(n) => FRUITS[n as usize].1,
            Objet::Fleur(n) => FLEURS[n as usize].1,
            Objet::Coquillage(n) => COQUILLAGES[n as usize].1,
            Objet::Poisson(n) => POISSONS[n as usize].2.prix,
            Objet::Insecte(n) => INSECTES[n as usize].1.prix,
            _ => (self.prix() / 4).max(1),
        }
    }

    pub fn icone(self) -> Image {
        match self {
            Objet::Fruit(n) => icones::fruit(n as usize),
            Objet::Fleur(n) => icones::fleur(n as usize),
            Objet::Graine(n) => icones::graines(n as usize),
            Objet::Coquillage(n) => icones::coquillage(n as usize),
            Objet::Poisson(n) => icones::poisson(n as usize),
            Objet::Insecte(n) => icones::insecte(n as usize),
            Objet::Meuble(n) => icones::vignette(&meuble(n as usize, true).0),
            Objet::Papier(n) => icones::rouleau(|x, y| papier(n as usize, x, y), false),
            Objet::Parquet(n) => icones::rouleau(|x, y| parquet(n as usize, x, y), true),
            Objet::Tenue(n) => icones::vetement(&TENUES[n as usize]),
            Objet::Chapeau(n) => icones::chapeau(CHAPEAUX[n as usize].1),
        }
    }

    /// Une nature à vendre d'un seul geste (les meubles restent).
    pub fn trouvaille(self) -> bool {
        matches!(self, Objet::Fruit(_) | Objet::Fleur(_) | Objet::Coquillage(_) | Objet::Poisson(_) | Objet::Insecte(_))
    }

    pub fn code(self) -> String {
        let (l, n) = match self {
            Objet::Fruit(n) => ('f', n),
            Objet::Fleur(n) => ('l', n),
            Objet::Graine(n) => ('g', n),
            Objet::Coquillage(n) => ('c', n),
            Objet::Poisson(n) => ('p', n),
            Objet::Insecte(n) => ('i', n),
            Objet::Meuble(n) => ('m', n),
            Objet::Papier(n) => ('w', n),
            Objet::Parquet(n) => ('q', n),
            Objet::Tenue(n) => ('t', n),
            Objet::Chapeau(n) => ('h', n),
        };
        format!("{l}{n}")
    }

    pub fn lire(code: &str) -> Option<Objet> {
        let l = code.chars().next()?;
        let n: u8 = code.get(1..)?.parse().ok()?;
        let (o, max) = match l {
            'f' => (Objet::Fruit(n), FRUITS.len()),
            'l' => (Objet::Fleur(n), FLEURS.len()),
            'g' => (Objet::Graine(n), FLEURS.len()),
            'c' => (Objet::Coquillage(n), COQUILLAGES.len()),
            'p' => (Objet::Poisson(n), POISSONS.len()),
            'i' => (Objet::Insecte(n), INSECTES.len()),
            'm' => (Objet::Meuble(n), MEUBLES.len()),
            'w' => (Objet::Papier(n), PAPIERS.len()),
            'q' => (Objet::Parquet(n), PARQUETS.len()),
            't' => (Objet::Tenue(n), TENUES.len()),
            'h' => (Objet::Chapeau(n), CHAPEAUX.len()),
            _ => return None,
        };
        ((n as usize) < max).then_some(o)
    }
}

/// Quel poisson nage ici, maintenant ?
pub fn poisson_au_hasard(eau: Eau, q: &Instant, h: &mut Hasard) -> u8 {
    let poids: Vec<f32> = POISSONS.iter().map(|(e, _, p)| if (*e == eau || *e == Eau::Partout) && p.sortie(q) { p.nombre } else { 0.0 }).collect();
    h.poids(&poids) as u8
}

/// Quelle petite bête se montre, et où ? Certaines aiment la pluie, d'autres pas du tout.
pub fn insecte_au_hasard(q: &Instant, meteo: Meteo, h: &mut Hasard) -> Option<u8> {
    let pluie = meteo == Meteo::Pluie;
    let poids: Vec<f32> = INSECTES
        .iter()
        .enumerate()
        .map(|(n, (_, p))| {
            let temps = match n {
                6 if pluie => 6.0,
                11 => 1.0,
                _ if pluie => 0.0,
                _ => 1.0,
            };
            if p.sortie(q) { p.nombre * temps } else { 0.0 }
        })
        .collect();
    (poids.iter().sum::<f32>() > 0.0).then(|| h.poids(&poids) as u8)
}

/// Quand chercher une prise qui manque au carnet, en quelques mots.
pub fn indice(o: Objet) -> String {
    let (ou, p) = match o {
        Objet::Poisson(n) => {
            let (e, _, p) = &POISSONS[n as usize];
            (["Dans la mer", "Dans la rivière", "Dans la mare", "Au fil de l’eau"][*e as usize], p)
        }
        Objet::Insecte(n) => {
            let (c, p) = &INSECTES[n as usize];
            (["Près des fleurs", "Sur un arbre", "Dans l’herbe", "Sur la plage", "Au bord de l’eau", "Près des lumières"][*c as usize], p)
        }
        Objet::Fruit(_) => return "Dans un arbre qu’on secoue.".into(),
        Objet::Fleur(_) => return "Dans les prés, ou en graines chez Ficelle.".into(),
        _ => return "Sur la plage : chaque marée en apporte.".into(),
    };
    let quand = match p.heures {
        TOUJOURS => "",
        JOUR => ", le jour",
        _ => ", la nuit",
    };
    let saisons: Vec<String> = crate::couleurs::SAISONS.iter().filter(|s| p.saisons[**s as usize]).map(|s| s.nom().to_lowercase()).collect();
    let saison = match (saisons.len(), p.saisons[Saison::Hiver as usize]) {
        (4, _) => String::new(),
        (3, false) => ", sauf l’hiver".into(),
        _ => format!(" ({})", saisons.join(", ")),
    };
    format!("{ou}{quand}{saison}.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::couleurs::SAISONS;

    #[test]
    fn codes_aller_retour() {
        for code in ["f0", "l5", "g3", "c2", "p15", "i13", "m45", "w7", "q0", "t13", "h9"] {
            let o = Objet::lire(code).unwrap();
            assert_eq!(o.code(), code);
            assert!(!o.nom().is_empty() && o.vente() > 0 && o.vente() <= o.prix());
            assert!(o.icone().w >= 8);
        }
        for faux in ["", "f", "z1", "f6", "m46", "p-1", "été"] {
            assert_eq!(Objet::lire(faux), None, "{faux}");
        }
        assert_eq!(Objet::Fruit(0).nom(), "Pomme");
        assert_eq!(Objet::Fleur(5).article(), "un brin de lavande");
    }

    #[test]
    fn toujours_quelque_chose_a_trouver() {
        let mut h = Hasard::new(1);
        for saison in SAISONS {
            for heure in 0..24 {
                let q = Instant { jour: 1, heure: heure as f32 + 0.5, saison, date: (1, 1) };
                for eau in [Eau::Mer, Eau::Riviere, Eau::Mare] {
                    let n = poisson_au_hasard(eau, &q, &mut h) as usize;
                    assert!(POISSONS[n].2.sortie(&q) && (POISSONS[n].0 == eau || POISSONS[n].0 == Eau::Partout));
                }
                assert!(insecte_au_hasard(&q, Meteo::Soleil, &mut h).is_some(), "{saison:?} {heure} h");
            }
        }
    }
}
