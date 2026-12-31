#!/usr/bin/env python3
"""Génère la police en pixels de « Capybains » (aucune dépendance externe).

Usage : python3 outils/police_capybains.py <dossier_sortie>

Chaque lettre est dessinée ci-dessous, une case par pixel. Le script en trace les contours et écrit
deux fichiers WOFF : normal, et gras (le même dessin épaissi d'un pixel vers la droite).
"""
import struct
import sys
import zlib
from pathlib import Path

# Un pixel de la police = 100 unités ; dix pixels font un cadratin (1 em).
PIXEL = 100
EM = 1000
HAUT, BAS = 10, 3  # pixels au-dessus et au-dessous de la ligne

# Dernière ligne de chaque dessin : la ligne d'écriture. Après « / » : les jambages, au-dessous.
LETTRES = {
    "A": ".###. #...# #...# ##### #...# #...# #...#",
    "B": "####. #...# #...# ####. #...# #...# ####.",
    "C": ".###. #...# #.... #.... #.... #...# .###.",
    "D": "####. #...# #...# #...# #...# #...# ####.",
    "E": "##### #.... #.... ####. #.... #.... #####",
    "F": "##### #.... #.... ####. #.... #.... #....",
    "G": ".###. #...# #.... #.### #...# #...# .###.",
    "H": "#...# #...# #...# ##### #...# #...# #...#",
    "I": "### .#. .#. .#. .#. .#. ###",
    "J": "..### ...#. ...#. ...#. ...#. #..#. .##..",
    "K": "#...# #..#. #.#.. ##... #.#.. #..#. #...#",
    "L": "#.... #.... #.... #.... #.... #.... #####",
    "M": "#.....# ##...## #.#.#.# #..#..# #.....# #.....# #.....#",
    "N": "#...# ##..# #.#.# #..## #...# #...# #...#",
    "O": ".###. #...# #...# #...# #...# #...# .###.",
    "P": "####. #...# #...# ####. #.... #.... #....",
    "Q": ".###. #...# #...# #...# #.#.# #..#. .##.#",
    "R": "####. #...# #...# ####. #.#.. #..#. #...#",
    "S": ".#### #.... #.... .###. ....# ....# ####.",
    "T": "##### ..#.. ..#.. ..#.. ..#.. ..#.. ..#..",
    "U": "#...# #...# #...# #...# #...# #...# .###.",
    "V": "#...# #...# #...# #...# #...# .#.#. ..#..",
    "W": "#.....# #.....# #..#..# #..#..# #..#..# #..#..# .##.##.",
    "X": "#...# #...# .#.#. ..#.. .#.#. #...# #...#",
    "Y": "#...# #...# .#.#. ..#.. ..#.. ..#.. ..#..",
    "Z": "##### ....# ...#. ..#.. .#... #.... #####",
    "a": ".###. ....# .#### #...# .####",
    "b": "#.... #.... ####. #...# #...# #...# ####.",
    "c": ".###. #...# #.... #...# .###.",
    "d": "....# ....# .#### #...# #...# #...# .####",
    "e": ".###. #...# ##### #.... .####",
    "f": "..## .#.. #### .#.. .#.. .#.. .#..",
    "g": ".#### #...# #...# #...# .#### / ....# .###.",
    "h": "#.... #.... ####. #...# #...# #...# #...#",
    "i": "# . # # # # #",
    "ı": "# # # # #",
    "j": "..# ... ..# ..# ..# ..# ..# / #.# .#.",
    "k": "#... #... #..# #.#. ##.. #.#. #..#",
    "l": "#. #. #. #. #. #. .#",
    "m": "###.##. #..#..# #..#..# #..#..# #..#..#",
    "n": "####. #...# #...# #...# #...#",
    "o": ".###. #...# #...# #...# .###.",
    "p": "####. #...# #...# #...# ####. / #.... #....",
    "q": ".#### #...# #...# #...# .#### / ....# ....#",
    "r": "#.## ##.. #... #... #...",
    "s": ".#### #.... .###. ....# ####.",
    "t": ".#.. .#.. #### .#.. .#.. .#.. ..##",
    "u": "#...# #...# #...# #...# .####",
    "v": "#...# #...# #...# .#.#. ..#..",
    "w": "#..#..# #..#..# #..#..# #..#..# .##.##.",
    "x": "#...# .#.#. ..#.. .#.#. #...#",
    "y": "#...# #...# #...# #...# .#### / ....# .###.",
    "z": "##### ...#. ..#.. .#... #####",
    "œ": ".##.##. #..#..# #..#### #..#... .##.###",
    "Œ": ".###### #..#... #..#... #..###. #..#... #..#... .######",
    "0": ".###. #...# #...# #...# #...# #...# .###.",
    "1": "..#.. .##.. ..#.. ..#.. ..#.. ..#.. .###.",
    "2": ".###. #...# ....# ...#. ..#.. .#... #####",
    "3": ".###. #...# ....# ..##. ....# #...# .###.",
    "4": "...#. ..##. .#.#. #..#. ##### ...#. ...#.",
    "5": "##### #.... ####. ....# ....# #...# .###.",
    "6": ".###. #.... #.... ####. #...# #...# .###.",
    "7": "##### ....# ...#. ..#.. ..#.. .#... .#...",
    "8": ".###. #...# #...# .###. #...# #...# .###.",
    "9": ".###. #...# #...# .#### ....# ....# .###.",
    ".": "#",
    ",": "# / #",
    ";": "# . . # / #",
    ":": "# . . #",
    "!": "# # # # # . #",
    "?": ".###. #...# ....# ...#. ..#.. ..... ..#..",
    "’": "# # . . . .",
    "'": "# # . . . .",
    "-": "### ... ...",
    "–": "##### ..... .....",
    "—": "####### ....... .......",
    "·": "# . .",
    "…": "#.#.#",
    "«": "..#..# .#..#. #..#.. .#..#. ..#..#",
    "»": "#..#.. .#..#. ..#..# .#..#. #..#..",
    "‹": "..# .#. #.. .#. ..#",
    "›": "#.. .#. ..# .#. #..",
    "(": ".# #. #. #. #. #. .#",
    ")": "#. .# .# .# .# .# #.",
    "+": "..#.. ..#.. ##### ..#.. ..#..",
    "×": "#...# .#.#. ..#.. .#.#. #...#",
    "/": "...# ...# ..#. ..#. .#.. .#.. #...",
    "%": "#...# #..#. ...#. ..#.. .#... .#..# #...#",
    "&": ".##.. #..#. #..#. .##.. #..## #..#. .##.#",
    "→": "...#.. ....#. ###### ....#. ...#..",
    "♥": ".##.##. ####### ####### .#####. ..###.. ...#...",
}

