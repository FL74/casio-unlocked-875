//! Offline selftest. Mirrors `cg100_restore.py selftest` and adds the installer's own paths.
//! Prints a SHA-256 of every packet stream so tools/selftest-parity.sh can compare with Python byte for byte.

use crate::apps;
use crate::job::{self, Msg, Why};
use crate::payload::{self, Action, Kit};
use crate::proto::*;
use sha2::{Digest, Sha256};

fn hexsum(d: &[u8]) -> String {
    Sha256::digest(d).iter().map(|b| format!("{b:02x}")).collect()
}

/// Jailbreak images, then the stock images Restore writes. Same order as tools/py_packets.py.
const IMAGES: [&str; 4] = ["os-2.00-cu-875.bin", "os-2.20-cu-876.bin", "os-2.00-stock-875.bin", "os-2.20-stock-876.bin"];

/// CASIO's OS checksum (CG100-KNOWLEDGE 18/19): (stored, computed).
fn os_checksum(img: &[u8]) -> (u32, u32) {
    let sum = |r: std::ops::Range<usize>| img[r].iter().fold(0u32, |a, &b| a.wrapping_add(b as u32));
    let k = if &img[VER_IN_IMAGE..VER_IN_IMAGE + 10] == b"02.00.0000" { 0x2FD0 } else { 0x0FF0 };
    let got = sum(0x20000..0xB20000).wrapping_add(sum(0xB5FEF0..0xB5FFF8)).wrapping_add(k);
    (u32::from_be_bytes(img[0xB5FFF8..0xB5FFFC].try_into().unwrap()), got)
}

