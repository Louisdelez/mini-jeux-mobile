# Mini jeux mobile

Workspace Rust de mini-jeux en **WebAssembly**, publiés comme **PWA** : installables
sur iPhone, Android et PC depuis le navigateur, et jouables hors ligne.

## Contenu

| Chemin | Rôle |
|---|---|
| `Cargo.toml` | Workspace Cargo (tous les jeux de `jeux/*`) |
| `Mini jeux mobile.code-workspace` | Workspace VS Code (ouvrir ce fichier) |
| `jeux/tri-potions/` | **Tri de Potions** : trier les liquides colorés, une couleur par flacon |
| `jeux/fourmis-gourmandes/` | **Fourmis Gourmandes** : des fourmis grignotent une image pixel par pixel |
| `jeux/billard/` | **Billard** : le jeu de la 8, contre l'ordinateur, à deux ou à l'entraînement |
| `jeux/capybains/` | **Capybains** : un tycoon tout doux en pixel art, des bains pastel dans les nuages |
| `jeux/mousseline/` | **Mousseline** : une petite île à habiter, en pixel art : pêche, cueillette, voisins, maison à décorer |
| `jeux/pompon/` | **Pompon** : une petite boule de poils à faire éclore, à câliner et à voir grandir, en pixel art |
| `build.sh` | Compile un jeu en WASM et prépare sa PWA |
| `serve.sh` | Sert un jeu en local (PC + téléphone du même Wi-Fi) |
| `outils/icones.py` | Génère les icônes PNG de Tri de Potions (sans dépendance) |
| `outils/icones_fourmis.py` | Génère les icônes PNG de Fourmis Gourmandes |
| `outils/icones_billard.py` | Génère les icônes PNG de Billard |
| `outils/icones_capybains.py` | Génère les icônes PNG de Capybains |
| `outils/police_capybains.py` | Génère la police en pixels de Capybains (normale et grasse) |
| `outils/icones_mousseline.py` | Génère les icônes PNG de Mousseline (dessinées par le jeu) |
| `outils/icones_pompon.py` | Génère les icônes PNG de Pompon (dessinées par le jeu) |

## Prérequis

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130
```

La version de la CLI `wasm-bindgen` doit être identique à celle épinglée dans `Cargo.toml`.

## Compiler et jouer

```bash
./build.sh tri-potions
./serve.sh tri-potions
```

Puis ouvrir <http://localhost:8137>.

Tests du moteur (règles, solveur, génération des 40 premiers niveaux) :

```bash
cargo test -p tri-potions --release
```

Astuce pour régler les animations : ajouter `?ralenti=6` à l'adresse (ex. <http://localhost:8137/?ralenti=6>)
passe le jeu au ralenti.

## Installer sur téléphone

La PWA (installation + hors ligne) exige **HTTPS**, sauf sur `localhost`. Sur le Wi-Fi local
(`http://IP:8137`), le jeu tourne, mais il ne s'installe pas. Pour l'installer, il faut publier
le dossier `jeux/tri-potions/web/` sur un hébergement HTTPS (n'importe quel serveur de fichiers
statiques) :

- **iPhone (Safari)** : Partager → « Sur l'écran d'accueil ».
- **Android (Chrome)** : menu ⋮ → « Installer l'application ».
- **PC (Chrome / Edge)** : icône d'installation dans la barre d'adresse.

## Tri de Potions — règles

- Touche un flacon pour le soulever, puis touche un autre flacon pour verser.
- On ne peut verser que sur la même couleur ou dans un flacon vide, et tant qu'il reste de la place.
- Un flacon plein d'une seule couleur est bouché. Quand tous les flacons sont bouchés ou vides, le niveau est gagné.
- **Annuler** (Z), **Recommencer** (R), **Indice** (H, 3 par niveau), **+ Flacon** (un flacon vide en plus, une fois par niveau).
- **Score** (cumulé, sauvegardé) : +100 par flacon bouché, multiplié par le combo quand plusieurs coups
  d'affilée bouchent chacun un flacon. En fin de niveau, bonus « Niveau réussi » (50/couleur),
  « Efficacité » (jusqu'à 40/couleur si tu fais au plus le nombre de coups de l'objectif),
  « Sans indice » et « Sans flacon bonus » (25/couleur chacun).
- **Étoiles** : 3 au départ, −1 au-delà de l'objectif de coups, −1 au-delà de 1,5 × l'objectif,
  −1 si indice utilisé, −1 si flacon bonus utilisé (minimum 1).
