//! What the Windows App Helper shows for a file, and what its buttons do.
//! No Qt here, and nothing here talks to the network.

pub mod file;
pub mod known;

use file::Kind;
use known::{Advice, Source};
use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

/// Where this computer keeps its programs; tests use folders of their own
pub struct Places {
    pub path: Vec<PathBuf>,
    pub applications: Vec<PathBuf>,
    pub flatpaks: Vec<PathBuf>,
}

impl Places {
    pub fn system() -> Self {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        let mut path: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
        path.push("/usr/bin".into());
        Places {
            path,
            applications: vec![home.join(".local/share/applications"), "/usr/local/share/applications".into(), "/usr/share/applications".into()],
            flatpaks: vec![home.join(".local/share/flatpak/app"), "/var/lib/flatpak/app".into()],
        }
    }

    pub fn wine(&self) -> Option<PathBuf> {
        ["wine", "wine-stable"].iter().flat_map(|name| self.path.iter().map(move |folder| folder.join(name))).find(|candidate| {
            std::fs::metadata(candidate).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        })
    }

    fn desktop_file(&self, name: &str) -> Option<PathBuf> {
        self.applications.iter().map(|folder| folder.join(name)).find(|path| path.is_file())
    }

    fn has_flatpak(&self, id: &str) -> bool {
        self.flatpaks.iter().any(|folder| folder.join(id).join("current").exists())
    }
}

/// A program to start, with its arguments
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub folder: Option<PathBuf>,
}

impl Action {
    fn new(program: impl Into<PathBuf>, args: &[&str]) -> Self {
        Action { program: program.into(), args: args.iter().map(OsString::from).collect(), folder: None }
    }

    /// Started on its own, so that it stays open when the helper closes
    pub fn start(&self) -> std::io::Result<std::process::Child> {
        let mut command = Command::new(&self.program);
        command.args(&self.args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0);
        // Set for this dialog's own screen only, not for what it starts
        command.env_remove("QML_DISABLE_DISK_CACHE");
        if let Some(folder) = &self.folder {
            command.current_dir(folder);
        }
        command.spawn()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// The file can be run
    Ready,
    NoWine,
    /// The file cannot be run, and the message says why
    Stopped,
}

#[derive(Debug, Clone)]
pub struct Suggestion {
    pub title: String,
    pub text: String,
    /// Empty when there is nothing to press
    pub button: String,
    pub action: Option<Action>,
}

#[derive(Debug, Clone)]
pub struct Screen {
    pub state: State,
    pub file_name: String,
    /// Kind, size and folder
    pub detail: String,
    pub message: String,
    pub suggestion: Option<Suggestion>,
    /// What "Run with Wine" starts; set only when the state is Ready
    pub run: Option<Action>,
}

pub const WARNING: &str = "Not every Windows program works. One you run here can read and change your files, \
like any program of yours. Only run it if you trust where it came from.";

fn suggest(file_name: &str, places: &Places) -> Option<Suggestion> {
    let known = known::find(file_name)?;
    let (name, source, text) = match known.advice {
        Advice::Unneeded(text) => {
            return Some(Suggestion { title: "You do not need this".into(), text: text.into(), button: String::new(), action: None })
        }
        Advice::Same { name, source } => {
            (name, source, format!("This looks like {}. A version made for Linux works better than this one.", known.windows_name))
        }
        Advice::Other { name, source, does } => (name, source, format!("This looks like {}. {name} {does}.", known.windows_name)),
    };
    let (button, action) = match source {
        Source::Flathub(id) if places.has_flatpak(id) => (format!("Open {name}"), Some(Action::new("flatpak", &["run", id]))),
        Source::Flathub(id) => (format!("Get {name}"), Some(Action::new("xdg-open", &[&format!("appstream://{id}")]))),
        Source::Desktop(entry) => match places.desktop_file(entry) {
            // KDE's own launcher understands every kind of .desktop file
            Some(path) => (format!("Open {name}"), Some(Action::new("kioclient", &["exec", &path.to_string_lossy()]))),
            None => (String::new(), None),
        },
    };
    let title = if source_is_here(source, places) { format!("{name} is already here") } else { format!("Use {name} instead") };
    Some(Suggestion { title, text, button, action })
}

fn source_is_here(source: Source, places: &Places) -> bool {
    match source {
        Source::Flathub(id) => places.has_flatpak(id),
        Source::Desktop(entry) => places.desktop_file(entry).is_some(),
    }
}

/// Everything the dialog shows for `path`. Nothing is started here.
pub fn screen(path: &Path, places: &Places) -> Screen {
    // A full path cannot be mistaken for an option
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let file_name = path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned());
    let mut screen = Screen { state: State::Stopped, file_name, detail: String::new(), message: String::new(), suggestion: None, run: None };

