//! An app that will not open. The person picks it; this looks at whether it is
//! already running unseen, whether parts of it are missing, and what it says
//! when opened. Its settings can be reset, keeping a copy (Store apps only).

use crate::slow::entry;
use crate::space::{drive, live, Space, HELPER};
use crate::{finish, line, run_all, Check};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use umfa_quick::ask;

type Finding = crate::Finding<Fix>;

/// How long an app that fails usually takes to close again
const WATCH: Duration = Duration::from_secs(6);

#[derive(Clone, Debug, PartialEq, Default)]
pub struct App {
    /// The menu entry's name without ".desktop"
    pub id: String,
    pub name: String,
    /// The menu entry itself
    pub entry: PathBuf,
    /// Installed from the Store, so its settings are in a folder of its own
    pub flatpak: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Apps {
    pub list: Vec<App>,
    pub chosen: Option<String>,
    pub running: bool,
    /// A program or part it needs is not there
    pub missing: bool,
    pub disk_full: bool,
    /// What it said when it closed at once after being opened here
    pub failed: Option<String>,
}

impl Apps {
    pub fn app(&self) -> Option<&App> {
        self.list.iter().find(|a| Some(&a.id) == self.chosen.as_ref())
    }
}

/// The words of an "Exec=" line, without the places for file names
pub fn command(exec: &str) -> Vec<String> {
    let mut words = Vec::new();
    let (mut word, mut quoted) = (String::new(), false);
    for c in exec.chars().chain([' ']) {
        match c {
            '"' => quoted = !quoted,
            ' ' if !quoted => {
                let done = std::mem::take(&mut word);
                // "%U" and the like, and Flatpak's "@@" around them
                if !done.is_empty() && !done.starts_with('%') && !done.starts_with("@@") {
                    words.push(done);
                }
            }
            c => word.push(c),
        }
    }
    words
}

fn value(text: &str, wanted: &str) -> Option<String> {
    let group = text.lines().skip_while(|l| l.trim() != "[Desktop Entry]").skip(1).take_while(|l| !l.starts_with('['));
    group.filter_map(|row| row.split_once('=')).find(|(key, _)| key.trim() == wanted).map(|(_, v)| v.trim().to_string())
}

/// Whether this entry is an app a person would look for in the menu
pub fn listed(text: &str) -> bool {
    let is = |key: &str, what: &str| value(text, key).as_deref() == Some(what);
    is("Type", "Application") && !is("NoDisplay", "true") && !is("Hidden", "true") && !is("Terminal", "true") && value(text, "OnlyShowIn").is_none()
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}

fn installed() -> Vec<App> {
    let own = home().join(".local/share");
    let folders = [
        (own.join("applications"), false),
        (own.join("flatpak/exports/share/applications"), true),
        (PathBuf::from("/usr/local/share/applications"), false),
        (PathBuf::from("/var/lib/flatpak/exports/share/applications"), true),
        (PathBuf::from("/usr/share/applications"), false),
    ];
    let mut seen = std::collections::HashSet::new();
    let mut apps = Vec::new();
    for (folder, flatpak) in folders {
        for file in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = file.path();
            let Some(id) = path.file_name().and_then(|n| n.to_str()?.strip_suffix(".desktop")).map(str::to_string) else { continue };
            // The first of a name wins, as in the menu
            if !seen.insert(id.clone()) || id == "org.umfa.help" {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            if listed(&text) {
                let Some((name, _)) = entry(&text) else { continue };
                apps.push(App { id, name, entry: path, flatpak });
            }
        }
    }
    apps.sort_by_key(|a| a.name.to_lowercase());
    apps
}

fn words_of(app: &App) -> Vec<String> {
    std::fs::read_to_string(&app.entry).ok().and_then(|t| value(&t, "Exec")).map(|e| command(&e)).unwrap_or_default()
}

/// The program's own name: past "env" and any "NAME=value" before it
fn program(words: &[String]) -> Option<&str> {
    words.iter().map(String::as_str).find(|w| *w != "env" && !w.starts_with('-') && !w.contains('='))
}

fn exists(program: &str) -> bool {
    if program.contains('/') {
        return Path::new(program).exists();
    }
    std::env::var_os("PATH").is_some_and(|path| std::env::split_paths(&path).any(|folder| folder.join(program).exists()))
}

fn running(app: &App) -> bool {
    if app.flatpak {
        return ask("flatpak", &["ps", "--columns=application"]).is_some_and(|rows| rows.lines().any(|r| r.trim() == app.id));
    }
    !processes(app).is_empty()
}

/// Monitor's apps that are this one and may be closed: (pid, start)
fn processes(app: &App) -> Vec<(u32, u64)> {
    let words = words_of(app);
    let Some(name) = program(&words).and_then(|p| Path::new(p).file_name()?.to_str()) else { return Vec::new() };
    // The system keeps only the first fifteen letters of a program's name
    let short: String = name.chars().take(15).collect();
    let now = umfa_monitor_core::Monitor::new(false).read();
    now["apps"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|a| a["why"] == "" && a["program"] == short.as_str())
        .filter_map(|a| Some((a["pid"].as_u64()? as u32, a["start"].as_str()?.parse().ok()?)))
        .collect()
}

fn missing(app: &App) -> bool {
    if app.flatpak {
        let said = |words: &[&str]| finish("flatpak", &line(words), Duration::from_secs(20));
        return match said(&["info", "--show-runtime", &app.id]) {
            Some((true, runtime)) => said(&["info", &format!("runtime/{}", runtime.trim())]).is_some_and(|done| !done.0),
            Some((false, _)) => true,
            None => false,
        };
    }
    program(&words_of(app)).is_some_and(|p| !exists(p))
}

fn look_at(mut now: Apps) -> Apps {
    let (total, free) = drive(&home().to_string_lossy());
    now.disk_full = free < 1_000_000_000 && Space { total, free, live: live(), ..Space::default() }.full();
    let Some(app) = now.app().cloned() else {
        (now.running, now.missing) = (false, false);
        return now;
    };
    now.missing = missing(&app);
    now.running = running(&app);
    now
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    Close(String),
    Repair(String),
    /// Move the app's settings aside
    Reset(String),
    /// Put the newest copy back
    Restore(String),
    MakeRoom,
}

/// Where a Store app keeps its settings
fn settings_of(id: &str) -> PathBuf {
    home().join(".var/app").join(id).join("config")
}

fn moment() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

const KEPT: &str = "config.before-help-";

/// Moves the settings aside, never deleting
fn set_aside(folder: &Path, at: u64) -> bool {
    let copy = folder.with_file_name(format!("{KEPT}{at}"));
    folder.exists() && !copy.exists() && std::fs::rename(folder, copy).is_ok()
}

/// Puts the newest copy back where it was
fn put_back(folder: &Path) -> bool {
    let copies = folder.parent().and_then(|p| std::fs::read_dir(p).ok()).into_iter().flatten().flatten();
    let newest = copies.filter_map(|e| Some((e.file_name().to_str()?.strip_prefix(KEPT)?.parse::<u64>().ok()?, e.path()))).max();
    let Some((_, copy)) = newest else { return false };
    // What the app has made since is kept too
    if folder.exists() && std::fs::rename(folder, folder.with_file_name(format!("config.after-reset-{}", moment()))).is_err() {
        return false;
    }
    std::fs::rename(copy, folder).is_ok()
}

/// The package a file belongs to, from `dpkg -S`
pub fn owner(said: &str) -> Option<&str> {
    said.lines().next()?.split_once(": ").map(|(package, _)| package.split([':', ',']).next().unwrap_or(package))
}

fn repair(app: &App) -> bool {
    let long = Duration::from_secs(30 * 60);
    if app.flatpak {
        let said = |word: &str| ask("flatpak", &["info", word, &app.id]).map(|s| s.trim().to_string()).filter(|s| !s.is_empty() && !s.starts_with('-'));
        let (Some(origin), Some(exact)) = (said("--show-origin"), said("--show-ref")) else { return false };
        let place = if app.entry.starts_with(home()) { "--user" } else { "--system" };
        return run_all(&[line(&["flatpak", "install", place, "--reinstall", "--noninteractive", "-y", &origin, &exact])], long);
    }
    let Some(found) = ask("dpkg", &["-S", &app.entry.to_string_lossy()]) else { return false };
    owner(&found).is_some_and(|package| run_all(&[line(&["pkexec", HELPER, "reinstall", package])], long))
}

const PARTS: usize = 1;
const OPENING: usize = 2;

fn way(app: &App, at: Option<(usize, &str, &str)>) -> Vec<Value> {
    crate::way(&[("app", "App", &app.name), ("box", "Its parts", "All there"), ("done", "Opening", "Nothing in the way")], at)
}

pub fn diagnose(now: &Apps) -> Finding {
    let Some(app) = now.app() else {
        return Finding::absent("Which app will not open?", "Choose it below.", "Umfa looks at what is stopping it.");
    };
    let name = &app.name;
    if now.missing {
        return Finding::wrong(&format!("{name} is missing a part"), "Something it needs is not there.", "Repairing downloads it again, so you need to be online. Your files are not touched.",
                              way(app, Some((PARTS, "Its parts", "Missing")))).with("Repair it", Fix::Repair(app.id.clone()));
    }
    if now.running {
        return Finding::wrong(&format!("{name} is already running"), "It may be stuck without a window.", "Cannot see it anywhere? Close it completely, then open it again. Unsaved work in it is lost.",
                              way(app, Some((OPENING, "Opening", "Already running")))).with("Close it completely", Fix::Close(app.id.clone())).maybe();
    }
    if now.disk_full {
        return Finding::wrong("The disk is full", "Apps cannot start without some room.", "", way(app, Some((OPENING, "Opening", "No room")))).with("Make room", Fix::MakeRoom);
    }
    if let Some(said) = &now.failed {
        let found = Finding::wrong(&format!("{name} closed as soon as it opened"), "It could not start.", &format!("It said: {said}"), way(app, Some((OPENING, "Opening", "Closed at once"))));
        return if app.flatpak {
            found.with("Reset its settings", Fix::Reset(app.id.clone()))
        } else {
            found.with("Repair it", Fix::Repair(app.id.clone()))
        };
    }
    Finding::fine(&format!("Nothing is stopping {name}"), "Its parts are all there.", "Try opening it from here: if it closes again, Umfa sees what it says.", way(app, None))
}

pub fn sample(which: &str) -> Option<Apps> {
    let app = |id: &str, name: &str, flatpak| App { id: id.into(), name: name.into(), entry: PathBuf::new(), flatpak };
    let list = vec![app("org.example.Paint", "Paint", true), app("org.umfa.videos", "Videos", false), app("firefox", "Firefox", false)];
    let fine = Apps { list, chosen: Some("org.example.Paint".into()), ..Apps::default() };
    Some(match which {
        "app-none" => Apps { chosen: None, ..fine },
        "app-running" => Apps { running: true, ..fine },
        "app-broken" => Apps { missing: true, ..fine },
        "app-failed" => Apps { failed: Some("could not read its settings".into()), ..fine },
        "app-ok" => fine,
        _ => return None,
    })
}

pub struct Checks;

impl Check for Checks {
    type State = Apps;
    type Fix = Fix;

