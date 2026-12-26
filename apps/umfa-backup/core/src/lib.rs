//! Copies of Home on a drive, made and brought back by restic. No Qt here.
//!
//! Everything runs as the person, never as administrator. Nothing is ever
//! written over: what is brought back goes into a new folder.

pub mod daily;
pub mod drives;
mod run;
pub mod sample;
pub mod session;
mod settings;

use run::{run, Ran};
pub use run::Problem;
pub use settings::folder as settings_folder;
use serde_json::Value;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;

/// The folder on the drive
pub const FOLDER: &str = "Umfa Backup";
/// Marks the backups made here, so that nothing else on the drive is thinned out
const TAG: &str = "umfa";

/// Left out of a backup, from the top of Home: what can be made or fetched again,
/// what was thrown away, and the backup's own remembered password
pub const LEFT_OUT: [&str; 5] =
    [".cache", ".var/app/*/cache", ".local/share/Trash", ".local/share/flatpak", ".config/umfa-backup/password"];

#[derive(Debug, Clone, PartialEq)]
pub struct Progress {
    /// From 0 to 1
    pub done: f64,
    /// The file being worked on, where restic says
    pub current: String,
}

/// What a backup did
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Made {
    /// Files looked at
    pub files: u64,
    /// Bytes the drive took on
    pub added: u64,
    /// Some files could not be read, and so are not in it
    pub some_unread: bool,
}

/// One date that can be gone back to
#[derive(Debug, Clone, PartialEq)]
pub struct Backup {
    pub id: String,
    /// "2026-12-26T10:42:07…", in local time
    pub time: String,
    /// Where Home was then, which on another computer may be somewhere else
    pub home: String,
    /// The computer it was made on
    pub computer: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub name: String,
    pub folder: bool,
    pub size: u64,
}

pub fn progress_in(line: &str) -> Option<Progress> {
    let read: Value = serde_json::from_str(line).ok()?;
    (read["message_type"] == "status").then(|| Progress {
        done: read["percent_done"].as_f64().unwrap_or(0.0).clamp(0.0, 1.0),
        current: read["current_files"][0].as_str().unwrap_or("").to_string(),
    })
}

/// `restic snapshots --json`, newest first
pub fn backups_in(json: &str) -> Result<Vec<Backup>, Problem> {
    let read: Value = serde_json::from_str(json).map_err(|e| Problem::Other(format!("The list of backups could not be read: {e}")))?;
    let list = read.as_array().ok_or_else(|| Problem::Other("The list of backups could not be read.".into()))?;
    let mut found: Vec<Backup> = list
        .iter()
        .filter_map(|s| {
            Some(Backup {
                id: s["id"].as_str()?.into(),
                time: s["time"].as_str()?.into(),
                home: s["paths"][0].as_str()?.into(),
                computer: s["hostname"].as_str().unwrap_or("").into(),
            })
        })
        .collect();
    found.sort_by(|a, b| b.time.cmp(&a.time));
    Ok(found)
}

/// What lies directly in `folder`, from the lines of `restic ls --json`
pub fn entries_in<'a>(lines: impl Iterator<Item = &'a str>, folder: &str) -> Vec<Entry> {
    let mut found: Vec<Entry> = lines
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|node| {
            let path = Path::new(node["path"].as_str()?);
            (path.parent() == Some(Path::new(folder))).then(|| Entry {
                name: path.file_name().unwrap_or_default().to_string_lossy().into_owned(),
                folder: node["type"] == "dir",
                size: node["size"].as_u64().unwrap_or(0),
            })
        })
        .collect();
    found.sort_by_key(|e| (!e.folder, e.name.to_lowercase()));
    found
}

/// A path from the top of Home that cannot lead out of it. Empty means all of it
fn inside_home(what: &str) -> Result<&Path, Problem> {
    let path = Path::new(what);
    if path.components().all(|c| matches!(c, Component::Normal(_))) {
        return Ok(path);
    }
    Err(Problem::Other("That is not a file in the backup.".into()))
}

/// restic reads a name to include as a pattern; this makes it mean only itself
fn literally(name: &str) -> String {
    name.chars().flat_map(|c| matches!(c, '*' | '?' | '[' | ']' | '\\').then_some('\\').into_iter().chain([c])).collect()
}

/// "Restored 2026-12-26", with a number if there is one already
fn new_folder(into: &Path, date: &str) -> PathBuf {
    let name = format!("Restored {date}");
    let mut path = into.join(&name);
    let mut number = 2;
    while path.symlink_metadata().is_ok() {
        path = into.join(format!("{name} ({number})"));
        number += 1;
    }
    path
}

/// The backups on one drive
pub struct Store {
    pub program: String,
    /// Where the drive is mounted
    pub drive: PathBuf,
    /// None where the person has switched the password off
    pub password: Option<String>,
    /// restic's cache, where not the usual `~/.cache/restic`
    pub cache: Option<PathBuf>,
}

impl Store {
    pub fn new(drive: &Path, password: Option<&str>) -> Store {
        Store { program: "restic".into(), drive: drive.into(), password: password.map(Into::into), cache: None }
    }

    fn folder(&self) -> PathBuf {
        self.drive.join(FOLDER)
    }

    /// Does the drive already hold backups
    pub fn exists(&self) -> bool {
        self.folder().join("config").is_file()
    }

