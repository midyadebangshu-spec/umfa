//! Umfa Help's checks. Each one looks (changing nothing), says what is wrong in
//! plain words, and can fix it.
//!
//! All but one work the same way (`Check`): one thing is in the way, shown as a
//! path, with one button. Disk space is a list to tick (`space`).

pub mod apps;
pub mod bluetooth;
pub mod camera;
pub mod deck;
pub mod drivers;
pub mod drives;
pub mod health;
pub mod internet;
pub mod media;
pub mod microphone;
pub mod printer;
pub mod report;
pub mod screen;
pub mod session;
pub mod slow;
pub mod sound;
pub mod space;
pub mod startup;
pub mod updates;

use serde_json::{json, Value};
use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Colours and movement, as the rest of Umfa reads them
pub fn look(theme: Option<&str>) -> Value {
    umfa_monitor_core::look(theme)
}

/// One stop on the way something travels: picture, name, how it is, and
/// whether it works ("ok"), is broken ("bad") or is never reached ("off")
pub fn stop(picture: &str, name: &str, how: &str, state: &str) -> Value {
    json!([picture, name, how, state])
}

/// The way through `stops` (picture, name, how it is when all is well), broken
/// at one of them if `broken` says where, with the name and words it then has
pub fn way(stops: &[(&str, &str, &str)], broken: Option<(usize, &str, &str)>) -> Vec<Value> {
    stops
        .iter()
        .enumerate()
        .map(|(i, &(picture, name, how))| match broken {
            Some((place, name_there, how_there)) if i == place => stop(picture, name_there, how_there, "bad"),
            Some((place, ..)) if i > place => stop(picture, name, "Not reached", "off"),
            _ => stop(picture, name, how, "ok"),
        })
        .collect()
}

/// What is wrong, ready for the screen
#[derive(Debug, PartialEq)]
pub struct Finding<F> {
    pub fine: bool,
    /// False when it may well be how the person wants it
    pub certain: bool,
    /// There is no such thing here to look at: no printer, no camera
    pub absent: bool,
    pub title: String,
    pub head: String,
    pub detail: String,
    pub stops: Vec<Value>,
    pub action: Option<(String, F)>,
    /// What the person can do, when Umfa cannot
    pub steps: &'static [&'static str],
}

impl<F> Finding<F> {
    pub fn wrong(title: &str, head: &str, detail: &str, stops: Vec<Value>) -> Finding<F> {
        Finding { fine: false, certain: true, absent: false, title: title.into(), head: head.into(), detail: detail.into(), stops, action: None, steps: &[] }
    }

    pub fn fine(title: &str, head: &str, detail: &str, stops: Vec<Value>) -> Finding<F> {
        Finding { fine: true, ..Finding::wrong(title, head, detail, stops) }
    }

    /// Nothing is wrong, because there is nothing here
    pub fn absent(title: &str, head: &str, detail: &str) -> Finding<F> {
        Finding { absent: true, ..Finding::fine(title, head, detail, Vec::new()) }
    }

    pub fn with(mut self, label: impl Into<String>, fix: F) -> Finding<F> {
        self.action = Some((label.into(), fix));
        self
    }

    pub fn steps(mut self, steps: &'static [&'static str]) -> Finding<F> {
        self.steps = steps;
        self
    }

    /// It could be on purpose
    pub fn maybe(mut self) -> Finding<F> {
        self.certain = false;
        self
    }

    pub fn json(&self) -> Value {
        json!({ "fine": self.fine, "certain": self.certain, "absent": self.absent, "title": self.title, "head": self.head, "detail": self.detail,
                "stops": self.stops, "action": self.action.as_ref().map_or("", |a| a.0.as_str()), "steps": self.steps })
    }
}

/// A part of the computer that can be looked at and mended
pub trait Check {
    type State: Clone + Default;
    type Fix: Clone + PartialEq;

    /// A made-up state by name, to look at the screens; None if it is not one of this check's
    fn sample(which: &str) -> Option<Self::State>;
    /// The made-up state where nothing is wrong
    fn well() -> Self::State;
    /// How it is now. Changes nothing
    fn read() -> Self::State;
    /// The one thing to do first
    fn diagnose(state: &Self::State) -> Finding<Self::Fix>;
    /// Does it for real, and waits for it to show
    fn run(fix: &Self::Fix) -> bool;
    /// What puts things back as they were in `before`
    fn undone(fix: &Self::Fix, before: &Self::State) -> Option<Self::Fix>;
    /// What a fix would do to a made-up state
    fn pretend(state: &mut Self::State, fix: &Self::Fix);
    /// True for a button that only opens something for the person to use
    fn opens(_: &Self::Fix) -> bool {
        false
    }
    /// The page a button leads to, instead of doing anything
    fn goto(_: &Self::Fix) -> Option<&'static str> {
        None
    }
    /// A button to try it for oneself, and what to say while it runs
    fn trial(_: &Self::State) -> Option<(&'static str, &'static str)> {
        None
    }
    /// Does the trial, and says how it went
    fn try_out(_: &mut Self::State) -> &'static str {
        ""
    }

    // For checks about one thing the person picks: an app, a file
    /// How it is now, keeping what was picked in `before`
    fn refresh(_before: &Self::State) -> Self::State {
        Self::read()
    }
    /// Takes in what the person picked. `real` is false for a made-up state
    fn pick(_: &mut Self::State, _what: &str, _real: bool) {}
    /// A list to pick from or switch: [id, name, on or null]
    fn items(_: &Self::State) -> Vec<Value> {
        Vec::new()
    }
    /// Other things that can be done, offered beside the main one
    fn more(_: &Self::State) -> Vec<(String, Self::Fix)> {
        Vec::new()
    }
    /// The heading over that list
    const LIST: &'static str = "";
    /// Notes in the state that a fix was carried out, where looking again cannot tell
    fn ran(_: &mut Self::State, _: &Self::Fix) {}
    /// What to say after one of the other things, when "see whether it works" does not fit
    fn done(_: &Self::Fix) -> Option<&'static str> {
        None
    }
    /// Whether a file is chosen with the system's file window
    fn browses() -> bool {
        false
    }
}

/// Starts KDE's own page for something
pub fn settings(page: &str) -> bool {
    open(&["kcmshell6", page])
}

/// A program's words
pub fn line(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

/// Runs programs in order; whether the last one succeeded
pub fn run_all(commands: &[Vec<String>], patience: Duration) -> bool {
    commands.iter().fold(true, |_, words| finish(&words[0], &words[1..], patience).is_some_and(|done| done.0))
}

/// Runs a program to its end: whether it succeeded and what it printed. None if
/// it is missing or took too long
pub fn finish(program: &str, arguments: &[String], patience: Duration) -> Option<(bool, String)> {
    let mut child = Command::new(program)
        .args(arguments)
        .env("LC_ALL", "C.UTF-8")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut pipe = child.stdout.take()?;
    // Read alongside, so a long answer cannot fill the pipe and stall the program
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = pipe.read_to_string(&mut text);
        text
    });
    let began = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some((status.success(), reader.join().unwrap_or_default())),
            Ok(None) if began.elapsed() < patience => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

/// Starts another program for the person to use, and leaves it running
pub fn open(words: &[&str]) -> bool {
    match Command::new(words[0]).args(&words[1..]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
        Ok(mut child) => {
            std::thread::spawn(move || child.wait());
            true
        }
        Err(_) => false,
    }
}
