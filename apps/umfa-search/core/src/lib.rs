//! Umfa's own search over apps, settings and files, with sums and unit changes
//! answered in place. No Qt and no network.

pub mod answer;

use std::collections::{HashSet, VecDeque};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    App,
    Setting,
    Folder,
    File,
    Web,
    /// A sum or a unit change, worked out here
    Answer,
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub kind: Kind,
    pub name: String,
    pub detail: String,
    pub icon: String,
    /// The .desktop file, the file or folder, the web address, or what to copy.
    pub target: String,
    /// Extra words that should find it, in lower case.
    pub keywords: String,
}

/// What a .desktop file says. `None` if it should not be offered.
pub fn parse_desktop(text: &str, path: &str, lang: &str) -> Option<Entry> {
    let id = Path::new(path).file_name()?.to_str()?;
    // Settings pages are hidden from menus, but they are what people search for
    let setting = id.starts_with("kcm_");
    let mut fields = std::collections::HashMap::new();
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with('[') {
            inside = line.trim() == "[Desktop Entry]";
        } else if inside {
            if let Some((key, value)) = line.split_once('=') {
                fields.insert(key.trim(), value.trim());
            }
        }
    }
    let get = |key: &str| {
        let local = format!("{key}[{lang}]");
        fields.get(local.as_str()).or_else(|| fields.get(key)).copied().unwrap_or("")
    };
    let kde = |list: &str| list.split(';').any(|d| d == "KDE");
    if get("Type") != "Application"
        || get("Name").is_empty()
        || get("Exec").is_empty()
        || get("Hidden") == "true"
        || (!setting && get("NoDisplay") == "true")
        || (!get("OnlyShowIn").is_empty() && !kde(get("OnlyShowIn")))
        || kde(get("NotShowIn"))
    {
        return None;
    }
    let detail = if setting { "Settings" } else if get("GenericName").is_empty() { get("Comment") } else { get("GenericName") };
    Some(Entry {
        kind: if setting { Kind::Setting } else { Kind::App },
        name: get("Name").into(),
        detail: detail.into(),
        icon: get("Icon").into(),
        target: path.into(),
        keywords: [get("Keywords"), get("X-KDE-Keywords"), get("GenericName"), get("Comment")]
            .join(" ")
            .replace([';', ','], " ")
            .to_lowercase(),
    })
}

/// Apps and settings pages. An earlier folder wins when two hold the same file name.
pub fn load_apps(folders: &[PathBuf], lang: &str) -> Vec<Entry> {
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for folder in folders {
        let Ok(list) = fs::read_dir(folder) else { continue };
        for item in list.flatten() {
            let path = item.path();
            if path.extension().is_none_or(|e| e != "desktop") || !seen.insert(item.file_name()) {
                continue;
            }
            if let Ok(text) = fs::read_to_string(&path) {
                entries.extend(parse_desktop(&text, &path.to_string_lossy(), lang));
            }
        }
    }
    entries
}

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}

fn config_home() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".config"))
}

pub fn app_folders() -> Vec<PathBuf> {
    let user = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local/share"));
    let system = std::env::var("XDG_DATA_DIRS").unwrap_or_default();
    let system = if system.is_empty() {
        "/usr/local/share:/usr/share:/var/lib/flatpak/exports/share".into()
    } else {
        system
    };
    // The deck's copies of these entries are for Plasma alone: an app is read
    // from where it put its own, which is also what uninstalling goes by
    std::iter::once(user)
        .chain(system.split(':').map(PathBuf::from).filter(|p| p != Path::new(DECK_COPIES)))
        .map(|p| p.join("applications"))
        .collect()
}

/// Where the copies with "Get help" added are kept (`umfa-help-helper deck-menus`)
pub const DECK_COPIES: &str = "/var/lib/umfa/deck";

/// Apps Umfa cannot do without, by their menu entry's name
const NEEDED: [&str; 4] = ["org.kde.dolphin", "systemsettings", "kdesystemsettings", "org.kde.spectacle"];

/// Whether "Uninstall" is offered for the app whose menu entry is `file`: one
/// that the system can take off again, and that Umfa can do without
pub fn removable(file: &Path, home: &Path) -> bool {
    let Some(id) = file.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".desktop")) else {
        return false;
    };
    // The name goes into a command line: plain ones only
    if !id.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
        || id.starts_with("org.umfa.")
        || id.starts_with("org.kde.plasma")
        || NEEDED.contains(&id)
    {
        return false;
    }
    let Some(folder) = file.parent() else { return false };
    folder == Path::new("/usr/share/applications")
        || folder == Path::new("/var/lib/flatpak/exports/share/applications")
        || folder == home.join(".local/share/flatpak/exports/share/applications")
        // An AppImage the Store added
        || (folder == home.join(".local/share/applications") && id.starts_with("umfa-appimage-"))
}

