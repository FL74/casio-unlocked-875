//! Platform glue: which mode the calc is in, and running the flash job with the rights it needs.

use crate::job::{self, Msg, Why};
use crate::link::{self, UpFail, UpMsg};
use crate::log;
use crate::payload::{self, Action};
use crate::proto::{self, Event, Fail, Stage};
use std::sync::mpsc;

#[derive(Clone, Debug, PartialEq)]
pub enum Usb {
    None,
    /// 07cf:6101/6102: OS Update mode (also the flasher and the OS ERROR screen).
    Update,
    /// 07cf:6103: USB Flash (storage) mode.
    Storage,
    /// An add-in built on the CG100+ base (CG100+ itself) is open with the cable in: gint's link, also
    /// 07cf:6102, but with a vendor interface (ff/77) instead of storage.
    Link,
    Other(String),
}

pub fn usb() -> Usb {
    #[cfg(target_os = "linux")]
    let (pids, link) = (crate::sg::casio_products(), crate::usbfs::find().is_some());
    #[cfg(windows)]
    let (pids, link) = (crate::spt::casio_products(), crate::spt::link_present());
    classify(&pids, link)
}

/// Which mode, from the CASIO product IDs on USB and whether one of them is an add-in link.
pub fn classify(pids: &[String], link: bool) -> Usb {
    let pids: Vec<String> = pids.iter().map(|p| p.to_ascii_lowercase()).collect();
    if link {
        Usb::Link
    } else if pids.iter().any(|p| p == "6101" || p == "6102") {
        Usb::Update
    } else if pids.iter().any(|p| p == "6103") {
        Usb::Storage
    } else if let Some(p) = pids.first() {
        Usb::Other(p.clone())
    } else {
        Usb::None
    }
}

fn open_failed(f: Fail) -> Msg {
    match f {
        Fail::Refused(_) => Msg::Failed(Why::WrongMode, f.to_string()),
        _ => Msg::Failed(Why::Before, f.to_string()),
    }
}

#[cfg(target_os = "linux")]
fn open() -> proto::R<crate::sg::SgTransport> {
    crate::sg::SgTransport::open()
}

#[cfg(windows)]
fn open() -> proto::R<crate::spt::SptTransport> {
    crate::spt::SptTransport::open()
}

/// Starts the flash. Messages arrive on the receiver; the last one is Done or Failed.
pub fn start_flash(action: Action) -> mpsc::Receiver<Msg> {
    let (tx, rx) = mpsc::channel();
    #[cfg(windows)]
    std::thread::spawn(move || match open() {
        Ok(mut tr) => job::flash(&mut tr, action, &mut |m| {
            let _ = tx.send(m);
        }),
        Err(f) => {
            let _ = tx.send(open_failed(f));
        }
    });
    #[cfg(target_os = "linux")]
    std::thread::spawn(move || linux_helper(action, tx));
    rx
}

/// Runs `self --helper <arg>` (through pkexec unless `direct`) and hands each stdout line to `on_line`,
/// which returns true for a final result. Returns (got a result, exit status), or Err if it didn't start.
#[cfg(target_os = "linux")]
fn run_helper(arg: &str, direct: bool, on_line: &mut dyn FnMut(&str) -> bool) -> Result<(bool, Option<i32>), String> {
    use std::io::BufRead;
    use std::process::{Command, Stdio};

    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut cmd = if direct {
        Command::new(&exe)
    } else {
        let mut c = Command::new("pkexec");
        c.arg(&exe);
        c
    };
    log::line(&format!("starting the helper for {arg} ({})", if direct { "direct" } else { "pkexec" }));
    cmd.args(["--helper", arg]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("can't start pkexec: {e}"))?;
    if let Some(err) = child.stderr.take() {
        std::thread::spawn(move || {
            for l in std::io::BufReader::new(err).lines().map_while(Result::ok) {
                log::line(&format!("helper stderr: {l}"));
            }
        });
    }
    let mut finished = false;
    for line in std::io::BufReader::new(child.stdout.take().unwrap()).lines().map_while(Result::ok) {
        if let Some(n) = line.strip_prefix("note ") {
            log::line(n);
        } else {
            finished |= on_line(&line);
        }
    }
    let status = child.wait().ok().and_then(|s| s.code());
    log::line(&format!("helper exited: {status:?}"));
    Ok((finished, status))
}

#[cfg(target_os = "linux")]
fn linux_helper(action: Action, tx: mpsc::Sender<Msg>) {
    // Root already, or the sg node is ours (udev rule): no password needed.
    let direct = unsafe { libc::geteuid() } == 0
        || crate::sg::find_calc().is_some_and(|(p, _, _)| {
            let c = std::ffi::CString::new(p).unwrap();
            unsafe { libc::access(c.as_ptr(), libc::R_OK | libc::W_OK) == 0 }
        });
    let mut on_line = |line: &str| {
        if let Some(m) = Msg::parse(line) {
            let end = matches!(m, Msg::Done(..) | Msg::Failed(..));
            let _ = tx.send(m);
            end
        } else {
            log::line(&format!("helper: {line}"));
            false
        }
    };
    let (finished, status) = match run_helper(action.tag(), direct, &mut on_line) {
        Ok(r) => r,
        Err(e) => {
            let _ = tx.send(Msg::Failed(Why::Before, e));
            return;
        }
    };
    if !finished {
        let m = match status {
            Some(126) | Some(127) => Msg::Failed(Why::NoAuth, "password prompt cancelled".into()),
            s => Msg::Failed(Why::Before, format!("helper stopped (exit {s:?})")),
        };
        let _ = tx.send(m);
    }
}

