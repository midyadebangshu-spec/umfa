//! The object the screen talks to. Snapper and the helper are slow to answer,
//! so they are asked on a thread of their own. With `UMFA_RESTORE_SAMPLE` set
//! everything is made up and nothing is touched.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, state)]
        #[qproperty(QString, message)]
        #[qproperty(bool, busy)]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn start(self: Pin<&mut Self>);
        /// Save a restore point now
        #[qinvokable]
        fn save(self: Pin<&mut Self>);
        #[qinvokable]
        fn restore(self: Pin<&mut Self>, number: i32);
        /// Go back to the system as it was before the last restore
        #[qinvokable]
        fn undo(self: Pin<&mut Self>);
        #[qinvokable]
        fn restart(self: Pin<&mut Self>);
        /// Called by a QML timer; takes in what the thread has done.
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
    }
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;
use std::sync::mpsc::{channel, Receiver, Sender};
use umfa_restore_core::points::{self, Point};
use umfa_restore_core::setup;

const HELPER: &str = "/usr/bin/umfa-restore-helper";

pub enum Ask {
    Save,
    Restore(u64),
    Undo,
}

pub struct Reply {
    state: String,
    said: String,
}

#[derive(Default)]
pub struct BackendRust {
    state: QString,
    message: QString,
    busy: bool,
    asks: Option<Sender<Ask>>,
    replies: Option<Receiver<Reply>>,
}

struct World {
    sample: bool,
    points: Vec<Point>,
    pending: bool,
}

fn made_up() -> Vec<Point> {
    let point = |number, date: &str, title: &str, detail: &str| Point { number, date: date.into(), title: title.into(), detail: detail.into() };
    vec![
        point(6, "2026-12-26 10:42:00", "Before an update", "firefox, plasma-workspace, linux-firmware and 11 more"),
        point(5, "2026-12-25 18:05:00", "Before installing", "gimp, gimp-data, libgegl-0.4-0t64 and 4 more"),
        point(4, "2026-12-23 09:12:00", "Saved by you", ""),
        point(3, "2026-12-21 21:30:00", "Before removing", "kmail, korganizer"),
        point(2, "2026-12-20 08:00:00", "Before an update", "openssl, curl, sudo and 2 more"),
    ]
}

impl World {
    fn state(&mut self) -> String {
        let looks = umfa_monitor_core::look(std::env::var("UMFA_THEME").ok().as_deref());
        self.pending = self.pending || (!self.sample && Path::new(setup::PENDING).exists());
        let mut problem = String::new();
        let available = self.sample || self.pending || setup::device().is_some();
        if !self.sample && !self.pending && available {
            match points::list() {
                Ok(points) => self.points = points,
                Err(error) => problem = error,
            }
        }
        let list: Vec<Value> = self
            .points
            .iter()
            .map(|p| json!({ "number": p.number, "date": p.date, "title": p.title, "detail": p.detail }))
            .collect();
        let can_undo = !self.sample && Path::new(setup::CAN_UNDO).exists();
        json!({ "available": available, "pending": self.pending, "canUndo": can_undo, "problem": problem, "points": list, "look": looks }).to_string()
    }

    /// The helper asks for the password itself, through pkexec
    fn helper(&mut self, args: &[&str]) -> Result<bool, String> {
        if self.sample {
            println!("would run: {HELPER} {}", args.join(" "));
            return Ok(true);
        }
        let out = Command::new("pkexec").arg(HELPER).args(args).output().map_err(|e| e.to_string())?;
        match out.status.code() {
            Some(0) => Ok(true),
            // The password box was closed
            Some(126) => Ok(false),
            _ => Err(String::from_utf8_lossy(&out.stderr).trim().to_string()),
        }
    }

    fn does(&mut self, ask: Ask) -> Result<(), String> {
        match ask {
            Ask::Save if self.sample => {
                let number = self.points.first().map_or(1, |p| p.number + 1);
                let date = "2026-12-26 12:00:00".into();
                self.points.insert(0, Point { number, date, title: "Saved by you".into(), detail: String::new() });
                Ok(())
            }
            Ask::Save => points::save(),
            Ask::Restore(number) => {
                if self.helper(&["restore", &number.to_string()])? {
                    self.pending = true;
                }
                Ok(())
            }
            Ask::Undo => {
                if self.helper(&["undo"])? {
                    self.pending = true;
                }
                Ok(())
            }
        }
    }
}

fn work(asks: Receiver<Ask>, replies: Sender<Reply>) {
    let sample = std::env::var_os("UMFA_RESTORE_SAMPLE").is_some();
    let mut world = World { sample, points: if sample { made_up() } else { vec![] }, pending: false };
    let mut said = String::new();
    loop {
        let reply = Reply { state: world.state(), said: std::mem::take(&mut said) };
        if replies.send(reply).is_err() {
            return;
        }
        let Ok(ask) = asks.recv() else { return };
        said = world.does(ask).err().unwrap_or_default();
    }
}

impl qobject::Backend {
    pub fn start(mut self: Pin<&mut Self>) {
        let (asks, waiting) = channel();
        let (finished, replies) = channel();
        std::thread::spawn(move || work(waiting, finished));
        self.as_mut().rust_mut().asks = Some(asks);
        self.as_mut().rust_mut().replies = Some(replies);
        self.set_busy(true);
    }

    fn ask(mut self: Pin<&mut Self>, ask: Ask) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_message(QString::from(""));
        if self.rust().asks.as_ref().is_some_and(|asks| asks.send(ask).is_ok()) {
            self.set_busy(true);
        }
    }

    pub fn save(self: Pin<&mut Self>) {
        self.ask(Ask::Save);
    }

    pub fn restore(self: Pin<&mut Self>, number: i32) {
        if let Ok(number) = u64::try_from(number) {
            self.ask(Ask::Restore(number));
        }
    }

    pub fn undo(self: Pin<&mut Self>) {
        self.ask(Ask::Undo);
    }

    pub fn restart(self: Pin<&mut Self>) {
        if std::env::var_os("UMFA_RESTORE_SAMPLE").is_some() {
            println!("would restart");
            return;
        }
        // KDE's own prompt, so that open apps can save their work
        let asked = Command::new("dbus-send")
            .args(["--session", "--print-reply", "--dest=org.kde.LogoutPrompt", "/LogoutPrompt", "org.kde.LogoutPrompt.promptReboot"])
            .status();
        if !asked.is_ok_and(|s| s.success()) {
            let _ = Command::new("systemctl").arg("reboot").status();
        }
    }

    pub fn poll(mut self: Pin<&mut Self>) {
        let arrived: Vec<Reply> = self.rust().replies.as_ref().map(|r| r.try_iter().collect()).unwrap_or_default();
        for reply in arrived {
            self.as_mut().set_state(QString::from(&reply.state));
            self.as_mut().set_message(QString::from(&reply.said));
            self.as_mut().set_busy(false);
        }
    }
}
