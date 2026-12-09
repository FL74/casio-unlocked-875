#!/usr/bin/env python3
"""Casio Drop: a small window to copy files (games, add-ins) to the calculator in USB Flash mode.

Drop files on the window, press Copy, type the password once, plug the calculator in and choose USB Flash. The
root helper (calc-drop-root.sh, the same method as the casio command) mounts it at once with small USB transfers,
copies to the root, reads each file back from the drive and compares, then unmounts. It writes nothing but the
files you dropped.

    python3 tools/calc-drop.py
CU_DROP_TEST_DIR=/some/dir uses that folder instead of a calculator (for testing).
"""
import os, re, shutil, subprocess, sys, tempfile

import threading

import gi
gi.require_version("Gtk", "3.0")
gi.require_version("Gdk", "3.0")
from gi.repository import Gdk, GLib, Gtk  # noqa: E402

GAME_EXT = (".gb", ".gbc", ".nes")
TEST_DIR = os.environ.get("CU_DROP_TEST_DIR")
HELPER = os.path.join(os.path.dirname(os.path.abspath(__file__)), "calc-drop-root.sh")


def short_name(path):
    """Emulators want short plain names: 'Ma Super Partie (v1.2).gbc' -> 'masuperp.gbc'. Others keep theirs."""
    base, ext = os.path.splitext(os.path.basename(path))
    if ext.lower() not in GAME_EXT:
        return os.path.basename(path)
    clean = re.sub(r"\([^)]*\)|\[[^]]*\]", "", base)
    clean = re.sub(r"[^a-z0-9]", "", clean.lower()) or "jeu"
    return clean[:8] + ext.lower()


class Signal:
    """Calls each callback on the GTK main loop (or directly when there is none, in tests)."""
    def __init__(self):
        self.cbs = []

    def connect(self, cb):
        self.cbs.append(cb)

    def emit(self, *a):
        for cb in self.cbs:
            if Gtk.main_level() > 0:
                GLib.idle_add(lambda cb=cb: cb(*a) and False)
            else:
                cb(*a)


class Copier:
    def __init__(self, files):
        self.files = files  # [(source, name on calc)]
        self.status = Signal()
        self.done = Signal()

    def start(self):
        threading.Thread(target=self.run, daemon=True).start()

    def run(self):
        try:
            ok, msg = self.work()
        except Exception as e:  # noqa: BLE001 - shown to the person, never swallowed
            ok, msg = False, f"Erreur inattendue : {e}"
        self.done.emit(ok, msg)

    def work(self):
        """Stages the files under their calculator names, then runs the root helper once (one password)."""
        stage = tempfile.mkdtemp(prefix="casio-drop-")
        try:
            for src, name in self.files:
                shutil.copyfile(src, os.path.join(stage, name))
            if TEST_DIR:
                return self.report(fake_helper(stage, TEST_DIR))
            self.status.emit("Entre ton mot de passe, puis branche la calculatrice et choisis « Flash USB ».")
            p = subprocess.Popen(["pkexec", HELPER, "copy", stage], stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                 text=True)
            lines = []
            for line in p.stdout:
                line = line.strip()
                lines.append(line)
                if line == "WAIT":
                    self.status.emit("Branche la calculatrice maintenant et choisis « Flash USB » dessus…")
                elif line == "MOUNTED":
                    self.status.emit("Calculatrice ouverte, copie en cours… ne la débranche pas.")
            err = p.stderr.read()
            if p.wait() in (126, 127) and not lines:
                return False, "Mot de passe annulé : rien n'a été copié."
            return self.report(lines, err)
        finally:
            shutil.rmtree(stage, ignore_errors=True)

    def report(self, lines, err=""):
        ok, out = True, []
        for line in lines:
            k, _, rest = line.partition(" ")
            if k == "OK":
                out.append(f"✔ {rest} : copié et vérifié")
            elif k == "BAD":
                ok = False
                out.append(f"✘ {rest} : la copie ne correspond pas, recommence")
            elif k == "NOSPACE":
                need, free = (int(x) for x in rest.split())
                ok = False
                out.append(f"Pas assez de place : il faut {need // 1024} Ko, il reste {free // 1024} Ko. Rien copié.")
            elif k == "FREE":
                out.append(f"Place libre restante : {int(rest) // 1024} Ko")
            elif k == "ERR":
                ok = False
                out.append(rest)
        if "BUSY" in lines:
            return False, "\n".join(out + ["⚠ La calculatrice est encore ouverte par un autre programme. NE LA DÉBRANCHE "
                                            "PAS : ferme la fenêtre de fichiers qui l'affiche, puis réessaie."])
        if "DONE" in lines:
            out.append("Tu peux débrancher la calculatrice.")
        elif ok:
            ok = False
            out.append(f"La copie s'est arrêtée avant la fin. {err.strip()[-200:]}")
        return ok, "\n".join(out)


def fake_helper(stage, dest):
    """What the root helper prints, done on a plain folder (CU_DROP_TEST_DIR)."""
    lines = ["WAIT", "MOUNTED"]
    for n in sorted(os.listdir(stage)):
        shutil.copyfile(os.path.join(stage, n), os.path.join(dest, n))
        lines.append(("OK " if same(os.path.join(stage, n), os.path.join(dest, n)) else "BAD ") + n)
    return lines + [f"FREE {shutil.disk_usage(dest).free}", "DONE"]


