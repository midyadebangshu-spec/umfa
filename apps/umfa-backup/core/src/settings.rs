//! What is remembered between runs: which drive, and its password, so that a
//! backup does not ask. Only the person can read them.

use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Settings {
    /// The chosen drive's ID; empty where none is
    pub drive: String,
    /// Its name, to ask for it by when it is not plugged in
    pub name: String,
    pub protected: bool,
    /// When the last backup was made, "2026-12-26T10:42:00"
    pub last: String,
}

/// `~/.config/umfa-backup`
pub fn folder() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(".config"))
        .join("umfa-backup")
}

pub fn load(folder: &Path) -> (Settings, Option<String>) {
    let read: Value = fs::read_to_string(folder.join("settings.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    let text = |name: &str| read[name].as_str().unwrap_or("").to_string();
    let settings = Settings { drive: text("drive"), name: text("name"), protected: read["protected"] == true, last: text("last") };
    (settings, fs::read_to_string(folder.join("password")).ok())
}

/// Written so that no one else can read it, even for a moment
fn private(path: &Path, text: &str) -> std::io::Result<()> {
    let mut file = fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(path)?;
    file.set_permissions(fs::Permissions::from_mode(0o600))?;
    file.write_all(text.as_bytes())
}

pub fn save(folder: &Path, settings: &Settings, password: Option<&str>) -> std::io::Result<()> {
    fs::create_dir_all(folder)?;
    let text = json!({ "drive": settings.drive, "name": settings.name, "protected": settings.protected, "last": settings.last });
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
        let settings = Settings { drive: "U1".into(), name: "Stick".into(), protected: true, last: "2026-12-26T10:00:00".into() };
        save(&at, &settings, Some(" spaces kept ")).unwrap();
        assert_eq!(load(&at), (settings, Some(" spaces kept ".into())));
        for name in ["settings.json", "password"] {
            assert_eq!(fs::metadata(at.join(name)).unwrap().permissions().mode() & 0o777, 0o600, "{name}");
        }
        save(&at, &Settings::default(), None).unwrap();
        assert_eq!(load(&at), (Settings::default(), None));
        fs::remove_dir_all(at).unwrap();
    }
}
