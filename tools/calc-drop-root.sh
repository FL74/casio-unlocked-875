#!/bin/bash
# Root part of Casio Drop (tools/calc-drop.py runs it through pkexec, one password per copy). Same method as
# tools/copy-to-calc.sh, which works on this calculator: mount it ourselves as soon as it shows up, with small USB
# transfers (its storage answers errors to big ones), copy, read each file back from the drive, unmount.
#   calc-drop-root.sh copy STAGE_DIR   copies every file in STAGE_DIR to the calculator's root
#   calc-drop-root.sh eject            unmounts a calculator left mounted at /mnt/casio
# Prints one line per event for the window: WAIT, MOUNTED, NOSPACE need free, OK name, BAD name, FREE bytes,
# BUSY, DONE, ERR text. Writes nothing but the files in STAGE_DIR.
set -u
MNT=/mnt/casio
uid=${PKEXEC_UID:-$(id -u)}
gid=$(id -g "$uid")

unmount() {
    sync
    for _ in $(seq 1 20); do
        mountpoint -q "$MNT" || return 0
        umount "$MNT" 2>/dev/null && return 0
        sleep 0.5
    done
    ! mountpoint -q "$MNT"
}

case "${1:-}" in
eject)
    if unmount; then echo DONE; else echo BUSY; fi
    exit 0 ;;
copy)
    STAGE=${2:?}
    [ -d "$STAGE" ] || { echo "ERR pas de dossier $STAGE"; exit 1; } ;;
*)
    echo "ERR usage: $0 copy STAGE_DIR | eject"; exit 2 ;;
esac

umount -l "$MNT" 2>/dev/null
mkdir -p "$MNT"
echo WAIT
for _ in $(seq 1 600); do
    for b in /sys/block/sd*; do
        [ -r "$b/device/vendor" ] || continue
        [ "$(tr -d ' ' < "$b/device/vendor")" = CASIO ] || continue
        p=/dev/$(basename "$b")1
        [ -b "$p" ] || continue
        echo 16 > "$b/queue/max_sectors_kb" 2>/dev/null   # small transfers: big ones fail on this calculator
        mount -t vfat -o "uid=$uid,gid=$gid,flush" "$p" "$MNT" 2>/dev/null || continue
        echo MOUNTED
        need=0
        for f in "$STAGE"/*; do need=$((need + $(stat -c %s "$f"))); done
        free=$(df -B1 --output=avail "$MNT" | tail -1 | tr -d ' ')
        if [ "$need" -gt "$free" ]; then
            echo "NOSPACE $need $free"
        else
            for f in "$STAGE"/*; do cp "$f" "$MNT/$(basename "$f")"; done
            sync
            echo 3 > /proc/sys/vm/drop_caches
            for f in "$STAGE"/*; do
                n=$(basename "$f")
                if cmp -s "$f" "$MNT/$n"; then echo "OK $n"; else echo "BAD $n"; fi
            done
            echo "FREE $(df -B1 --output=avail "$MNT" | tail -1 | tr -d ' ')"
        fi
        if unmount; then echo DONE; else echo BUSY; fi
        exit 0
    done
    sleep 0.2
done
echo "ERR Pas de calculatrice vue en 2 minutes. Rien n'a été copié."
exit 1