/// Update CG100+ over its own link. Messages arrive on the receiver; the last one is Done or Failed.
pub fn start_cable_update() -> mpsc::Receiver<UpMsg> {
    let (tx, rx) = mpsc::channel();
    #[cfg(target_os = "linux")]
    std::thread::spawn(move || {
        let direct = unsafe { libc::geteuid() } == 0 || crate::usbfs::writable();
        let mut on_line = |line: &str| match UpMsg::parse(line) {
            Some(m) => {
                let end = matches!(m, UpMsg::Done(_) | UpMsg::Failed(_));
                let _ = tx.send(m);
                end
            }
            None => {
                log::line(&format!("helper: {line}"));
                false
            }
        };
        let m = match run_helper("update", direct, &mut on_line) {
            Ok((true, _)) => return,
            Ok((false, Some(126 | 127))) => UpMsg::Failed(UpFail::NoAuth),
            Ok((false, s)) => UpMsg::Failed(UpFail::Helper(format!("the helper stopped (exit {s:?})"))),
            Err(e) => UpMsg::Failed(UpFail::Helper(e)),
        };
        let _ = tx.send(m);
    });
    #[cfg(windows)]
    let _ = tx.send(UpMsg::Failed(UpFail::Helper("the cable link needs a driver Windows doesn't have".into())));
    rx
}

/// `--helper update`: sends the built-in CGOS.g3a to the running CG100+ and waits for it to save.
fn helper_update() -> i32 {
    use std::io::Write;
    let send = |m: UpMsg| {
        let mut o = std::io::stdout().lock();
        let _ = writeln!(o, "{}", m.line());
        let _ = o.flush();
    };
    let data = match payload::get(link::NAME) {
        Ok(d) => d,
        Err(e) => {
            send(UpMsg::Failed(UpFail::Helper(format!("this download is damaged: {e}"))));
            return 1;
        }
    };
    #[cfg(target_os = "linux")]
    {
        let mut pipe = match crate::usbfs::UsbLink::open() {
            Ok(p) => p,
            Err(e) => {
                log::line(&format!("link: {e}"));
                send(UpMsg::Failed(UpFail::NoLink));
                return 1;
            }
        };
        let r = link::put(&mut pipe, link::NAME, &data, &mut |e| send(UpMsg::Ev(e)));
        send(match r {
            Ok(s) => UpMsg::Done(s),
            Err(f) => UpMsg::Failed(f),
        });
        0
    }
    #[cfg(windows)]
    {
        let _ = data;
        send(UpMsg::Failed(UpFail::Helper("the cable link needs a driver Windows doesn't have".into())));
        1
    }
}

/// `--helper jailbreak|restore|update`: runs as root under pkexec, prints one Msg per line.
pub fn helper_main(action: Option<&str>) -> i32 {
    use std::io::Write;
    if action == Some("update") {
        return helper_update();
    }
    let out = std::io::stdout();
    let mut send = |m: Msg| {
        let mut o = out.lock();
        let _ = writeln!(o, "{}", m.line());
        let _ = o.flush();
    };
    // No default: the helper writes flash, so it only ever does what the window asked for by name.
    let Some(action) = action.and_then(Action::from_tag) else {
        send(Msg::Failed(Why::Before, "helper: no action given".into()));
        return 2;
    };
    match open() {
        Ok(mut tr) => job::flash(&mut tr, action, &mut send),
        Err(f) => send(open_failed(f)),
    }
    0
}

/// `info` / `dryrun [restore]` from a terminal. Never writes flash.
pub fn cli(stage: Stage, action: Action) -> i32 {
    log::start(&format!("{stage:?} {}", action.tag()));
    let mut tr = match open() {
        Ok(t) => t,
        Err(f) => {
            println!("STOPPED: {f}");
            log::line(&format!("STOPPED: {f}"));
            return 1;
        }
    };
    let flasher = payload::get("flasher-bfd.bin").expect("flasher");
    let mut choose = |ver: Option<&str>, boot: &[u8], ev: &mut dyn FnMut(Event)| {
        let (k, img) = job::prepare(action, ver, boot, ev)?;
        match action {
            Action::Jailbreak => println!("would {} with {} and copy {}; nothing written", action.tag(), k.image(), k.mpm()),
            Action::Restore => println!("would {} with {}; nothing written", action.tag(), k.image_for(action).unwrap_or("?")),
        }
        Ok(img)
    };
    let mut ev = |e: Event| {
        let l = Msg::Ev(e).line();
        log::line(&l);
        println!("{l}");
    };
    match proto::run(&mut tr, stage, &flasher, &mut choose, &mut ev) {
        Ok(_) => {
            println!("done");
            0
        }
        Err(f) => {
            println!("STOPPED: {f}");
            log::line(&format!("STOPPED: {f}"));
            1
        }
    }
}
