"""Les icônes de Mousseline : dessinées par le jeu lui-même (examples/icones.rs), puis compressées.

    python3 outils/icones_mousseline.py
"""
import struct
import subprocess
import zlib
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
DOSSIER = RACINE / "jeux/mousseline/web/icones"


def alleger(chemin: Path) -> None:
    """Réécrit les pixels du PNG avec une vraie compression."""
    lu, blocs, i = chemin.read_bytes(), [], 8
    while i < len(lu):
        (n,) = struct.unpack(">I", lu[i : i + 4])
        blocs.append((lu[i + 4 : i + 8], lu[i + 8 : i + 8 + n]))
        i += 12 + n
    pixels = zlib.compress(zlib.decompress(b"".join(d for t, d in blocs if t == b"IDAT")), 9)
    ecrit = lu[:8]
    for t, d in [b for b in blocs if b[0] == b"IHDR"] + [(b"IDAT", pixels), (b"IEND", b"")]:
        ecrit += struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    chemin.write_bytes(ecrit)


DOSSIER.mkdir(parents=True, exist_ok=True)
subprocess.run(["cargo", "run", "-q", "-p", "mousseline", "--example", "icones", "--", str(DOSSIER)], cwd=RACINE, check=True)
for png in sorted(DOSSIER.glob("*.png")):
    alleger(png)
    print(f"{png.name} : {png.stat().st_size} octets")