- Les niveaux sont générés à l'infini (de 3 à 12 couleurs). Chaque niveau est vérifié soluble par le solveur.
  Le même numéro de niveau donne toujours la même grille. La progression est sauvegardée dans le navigateur.

## Fourmis Gourmandes — règles

```bash
./build.sh fourmis-gourmandes
./serve.sh fourmis-gourmandes 8138
```

- En haut, une image en pixels ; en dessous, la fourmilière, 5 cases et 4 colonnes de tuiles numérotées.
- Touche la tuile du haut d'une colonne (ou touches 1 à 4) : elle va dans une case libre et les fourmis
  partent croquer, un par un, autant de pixels de sa couleur que son nombre. La tuile disparaît une fois vide.
- Les fourmis arrivent **par le bas** : un pixel n'est croquable que s'il est sur la rangée du bas ou
  touche un pixel déjà mangé. Une tuile dont la couleur est hors d'atteinte attend dans sa case.
- Si les 5 cases sont pleines de couleurs hors d'atteinte, c'est bloqué. L'image entièrement mangée gagne le niveau.
- **Bonus** (sauvegardés, 1 gagné par niveau) : **+ Case** (une case en plus, 7 max), **Pince** (prendre
  n'importe quelle tuile d'une colonne), **Renvoi** (renvoyer une tuile d'une case vers les colonnes).
  **×2** accélère les fourmis. Pause : P ou Échap, recommencer : R.
- **Score** (cumulé, sauvegardé) : +10 par pixel croqué, +50 par tuile vidée, multiplié par le combo
  (jusqu'à ×5) quand les tuiles se vident à moins de 1,5 s d'intervalle. En fin de niveau, bonus
  « Image dévorée » (2 par pixel), « Sans blocage » et « Sans bonus » (300 chacun).
- **Étoiles** : 3 au départ, −1 si la partie a été bloquée, −1 si un bonus a été utilisé.
- 30 images dessinées par le code (`src/niveaux.rs`), qui reviennent ensuite plus grandes et en miroir.
  Chaque fourmi prend la couleur de la tuile qui l’a envoyée.
  Chaque niveau est construit en mangeant l'image tuile par tuile : il est toujours soluble.
- Tests : `cargo test -p fourmis-gourmandes --release`. Difficulté (part de parties gagnées en jouant
  au hasard) : `cargo run -p fourmis-gourmandes --release --example difficulte`.

## Billard — règles

```bash
./build.sh billard
./serve.sh billard 8139
```

- Contre l'ordinateur (facile, moyen, difficile) ou à deux sur le même téléphone.
- **Viser** : glisser sur la table, ou toucher l'endroit visé. **Tirer** : tirer la queue de droite vers le
  bas puis relâcher (tout en haut, le coup est annulé). **Effet** : la petite blanche en bas à droite.
  Au clavier : ← → pour viser (Maj pour aller vite), ↓ ↑ pour la force, Entrée pour tirer, E pour l'effet, P pour la pause.
- La première bille rentrée après la casse décide qui a les pleines (1 à 7) et qui a les rayées (9 à 15).
  Rentrer une de ses billes fait rejouer.
- **Faute** si la blanche tombe, ne touche rien, ou touche d'abord une mauvaise bille : l'adversaire place
  la blanche où il veut. Il n'y a pas de faute quand aucune bille ne touche une bande.
- **La 8** se rentre en dernier, dans n'importe quelle poche. Trop tôt ou sur une faute, la partie est perdue.
  À la casse, elle est simplement remise sur la mouche.
- La partie en cours est sauvegardée à chaque tour (« Reprendre la partie »), ainsi que les victoires par niveau.
- **Entraînement** (seul) : 14 exercices et une table libre, décrits dans `src/entrainement.rs`. Un coup unique
  (coupe, arrêt, coulé, rétro, combinaison, bandes…) rapporte ★ à la première réussite, ★★ à 3 de suite et
  ★★★ à 5 de suite ; le côté et la place de la blanche changent à chaque réussite. Une table à vider
  (la ligne, le cercle, le L) rapporte ★★★ sans rater, ★★ avec un raté, ★ sinon.
  Les étoiles sont sauvegardées, et s'entraîner n'efface pas la partie en cours.
- `src/physique.rs` simule glissement, roulement, effets et bandes. L'ordinateur (`src/ia.rs`) simule ses coups
  avec cette même physique, puis vise avec un tremblement qui dépend du niveau.
- Tests : `cargo test -p billard --release` (ils vérifient aussi que chaque coup d'entraînement est faisable). Force des niveaux (l'ordinateur contre lui-même) :
  `cargo run -p billard --release --example duel`.

## Capybains — règles

```bash
./build.sh capybains
./serve.sh capybains 8140
```

- Des îles pastel flottent dans le ciel. On y ouvre des bains et des coins repos, et des petites bêtes
  arrivent sur leur nuage pour s'y détendre. **Rien ne presse** : pas de chrono, pas de client fâché, rien à perdre.
- Chaque visite laisse des **yuzus**. Les toucher les ramasse ; oubliés, ils rejoignent le compteur tout seuls.
- Une **étiquette avec un prix** se touche pour construire un lieu ou découvrir l'île suivante (elle devient rose
  quand il y a de quoi). Une **petite fleur** au-dessus d'un lieu : il peut être embelli. Toucher un lieu ouvre sa
  fiche (5 fleurs, le gain par visite, les places).
- 5 îles, 2 lieux par île, 5 niveaux par lieu. Il faut environ 80 minutes pour tout fleurir, en plusieurs fois.
- **Toucher une bête** la caresse. Il y a 10 espèces à rencontrer, rangées dans l'album des copains.
- De temps en temps, un nuage passe avec un cadeau. Le jour et la nuit se suivent en 8 minutes.
- Pendant une absence, les yuzus continuent d'arriver, de moins en moins vite : une nuit vaut une demi-heure de jeu.
- Sur ordinateur : molette ou ↑ ↓ pour changer d'île, Échap pour fermer, M pour la musique.
- **Dessin** : les objets sont modelés en 3D par le code (`src/sdf.rs`, `src/modeles.rs`, `src/betes.rs`,
  `src/decor.rs`), puis dessinés sur une toute petite image, sans lissage, avec des couleurs en aplats, des contours
  d'un pixel et des trames (`src/nuanceurs/`). Les visages, les cœurs et les icônes sont dessinés pixel par pixel
  (`src/pixels.rs`). `--p` (la taille d'un pixel d'art) est commun au monde et à l'interface.
- **Musique** : écrite mesure par mesure pendant qu'on joue (`src/musique.rs`), sans aucun fichier son.
- Tests : `cargo test -p capybains --release`. Rythme de la partie (quand peut-on s'offrir chaque étape ?) :
  `cargo run -p capybains --release --example rythme`.

## Mousseline — règles

```bash
./build.sh mousseline
./serve.sh mousseline 8141
```

- On s'installe sur une petite île avec sept voisins (et Ficelle, la marchande). **Rien à perdre, rien ne presse** :
  pas de dette, pas d'énergie, pas de reproche quand on revient après longtemps.
- **Toucher l'île** pour y marcher, ou glisser le doigt. Toucher un arbre le secoue, toucher l'eau lance la ligne
  (toucher encore quand le flotteur plonge), toucher une bestiole la prend au filet. Les outils ne s'usent pas.
- L'île suit **l'heure et la saison du téléphone** : veillée au coin du feu le soir, voisins endormis la nuit,
  neige l'hiver, feux d'artifice au réveillon. Les réglages permettent de choisir une autre saison ou un autre ciel.
- **Voisins** : papoter, offrir une trouvaille par jour (chacun a ses goûts), rendre un petit service. Un cœur gagné
  apporte une lettre et un cadeau dans la boîte rose.
- **Boutons** : la monnaie. Ficelle achète les trouvailles et renouvelle son étal chaque matin ; elle agrandit aussi
  la maison et repeint le toit.
- **Décorer** (le petit pot) : chez soi ou dehors, faire glisser les meubles, les retourner, les ranger.
- **Carnet** : poissons, bestioles, coquillages, fruits et fleurs à trouver selon la saison, l'heure et le temps.
  La mer apporte des coquillages à chaque marée, et une bouteille avec un message chaque jour. Le phare annonce le temps.
- Au clavier : flèches (ou ZQSD), Espace pour agir, I pour le sac, C pour le carnet, Échap pour fermer.
- La partie est sauvegardée dans le navigateur, toute seule (dormir dans son lit le fait aussi).
- **Dessin** : tout est dessiné par le code, au pixel près, dans une petite image agrandie sans lissage
  (`src/rendu.rs`, `src/scene.rs`). La simulation (`src/monde.rs`, `src/voisins.rs`) ne dépend pas du navigateur.
- **Musique** : quatre airs, du matin à la nuit, écrits mesure par mesure (`src/musique.rs`), sans aucun fichier son.
- Tests : `cargo test -p mousseline --lib`. Planches de dessins, sans navigateur :
  `cargo run -p mousseline --example apercu -- scenes /tmp/scenes.png` (ou `persos`, `meubles`, `maisons`, `ile`…).

## Pompon — règles

```bash
./build.sh pompon
./serve.sh pompon 8142
```

- On reçoit un œuf : **le caresser** le réchauffe, puis il éclot. On donne un nom au petit pompon et on s'occupe de lui.
- **Rien à perdre, jamais** : il ne tombe pas malade, ne se fâche pas et ne part pas. Même après une longue absence,
  il a seulement un peu faim et très envie d'un câlin. Une petite bulle montre ce qui lui ferait plaisir.
- **Cinq pièces**, en touchant les boutons du bas ou en glissant sur le décor :
  - **Cuisine** : toucher un goûter, ou le porter jusqu'à lui. Les fraises ne manquent jamais, le frigo vend le reste.
  - **Bain** : frotter avec l'éponge, rincer avec la douche.
  - **Salon** : le caresser, lancer le ballon, ouvrir le coffre à jouets, choisir un disque.
  - **Chambre** : éteindre la lampe pour le coucher, lire une histoire (étagère), l'habiller (armoire), et respirer
    avec lui en touchant la veilleuse.
  - **Jardin** : planter, arroser, récolter, relever une carte par jour dans la boîte rose.
- **Trois petits jeux** sans défaite : pluie d'étoiles, petite chanson, cache-cache. Ils rapportent des étoiles, qui
  servent aux goûters, aux chapeaux et à la décoration des pièces.
- **Il grandit** : bébé, petit, puis grand. Sa forme finale dépend de ce qu'on aime faire ensemble ; huit pompons sont
  à rencontrer dans l'album. Une fois grand, il finit par trouver un nouvel œuf dans le nid du jardin. Si on le ramène,
  l'ancien s'installe au jardin, et on peut l'inviter à rentrer quand on veut.
- La lumière, le ciel et le jardin suivent **l'heure et la saison du téléphone** (feux d'artifice au réveillon).
- Au clavier : flèches gauche et droite pour changer de pièce, Échap pour fermer.
- La partie est sauvegardée toute seule, dans le navigateur.
- **Dessin** : tout est dessiné par le code, au pixel près (`src/pompon.rs`, `src/meubles.rs`, `src/scene.rs`).
  La simulation (`src/partie.rs`, `src/monde.rs`, `src/minijeux.rs`) ne dépend pas du navigateur.
- **Musique** : composée mesure par mesure (`src/musique.rs`), sans aucun fichier son.
- Tests : `cargo test -p pompon --lib`. Planches de dessins, sans navigateur :
  `cargo run -p pompon --example apercu -- scenes /tmp/scenes.png` (ou `pompons`, `chapeaux`, `objets`, `fonds`…).

## En ligne : le Hub mobile d'Epicube

Les jeux sont publiés dans la boutique **Epicube Hub mobile**, qui les héberge :

- Tri de Potions : <https://mobile.epicube.ch/jeux/tri-potions/>
- Fourmis Gourmandes : <https://mobile.epicube.ch/jeux/fourmis-gourmandes/>
- Billard : <https://mobile.epicube.ch/jeux/billard/>
- Capybains : <https://mobile.epicube.ch/jeux/capybains/>
- Mousseline : <https://mobile.epicube.ch/jeux/mousseline/>
- Pompon : <https://mobile.epicube.ch/jeux/pompon/>

Le frontal d'epicube.ch sert le dossier `web/` de chaque jeu (fichiers statiques) sous
`/jeux/<nom>/`. Plusieurs applications partagent donc la même adresse : chaque jeu garde ses
sauvegardes sous des clés à son nom (`<nom>/…`) et son service worker n'efface que ses propres
caches (`<nom>-…`). La page n'a aucun script en ligne (`demarrage.js`) : elle est servie avec une
politique de sécurité stricte (`script-src 'self' 'wasm-unsafe-eval'`).

Mettre à jour un jeu en ligne : `./build.sh <nom>`, puis déposer le contenu de `jeux/<nom>/web/`
dans `/var/www/epicube-jeux/<nom>/` sur le frontal. Sa fiche dans la boutique se règle dans le
panneau d'administration d'Epicube (Jeux → le jeu → Modifier).

## Ajouter un nouveau mini-jeu

1. Créer `jeux/<nom>/` avec un `Cargo.toml` (`crate-type = ["cdylib", "rlib"]`) et un dossier `web/`.
2. `./build.sh <nom>` puis `./serve.sh <nom>`.
3. Pas de script en ligne dans la page ; le service worker n'efface que les caches `<nom>-…`.

## Licence

[MIT](LICENSE)
