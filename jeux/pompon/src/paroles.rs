//! Tous les mots du jeu. Ils ne pressent pas, ne reprochent rien, et ne demandent jamais où l'on était.
//! `{nom}` devient le nom du pompon.

use crate::pompon::Forme;
use crate::temps::Moment;

/// Des noms à souffler, pour qui n'a pas d'idée.
pub const NOMS: [&str; 18] = [
    "Mochi", "Pilou", "Noisette", "Caramel", "Biscuit", "Plume", "Flocon", "Pistache", "Guimauve", "Câlin", "Praline", "Miso", "Cannelle", "Tofu", "Chouquette",
    "Moka", "Pépin", "Nuage",
];

pub fn remplir(texte: &str, nom: &str) -> String {
    texte.replace("{nom}", nom)
}

/// Le bonjour, quand on revient. Les longues absences sont accueillies comme les autres.
pub fn bonjour(m: Moment, dort: bool, n: usize) -> &'static str {
    const MATIN: [&str; 4] = ["{nom} s’étire et te sourit. Bonjour !", "Bon matin ! {nom} a gardé un peu de soleil pour toi.", "{nom} a rêvé d’une fraise géante.", "Coucou ! La maison sent la brioche."];
    const JOUR: [&str; 4] = ["{nom} est tout content de te voir !", "Te voilà ! {nom} regardait passer les nuages.", "Coucou, toi. {nom} te garde une place au chaud.", "{nom} a compté les fleurs du tapis. Il y en a plein."];
    const SOIR: [&str; 4] = ["Bonsoir ! {nom} a allumé la guirlande.", "La journée est finie. Ici, tout est doux.", "{nom} t’attendait pour regarder le ciel.", "Pose ton sac. {nom} s’occupe des câlins."];
    const NUIT: [&str; 4] = ["Chut… Il fait nuit, et tout va bien.", "{nom} est encore debout, juste pour toi.", "La lune est là, {nom} aussi.", "Une petite visite de nuit ? {nom} adore ça."];
    const DODO: [&str; 3] = ["Chut… {nom} dort à poings fermés.", "{nom} rêve. Tu peux rester un moment.", "Zzz… {nom} sourit dans son sommeil."];
    if dort {
        return DODO[n % DODO.len()];
    }
    let l = match m {
        Moment::Matin => &MATIN,
        Moment::Jour => &JOUR,
        Moment::Soir => &SOIR,
        Moment::Nuit => &NUIT,
    };
    l[n % l.len()]
}

/// Ce qu'il raconte de ses rêves au réveil.
pub const REVES: [&str; 8] = [
    "{nom} a rêvé d’une montagne de coussins.",
    "{nom} a rêvé qu’il pleuvait des myrtilles.",
    "{nom} a rêvé que tu étais là. Et c’est vrai !",
    "{nom} a rêvé d’un nuage qui disait bonjour.",
    "{nom} a rêvé qu’il volait, tout doucement.",
    "{nom} a rêvé d’un bain grand comme la mer.",
    "{nom} a rêvé d’une étoile dans sa poche.",
    "{nom} a rêvé d’une chanson, puis l’a oubliée.",
];

/// Une petite carte par jour, dans la boîte du jardin.
pub const LETTRES: [&str; 24] = [
    "Tu n’as rien à réussir aujourd’hui. Être là suffit largement.",
    "J’ai vu un nuage en forme de pantoufle. J’ai pensé à toi.",
    "Bois un verre d’eau. Voilà, c’était tout. Je t’embrasse.",
    "Les escargots arrivent toujours. Prends ton temps, toi aussi.",
    "Il y a des jours sans. Les fleurs aussi ferment la nuit.",
    "Je t’envoie une goutte de soleil. Garde-la bien au sec.",
    "Quelqu’un, quelque part, a souri grâce à toi. Je l’ai su par une abeille.",
    "Détends tes épaules. Encore un peu. Là, c’est parfait.",
    "La lune m’a demandé de tes nouvelles. J’ai dit que tu faisais de ton mieux.",
    "Un petit pas compte. Même un petit pas de pompon.",
    "Recette du jour : une couverture, une boisson chaude, et rien du tout.",
    "Le vent a emporté tes soucis de lundi. Il ne sait plus où il les a mis.",
    "Tu as le droit de dire non. Tu as aussi le droit de faire la sieste.",
    "J’ai planté une graine à ton nom. Elle pousse de travers, elle est magnifique.",
    "On ne voit pas toujours pousser les choses. Elles poussent quand même.",
    "Aujourd’hui, le ciel a mis sa plus belle couleur. Regarde un peu, pour voir ?",
    "Si la journée était longue, elle est bientôt finie. Bravo de l’avoir portée.",
    "Un ami t’attend toujours ici : il est rond, et il sent le savon.",
    "Les hérissons aussi ont besoin de câlins. Il faut juste trouver le bon côté.",
    "Rien ne presse. Même la rivière fait des détours.",
    "Pense à une odeur que tu aimes. Voilà. C’est à toi, pour toujours.",
    "J’ai mis un baiser dans cette enveloppe. S’il est tombé, regarde par terre.",
    "Ton cœur travaille depuis ta naissance sans une pause. Dis-lui merci de ma part.",
    "Demain sera un autre jour. Celui-ci était déjà très bien.",
];
pub const FACTEUR: &str = "La poste des nuages";

