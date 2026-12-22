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
| `build.sh` | Compile un jeu en WASM et prépare sa PWA |
| `serve.sh` | Sert un jeu en local (PC + téléphone du même Wi-Fi) |
| `outils/icones.py` | Génère les icônes PNG de Tri de Potions (sans dépendance) |
| `outils/icones_fourmis.py` | Génère les icônes PNG de Fourmis Gourmandes |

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

## En ligne : le Hub mobile d'Epicube

Les jeux sont publiés dans la boutique **Epicube Hub mobile**, qui les héberge :

- Tri de Potions : <https://mobile.epicube.ch/jeux/tri-potions/>
- Fourmis Gourmandes : <https://mobile.epicube.ch/jeux/fourmis-gourmandes/>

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
