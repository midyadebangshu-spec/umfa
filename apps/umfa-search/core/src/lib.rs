//! Umfa's own search over apps, settings and files. No Qt, no network, no other crates.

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
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub kind: Kind,
    pub name: String,
    pub detail: String,
    pub icon: String,
    /// The .desktop file, the file or folder, or the web address.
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

fn home() -> PathBuf {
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
    std::iter::once(user).chain(system.split(':').map(PathBuf::from)).map(|p| p.join("applications")).collect()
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

/// The rows to show: apps, then settings, then files, then the web.
pub fn search(apps: &[Entry], files: &[Entry], query: &str, engine: (&str, &str)) -> Vec<Entry> {
    let typed = query.trim();
    let query = typed.to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    let mut rows = best(apps.iter().filter(|e| e.kind == Kind::App), &query, 5);
    rows.extend(best(apps.iter().filter(|e| e.kind == Kind::Setting), &query, 4));
    rows.extend(best(files.iter(), &query, 6));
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
            let group = match e.kind {
                Kind::App => "Apps",
                Kind::Setting => "Settings",
                Kind::Folder | Kind::File => "Files",
                Kind::Web => "Web",
            };
            format!(
                "{{\"group\":{},\"name\":{},\"detail\":{},\"icon\":{}}}",
                quote(group), quote(&e.name), quote(&e.detail), quote(&e.icon)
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
}

pub fn preferences() -> Preferences {
    let read = |file: &str| fs::read_to_string(config_home().join(file)).unwrap_or_default();
    let (umfa, kde) = (read("umfarc"), read("kdeglobals"));
    let url = read_key(&umfa, "Search", "Url").filter(|u| u.starts_with("https://"));
    let engine = match (read_key(&umfa, "Search", "Engine"), url) {
        (Some(name), Some(url)) => (name.into(), url.into()),
        _ => (DEFAULT_ENGINE.0.into(), DEFAULT_ENGINE.1.into()),
    };
    Preferences {
        dark: !read_key(&kde, "General", "ColorScheme").is_some_and(|s| s.contains("Light")),
        level: read_key(&umfa, "General", "VisualLevel").unwrap_or("Balanced").into(),
        engine,
    }
}

pub fn open(entry: &Entry) -> io::Result<Child> {
    match entry.kind {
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
