//! Ce que se disent les habitants, les lettres et les bouteilles à la mer.
//! `{nom}` devient le nom du joueur. Rien ne suppose qui il est : ni accord, ni genre.

use crate::maths::Hasard;
use crate::objets::Objet;
use crate::persos::{Bete, Chapeau, Coupe, Oreilles, Queue, Tenue};
use crate::temps::{Instant, Meteo, Moment};
use crate::toile::Couleur;

pub struct Voisin {
    pub nom: &'static str,
    pub espece: &'static str,
    pub bete: Bete,
    pub tenue: Tenue,
    /// Couleur de son étiquette dans les dialogues.
    pub teinte: Couleur,
    /// Hauteur de sa voix (note MIDI).
    pub voix: i32,
    /// Une phrase pour le carnet.
    pub mot: &'static str,
    /// Couche-tôt ou oiseau de nuit : heures où il est dehors.
    pub debout: (f32, f32),
    /// Ce qui lui fait le plus plaisir.
    pub aime: fn(Objet) -> bool,
    pub gouts: &'static str,
    pub matin: [&'static str; 2],
    pub soir: [&'static str; 2],
    pub bavardages: [&'static str; 11],
    /// Une par saison, de printemps à hiver.
    pub saisons: [&'static str; 4],
    pub pluie: &'static str,
    /// Quand on se connaît bien.
    pub amis: [&'static str; 3],
    /// « {objet} » : ce qui est demandé.
    pub demande: &'static str,
    pub merci: &'static str,
    pub adore: &'static str,
    pub lettres: [&'static str; 5],
    /// Rangs des meubles, chapeaux ou tenues offerts avec les lettres.
    pub cadeaux: [Objet; 5],
}

const fn bete(oreilles: Oreilles, queue: Queue, poil: Couleur, clair: Couleur, detail: Couleur, joues: Couleur, bec: bool) -> Bete {
    Bete { oreilles, queue, poil, clair, detail, joues, bec }
}
const fn tenue(coupe: Coupe, couleur: Couleur, seconde: Couleur) -> Tenue {
    Tenue { coupe, couleur, seconde, chapeau: Chapeau::Aucun }
}

pub const VOISINS: [Voisin; 7] = [
    Voisin {
        nom: "Biscotte",
        espece: "lapine",
        bete: bete(Oreilles::Lapin, Queue::Pompon, 0xF6DCC2, 0xFFF9F0, 0xF9B4B8, 0xF9A9A6, false),
        tenue: tenue(Coupe::Tablier, 0xF4A9B8, 0xFFF9F0),
        teinte: 0xF7A9C2,
        voix: 79,
        mot: "Son four ne refroidit jamais. Son cœur non plus.",
        debout: (6.5, 21.5),
        aime: |o| matches!(o, Objet::Fruit(_)),
        gouts: "Les fruits, pour ses tartes",
        matin: ["Oh, {nom} ! Tu tombes bien, la première fournée sort à l’instant.", "Bonjour {nom} ! Tu as bien dormi ? Moi j’ai rêvé de brioche."],
        soir: ["Bonsoir {nom}. J’ai mis une tarte à refroidir sur le rebord, tu la sens d’ici ?", "Coucou {nom} ! C’est l’heure où tout sent la cannelle."],
        bavardages: [
            "Le secret d’une bonne tarte, c’est d’en faire deux. Une pour goûter, une pour partager.",
            "Ce matin j’ai raté mes sablés. Eh bien, ratés, ils sont délicieux !",
            "Si tu as une petite journée, viens t’asseoir près du four. Il ne pose pas de questions.",
            "J’ai compté : il faut onze pommes pour une grande tarte, et une douzième pour la cuisinière.",
            "Basile s’est endormi le nez dans la farine. Il a éternué un nuage !",
            "Tu manges bien, au moins ? Un goûter, ça compte double quand on le prend dehors.",
            "Je laisse toujours une assiette de plus sur la table. On ne sait jamais qui passera.",
            "Ma maison pousse un peu à chaque pluie. L’an prochain, j’aurai peut-être un étage.",
            "On m’a demandé la recette du bonheur. J’ai donné celle du chocolat chaud, c’est presque pareil.",
            "Tu peux secouer mes arbres autant que tu veux, les fruits reviennent toujours.",
            "Prends ton temps. La pâte lève à son rythme, et nous aussi.",
        ],
        saisons: [
            "Les cerisiers sont en fleurs ! J’en mets partout, même dans le thé.",
            "Il fait si doux que mon beurre fond tout seul. Glace pour tout le monde !",
            "La saison des compotes ! Mon île préférée de l’année.",
            "Par ce froid, une seule solution : une brioche dans chaque poche.",
        ],
        pluie: "Il pleut ! Le temps parfait pour des crêpes.",
        amis: [
            "Tu sais, {nom}, depuis que tu es là, je fais toujours une part de plus.",
            "J’ai donné ton nom à un gâteau. Il est tout simple, et tout le monde en reprend.",
            "Avec toi, même la vaisselle devient un bon moment.",
        ],
        demande: "Dis, {nom}, il me manque {objet} pour finir ma recette. Si tu en croises… sans te presser !",
        merci: "Oh, exactement ce qu’il me fallait ! Tiens, c’est pour toi. J’insiste, avec la patte et tout.",
        adore: "Des fruits ! Ils sentent le soleil. Je file les mettre en tarte !",
        lettres: [
            "Merci pour ta visite ! J’ai retrouvé des miettes sur ta chaise, je les ai données aux oiseaux de ta part.",
            "J’ai fait trop de pâte, alors j’ai fait trop de biscuits, alors j’ai pensé à toi.",
            "Il y a une petite place à côté de mon four. Elle porte ton nom, à la farine.",
            "Quand tu passes le pont, je mets l’eau à chauffer. Je reconnais ton pas.",
            "On dit qu’une maison, c’est là où quelqu’un garde une part pour toi. Alors tu en as deux.",
        ],
        cadeaux: [Objet::Fruit(0), Objet::Meuble(1), Objet::Tenue(7), Objet::Meuble(16), Objet::Meuble(25)],
    },
    Voisin {
        nom: "Basile",
        espece: "ours",
        bete: bete(Oreilles::Ours, Queue::Pompon, 0xBE9070, 0xEBD0B0, 0xEBD0B0, 0xF0A08E, false),
        tenue: tenue(Coupe::Echarpe, 0x9CC7A0, 0xE88F7A),
        teinte: 0xA8CF96,
        voix: 57,
        mot: "Il parle peu, dort beaucoup, et connaît le nom de chaque fleur.",
        debout: (9.0, 20.5),
        aime: |o| matches!(o, Objet::Fleur(_) | Objet::Graine(_)),
        gouts: "Les fleurs, une à la fois",
        matin: ["Hmm… Bonjour, {nom}. Je suis réveillé. Presque.", "Oh. {nom}. Le jour a commencé sans moi, je crois."],
        soir: ["Bonsoir {nom}. J’allais justement m’allonger. Encore.", "Le soleil se couche. C’est un sage, le soleil."],
        bavardages: [
            "J’ai planté une graine, hier. Depuis, je la regarde. Il ne se passe rien. C’est très bien.",
            "Les fleurs n’essaient pas d’être belles. Elles sont, et puis voilà.",
            "J’ai fait une sieste. Puis une autre, pour comparer.",
            "Si tu arroses une pousse, elle fleurit deux fois plus vite. Mais elle ne t’en voudra pas si tu oublies.",
            "Une abeille s’est posée sur mon nez. On a bavardé une heure.",
            "Je n’aime pas trop le bruit. Mais ta voix, ça va.",
            "Parfois, je ne fais rien. Je le fais avec soin.",
            "Biscotte met du miel de côté pour moi. Elle croit que je ne sais pas.",
            "Tu peux t’asseoir. On n’est pas obligés de parler.",
            "J’ai mis des couvertures sur les pots. Pas parce qu’il fait froid. Par gentillesse.",
            "Quand ça va trop vite dans ma tête, je compte les pétales. Essaie, un jour.",
        ],
        saisons: [
            "Tout pousse. Même moi, je crois. Un peu en largeur.",
            "L’ombre de ma souche fait exactement ma taille. J’ai de la chance.",
            "Les feuilles tombent. Elles ont bien travaillé, elles peuvent se reposer.",
            "D’habitude, je dors tout l’hiver. Mais cette année, je voulais voir la neige. Et toi.",
        ],
        pluie: "Il pleut. Les fleurs boivent. Je ne les dérange pas.",
        amis: [
            "Je t’ai gardé la bonne moitié du banc.",
            "J’ai donné ton nom à une fleur. Elle pousse de travers. C’est ma préférée.",
            "Je ne sais pas bien dire les choses. Alors je t’ai fait un bouquet. Dans ma tête.",
        ],
        demande: "Hmm… {nom} ? J’aimerais bien {objet}. Un jour. Ou l’autre.",
        merci: "Oh. Tu y as pensé. … Attends, je cherche mes mots. … Tiens. Et merci.",
        adore: "Une fleur. Pour moi. … Je vais lui trouver un pot. Et peut-être un prénom.",
        lettres: [
            "Bonjour. C’est Basile. J’ai mis longtemps à écrire. Voilà. À bientôt.",
            "La graine a germé. Je voulais que tu le saches en premier.",
            "Il y a un coin de mousse très doux derrière ma souche. Tu peux y venir quand tu veux.",
            "Aujourd’hui j’ai ri tout seul en pensant à toi. Un merle m’a regardé bizarrement.",
            "Je dors mieux depuis que je sais que tu habites à côté.",
        ],
        cadeaux: [Objet::Graine(5), Objet::Meuble(39), Objet::Meuble(9), Objet::Meuble(20), Objet::Meuble(19)],
    },
    Voisin {
        nom: "Nénu",
        espece: "grenouille",
        bete: bete(Oreilles::Grenouille, Queue::Aucune, 0x9FD68E, 0xE9F6CC, 0xFFFFFF, 0xF9B0A6, false),
        tenue: tenue(Coupe::Raye, 0xFFF9F0, 0x7FA8D8),
        teinte: 0x9FD68E,
        voix: 69,
        mot: "Poète de mare. Ses vers riment, ou presque.",
        debout: (7.5, 23.0),
        aime: |o| matches!(o, Objet::Insecte(_)),
        gouts: "Les petites bêtes (pour les dessiner !)",
        matin: ["{nom} ! Le matin est une page blanche, et tu es la première virgule.", "Bonjour bonjour ! J’ai trouvé une rime en « brume ». C’était « plume »."],
        soir: ["Bonsoir {nom}. La lune prend son bain dans ma mare, chut.", "Ah, {nom} ! Le soir me rend lyrique. Déjà que le matin aussi."],
        bavardages: [
            "Ô théière, ma maison, tu infuses les saisons… Ça te plaît ? J’y travaille.",
            "J’écris un poème sur le silence. Il fait zéro ligne, pour l’instant.",
            "Un nénuphar, c’est une assiette qui a rêvé d’être une fleur.",
            "J’ai fait la sieste sur une feuille. J’ai dérivé jusqu’à midi.",
            "Non, je ne mange pas d’insectes ! Je les dessine. Ils sont très bons modèles.",
            "Réglisse a mis un de mes poèmes en musique. On n’a rien compris, c’était sublime.",
            "Quand je ne trouve pas mes mots, je plonge. Ils sont souvent au fond.",
            "Il paraît que ma maison siffle quand l’eau est prête. Moi, je dors à poings fermés.",
            "Tu marches d’un pas en trois syllabes. C’est rare, garde-le.",
            "La mare est petite, mais le ciel tient dedans en entier.",
            "Un poème n’a pas besoin d’être fini. Un après-midi non plus.",
        ],
        saisons: [
            "Le printemps ! Il y a tant de têtards que j’ai dû apprendre des prénoms.",
            "L’été, je mets un glaçon dans la théière. Et je m’installe à côté.",
            "Les feuilles d’automne, ce sont les lettres que les arbres n’envoient pas.",
            "La mare a gelé un peu. J’ai écrit ton nom dessus en patinant. Avec une faute.",
        ],
        pluie: "Il pleut, {nom} ! Mille gouttes, mille notes, et moi au premier rang !",
        amis: [
            "J’ai cherché une rime à « {nom} ». Rien n’est assez joli.",
            "Mon recueil a un titre, maintenant : « Quelqu’un traverse le pont ». C’est toi, quelqu’un.",
            "Les amis, c’est comme les nénuphars : ça tient à la surface grâce à ce qu’il y a dessous.",
        ],
        demande: "{nom} ! Pour mon prochain dessin, il me faudrait {objet}. La Muse n’est pas pressée, prends ton temps.",
        merci: "Quelle merveille ! Je sens venir un sonnet. En échange, accepte ceci.",
        adore: "Oh ! Regarde-moi ces pattes ! Je le dessine, puis je le laisse repartir. Promis.",
        lettres: [
            "Ta visite, un rond dans l’eau / qui s’agrandit. / C’est beau. (Il manque une rime, je sais.)",
            "J’ai essayé d’écrire triste, pour changer. Puis j’ai pensé à toi, et c’est devenu une chanson.",
            "Ci-joint : un après-midi. Je n’en avais pas l’usage, prends-le.",
            "Ce soir la mare avait deux lunes. Je t’en ai mis une de côté.",
            "Je cherchais un mot pour dire « content que tu existes ». J’ai trouvé : {nom}.",
        ],
        cadeaux: [Objet::Fleur(2), Objet::Meuble(21), Objet::Chapeau(2), Objet::Meuble(14), Objet::Chapeau(6)],
    },
    Voisin {
        nom: "Réglisse",
        espece: "chat",
        bete: bete(Oreilles::Chat, Queue::Fine, 0x7A6E90, 0xCDC2D8, 0xF4A9B8, 0xF29BB0, false),
        tenue: tenue(Coupe::Pull, 0xF6CB66, 0xFFFFFF),
        teinte: 0xB9A7E0,
        voix: 64,
        mot: "Musicien de fin d’après-midi. Fait semblant de s’en moquer.",
        debout: (11.0, 1.5),
        aime: |o| matches!(o, Objet::Poisson(_)),
        gouts: "Le poisson. Évidemment.",
        matin: ["Mrrr… {nom}. Il est tôt. Quoi, onze heures ? C’est ce que je dis.", "Salut {nom}. Parle doucement, mes oreilles dorment encore."],
        soir: ["Tiens, {nom}. Juste à temps pour la bonne lumière.", "Bonsoir. J’accordais la nuit, elle était un peu basse."],
        bavardages: [
            "J’ai composé une chanson. Elle dure trois secondes. Tout est dit.",
            "Je n’attendais personne. Mais bon, puisque tu es là, reste.",
            "Je suis tombé du toit ce matin. C’était voulu.",
            "La citrouille, c’est pour l’acoustique. Et aussi parce que c’est rond.",
            "Si tu entends de la musique le soir, c’est moi. Ou les grillons. On joue ensemble.",
            "Je n’aime pas l’eau. Je regarde Galet pêcher, c’est purement scientifique.",
            "Il y a un rayon de soleil près de ma porte entre trois et quatre. Je le prête, parfois.",
            "J’ai poussé un verre de la table. Pour voir. Il est tombé.",
            "Les gens pressés ratent toujours le refrain.",
            "Nénu dit que je suis sensible. N’importe quoi. … Il a dit quoi d’autre ?",
            "Fais une pause. Même les meilleures musiques ont des silences.",
        ],
        saisons: [
            "Trop de papillons. Je n’arrive plus à avoir l’air sérieux.",
            "Il fait chaud. Je suis devenu liquide vers midi.",
            "Ma maison est de saison. J’étais là avant la mode.",
            "La neige, c’est froid, c’est mouillé, et… bon, d’accord, c’est joli.",
        ],
        pluie: "Il pleut. Je proteste. En si bémol.",
        amis: [
            "Je ne dis pas que tu m’as manqué. Je dis que la journée était mal accordée.",
            "J’ai écrit une chanson sur toi. Non, tu ne peux pas l’entendre. … Bon, demain.",
            "Tu peux me gratter derrière l’oreille. Une fois. Allez, deux.",
        ],
        demande: "Eh, {nom}. Hypothétiquement… si tu croisais {objet}, je ne dirais pas non.",
        merci: "Pour moi ? Pff. … Merci. Tiens, prends ça, ça traînait. Ça ne traînait pas du tout.",
        adore: "Du poisson ! Je veux dire… ah. Oui. Pose ça là. RONRON. Pardon.",
        lettres: [
            "J’écris parce que Nénu m’a forcé. Voilà. C’était bien, l’autre jour.",
            "J’ai trouvé un accord qui te ressemble. Il sonne mieux le soir.",
            "Ne le dis à personne, mais j’ai souri. Une fois. Mardi.",
            "Si un jour ça ne va pas, frappe à la citrouille. Même à une heure impossible. Surtout là.",
            "La chanson est finie. Elle s’appelle « {nom} ». Trois minutes. C’est ma plus longue.",
        ],
        cadeaux: [Objet::Poisson(0), Objet::Meuble(13), Objet::Tenue(6), Objet::Meuble(29), Objet::Meuble(24)],
    },
    Voisin {
        nom: "Hulotte",
        espece: "chouette",
        bete: bete(Oreilles::Aigrettes, Queue::Aucune, 0xA88BB8, 0xF6EBF4, 0xF6BE57, 0xF7A9B4, true),
        tenue: tenue(Coupe::Carreaux, 0x7F92C4, 0xF6DE9A),
        teinte: 0x9DB4F2,
        voix: 72,
        mot: "Elle a prénommé toutes les étoiles. Il en reste deux ou trois.",
        debout: (15.0, 4.0),
        aime: |o| matches!(o, Objet::Insecte(9 | 10 | 13 | 7) | Objet::Coquillage(5) | Objet::Meuble(_)),
        gouts: "Ce qui brille, et les bestioles de nuit",
        matin: ["Hou ? {nom} ? Encore debout ? … Ah. DÉJÀ debout.", "Bonjour {nom}. Je finis ma nuit, elle était pleine d’étoiles."],
        soir: ["Hou hou, {nom} ! Le ciel s’allume, tu arrives au bon moment.", "Bonsoir {nom}. Ce soir, la visibilité est à croquer."],
        bavardages: [
            "Cette petite étoile, là, je l’ai appelée Gérard. Elle a l’air contente.",
            "La lumière des étoiles met des années à venir. Toi, tu as mis dix minutes. Merci d’avoir fait vite.",
            "Mon gland a une lucarne. J’y ai mis la longue-vue, et un coussin.",
            "La nuit n’est pas noire, tu sais. Elle est bleue, avec des trous de lumière.",
            "J’ai compté les étoiles hier. J’ai perdu le fil à cause d’un biscuit.",
            "On croit que les chouettes sont sages. En vrai, on hoche beaucoup la tête.",
            "Si tu n’arrives pas à dormir, viens. Je connais des histoires très longues et très calmes.",
            "Le phare clignote pour dire bonne nuit aux bateaux. Même quand il n’y en a pas.",
            "Quand tout paraît trop grand, je regarde encore plus grand. Bizarrement, ça apaise.",
            "J’ai un livre sur les nuages. Il faut le relire tous les jours, ils changent.",
            "Tu brilles un peu, tu sais ? Mais si. J’ai l’œil pour ça.",
        ],
        saisons: [
            "Au printemps, les nuits sentent la terre mouillée et les projets.",
            "L’été, les lucioles descendent. Je crois que ce sont des étoiles en vacances.",
            "L’automne, c’est la meilleure saison pour les plaids et les constellations.",
            "En hiver, le ciel est si clair qu’on entendrait presque les étoiles tinter.",
        ],
        pluie: "Pas d’étoiles ce soir. Ça ne fait rien, elles sont derrière. Elles attendent.",
        amis: [
            "J’ai nommé une étoile « {nom} ». Troisième à gauche du grand sapin.",
            "Les chouettes voient dans le noir. Alors si un jour il fait sombre, je te guiderai.",
            "J’aime quand tu montes jusqu’ici. Le plateau est plus haut avec toi. Façon de parler.",
        ],
        demande: "Hou, {nom} ! Pour mes observations, j’aurais besoin d’étudier {objet}. Rien ne presse, l’univers est patient.",
        merci: "Fascinant ! Je le note dans mon carnet, avec une étoile à côté. Et ceci est pour toi.",
        adore: "Oh, ça brille ! Ou ça volette ! Dans les deux cas, je suis ravie.",
        lettres: [
            "Observation du soir : ciel dégagé, visite de {nom}, humeur excellente.",
            "J’ai vu une étoile filante. J’ai fait un vœu pour toi, parce que j’avais déjà tout.",
            "Voici de quoi éclairer un petit coin de chez toi. Les petits coins le méritent aussi.",
            "Si tu te réveilles la nuit, regarde vers le plateau. Il y aura toujours une fenêtre allumée.",
            "D’après mes calculs, la chance de te rencontrer était minuscule. L’univers a bien travaillé.",
        ],
        cadeaux: [Objet::Coquillage(5), Objet::Meuble(21), Objet::Papier(5), Objet::Meuble(6), Objet::Chapeau(9)],
    },
    Voisin {
        nom: "Mandarine",
        espece: "renarde",
        bete: bete(Oreilles::Renard, Queue::Touffue, 0xF0A468, 0xFFF6E8, 0xFFF6E8, 0xF79A86, false),
        tenue: tenue(Coupe::Salopette, 0x7FB6C9, 0xFFFFFF),
        teinte: 0xF6B27A,
        voix: 76,
        mot: "Exploratrice de grands chemins, surtout de ceux d’ici.",
        debout: (6.0, 21.0),
        aime: |o| matches!(o, Objet::Coquillage(_) | Objet::Fruit(5 | 4)),
        gouts: "Les trésors : coquillages, pommes de pin",
        matin: ["{nom} ! {nom} ! Je suis debout depuis l’aube, j’ai DÉJÀ fait trois fois le tour de l’île !", "Bonjour {nom} ! Aujourd’hui, aventure ! Ou pique-nique. Ou aventure ET pique-nique."],
        soir: ["Ouf ! Bonsoir {nom}. Quelle expédition. Je suis allée jusqu’au phare. Et retour !", "Bonsoir {nom} ! Je vide mes poches : douze cailloux, une plume, zéro regret."],
        bavardages: [
            "J’ai dessiné une carte de l’île. J’ai mis un cœur sur tous les bons coins. Il n’y a plus de place.",
            "Je me suis perdue ce matin ! Exprès. C’est la meilleure façon de trouver des choses.",
            "Tape sur les rochers, parfois ils rendent des boutons. Personne ne sait pourquoi. Moi non plus. C’est GÉNIAL.",
            "Mon record : le tour de l’île en quatre siestes.",
            "Les pas dans le sable, c’est comme écrire son journal. La mer le lit chaque soir.",
            "Sous le plateau, on entend l’eau chanter. J’ai essayé de faire la deuxième voix.",
            "Un jour, j’irai voir ce qu’il y a derrière l’horizon. Et je reviendrai vite te raconter.",
            "J’ai un sac à dos pour les goûters et un autre pour les trésors. Je confonds, des fois.",
            "La plage change tous les matins ! Va voir, il y a sûrement quelque chose pour toi.",
            "Courir, c’est bien. S’arrêter au milieu du pont aussi.",
            "Même un tout petit tour, ça compte. Même jusqu’à la boîte aux lettres.",
        ],
        saisons: [
            "Tout a refleuri ! Je dois refaire ma carte, il y a du rose partout.",
            "J’ai plongé, j’ai séché, j’ai replongé. Programme de l’été.",
            "En automne, je deviens invisible dans les feuilles ! Tu me vois ? … Et là ?",
            "De la neige ! Des traces ! Je suis les miennes depuis une heure, c’est haletant.",
        ],
        pluie: "Il pleut ! Bottes ! Flaques ! VITE !",
        amis: [
            "Sur ma carte, ta maison est l’endroit marqué d’une croix. Tu sais, comme pour les trésors.",
            "Si je découvre une île, je l’appelle « {nom} ». Et on y va à deux !",
            "J’explore beaucoup, mais ce que je préfère, c’est rentrer et te trouver là.",
        ],
        demande: "{nom}, mission spéciale ! Je cherche {objet}. Pas de limite de temps, une vraie mission tranquille.",
        merci: "TU L’AS TROUVÉ ! Mission accomplie ! Voilà ta récompense, tu l’as méritée mille fois !",
        adore: "UN TRÉSOR ! Pour moi ?! Je le mets dans la poche du dessus. Celle des choses importantes.",
        lettres: [
            "Rapport d’expédition : chez toi, c’est très joli. Je reviendrai. Souvent.",
            "J’ai trouvé ça en chemin et j’ai pensé « ça, c’est pour {nom} ». J’ai couru jusqu’à la boîte !",
            "Je t’ai dessiné un raccourci. Il est plus long, mais il passe par toutes les fleurs.",
            "Si tu n’as pas envie de sortir, je viens avec l’aventure dans mon sac. Elle tient, elle est pliable.",
            "J’ai fait le tour du monde de l’île, et devine quoi : le meilleur endroit, c’était à côté de toi.",
        ],
        cadeaux: [Objet::Coquillage(2), Objet::Meuble(33), Objet::Chapeau(1), Objet::Meuble(41), Objet::Meuble(40)],
    },
    Voisin {
        nom: "Galet",
        espece: "loutre",
        bete: bete(Oreilles::Loutre, Queue::Epaisse, 0xA48270, 0xEFDDCA, 0xC9A28D, 0xF0A08E, false),
        tenue: tenue(Coupe::Cire, 0xFFD96B, 0xFFFDF6),
        teinte: 0xFFD98A,
        voix: 60,
        mot: "Il pêche sans hameçon. C’est pour la conversation.",
        debout: (5.5, 21.5),
        aime: |o| matches!(o, Objet::Poisson(_) | Objet::Coquillage(_)),
        gouts: "Tout ce qui vient de l’eau",
        matin: ["Salut {nom}. La mer est d’huile, ce matin. D’olive, je dirais.", "Bonjour {nom}. Les vagues ont demandé de tes nouvelles."],
        soir: ["Bonsoir {nom}. La marée rentre, moi aussi. Bientôt.", "Ah, {nom}. Viens voir, le soleil se couche dans la soupe."],
        bavardages: [
            "Quand le flotteur plonge, touche l’eau. S’il ne fait que trembler, attends. La mer aime prendre son temps.",
            "J’ai pêché une théière, une fois. J’ai fait du thé. Il était salé.",
            "Si un poisson s’en va, c’est qu’il avait un rendez-vous. Il y en aura d’autres.",
            "Je dors en tenant la patte d’un bout de bois. Pour ne pas dériver.",
            "La mer apporte des bouteilles, le matin. Quelqu’un, quelque part, a pensé à nous.",
            "Un bon caillou, ça se choisit à l’oreille. Écoute : tic. Celui-là, c’est un bon.",
            "On me demande si je m’ennuie, à regarder l’eau. Autant demander à l’eau.",
            "Réglisse vient tous les jours « par hasard », à l’heure du poisson. Je ne dis rien.",
            "Les vagues reviennent toujours. J’ai mis du temps à trouver ça rassurant. Maintenant, oui.",
            "Rien attrapé aujourd’hui. Excellente journée.",
            "Flotter, c’est facile. Il suffit d’arrêter d’essayer de ne pas couler.",
        ],
        saisons: [
            "L’eau se réchauffe. J’y ai mis une patte, elle a dit oui.",
            "Bonne saison pour ne rien faire dans l’eau plutôt que sur la terre.",
            "Les saumons remontent. Je leur tiens la porte.",
            "La mer fume, le matin. On dirait une très grande tasse.",
        ],
        pluie: "Il pleut dans la mer. Elle ne s’en est pas aperçue.",
        amis: [
            "J’ai deux tabourets sur le ponton, maintenant. Avant, il n’y en avait qu’un.",
            "Mon plus joli caillou, je le garde pour toi. Il faut juste que je me décide à le lâcher.",
            "Quand tu dérives, {nom}, attrape ma patte. C’est fait pour ça.",
        ],
        demande: "Dis, {nom}… si jamais tu vois passer {objet}, pense à moi. La marée n’est pas pressée.",
        merci: "Ah, le beau morceau. Tu as l’œil. Prends ça, la mer me l’a donné, je te le donne.",
        adore: "Ça sent le large. Merci, {nom}. Je le montre aux vagues et je reviens.",
        lettres: [
            "Ici Galet. Mer calme. Rien à signaler, à part que c’était bien de te voir.",
            "J’ai trouvé un caillou qui te ressemble. Il est doux d’un côté et têtu de l’autre.",
            "Il y a des jours à vagues et des jours à plat. Les deux font la mer.",
            "J’ai laissé une ligne à l’eau pour toi. Elle n’attrape rien, mais elle t’attend.",
            "Une loutre ne lâche jamais la patte de ses amis pendant la sieste. Voilà, c’est dit.",
        ],
        cadeaux: [Objet::Coquillage(3), Objet::Meuble(30), Objet::Tenue(4), Objet::Meuble(42), Objet::Meuble(18)],
    },
];

/// La toute première rencontre.
pub const RENCONTRES: [&str; 7] = [
    "Oh, une nouvelle tête ! Moi c’est Biscotte. Tu aimes les tartes ? Dis oui. Tout le monde dit oui.",
    "Hmm ? … Ah. Bonjour. Basile. J’habite la souche. Voilà. C’était bien, cette conversation.",
    "Une silhouette traverse le pont… Ô surprise ! Nénu, poète, pour te servir. Et toi, {nom} ? Quel joli nom, il a déjà un rythme.",
    "Tiens, quelqu’un. Réglisse. Je suis musicien. Je ne joue pas, là, je me tais avec talent.",
    "Hou ! Bonsoir. Enfin, bonjour ? Je suis Hulotte, j’observe les étoiles. Tu en as une dans l’œil, {nom}.",
    "SALUT ! Moi c’est Mandarine ! Tu viens d’arriver ? Tu as vu la cascade ? Et le phare ? ET LA CASCADE ?",
    "Salut. Galet. Je regarde la mer. Elle me regarde aussi. Il y a de la place, si tu veux.",
];

/// Ficelle, la souris mercière.
pub const FICELLE: (&str, Couleur, i32) = ("Ficelle", 0xD6C0F6, 84);
pub const FICELLE_BETE: Bete = bete(Oreilles::Souris, Queue::Fine, 0xCFC8DC, 0xF6F1F6, 0xF9B4C4, 0xF7A9B4, false);
pub const FICELLE_TENUE: Tenue = Tenue { coupe: Coupe::Robe, couleur: 0xB79BE0, seconde: 0xFFF9F0, chapeau: Chapeau::Noeud };

pub const BIENVENUE: [&str; 5] = [
    "Oh ! Te voilà ! Bienvenue à Mousseline, {nom}. Moi, c’est Ficelle.",
    "Ici, il n’y a rien à réussir et rien à rater. On se promène, on ramasse, on papote.",
    "La maison à la lucarne ronde, juste là, est à toi. J’ai mis un lit et une petite lampe.",
    "Si tu trouves des choses en chemin, je les échange contre des boutons. À ma roulotte, près du feu.",
    "Voilà, c’est tout. Prends ton temps, {nom}. L’île ne va nulle part.",
];

pub const FICELLE_ACCUEIL: [&str; 6] = [
    "Bienvenue à la mercerie, {nom} ! Touche avec les yeux, et avec les pattes aussi.",
    "Coucou {nom} ! J’ai tout dépoussiéré. Même la poussière.",
    "Un bouton perdu, c’est un ami qui attend. Entre, entre !",
    "Regarde, regarde ! Tout change demain, mais rien ne presse : ça finit toujours par revenir.",
    "Tu veux vendre, acheter, ou juste sentir le tissu neuf ? Les trois se font.",
    "J’ai bu trois thés, je suis en pleine forme ! Que puis-je pour toi, {nom} ?",
];
pub const FICELLE_VENTE: [&str; 3] = ["Oh, les belles choses ! Voilà tes boutons.", "Parfait, parfait ! Je leur trouverai une étagère.", "Vendu ! Enfin, acheté. Enfin, merci !"];
pub const FICELLE_ACHAT: [&str; 3] = ["Excellent choix ! Il te va comme un gant. Même si ce n’est pas un gant.", "Je l’emballe avec un ruban. Et un deuxième, pour faire joli.", "Prends-en soin, il est un peu timide."];

/// Un message par jour, roulé dans une bouteille.
pub const BOUTEILLES: [&str; 28] = [
    "À qui trouvera ce mot : tu fais de ton mieux, et ton mieux suffit.",
    "Aujourd’hui, tu as le droit de ne rien faire. Signé : la mer.",
    "Bois un verre d’eau. Voilà. Je pense à toi, même de loin.",
    "Quelque part, quelqu’un a souri en repensant à une chose que tu as dite.",
    "Les nuages passent. C’est même leur métier.",
    "Tu n’as pas besoin d’être utile pour mériter ta place ici.",
    "Relâche les épaules. Encore un peu. Là.",
    "Il y a des jours en coton et des jours en papier de verre. Tous finissent par un soir.",
    "Un petit pas, c’est un pas.",
    "J’ai jeté cette bouteille sans savoir où elle irait. Elle a bien choisi.",
    "On peut recommencer sa journée à n’importe quelle heure.",
    "Ce que tu trouves long, tu es en train de le traverser.",
    "Tu as déjà survécu à tous tes jours difficiles. Quel score !",
    "Pense à quelque chose de doux. Garde-le dans ta poche jusqu’à ce soir.",
    "Le repos n’est pas une récompense. C’est un ingrédient.",
    "Même la lune prend des jours pour se remplir.",
    "Dire non, c’est aussi une gentillesse. Envers toi.",
    "Quelqu’un est content que tu existes. Au moins une bouteille.",
    "Regarde par la fenêtre une minute. Le reste attendra.",
    "Les fleurs n’ouvrent pas toutes le même jour. Ça n’en fait pas des retardataires.",
    "Tu peux poser ce que tu portes. Personne ne le prendra.",
    "Ce message ne contient aucun conseil. Juste un petit coucou.",
    "Si personne ne te l’a dit aujourd’hui : bravo.",
    "Il est permis de changer d’avis, de chemin, et de chaussettes.",
    "La mer aussi a des hauts et des bas. On l’aime quand même.",
    "Respire avec les vagues : elles viennent… elles repartent…",
    "Tu es exactement à la bonne page de ton histoire.",
    "J’espère qu’il fait doux chez toi. Sinon, prends un plaid : je t’en envoie un en pensée.",
];

pub const DORMEUR: [&str; 3] = ["Zzz… encore cinq minutes… ou cinq mois…", "Zzz… *sourit en dormant*", "… (Chut. On repassera.)"];

/// Une phrase, choisie selon l'heure, la saison, le temps qu'il fait et l'amitié.
pub fn bonjour(v: usize, q: &Instant, h: &mut Hasard) -> &'static str {
    let c = &VOISINS[v];
    let l = match q.moment() {
        Moment::Matin => &c.matin,
        Moment::Jour if h.chance(0.5) => &c.matin,
        _ => &c.soir,
    };
    // À quinze heures, on ne parle plus de l'aube.
    if q.moment() == Moment::Jour { [c.matin[1], c.soir[1]][h.entier(2)] } else { h.choix(l) }
}

pub fn bavardage(v: usize, q: &Instant, meteo: Meteo, coeurs: usize, dernier: &mut Option<&'static str>, h: &mut Hasard) -> &'static str {
    let c = &VOISINS[v];
    for _ in 0..12 {
        let r = h.reel();
        let phrase = if meteo == Meteo::Pluie && r < 0.25 {
            c.pluie
        } else if r < 0.38 && r >= 0.25 {
            c.saisons[q.saison as usize]
        } else if coeurs >= 2 && r > 0.72 {
            c.amis[h.entier((coeurs - 1).min(3))]
        } else {
            *h.choix(&c.bavardages)
        };
        if *dernier != Some(phrase) {
            *dernier = Some(phrase);
            return phrase;
        }
    }
    c.bavardages[0]
}

/// Le soir du réveillon, tout le monde a la même chose à dire, à sa façon.
pub fn reveillon(v: usize, date: (u32, u32)) -> &'static str {
    if date.0 == 1 {
        return ["Bonne année, {nom} ! J’ai fait une galette. La fève, c’est un bouton.", "Bonne année, {nom}. Je suis resté réveillé. Exprès.", "Bonne année ! Elle est toute neuve, elle craque sous le pied.", "Bonne année. Elle commence bien. Enfin, elle commence avec toi.", "Bonne année {nom} ! J’ai déjà nommé la première étoile.", "BONNE ANNÉE ! On la visite ensemble ?!", "Bonne année, {nom}. Même mer, nouvelles vagues."][v];
    }
    ["C’est le réveillon ! J’ai fait douze gâteaux. Un par mois. Tu commences par lequel ?", "Il paraît que l’année finit ce soir. Elle a bien mérité une sieste.", "Ce soir, le ciel écrit des poèmes en couleurs. Je suis jaloux.", "Les feux d’artifice, c’est bruyant. Mais reste, je les regarde mieux avec toi.", "Ce soir, il y a plus d’étoiles que d’habitude. Et certaines font « pouf » !", "LES FEUX D’ARTIFICE ! Tu as vu le rose ?! ET LE VERT ?!", "La mer a mis ses paillettes. C’est qu’elle sait quel jour on est."][v]
}

pub fn remplir(phrase: &str, nom: &str, objet: Option<Objet>) -> String {
    let p = phrase.replace("{nom}", nom);
    match objet {
        Some(o) => p.replace("{objet}", &o.article()),
        None => p,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::couleurs::Saison;

    fn toutes() -> Vec<&'static str> {
        let mut t: Vec<&str> = Vec::new();
        for v in &VOISINS {
            t.extend([v.pluie, v.demande, v.merci, v.adore, v.mot, v.gouts]);
            t.extend(v.matin.iter().chain(&v.soir).chain(&v.bavardages).chain(&v.saisons).chain(&v.amis).chain(&v.lettres));
        }
        t.extend(RENCONTRES);
        t.extend(BIENVENUE.iter().chain(&FICELLE_ACCUEIL).chain(&FICELLE_VENTE).chain(&FICELLE_ACHAT).chain(&BOUTEILLES).chain(&DORMEUR));
        t.extend((0..7).flat_map(|v| [reveillon(v, (31, 12)), reveillon(v, (1, 1))]));
        t
    }

    #[test]
    fn paroles_lisibles() {
        // Lettres présentes dans la police du jeu.
        const POLICE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyzœŒ0123456789.,;:!?’\"-–—·…«»‹›()+×/%&→♥éèêëàâîïôùûüÉÈÊÀÂÎÔÛçÇ \u{a0}\u{202f}{}*";
        for p in toutes() {
            assert!(p.chars().count() <= 150, "trop long : {p}");
            for c in p.chars() {
                assert!(POLICE.contains(c), "« {c} » manque à la police : {p}");
            }
            assert!(!p.contains('\''), "apostrophe droite : {p}");
        }
        for v in &VOISINS {
            assert_eq!(v.demande.matches("{objet}").count(), 1, "{}", v.nom);
        }
    }

    #[test]
    fn ne_se_repete_pas() {
        let q = Instant { jour: 1, heure: 15.0, saison: Saison::Ete, date: (1, 7) };
        let (mut h, mut dernier) = (Hasard::new(4), None);
        for _ in 0..300 {
            let avant = dernier;
            assert_ne!(Some(bavardage(2, &q, Meteo::Soleil, 4, &mut dernier, &mut h)), avant);
        }
        assert_eq!(remplir("{nom}, {objet} ?", "Lou", Some(Objet::Fruit(0))), "Lou, une pomme ?");
    }
}
