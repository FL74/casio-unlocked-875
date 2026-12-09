#!/bin/bash
# Installe les outils Linux de ce fork pour copier des fichiers sur une fx-CG100 / Graph Math+ :
#   - la commande « casio » (monte la calculatrice depuis n'importe quel terminal, « casio eject » la démonte) ;
#   - la fenêtre « Casio Drop » (on y glisse ses jeux et apps), dans le menu des applications.
# Tout va dans ton dossier personnel : pas besoin d'être administrateur pour installer.
#   ./install.sh               installe (ou met à jour)
#   ./install.sh --uninstall   enlève tout ce que ce script a installé
# Il n'installe ni l'OS de CASIO ni le jailbreak : pour ça, voir le README.
set -eu

SRC=$(cd "$(dirname "$0")" && pwd)
BIN="$HOME/.local/bin"
SHARE="$HOME/.local/share/casio-unlocked"
APPS="$HOME/.local/share/applications"
DESKTOP="$APPS/casio-drop.desktop"
MARK="# casio-unlocked-875 : commandes perso dans ~/.local/bin"
LINE='case ":$PATH:" in *":$HOME/.local/bin:"*) ;; *) export PATH="$HOME/.local/bin:$PATH" ;; esac'

if [ "${1:-}" = --uninstall ]; then
    rm -f "$BIN/casio" "$DESKTOP"
    rm -rf "$SHARE"
    for rc in "$HOME/.bashrc" "$HOME/.zshrc"; do
        [ -f "$rc" ] && grep -qF "$MARK" "$rc" || continue
        awk -v m="$MARK" '$0 == m {skip = 1; next} skip {skip = 0; next} {print}' "$rc" > "$rc.tmp" && mv "$rc.tmp" "$rc"
    done
    echo "Désinstallé : la commande casio et Casio Drop sont enlevés."
    exit 0
fi
[ -z "${1:-}" ] || { echo "Usage : $0 [--uninstall]"; exit 2; }

for f in tools/casio tools/calc-drop.py tools/calc-drop-root.sh; do
    [ -f "$SRC/$f" ] || { echo "Il manque $f : lance install.sh depuis le dossier du projet."; exit 1; }
done

# 1. La commande « casio »
mkdir -p "$BIN"
install -m 755 "$SRC/tools/casio" "$BIN/casio"

# 2. Casio Drop : la fenêtre et sa partie administrateur restent ensemble (elle la cherche à côté d'elle).
mkdir -p "$SHARE" "$APPS"
install -m 755 "$SRC/tools/calc-drop.py" "$SHARE/calc-drop.py"
install -m 755 "$SRC/tools/calc-drop-root.sh" "$SHARE/calc-drop-root.sh"
cat > "$DESKTOP" <<EOF
[Desktop Entry]
Type=Application
Name=Casio Drop
Comment=Copier des jeux et des apps sur la calculatrice CASIO
Exec=python3 "$SHARE/calc-drop.py"
Icon=media-removable
Terminal=false
Categories=Utility;
EOF

# 3. Rendre ~/.local/bin accessible partout (une seule fois par fichier de config).
for rc in "$HOME/.bashrc" "$HOME/.zshrc"; do
    [ -f "$rc" ] || continue
    grep -qF "$MARK" "$rc" || printf '\n%s\n%s\n' "$MARK" "$LINE" >> "$rc"
done
[ -f "$HOME/.bashrc" ] || [ -f "$HOME/.zshrc" ] || printf '%s\n%s\n' "$MARK" "$LINE" >> "$HOME/.bashrc"

# 4. Vérifier ce dont les outils ont besoin.
missing=""
for c in sudo mount pkexec python3; do command -v "$c" >/dev/null || missing="$missing $c"; done
python3 -c 'import gi; gi.require_version("Gtk", "3.0"); from gi.repository import Gtk' 2>/dev/null \
    || missing="$missing python-gobject(GTK3, pour Casio Drop)"

echo "Installé :"
echo "  - la commande casio      ($BIN/casio)"
echo "  - Casio Drop             (menu des applications)"
[ -z "$missing" ] || echo "Attention, il manque :$missing"
echo
echo "Ouvre un NOUVEAU terminal, puis tape : casio aide"
