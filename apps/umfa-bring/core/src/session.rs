//! What the screens show and do: find the drives, look inside, choose, copy.

use crate::browsers::{self, Browser};
use crate::drives::{self, Drive};
use crate::{copy, free_space, people, scan, Ended, Kind, Missed, Person, Places, Progress, Report, Scan, Why};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// The parts of the computer used, so that the screens can be tried without it
pub trait Computer {
    fn drives(&mut self) -> Vec<Drive>;
    /// Opens a drive to be read and says where
    fn open(&mut self, drive: &Drive) -> Option<PathBuf>;
    /// Closes what `open` opened, and nothing else
    fn close(&mut self);
    fn free(&self, folder: &Path) -> u64;
}

#[derive(Default)]
pub struct Here {
    opened: Vec<String>,
}

impl Computer for Here {
    fn drives(&mut self) -> Vec<Drive> {
        drives::list()
    }

    fn open(&mut self, drive: &Drive) -> Option<PathBuf> {
        if let Some(at) = &drive.mounted {
            return Some(at.clone());
        }
        let at = drives::mount(&drive.device)?;
        self.opened.push(drive.device.clone());
        Some(at)
    }

    fn close(&mut self) {
        for device in self.opened.drain(..) {
            drives::unmount(&device);
        }
    }

    fn free(&self, folder: &Path) -> u64 {
        free_space(folder).unwrap_or(0)
    }
}

pub fn size(bytes: u64) -> String {
    match bytes {
        0..=999 => format!("{bytes} bytes"),
        1_000..=999_999 => format!("{} KB", bytes / 1_000),
        1_000_000..=999_999_999 => format!("{:.1} MB", bytes as f64 / 1e6),
        1_000_000_000..=999_999_999_999 => format!("{:.1} GB", bytes as f64 / 1e9),
        _ => format!("{:.1} TB", bytes as f64 / 1e12),
    }
}

fn files(count: u64) -> String {
    if count == 1 { "1 file".into() } else { format!("{count} files") }
}

/// What a drive is called on screen
fn called(drive: &Drive) -> &str {
    [&drive.label, &drive.model].into_iter().find(|n| !n.is_empty()).map_or("Drive", String::as_str)
}

/// The most lines of one kind that the last screen lists
const LISTED: usize = 100;

pub struct Session<C: Computer> {
    computer: C,
    home: PathBuf,
    drives: Vec<Drive>,
    /// The drives opened, and where
    open: Vec<(Drive, PathBuf)>,
    /// Each person, with the drive they are on
    people: Vec<(usize, Person)>,
    person: Option<usize>,
    scan: Option<Scan>,
    /// The person's browsers
    browsers: Vec<Browser>,
    report: Option<Report>,
    /// What was done for the browsers
    browsed: Vec<String>,
    said: String,
}

impl<C: Computer> Session<C> {
    pub fn new(computer: C, home: PathBuf) -> Session<C> {
        Session { computer, home, drives: Vec::new(), open: Vec::new(), people: Vec::new(), person: None, scan: None, browsers: Vec::new(), report: None, browsed: Vec::new(), said: String::new() }
    }

    /// Looks again for drives, while nothing has been opened
    pub fn refresh(&mut self) {
        if self.open.is_empty() && self.report.is_none() {
            self.drives = self.computer.drives();
        }
    }

    /// Opens every drive that can be, and finds who has files there
    pub fn look(&mut self) {
        self.said.clear();
        self.drives = self.computer.drives();
        let mut refused = false;
        for drive in self.drives.iter().filter(|d| !d.locked) {
            match self.computer.open(drive) {
                Some(at) => self.open.push((drive.clone(), at)),
                None => refused = true,
            }
        }
        for (at, (_, root)) in self.open.iter().enumerate() {
            self.people.extend(people(root).into_iter().map(|person| (at, person)));
        }
        match self.people.len() {
            0 => self.choose(None),
            1 => self.choose(Some(0)),
            _ => {}
        }
        if refused {
            self.said = "A drive could not be opened.".into();
        }
    }

    /// Takes one person's files, and the folders of the drives they are not on
    pub fn choose(&mut self, who: Option<usize>) {
        let who = who.filter(|&who| who < self.people.len());
        let mut found = who.map(|who| scan(&self.people[who].1)).unwrap_or_default();
        let theirs = who.map(|who| self.people[who].0);
        for (at, (drive, root)) in self.open.iter().enumerate() {
            if Some(at) != theirs {
                found.add_drive(root, &drive.label);
            }
        }
        if found.files.is_empty() && who.is_none() {
            self.back();
            self.said = "No files were found on these drives.".into();
            return;
        }
        self.person = who;
        self.scan = Some(found);
        self.browsers = who.map(|who| browsers::find(&self.people[who].1.folder)).unwrap_or_default();
    }