    fn sample(which: &str) -> Option<Apps> {
        sample(which)
    }

    fn well() -> Apps {
        sample("app-none").unwrap_or_default()
    }

    fn read() -> Apps {
        Apps { list: installed(), ..Apps::default() }
    }

    fn refresh(before: &Apps) -> Apps {
        look_at(Apps { chosen: before.chosen.clone(), failed: before.failed.clone(), ..Self::read() })
    }

    fn pick(now: &mut Apps, what: &str, real: bool) {
        now.chosen = (!what.is_empty()).then(|| what.to_string());
        now.failed = None;
        if !real {
            (now.running, now.missing) = (false, false);
        }
    }

    fn diagnose(now: &Apps) -> Finding {
        diagnose(now)
    }

    fn run(fix: &Fix) -> bool {
        let find = |id: &str| installed().into_iter().find(|a| a.id == id);
        let done = match fix {
            Fix::Close(id) => find(id).is_some_and(|app| {
                if app.flatpak {
                    run_all(&[line(&["flatpak", "kill", &app.id])], Duration::from_secs(10))
                } else {
                    let ended: Vec<bool> = processes(&app).into_iter().map(|(pid, start)| umfa_monitor_core::end(pid, start, false).is_ok()).collect();
                    !ended.is_empty() && ended.iter().all(|e| *e)
                }
            }),
            Fix::Repair(id) => find(id).is_some_and(|app| repair(&app)),
            Fix::Reset(id) => set_aside(&settings_of(id), moment()),
            Fix::Restore(id) => put_back(&settings_of(id)),
            Fix::MakeRoom => return true,
        };
        std::thread::sleep(Duration::from_millis(1500));
        done
    }