# Accents, posés un pixel au-dessus de la lettre (ou sous elle pour la cédille).
AIGU, GRAVE, CIRCONFLEXE, TREMA = ("..# .#.", "#.. .#.", ".#. #.#", "#.# ...")
ACCENTS = {
    "é": ("e", AIGU), "è": ("e", GRAVE), "ê": ("e", CIRCONFLEXE), "ë": ("e", TREMA),
    "à": ("a", GRAVE), "â": ("a", CIRCONFLEXE), "î": ("ı", CIRCONFLEXE), "ï": ("ı", TREMA),
    "ô": ("o", CIRCONFLEXE), "ù": ("u", GRAVE), "û": ("u", CIRCONFLEXE), "ü": ("u", TREMA),
    "É": ("E", AIGU), "È": ("E", GRAVE), "Ê": ("E", CIRCONFLEXE), "À": ("A", GRAVE),
    "Â": ("A", CIRCONFLEXE), "Î": ("I", CIRCONFLEXE), "Ô": ("O", CIRCONFLEXE), "Û": ("U", CIRCONFLEXE),
}
CEDILLES = {"ç": "c", "Ç": "C"}
ESPACES = {" ": 3, "\u00a0": 3, "\u202f": 2, "\u2009": 2}


def pixels(dessin):
    """Cases pleines (x, y) d'un dessin, y vers le haut, 0 juste au-dessus de la ligne."""
    haut, _, bas = dessin.partition(" / ")
    lignes = haut.split()
    cases = {(x, len(lignes) - 1 - i) for i, l in enumerate(lignes) for x, c in enumerate(l) if c == "#"}
    cases |= {(x, -1 - i) for i, l in enumerate(bas.split()) for x, c in enumerate(l) if c == "#"}
    assert len({len(l) for l in lignes + bas.split()}) == 1, dessin
    return cases, len(lignes[0])


def composer():
    """Toutes les lettres : cases pleines et largeur, accents compris."""
    tout = {c: pixels(d) for c, d in LETTRES.items()}
    for c, (base, accent) in ACCENTS.items():
        cases, large = tout[base]
        dessus, l = pixels(accent)
        haut = max(y for _, y in cases) + 2
        # Un accent plus large que sa lettre (î) : c'est la lettre qu'on recentre.
        total = max(large, l)
        d, e = (total - l) // 2, (total - large) // 2
        tout[c] = ({(x + e, y) for x, y in cases} | {(x + d, y + haut) for x, y in dessus}, total)
    for c, base in CEDILLES.items():
        cases, large = tout[base]
        tout[c] = (cases | {(2, -1), (1, -2), (2, -2)}, large)
    for c, large in ESPACES.items():
        tout[c] = (set(), large - 1)
    del tout["ı"]
    return tout


