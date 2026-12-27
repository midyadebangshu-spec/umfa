//! What the panel's apps menu asks of the computer.
//!
//!     umfa-apps list          the installed apps and the wallpaper, as JSON
//!     umfa-apps open <file>   start one of those apps
//!     umfa-apps help <file>   open Umfa Help about one of them

use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use umfa_search_core::{self as system, Entry, Kind};

/// The apps a menu shows, A to Z. Settings pages are left to Settings and Search.
fn menu(mut entries: Vec<Entry>) -> Vec<Entry> {
    entries.retain(|e| e.kind == Kind::App);
    entries.sort_by_cached_key(|e| (e.name.to_lowercase(), e.target.clone()));
    entries
}

fn installed() -> Vec<Entry> {
    let lang = std::env::var("LANG").unwrap_or_default();
    let lang = lang.split(['_', '.']).next().unwrap_or_default();
    menu(system::load_apps(&system::app_folders(), lang))
}

fn listing(apps: &[Entry], wallpaper: Option<String>) -> String {
    let home = system::home();
    let apps: Vec<_> = apps
        .iter()
        .map(|a| serde_json::json!({ "name": a.name, "icon": a.icon, "file": a.target, "words": a.keywords,
            "removable": system::removable(Path::new(&a.target), &home) }))
        .collect();
    serde_json::json!({ "apps": apps, "wallpaper": wallpaper.unwrap_or_default() }).to_string()
}

/// What Help calls an app: its menu entry's name without ".desktop"
fn about(file: &str) -> Option<String> {
    let id = Path::new(file).file_name()?.to_str()?.strip_suffix(".desktop")?;
    Some(format!("--about=apps:{id}"))
}

fn run(args: &[String]) -> Result<(), String> {
    match args {
        [word] if word == "list" => {
            let wallpaper = system::wallpaper().map(|p| system::file_url(&p));
            println!("{}", listing(&installed(), wallpaper));
            Ok(())
        }
        [word, file] if word == "open" => {
            // Only what the menu lists can be started this way
            let apps = installed();
            let app = apps.iter().find(|a| &a.target == file).ok_or("that is not an installed app")?;
            system::open(app).and_then(|mut child| child.wait()).map_err(|e| format!("could not start it: {e}"))?;
            Ok(())
        }
        [word, file] if word == "help" => {
            let apps = installed();
            let about = apps.iter().find(|a| &a.target == file).and_then(|a| about(&a.target)).ok_or("that is not an installed app")?;
            // Left running: the menu is not to wait for it to be closed
            Command::new("umfa-help").arg(about).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
                .map(drop)
                .map_err(|e| format!("could not start Help: {e}"))
        }
        _ => Err("usage: umfa-apps list | open <file> | help <file>".into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, extra: &str) -> Entry {
        let text = format!("[Desktop Entry]\nType=Application\nExec=x\nName={name}\n{extra}");
        system::parse_desktop(&text, &format!("/a/{name}.desktop"), "en").unwrap()
    }

    #[test]
    fn lists_apps_from_a_to_z_without_settings_pages() {
        let kcm = system::parse_desktop("[Desktop Entry]\nType=Application\nExec=x\nName=Sound", "/a/kcm_sound.desktop", "en").unwrap();
        let apps = menu(vec![entry("store", ""), kcm, entry("Files", "Keywords=folder;")]);
        assert_eq!(apps.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["Files", "store"]);
        let read: serde_json::Value = serde_json::from_str(&listing(&apps, None)).unwrap();
        assert_eq!(read["apps"][0]["file"], "/a/Files.desktop");
        assert!(read["apps"][0]["words"].as_str().unwrap().contains("folder"));
        assert_eq!(read["wallpaper"], "");
    }

    #[test]
    fn opens_nothing_that_is_not_listed() {
        assert!(run(&["open".into(), "/nowhere/x.desktop".into()]).is_err());
        assert!(run(&["help".into(), "/nowhere/x.desktop".into()]).is_err());
        assert_eq!(about("/usr/share/applications/org.kde.dolphin.desktop").as_deref(), Some("--about=apps:org.kde.dolphin"));
        assert_eq!(about("/a/notes.txt"), None);
        assert!(run(&[]).is_err());
    }
}
