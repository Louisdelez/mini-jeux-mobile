//! Les petits dessins faits pixel par pixel : visages, cœurs, étincelles… rangés sur une planche.
//! Une lettre par pixel, un point pour le vide ; `w` (blanc) prend la teinte demandée par le jeu.

macro_rules! dessins {
    ($($nom:ident = $art:expr),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Image { $($nom),* }

        impl Image {
            pub const TOUTES: &'static [Image] = &[$(Image::$nom),*];

            fn art(self) -> &'static str {
                match self { $(Image::$nom => $art),* }
            }
        }
    };
}

dessins! {
    // Visages
    Oeil = "
        W#
        ##
        ##",
    Content = "
        .##.
        #..#",
    Dort = "
        #..#
        .##.",
    Sourire = "
        #...#
        .###.",
    PetiteBouche = "
        #.#
        .#.",
    // Tendresse
    Coeur = "
        ..RR.RR..
        .RwrRrrR.
        RwrrrrrrR
        RrrrrrrrR
        .RrrrrrR.
        ..RrrrR..
        ...RrR...
        ....R....",
    PetitCoeur = "
        .r.r.
        rwrrr
        rrrrr
        .rrr.
        ..r..",
    // Lumière
    Point = "w",
    Etincelle1 = "
        .w.
        www
        .w.",
    Etincelle2 = "
        ..w..
        ..w..
        wwwww
        ..w..
        ..w..",
    Etincelle3 = "
        ...w...
        ...w...
        ..www..
        wwwwwww
        ..www..
        ...w...
        ...w...",
    Lueur = "
        .i.
        iwi
        .i.",
    // Vent et eau
    Petale1 = "
        ww.
        .ww",
    Petale2 = "
        .w
        ww
        w.",
    Petale3 = "
        www",
    Goutte = "
        w
        w",
    GrosseGoutte = "
        .w.
        www
        .w.",
    // Sommeil
    Dodo = "
        zzzz
        ..z.
        .z..
        zzzz",
    PetitDodo = "
        zzz
        .z.
        zzz",
    // Interface
    Yuzu = "
        ......GG....
        .....GggG...
        ...##Gg##...
        ..#yyGGyy#..
        .#ylyyyyyY#.
        #ylWyyyyyyY#
        #ylyyyyyyyY#
        #yyyyyyyyyY#
        #yyyyyyyyYY#
        .#yyyyyyYY#.
        ..#YYYYYY#..
        ...######...",
    PetitYuzu = "
        ....GG...
        ..##Gg#..
        .#ylyyY#.
        #yWyyyyY#
        #yyyyyyY#
        #yyyyyYY#
        .#yYYYY#.
        ..#####..",
    Copain = "
        ......G......
        ....##G##....
        ...#ylyyY#...
        .###yyyyY###.
        #bb##YYY##bb#
        #bbbb###bbbb#
        #bbbbbbbbbbb#
        #bb#bbbbb#bb#
        #bb#bbbbb#bb#
        #jbmmmmmmmbj#
        #bbm#mmm#mbb#
        #bbkkkkkkkbb#
        .#bkk###kkb#.
        ..#########..",
    Rouage = "
        ....###....
        .##.#v#.##.
        .#v##v##v#.
        .##vvvvv##.
        ##vv###vv##
        #vvv#.#vvv#
        ##vv###vv##
        .##vvvvv##.
        .#v##v##v#.
        .##.#v#.##.
        ....###....",
    Croix = "
        ##...##
        .##.##.
        ..###..
        .##.##.
        ##...##",
    Gauche = "
        ...##
        ..##.
        .##..
        ##...
        .##..
        ..##.
        ...##",
    Droite = "
        ##...
        .##..
        ..##.
        ...##
        ..##.
        .##..
        ##...",
    Fleur = "
        ..##.##..
        .#pp#pp#.
        #ppppppp#
        #ppyyypp#
        .#pyyyp#.
        #Ppyyypp#
        #PPpppPP#
        .#PP#PP#.
        ..##.##..",
    FleurVide = "
        ..ss.ss..
        .scc.ccs.
        scccccccs
        scc...ccs
        .sc...cs.
        scc...ccs
        scccccccs
        .scc.ccs.
        ..ss.ss..",
    Patte = "
        ..P...P..
        .PP...PP.
        .PP...PP.
        P.......P
        PP.PPP.PP
        .PPPPPPP.
        .PPPPPPP.
        ..PP.PP..",
    Main = "
        ...##......
        ..#WW#.....
        ..#WW#.....
        ..#WW###...
        ..#WW#WW##.
        ..#WW#WW#W#
        .##WWWWWWW#
        #W#WWWWWWW#
        #WWWWWWWWn#
        .#WWWWWWWn#
        ..#WWWWWn#.
        ..#nnnnnn#.
        ...######..",
}

