//! The flash job: proto::run with the model/version rule plugged in, plus failure classes the UI can act on.
//! On Linux it runs in a root helper and talks to the window through text lines (`Msg::line`).

use crate::payload::{self, Action, Kit};
use crate::proto::{self, CheckOpts, Event, Fail, Stage, Transport};

#[derive(Clone, Debug, PartialEq)]
pub enum Why {
    /// Not in OS Update mode (e.g. USB Flash mode).
    WrongMode,
    /// Bootcode OS ERROR screen answered the check.
    OsError,
    /// Unsupported model/version. Nothing written.
    Refused,
    /// Failed before the write began. Nothing written.
    Before,
    /// Failed after the write began (cable pulled, calc stopped answering, sum rejected).
    CutOff,
    /// Linux: the password prompt was cancelled.
    NoAuth,
}

impl Why {
    fn tag(&self) -> &'static str {
        match self {
            Why::WrongMode => "wrongmode",
            Why::OsError => "oserror",
            Why::Refused => "refused",
            Why::Before => "before",
            Why::CutOff => "cutoff",
            Why::NoAuth => "noauth",
        }
    }
    fn from_tag(s: &str) -> Why {
        match s {
            "wrongmode" => Why::WrongMode,
            "oserror" => Why::OsError,
            "refused" => Why::Refused,
            "cutoff" => Why::CutOff,
            "noauth" => Why::NoAuth,
            _ => Why::Before,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    Ev(Event),
    Done(Action, Kit),
    Failed(Why, String),
}

fn clean(s: &str) -> String {
    s.replace(['\n', '\r'], " ")
}

impl Msg {
    pub fn line(&self) -> String {
        match self {
            Msg::Ev(Event::Status(s)) => format!("status {}", clean(s)),
            Msg::Ev(Event::Version(s)) => format!("version {}", clean(s)),
            Msg::Ev(Event::Model(s)) => format!("model {}", clean(s)),
            Msg::Ev(Event::Image(s)) => format!("image {}", clean(s)),
            Msg::Ev(Event::WriteStarted) => "write".into(),
            Msg::Ev(Event::Progress(n, t)) => format!("progress {n} {t}"),
            Msg::Ev(Event::Verified) => "verified".into(),
            Msg::Done(a, k) => format!("done {} {}", k.model(), a.tag()),
            Msg::Failed(w, s) => format!("failed {} {}", w.tag(), clean(s)),
        }
    }

    pub fn parse(l: &str) -> Option<Msg> {
        let (k, rest) = l.split_once(' ').unwrap_or((l, ""));
        Some(match k {
            "status" => Msg::Ev(Event::Status(rest.into())),
            "version" => Msg::Ev(Event::Version(rest.into())),
            "model" => Msg::Ev(Event::Model(rest.into())),
            "image" => Msg::Ev(Event::Image(rest.into())),
            "write" => Msg::Ev(Event::WriteStarted),
            "progress" => {
                let (a, b) = rest.split_once(' ')?;
                Msg::Ev(Event::Progress(a.parse().ok()?, b.parse().ok()?))
            }
            "verified" => Msg::Ev(Event::Verified),
            "done" => {
                let (k, a) = rest.split_once(' ')?;
                Msg::Done(Action::from_tag(a)?, if k == "875" { Kit::M875 } else { Kit::M876 })
            }
            "failed" => {
                let (w, s) = rest.split_once(' ').unwrap_or((rest, ""));
                Msg::Failed(Why::from_tag(w), s.into())
            }
            _ => return None,
        })
    }
}

/// Once the calc is known: apply the model/version rule, unpack the image for `action`, run the checks
/// and copy the calc's 6-byte ID in. Shared by the flash job and `dryrun`, so both decide the same way.
pub fn prepare(action: Action, ver: Option<&str>, boot: &[u8], ev: &mut dyn FnMut(Event)) -> proto::R<(Kit, Vec<u8>)> {
    let k = payload::pick(&boot[proto::ID_IN_BOOT..], ver).map_err(Fail::Refused)?;
    let name = k.image_for(action).map_err(Fail::Refused)?;
    ev(Event::Image(name.into()));
    let mut img = payload::get(name).map_err(|e| Fail::Proto(e.to_string()))?;
    proto::check_image(&img)?;
    let opts = CheckOpts {
        // The images carry CASIO's bootcode, not this calc's; the bootcode is never written.
        allow_boot_mismatch: true,
        allow_model_mismatch: false,
        expect_version: None,
    };
    proto::check_before_write(&mut img, boot, ver, &opts, ev)?;
    Ok((k, img))
}

/// Runs the whole OS write on an open transport. Every outcome ends in exactly one Done or Failed.
pub fn flash(tr: &mut dyn Transport, action: Action, send: &mut dyn FnMut(Msg)) {
    let flasher = match payload::get("flasher-bfd.bin") {
        Ok(f) => f,
        Err(e) => return send(Msg::Failed(Why::Before, e.to_string())),
    };
    let mut kit = None;
    let mut writing = false;
    let mut last = (0usize, 1usize);
    let res = {
        let mut choose = |ver: Option<&str>, boot: &[u8], ev: &mut dyn FnMut(Event)| -> proto::R<Vec<u8>> {
            let (k, img) = prepare(action, ver, boot, ev)?;
            kit = Some(k);
            Ok(img)
        };
        let mut ev = |e: Event| {
            match &e {
                Event::WriteStarted => writing = true,
                Event::Progress(n, t) => last = (*n, *t),
                _ => {}
            }
            // Stream progress out immediately; it is the only thing the user watches for 3 minutes.
            send(Msg::Ev(e));
        };
        proto::run(tr, Stage::Write, &flasher, &mut choose, &mut ev)
    };
    match res {
        Ok(_) => send(Msg::Done(action, kit.unwrap_or(Kit::M876))),
        Err(f) => {
            let pct = last.0 * 100 / last.1.max(1);
            let why = match (&f, writing) {
                (Fail::OsErrorMode, _) => Why::OsError,
                (Fail::Refused(_), false) => Why::Refused,
                (_, true) => Why::CutOff,
                _ => Why::Before,
            };
            let text = if why == Why::CutOff { format!("{pct}% {f}") } else { f.to_string() };
            send(Msg::Failed(why, text));
        }
    }
}