    /// The files to tick, as (id, its kind, name, the drive for another drive's)
    fn parts(&self, scan: &Scan) -> Vec<(String, Kind, String, String)> {
        let own = Kind::ALL.iter().enumerate().map(|(n, &kind)| (format!("k{n}"), kind, kind.name().to_string(), String::new()));
        let others = scan.offered.iter().enumerate().map(|(n, offered)| {
            let name = if offered.folder.is_empty() { "Loose files".to_string() } else { offered.folder.clone() };
            (format!("f{n}"), Kind::Folder(n as u16), name, offered.drive.clone())
        });
        own.chain(others).collect()
    }

    /// Copies what is ticked. `ticked` holds ids from the view
    pub fn copy(&mut self, ticked: &[String], stop: &AtomicBool, progress: &mut dyn FnMut(Progress)) {
        let Some(found) = &self.scan else { return };
        let kinds: Vec<Kind> = self.parts(found).into_iter().filter(|(id, ..)| ticked.contains(id)).map(|(_, kind, ..)| kind).collect();
        let chosen: Vec<&Browser> = self.browsers.iter().enumerate().filter(|(n, _)| ticked.contains(&format!("b{n}"))).map(|(_, b)| b).collect();
        if kinds.is_empty() && chosen.is_empty() {
            return;
        }
        let places = Places::of(&self.home);
        let free = self.computer.free(&self.home);
        let report = copy(found, &kinds, &places, free, stop, progress);
        // Not after a stop or a full disk
        if report.ended == Ended::Done && !chosen.is_empty() {
            let scratch = std::env::temp_dir().join(format!("umfa-bring-{}-bookmarks", std::process::id()));
            self.browsed = browsers::bring(&chosen, &self.home, places.get(Kind::Documents), &scratch);
        }
        self.report = Some(report);
    }

    /// Back to the first screen, with the drives closed again
    pub fn back(&mut self) {
        self.computer.close();
        self.open.clear();
        self.people.clear();
        self.person = None;
        self.scan = None;
        self.browsers.clear();
        self.report = None;
        self.browsed.clear();
        self.said.clear();
        self.drives = self.computer.drives();
    }

    fn missed_line(missed: &Missed) -> String {
        let why = match &missed.why {
            Why::Link => "a link, or kept online only",
            Why::Unreadable(_) => "could not be read",
        };
        format!("{}: {why}", missed.path.file_name().unwrap_or_default().to_string_lossy())
    }

    fn finished(&self, report: &Report) -> Value {
        let brought = format!("{} ({})", files(report.copied), size(report.bytes));
        let (title, note) = match &report.ended {
            Ended::Done if report.copied == 0 && report.already > 0 => ("The files were here already".to_string(), String::new()),
            Ended::Done if report.copied == 0 && report.missed.is_empty() => ("Done".to_string(), "The old drive was not changed.".into()),
            Ended::Done => (format!("Copied {brought}"), "The old drive was not changed.".into()),
            Ended::Stopped => (format!("Stopped after {brought}"), "Copy again to carry on from here.".into()),
            Ended::NoRoom { need, free } => {
                ("Not enough room".into(), format!("This needs {} and {} is free. Tick less, or make room.", size(*need), size(*free)))
            }
            Ended::CannotWrite(why) => (format!("Stopped after {brought}"), format!("Home would not take a file: {why}")),
        };
        let mut sections = Vec::new();
        let mut section = |title: &str, lines: Vec<String>| {
            if !lines.is_empty() {
                let more = lines.len().saturating_sub(LISTED);
                let mut shown: Vec<String> = lines.into_iter().take(LISTED).collect();
                if more > 0 {
                    shown.push(format!("and {more} more"));
                }
                sections.push(json!({ "title": title, "lines": shown }));
            }
        };
        let in_home = |path: &PathBuf| path.strip_prefix(&self.home).unwrap_or(path).to_string_lossy().into_owned();
        section("Browsers", self.browsed.clone());
        section("Did not come across", report.missed.iter().map(Self::missed_line).collect());
        section("Kept both, as a file of the name was here", report.kept_both.iter().map(in_home).collect());
        section("Given a shorter name", report.shortened.iter().map(in_home).collect());
        section("Folders not brought", self.scan.as_ref().map(|s| s.elsewhere.clone()).unwrap_or_default());
        let already = match report.already {
            0 => String::new(),
            1 => "1 file was here already.".into(),
            n => format!("{n} files were here already."),
        };
        json!({ "title": title, "note": note, "already": already, "sections": sections, "open": report.copied > 0 })
    }