pub fn run(capture: Option<&str>, dump_dir: Option<&str>) -> i32 {
    let mut ok = true;
    let mut check = |name: &str, cond: bool, detail: String| {
        ok &= cond;
        println!("{:<56} {} {}", name, if cond { "ok" } else { "FAIL" }, detail);
    };

    for (va, text) in [
        (0x18u8, "00070"),
        (0x01, "4F056"),
        (0x06, "0306D"),
        (0x01, "0A05F"),
        (0x15, "0406C"),
        (0x01, "07069"),
        (0x01, "0106F"),
    ] {
        let st = u8::from_str_radix(&text[..2], 16).unwrap();
        let mut want = vec![va];
        want.extend(text.as_bytes());
        check(&format!("template {va:02X} {text}"), simple(va, st) == want, String::new());
    }
    let all: Vec<u8> = (0..3).flat_map(|_| 0u8..=255).collect();
    check("escape round trip", unescape(&escape(&all)).unwrap() == all, String::new());

    let flasher = payload::get("flasher-bfd.bin").expect("flasher");
    check("flasher payload intact", flasher.len() == FLASHER_SIZE, String::new());
    let quiet = &mut |_e: Event| {};

    // --- every OS image: CASIO's checksum at 0xB5FFF8 holds (the calc stays in OS Update mode otherwise),
    // and each stock image differs from its jailbreak image only in the hook (+ that checksum).
    for name in IMAGES {
        let img = payload::get(name).expect("image");
        let (want, got) = os_checksum(&img);
        check(&format!("{name}: OS checksum {got:08X}"), want == got, String::new());
    }
    // Model 875 on 02.20: the 876 kit's 02.20 images with only the model ID changed. It sits outside CASIO's
    // checksum, and the calc's own ID replaces it before any write.
    for (n875, n876) in [("os-2.20-cu-875.bin", "os-2.20-cu-876.bin"), ("os-2.20-stock-875.bin", "os-2.20-stock-876.bin")] {
        let (a, b) = (payload::get(n875).expect("image"), payload::get(n876).expect("image"));
        let (want, got) = os_checksum(&a);
        check(&format!("{n875}: OS checksum {got:08X}"), want == got, String::new());
        let id = ID_IN_IMAGE..ID_IN_IMAGE + 6;
        let only_id = a.len() == b.len() && a.iter().zip(&b).enumerate().all(|(i, (x, y))| x == y || id.contains(&i));
        check(&format!("{n875}: = {n876} but model ID 875"), only_id && &a[ID_IN_IMAGE..ID_IN_IMAGE + 3] == b"875", String::new());
    }
    for k in Kit::ALL {
        let (jb, st) = (payload::get(k.image()).unwrap(), payload::get(k.stock_image().unwrap()).unwrap());
        let diff: Vec<usize> = (0..OS_END).filter(|&i| jb[i] != st[i]).collect();
        let hook_only = !diff.is_empty() && diff.iter().all(|&i| i >= 0x330000 && i < 0x3B0000 || i >= 0xB00000 && i < 0xB00400 || (0xB5FFF8..0xB5FFFC).contains(&i));
        check(&format!("{}: differs from jailbreak only in the hook", k.stock_image().unwrap()), hook_only, format!("{} bytes", diff.len()));
    }

    // --- Python parity: same setup as cg100_restore.py's selftest, once per built-in image
    // (both jailbreak images, then both stock images for Restore).
    let mut first_writes: Option<Vec<Vec<u8>>> = None;
    for name in IMAGES {
        let mut img = payload::get(name).expect("image");
        let id: Vec<u8> = img[ID_IN_IMAGE..ID_IN_IMAGE + 6].to_vec();
        img[ID_IN_BOOT..ID_IN_BOOT + 6].copy_from_slice(&id);
        let mut before = img.clone();
        before[OS_START..OS_END].fill(0xFF);
        let mut mock = MockCalc::new(before, b"02.00.0212", &[1, 777]);
        let src = img.clone();
        let mut choose = |ver: Option<&str>, boot: &[u8], ev: &mut dyn FnMut(Event)| {
            let mut i = src.clone();
            check_before_write(&mut i, boot, ver, &CheckOpts::default(), ev)?;
            Ok(i)
        };
        let r = super::proto::run(&mut mock, Stage::Write, &flasher, &mut choose, quiet);
        let boot = r.as_ref().ok().and_then(|(_, b)| b.clone());
        check(&format!("{name}: run ok"), r.is_ok(), r.as_ref().err().map(|e| e.to_string()).unwrap_or_default());
        check(&format!("{name}: flasher arrived intact"), mock.upload == flasher, String::new());
        check(&format!("{name}: readback equals bootcode"), boot.as_deref() == Some(&img[..BOOT_READ]), String::new());
        check(&format!("{name}: verify command accepted"), mock.verified, String::new());
        check(&format!("{name}: flash now equals image"), mock.flash == img, String::new());
        check(&format!("{name}: ends with terminate"), mock.writes.last() == Some(&term_ok()), String::new());
        let fr = framed(&mock.writes);
        println!("PACKETS {name} {} {}", mock.writes.len(), hexsum(&fr));
        if let Some(d) = dump_dir {
            std::fs::write(format!("{d}/rust-{name}.packets"), &fr).expect("dump");
        }
        if first_writes.is_none() {
            first_writes = Some(mock.writes.clone());
        }
    }

    // --- foreign bootcode refused before any write (Python selftest's last mock check)
    {
        let img = payload::get("os-2.00-cu-875.bin").unwrap();
        let mut before = img.clone();
        before[OS_START..OS_END].fill(0xFF);
        let mut bad = MockCalc::new(before, b"02.00.0212", &[]);
        let mut wrong = img.clone();
        wrong[0x1234] ^= 0xFF;
        let mut choose = |ver: Option<&str>, boot: &[u8], ev: &mut dyn FnMut(Event)| {
            let mut i = wrong.clone();
            check_before_write(&mut i, boot, ver, &CheckOpts::default(), ev)?;
            Ok(i)
        };
        let r = super::proto::run(&mut bad, Stage::Write, &flasher, &mut choose, quiet);
        check("mock: foreign bootcode refused before any write", r.is_err() && !bad.written && !bad.has_wr(), String::new());
        check("mock: refusal ends with 18 0406C", bad.writes.last() == Some(&term_err()), String::new());
    }

    // --- the installer's own job, on realistic calcs (their bootcode is not the image's)
    let calc = |model: &[u8; 6], ver: &[u8]| {
        let mut flash = vec![0xFFu8; OS_END];
        flash[..BOOT_READ].fill(0x5A);
        flash[ID_IN_BOOT..ID_IN_BOOT + 6].copy_from_slice(model);
        MockCalc::new(flash, ver, &[1, 2000])
    };
    let collect_as = |mock: &mut MockCalc, a: Action| {
        let mut msgs = vec![];
        job::flash(mock, a, &mut |m| msgs.push(m));
        msgs
    };
    let collect = |mock: &mut MockCalc| collect_as(mock, Action::Jailbreak);
    {
        let mut m = calc(b"876\0\0\xAA", b"02.00.0212");
        let msgs = collect(&mut m);
        let img = payload::get(Kit::M876.image()).unwrap();
        let id_ok = &m.flash[ID_IN_IMAGE..ID_IN_IMAGE + 6] == b"876\0\0\xAA";
        let os_ok = m.flash[OS_START..ID_IN_IMAGE] == img[OS_START..ID_IN_IMAGE]
            && m.flash[ID_IN_IMAGE + 6..OS_END] == img[ID_IN_IMAGE + 6..OS_END];
        check("job: 876 on 02.00.0212 -> 02.20 876 image", msgs.last() == Some(&Msg::Done(Action::Jailbreak, Kit::M876)), format!("{:?}", msgs.last()));
        check("job: calc's ID copied in, rest of image exact", id_ok && os_ok && m.verified, String::new());
        let mut boot_area = vec![0xFFu8; OS_START];
        boot_area[..BOOT_READ].fill(0x5A);
        boot_area[ID_IN_BOOT..ID_IN_BOOT + 6].copy_from_slice(b"876\0\0\xAA");
        check("job: bootcode area never written", m.flash[..OS_START] == boot_area[..], String::new());
        let lines_ok = msgs.iter().all(|x| Msg::parse(&x.line()).as_ref() == Some(x));
        check("job: helper lines round trip", lines_ok, String::new());
    }
    {
        let mut m = calc(b"876\0\0\xAA", b"02.20.0202");
        let msgs = collect(&mut m);
        check("job: 876 on 02.20.0202 -> 02.20 876 image", msgs.last() == Some(&Msg::Done(Action::Jailbreak, Kit::M876)), String::new());
    }
    {
        // An earlier try left CASIO's flasher running: skip the upload, read back, write as usual.
        let mut m = calc(b"876\0\0\xAA", b"02.20.0202");
        m.flasher_running = true;
        let msgs = collect(&mut m);
        check("job: flasher already running -> no upload, 876 image written",
              msgs.last() == Some(&Msg::Done(Action::Jailbreak, Kit::M876)) && m.upload.is_empty() && m.verified,
              format!("{:?}", msgs.last()));
    }
    for v in [&b"02.00.0202"[..], b"02.00.2202"] {
        let mut m = calc(b"875\0\0U", v);
        let msgs = collect(&mut m);
        check(&format!("job: 875 on {} -> 02.00 875 image", String::from_utf8_lossy(v)),
              msgs.last() == Some(&Msg::Done(Action::Jailbreak, Kit::M875)) && &m.flash[ID_IN_IMAGE..ID_IN_IMAGE + 6] == b"875\0\0U", String::new());
    }
    for (model, v) in [(b"875\0\0U", &b"02.10.0202"[..]), (b"875\0\0U", b"02.00.0212"), (b"875\0\0U", b"02.20.0202"), (b"877\0\0U", b"02.00.0202"), (b"XYZ\0\0U", b"02.00.0202")] {
        let mut m = calc(model, v);
        let msgs = collect(&mut m);
        let refused = matches!(msgs.last(), Some(Msg::Failed(Why::Refused, _)));
        check(&format!("job: {} on {} refused, nothing written", String::from_utf8_lossy(&model[..3]), String::from_utf8_lossy(v)),
              refused && !m.has_wr() && m.writes.last() == Some(&term_err()),
              match msgs.last() { Some(Msg::Failed(_, s)) => s.clone(), _ => String::new() });
    }
    {
        let mut m = calc(b"876\0\0\xAA", b"02.00.0212");
        m.os_error = true;
        let msgs = collect(&mut m);
        check("job: OS ERROR screen recognised", matches!(msgs.last(), Some(Msg::Failed(Why::OsError, _))), String::new());
    }
    {
        let mut m = calc(b"876\0\0\xAA", b"02.00.0212");
        m.unplug_after = Some(1065);
        let msgs = collect(&mut m);
        let cut = matches!(msgs.last(), Some(Msg::Failed(Why::CutOff, s)) if s.starts_with("36%"));
        check("job: cable pulled mid-write -> cut off at 36%", cut, format!("{:?}", msgs.last()));
    }

    // --- Restore stock OS: same rule, same protocol, CASIO's own image with the calc's ID
    let exact = |flash: &[u8], img: &[u8], id: &[u8]| {
        flash[OS_START..ID_IN_IMAGE] == img[OS_START..ID_IN_IMAGE]
            && flash[ID_IN_IMAGE..ID_IN_IMAGE + 6] == *id
            && flash[ID_IN_IMAGE + 6..OS_END] == img[ID_IN_IMAGE + 6..OS_END]
    };
    let boot_untouched = |flash: &[u8], id: &[u8]| {
        let mut b = vec![0xFFu8; OS_START];
        b[..BOOT_READ].fill(0x5A);
        b[ID_IN_BOOT..ID_IN_BOOT + 6].copy_from_slice(id);
        flash[..OS_START] == b[..]
    };
    {
        // Model 875 that CASIO's update took to 02.20: CASIO's 02.20 + hook, never a downgrade to 02.00. The
        // calc's ID differs from the image's on purpose: the calc's own ID must be what lands.
        let id = b"875\0\0\xAA";
        let mut m = calc(id, b"02.20.2202");
        let msgs = collect(&mut m);
        let img876 = payload::get(Kit::M876.image()).unwrap();
        check("job: 875 on 02.20.2202 -> 02.20 image, not 02.00", msgs.last() == Some(&Msg::Done(Action::Jailbreak, Kit::M875Os220)), format!("{:?}", msgs.last()));
        check("job: 875 on 02.20.2202: 876 kit's 02.20 + calc's ID", exact(&m.flash, &img876, id) && m.verified && boot_untouched(&m.flash, id), String::new());
        check("job: 875 on 02.20.2202: helper lines round trip", msgs.iter().all(|x| Msg::parse(&x.line()).as_ref() == Some(x)), String::new());
        let kits_ok = Kit::ALL.iter().all(|&k| Kit::from_image(k.image()) == Some(k) && Kit::from_image(k.stock_image().unwrap()) == Some(k) && Kit::from_tag(k.tag()) == k);
        check("kit: told apart by image name and helper tag", kits_ok, String::new());
    }
    for (kit, id, ver) in [(Kit::M876, &b"876\0\0\xAA"[..], &b"02.20.0202"[..]), (Kit::M875, b"875\0\0U", b"02.00.0202"), (Kit::M875Os220, b"875\0\0U", b"02.20.2202")] {
        let tag = format!("{} on {}", kit.model(), String::from_utf8_lossy(ver));
        let (jb, st) = (payload::get(kit.image()).unwrap(), payload::get(kit.stock_image().unwrap()).unwrap());
        // jailbreak, then restore, then jailbreak again, on one mock calc (the hardware test order)
        let mut m = calc(id.try_into().unwrap(), ver);
        let a = collect(&mut m);
        let mut m2 = MockCalc::new(m.flash.clone(), ver, &[1, 2000]);
        let b = collect_as(&mut m2, Action::Restore);
        check(&format!("restore: {tag} -> stock {}", kit.os_label()), a.last() == Some(&Msg::Done(Action::Jailbreak, kit)) && b.last() == Some(&Msg::Done(Action::Restore, kit)), format!("{:?}", b.last()));
        check(&format!("restore: {tag}: flash is CASIO's OS + calc's ID"), exact(&m2.flash, &st, id) && m2.verified, String::new());
        check(&format!("restore: {tag}: hook gone, bootcode never written"), m2.flash[0xB00000..0xB00400].iter().all(|&x| x == 0xFF) && boot_untouched(&m2.flash, id), String::new());
        let img_line = b.iter().find_map(|x| match x { Msg::Ev(Event::Image(i)) => Some(i.clone()), _ => None });
        check(&format!("restore: {tag}: says which image"), img_line.as_deref() == kit.stock_image(), format!("{img_line:?}"));
        check(&format!("restore: {tag}: helper lines round trip"), b.iter().all(|x| Msg::parse(&x.line()).as_ref() == Some(x)), String::new());
        let mut m3 = MockCalc::new(m2.flash.clone(), ver, &[1, 2000]);
        let c = collect(&mut m3);
        check(&format!("restore: {tag}: jailbreak again works"), c.last() == Some(&Msg::Done(Action::Jailbreak, kit)) && exact(&m3.flash, &jb, id), String::new());
    }
    {
        let mut m = calc(b"875\0\0U", b"02.00.2202");
        let msgs = collect_as(&mut m, Action::Restore);
        check("restore: 875 on 02.00.2202 -> stock 02.00", msgs.last() == Some(&Msg::Done(Action::Restore, Kit::M875)), String::new());
        let mut m = calc(b"876\0\0\xAA", b"02.00.0212");
        let msgs = collect_as(&mut m, Action::Restore);
        check("restore: 876 on 02.00.0212 -> stock 02.20", msgs.last() == Some(&Msg::Done(Action::Restore, Kit::M876)), String::new());
    }
    for (model, v) in [(b"875\0\0U", &b"02.10.0202"[..]), (b"875\0\0U", b"02.00.0212"), (b"875\0\0U", b"02.20.0202"), (b"877\0\0U", b"02.00.0202"), (b"XYZ\0\0U", b"02.00.0202")] {
        let mut m = calc(model, v);
        let msgs = collect_as(&mut m, Action::Restore);
        let refused = matches!(msgs.last(), Some(Msg::Failed(Why::Refused, s)) if s.contains("bugs channel"));
        check(&format!("restore: {} on {} refused, nothing written", String::from_utf8_lossy(&model[..3]), String::from_utf8_lossy(v)),
              refused && !m.has_wr() && m.writes.last() == Some(&term_err()), String::new());
    }
    {
        let mut m = calc(b"876\0\0\xAA", b"02.20.0202");
        m.unplug_after = Some(1065);
        let msgs = collect_as(&mut m, Action::Restore);
        let cut = matches!(msgs.last(), Some(Msg::Failed(Why::CutOff, s)) if s.starts_with("36%"));
        check("restore: cable pulled mid-write -> cut off at 36%", cut, format!("{:?}", msgs.last()));
    }
    check("restore: no unproven image is offered", [Kit::M876, Kit::M875].iter().all(|k| k.image_for(Action::Restore).is_ok_and(|n| n.contains("stock"))), String::new());

    apps_checks(&mut check);
    update_checks(&mut check);
    selfupdate_checks(&mut check);
    // For tools/lz-parity.sh: CG100+ as packed for the cable, to compare with cg100-remote's lzpack.py.
    if let Some(d) = dump_dir {
        std::fs::write(format!("{d}/rust-CGOS.g3a.lz"), crate::lz::pack(&payload::get("CGOS.g3a").unwrap())).expect("dump");
    }

    // --- Wine capture of the official app (step A), length + first 256 bytes of each write
    if let (Some(path), Some(mine)) = (capture, first_writes) {
        match std::fs::read_to_string(path) {
            Ok(text) => {
                let cap: Vec<(usize, Vec<u8>)> = text
                    .lines()
                    .filter_map(|l| {
                        let rest = l.strip_prefix("WriteData len=")?;
                        let (n, h) = rest.split_once(' ')?;
                        let h: String = h.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
                        let h = &h[..h.len() & !1];
                        let bytes = (0..h.len() / 2).map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap()).collect();
                        Some((n.parse().ok()?, bytes))
                    })
                    .collect();
                let n = cap.len().saturating_sub(1); // its last write is the error terminate
                let same = (0..n).all(|i| mine[i].len() == cap[i].0 && mine[i].starts_with(&cap[i].1));
                check(&format!("matches Wine capture ({n} writes, length + first 256 B)"), n > 0 && same, String::new());
            }
            Err(_) => println!("no capture at {path}, skipped"),
        }
    }

    println!("SELFTEST {}", if ok { "PASSED" } else { "FAILED" });
    if ok { 0 } else { 1 }
}