    fn undone(fix: &Fix, _: &Apps) -> Option<Fix> {
        match fix {
            Fix::Reset(id) => Some(Fix::Restore(id.clone())),
            _ => None,
        }
    }

    fn pretend(now: &mut Apps, fix: &Fix) {
        match fix {
            Fix::Close(_) => now.running = false,
            Fix::Repair(_) => (now.missing, now.failed) = (false, None),
            Fix::Reset(_) => now.failed = None,
            Fix::Restore(_) => now.failed = Some("could not read its settings".into()),
            Fix::MakeRoom => {}
        }
    }

    fn opens(fix: &Fix) -> bool {
        *fix == Fix::MakeRoom
    }

    fn goto(fix: &Fix) -> Option<&'static str> {
        (*fix == Fix::MakeRoom).then_some("space")
    }

    fn items(now: &Apps) -> Vec<Value> {
        match now.chosen {
            Some(_) => Vec::new(),
            None => now.list.iter().map(|a| json!([a.id, a.name, null])).collect(),
        }
    }

    /// Repairing and resetting are there even when nothing is seen to be wrong
    fn more(now: &Apps) -> Vec<(String, Fix)> {
        let Some(app) = now.app() else { return Vec::new() };
        let offered = diagnose(now).action.map(|a| a.1);
        let mut more = vec![("Repair it".to_string(), Fix::Repair(app.id.clone()))];
        // Never while it runs: it would write its old settings back
        if app.flatpak && !now.running {
            more.push(("Reset its settings".to_string(), Fix::Reset(app.id.clone())));
        }
        more.retain(|m| Some(&m.1) != offered.as_ref());
        more
    }

