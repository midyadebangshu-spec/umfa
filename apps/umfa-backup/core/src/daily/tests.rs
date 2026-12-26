use super::*;
use crate::{Backup, Entry, Made, Progress};
use std::fs;
use std::path::PathBuf;

/// One drive, and a note of what was done to it
#[derive(Default)]
struct Fake {
    plugged: bool,
    /// Plugged in, but not yet opened
    closed: bool,
    fails: Option<Problem>,
    did: Vec<&'static str>,
}

impl Copies for Fake {
    fn drives(&mut self) -> Vec<Drive> {
        let drive = Drive { uuid: "U1".into(), name: "Stick".into(), device: "/dev/sdz1".into(), size: 0, free: None, mounted: (!self.closed).then(|| "/media/stick".into()) };
        self.plugged.then_some(drive).into_iter().collect()
    }
    fn mount(&mut self, _: &Drive) -> Result<PathBuf, Problem> {
        Ok("/media/stick".into())
    }
    fn close(&mut self, _: &Drive) {
        self.did.push("close");
    }
    fn back_up(&mut self, _: &Path, _: Option<&str>, _: &AtomicBool, _: &mut dyn FnMut(Progress)) -> Result<Made, Problem> {
        self.did.push("back up");
        self.fails.clone().map_or(Ok(Made::default()), Err)
    }
    fn tidy(&mut self, _: &Path, _: Option<&str>, _: &AtomicBool) -> Result<(), Problem> {
        self.did.push("tidy");
        Ok(())
    }
    fn backups(&mut self, _: &Path, _: Option<&str>) -> Result<Vec<Backup>, Problem> {
        Ok(vec![Backup { id: "a".into(), time: "2026-12-26T10:00:00.5+05:30".into(), home: String::new(), computer: String::new() }])
    }
    fn holds_backups(&self, _: &Path) -> bool {
        true
    }
    fn set_up(&mut self, _: &Path, _: Option<&str>) -> Result<(), Problem> {
        unreachable!("the daily run chooses nothing")
    }
    fn files(&mut self, _: &Path, _: Option<&str>, _: &Backup, _: &str) -> Result<Vec<Entry>, Problem> {
        unreachable!()
    }
    fn bring_back(&mut self, _: &Path, _: Option<&str>, _: &Backup, _: &str, _: &AtomicBool, _: &mut dyn FnMut(Progress)) -> Result<PathBuf, Problem> {
        unreachable!("the daily run brings nothing back")
    }
}

/// A settings folder where U1 was chosen
fn chosen(test: &str, daily: bool) -> PathBuf {
    let at = std::env::temp_dir().join(format!("umfa-backup-daily-{test}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&at);
    settings::save(&at, &Settings { drive: "U1".into(), name: "Stick".into(), protected: false, daily }, None).unwrap();
    at
}

fn at(copies: &mut Fake, folder: &Path, now: u64) -> Option<String> {
    run(copies, folder, now, &AtomicBool::new(false))
}

const START: u64 = 1_800_000_000;

#[test]
fn does_nothing_until_a_drive_is_chosen() {
    let folder = std::env::temp_dir().join("umfa-backup-daily-none-such");
    let mut drive = Fake { plugged: true, ..Fake::default() };
    assert_eq!(at(&mut drive, &folder, START), None);
    assert!(drive.did.is_empty() && !folder.exists());
}

#[test]
fn backs_up_once_a_day_and_puts_the_drive_back() {
    let folder = chosen("once", true);
    let mut drive = Fake { plugged: true, closed: true, ..Fake::default() };
    assert_eq!(at(&mut drive, &folder, START), None);
    assert_eq!(drive.did, ["back up", "tidy", "close"]);
    let times = settings::times(&folder, "U1");
    assert_eq!((times.done, times.last.as_str()), (START, "2026-12-26T10:00:00"));
    at(&mut drive, &folder, START + 3600);
    assert_eq!(drive.did.len(), 3);
    drive.closed = false;
    at(&mut drive, &folder, START + DAY);
    // Already open, it is left open
    assert_eq!(drive.did[3..], ["back up", "tidy"]);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn makes_none_while_switched_off_or_while_another_is_being_made() {
    let folder = chosen("off", false);
    let mut drive = Fake { plugged: true, ..Fake::default() };
    at(&mut drive, &folder, START);
    assert!(drive.did.is_empty());
    fs::remove_dir_all(&folder).unwrap();

    let folder = chosen("busy", true);
    let held = settings::lock(&folder);
    at(&mut drive, &folder, START);
    assert!(drive.did.is_empty());
    drop(held);
    at(&mut drive, &folder, START);
    assert_eq!(drive.did, ["back up", "tidy"]);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn says_a_failure_once_a_day_and_keeps_trying() {
    let folder = chosen("full", true);
    let mut drive = Fake { plugged: true, closed: true, fails: Some(Problem::Full), ..Fake::default() };
    assert_eq!(at(&mut drive, &folder, START).unwrap(), "Today's backup could not be made. The backup drive is full.");
    assert_eq!(at(&mut drive, &folder, START + 3600), None);
    assert_eq!(drive.did, ["back up", "close", "back up", "close"]);
    assert!(at(&mut drive, &folder, START + DAY).is_some());
    assert_eq!(settings::times(&folder, "U1").done, 0);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn reminds_after_a_month_and_then_once_a_week() {
    let folder = chosen("overdue", true);
    let mut drive = Fake::default();
    assert_eq!(at(&mut drive, &folder, START), None);
    assert_eq!(at(&mut drive, &folder, START + OVERDUE - 1), None);
    assert_eq!(at(&mut drive, &folder, START + OVERDUE).unwrap(), "Nothing has been backed up yet. Plug in Stick to make one.");
    assert_eq!(at(&mut drive, &folder, START + OVERDUE + DAY), None);
    assert!(at(&mut drive, &folder, START + OVERDUE + AGAIN).is_some());

    drive.plugged = true;
    at(&mut drive, &folder, START + 2 * OVERDUE);
    drive.plugged = false;
    assert_eq!(at(&mut drive, &folder, START + 2 * OVERDUE + DAY), None);
    assert_eq!(at(&mut drive, &folder, START + 3 * OVERDUE + DAY).unwrap(), "No backup for 31 days. Plug in Stick to make one.");
    fs::remove_dir_all(folder).unwrap();
}
