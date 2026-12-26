//! Made-up drives and backups, for trying the screens. Nothing is read or
//! written. The password "wrong" is refused, to show what that looks like.

use crate::drives::Drive;
use crate::session::Copies;
use crate::{Backup, Entry, Made, Problem, Progress};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::sleep;
use std::time::Duration;

const STICK: &str = "/sample/stick";
const OLD: &str = "/sample/disk";

pub struct Sample {
    stick: Vec<&'static str>,
    old: Vec<&'static str>,
    /// Has the stick been readied
    readied: bool,
}

impl Default for Sample {
    fn default() -> Sample {
        Sample {
            stick: Vec::new(),
            old: vec!["2026-12-25T19:12:00", "2026-12-24T18:40:00", "2026-12-21T21:05:00", "2026-12-14T09:30:00"],
            readied: false,
        }
    }
}

impl Sample {
    fn dates(&mut self, at: &Path) -> &mut Vec<&'static str> {
        if at == Path::new(STICK) {
            &mut self.stick
        } else {
            &mut self.old
        }
    }
}

/// Work that takes a moment, and can be stopped
fn work(seconds: u64, names: &[&str], stop: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Result<(), Problem> {
    let steps = seconds * 5;
    for step in 0..steps {
        if stop.load(Ordering::SeqCst) {
            return Err(Problem::Stopped);
        }
        let current = names[step as usize * names.len() / steps as usize];
        progress(Progress { done: step as f64 / steps as f64, current: format!("/home/you/{current}") });
        sleep(Duration::from_millis(200));
    }
    Ok(())
}

impl Copies for Sample {
    fn drives(&mut self) -> Vec<Drive> {
        let drive = |uuid: &str, name: &str, size: u64, free: u64, at: &str| Drive {
            uuid: uuid.into(),
            name: name.into(),
            device: String::new(),
            size,
            free: Some(free),
            mounted: Some(at.into()),
        };
        vec![drive("sample-stick", "SanDisk Ultra", 64_000_000_000, 41_000_000_000, STICK), drive("sample-disk", "Old laptop disk", 500_000_000_000, 212_000_000_000, OLD)]
    }
    fn mount(&mut self, drive: &Drive) -> Result<PathBuf, Problem> {
        drive.mounted.clone().ok_or(Problem::NotThere)
    }
    fn holds_backups(&self, at: &Path) -> bool {
        at == Path::new(OLD) || self.readied
    }
    fn set_up(&mut self, at: &Path, password: Option<&str>) -> Result<(), Problem> {
        if password == Some("wrong") {
            return Err(Problem::WrongPassword);
        }
        self.readied |= at == Path::new(STICK);
        Ok(())
    }
    fn back_up(&mut self, at: &Path, _: Option<&str>, stop: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Result<Made, Problem> {
        let names = ["Documents/Letters/bank.odt", "Pictures/2026/beach.jpg", "Music/morning.flac", "Videos/birthday.mp4", ".var/app/org.mozilla.thunderbird/mail"];
        work(6, &names, stop, progress)?;
        self.dates(at).insert(0, "2026-12-26T12:00:00");
        Ok(Made { files: 4210, added: 310_000_000, some_unread: false })
    }
    fn tidy(&mut self, _: &Path, _: Option<&str>, _: &AtomicBool) -> Result<(), Problem> {
        Ok(())
    }
    fn backups(&mut self, at: &Path, _: Option<&str>) -> Result<Vec<Backup>, Problem> {
        Ok(self.dates(at).iter().map(|time| Backup { id: (*time).into(), time: (*time).into(), home: "/home/you".into(), computer: "umfa".into() }).collect())
    }
    fn files(&mut self, _: &Path, _: Option<&str>, _: &Backup, folder: &str) -> Result<Vec<Entry>, Problem> {
        let dir = |name: &str| Entry { name: name.into(), folder: true, size: 0 };
        let file = |name: &str, size: u64| Entry { name: name.into(), folder: false, size };
        Ok(match folder {
            "" => vec![dir("Desktop"), dir("Documents"), dir("Downloads"), dir("Music"), dir("Pictures"), dir("Videos"), file("shopping list.txt", 640)],
            "Documents" => vec![dir("Letters"), dir("Taxes 2025"), file("Budget.xlsx", 48_000), file("CV.docx", 112_000), file("House papers.pdf", 2_400_000)],
            _ => vec![file("first.jpg", 3_100_000), file("second.jpg", 2_800_000), file("third.jpg", 4_000_000)],
        })
    }
    fn bring_back(&mut self, _: &Path, _: Option<&str>, backup: &Backup, what: &str, stop: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Result<PathBuf, Problem> {
        work(2, &[if what.is_empty() { "Documents" } else { what }], stop, progress)?;
        Ok(format!("/home/you/Restored {}", &backup.time[..10]).into())
    }
}