    fn restic(&self, arguments: &[&str]) -> Command {
        let mut command = Command::new(&self.program);
        command.arg("--repo").arg(self.folder()).arg("--json");
        // Only what is said here counts, whatever the surroundings say
        for name in ["RESTIC_REPOSITORY", "RESTIC_REPOSITORY_FILE", "RESTIC_PASSWORD", "RESTIC_PASSWORD_FILE", "RESTIC_PASSWORD_COMMAND"] {
            command.env_remove(name);
        }
        match &self.password {
            // Not on the command line, where other programs could read it
            Some(password) => command.env("RESTIC_PASSWORD", password),
            None => command.arg("--insecure-no-password"),
        };
        if let Some(cache) = &self.cache {
            command.env("RESTIC_CACHE_DIR", cache);
        }
        command.env("RESTIC_PROGRESS_FPS", "4").args(arguments);
        command
    }

    /// Everything a command printed
    fn ask(&self, arguments: &[&str]) -> Result<String, Problem> {
        let mut said = String::new();
        run(self.restic(arguments), &AtomicBool::new(false), &mut |line| {
            said.push_str(line);
            said.push('\n');
        })?;
        Ok(said)
    }

    fn there(&self) -> Result<(), Problem> {
        self.exists().then_some(()).ok_or(Problem::NotThere)
    }

    /// Readies the drive, or checks that the password opens what is already on it
    pub fn set_up(&self) -> Result<(), Problem> {
        if self.password.as_deref() == Some("") {
            return Err(Problem::Other("Enter a password, or switch the password off.".into()));
        }
        if !self.drive.is_dir() {
            return Err(Problem::NotThere);
        }
        if self.exists() {
            return self.ask(&["cat", "config"]).map(drop);
        }
        self.ask(&["init"]).map(drop)
    }

    pub fn back_up(&self, home: &Path, stop: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Result<Made, Problem> {
        self.there()?;
        let home = fs::canonicalize(home).map_err(|e| Problem::Other(format!("Home could not be read: {e}")))?;
        let drive = fs::canonicalize(&self.drive).map_err(|_| Problem::NotThere)?;
        // It would copy itself, and be lost with what it copies
        if drive.starts_with(&home) {
            return Err(Problem::Other("The backup drive cannot be inside your Home folder.".into()));
        }
        // A lock left by a drive pulled out. restic removes only those nothing holds
        let _ = self.ask(&["unlock"]);
        let mut command = self.restic(&["backup", "--tag", TAG]);
        for left in LEFT_OUT {
            command.arg("--exclude").arg(home.join(left));
        }
        command.arg("--").arg(&home);
        let mut made = Made::default();
        let ran = run(command, stop, &mut |line| {
            if let Some(now) = progress_in(line) {
                progress(now);
            } else if let Ok(read) = serde_json::from_str::<Value>(line) {
                if read["message_type"] == "summary" {
                    made.files = read["total_files_processed"].as_u64().unwrap_or(0);
                    made.added = read["data_added"].as_u64().unwrap_or(0);
                }
            }
        });
        made.some_unread = ran? == Ran::SomeUnread;
        Ok(made)
    }

    /// Every date on the drive, newest first
    pub fn backups(&self) -> Result<Vec<Backup>, Problem> {
        self.there()?;
        backups_in(&self.ask(&["snapshots", "--tag", TAG])?)
    }

    /// What `backup` holds in `folder`, a path from the top of Home
    pub fn files(&self, backup: &Backup, folder: &str) -> Result<Vec<Entry>, Problem> {
        self.there()?;
        let mut path = PathBuf::from(&backup.home);
        // Joining nothing would add a "/" at the end, which restic does not list by
        if !folder.is_empty() {
            path.push(inside_home(folder)?);
        }
        let path = path.to_string_lossy().into_owned();
        Ok(entries_in(self.ask(&["ls", &backup.id, &path])?.lines(), &path))
    }

    /// Brings `what` (a path from the top of Home; empty for everything) into a
    /// new folder under `into`, and says which
    pub fn bring_back(&self, backup: &Backup, what: &str, into: &Path, stop: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Result<PathBuf, Problem> {
        self.there()?;
        let what = inside_home(what)?;
        let target = new_folder(into, backup.time.get(..10).unwrap_or("backup"));
        let mut from = PathBuf::from(&backup.home);
        if let Some(parent) = what.parent().filter(|p| !p.as_os_str().is_empty()) {
            from.push(parent);
        }
        let from = format!("{}:{}", backup.id, from.to_string_lossy());
        let mut command = self.restic(&["restore", &from]);
        command.arg("--target").arg(&target);
        let name = what.file_name().map(|n| n.to_string_lossy().into_owned());
        if let Some(name) = &name {
            command.arg("--include").arg(format!("/{}", literally(name)));
        }
        let ran = run(command, stop, &mut |line| {
            if let Some(now) = progress_in(line) {
                progress(now);
            }
        })?;
        // Asked for something that is not there, restic brings nothing and is content
        if ran != Ran::All || name.is_some_and(|name| target.join(name).symlink_metadata().is_err()) {
            return Err(Problem::Other("Not everything could be brought back.".into()));
        }
        Ok(target)
    }

    /// Keeps 7 daily, 4 weekly and 12 monthly backups, and frees what the rest
    /// held. While there is room, restic keeps the very first one too
    pub fn tidy(&self, stop: &AtomicBool) -> Result<(), Problem> {
        self.there()?;
        let command = self.restic(&[
            "forget", "--tag", TAG, "--group-by", "host,tags", "--keep-daily", "7", "--keep-weekly", "4", "--keep-monthly", "12", "--prune",
        ]);
        run(command, stop, &mut |_| {}).map(drop)
    }
}

#[cfg(test)]
mod tests;
