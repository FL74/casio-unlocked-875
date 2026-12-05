# Casio Unlocked installer

[![Discord](https://img.shields.io/badge/Discord-Join%20Casio%20Unlocked-5865F2?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/RHapgDBtj7)
[![Download](https://img.shields.io/badge/Download-casio--unlocked.pages.dev-ff1a08?style=for-the-badge)](https://casio-unlocked.pages.dev/)

**Help, bug reports and new apps: [join the Discord](https://discord.gg/RHapgDBtj7)** or the
[Planète Casio thread](https://www.planet-casio.com/Fr/forums/topic19785-1-casio-unlocked-jailbreak-de-la-fx-cg100-graph-math-windows-et-linux.html).

The desktop app that jailbreaks the CASIO fx-CG100 / Graph Math+ (model 876 on any OS, model 875 on
02.00.0202 or 02.00.2202): it writes the OS with the add-in menu hook, copies the menu and apps over USB,
puts CASIO's own OS back for exams, and updates CG100+. One Rust binary per platform (Windows 10/11 x64 and
Linux x86_64), with a [GPUI](https://www.gpui.rs) window.

**Downloads** (ready to run, with everything inside): https://casio-unlocked.pages.dev/

- Windows: https://casio-unlocked.pages.dev/dl/casio-unlocked-windows.zip
- Linux: https://casio-unlocked.pages.dev/dl/casio-unlocked-linux-x86_64.tar.xz

Each GitHub release here holds only `latest.json`, which the app reads on start to offer a newer version
(the builds themselves are on the site above).

## The payload is not in this repository

The app carries its files inside the binary, in `payload/`: CASIO's OS images (with and without the hook),
CASIO's flasher, the add-in menu, and the apps it offers (CG100+, CGDoom with the DOOM shareware WAD, Bad Apple
and others, each under its own authors' terms). None of that is ours to publish as source, so **`payload/` is
left out here**, and the source does not build without it.

To supply it, put the inputs under `ref/` at the paths `tools/pack-payload.sh` names (the OS images, the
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

- `src/proto.rs`: CASIO's OS Update protocol (packets, sequence, a mock calculator for the selftest).
- `src/job.rs`, `src/device.rs`: the flash job; Linux runs it as root through pkexec, over SG_IO
  (`src/sg.rs`); Windows over SCSI pass-through (`src/spt.rs`).
- `src/storage.rs`, `src/storage_win.rs`, `src/apps.rs`: USB Flash mode: the drive, free space, copy, eject.
- `src/link.rs`, `src/usbfs.rs`, `src/lz.rs`: Update CG100+ over CG100+'s own USB link (Linux).
- `src/update.rs`: the app's own update (`latest.json`, SHA-256 check, swap, restart).
- `src/ui.rs`: the window. `src/log.rs`: `casio-unlocked.log`.
- `tools/`: `make-dist.sh`, `pack-payload.sh`, `mkpatch.py` (the stock-OS patch), `release.sh`.

## Credits

This would not exist without [Planète Casio](https://www.planet-casio.com/Fr/).

- [MPM](https://git.planet-casio.com/PlaneteCasio/mpm), the add-in menu everything here rests on.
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

Not affiliated with CASIO. Jailbreaking can leave a calculator needing a reflash; use at your own risk, and
put the stock OS back before exams.

Questions or a failed flash? Ask in the [Discord](https://discord.gg/RHapgDBtj7) and post your `casio-unlocked.log`.