def contours(cases):
    """Tour des cases pleines : boucles de sommets, l'intérieur toujours à droite."""
    aretes = {}
    for x, y in cases:
        for (ax, ay), (bx, by), voisin in (
            ((x, y), (x, y + 1), (x - 1, y)),
            ((x, y + 1), (x + 1, y + 1), (x, y + 1)),
            ((x + 1, y + 1), (x + 1, y), (x + 1, y)),
            ((x + 1, y), (x, y), (x, y - 1)),
        ):
            if voisin not in cases:
                aretes.setdefault((ax, ay), []).append((bx, by))
    boucles = []
    while aretes:
        depart = min(aretes)
        point, sens, boucle = depart, None, []
        while True:
            suites = aretes[point]
            # Là où deux cases se touchent par un coin, on tourne à droite : elles restent séparées.
            suite = suites[0]
            if sens and len(suites) > 1:
                droite = (point[0] + sens[1], point[1] - sens[0])
                suite = droite if droite in suites else suite
            suites.remove(suite)
            if not suites:
                del aretes[point]
            nouveau = (suite[0] - point[0], suite[1] - point[1])
            if nouveau != sens:
                boucle.append(point)
            point, sens = suite, nouveau
            if point == depart:
                break
        boucles.append(boucle)
    return boucles


def glyphe(cases):
    if not cases:
        return b"", (0, 0, 0, 0)
    boucles = [[(x * PIXEL, y * PIXEL) for x, y in b] for b in contours(cases)]
    points = [p for b in boucles for p in b]
    xs, ys = [p[0] for p in points], [p[1] for p in points]
    boite = (min(xs), min(ys), max(xs), max(ys))
    donnees = struct.pack(">hhhhh", len(boucles), *boite)
    fin = -1
    for b in boucles:
        fin += len(b)
        donnees += struct.pack(">H", fin)
    donnees += struct.pack(">H", 0) + b"\x01" * len(points)  # sans instructions ; points tous sur la courbe
    for axe in (0, 1):
        avant = 0
        for p in points:
            donnees += struct.pack(">h", p[axe] - avant)
            avant = p[axe]
    return donnees + b"\x00" * (-len(donnees) % 4), boite