    fn trial(now: &Apps) -> Option<(&'static str, &'static str)> {
        let stuck = now.running || now.missing || now.disk_full;
        now.app().filter(|_| !stuck).map(|_| ("Open it", "Opening it, and watching for a few seconds…"))
    }

    fn try_out(now: &mut Apps) -> &'static str {
        let Some(app) = now.app().cloned() else { return "" };
        let words = if app.flatpak { line(&["flatpak", "run", &app.id]) } else { words_of(&app) };
        let Some((first, rest)) = words.split_first() else { return "Umfa does not know how to open it." };
        now.failed = None;
        // What it says goes to a file, so that closing Help cannot disturb the app
        let log = std::env::var_os("XDG_RUNTIME_DIR").map(|d| PathBuf::from(d).join("umfa-help-app.log"));
        let out = log.as_ref().and_then(|path| std::fs::File::create(path).ok()).map_or_else(Stdio::null, Stdio::from);
        let Ok(mut child) = Command::new(first).args(rest).stdin(Stdio::null()).stdout(Stdio::null()).stderr(out).spawn() else {
            now.missing = true;
            return "";
        };
        let began = Instant::now();
        while began.elapsed() < WATCH {
            match child.try_wait() {
                Ok(Some(status)) if !status.success() => {
                    let said = log.and_then(|path| std::fs::read_to_string(path).ok()).unwrap_or_default();
                    let last = said.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("It gave no reason.");
                    now.failed = Some(last.chars().take(160).collect());
                    return "";
                }
                // It handed over to a copy already open, or is a launcher
                Ok(Some(_)) => return "It was asked to open. Can you see it?",
                _ => std::thread::sleep(Duration::from_millis(100)),
            }
        }
        std::thread::spawn(move || child.wait());
        "It is open."
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_menu_entries() {
        assert_eq!(command("env A=1 \"/opt/My App/run\" --new %U"), ["env", "A=1", "/opt/My App/run", "--new"]);
        assert_eq!(program(&command("env A=1 gimp %f")), Some("gimp"));
        assert_eq!(command("flatpak run org.x.Y @@u %U @@"), ["flatpak", "run", "org.x.Y"]);
        assert!(listed("[Desktop Entry]\nType=Application\nName=A\n"));
        assert!(!listed("[Desktop Entry]\nType=Application\nName=A\nNoDisplay=true\n"));
        assert_eq!(owner("libfoo1:amd64: /usr/share/applications/foo.desktop\n"), Some("libfoo1"));
        assert_eq!(owner("gimp: /usr/share/applications/gimp.desktop\n"), Some("gimp"));
    }

    #[test]
    fn resetting_keeps_everything_and_can_be_undone() {
        let root = std::env::temp_dir().join(format!("umfa-help-apps-{}", std::process::id()));
        let config = root.join("config");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::write(config.join("settings"), "old").unwrap();
        assert!(set_aside(&config, 7) && !config.exists());
        std::fs::create_dir_all(&config).unwrap();
        std::fs::write(config.join("settings"), "new").unwrap();
        assert!(put_back(&config));
        assert_eq!(std::fs::read_to_string(config.join("settings")).unwrap(), "old");
        // What was made after the reset is still there
        assert!(std::fs::read_dir(&root).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with("config.after-reset-")));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn offers_repair_and_reset_only_where_they_make_sense() {
        let more = |which: &str| Checks::more(&sample(which).unwrap()).into_iter().map(|m| m.0).collect::<Vec<_>>();
        assert_eq!(more("app-ok"), ["Repair it", "Reset its settings"]);
        assert_eq!(more("app-running"), ["Repair it"]);
        assert_eq!(more("app-failed"), ["Repair it"]);
        assert!(more("app-none").is_empty());
    }
}