/// Names of files and folders below `root`, nearest first. Hidden ones, build
/// folders and links are left out, and `limit` keeps a huge home folder cheap.
pub fn index_files(root: &Path, limit: usize) -> Vec<Entry> {
    let mut found = Vec::new();
    let mut queue = VecDeque::from([(root.to_path_buf(), 0)]);
    while let Some((folder, depth)) = queue.pop_front() {
        let Ok(list) = fs::read_dir(&folder) else { continue };
        for item in list.flatten() {
            let name = item.file_name().to_string_lossy().into_owned();
            let Ok(kind) = item.file_type() else { continue };
            if name.starts_with('.') || name == "node_modules" || name == "target" || kind.is_symlink() {
                continue;
            }
            if found.len() >= limit {
                return found;
            }
            let path = item.path();
            if kind.is_dir() && depth < 12 {
                queue.push_back((path.clone(), depth + 1));
            }
            let shown = match folder.strip_prefix(root) {
                Ok(rest) if rest.as_os_str().is_empty() => "Home".to_string(),
                Ok(rest) => format!("Home/{}", rest.display()),
                Err(_) => folder.display().to_string(),
            };
            found.push(Entry {
                kind: if kind.is_dir() { Kind::Folder } else { Kind::File },
                icon: icon_for(&name, kind.is_dir()).into(),
                name,
                detail: shown,
                target: path.to_string_lossy().into_owned(),
                keywords: String::new(),
            });
        }
    }
    found
}

pub fn home_files() -> Vec<Entry> {
    index_files(&home(), 200_000)
}

fn icon_for(name: &str, folder: bool) -> &'static str {
    if folder {
        return "folder";
    }
    match name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).as_deref() {
        Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "svg") => "image-x-generic",
        Some("mp4" | "mkv" | "webm" | "avi" | "mov") => "video-x-generic",
        Some("mp3" | "flac" | "ogg" | "wav" | "m4a") => "audio-x-generic",
        Some("pdf") => "application-pdf",
        Some("doc" | "docx" | "odt") => "x-office-document",
        Some("xls" | "xlsx" | "ods" | "csv") => "x-office-spreadsheet",
        Some("zip" | "gz" | "xz" | "7z" | "rar" | "tar") => "package-x-generic",
        _ => "text-x-generic",
    }
}

/// How well an entry answers the words typed; 0 means not at all.
pub fn score(entry: &Entry, query: &str) -> u32 {
    let name = entry.name.to_lowercase();
    let starts_word = |text: &str, word: &str| {
        text.split(|c: char| !c.is_alphanumeric()).any(|part| part.starts_with(word))
    };
    if name == query {
        100
    } else if name.starts_with(query) {
        80
    } else if starts_word(&name, query) {
        60
    } else if name.contains(query) {
        40
    } else if starts_word(&entry.keywords, query) {
        30
    } else if query.split_whitespace().all(|w| name.contains(w) || starts_word(&entry.keywords, w)) {
        20
    } else {
        0
    }
}

fn best<'a>(entries: impl Iterator<Item = &'a Entry>, query: &str, count: usize) -> Vec<Entry> {
    let mut hits: Vec<(u32, &Entry)> = entries.map(|e| (score(e, query), e)).filter(|h| h.0 > 0).collect();
    hits.sort_by(|a, b| {
        b.0.cmp(&a.0).then(a.1.name.len().cmp(&b.1.name.len())).then_with(|| a.1.name.cmp(&b.1.name))
    });
    hits.into_iter().take(count).map(|h| h.1.clone()).collect()
}

pub const DEFAULT_ENGINE: (&str, &str) = ("DuckDuckGo", "https://duckduckgo.com/?q=");

