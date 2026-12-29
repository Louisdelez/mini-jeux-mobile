#!/usr/bin/env python3
"""Génère les icônes PNG de « Billard » : la 8 sur le tapis (aucune dépendance externe).

Usage : python3 outils/icones_billard.py <dossier_sortie>
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from icones import melange, png  # noqa: E402

TAPIS = (38, 158, 106)
TAPIS_SOMBRE = (16, 92, 62)
NOIR = (30, 30, 36)
CREME = (250, 246, 235)


def lisse(d):
    """Couverture d'un pixel selon sa distance (en pixels) au bord."""
    return min(1.0, max(0.0, 0.5 - d))


def icone(s, masquable=False):
    px = bytearray(s * s * 4)
    r = s * (0.30 if masquable else 0.36)
    cx, cy = s / 2, s / 2
    coin = 0 if masquable else s * 0.22
    for y in range(s):
        for x in range(s):
            u, v = x + 0.5, y + 0.5
            c = melange(TAPIS, TAPIS_SOMBRE, min(1.0, math.hypot(u - s * 0.4, v - s * 0.35) / (s * 0.8)))
            # ombre portée
            o = math.hypot(u - cx - r * 0.22, v - cy - r * 0.32) / r
            c = melange(c, (6, 40, 26), 0.6 * min(1.0, max(0.0, (1.25 - o) / 0.5)))
            d = math.hypot(u - cx, v - cy)
            bille = lisse(d - r)
            if bille > 0:
                nx, ny = (u - cx) / r, (v - cy) / r
                nz = math.sqrt(max(0.0, 1 - nx * nx - ny * ny))
                # pastille blanche et chiffre 8
                m = math.hypot(u - cx, v - cy) - r * 0.52
                t = melange(NOIR, CREME, lisse(m))
                haut = math.hypot(u - cx, v - (cy - r * 0.155))
                bas = math.hypot(u - cx, v - (cy + r * 0.165))
                anneaux = min(abs(haut - r * 0.125) - r * 0.05, abs(bas - r * 0.155) - r * 0.055)
                t = melange(t, NOIR, lisse(anneaux))
                clair = max(0.0, -0.42 * nx - 0.56 * ny + 0.714 * nz)
                t = tuple(k * (0.45 + 0.65 * clair) for k in t)
                brille = max(0.0, -0.30 * nx - 0.42 * ny + 0.856 * nz) ** 60 * 0.8
                t = melange(tuple(min(255, k) for k in t), (255, 255, 255), brille)
                c = melange(c, t, bille)
            a = 255
            if coin:
                dx = max(coin - u, 0, u - (s - coin))
                dy = max(coin - v, 0, v - (s - coin))
                a = int(255 * lisse(math.hypot(dx, dy) - coin))
            k = (y * s + x) * 4
            px[k:k + 4] = bytes((int(c[0]), int(c[1]), int(c[2]), a))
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
