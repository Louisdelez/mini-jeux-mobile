#!/usr/bin/env python3
"""Génère les icônes PNG de « Fourmis Gourmandes » (aucune dépendance externe).

Usage : python3 outils/icones_fourmis.py <dossier_sortie>
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from icones import png  # noqa: E402

HERBE = (111, 174, 62)
BOIS = (201, 139, 82)
CREME = (247, 236, 214)
FOURMI = (43, 22, 12)
COULEURS = [(232, 58, 72), (255, 210, 63), (62, 110, 210), (150, 214, 108)]


def icone(s, masquable=False):
    px = bytearray(s * s * 4)
    e = 0.74 if masquable else 0.86
    cote = s * e * 0.72          # image de 4 × 4 pixels
    x0, y0 = (s - cote) / 2, (s - cote) / 2 - s * 0.06
    p = cote / 4
    # pixels déjà croqués (coin bas-gauche)
    manges = {(0, 3), (1, 3), (0, 2)}
    for y in range(s):
        for x in range(s):
            c = HERBE
            bord = s * 0.035
            if x0 - bord <= x < x0 + cote + bord and y0 - bord <= y < y0 + cote + bord:
                c = BOIS
            if x0 <= x < x0 + cote and y0 <= y < y0 + cote:
                i, j = int((x - x0) // p), int((y - y0) // p)
                c = CREME if (i, j) in manges else COULEURS[(i + 2 * j) % 4]
            # fourmi, en diagonale vers le haut-droite, sur le coin croqué
            ax, ay = x0 + p * 0.9, y0 + cote + p * 0.1
            ang = -math.pi / 4
            dx, dy = x - ax, y - ay
            u = dx * math.cos(ang) + dy * math.sin(ang)
            v = -dx * math.sin(ang) + dy * math.cos(ang)
            t = s * e * 0.36
            corps = ((u + t * 0.34) / (t * 0.26)) ** 2 + (v / (t * 0.18)) ** 2 <= 1 \
                or (u / (t * 0.15)) ** 2 + (v / (t * 0.09)) ** 2 <= 1 \
                or ((u - t * 0.3) ** 2 + v ** 2) <= (t * 0.12) ** 2
            pattes = any(
                abs(v) <= t * 0.38 and abs(u - b * t - (abs(v) * 0.5 * (b * 4))) <= t * 0.035
                for b in (-0.12, 0.0, 0.12)
            )
            if corps or pattes:
                c = FOURMI
            k = (y * s + x) * 4
            px[k:k + 4] = bytes((int(c[0]), int(c[1]), int(c[2]), 255))
    return px


def main():
    sortie = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
    sortie.mkdir(parents=True, exist_ok=True)
    for nom, taille, masquable in [
        ("icone-192.png", 192, False),
        ("icone-512.png", 512, False),
        ("icone-masquable-512.png", 512, True),
        ("apple-touch-icon.png", 180, True),
    ]:
        png(sortie / nom, taille, icone(taille, masquable))
        print("✓", sortie / nom)


if __name__ == "__main__":
    main()