    let (kind, bytes) = match file::kind(&path).and_then(|kind| Ok((kind, std::fs::metadata(&path)?.len()))) {
        Ok(found) => found,
        Err(_) => {
            screen.message = "This file could not be read. It may have been moved or deleted.".into();
            return screen;
        }
    };
    let label = match kind {
        Kind::Program | Kind::OldProgram => "Windows program",
        Kind::Installer => "Windows installer",
        Kind::Library => "Part of a Windows program",
        Kind::ForArm => "Windows program for ARM",
        Kind::NotWindows => "Unknown file",
    };
    let folder = path.parent().and_then(Path::file_name).map(|n| format!(" · in {}", n.to_string_lossy())).unwrap_or_default();
    screen.detail = format!("{label} · {}{folder}", file::size(bytes));

    screen.message = match kind {
        Kind::Library => "This is a part of another program. It cannot be opened on its own.".into(),
        Kind::ForArm => "This was made for computers with ARM processors, and cannot run on this one.".into(),
        Kind::NotWindows => "This does not look like a Windows program. It may be damaged, or only partly downloaded.".into(),
        Kind::OldProgram => "This is a very old kind of program, and may well not start.".into(),
        Kind::Program | Kind::Installer => String::new(),
    };
    if matches!(kind, Kind::Library | Kind::ForArm | Kind::NotWindows) {
        return screen;
    }
    screen.suggestion = suggest(&screen.file_name, places);

    let Some(wine) = places.wine() else {
        screen.state = State::NoWine;
        screen.message = "Wine, which runs Windows programs, is not installed on this computer. Install it from Discover, then open this file again.".into();
        return screen;
    };
    // Wine's "start" picks the Windows installer service for a .msi and waits for it
    let mut args: Vec<OsString> = Vec::new();
    if kind == Kind::Installer {
        args.extend(["start", "/wait", "/unix"].map(OsString::from));
    }
    args.push(path.clone().into_os_string());
    screen.run = Some(Action { program: wine, args, folder: path.parent().map(Path::to_path_buf) });
    screen.state = State::Ready;
    screen
}

/// What became of a program started a moment ago
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Too early to say
    Waiting,
    /// It ran, or is still running: the helper has nothing more to do
    Close,
    /// It stopped with an error before anyone could have used it
    Failed,
}

pub const PATIENCE: Duration = Duration::from_secs(10);

/// `succeeded` is `None` while the program is still running
pub fn outcome(succeeded: Option<bool>, waited: Duration) -> Outcome {
    match succeeded {
        Some(true) => Outcome::Close,
        Some(false) if waited < PATIENCE => Outcome::Failed,
        Some(false) => Outcome::Close,
        None if waited < PATIENCE => Outcome::Waiting,
        None => Outcome::Close,
    }
}

pub fn open_discover() -> Action {
    Action::new("plasma-discover", &["--search", "wine"])
}

/// Umfa starts dark, so only a scheme that says it is light counts as light
pub fn dark(kdeglobals: &str) -> bool {
    let mut group = "";
    for line in kdeglobals.lines().map(str::trim) {
        if line.starts_with('[') {
            group = line;
        } else if group == "[General]" {
            if let Some(scheme) = line.strip_prefix("ColorScheme=") {
                return !scheme.contains("Light");
            }
        }
    }
    true
}

pub fn prefers_dark() -> bool {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    dark(&std::fs::read_to_string(config.join("kdeglobals")).unwrap_or_default())
}