/// The rows to show. The first is the best match, shown large; the rest follow
/// as apps, settings, files and the web. An answer to a sum comes before all.
pub fn search(apps: &[Entry], files: &[Entry], query: &str, engine: (&str, &str)) -> Vec<Entry> {
    let typed = query.trim();
    let query = typed.to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    let mut rows = best(apps.iter().filter(|e| e.kind == Kind::App), &query, 5);
    rows.extend(best(apps.iter().filter(|e| e.kind == Kind::Setting), &query, 4));
    rows.extend(best(files.iter(), &query, 6));
    // On a tie the earlier wins: an app before a setting before a file
    let top = rows.iter().enumerate().rev().max_by_key(|(_, e)| score(e, &query)).map(|(i, _)| i);
    if let Some(top) = top {
        let first = rows.remove(top);
        rows.insert(0, first);
    }
    if let Some(found) = answer::answer(typed) {
        rows.insert(0, Entry { kind: Kind::Answer, name: found.shown, detail: found.asked, icon: String::new(), target: found.copy, keywords: String::new() });
    }
    rows.push(Entry {
        kind: Kind::Web,
        name: format!("Search the web for “{typed}”"),
        detail: format!("Opens {} in your browser", engine.0),
        icon: "internet-web-browser".into(),
        target: format!("{}{}", engine.1, encode(typed)),
        keywords: String::new(),
    });
    rows
}

// ---------------------------------------------------------------- recently opened

/// How many are shown before anything is typed
pub const RECENT: usize = 6;

/// Where the apps opened from this box are noted: on this computer, nowhere else
pub fn recent_file() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local/share")).join("umfa/search-recent")
}

/// Notes an app or settings page as just opened
pub fn remember(file: &Path, target: &str) -> io::Result<()> {
    let old = fs::read_to_string(file).unwrap_or_default();
    let lines: Vec<&str> = std::iter::once(target).chain(old.lines().filter(|l| *l != target)).take(RECENT * 2).collect();
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(file, lines.join("\n") + "\n")
}

/// Those opened lately that are still installed, newest first
pub fn recent(file: &Path, apps: &[Entry]) -> Vec<Entry> {
    let noted = fs::read_to_string(file).unwrap_or_default();
    noted.lines().filter_map(|line| apps.iter().find(|a| a.target == line).cloned()).take(RECENT).collect()
}

