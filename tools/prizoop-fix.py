#!/usr/bin/env python3
"""Repare Prizoop, l'emulateur Game Boy / Game Boy Color, pour qu'il ne se fige plus en pleine partie.

    python3 -I tools/prizoop-fix.py Prizoop.g3a Prizoop-corrige.g3a

Part du Prizoop.g3a officiel de Casio Unlocked (0.5.12 a 0.5.15) et ecrit un nouveau fichier. Les SHA-256 de
l'original et du resultat sont verifies : un autre fichier est refuse. Explications : PRIZOOP.md.
Prizoop : Tim Williamson (MIT), portage CG100 : xamero. Correctif : FL74, avec Claude.
"""
import base64, hashlib, lzma, struct, sys

ORIGINAL = "790a26bf531d3c7f6c5c5521170ed3d692f4408fddbe3c74f53ccbef26ff9390"
CORRIGE = "fa93fd1f8350b762ce53f189c3d953051666be1e4e7ae8789b470d30eb67bb22"
PATCH = """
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
"""


def sha(b):
    return hashlib.sha256(b).hexdigest()


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    data = bytearray(open(sys.argv[1], "rb").read())
    if sha(data) == CORRIGE:
        sys.exit("Ce Prizoop est deja corrige.")
    if sha(data) != ORIGINAL:
        sys.exit("Ce n'est pas le Prizoop.g3a attendu : rien n'a ete ecrit.")
    patch, i = lzma.decompress(base64.b64decode(PATCH)), 0
    while i < len(patch):
        off, n = struct.unpack(">IH", patch[i:i + 6])
        data[off:off + n] = patch[i + 6:i + 6 + n]
        i += 6 + n
    if sha(data) != CORRIGE:
        sys.exit("Resultat inattendu : rien n'a ete ecrit.")
    with open(sys.argv[2], "wb") as f:
        f.write(data)
    print("OK : %s (%d octets). Copie-le sur la calculatrice sous le nom Prizoop.g3a." % (sys.argv[2], len(data)))


main()
