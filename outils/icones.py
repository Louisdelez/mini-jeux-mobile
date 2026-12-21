#!/usr/bin/env python3
"""Génère les icônes PNG de « Tri de Potions » (aucune dépendance externe).

Usage : python3 outils/icones.py <dossier_sortie>
"""
import math
import struct
import sys
import zlib
from pathlib import Path


def png(chemin, taille, pixels):
    brut = b"".join(b"\x00" + bytes(pixels[y * taille * 4:(y + 1) * taille * 4]) for y in range(taille))

    def bloc(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)

    donnees = b"\x89PNG\r\n\x1a\n" + bloc(b"IHDR", struct.pack(">IIBBBBB", taille, taille, 8, 6, 0, 0, 0))
    donnees += bloc(b"IDAT", zlib.compress(brut, 9)) + bloc(b"IEND", b"")
    Path(chemin).write_bytes(donnees)


def melange(a, b, t):
    return tuple(a[i] + (b[i] - a[i]) * t for i in range(len(a)))


def dans_flacon(x, y, cx, haut, w, h):
    """Forme simplifiée : goulot + corps arrondi. Renvoie True si (x,y) est dedans."""
    col = w * 0.56
    col_h = h * 0.13
    if haut <= y < haut + col_h:
        return abs(x - cx) <= col / 2
    corps_haut = haut + col_h
    if corps_haut <= y <= haut + h:
        r = w * 0.34
        demi = w / 2
        # épaules arrondies
        dy_epaule = (y - corps_haut) / (h * 0.12)
        if dy_epaule < 1:
            demi = col / 2 + (w / 2 - col / 2) * math.sin(dy_epaule * math.pi / 2)
        # fond arrondi
        bas = haut + h
        if y > bas - r:
            dy = y - (bas - r)
            demi = min(demi, w / 2 - r + math.sqrt(max(0.0, r * r - dy * dy)))
        return abs(x - cx) <= demi
    return False


def icone(taille, masquable=False):
    s = taille
    px = bytearray(s * s * 4)
    fond_haut = (98, 70, 200)
    fond_bas = (28, 20, 64)
    echelle = 0.78 if masquable else 0.9
    w = s * 0.30 * echelle
    h = w * 2.6
    cx, haut = s / 2, s / 2 - h / 2 + s * 0.02
    couleurs = [(46, 196, 92), (255, 92, 170), (38, 120, 240), (255, 214, 51)]
    rayon_coin = 0 if masquable else s * 0.22
    for y in range(s):
        for x in range(s):
            # coins arrondis (icône « any »)
            a = 255
            if rayon_coin:
                dx = max(rayon_coin - x, 0, x - (s - 1 - rayon_coin))
                dy = max(rayon_coin - y, 0, y - (s - 1 - rayon_coin))
                d = math.hypot(dx, dy) - rayon_coin
                a = int(255 * min(1.0, max(0.0, 0.5 - d)))
            t = y / s
            c = melange(fond_haut, fond_bas, t)
            halo = max(0.0, 1 - math.hypot(x - s / 2, y - s * 0.45) / (s * 0.45))
            c = melange(c, (255, 150, 230), halo * 0.25)
            if dans_flacon(x, y, cx, haut, w, h):
                liq_haut = haut + h * 0.22
                if y >= liq_haut:
                    k = min(3, int((y - liq_haut) / ((haut + h - liq_haut) / 4)))
                    c = couleurs[k]
                    lum = 1 - abs((x - (cx - w * 0.18)) / w)
                    c = melange(c, (255, 255, 255), max(0.0, lum - 0.6) * 0.8)
                else:
                    c = melange(c, (255, 255, 255), 0.18)
            # bouchon
            bw, bh = w * 0.5, h * 0.11
            if abs(x - cx) <= bw / 2 and haut - bh * 0.6 <= y <= haut + bh * 0.4:
                c = melange((240, 184, 119), (156, 98, 50), (x - (cx - bw / 2)) / bw)
            i = (y * s + x) * 4
            px[i:i + 4] = bytes([int(c[0]), int(c[1]), int(c[2]), a])
    return px


def main():
    sortie = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
    sortie.mkdir(parents=True, exist_ok=True)
    for nom, taille, masquable in [
        ("icone-192.png", 192, False),
        ("icone-512.png", 512, False),
        ("icone-masquable-512.png", 512, True),
        ("apple-touch-icon.png", 180, True),  # iOS arrondit lui-même
    ]:
        png(sortie / nom, taille, icone(taille, masquable))
        print("✓", sortie / nom)


if __name__ == "__main__":
    main()