pub fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The rows as JSON, for the screen.
pub fn to_json(rows: &[Entry]) -> String {
    let rows: Vec<String> = rows
        .iter()
        .map(|e| {
            let kind = match e.kind {
                Kind::App => "App",
                Kind::Setting => "Setting",
                Kind::Folder => "Folder",
                Kind::File => "File",
                Kind::Web => "Web",
                Kind::Answer => "Answer",
            };
            let copy = if e.kind == Kind::Answer { e.target.as_str() } else { "" };
            format!(
                "{{\"kind\":{},\"name\":{},\"detail\":{},\"icon\":{},\"copy\":{}}}",
                quote(kind), quote(&e.name), quote(&e.detail), quote(&e.icon), quote(copy)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

/// One value from a KDE settings file.
pub fn read_key<'a>(config: &'a str, group: &str, key: &str) -> Option<&'a str> {
    let header = format!("[{group}]");
    let mut inside = false;
    for line in config.lines() {
        if line.starts_with('[') {
            inside = line == header;
        } else if inside {
            if let Some((k, v)) = line.split_once('=') {
                if k == key {
                    return Some(v);
                }
            }
        }
    }
    None
}

pub struct Preferences {
    pub dark: bool,
    pub level: String,
    pub engine: (String, String),
    /// False when "Recent files" is switched off in Settings
    pub remember: bool,
}

/// Asks Plasma's own reader: a theme's choice is kept apart from the person's
/// kdeglobals, which alone would say nothing and leave the screen dark
fn prefers_dark() -> bool {
    let said = Command::new("kreadconfig6").args(["--file", "kdeglobals", "--group", "General", "--key", "ColorScheme"]).output();
    !said.is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains("Light"))
}

pub fn preferences() -> Preferences {
    let read = |file: &str| fs::read_to_string(config_home().join(file)).unwrap_or_default();
    let umfa = read("umfarc");
    let url = read_key(&umfa, "Search", "Url").filter(|u| u.starts_with("https://"));
    let engine = match (read_key(&umfa, "Search", "Engine"), url) {
        (Some(name), Some(url)) => (name.into(), url.into()),
        _ => (DEFAULT_ENGINE.0.into(), DEFAULT_ENGINE.1.into()),
    };
    Preferences {
        dark: prefers_dark(),
        level: read_key(&umfa, "General", "VisualLevel").unwrap_or("Balanced").into(),
        engine,
        remember: read_key(&read("kactivitymanagerd-pluginsrc"), "Plugin-org.kde.ActivityManager.Resources.Scoring", "what-to-remember") != Some("2"),
    }
}

/// The picture named in KDE's desktop settings
pub fn wallpaper_named(config: &str) -> Option<&str> {
    let mut inside = false;
    for line in config.lines() {
        if line.starts_with('[') {
            inside = line.ends_with("[Wallpaper][org.kde.image][General]");
        } else if let Some(value) = line.strip_prefix("Image=").filter(|_| inside) {
            return Some(value.strip_prefix("file://").unwrap_or(value)).filter(|v| v.starts_with('/'));
        }
    }
    None
}

/// The file itself: a KDE wallpaper is often a folder holding several sizes
fn picture(path: &Path) -> Option<PathBuf> {
    if path.is_file() {
        return Some(path.into());
    }
    let images = fs::read_dir(path.join("contents/images")).ok()?;
    images.flatten().map(|i| i.path()).max_by_key(|p| fs::metadata(p).map(|m| m.len()).unwrap_or(0))
}

/// The picture on the desktop, for the glass: the one chosen in KDE, else Umfa's
/// own. `UMFA_WALLPAPER` names one outright, to see the glass outside Umfa.
pub fn wallpaper() -> Option<PathBuf> {
    let config = fs::read_to_string(config_home().join("plasma-org.kde.plasma.desktop-appletsrc")).unwrap_or_default();
    std::env::var_os("UMFA_WALLPAPER")
        .map(PathBuf::from)
        .into_iter()
        .chain(wallpaper_named(&config).map(PathBuf::from))
        .chain([PathBuf::from("/usr/share/wallpapers/Umfa")])
        .find_map(|p| picture(&p))
}

pub fn file_url(path: &Path) -> String {
    let parts: Vec<String> = path.to_string_lossy().split('/').map(encode).collect();
    format!("file://{}", parts.join("/"))
}

pub fn open(entry: &Entry) -> io::Result<Child> {
    match entry.kind {
        // Copied by the screen, not opened
        Kind::Answer => Err(io::Error::other("an answer is not opened")),
        // KDE's own launcher understands every kind of .desktop file
        Kind::App | Kind::Setting => Command::new("kioclient").args(["exec", &entry.target]).spawn(),
        Kind::Folder | Kind::File | Kind::Web => Command::new("xdg-open").arg(&entry.target).spawn(),
    }
}

/// Held while the search box is open, so pressing the shortcut again does not stack a second one.
pub fn single_instance() -> Option<fs::File> {
    let folder = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let file = fs::File::create(folder.join("umfa-search.lock")).ok()?;
    file.try_lock().ok()?;
    Some(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offers_uninstall_only_where_it_is_safe() {
        let home = Path::new("/home/a");
        let yes = |file: &str| removable(Path::new(file), home);
        assert!(yes("/usr/share/applications/firefox.desktop"));
        assert!(yes("/var/lib/flatpak/exports/share/applications/org.onlyoffice.desktopeditors.desktop"));
        assert!(yes("/home/a/.local/share/applications/umfa-appimage-krita.desktop"));
        for file in [
            "/usr/share/applications/org.umfa.settings.desktop",
            "/usr/share/applications/org.kde.dolphin.desktop",
            "/usr/share/applications/org.kde.plasma.emojier.desktop",
            "/usr/share/applications/a;reboot.desktop",
            "/home/a/.local/share/applications/my-script.desktop",
            "/usr/local/share/applications/thing.desktop",
            "/var/lib/umfa/deck/applications/firefox.desktop",
            "/usr/share/applications/notes.txt",
        ] {
            assert!(!yes(file), "{file}");
        }
    }

    fn app(file: &str, extra: &str) -> Option<Entry> {
        let text = format!("[Desktop Entry]\nType=Application\nExec=x\n{extra}\n[Desktop Action a]\nName=Wrong\n");
        parse_desktop(&text, file, "de")
    }

    #[test]
    fn reads_apps_and_settings() {
        let dolphin = app("/a/org.kde.dolphin.desktop", "Name=Dolphin\nName[de]=Delfin\nGenericName=File Manager").unwrap();
        assert_eq!((dolphin.name.as_str(), dolphin.kind), ("Delfin", Kind::App));
        assert!(app("/a/x.desktop", "Name=X\nNoDisplay=true").is_none());
        assert!(app("/a/x.desktop", "Name=X\nOnlyShowIn=GNOME;").is_none());
        let wifi = app("/a/kcm_networkmanagement.desktop", "Name=Wi-Fi & Networking\nNoDisplay=true\nX-KDE-Keywords=wireless,internet").unwrap();
        assert_eq!(wifi.kind, Kind::Setting);
        assert!(score(&wifi, "wireless") > 0);
    }

    #[test]
    fn best_match_comes_first_and_web_comes_last() {
        let apps: Vec<Entry> = ["Profile Viewer", "Files", "Firefox"]
            .iter()
            .map(|n| app("/a/a.desktop", &format!("Name={n}")).unwrap())
            .collect();
        let rows = search(&apps, &[], " Fil ", DEFAULT_ENGINE);
        let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(&names[..2], ["Files", "Profile Viewer"]);
        assert_eq!(rows.last().unwrap().target, "https://duckduckgo.com/?q=Fil");
        assert!(search(&apps, &[], "  ", DEFAULT_ENGINE).is_empty());
        assert_eq!(encode("a b&c"), "a%20b%26c");
    }

    #[test]
    fn the_best_is_first_and_a_sum_before_it() {
        let apps: Vec<Entry> = ["Sound Recorder"].iter().map(|n| app("/a/r.desktop", &format!("Name={n}")).unwrap()).collect();
        let file = Entry { kind: Kind::File, name: "sound".into(), detail: "Home".into(), icon: String::new(), target: "/x".into(), keywords: String::new() };
        let rows = search(&apps, &[file], "sound", DEFAULT_ENGINE);
        assert_eq!((rows[0].name.as_str(), rows[1].name.as_str()), ("sound", "Sound Recorder"));
        let rows = search(&apps, &[], "2+2", DEFAULT_ENGINE);
        assert_eq!((rows[0].kind, rows[0].name.as_str(), rows[0].target.as_str()), (Kind::Answer, "4", "4"));
        assert!(to_json(&rows).contains(r#""kind":"Answer""#));
    }

    #[test]
    fn notes_what_was_opened_newest_first() {
        let file = std::env::temp_dir().join(format!("umfa-search-recent-{}/list", std::process::id()));
        let apps: Vec<Entry> = ["A", "B"].iter().map(|n| app(&format!("/a/{n}.desktop"), &format!("Name={n}")).unwrap()).collect();
        assert!(recent(&file, &apps).is_empty());
        for target in ["/a/A.desktop", "/a/gone.desktop", "/a/B.desktop", "/a/A.desktop"] {
            remember(&file, target).unwrap();
        }
        let names: Vec<String> = recent(&file, &apps).into_iter().map(|e| e.name).collect();
        assert_eq!(names, ["A", "B"]);
        fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn finds_the_desktop_picture() {
        let config = "[Containments][1][Wallpaper][org.kde.image][General]\nImage=file:///usr/share/wallpapers/Next/\n[Other]\nImage=/no\n";
        assert_eq!(wallpaper_named(config), Some("/usr/share/wallpapers/Next/"));
        assert_eq!(wallpaper_named("[Other]\nImage=/no\n"), None);
        assert_eq!(file_url(Path::new("/a b/c#d.jpg")), "file:///a%20b/c%23d.jpg");
    }

    #[test]
    fn indexes_files_without_hidden_ones() {
        let root = std::env::temp_dir().join(format!("umfa-search-test-{}", std::process::id()));
        fs::create_dir_all(root.join("Documents")).unwrap();
        fs::create_dir_all(root.join(".secret")).unwrap();
        fs::write(root.join("Documents/Report.pdf"), "").unwrap();
        fs::write(root.join(".secret/key"), "").unwrap();
        let files = index_files(&root, 100);
        let rows = search(&[], &files, "report", DEFAULT_ENGINE);
        assert_eq!(files.len(), 2);
        assert_eq!((rows[0].detail.as_str(), rows[0].icon.as_str()), ("Home/Documents", "application-pdf"));
        assert_eq!(index_files(&root, 1).len(), 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn reads_settings_and_escapes_json() {
        let config = "[General]\nColorScheme=UmfaLight\n[Search]\nUrl=https://x/?q=\n";
        assert_eq!(read_key(config, "General", "ColorScheme"), Some("UmfaLight"));
        assert_eq!(read_key(config, "Search", "Url"), Some("https://x/?q="));
        assert_eq!(quote("a\"b\n"), "\"a\\\"b\\u000a\"");
    }
}
