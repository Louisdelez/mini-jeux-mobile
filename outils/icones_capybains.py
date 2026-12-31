#!/usr/bin/env python3
"""Dessine les icônes de « Capybains », pixel par pixel : un capybara au bain, un yuzu sur la tête.

Usage : python3 outils/icones_capybains.py jeux/capybains/web/icones
"""
import sys
from pathlib import Path

from icones import png

COULEURS = {
    "#": 0x5A4655, "b": 0xE3AE80, "B": 0xF4C99E, "c": 0xFFE0BC, "M": 0xE2AC82, "m": 0xC68D70, "n": 0x7E524A,
    "p": 0xF9A9A6, "y": 0xFFD166, "l": 0xFFEDB0, "Y": 0xF4B04A, "g": 0xA5DB98, "G": 0x5F9E68,
    "a": 0x9ADBE6, "A": 0x7CC8DA, "w": 0xFFFFFF, "e": 0xD5F3F6,
}

# Moitié gauche de la tête ; l'autre est son reflet.
TETE = """
.###........
#bbb#.......
#bpbb#######
.#bbBBBccccc
.#bBBBBBcccc
#bBBBBBBBBBB
#bB#BB#BBBBB
#bBB##BBMMMM
#bBBBBMMMMMM
#ppBBMMMmmmm
#pppBMMmnmmm
#bppBMMMmmmm
.#bbBMMMMMM#
.#bbbMMMM##M
..#bbbMMMMMM
..#bbbbMMMMM
"""

YUZU = """
.....GG...
....GggG..
..##Ggg#..
.#yyGGyy#.
#yllyyyyY#
#ylyyyyyY#
#yyyyyyYY#
.#yyyyYY#.
"""


def lignes(art):
    return [l for l in art.strip("\n").split("\n")]


def rvb(c):
    return ((c >> 16) & 255, (c >> 8) & 255, c & 255)


def melange(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))


def dessin(n):
    """Image de n × n pixels d'art."""
    trame = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5]
    haut, bas = rvb(0x9FD4F0), rvb(0xFCE4EC)
    px = {}
    for y in range(n):
        for x in range(n):
            k = y / n * 6 + ((trame[(y % 4) * 4 + x % 4] + 0.5) / 16 - 0.5) * 0.9
            px[x, y] = melange(haut, bas, min(1, max(0, round(k) / 5)))
    marge = (n - 32) // 2

    def poser(art, x0, y0):
        for dy, l in enumerate(art):
            for dx, c in enumerate(l):
                if c != ".":
                    px[x0 + dx + marge, y0 + dy + marge] = rvb(COULEURS[c])

    def nuage(cx, cy, boules):
        for y in range(n):
            for x in range(n):
                for bx, by, r in boules:
                    if (x - cx - bx - marge) ** 2 + (y - cy - by - marge) ** 2 <= r * r and y <= cy + marge + 2:
                        px[x, y] = rvb(0xFFFFFF if y < cy + marge + 1 else 0xE9E2F6)

    nuage(3, 9, [(0, 0, 3.2), (3, 1, 2.3), (-3, 1, 2.3)])
    nuage(28, 6, [(0, 0, 2.8), (3, 1, 2.2), (-3, 1, 2.0)])

    # L'eau du bain, puis le capybara, puis l'écume devant lui.
    niveau = 25 + marge
    for y in range(niveau, n):
        for x in range(n):
            px[x, y] = rvb(COULEURS["w"] if y == niveau else COULEURS["a"] if y < niveau + 3 else COULEURS["A"])
    moitie = lignes(TETE)
    poser([l + l[::-1] for l in moitie], 4, 11)
    poser(lignes(YUZU), 11, 6)
    for x in range(n):
        vague = [0, 0, 1, 1, 0, 0, -1, -1][(x - marge) % 8]
        for y in range(niveau + 1 + vague, n):
            c = "w" if y == niveau + 1 + vague else "a" if y < niveau + 4 + vague else "A"
            px[x, y] = rvb(COULEURS[c])
    for x, y, l in [(4, 29, 3), (22, 30, 4), (13, 30, 3)]:
        for i in range(l):
            px[x + i + marge, y + marge] = rvb(COULEURS["e"])
    return px


def icone(taille, n, coins):
    """Agrandit le dessin sans le flouter ; `coins` : arrondis en escalier."""
    assert taille % n == 0
    k, art = taille // n, dessin(n)
    rognure = [5, 3, 2, 1, 1] if coins else []
    sortie = bytearray()
    for y in range(taille):
        for x in range(taille):
            ax, ay = x // k, y // k
            bord = min(ay, n - 1 - ay)
            vide = bord < len(rognure) and min(ax, n - 1 - ax) < rognure[bord]
            sortie += bytes((0, 0, 0, 0) if vide else (*art[ax, ay], 255))
    return sortie


def main():
    dossier = Path(sys.argv[1])
    dossier.mkdir(parents=True, exist_ok=True)
    for nom, taille, n, coins in [
        ("icone-192.png", 192, 32, True),
        ("icone-512.png", 512, 32, True),
        ("icone-masquable-512.png", 512, 32, False),
        ("apple-touch-icon.png", 180, 36, False),
    ]:
        png(dossier / nom, taille, icone(taille, n, coins))
        print(nom)


if __name__ == "__main__":
    main()