/// Couleur d'une lettre (rouge, vert, bleu, opacité).
fn couleur(c: char) -> [u8; 4] {
    let rvb = |c: u32, a: u8| [(c >> 16) as u8, (c >> 8) as u8, c as u8, a];
    match c {
        '#' => rvb(0x54404E, 255),
        'W' | 'w' => rvb(0xFFFFFF, 255),
        'i' => rvb(0xFFFFFF, 90),
        'j' => rvb(0xF79AA4, 190),
        'n' => rvb(0xEFDDE6, 255),
        'y' => rvb(0xFFD166, 255),
        'Y' => rvb(0xF4B04A, 255),
        'l' => rvb(0xFFE9A3, 255),
        'g' => rvb(0x9AD48E, 255),
        'G' => rvb(0x5F9E68, 255),
        'b' => rvb(0xEDBE90, 255),
        'k' => rvb(0xFBE2C4, 255),
        'm' => rvb(0xC98F72, 255),
        'v' => rvb(0xCBB8F2, 255),
        'p' => rvb(0xFFC4D2, 255),
        'P' => rvb(0xF79DB5, 255),
        's' => rvb(0xE2CFD6, 255),
        'c' => rvb(0xF6EBEE, 255),
        'r' => rvb(0xFF8FA5, 255),
        'R' => rvb(0xD9607F, 255),
        'z' => rvb(0x8E77C4, 255),
        _ => [0; 4],
    }
}

impl Image {
    /// Dessin demandé par la page.
    pub fn nommee(nom: &str) -> Option<Image> {
        Image::TOUTES.iter().copied().find(|i| format!("{i:?}") == nom)
    }

    /// Le dessin seul, pour l'interface : largeur, hauteur et pixels.
    pub fn pixels(self) -> (usize, usize, Vec<u8>) {
        let l = lignes(self.art());
        let octets = l.iter().flat_map(|l| l.chars()).flat_map(couleur).collect();
        (l[0].len(), l.len(), octets)
    }
}

/// Place d'un dessin sur la planche : x, y, largeur, hauteur.
pub type Cadre = [u16; 4];

pub struct Planche {
    pub largeur: usize,
    pub hauteur: usize,
    pub octets: Vec<u8>,
    pub cadres: Vec<Cadre>,
}

fn lignes(art: &str) -> Vec<&str> {
    art.lines().map(str::trim).filter(|l| !l.is_empty()).collect()
}

/// Range tous les dessins côte à côte.
pub fn planche() -> Planche {
    const LARGEUR: usize = 96;
    let (mut x, mut y, mut rang) = (0, 0, 0);
    let mut cadres = Vec::new();
    for i in Image::TOUTES {
        let l = lignes(i.art());
        let (w, h) = (l.iter().map(|l| l.len()).max().unwrap_or(0), l.len());
        if x + w > LARGEUR {
            (x, y, rang) = (0, y + rang, 0);
        }
        cadres.push([x as u16, y as u16, w as u16, h as u16]);
        x += w;
        rang = rang.max(h);
    }
    let hauteur = y + rang;
    let mut octets = vec![0; LARGEUR * hauteur * 4];
    for (i, c) in Image::TOUTES.iter().zip(&cadres) {
        for (dy, ligne) in lignes(i.art()).into_iter().enumerate() {
            for (dx, lettre) in ligne.chars().enumerate() {
                let k = ((c[1] as usize + dy) * LARGEUR + c[0] as usize + dx) * 4;
                octets[k..k + 4].copy_from_slice(&couleur(lettre));
            }
        }
    }
    Planche { largeur: LARGEUR, hauteur, octets, cadres }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planche_bien_rangee() {
        let p = planche();
        assert_eq!(p.octets.len(), p.largeur * p.hauteur * 4);
        for (i, a) in p.cadres.iter().enumerate() {
            assert!(a[2] > 0 && a[3] > 0, "{:?} est vide", Image::TOUTES[i]);
            assert!((a[0] + a[2]) as usize <= p.largeur && (a[1] + a[3]) as usize <= p.hauteur);
            for l in lignes(Image::TOUTES[i].art()) {
                assert_eq!(l.len(), a[2] as usize, "{:?} : lignes de longueurs différentes", Image::TOUTES[i]);
                assert!(l.chars().all(|c| c == '.' || couleur(c)[3] > 0), "{:?} : lettre inconnue", Image::TOUTES[i]);
            }
            for b in &p.cadres[..i] {
                let dehors = a[0] + a[2] <= b[0] || b[0] + b[2] <= a[0] || a[1] + a[3] <= b[1] || b[1] + b[3] <= a[1];
                assert!(dehors, "{:?} recouvre un autre dessin", Image::TOUTES[i]);
            }
        }
    }
}