    pub fn view(&self) -> Value {
        let drives: Vec<Value> = self.drives.iter().map(|d| json!({ "name": called(d), "size": size(d.size), "locked": d.locked })).collect();
        let page = match () {
            _ if self.report.is_some() => "done",
            _ if self.scan.is_some() => "choose",
            _ if self.people.len() > 1 => "who",
            _ => "found",
        };
        let people: Vec<Value> = self.people.iter().map(|(at, p)| json!({ "name": p.name, "drive": called(&self.open[*at].0) })).collect();
        let mut view = json!({ "page": page, "drives": drives, "people": people, "said": self.said });
        if let Some(found) = &self.scan {
            // `group` is the heading a row is under
            let mut parts: Vec<Value> = self
                .parts(found)
                .into_iter()
                .filter_map(|(id, kind, name, drive)| {
                    let (count, bytes) = found.total(kind);
                    let group = if drive.is_empty() { String::new() } else { format!("On {drive}") };
                    let ticked = group.is_empty();
                    let about = format!("{}, {}", files(count), size(bytes));
                    (count > 0).then(|| json!({ "id": id, "name": name, "group": group, "bytes": bytes, "about": about, "ticked": ticked }))
                })
                .collect();
            // After the person's own files, before the other drives
            let at = parts.iter().position(|p| p["group"] != "").unwrap_or(parts.len());
            let rows = self.browsers.iter().enumerate().map(|(n, browser)| {
                json!({ "id": format!("b{n}"), "name": browser.name, "group": "Browsers", "bytes": 0, "about": browser.about(&self.home), "ticked": true })
            });
            parts.splice(at..at, rows);
            view["parts"] = json!(parts);
            view["who"] = json!(self.person.map(|p| self.people[p].1.name.clone()).unwrap_or_default());
            view["free"] = json!(self.computer.free(&self.home));
        }
        if let Some(report) = &self.report {
            view["done"] = self.finished(report);
        }
        view
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample::Sample;

    fn ids<'a>(view: &'a Value, key: &str) -> Vec<&'a str> {
        view["parts"].as_array().unwrap().iter().map(|p| p[key].as_str().unwrap()).collect()
    }

    #[test]
    fn goes_from_the_drives_to_the_copied_files() {
        let at = std::env::temp_dir().join(format!("umfa-bring-{}-session", std::process::id()));
        let sample = Sample::new(&at);
        let home = sample.home();
        let mut session = Session::new(sample, home.clone());
        session.refresh();
        let view = session.view();
        assert_eq!((view["page"].as_str(), view["drives"].as_array().map(Vec::len)), (Some("found"), Some(3)));
        assert_eq!((view["drives"][2]["name"].as_str(), view["drives"][2]["locked"].as_bool()), (Some("SanDisk Ultra"), Some(true)));

        session.look();
        let view = session.view();
        assert_eq!(view["page"], "who");
        assert_eq!(view["people"], json!([{ "name": "Asha", "drive": "Windows" }, { "name": "Ravi", "drive": "Windows" }]));

        session.choose(Some(0));
        let view = session.view();
        assert_eq!((view["page"].as_str(), view["who"].as_str()), (Some("choose"), Some("Asha")));
        let own = ["Documents", "Pictures", "Music", "Videos", "Desktop", "Downloads", "Firefox", "Chrome"];
        assert_eq!(ids(&view, "name"), [own.as_slice(), &["College", "Films", "Loose files"]].concat());
        assert_eq!((view["parts"][7]["group"].as_str(), view["parts"][8]["group"].as_str()), (Some("Browsers"), Some("On Data")));
        assert_eq!(view["parts"][6]["about"], "for passwords, first open Firefox here once and close it");

        session.copy(&[], &AtomicBool::new(false), &mut |_| {});
        assert_eq!(session.view()["page"], "choose");
        // Documents, and College from the other drive
        session.copy(&["k0".into(), "f0".into()], &AtomicBool::new(false), &mut |_| {});
        let view = session.view();
        assert_eq!(view["page"], "done");
        assert_eq!(view["done"]["title"], "Copied 5 files (2.9 MB)");
        assert_eq!(view["done"]["sections"][0]["title"], "Folders not brought");
        // The browsers alone: no Firefox has been run here, so a bookmarks file
        session.back();
        session.look();
        session.choose(Some(0));
        session.copy(&["b0".into(), "b1".into()], &AtomicBool::new(false), &mut |_| {});
        let view = session.view();
        assert_eq!((view["done"]["title"].as_str(), view["done"]["sections"][0]["title"].as_str()), (Some("Done"), Some("Browsers")));
        assert!(home.join("Documents/Bookmarks from Windows.html").is_file());
        assert!(home.join("Documents/Tax/return 2025.pdf").is_file() && home.join("Data/College/thesis.pdf").is_file());
        assert!(!home.join("Pictures").exists() && !home.join("Data/Films").exists());

        session.back();
        assert_eq!(session.view()["page"], "found");
        std::fs::remove_dir_all(at).unwrap();
    }
}