/// Les histoires du soir : un titre, puis des phrases que l'on tourne comme des pages.
pub const HISTOIRES: [(&str, [&str; 6]); 12] = [
    ("Le nuage frileux", [
        "Il était une fois un nuage qui avait froid.",
        "Il demanda au vent de le pousser vers le soleil. Le vent, qui avait le temps, souffla tout doucement.",
        "En chemin, le nuage rencontra une chaussette perdue. « Tu as froid, toi aussi ? — Terriblement. »",
        "Alors il se mit en boule dans la chaussette.",
        "Il y faisait si bon qu’il oublia le soleil.",
        "Et depuis, les chaussettes perdues sont toutes tièdes à l’intérieur.",
    ]),
    ("La lune a perdu son bonnet", [
        "Un soir, la lune chercha son bonnet partout.",
        "Sous les montagnes. Derrière la mer. Dans la poche de la nuit.",
        "« C’est peut-être ça ? » dit une chouette, en montrant un petit chapeau de neige sur une cheminée.",
        "C’était bien lui.",
        "La lune le remit, un peu de travers.",
        "Quand elle te paraît plus petite, c’est qu’elle l’a tiré jusqu’aux yeux.",
    ]),
    ("L’escargot qui arrivait en retard", [
        "Un escargot était invité à goûter. Il partit de bonne heure.",
        "Il salua chaque fleur. Il laissa passer trois fourmis, et une feuille.",
        "Quand il arriva, il faisait nuit. « Oh, dit-il, j’ai tout manqué. »",
        "« Tu plaisantes ? dit la coccinelle. On t’attendait pour commencer. »",
        "Le gâteau était encore tiède.",
        "Les bons goûters savent attendre les escargots.",
    ]),
    ("Le bruit sous le lit", [
        "Un petit pompon entendit un bruit sous son lit. « Frout frout. »",
        "Il se pencha, très courageux, avec une oreille d’abord.",
        "C’était un mouton de poussière qui n’osait pas demander une histoire.",
        "Alors le pompon lut un peu plus fort.",
        "Et le mouton de poussière s’endormit le premier.",
        "Si tu entends « frout frout », ce soir, lis un peu plus fort.",
    ]),
    ("La petite graine pressée", [
        "Une graine voulait être un arbre tout de suite.",
        "« Dors un peu », dit la terre. « Bois un peu », dit la pluie.",
        "La graine bouda. Puis elle dormit. Puis elle but.",
        "Un matin, elle sentit quelque chose lui chatouiller la tête : c’était le ciel.",
        "« Je suis un arbre ? — Presque, dit la terre. Tu es une très jolie pousse. »",
        "Et la pousse trouva que c’était déjà beaucoup.",
    ]),
    ("L’étoile maladroite", [
        "Une étoile tombait souvent. Ce n’était pas exprès.",
        "Chaque fois, en bas, quelqu’un disait : « Oh ! Fais un vœu ! »",
        "L’étoile remontait, un peu gênée, et retombait la semaine suivante.",
        "« Je suis la plus maladroite du ciel », soupira-t-elle.",
        "« Tu es celle qu’on attend le plus », répondit la nuit.",
        "Alors, de temps en temps, elle fit exprès.",
    ]),
    ("Le thé des grenouilles", [
        "Tous les soirs, les grenouilles prennent le thé sur un nénuphar.",
        "Il n’y a que quatre places, et elles sont toujours douze.",
        "On se serre. On se tient. On fait très attention à la théière.",
        "Bien sûr, à la fin, tout le monde tombe à l’eau.",
        "« Plouf », dit la mare, qui l’avait vu venir.",
        "Et c’est là que le thé est le meilleur.",
    ]),
    ("Le phare qui avait peur du noir", [
        "Un phare avait peur du noir. C’est pour cela qu’il s’allumait.",
        "Une nuit, un bateau lui fit signe : « Merci pour la lumière ! »",
        "« Oh, dit le phare, c’était pour moi. »",
        "« C’était bien pour nous deux », dit le bateau.",
        "Le phare y réfléchit longtemps, en tournant.",
        "Il a toujours un peu peur. Et il éclaire toujours tout le monde.",
    ]),
    ("Le train des rêves", [
        "Le train des rêves passe quand les lampes s’éteignent.",
        "Il ne siffle pas : il murmure. Il ne va pas vite : il berce.",
        "Pour monter, pas besoin de billet. Il suffit de bâiller.",
        "Première gare : les oreillers. Deuxième gare : la mer calme.",
        "On ne sait jamais le nom de la troisième.",
        "On dort toujours avant.",
    ]),
    ("L’ours qui ne trouvait pas le sommeil", [
        "Un ours cherchait le sommeil. Il regarda sous une pierre. Rien.",
        "Il regarda dans un tronc. Une famille de loirs lui fit « chut ».",
        "Il s’assit, un peu fatigué d’avoir tant cherché.",
        "La mousse était douce. Le vent racontait quelque chose.",
        "L’ours ferma les yeux pour mieux écouter.",
        "Et c’est le sommeil qui le trouva.",
    ]),
    ("La tricoteuse de brouillard", [
        "Au bout du pré vit une araignée qui tricote le brouillard.",
        "Une maille pour l’étang, une maille pour le chemin.",
        "Le matin, tout est rangé dans une grande couverture blanche.",
        "« C’est pour que le jour se réveille doucement », dit-elle.",
        "Puis le soleil tire sur le fil, et tout se défait.",
        "Elle n’est pas fâchée. Elle aime bien recommencer.",
    ]),
    ("Le plus petit câlin du monde", [
        "Une fourmi voulut faire un câlin à une baleine.",
        "Elle réfléchit au problème pendant tout un été.",
        "Puis elle posa une patte sur l’eau, là, au bord.",
        "Loin, très loin, la baleine sentit une chose minuscule et tiède.",
        "« Oh, dit-elle. Quelqu’un pense à moi. »",
        "Il n’y a pas de câlin trop petit.",
    ]),
];