/// The Apps step on a plain folder standing in for the calc's drive.
fn apps_checks(check: &mut dyn FnMut(&str, bool, String)) {
    use crate::payload::{APPS, CG100P_CFG, Menu, menu_kind};
    use std::fs;

    for a in APPS {
        for f in a.files {
            let d = payload::get(f);
            check(&format!("apps: {f} unpacks, SHA-256 ok, size listed"), d.as_ref().is_ok_and(|d| d.len() as u64 == payload::size(f)), format!("{} B", payload::size(f)));
        }
    }
    check("apps: CG100+ first, the only default pick", APPS[0].files == ["CGOS.g3a"] && apps::default_picks(true) == (0..APPS.len()).map(|i| i == 0).collect::<Vec<_>>(), String::new());
    check("apps: nothing picked where apps can't run", apps::default_picks(false).iter().all(|p| !p), String::new());
    let m876 = payload::get("menu-876.bin").unwrap();
    let m875 = payload::get("menu-875.bin").unwrap();
    check("apps: menu read from mpm.bin (none / 1.1), 875 gets the same menu", menu_kind(None) == Menu::Missing && menu_kind(Some(&m876)) == Menu::Ok && m875 == m876, String::new());
    let old = b"an old add-in menu".to_vec();
    check("apps: Add apps copies no menu", apps::plan(None, &apps::default_picks(true)) == [("CGOS.g3a", "CGOS.g3a")], String::new());
    check("apps: 875 gets only its menu", apps::plan(Some(Kit::M875.menu_bin()), &apps::default_picks(Kit::M875.apps_supported())) == [("menu-875.bin", "mpm.bin")], String::new());

    let base = std::env::temp_dir().join(format!("cu-selftest-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let cfg = b"CG100+ settings from the user".to_vec();
    let save = b"someone's save".to_vec();

    // Jailbreak path on a drive with the 875 menu, CG100+'s settings and a save file: everything lands.
    let drive = base.join("full");
    fs::create_dir_all(&drive).unwrap();
    fs::write(drive.join(CG100P_CFG), &cfg).unwrap();
    fs::write(drive.join("Maverick.sav"), &save).unwrap();
    fs::write(drive.join("mpm.bin"), &old).unwrap();
    fs::write(drive.join("CGOS.g3a"), b"an older CG100+").unwrap();
    let all = vec![true; APPS.len()];
    let plan = apps::plan(Some("menu-876.bin"), &all);
    let look = apps::look(&drive, 10_000_000);
    check("apps: fake drive: unknown menu seen", look.menu == Menu::Ok && look.menu_is.is_none(), String::new());
    let files: Vec<_> = plan.iter().map(|&(s, d)| crate::storage::Copy { name: d.into(), data: payload::get(s).unwrap() }).collect();
    let exact = crate::storage::bytes_needed(&drive, &files);
    check("apps: space from sizes = space from bytes", look.need(&plan) == exact, format!("{exact} B"));
    let r = apps::install(&drive, 10_000_000, &plan, &mut |_, _| {});
    check("apps: copy into fake drive", r.is_ok(), format!("{r:?}"));
    let landed = plan.iter().all(|&(s, d)| fs::read(drive.join(d)).ok() == payload::get(s).ok());
    check(&format!("apps: all {} files landed byte for byte", plan.len()), landed, String::new());
    check("apps: CG100P.CFG survives", fs::read(drive.join(CG100P_CFG)).ok() == Some(cfg.clone()), String::new());
    check("apps: other files survive, old menu kept as mpm.bin.bak", fs::read(drive.join("Maverick.sav")).ok() == Some(save) && fs::read(drive.join("mpm.bin.bak")).ok() == Some(old), String::new());
    let again = apps::look(&drive, 0);
    check("apps: second look: all installed, needs 0", (0..APPS.len()).all(|i| again.installed(i)) && again.need(&plan) == 0, String::new());
    check("apps: copying again with 0 free is fine (nothing to write)", apps::install(&drive, 0, &plan, &mut |_, _| {}).is_ok() && fs::read(drive.join(CG100P_CFG)).ok() == Some(cfg.clone()), String::new());

    // Add apps on a nearly full drive: refused before anything is written.
    let drive = base.join("small");
    fs::create_dir_all(&drive).unwrap();
    fs::write(drive.join(CG100P_CFG), &cfg).unwrap();
    fs::write(drive.join("mpm.bin"), &m876).unwrap();
    let plan = apps::plan(None, &all);
    let free = 1_000_000;
    let look = apps::look(&drive, free);
    check("apps: space check refuses before Copy", look.need(&plan) > free, format!("needs {} B, {free} free", look.need(&plan)));
    let r = apps::install(&drive, free, &plan, &mut |_, _| {});
    let names: Vec<_> = fs::read_dir(&drive).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    check("apps: copy refuses too, nothing written", matches!(r, Err(apps::Fail::NoSpace { .. })) && names.len() == 2 && fs::read(drive.join(CG100P_CFG)).ok() == Some(cfg), format!("{names:?}"));
    let one = apps::plan(None, &apps::default_picks(true));
    // The drive above: CG100+ fits in its clusters + 100 KB, all apps don't (CG100+ grows with every build).
    let free = crate::storage::extra("CGOS.g3a", payload::size("CGOS.g3a"), None) + 100_000;
    let look = apps::look(&drive, free);
    check("apps: CG100+ alone fits where all apps don't", look.need(&plan) > free && look.need(&one) <= free && apps::install(&drive, free, &one, &mut |_, _| {}).is_ok(), format!("{free} B free"));

    let _ = fs::remove_dir_all(&base);
}

/// Update CG100+: the LZ packer against the calculator's unpacker, the cable upload against a simulated
/// CG100+ (lib/remote.c on a virtual clock), USB modes, the helper's lines, and USB Flash on fake drives.
fn update_checks(check: &mut dyn FnMut(&str, bool, String)) {
    use crate::device::{Usb, classify};
    use crate::link::{self, Behave, MockAddin, UpEv, UpFail, UpMsg};
    use crate::lz;
    use crate::payload::CG100P_CFG;
    use std::fs;

    let raw = payload::get("CGOS.g3a").unwrap();
    let packed = lz::pack(&raw);
    check("update: CG100+ packs and unpacks as the calculator would", lz::unpack(&packed, raw.len()).as_deref() == Ok(&raw[..]), format!("{} B -> {} B", raw.len(), packed.len()));
    let mut seed = 12345u32;
    let mut noise = |n: usize| -> Vec<u8> {
        (0..n).map(|_| { seed = seed.wrapping_mul(1103515245).wrapping_add(12345); (seed >> 16) as u8 }).collect()
    };
    let mut mixed = noise(5000);
    mixed.extend(vec![7u8; 70_000]);
    mixed.extend(noise(300));
    mixed.extend_from_slice(&raw[..40_000]);
    let cases: Vec<Vec<u8>> = vec![vec![], vec![1], vec![0; 32768], vec![0; 32769], noise(70_000), mixed];
    check("update: LZ round trip on edge cases (empty, runs, noise, block edges)", cases.iter().all(|c| lz::unpack(&lz::pack(c), c.len()).as_deref() == Ok(&c[..])), String::new());
    check("update: cable takes this CG100+", true, if packed.len() <= link::CAP { format!("{} B of {} packed: cable or USB Flash", packed.len(), link::CAP) } else { format!("{} B packed is over {}: USB Flash only", packed.len(), link::CAP) });

    let run = |b: Behave, data: &[u8]| {
        let mut m = MockAddin::new(b);
        let mut evs = vec![];
        let r = link::put(&mut m, link::NAME, data, &mut |e| evs.push(e));
        (r, m, evs)
    };
    let small = &raw[..raw.len().min(300_000)]; // fits the cap whatever size CG100+ has grown to
    let want = format!("put CGOS.g3a {} 0", small.len());
    let (r, m, evs) = run(Behave { back_after: Some(360), ..Default::default() }, small);
    let order_ok = m.got.first().map(String::as_str) == Some("putstat")
        && m.got.get(1).map(String::as_str) == Some("putb")
        && m.got.iter().filter(|t| *t == "putc").count() == lz::pack(small).len().div_ceil(1024)
        && m.got.iter().rev().take(2).map(String::as_str).collect::<Vec<_>>() == ["putstat", "pute"];
    check("update: cable: sent, saved after 6 min, CG100+ answers put .. 0", r.as_deref() == Ok(want.as_str()) && m.saved.as_deref() == Some(small), format!("{r:?}"));
    check("update: cable: putstat, putb, putc.., pute, putstat", order_ok, format!("{} messages", m.got.len()));
    check("update: cable: saving and back reported", evs.contains(&UpEv::Saving) && evs.iter().any(|e| matches!(e, UpEv::Back(s) if (360..=362).contains(s))), String::new());
    let (r, m, _) = run(Behave { back_after: Some(590), ..Default::default() }, small);
    check("update: cable: back after 9 min 50 s is still in time", r.is_ok() && m.saved.is_some(), format!("{r:?}"));
    let (r, m, _) = run(Behave { back_after: None, ..Default::default() }, small);
    check("update: cable: never back -> timeout at 10 min", matches!(r, Err(UpFail::Timeout(s)) if (600..=605).contains(&s)), format!("{r:?}, {} messages", m.got.len()));
    let (r, m, _) = run(Behave { answers: false, ..Default::default() }, small);
    check("update: cable: no answer -> nothing sent but putstat", r == Err(UpFail::NoAnswer) && m.got.iter().all(|t| t == "putstat"), format!("{:?}", m.got));
    let big = noise(1_000_000);
    let (r, m, _) = run(Behave::default(), &big);
    check("update: cable: over 900 KiB packed -> refused here, nothing sent", matches!(r, Err(UpFail::TooBig(n)) if n > link::CAP) && m.got.is_empty(), format!("{r:?}"));
    let (r, m, _) = run(Behave { refuse: Some("error 2"), ..Default::default() }, small);
    check("update: cable: CG100+ says error -> no part sent", r == Err(UpFail::Refused("error 2".into())) && !m.got.iter().any(|t| t == "putc"), format!("{r:?}"));
    let (r, m, _) = run(Behave { break_at: Some(100_000), ..Default::default() }, small);
    check("update: cable: stops part way -> no pute, nothing saved", matches!(r, Err(UpFail::Broke(_))) && !m.got.iter().any(|t| t == "pute") && m.saved.is_none(), format!("{r:?}"));
    let (r, _, _) = run(Behave { save_rc: -5, ..Default::default() }, small);
    check("update: cable: back but save failed -> not saved", matches!(&r, Err(UpFail::NotSaved(s)) if s.ends_with(" -5")), format!("{r:?}"));
    check("update: only timeout / not saved may have changed the calculator", [UpFail::NoLink, UpFail::NoAnswer, UpFail::TooBig(1), UpFail::Refused("x".into()), UpFail::Broke("x".into()), UpFail::NoAuth].iter().all(|f| f.nothing_changed()) && !UpFail::Timeout(600).nothing_changed() && !UpFail::NotSaved("x".into()).nothing_changed(), String::new());
    check("update: saved_ok wants this name, this size, rc 0", link::saved_ok("put CGOS.g3a 10 0", "CGOS.g3a", 10) && !link::saved_ok("put CGOS.g3a 10 -1", "CGOS.g3a", 10) && !link::saved_ok("put CGOS.g3a 9 0", "CGOS.g3a", 10) && !link::saved_ok("put OTHER.g3a 10 0", "CGOS.g3a", 10) && !link::saved_ok("putstat none", "CGOS.g3a", 10), String::new());

    let msgs = [
        UpMsg::Ev(UpEv::Packed(1054508, 833784)), UpMsg::Ev(UpEv::Asked("put CGOS.g3a 979820 0".into())), UpMsg::Ev(UpEv::Sent(1024, 833784)),
        UpMsg::Ev(UpEv::Saving), UpMsg::Ev(UpEv::Waiting(35)), UpMsg::Ev(UpEv::Back(75)), UpMsg::Done("put CGOS.g3a 1054508 0".into()),
        UpMsg::Failed(UpFail::NoLink), UpMsg::Failed(UpFail::NoAnswer), UpMsg::Failed(UpFail::TooBig(950000)), UpMsg::Failed(UpFail::Refused("error 5".into())),
        UpMsg::Failed(UpFail::Broke("at byte 1024: error 4".into())), UpMsg::Failed(UpFail::Timeout(601)), UpMsg::Failed(UpFail::NotSaved("put CGOS.g3a 1 -5".into())),
        UpMsg::Failed(UpFail::NoAuth), UpMsg::Failed(UpFail::Helper("x y".into())),
    ];
    check("update: helper lines round trip", msgs.iter().all(|m| UpMsg::parse(&m.line()).as_ref() == Some(m)), String::new());
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    check("update: USB modes: OS Update, add-in link (same 6102), USB Flash, none", classify(&s(&["6102"]), false) == Usb::Update && classify(&s(&["6101"]), false) == Usb::Update && classify(&s(&["6102"]), true) == Usb::Link && classify(&s(&["6103"]), false) == Usb::Storage && classify(&[], false) == Usb::None, String::new());

    // --- USB Flash route on fake drives
    check("update: copies CGOS.g3a and nothing else", apps::UPDATE == [("CGOS.g3a", "CGOS.g3a")], String::new());
    let base = std::env::temp_dir().join(format!("cu-selftest-update-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let snapshot = |d: &std::path::Path| -> Vec<(String, Vec<u8>)> {
        let mut v: Vec<_> = fs::read_dir(d).unwrap().flatten().map(|e| (e.file_name().to_string_lossy().into_owned(), fs::read(e.path()).unwrap())).collect();
        v.sort();
        v
    };
    let others = |v: &[(String, Vec<u8>)]| v.iter().filter(|(n, _)| n != "CGOS.g3a").cloned().collect::<Vec<_>>();
    let drive = base.join("full");
    fs::create_dir_all(&drive).unwrap();
    for (n, d) in [(CG100P_CFG, &b"CG100+ settings"[..]), ("CG100P.VAR", b"variables"), ("PUTLAST.TXT", b"put CGOS.g3a 979820 0"), ("mpm.bin", b"a menu"), ("CGDoom.g3a", b"doom"), ("DOOM1.WAD", b"wad"), ("Maverick.sav", b"save"), ("CGOS.g3a", b"an older CG100+")] {
        fs::write(drive.join(n), d).unwrap();
    }
    let before = snapshot(&drive);
    let look = apps::look(&drive, 3_000_000);
    let exact = crate::storage::bytes_needed(&drive, &[crate::storage::Copy { name: "CGOS.g3a".into(), data: raw.clone() }]);
    check("update: space from sizes = space from bytes", look.need(apps::UPDATE) == exact && !look.installed(apps::CGOS), format!("{exact} B"));
    let r = apps::update(&drive, 3_000_000, &mut |_, _| {});
    let after = snapshot(&drive);
    check("update: fake drive: CGOS.g3a replaced byte for byte", r.as_ref().ok() == Some(&apps::Updated::Copied) && fs::read(drive.join("CGOS.g3a")).ok().as_ref() == Some(&raw), format!("{r:?}"));
    check("update: every other file the same (CG100P.CFG, menu, saves), no new file", others(&before) == others(&after) && before.len() == after.len(), format!("{} files", after.len()));
    let t1 = fs::metadata(drive.join("CGOS.g3a")).and_then(|m| m.modified()).ok();
    let r = apps::update(&drive, 0, &mut |_, _| {});
    let t2 = fs::metadata(drive.join("CGOS.g3a")).and_then(|m| m.modified()).ok();
    check("update: again -> already there, nothing written (0 free is fine)", r.as_ref().ok() == Some(&apps::Updated::Same) && t1 == t2 && snapshot(&drive) == after && apps::look(&drive, 0).installed(apps::CGOS), format!("{r:?}"));

    let drive = base.join("fresh");
    fs::create_dir_all(&drive).unwrap();
    fs::write(drive.join(CG100P_CFG), b"settings").unwrap();
    let r = apps::update(&drive, 3_000_000, &mut |_, _| {});
    let names: Vec<String> = snapshot(&drive).into_iter().map(|(n, _)| n).collect();
    check("update: no CG100+ yet -> copied, CG100P.CFG kept", r.is_ok() && names == ["CG100P.CFG", "CGOS.g3a"] && fs::read(drive.join(CG100P_CFG)).ok().as_deref() == Some(&b"settings"[..]), format!("{names:?}"));

    let drive = base.join("tight");
    fs::create_dir_all(&drive).unwrap();
    fs::write(drive.join(CG100P_CFG), b"settings").unwrap();
    fs::write(drive.join("CGOS.g3a"), vec![1u8; 4000]).unwrap();
    let before = snapshot(&drive);
    let need = apps::look(&drive, 0).need(apps::UPDATE);
    let r = apps::update(&drive, need - 1, &mut |_, _| {});
    check("update: one cluster short -> refused, old CG100+ and the rest untouched", matches!(r, Err(apps::Fail::NoSpace { .. })) && snapshot(&drive) == before, format!("needs {need} B more"));
    let r = apps::update(&drive, need, &mut |_, _| {});
    check("update: exactly enough -> copied", r.is_ok() && fs::read(drive.join("CGOS.g3a")).ok().as_ref() == Some(&raw) && fs::read(drive.join(CG100P_CFG)).ok().as_deref() == Some(&b"settings"[..]), String::new());
    let _ = fs::remove_dir_all(&base);
}

/// The app's own update: version compare and latest.json (src/update.rs). No network.
fn selfupdate_checks(check: &mut dyn FnMut(&str, bool, String)) {
    use crate::update::{Json, newer, parse_json, parse_latest, parse_version};
    let cmp = [
        ("0.5.0", "0.4.0", true),
        ("0.4.1", "0.4.0", true),
        ("0.10.0", "0.9.9", true),
        ("1.0", "0.99.99", true),
        ("v0.5.0", "0.4.0", true),
        ("0.4.0", "0.4.0", false),
        ("0.4", "0.4.0", false),
        ("0.4.0.1", "0.4.0", true),
        ("0.3.9", "0.4.0", false),
        ("0.4.0-beta", "0.3.0", false),
        ("", "0.3.0", false),
        ("0..1", "0.0.0", false),
        ("x", "0.0.0", false),
        ("99999999999", "0", false),
    ];
    let bad: Vec<_> = cmp.iter().filter(|(r, l, want)| newer(r, l) != *want).collect();
    check("self-update: version compare (14 cases)", bad.is_empty(), format!("{bad:?}"));
    check(
        "self-update: running version reads as a version",
        parse_version(crate::update::VERSION).is_some(),
        crate::update::VERSION.into(),
    );

    let sum = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";
    let good = format!(
        r#"{{ "version": "0.5.1", "date": "2026-12-01",
  "platforms": {{
    "linux-x86_64":   {{ "url": "https://casio-unlocked.pages.dev/dl/casio-unlocked-linux-x86_64-0.5.1.tar.xz", "sha256": "{sum}", "size": 9756772 }},
    "windows-x86_64": {{ "url": "https://casio-unlocked.pages.dev/dl/casio-unlocked-windows-0.5.1.zip", "sha256": "{}", "size": 9252118 }}
  }}, "notes": "caf\u00e9 \ud83d\udd13 \"q\" \/ é", "extra": [1, -2.5e3, true, false, null, {{}}, []] }}"#,
        sum.to_uppercase()
    );
    let lin = parse_latest(&good, "linux-x86_64");
    check(
        "self-update: latest.json, linux entry",
        lin.as_ref().is_some_and(|l| l.version == "0.5.1"
            && l.url.ends_with("/dl/casio-unlocked-linux-x86_64-0.5.1.tar.xz")
            && l.sha256 == sum
            && l.size == 9_756_772),
        format!("{lin:?}"),
    );
    let win = parse_latest(&good, "windows-x86_64");
    check(
        "self-update: latest.json, windows entry (sha256 lowercased)",
        win.as_ref().is_some_and(|l| l.url.ends_with(".zip") && l.sha256 == sum && l.size == 9_252_118),
        format!("{win:?}"),
    );
    let notes = parse_json(&good).and_then(|j| j.get("notes").cloned());
    check(
        "self-update: JSON strings (escapes, surrogate pair, UTF-8)",
        notes == Some(Json::Str("café 🔓 \"q\" / é".into())),
        format!("{notes:?}"),
    );
    check("self-update: this build's platform key", parse_latest(&good, crate::update::PLATFORM).is_some(), crate::update::PLATFORM.into());
    let swap = |a: &str, b: &str| good.replacen(a, b, 1);
    let rejects = [
        ("no entry for the platform", parse_latest(&good, "mac-arm64")),
        ("http url", parse_latest(&swap("https://casio-unlocked.pages.dev/dl/casio-unlocked-linux", "http://x/linux"), "linux-x86_64")),
        ("short sha256", parse_latest(&swap(&format!("\"{sum}\""), "\"abc\""), "linux-x86_64")),
        ("size 0", parse_latest(&swap("9756772", "0"), "linux-x86_64")),
        ("size 1.5", parse_latest(&swap("9756772", "1.5"), "linux-x86_64")),
        ("size as a string", parse_latest(&swap("9756772", "\"9756772\""), "linux-x86_64")),
        ("size 1 GB", parse_latest(&swap("9756772", "1000000000"), "linux-x86_64")),
        ("bad version", parse_latest(&swap("\"0.5.1\"", "\"latest\""), "linux-x86_64")),
        ("trailing comma", parse_latest(&swap("[]] }", "[],] }"), "linux-x86_64")),
        ("cut short", parse_latest(&good[..good.len() - 3], "linux-x86_64")),
        ("text after", parse_latest(&format!("{good} x"), "linux-x86_64")),
        ("raw newline in a string", parse_latest(&swap("2026-12-01", "2026\n12"), "linux-x86_64")),
        ("an HTML error page", parse_latest("<html>Not Found</html>", "linux-x86_64")),
        ("empty", parse_latest("", "linux-x86_64")),
    ];
    let took: Vec<_> = rejects.iter().filter(|(_, r)| r.is_some()).map(|(n, _)| *n).collect();
    check("self-update: latest.json refused when wrong (14 cases)", took.is_empty(), format!("{took:?}"));
    let deep = "[".repeat(100) + &"]".repeat(100);
    check("self-update: deep nesting refused, no stack overflow", parse_json(&deep).is_none(), String::new());
}