def police(lettres, gras):
    nom = "Capybains"
    ordre = sorted(lettres, key=ord)
    # Caractère manquant : un petit cadre.
    cadre = {(x, y) for x in range(5) for y in range(7) if x in (0, 4) or y in (0, 6)}
    glyphes = [(cadre, 5)] + [lettres[c] for c in ordre]
    glyf, loca, hmtx, boites, nb_points, nb_boucles = b"", [0], b"", [], 0, 0
    for cases, large in glyphes:
        d, boite = glyphe(cases)
        glyf += d
        loca.append(len(glyf))
        hmtx += struct.pack(">Hh", (large + 1 + (1 if gras and cases else 0)) * PIXEL, boite[0])
        if d:
            boites.append(boite)
            b = contours(cases)
            nb_boucles = max(nb_boucles, len(b))
            nb_points = max(nb_points, sum(map(len, b)))
    boite = [f(b[i] for b in boites) for i, f in ((0, min), (1, min), (2, max), (3, max))]
    avance = max(struct.unpack(">H", hmtx[i:i + 2])[0] for i in range(0, len(hmtx), 4))
    ascendant, descendant = HAUT * PIXEL, -BAS * PIXEL

    # cmap, format 4 : une plage par caractère, plus la plage finale obligatoire.
    codes = [ord(c) for c in ordre] + [0xFFFF]
    decalages = [(i + 1 - c) & 0xFFFF for i, c in enumerate(codes[:-1])] + [1]
    n = len(codes)
    puissance = 1 << (n.bit_length() - 1)
    sous_table = struct.pack(">HHHHHHH", 4, 16 + 8 * n, 0, 2 * n, 2 * puissance, puissance.bit_length() - 1, 2 * (n - puissance))
    for liste in (codes, [0], codes, decalages, [0] * n):
        sous_table += struct.pack(f">{len(liste)}H", *liste)
    cmap = struct.pack(">HHHHI", 0, 1, 3, 1, 12) + sous_table

    style = "Bold" if gras else "Regular"
    textes = {1: nom, 2: style, 3: f"{nom} {style}", 4: f"{nom} {style}", 5: "Version 1.0", 6: f"{nom}-{style}"}
    enregistrements, chaines = b"", b""
    for i, t in textes.items():
        t = t.encode("utf-16-be")
        enregistrements += struct.pack(">HHHHHH", 3, 1, 0x409, i, len(t), len(chaines))
        chaines += t
    name = struct.pack(">HHH", 0, len(textes), 6 + len(enregistrements)) + enregistrements + chaines

    head = struct.pack(
        ">IIIIHHQQhhhhHHhhh", 0x10000, 0x10000, 0, 0x5F0F3CF5, 0b1011, EM, 0, 0, *boite, int(gras), 8, 2, 1, 0
    )
    hhea = struct.pack(">IhhhHhhhhhhhhhhhH", 0x10000, ascendant, descendant, 0, avance, 0, 0, boite[2], 1, 0, 0, 0, 0, 0, 0, 0, len(glyphes))
    maxp = struct.pack(">IHHHHHHHHHHHHHH", 0x10000, len(glyphes), nb_points, nb_boucles, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0)
    os2 = struct.pack(
        ">HhHHHhhhhhhhhhhh10sIIII4sHHHhhhHHIIhhHHH",
        4, 600, 700 if gras else 400, 5, 0, 500, 500, 0, 0, 500, 500, 0, 300, 100, 250, 0, bytes(10), 3, 0, 0, 0,
        b"CAPY", 0x20 if gras else 0x40, codes[0], codes[-2], ascendant, descendant, 0, ascendant, -descendant, 1, 0,
        5 * PIXEL, 7 * PIXEL, 0, 32, 1,
    )
    post = struct.pack(">IIhhIIIII", 0x30000, 0, -150, 100, 0, 0, 0, 0, 0)
    tables = {
        b"OS/2": os2, b"cmap": cmap, b"glyf": glyf, b"head": head, b"hhea": hhea, b"hmtx": hmtx,
        b"loca": struct.pack(f">{len(loca)}I", *loca), b"maxp": maxp, b"name": name, b"post": post,
    }
    return woff(tables)


def somme(d):
    d += b"\x00" * (-len(d) % 4)
    return sum(struct.unpack(f">{len(d) // 4}I", d)) & 0xFFFFFFFF


def woff(tables):
    """Emballe les tables, chacune compressée."""
    n = len(tables)
    puissance = 1 << (n.bit_length() - 1)
    annuaire = struct.pack(">IHHHH", 0x10000, n, puissance * 16, puissance.bit_length() - 1, (n - puissance) * 16)
    place = 12 + 16 * n
    corps = b""
    for t, d in tables.items():
        annuaire += struct.pack(">4sIII", t, somme(d), place + len(corps), len(d))
        corps += d + b"\x00" * (-len(d) % 4)
    # Somme de contrôle du fichier entier, rangée dans « head ».
    total = (0xB1B0AFBA - somme(annuaire + corps)) & 0xFFFFFFFF
    tables[b"head"] = tables[b"head"][:8] + struct.pack(">I", total) + tables[b"head"][12:]

    place = 44 + 20 * n
    index, corps, taille_ttf = b"", b"", 12 + 16 * n
    for t, d in tables.items():
        c = zlib.compress(d, 9)
        c = c if len(c) < len(d) else d
        brut = tables[t] if t != b"head" else d[:8] + bytes(4) + d[12:]
        index += struct.pack(">4sIIII", t, place + len(corps), len(c), len(d), somme(brut))
        corps += c + b"\x00" * (-len(c) % 4)
        taille_ttf += len(d) + (-len(d) % 4)
    entete = struct.pack(">4sIIHHIHHIIIII", b"wOFF", 0x10000, place + len(corps), n, 0, taille_ttf, 1, 0, 0, 0, 0, 0, 0)
    return entete + index + corps


if __name__ == "__main__":
    dossier = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
    dossier.mkdir(parents=True, exist_ok=True)
    lettres = composer()
    gras = {c: (p | {(x + 1, y) for x, y in p}, l) for c, (p, l) in lettres.items()}
    for nom, jeu in (("police.woff", lettres), ("police-gras.woff", gras)):
        donnees = police(jeu, jeu is gras)
        (dossier / nom).write_bytes(donnees)
        print(f"{dossier / nom} : {len(jeu)} caractères, {len(donnees)} octets")