/// Qui il est devenu : son nom d'espèce, et deux mots sur lui.
pub fn forme(f: Forme) -> (&'static str, &'static str) {
    match f {
        Forme::Lapin => ("Pompon lapin", "Il a reçu tant de câlins que ses oreilles ont poussé, pour mieux les entendre arriver."),
        Forme::Ours => ("Pompon ourson", "Bien nourri, bien rond, bien content. Il partage toujours la dernière bouchée."),
        Forme::Axolotl => ("Pompon axolotl", "À force de bains moussants, il lui est venu des plumes d’eau. Il sent le savon."),
        Forme::Mouton => ("Pompon mouton", "Fait de siestes et de rêves. On s’endort rien qu’en le regardant."),
        Forme::Renard => ("Pompon renard", "Le roi des petits jeux. Sa queue prépare déjà la prochaine bêtise."),
        Forme::Grenouille => ("Pompon grenouille", "Il a grandi au jardin, entre la pluie et les pots de fleurs. Il connaît chaque escargot."),
        Forme::Chat => ("Pompon chat", "Vos soirées à deux lui ont fait des moustaches. Il ronronne au clair de lune."),
        Forme::Dragon => ("Pompon dragon", "Un peu de tout, avec beaucoup de cœur : c’est comme ça qu’on élève un petit dragon."),
    }
}

/// Un indice, dans l'album, pour ceux qu'on ne connaît pas encore.
pub fn indice(f: Forme) -> &'static str {
    match f {
        Forme::Lapin => "On raconte qu’il aime les caresses plus que tout.",
        Forme::Ours => "On raconte qu’il suit l’odeur des goûters.",
        Forme::Axolotl => "On raconte qu’il vit dans la mousse du bain.",
        Forme::Mouton => "On raconte qu’il fait de très longues siestes.",
        Forme::Renard => "On raconte qu’il ne refuse jamais un jeu.",
        Forme::Grenouille => "On raconte qu’il passe ses journées au jardin.",
        Forme::Chat => "On raconte qu’il ne vient que le soir.",
        Forme::Dragon => "On raconte qu’il aime tout, à parts égales.",
    }
}

/// Le souffle : inspirer, garder, souffler.
pub const SOUFFLE: [&str; 3] = ["Inspire…", "Garde…", "Souffle…"];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pompon::FORMES;

    #[test]
    fn des_mots_courts_et_sans_reproche() {
        let mut tout: Vec<&str> = LETTRES.to_vec();
        tout.extend(REVES);
        tout.extend(HISTOIRES.iter().flat_map(|h| h.1));
        for f in FORMES {
            tout.extend([forme(f).1, indice(f)]);
        }
        for m in [Moment::Matin, Moment::Jour, Moment::Soir, Moment::Nuit] {
            tout.extend((0..4).flat_map(|n| [bonjour(m, false, n), bonjour(m, true, n)]));
        }
        for t in tout {
            assert!(t.chars().count() <= 110, "trop long : {t}");
            assert!(!t.contains('\''), "apostrophe droite : {t}");
            let bas = t.to_lowercase();
            for mot in ["manqué de", "abandon", "où étais", "enfin là", "faim", "dépêche", "triste"] {
                assert!(!bas.contains(mot), "« {mot} » dans : {t}");
            }
        }
        assert!(NOMS.iter().all(|n| n.chars().count() <= 12));
        assert_eq!(remplir("{nom} dort.", "Miso"), "Miso dort.");
    }
}
