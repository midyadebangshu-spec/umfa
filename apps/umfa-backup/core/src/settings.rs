//! What is remembered between runs: which drive and its password, so that a
//! backup does not ask, and when things last happened. Only the person can read
//! them.
//!
//! The times have a file of their own because the daily run writes them too, and
//! must never put back a choice the person has since changed.

use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::Write;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// The chosen drive's ID; empty where none is
    pub drive: String,
    /// Its name, to ask for it by when it is not plugged in
    pub name: String,
    pub protected: bool,
    /// Back up once a day by itself
    pub daily: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { drive: String::new(), name: String::new(), protected: false, daily: true }
    }
}

/// When things happened with one drive, in seconds since 1970; 0 where never
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Times {
    pub drive: String,
    /// The newest backup's date as shown, "2026-12-26T10:42:00"
    pub last: String,
    /// When the drive was chosen
    pub chosen: u64,
    /// When this computer last finished a backup
    pub done: u64,
    /// When the daily run last said it had failed
    pub warned: u64,
    /// When it last said a backup is overdue
    pub reminded: u64,
}

/// `~/.config/umfa-backup`
pub fn folder() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(".config"))
        .join("umfa-backup")
}

fn read(path: &Path) -> Value {
    fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)
}

pub fn load(folder: &Path) -> (Settings, Option<String>) {
    let read = read(&folder.join("settings.json"));
    let text = |name: &str| read[name].as_str().unwrap_or("").to_string();
    let settings = Settings { drive: text("drive"), name: text("name"), protected: read["protected"] == true, daily: read["daily"] != false };
    (settings, fs::read_to_string(folder.join("password")).ok())
}

/// The times that belong to `drive`: none, if what is kept is another's
pub fn times(folder: &Path, drive: &str) -> Times {
    let read = read(&folder.join("times.json"));
    if read["drive"] != drive {
        return Times { drive: drive.into(), ..Times::default() };
    }
    let at = |name: &str| read[name].as_u64().unwrap_or(0);
    let last = read["last"].as_str().unwrap_or("").into();
    Times { drive: drive.into(), last, chosen: at("chosen"), done: at("done"), warned: at("warned"), reminded: at("reminded") }
}

pub fn save_times(folder: &Path, times: &Times) -> std::io::Result<()> {
    fs::create_dir_all(folder)?;
    let text = json!({ "drive": times.drive, "last": times.last, "chosen": times.chosen, "done": times.done, "warned": times.warned, "reminded": times.reminded });
    private(&folder.join("times.json"), &text.to_string())
}

extern "C" {
    fn flock(fd: i32, operation: i32) -> i32;
}

/// Held while a backup runs, so that the app and the daily run do not both make
/// one. None if it is held already; freed when dropped, or when the program ends
pub fn lock(folder: &Path) -> Option<File> {
    const EXCLUSIVE_WITHOUT_WAITING: i32 = 2 | 4;
    fs::create_dir_all(folder).ok()?;
    let file = fs::OpenOptions::new().write(true).create(true).truncate(false).mode(0o600).open(folder.join("lock")).ok()?;
    // SAFETY: the descriptor is open for as long as `file` lives
    (unsafe { flock(file.as_raw_fd(), EXCLUSIVE_WITHOUT_WAITING) } == 0).then_some(file)
}

/// Written so that no one else can read it, even for a moment, and put in place
/// whole, so that the other program never reads half of it
fn private(path: &Path, text: &str) -> std::io::Result<()> {
    let half = path.with_extension(format!("{}.new", std::process::id()));
    let mut file = fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&half)?;
    file.set_permissions(fs::Permissions::from_mode(0o600))?;
    file.write_all(text.as_bytes())?;
    fs::rename(half, path)
}

pub fn save(folder: &Path, settings: &Settings, password: Option<&str>) -> std::io::Result<()> {
    fs::create_dir_all(folder)?;
    let text = json!({ "drive": settings.drive, "name": settings.name, "protected": settings.protected, "daily": settings.daily });
    private(&folder.join("settings.json"), &text.to_string())?;
    match password {
        Some(password) => private(&folder.join("password"), password),
        None => match fs::remove_file(folder.join("password")) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_them_and_lets_no_one_else_read_them() {
        let at = std::env::temp_dir().join(format!("umfa-backup-settings-{}", std::process::id()));
        let _ = fs::remove_dir_all(&at);
        assert_eq!(load(&at), (Settings::default(), None));
        let settings = Settings { drive: "U1".into(), name: "Stick".into(), protected: true, daily: false };
        save(&at, &settings, Some(" spaces kept ")).unwrap();
        assert_eq!(load(&at), (settings, Some(" spaces kept ".into())));
        for name in ["settings.json", "password"] {
            assert_eq!(fs::metadata(at.join(name)).unwrap().permissions().mode() & 0o777, 0o600, "{name}");
        }
        save(&at, &Settings::default(), None).unwrap();
        assert_eq!(load(&at), (Settings::default(), None));
        fs::remove_dir_all(at).unwrap();
    }

    #[test]
    fn times_are_only_those_of_the_drive_asked_about() {
        let at = std::env::temp_dir().join(format!("umfa-backup-times-{}", std::process::id()));
        let _ = fs::remove_dir_all(&at);
        let times = Times { drive: "U1".into(), last: "2026-12-26T10:00:00".into(), chosen: 1, done: 2, warned: 3, reminded: 4 };
        save_times(&at, &times).unwrap();
        assert_eq!(super::times(&at, "U1"), times);
        assert_eq!(super::times(&at, "U2"), Times { drive: "U2".into(), ..Times::default() });
        fs::remove_dir_all(at).unwrap();
    }

    #[test]
    fn only_one_holds_the_lock() {
        let at = std::env::temp_dir().join(format!("umfa-backup-lock-{}", std::process::id()));
        let first = lock(&at);
        assert!(first.is_some());
        assert!(lock(&at).is_none());
        drop(first);
        assert!(lock(&at).is_some());
        fs::remove_dir_all(at).unwrap();
    }
}