def same(src, dst):
    """Reads dst back from the drive, not from the cache, and compares with src."""
    with open(dst, "rb") as f:
        os.posix_fadvise(f.fileno(), 0, 0, os.POSIX_FADV_DONTNEED)
        got = f.read()
    with open(src, "rb") as f:
        return f.read() == got


class Drop(Gtk.Window):
    def __init__(self):
        super().__init__(title="Casio Drop")
        self.set_default_size(480, 440)
        self.set_border_width(12)
        self.files = []
        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8)
        self.add(box)
        frame = Gtk.Frame()
        self.zone = Gtk.Label()
        self.zone.set_markup("<big>Glisse ici tes jeux (.gb, .gbc, .nes)\nou tes apps (.g3a)</big>")
        self.zone.set_justify(Gtk.Justification.CENTER)
        self.zone.set_size_request(-1, 120)
        frame.add(self.zone)
        box.pack_start(frame, False, False, 0)
        frame.drag_dest_set(Gtk.DestDefaults.ALL, [], Gdk.DragAction.COPY)
        frame.drag_dest_add_uri_targets()
        frame.connect("drag-data-received", self.on_drop)
        self.connect("drag-data-received", self.on_drop)
        self.drag_dest_set(Gtk.DestDefaults.ALL, [], Gdk.DragAction.COPY)
        self.drag_dest_add_uri_targets()
        row = Gtk.Box(spacing=8)
        add = Gtk.Button(label="Choisir des fichiers…")
        add.connect("clicked", self.pick)
        clear = Gtk.Button(label="Vider la liste")
        clear.connect("clicked", lambda *_: self.clear())
        row.pack_start(add, True, True, 0)
        row.pack_start(clear, True, True, 0)
        box.pack_start(row, False, False, 0)
        box.pack_start(Gtk.Label(label="À copier (nom sur la calculatrice) :", xalign=0), False, False, 0)
        self.store = Gtk.ListStore(str)
        view = Gtk.TreeView(model=self.store, headers_visible=False)
        view.append_column(Gtk.TreeViewColumn("", Gtk.CellRendererText(), text=0))
        sw = Gtk.ScrolledWindow()
        sw.add(view)
        box.pack_start(sw, True, True, 0)
        self.go = Gtk.Button()
        self.go.add(Gtk.Label(label="<b><big>Copier sur la calculatrice</big></b>", use_markup=True))
        self.go.connect("clicked", lambda *_: self.copy())
        box.pack_start(self.go, False, False, 0)
        self.status = Gtk.Label(xalign=0)
        self.status.set_line_wrap(True)
        self.status.set_selectable(True)
        box.pack_start(self.status, False, False, 0)
        self.refresh()

    def on_drop(self, _w, _ctx, _x, _y, data, _info, _time):
        paths = []
        for uri in data.get_uris() or []:
            try:
                paths.append(GLib.filename_from_uri(uri)[0])
            except GLib.Error:
                pass
        self.add_files(paths)

    def pick(self, *_):
        d = Gtk.FileChooserDialog(title="Fichiers à copier", parent=self, action=Gtk.FileChooserAction.OPEN)
        d.add_buttons("Annuler", Gtk.ResponseType.CANCEL, "Ajouter", Gtk.ResponseType.OK)
        d.set_select_multiple(True)
        d.set_current_folder(os.path.expanduser("~"))
        if d.run() == Gtk.ResponseType.OK:
            self.add_files(d.get_filenames())
        d.destroy()

    def say(self, text, kind=Gtk.MessageType.INFO):
        m = Gtk.MessageDialog(transient_for=self, message_type=kind, buttons=Gtk.ButtonsType.OK, text=text)
        m.run()
        m.destroy()

    def add_files(self, paths):
        for p in paths:
            if os.path.isdir(p):
                continue
            if p.lower().endswith((".zip", ".7z", ".rar")):
                self.say(f"{os.path.basename(p)} est une archive : décompresse-la d'abord et glisse le fichier "
                         "qui est dedans.")
                continue
            if p not in [s for s, _ in self.files]:
                self.files.append((p, short_name(p)))
        self.refresh()

    def clear(self):
        self.files = []
        self.status.set_text("")
        self.refresh()

    def refresh(self):
        self.store.clear()
        for s, n in self.files:
            self.store.append([f"{n}    ← {os.path.basename(s)}" if n != os.path.basename(s) else n])
        self.go.set_sensitive(bool(self.files))

    def copy(self):
        names = [n for _, n in self.files]
        if len(set(n.lower() for n in names)) != len(names):
            self.say("Deux fichiers auraient le même nom sur la calculatrice. Renomme l'un d'eux d'abord.",
                     Gtk.MessageType.WARNING)
            return
        self.go.set_sensitive(False)
        self.worker = Copier(list(self.files))
        self.worker.status.connect(lambda t: self.status.set_markup(f"<big>{GLib.markup_escape_text(t)}</big>"))
        self.worker.done.connect(self.finished)
        self.worker.start()

    def finished(self, ok, msg):
        color = "#2a7a2a" if ok else "#b03030"
        self.status.set_markup(f"<span foreground='{color}'><big>{GLib.markup_escape_text(msg)}</big></span>")
        if ok:
            self.files = []
        self.refresh()


if __name__ == "__main__":
    w = Drop()
    w.connect("destroy", Gtk.main_quit)
    w.show_all()
    Gtk.main()
