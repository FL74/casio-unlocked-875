#!/bin/bash
# Copies files to the calculator's root in USB Flash mode, for PCs that don't mount it by themselves (and a
# calculator that drops off USB when nothing mounts it). Waits for it, mounts at once, copies, checks each copy
# byte for byte, unmounts. Touches no other file.
#   tools/copy-to-calc.sh ref/apps/CGOS.g3a              one app
#   tools/copy-to-calc.sh ref/apps/CGDoom.g3a ref/apps/DOOM1.WAD
#   tools/copy-to-calc.sh --list                          only shows what's on the calculator
#   tools/copy-to-calc.sh --mount                         mounts it at /mnt/casio and leaves it there
#   tools/copy-to-calc.sh --unmount                       closes it again (then you can unplug)
set -u
MNT=/mnt/casio
LIST=0
if [ "${1:-}" = --unmount ]; then
    sync; for _ in $(seq 1 20); do sudo umount "$MNT" 2>/dev/null && break; sleep 0.5; done
    if mountpoint -q "$MNT"; then echo ">>> Encore ouverte par un programme : ferme Dolphin et recommence."; exit 1; fi
    echo ">>> Fermee. Tu peux debrancher."; exit 0
fi
[ "${1:-}" = --list ] && { LIST=1; shift; }
[ "${1:-}" = --mount ] && { LIST=2; shift; }
[ $LIST != 0 ] || [ $# -gt 0 ] || { echo "usage: $0 FILE... | --list | --mount | --unmount"; exit 2; }
need=0
for f in "$@"; do
    [ -f "$f" ] || { echo "Pas de fichier $f, rien copie."; exit 1; }
    need=$((need + $(stat -c %s "$f")))
done
sudo -v || exit 1
sudo umount -l "$MNT" 2>/dev/null
sudo mkdir -p "$MNT"
echo ">>> Branche la calculatrice maintenant et choisis Flash USB."
for _ in $(seq 1 600); do
    for b in /sys/block/sd*; do
        [ -r "$b/device/vendor" ] || continue
        [ "$(tr -d ' ' < "$b/device/vendor")" = CASIO ] || continue
        p=/dev/$(basename "$b")1
        [ -b "$p" ] || continue
        echo 16 | sudo tee "$b/queue/max_sectors_kb" >/dev/null 2>&1   # small transfers: big ones fail on it
        sudo mount -t vfat -o "uid=$(id -u),gid=$(id -g),flush" "$p" "$MNT" 2>/dev/null || continue
        free=$(df -B1 --output=avail "$MNT" | tail -1 | tr -d ' ')
        ok=1
        if [ $LIST = 2 ]; then
            echo ">>> Montee dans $MNT : ouvre ce dossier dans Dolphin (ou cd $MNT)."
            echo ">>> Quand tu as fini : tools/copy-to-calc.sh --unmount  (avant de debrancher)"
            exit 0
        elif [ $LIST = 1 ]; then
            ls -la "$MNT"
        elif [ "$need" -gt "$free" ]; then
            echo ">>> Pas assez de place : il faut $need octets, il y en a $free. Rien copie."
            ok=0
        else
            for f in "$@"; do
                n=$(basename "$f")
                cp "$f" "$MNT/$n" && sync
            done
            sudo sh -c "echo 3 > /proc/sys/vm/drop_caches"
            for f in "$@"; do
                n=$(basename "$f")
                if cmp -s "$f" "$MNT/$n"; then echo ">>> $n : copie et verifie"; else echo ">>> $n : ERREUR, la copie ne correspond pas"; ok=0; fi
            done
            echo ">>> Place libre restante : $(df -h --output=avail "$MNT" | tail -1 | tr -d ' ')"
        fi
        sync
        # A file manager may open the drive for a moment: try again for 10 s before giving up.
        for _ in $(seq 1 20); do sudo umount "$MNT" 2>/dev/null && break; sleep 0.5; done
        if mountpoint -q "$MNT"; then
            echo ">>> ATTENTION : la calculatrice est encore montee (un programme l'utilise). NE DEBRANCHE PAS."
            echo ">>> Ferme la fenetre de fichiers qui l'affiche, puis tape : sudo umount $MNT"
            exit 1
        fi
        [ $ok = 1 ] && { echo ">>> Fini. Tu peux debrancher."; exit 0; }
        exit 1
    done
    sleep 0.2
done
echo ">>> Pas de calculatrice vue en 2 minutes, rien copie."
exit 1
