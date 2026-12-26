//! What the screens show and do. They hold no logic: they ask here.

use crate::drives::{self, Drive};
use crate::settings::{self, Settings, Times};
use crate::{Backup, Entry, Made, Problem, Progress, Store};
use serde_json::{json, Value};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::SystemTime;

/// The shortest password a new backup takes
const SHORTEST: usize = 8;

/// The drives and what is on them: restic's, or made up for the preview.
/// `at` is where a drive is mounted
pub trait Copies {
    fn drives(&mut self) -> Vec<Drive>;
    fn mount(&mut self, drive: &Drive) -> Result<PathBuf, Problem>;
    /// Puts away a drive that had to be opened
    fn close(&mut self, _drive: &Drive) {}
    fn holds_backups(&self, at: &Path) -> bool;
    fn set_up(&mut self, at: &Path, password: Option<&str>) -> Result<(), Problem>;
    fn back_up(&mut self, at: &Path, password: Option<&str>, stop: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Result<Made, Problem>;
    fn tidy(&mut self, at: &Path, password: Option<&str>, stop: &AtomicBool) -> Result<(), Problem>;
    fn backups(&mut self, at: &Path, password: Option<&str>) -> Result<Vec<Backup>, Problem>;
    fn files(&mut self, at: &Path, password: Option<&str>, backup: &Backup, folder: &str) -> Result<Vec<Entry>, Problem>;
    #[allow(clippy::too_many_arguments)]
    fn bring_back(&mut self, at: &Path, password: Option<&str>, backup: &Backup, what: &str, stop: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Result<PathBuf, Problem>;
}

/// The real thing
pub struct Restic {
    pub program: String,
    pub home: PathBuf,
    pub cache: Option<PathBuf>,
    /// May opening a drive ask for a password on screen
    pub ask: bool,
}

impl Restic {
    pub fn here() -> Restic {
        Restic { program: "restic".into(), home: std::env::var_os("HOME").unwrap_or_default().into(), cache: None, ask: true }
    }

    fn store(&self, at: &Path, password: Option<&str>) -> Store {
        Store { program: self.program.clone(), cache: self.cache.clone(), ..Store::new(at, password) }
    }
}

impl Copies for Restic {
    fn drives(&mut self) -> Vec<Drive> {
        drives::list()
    }
    fn mount(&mut self, drive: &Drive) -> Result<PathBuf, Problem> {
        if let Some(at) = &drive.mounted {
            return Ok(at.clone());
        }
        let opened = drives::mount(&drive.device, self.ask).then(drives::list);
        opened.into_iter().flatten().find(|d| d.uuid == drive.uuid).and_then(|d| d.mounted).ok_or_else(|| Problem::Other("The drive could not be opened.".into()))
    }
    fn close(&mut self, drive: &Drive) {
        drives::unmount(&drive.device);
    }
    fn holds_backups(&self, at: &Path) -> bool {
        self.store(at, None).exists()
    }
    fn set_up(&mut self, at: &Path, password: Option<&str>) -> Result<(), Problem> {
        self.store(at, password).set_up()
    }
    fn back_up(&mut self, at: &Path, password: Option<&str>, stop: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Result<Made, Problem> {
        self.store(at, password).back_up(&self.home, stop, progress)
    }
    fn tidy(&mut self, at: &Path, password: Option<&str>, stop: &AtomicBool) -> Result<(), Problem> {
        self.store(at, password).tidy(stop)
    }
    fn backups(&mut self, at: &Path, password: Option<&str>) -> Result<Vec<Backup>, Problem> {
        self.store(at, password).backups()
    }
    fn files(&mut self, at: &Path, password: Option<&str>, backup: &Backup, folder: &str) -> Result<Vec<Entry>, Problem> {
        self.store(at, password).files(backup, folder)
    }
    fn bring_back(&mut self, at: &Path, password: Option<&str>, backup: &Backup, what: &str, stop: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Result<PathBuf, Problem> {
        self.store(at, password).bring_back(backup, what, &self.home, stop, progress)
    }
}

/// "64 GB", as drive makers count
pub fn size(bytes: u64) -> String {
    let (mut value, mut unit) = (bytes as f64, "B");
    for next in ["KB", "MB", "GB", "TB"] {
        if value < 999.5 {
            break;
        }
        (value, unit) = (value / 1000.0, next);
    }
    if value < 9.95 && unit != "B" {
        format!("{value:.1} {unit}")
    } else {
        format!("{value:.0} {unit}")
    }
}

pub(crate) fn now() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// The time without its fraction and zone, which the screen reads as local
pub(crate) fn plain(time: &str) -> String {
    time.get(..19).unwrap_or(time).to_string()
}

pub struct Session<C: Copies> {
    copies: C,
    /// Where settings are kept; None keeps them only while running
    folder: Option<PathBuf>,
    settings: Settings,
    times: Times,
    password: Option<String>,
    drives: Vec<Drive>,
    backups: Vec<Backup>,
    /// Has the chosen drive been read since it appeared
    read: bool,
    /// Which date, which folder, and what is in it
    open: Option<(usize, String, Vec<Entry>)>,
    /// What went wrong, and what was done
    said: String,
    done: String,
    restored: String,
}

impl<C: Copies> Session<C> {
    pub fn new(copies: C, folder: Option<PathBuf>) -> Session<C> {
        let (settings, password) = folder.as_deref().map(settings::load).unwrap_or_default();
        let times = folder.as_deref().map(|at| settings::times(at, &settings.drive)).unwrap_or_default();
        Session {
            copies,
            folder,
            settings,
            times,
            password,
            drives: Vec::new(),
            backups: Vec::new(),
            read: false,
            open: None,
            said: String::new(),
            done: String::new(),
            restored: String::new(),
        }
    }

    fn chosen(&self) -> Option<&Drive> {
        self.drives.iter().find(|d| d.uuid == self.settings.drive)
    }

    fn mounted(&mut self) -> Result<PathBuf, Problem> {
        let drive = self.chosen().cloned().ok_or(Problem::NotThere)?;
        self.copies.mount(&drive)
    }

    fn password(&self) -> Result<Option<String>, Problem> {
        match (self.settings.protected, &self.password) {
            (false, _) => Ok(None),
            (true, Some(password)) => Ok(Some(password.clone())),
            (true, None) => Err(Problem::WrongPassword),
        }
    }

    fn keep(&mut self) {
        let Some(folder) = &self.folder else { return };
        let password = self.password.as_deref().filter(|_| self.settings.protected);
        if settings::save(folder, &self.settings, password).is_err() {
            self.said = "The choice of drive could not be saved.".into();
        }
    }

    /// Takes in what the daily run has noted since
    fn catch_up(&mut self) {
        let Some(folder) = &self.folder else { return };
        let noted = settings::times(folder, &self.settings.drive);
        if noted.done != self.times.done {
            self.read = false;
        }
        self.times = noted;
    }

    /// Changes one of the times, on top of what is kept
    fn note(&mut self, change: impl FnOnce(&mut Times)) {
        self.catch_up();
        self.times.drive = self.settings.drive.clone();
        change(&mut self.times);
        if let Some(folder) = &self.folder {
            if settings::save_times(folder, &self.times).is_err() {
                self.said = "The time of the backup could not be saved.".into();
            }
        }
    }

    /// Held for as long as a backup is being made
    fn lock(&self) -> Result<Option<File>, Problem> {
        match &self.folder {
            Some(folder) => settings::lock(folder).map(Some).ok_or(Problem::Busy),
            None => Ok(None),
        }
    }

    fn quiet(&mut self) {
        self.said.clear();
        self.done.clear();
        self.restored.clear();
    }

    fn report(&mut self, result: Result<(), Problem>) {
        match result {
            Ok(()) => {}
            Err(Problem::Stopped) => self.done = "Stopped.".into(),
            Err(problem) => self.said = problem.to_string(),
        }
    }

    fn read_dates(&mut self) -> Result<(), Problem> {
        let password = self.password()?;
        let at = self.mounted()?;
        self.backups = self.copies.backups(&at, password.as_deref())?;
        if let Some(newest) = self.backups.first() {
            let last = plain(&newest.time);
            if last != self.times.last {
                self.note(|times| times.last = last);
            }
        }
        Ok(())
    }

    /// Looks again for drives, and reads the chosen one when it first appears
    pub fn refresh(&mut self) {
        self.catch_up();
        self.drives = self.copies.drives();
        match self.chosen().is_some() {
            false => {
                self.read = false;
                self.backups.clear();
                self.open = None;
            }
            // Once only, opening the drive if need be: a wrong password is not
            // asked of restic over and over, nor an ejected drive opened again
            true if !self.read => {
                self.read = true;
                let result = self.read_dates();
                self.report(result);
            }
            true => {}
        }
    }

    fn try_set_up(&mut self, uuid: &str, password: &str, again: &str, protect: bool) -> Result<(), Problem> {
        let drive = self.drives.iter().find(|d| d.uuid == uuid).cloned().ok_or(Problem::NotThere)?;
        let at = self.copies.mount(&drive)?;
        // Backups already there say themselves whether they have a password
        let protected = if self.copies.holds_backups(&at) {
            !password.is_empty()
        } else {
            if protect && password.chars().count() < SHORTEST {
                return Err(Problem::Other(format!("Use a password of {SHORTEST} characters or more.")));
            }
            if protect && password != again {
                return Err(Problem::Other("The two passwords are not the same.".into()));
            }
            protect
        };
        self.copies.set_up(&at, protected.then_some(password))?;
        self.settings = Settings { drive: drive.uuid, name: drive.name, protected, daily: true };
        self.password = protected.then(|| password.to_string());
        self.keep();
        self.times = Times::default();
        self.note(|times| *times = Times { drive: times.drive.clone(), chosen: now(), ..Times::default() });
        self.read = false;
        self.backups.clear();
        Ok(())
    }

    /// Chooses a drive, readying it or opening the backups already on it
    pub fn set_up(&mut self, uuid: &str, password: &str, again: &str, protect: bool) {
        self.quiet();
        let result = self.try_set_up(uuid, password, again, protect);
        self.report(result);
        self.refresh();
    }

    /// Chooses no drive. What is on the old one stays there
    pub fn leave(&mut self) {
        self.quiet();
        self.settings = Settings::default();
        self.times = Times::default();
        self.password = None;
        self.keep();
        self.read = false;
        self.backups.clear();
        self.open = None;
        self.refresh();
    }

    pub fn set_daily(&mut self, on: bool) {
        self.quiet();
        self.settings.daily = on;
        self.keep();
    }

    fn try_back_up(&mut self, stop: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Result<(), Problem> {
        let _lock = self.lock()?;
        let password = self.password()?;
        let at = self.mounted()?;
        let made = self.copies.back_up(&at, password.as_deref(), stop, progress)?;
        // The backup is made by now, so trouble after it is only mentioned
        let tidied = self.copies.tidy(&at, password.as_deref(), stop);
        self.note(|times| times.done = now());
        self.done = "Backed up.".into();
        if made.some_unread {
            self.done = "Backed up. Some files could not be read and were left out.".into();
        }
        if tidied.is_err_and(|p| p != Problem::Stopped) {
            self.done += " Old backups could not be removed.";
        }
        self.read_dates()
    }

    pub fn back_up(&mut self, stop: &AtomicBool, progress: &mut dyn FnMut(Progress)) {
        self.quiet();
        let result = self.try_back_up(stop, progress);
        self.report(result);
        self.refresh();
    }

    /// Shows what date number `index` holds in `folder`; a negative one closes it
    pub fn browse(&mut self, index: i32, folder: &str) {
        self.quiet();
        self.open = None;
        let Some(backup) = usize::try_from(index).ok().and_then(|i| Some((i, self.backups.get(i)?.clone()))) else { return };
        let files = self.password().and_then(|password| {
            let at = self.mounted()?;
            self.copies.files(&at, password.as_deref(), &backup.1, folder)
        });
        match files {
            Ok(files) => self.open = Some((backup.0, folder.to_string(), files)),
            Err(problem) => self.report(Err(problem)),
        }
    }

    /// Brings `what` back from the date that is open
    pub fn bring_back(&mut self, what: &str, stop: &AtomicBool, progress: &mut dyn FnMut(Progress)) {
        self.quiet();
        let Some(backup) = self.open.as_ref().and_then(|(i, ..)| self.backups.get(*i)).cloned() else { return };
        let result = self.password().and_then(|password| {
            let at = self.mounted()?;
            self.copies.bring_back(&at, password.as_deref(), &backup, what, stop, progress)
        });
        match result {
            Ok(folder) => {
                let name = folder.file_name().unwrap_or_default().to_string_lossy().into_owned();
                self.done = format!("Brought back into “{name}” in your Home folder.");
                self.restored = folder.to_string_lossy().into_owned();
            }
            Err(problem) => self.report(Err(problem)),
        }
    }

    pub fn view(&self) -> Value {
        let drives: Vec<Value> = self
            .drives
            .iter()
            .map(|d| {
                json!({ "uuid": d.uuid, "name": d.name, "size": size(d.size), "free": d.free.map(size),
                    "used": d.mounted.as_deref().is_some_and(|at| self.copies.holds_backups(at)) })
            })
            .collect();
        let drive = (!self.settings.drive.is_empty()).then(|| {
            let there = self.chosen();
            json!({ "name": self.settings.name, "there": there.is_some(), "free": there.and_then(|d| d.free).map(size), "size": there.map(|d| size(d.size)) })
        });
        let open = self.open.as_ref().map(|(index, folder, files)| {
            let files: Vec<Value> = files.iter().map(|e| json!({ "name": e.name, "folder": e.folder, "size": if e.folder { String::new() } else { size(e.size) } })).collect();
            json!({ "index": index, "folder": folder, "files": files })
        });
        json!({
            "drives": drives,
            "drive": drive,
            "protected": self.settings.protected,
            "last": self.times.last,
            "daily": self.settings.daily,
            "dates": self.backups.iter().map(|b| plain(&b.time)).collect::<Vec<_>>(),
            "open": open,
            "said": self.said,
            "done": self.done,
            "restored": self.restored,
        })
    }
}

#[cfg(test)]
mod tests;
