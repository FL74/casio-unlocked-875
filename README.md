# Casio Unlocked installer

> **Modified version (fork), 9 Dec 2026.** Unofficial fork of
> [PointOfPressure/casio-unlocked](https://github.com/PointOfPressure/casio-unlocked) 0.5.12: adds model 875 on
> OS 02.20.2202 and Linux tools to copy files to the calculator. Not made or checked by the original authors; the
> downloads and Discord below are theirs, for their official version. Same licence (LGPL-3.0-or-later).

[![Discord](https://img.shields.io/badge/Discord-Join%20Casio%20Unlocked-5865F2?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/RHapgDBtj7)
[![Download](https://img.shields.io/badge/Download-casio--unlocked.pages.dev-ff1a08?style=for-the-badge)](https://casio-unlocked.pages.dev/)

**Help, bug reports and new apps: [join the Discord](https://discord.gg/RHapgDBtj7)** or the
[Planète Casio thread](https://www.planet-casio.com/Fr/forums/topic19785-1-casio-unlocked-jailbreak-de-la-fx-cg100-graph-math-windows-et-linux.html).

The desktop app that jailbreaks the CASIO fx-CG100 / Graph Math+. One Rust binary per platform (Windows 10/11
x64 and Linux x86_64), with a [GPUI](https://www.gpui.rs) window. It has four jobs:

- **Jailbreak**: writes CASIO's OS with the add-in menu hook over CASIO's own OS Update protocol, then copies the
  add-in menu and the apps you tick in USB Flash mode. Open the
  menu on the calculator with HOME, then TOOLS.
- **Restore stock OS**: writes CASIO's unmodified OS back. Files on the calculator stay.
- **Add apps**: copies games and apps to a calculator that's already jailbroken, without writing the OS.
- **Update CG100+**: replaces CG100+ with the version inside the app (in USB Flash mode, or on Linux over
  CG100+'s own USB link while it runs).

If a flash stops before anything is written (on Windows usually error 55, a calculator still settling on USB),
the app waits and tries again by itself, up to 3 more times. It never retries once the write has started.

**Supported:** model 876 on any OS version, and model 875 on 02.00.0202 or 02.00.2202. Model 875 on 02.20.2202 is
accepted too: it stays on 02.20 and gets CASIO's own 02.20 image with the hook (same size and CRC-32 as the image
in CASIO's official 2.20 updater). Jailbreak run on one real 875 on 02.20.2202 (8 Dec 2026): the OS starts, the
menu opens, CG100+ and DOOM run. Restore stock OS has not been run on one yet. Other models and versions are
refused before anything is written. Apps are off on model 875 until they've been tested on one.

**Downloads** (ready to run, with everything inside): https://casio-unlocked.pages.dev/

- Windows: https://casio-unlocked.pages.dev/dl/casio-unlocked-windows.zip
- Linux: https://casio-unlocked.pages.dev/dl/casio-unlocked-linux-x86_64.tar.xz

Each GitHub release here holds only `latest.json`, which the app reads on start to offer a newer version
(the builds themselves are on the site above).

Related repositories:

- [CG100+](https://github.com/PointOfPressure/cg100-plus): CASIO's OS rebuilt as an add-in, with exact answers
  and worked steps. The installer offers it first.
- [cg100-sdk](https://github.com/PointOfPressure/cg100-sdk): write your own add-ins, with a prebuilt toolchain.

## The payload is not in this repository

The app carries its files inside the binary, in `payload/`: CASIO's OS images (with and without the hook),
CASIO's flasher, the add-in menu, and the apps it offers (CG100+, CGDoom with the DOOM shareware WAD, Bad Apple
and others, each under its own authors' terms). None of that is ours to publish as source, so **`payload/` is
left out here**.

To compile without it (CI, code checks, pull requests), `tools/stub-payload.sh` writes empty payload files. That
build can't flash or copy anything: every file fails its SHA-256 check.

For a local working build without `ref/`, `tools/payload-from-release.py` rebuilds `payload/` from a
released Linux binary: it keeps only the files whose SHA-256 is in that binary's own list. For your own use only;
never publish `payload/`.

For a working build, put the inputs under `ref/` at the paths `tools/pack-payload.sh` names (the OS images, the
flasher, `mpm.bin`, the `.g3a` apps and their data files) and run:

```sh
tools/pack-payload.sh      # writes payload/*.zst, payload/SHA256SUMS, payload/SIZES, payload/CGOS.info
```

The app checks every file it unpacks against `payload/SHA256SUMS` and refuses on any mismatch, and its
selftest checks each OS image's CASIO checksum, so a wrong file can't be written to a calculator.

## Building

Rust (edition 2024), plus on Linux the usual GPUI libraries (xkbcommon, wayland, vulkan, fontconfig,
freetype). The Windows exe cross-builds from Linux with mingw:

```sh
cargo build --release                                   # Linux
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
  cargo build --release --target x86_64-pc-windows-gnu  # Windows exe
target/release/casio-unlocked selftest                  # offline: mock calculator, no device needed
tools/make-dist.sh                                      # both builds, both selftests (wine), dist/
```

`vendor/gpui` is gpui 0.2.2 with one change: its Windows shaders are compiled at run time (D3DCompile), so the
exe builds without fxc.exe. `vendor/xattr` fixes a libc constant. Both keep their own licences (Apache-2.0,
MIT).

Optional build-time settings (environment):

- `CU_LOG_HOOK`: a URL the app posts its log to after each step, so failures can be fixed. Unset: it sends
  nothing. Not in this repository.

At run time, `CU_NO_UPDATE=1` turns off the update check.

## Layout

- `src/main.rs`: start-up, the `selftest` command, the root helper on Linux.
- `src/proto.rs`: CASIO's OS Update protocol (packets, sequence, a mock calculator for the selftest).
- `src/device.rs`, `src/job.rs`: the flash job and its retries; Linux runs it as root through pkexec, over SG_IO
  (`src/sg.rs`); Windows over SCSI pass-through (`src/spt.rs`).
- `src/payload.rs`: the packed files, their SHA-256 check, which OS image fits which model, the app list.
- `src/storage.rs`, `src/storage_win.rs`, `src/apps.rs`: USB Flash mode: the drive, free space, copy, eject.
- `src/link.rs`, `src/usbfs.rs`, `src/lz.rs`: Update CG100+ over CG100+'s own USB link (Linux).
- `src/update.rs`: the app's own update (`latest.json`, SHA-256 check, swap, restart).
- `src/selftest.rs`: every job against the mock calculator, plus the OS images' CASIO checksums.
- `src/ui.rs`: the window. `src/log.rs`: `casio-unlocked.log`.
- `tools/`: `make-dist.sh` (both builds and selftests), `pack-payload.sh`, `stub-payload.sh`, `mkpatch.py` (the
  stock-OS patch), `release.sh`, `export-public.sh` (how this repo is made from the private tree),
  `payload-from-release.py` (local `payload/` from a released binary).
- `tools/copy-to-calc.sh`, `tools/calc-drop.py` (+ `calc-drop-root.sh`): copy add-ins and games to the
  calculator in USB Flash mode on Linux PCs that don't mount it by themselves (see below).

## Copying files on Linux without the app

Some calculators and Linux PCs don't mount the drive on their own: the calculator's storage answers errors to
large USB transfers, the first read fails, and it drops off USB after about 30 s. These tools mount it at once with
small transfers (16 KiB), copy, read each file back from the drive, and unmount:

```sh
tools/copy-to-calc.sh ref/apps/CGOS.g3a        # copy files (asks for your password, then: plug in, USB Flash)
tools/copy-to-calc.sh --mount                  # mount at /mnt/casio and leave it there
tools/copy-to-calc.sh --unmount                # before unplugging
python3 tools/calc-drop.py                     # a small window: drop .g3a / .gb / .gbc / .nes files on it
```

`calc-drop.py` needs GTK 3 for Python (`python-gobject`); it gives games short names (`monjeu.gbc`) and asks for
the password once per copy (pkexec).

## Contributing

Read `AGENTS.md` first. This repo is exported from a private tree that holds the payload, so pull requests are
ported over by hand: keep each one small and about one thing, and say what was run on a real calculator.

## Credits

This would not exist without [Planète Casio](https://www.planet-casio.com/Fr/).

- [gint](https://git.planet-casio.com/Lephenixnoir/gint) and the [fxSDK](https://git.planet-casio.com/Lephenixnoir/fxsdk) by Lephenixnoir.
- [CGDoom](https://www.planet-casio.com/Fr/forums/topic16905-1-cgdoom-10-doom-finalement-porte-sur-graph-90e.html) by MPoupe and Lephenixnoir, from id Software's DOOM.
- [Duet](https://www.planet-casio.com/Fr/programmes/programme4173-1-duet-yatis-lephe-jeux-add-ins.html) by Yatis and Lephenixnoir.
- [Maverick Bird](https://www.planet-casio.com/Fr/programmes/programme4268-1-maverick-bird-lephenixnoir-jeux-add-ins.html) by Lephenixnoir, after Terry Cavanagh.
- [Momento](https://www.planet-casio.com/Fr/programmes/programme4154-1-momento-kikoodx-jeux-actionsport.html), [Dumb Clicker Goto Edition](https://www.planet-casio.com/Fr/programmes/programme4137-1-dumb-clicker-goto-edition-kikoodx-jeux-add-ins.html) and [ProtoMine](https://www.planet-casio.com/Fr/programmes/programme4157-1-protomine-kikoodx-jeux-add-ins.html) by KikooDX.
- Bad Apple!! by ZUN and Alstroemeria Records, video by Anira.
- [NESizm](https://github.com/tswilliamson/nesizm) and [Prizoop](https://github.com/tswilliamson/prizoop) by Tim Williamson (MIT), CG100 ports by xamero.
- [Abyss](https://github.com/TheoPetreanu/abyss-cg100) by ~TanksForDying (GPL-2.0-or-later), after Krillion. ABYSS.DAT is CC BY-SA 4.0, with word frequencies from [wordfreq](https://github.com/rspeer/wordfreq) by Robyn Speer and words from [SCOWL](http://wordlist.aspell.net/).

The other CG100 ports, CG100+, Pips and the Bad Apple player are by Casio Unlocked. The originals and their authors are on
Planète Casio.

## Licence

LGPL-3.0-or-later: see `LICENSE` (the GNU Lesser General Public License v3) and `COPYING` (the GNU General
Public License v3 it builds on). The payload files are not covered by it.

Not affiliated with CASIO. Jailbreaking can leave a calculator needing a reflash; use at your own risk.
If you have an exam, it's your responsibility to remove the jailbreak with Restore stock OS first.

Questions or a failed flash? Ask in the [Discord](https://discord.gg/RHapgDBtj7). The downloads send their log to us
after each step by themselves, so there's no need to post it.
