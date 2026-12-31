//! Le catalogue des objets 3D : un nom pour chacun, et la façon de le modeler.

use crate::betes::{self, corps, patte, tete};
use crate::decor;
use crate::maths::v3;
use crate::sdf::{Maillage, Pt};

macro_rules! modeles {
    ($($nom:ident => $forme:expr),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Mod { $($nom),* }

        impl Mod {
            pub const TOUS: &'static [Mod] = &[$(Mod::$nom),*];

            pub fn construire(self) -> Maillage {
                match self { $(Mod::$nom => $forme),* }
            }
        }
    };
}

/// Petit objet porté sur la tête ou posé sur l'eau.
fn bibelot(f: fn(crate::maths::V3) -> Pt) -> Maillage {
    decor::suspendu(v3(-0.26, -0.05, -0.22), v3(0.26, 0.40, 0.22), 0.021, f)
}

modeles! {
    // Bêtes
    CapybaraCorps => corps(betes::capybara_corps),
    CapybaraTete => tete(betes::capybara_tete),
    CapybaraPatte => patte(betes::capybara_patte),
    CanetonCorps => corps(betes::caneton_corps),
    CanetonTete => tete(betes::caneton_tete),
    CanetonPatte => patte(betes::caneton_patte),
    LapinCorps => corps(betes::lapin_corps),
    LapinTete => tete(betes::lapin_tete),
    LapinPatte => patte(betes::lapin_patte),
    ChatCorps => corps(betes::chat_corps),
    ChatTete => tete(betes::chat_tete),
    ChatPatte => patte(betes::chat_patte),
    GrenouilleCorps => corps(betes::grenouille_corps),
    GrenouilleTete => tete(betes::grenouille_tete),
    GrenouillePatte => patte(betes::grenouille_patte),
    MoutonCorps => corps(betes::mouton_corps),
    MoutonTete => tete(betes::mouton_tete),
    MoutonPatte => patte(betes::mouton_patte),
    AxolotlCorps => corps(betes::axolotl_corps),
    AxolotlTete => tete(betes::axolotl_tete),
    AxolotlPatte => patte(betes::axolotl_patte),
    PingouinCorps => corps(betes::pingouin_corps),
    PingouinTete => tete(betes::pingouin_tete),
    PingouinPatte => patte(betes::pingouin_patte),
    PandaCorps => corps(betes::panda_corps),
    PandaTete => tete(betes::panda_tete),
    PandaPatte => patte(betes::panda_patte),
    RenardCorps => corps(betes::renard_corps),
    RenardTete => tete(betes::renard_tete),
    RenardPatte => patte(betes::renard_patte),
    // Coiffes de bain
    Yuzu => bibelot(betes::yuzu),
    Fraise => bibelot(betes::fraise),
    Mochi => bibelot(betes::mochi),
    Brin => bibelot(betes::brin),
    Serviette => bibelot(betes::serviette),
    Etoile => decor::grande_etoile(),
    // Îles et ciel
    IleYuzu => decor::ile(0),
    IleFraise => decor::ile(1),
    IleMatcha => decor::ile(2),
    IleLavande => decor::ile(3),
    IleLune => decor::ile(4),
    GrosNuage => decor::gros_nuage(),
    PetitNuage => decor::petit_nuage(),
    Barque => decor::barque(),
    // Verdure
    ArbreYuzu => decor::arbre_yuzu(),
    Cerisier => decor::cerisier(),
    Pin => decor::pin(),
    Bambou => decor::bambou(),
    Glycine => decor::glycine(),
    ArbreLune => decor::arbre_lune(),
    Paquerettes => decor::fleurs(0xFFFDF8, 0xFFD979),
    Tulipes => decor::fleurs(0xF9A9B9, 0xFFF0C9),
    Violettes => decor::fleurs(0xC9B2F2, 0xFFF0C9),
    Myosotis => decor::fleurs(0xBCD2FA, 0xFFF6D6),
    HerbeVerte => decor::herbe(0xB4DDA4),
    HerbeRose => decor::herbe(0xF5B3C1),
    HerbeLilas => decor::herbe(0xC5AEEC),
    HerbeBleue => decor::herbe(0xAEBFEF),
    Cailloux => decor::cailloux([0xEDE6F1, 0xFFF1E2, 0xE2EAF1]),
    Champignons => decor::champignons(),
    Dalle => decor::dalle(),
    BuissonVert => decor::buisson(0xCFEDC2, 0xA3D3A0, None),
    Fraisier => decor::buisson(0xCFEDC2, 0xA6D6A4, Some(0xF78FA0)),
    BuissonMatcha => decor::buisson(0xD5E9B4, 0xACCB8B, Some(0xFFFBF2)),
    BuissonLune => decor::buisson(0xEEF2FF, 0xBCC8F4, Some(0xFFEFB8)),
    Lavande => decor::lavande(),
    Cristaux => decor::cristaux(),
    // Lumières
    Lanterne => decor::lanterne(),
    LanterneVolante => decor::lanterne_volante(),
    Guirlande => decor::guirlande(1.55),
    // Île Yuzu
    BainYuzu => decor::bain_yuzu(),
    Bec => decor::bec(),
    Ombrelle => decor::ombrelle(),
    Canard => decor::canard(),
    Kiosque => decor::kiosque(),
    Coussin => decor::coussin(),
    Mochis => decor::mochis(),
    Panier => decor::panier(),
    Dango => decor::dango(),
    // Île Fraise
    BainFraise => decor::bain_fraise(),
    Creme => decor::creme(),
    Ballon => decor::ballon(),
    Matelas => decor::matelas(),
    Tipi => decor::tipi(),
    Mobile => decor::mobile(),
    // Île Matcha
    BainMatcha => decor::bain_matcha(),
    Marchepied => decor::marchepied(),
    Fouet => decor::fouet(),
    Natte => decor::natte(),
    Kotatsu => decor::kotatsu(),
    Paravent => decor::paravent(),
    Theiere => decor::theiere(),
    // Île Lavande
    Tonneau => decor::tonneau(),
    Portique => decor::portique(),
    Siege => decor::siege(),
    // Île Lune
    BainLune => decor::bain_lune(),
    Lune => decor::lune(),
    Ponton => decor::ponton(),
    Reserve => decor::reserve(),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sdf::Chantier;

    /// Chaque objet se maille, sans facette manquante ni maillage démesuré pour un téléphone.
    #[test]
    fn catalogue_complet() {
        let mut total = 0;
        for m in Mod::TOUS {
            let maillage = m.construire();
            let triangles = maillage.indices.len() / 3;
            total += triangles;
            assert!(triangles > 60, "{m:?} : {triangles} triangles");
            assert!(triangles < 60_000, "{m:?} : {triangles} triangles");
            assert!(maillage.sommets.iter().all(|s| s.p.norme().is_finite() && s.n.norme() > 0.5), "{m:?} : sommet abîmé");
            println!("{m:?} : {triangles}");
        }
        println!("total : {total} triangles, {} objets", Mod::TOUS.len());
    }

    /// Modelé tranche par tranche, un objet est exactement le même que d'un seul coup.
    #[test]
    fn par_petits_bouts() {
        for m in [Mod::IleYuzu, Mod::Natte, Mod::Portique, Mod::CapybaraTete] {
            let (entier, mut chantier, mut seances) = (m.construire(), Chantier::default(), 1);
            // Une montre toujours en retard : une seule tranche par séance.
            let maillage = loop {
                if let Some(fini) = chantier.avancer(|| 1.0, 0.0, || m.construire()) {
                    break fini;
                }
                seances += 1;
            };
            assert!(seances > 20, "{m:?} : {seances} séances");
            assert_eq!(maillage.indices, entier.indices, "{m:?}");
            assert_eq!(maillage.octets(), entier.octets(), "{m:?}");
        }
    }
}
