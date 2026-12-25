//! What the Software Store knows: the Flathub catalogue already on the disk, how it
//! is sorted into the sidebar's sections, searching it, and what is installed.
//! No Qt here, so it is all tested with `cargo test`.

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};

pub mod files;
pub mod github;
pub mod popular;
mod shelves;
pub mod size;
pub mod snap;
pub mod ubuntu;
mod source;
pub use shelves::{installed_shelves, similar};
pub use source::Source;

#[derive(Default, Clone, Debug)]
pub struct App {
    pub source: Source,
    pub id: String,
    /// What Flatpak installs: "app/<id>/<arch>/<branch>"
    pub bundle: String,
    /// Ubuntu's package, empty if Ubuntu does not have the app
    pub package: String,
    pub package_version: String,
    /// The .desktop file that opens the Ubuntu package
    pub launcher: String,
    /// Other ids the app goes by
    pub provides: Vec<String>,
    /// Which of Ubuntu's lists it came from: its icons are filed under this
    pub origin: String,
    /// The icon of an app only Ubuntu has
    pub icon_file: PathBuf,
    /// An icon on the web, for apps with no icon on this computer
    pub icon_url: String,
    /// A Snap that is not sandboxed
    pub classic: bool,
    /// Bytes, where the source says so: Snaps and AppImages
    pub installed_size: u64,
    pub download_size: u64,
    pub name: String,
    pub summary: String,
    pub developer: String,
    /// Paragraphs separated by empty lines; list entries on their own lines, with a bullet
    pub description: String,
    pub license: String,
    pub homepage: String,
    pub categories: Vec<String>,
    /// File name in the catalogue's icon folders
    pub icon: String,
    pub screenshots: Vec<String>,
    /// The same pictures at their largest, for looking closely
    pub full_screenshots: Vec<String>,
    /// The app's own colour, "#rrggbb", for a light and for a dark screen
    pub colour_light: String,
    pub colour_dark: String,
    pub verified: bool,
    /// When the newest release came out, in seconds since 1970
    pub released: u64,
    pub version: String,
}

impl App {
    /// Where it can be installed from, the one offered first at the front
    pub fn sources(&self) -> Vec<Source> {
        let mut sources = vec![self.source];
        if self.source == Source::Flathub && !self.package.is_empty() {
            sources.push(Source::Ubuntu);
        }
        sources
    }

    /// `installed` holds Flatpak ids, and "deb:<package>" marks
    pub fn installed_from(&self, source: Source, installed: &HashSet<String>) -> bool {
        let by_package = || !self.package.is_empty() && installed.contains(&ubuntu::mark(&self.package));
        match source {
            Source::Ubuntu | Source::Repository => by_package(),
            // A .deb is known by its package, everything else by its id
            Source::File | Source::GitHub => by_package() || (self.package.is_empty() && installed.contains(&self.id)),
            Source::Flathub | Source::Snap => installed.contains(&self.id),
        }
    }

    pub fn is_installed(&self, installed: &HashSet<String>) -> bool {
        self.sources().into_iter().any(|source| self.installed_from(source, installed))
    }

    pub fn proprietary(&self) -> bool {
        self.license.to_ascii_lowercase().contains("proprietary")
    }
}

// ---------------------------------------------------------------- reading the catalogue

fn attribute(element: &BytesStart, key: &str) -> Option<String> {
    let found = element.try_get_attribute(key).ok().flatten()?;
    Some(found.unescape_value().ok()?.into_owned())
}

/// What is being put together while one `<component>` is read
#[derive(Default)]
struct Draft {
    app: App,
    desktop: bool,
    /// Which of the three texts already came in the wanted language
    translated: [bool; 3],
    icon_size: u32,
    /// The screenshot being read: the best picture so far and its width
    shot: (String, u32),
    /// And the largest of it
    full: (String, u32),
}

/// Widest first is not what is wanted: the smallest picture that is still sharp on
/// the app page, else the original
fn better_shot(have: u32, new: u32) -> bool {
    let good = |w: u32| w >= 600;
    match (good(have), good(new)) {
        (true, true) => new < have,
        (false, true) => true,
        (true, false) => false,
        (false, false) => new > have,
    }
}

/// Reads a catalogue in AppStream's XML form, one element at a time: it is over
/// 50 MB, too much to hold as a tree. Only desktop apps are kept.
pub fn read_catalogue<R: BufRead>(source: R, lang: &str) -> io::Result<Vec<App>> {
    let mut reader = Reader::from_reader(source);
    let mut buffer = Vec::new();
    let mut skipped = Vec::new();
    let mut path: Vec<Vec<u8>> = Vec::new();
    let mut attributes: Vec<BytesStart<'static>> = Vec::new();
    let mut text = String::new();
    let mut draft = Draft::default();
    let mut apps = Vec::new();
    let mut origin = String::new();
    let broken = |error: quick_xml::Error| io::Error::new(io::ErrorKind::InvalidData, error.to_string());

    loop {
        match reader.read_event_into(&mut buffer).map_err(broken)? {
            Event::Start(element) => {
                let name = element.name().as_ref().to_vec();
                // Other languages are passed over whole
                if let Some(wanted) = attribute(&element, "xml:lang") {
                    if wanted != lang {
                        let end = element.to_end().into_owned();
                        reader.read_to_end_into(end.name(), &mut skipped).map_err(broken)?;
                        buffer.clear();
                        continue;
                    }
                }
                if name == b"components" {
                    origin = attribute(&element, "origin").unwrap_or_default();
                }
                if name == b"component" {
                    draft = Draft::default();
                    draft.app.origin = origin.clone();
                    draft.desktop = matches!(attribute(&element, "type").as_deref(), Some("desktop" | "desktop-application"));
                } else if name == b"release" {
                    take_release(&mut draft.app, &element);
                } else if name == b"screenshot" {
                    draft.shot = (String::new(), 0);
                    draft.full = (String::new(), 0);
                } else if name == b"description" && path.last().is_some_and(|p| p == b"component") {
                    let translated = attribute(&element, "xml:lang").is_some();
                    if translated || !draft.translated[2] {
                        draft.translated[2] = translated;
                        draft.app.description.clear();
                    } else {
                        // English after the wanted language: not needed
                        let end = element.to_end().into_owned();
                        reader.read_to_end_into(end.name(), &mut skipped).map_err(broken)?;
                        buffer.clear();
                        continue;
                    }
                }
                // Bold or code inside a paragraph belongs to the paragraph's text
                if !inside_paragraph(&path) {
                    text.clear();
                }
                path.push(name);
                attributes.push(element.into_owned());
            }
            Event::Empty(element) => {
                if element.name().as_ref() == b"release" {
                    take_release(&mut draft.app, &element);
                }
            }
            Event::Text(found) => {
                // An entity XML does not know is left as it stands
                match found.unescape() {
                    Ok(clean) => text.push_str(&clean),
                    Err(_) => text.push_str(&String::from_utf8_lossy(&found)),
                }
            }
            Event::CData(found) => text.push_str(&String::from_utf8_lossy(&found)),
            Event::End(_) => {
                let Some(name) = path.pop() else { continue };
                let Some(element) = attributes.pop() else { continue };
                if name == b"component" {
                    let app = std::mem::take(&mut draft.app);
                    if draft.desktop && !app.id.is_empty() && !app.name.is_empty() {
                        apps.push(app);
                    }
                } else if draft.desktop {
                    finish(&mut draft, &path, &name, &element, &text);
                }
                if !inside_paragraph(&path) {
                    text.clear();
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buffer.clear();
    }
    Ok(apps)
}

fn inside_paragraph(path: &[Vec<u8>]) -> bool {
    path.iter().any(|p| p == b"p" || p == b"li")
}

fn take_release(app: &mut App, element: &BytesStart) {
    // The first one listed is the newest
    if app.released == 0 && app.version.is_empty() {
        app.released = attribute(element, "timestamp").and_then(|t| t.parse().ok()).unwrap_or(0);
        app.version = attribute(element, "version").unwrap_or_default();
    }
}

/// An element inside a component has been read: keep what the store shows
fn finish(draft: &mut Draft, path: &[Vec<u8>], name: &[u8], element: &BytesStart, text: &str) {
    let parent = path.last().map(Vec::as_slice).unwrap_or_default();
    let value = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let translated = attribute(element, "xml:lang").is_some();
    let app = &mut draft.app;
    let mut localized = |slot: usize, field: &mut String| {
        if translated || !draft.translated[slot] {
            draft.translated[slot] = translated;
            *field = value.clone();
        }
    };
    match (parent, name) {
        // Some ids end in ".desktop"; the bundle names what Flatpak installs
        (b"component", b"id") if app.id.is_empty() => app.id = value,
        (b"component", b"bundle") => {
            if let Some(id) = value.split('/').nth(1) {
                app.id = id.to_string();
                app.bundle = value.clone();
            }
        }
        (b"component", b"pkgname") => app.package = value,
        (b"component", b"launchable") if attribute(element, "type").as_deref() == Some("desktop-id") => {
            if app.launcher.is_empty() {
                app.launcher = value;
            }
        }
        (b"provides", b"id") => app.provides.push(value),
        (b"component", b"name") => localized(0, &mut app.name),
        (b"component", b"summary") => localized(1, &mut app.summary),
        (b"component", b"project_license") => app.license = value,
        (b"component", b"developer_name") if app.developer.is_empty() => app.developer = value,
        (b"developer", b"name") => app.developer = value,
        (b"component", b"url") if attribute(element, "type").as_deref() == Some("homepage") => {
            if value.starts_with("https://") || value.starts_with("http://") {
                app.homepage = value;
            }
        }
        (b"categories", b"category") => app.categories.push(value),
        (b"component", b"icon") if attribute(element, "type").as_deref() == Some("cached") => {
            let width = attribute(element, "width").and_then(|w| w.parse().ok()).unwrap_or(64);
            if width > draft.icon_size && attribute(element, "scale").is_none() {
                draft.icon_size = width;
                app.icon = value;
            }
        }
        (b"screenshot", b"image") => {
            let width = attribute(element, "width").and_then(|w| w.parse().ok()).unwrap_or(1);
            if value.starts_with("https://") && attribute(element, "scale").is_none() {
                if width <= 1920 && width > draft.full.1 {
                    draft.full = (value.clone(), width);
                }
                if better_shot(draft.shot.1, width) {
                    draft.shot = (value, width);
                }
            }
        }
        (b"screenshots", b"screenshot") => {
            if !draft.shot.0.is_empty() && app.screenshots.len() < 6 {
                let full = std::mem::take(&mut draft.full.0);
                let shot = std::mem::take(&mut draft.shot.0);
                app.full_screenshots.push(if full.is_empty() { shot.clone() } else { full });
                app.screenshots.push(shot);
            }
        }
        (b"branding", b"color") if attribute(element, "type").as_deref() == Some("primary") && is_colour(&value) => {
            match attribute(element, "scheme_preference").as_deref() {
                Some("light") => app.colour_light = value,
                Some("dark") => app.colour_dark = value,
                _ => {
                    app.colour_light = value.clone();
                    app.colour_dark = value;
                }
            }
        }
        (b"custom", b"value") if attribute(element, "key").as_deref() == Some("flathub::verification::verified") => {
            app.verified = value == "true";
        }
        (_, b"p" | b"li") if path.iter().any(|p| p == b"description") && !value.is_empty() => {
            if !app.description.is_empty() {
                app.description.push_str(if name == b"li" { "\n" } else { "\n\n" });
            }
            if name == b"li" {
                app.description.push_str("•  ");
            }
            app.description.push_str(&value);
        }
        _ => {}
    }
}

/// "#rrggbb" and nothing else: it goes to the screen as a colour
fn is_colour(text: &str) -> bool {
    text.len() == 7 && text.starts_with('#') && text[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// Where Flatpak keeps the catalogue: for the whole computer, or for one user
pub fn flatpak_folders() -> Vec<PathBuf> {
    let mut folders = vec![PathBuf::from("/var/lib/flatpak")];
    let data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")));
    if let Some(data) = data {
        folders.push(data.join("flatpak"));
    }
    folders
}

pub struct Catalogue {
    pub apps: Vec<App>,
    icons: PathBuf,
}

impl Catalogue {
    pub fn new(apps: Vec<App>, icons: PathBuf) -> Catalogue {
        Catalogue { apps, icons }
    }

    /// The Flathub catalogue from the first Flatpak folder that has one
    pub fn load(folders: &[PathBuf], lang: &str) -> io::Result<Catalogue> {
        for folder in folders {
            let appstream = folder.join("appstream/flathub").join(std::env::consts::ARCH).join("active");
            let Ok(file) = fs::File::open(appstream.join("appstream.xml")) else { continue };
            let apps = read_catalogue(BufReader::with_capacity(1 << 16, file), lang)?;
            return Ok(Catalogue::new(apps, appstream.join("icons")));
        }
        Err(io::Error::new(io::ErrorKind::NotFound, "no Flathub catalogue on this computer yet"))
    }

    /// The icon's file, as large as there is one
    pub fn icon_path(&self, app: &App) -> Option<PathBuf> {
        if !app.icon_file.as_os_str().is_empty() {
            return Some(app.icon_file.clone());
        }
        if app.icon.is_empty() || app.icon.contains('/') {
            return None;
        }
        ["128x128", "64x64"].iter().map(|size| self.icons.join(size).join(&app.icon)).find(|p| p.is_file())
    }

    pub fn find(&self, id: &str) -> Option<usize> {
        self.apps.iter().position(|app| app.id == id)
    }
}

// ---------------------------------------------------------------- sections and search

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Section {
    Apps,
    Games,
    Create,
    Work,
    Utilities,
}

impl Section {
    pub fn from_name(name: &str) -> Option<Section> {
        Some(match name {
            "apps" => Section::Apps,
            "games" => Section::Games,
            "create" => Section::Create,
            "work" => Section::Work,
            "utilities" => Section::Utilities,
            _ => return None,
        })
    }

    pub fn holds(self, app: &App) -> bool {
        let is = |wanted: &[&str]| app.categories.iter().any(|c| wanted.contains(&c.as_str()));
        let game = is(&["Game"]);
        match self {
            Section::Games => game,
            Section::Apps => !game,
            Section::Create => !game && is(&["Graphics", "AudioVideo", "Audio", "Video"]),
            Section::Work => !game && is(&["Office", "Education", "Science", "Development"]),
            Section::Utilities => !game && is(&["Utility", "System"]),
        }
    }
}

/// Verified apps first, then the ones released most recently
fn order(apps: &[App], found: &mut [usize]) {
    found.sort_by(|&a, &b| {
        let (a, b) = (&apps[a], &apps[b]);
        b.verified.cmp(&a.verified).then(b.released.cmp(&a.released)).then_with(|| a.name.cmp(&b.name))
    });
}

pub fn browse(apps: &[App], section: Section) -> Vec<usize> {
    let mut found: Vec<usize> = (0..apps.len()).filter(|&i| section.holds(&apps[i])).collect();
    order(apps, &mut found);
    found
}

/// How well one word of the search fits an app: smaller is better
fn fit(word: &str, name: &str, app: &App) -> Option<u32> {
    if name == word {
        Some(0)
    } else if name.starts_with(word) {
        Some(1)
    } else if name.split([' ', '-', '_', '.', '(']).any(|part| part.starts_with(word)) {
        Some(2)
    } else if name.contains(word) {
        Some(3)
    } else if app.summary.to_lowercase().contains(word) {
        Some(5)
    } else if app.developer.to_lowercase().contains(word) || app.id.to_lowercase().contains(word) {
        Some(6)
    } else {
        None
    }
}

/// Every word has to fit somewhere. Names count most; among equals, verified apps.
pub fn search(apps: &[App], query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    let words: Vec<&str> = query.split_whitespace().collect();
    let mut found: Vec<(u32, usize)> = apps.iter().enumerate()
        .filter_map(|(i, app)| {
            let name = app.name.to_lowercase();
            let mut score = 0;
            for word in &words {
                score += fit(word, &name, app)?;
            }
            // The whole query being the name beats every word matching somewhere
            if name == query {
                score = 0;
            }
            Some((score, i))
        })
        .collect();
    found.sort_by(|a, b| {
        let (x, y) = (&apps[a.1], &apps[b.1]);
        a.0.cmp(&b.0).then(y.verified.cmp(&x.verified)).then_with(|| x.name.len().cmp(&y.name.len()))
            .then_with(|| x.name.cmp(&y.name))
    });
    found.into_iter().map(|(_, i)| i).collect()
}

// ---------------------------------------------------------------- this computer

/// The ids of the apps Flatpak has installed
pub fn installed(folders: &[PathBuf]) -> HashSet<String> {
    folders.iter()
        .filter_map(|folder| fs::read_dir(folder.join("app")).ok())
        .flatten()
        .flatten()
        // "current" points at the installed version; without it the folder is a leftover
        .filter(|entry| entry.path().join("current").exists())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect()
}

/// Flatpak ids are dot-separated words; anything else is not passed to a command
pub fn valid_id(id: &str) -> bool {
    id.split('.').count() >= 3
        && !id.starts_with('-')
        && id.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

/// "UmfaLight" is the only light look; anything else counts as dark
pub fn is_dark(kdeglobals: &str) -> bool {
    let mut inside = false;
    for line in kdeglobals.lines() {
        if line.starts_with('[') {
            inside = line == "[General]";
        } else if inside {
            if let Some(scheme) = line.strip_prefix("ColorScheme=") {
                return !scheme.contains("Light");
            }
        }
    }
    true
}

pub fn prefers_dark() -> bool {
    let config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
        .unwrap_or_else(|| Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    is_dark(&fs::read_to_string(config.join("kdeglobals")).unwrap_or_default())
}

/// Plasma's animation speed set to none
pub fn is_calm(kdeglobals: &str) -> bool {
    kdeglobals.lines().any(|line| line.trim() == "AnimationDurationFactor=0")
}

pub fn prefers_calm() -> bool {
    let config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
        .unwrap_or_else(|| Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    is_calm(&fs::read_to_string(config.join("kdeglobals")).unwrap_or_default())
}

// ---------------------------------------------------------------- for the screen

/// One card or row
pub fn row(catalogue: &Catalogue, index: usize, installed: &HashSet<String>) -> Value {
    let app = &catalogue.apps[index];
    json!({
        "id": app.id,
        "name": app.name,
        "summary": app.summary,
        "icon": catalogue.icon_path(app).map(|p| format!("file://{}", p.display())).unwrap_or_else(|| app.icon_url.clone()),
        "installed": app.is_installed(installed),
        "verified": app.verified,
        "source": app.source.name(),
        "note": app.source.note(),
    })
}

/// Everything on an app's own page
pub fn detail(catalogue: &Catalogue, index: usize, installed: &HashSet<String>) -> Value {
    let app = &catalogue.apps[index];
    let mut value = row(catalogue, index, installed);
    let license = if app.proprietary() { "Proprietary".to_string() } else { app.license.clone() };
    for (key, content) in [
        ("developer", json!(app.developer)),
        ("description", json!(app.description)),
        ("license", json!(license)),
        ("proprietary", json!(app.proprietary())),
        ("homepage", json!(app.homepage)),
        ("version", json!(app.version)),
        ("screenshots", json!(app.screenshots)),
        ("full", json!(app.full_screenshots)),
        ("classic", json!(app.classic)),
        ("similar", json!(shelves::similar(catalogue, index, installed))),
        ("sources", json!(app.sources().into_iter().map(|source| json!({
            "name": source.name(),
            "note": if app.classic { format!("{} This one is not sandboxed.", source.note()) } else { source.note().to_string() },
            "installed": app.installed_from(source, installed),
            "version": if source == Source::Ubuntu { &app.package_version } else { &app.version },
        })).collect::<Vec<_>>())),
    ] {
        value[key] = content;
    }
    value
}

/// A set for the top of the first screen
pub struct Theme {
    pub eyebrow: &'static str,
    pub heading: &'static str,
    pub blurb: &'static str,
    pub caption: &'static str,
    /// Ids, with the names people know (a card is too narrow for "GNU Image
    /// Manipulation Program"). Four are shown; the rest wait their turn.
    pub apps: &'static [(&'static str, &'static str)],
}

/// A different one each day
pub const THEMES: [Theme; 3] = [
    Theme {
        eyebrow: "GET CREATIVE",
        heading: "Make something today",
        blurb: "Pictures, drawings, video and sound.",
        caption: "START CREATING",
        apps: &[
            ("org.gimp.GIMP", "GIMP"),
            ("org.inkscape.Inkscape", "Inkscape"),
            ("org.kde.krita", "Krita"),
            ("com.obsproject.Studio", "OBS Studio"),
            ("org.blender.Blender", "Blender"),
            ("org.kde.kdenlive", "Kdenlive"),
            ("org.audacityteam.Audacity", "Audacity"),
            ("org.darktable.Darktable", "darktable"),
            ("org.shotcut.Shotcut", "Shotcut"),
            ("net.scribus.Scribus", "Scribus"),
        ],
    },
    Theme {
        eyebrow: "TIME TO LEARN",
        heading: "Learn something new",
        blurb: "Memory cards, notes, books and the night sky.",
        caption: "START STUDYING",
        apps: &[
            ("net.ankiweb.Anki", "Anki"),
            ("org.stellarium.Stellarium", "Stellarium"),
            ("com.github.xournalpp.xournalpp", "Xournal++"),
            ("com.github.johnfactotum.Foliate", "Foliate"),
            ("org.zotero.Zotero", "Zotero"),
            ("net.cozic.joplin_desktop", "Joplin"),
            ("org.kde.gcompris", "GCompris"),
            ("org.kde.kalgebra", "KAlgebra"),
            ("org.kde.marble", "Marble"),
        ],
    },
    Theme {
        eyebrow: "TAKE A BREAK",
        heading: "Play something",
        blurb: "Racing, building, adventure and strategy, all free.",
        caption: "START PLAYING",
        apps: &[
            ("net.supertuxkart.SuperTuxKart", "SuperTuxKart"),
            ("org.luanti.luanti", "Luanti"),
            ("org.supertuxproject.SuperTux", "SuperTux"),
            ("com.github.Anuken.Mindustry", "Mindustry"),
            ("org.wesnoth.Wesnoth", "Wesnoth"),
            ("org.openttd.OpenTTD", "OpenTTD"),
            ("net.openra.OpenRA", "OpenRA"),
            ("com.play0ad.zeroad", "0 A.D."),
            ("org.xonotic.Xonotic", "Xonotic"),
        ],
    },
];

const SHOWN: usize = 4;

/// Days since 1970, which picks the theme
pub fn today() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86400)
}

/// The day's theme, passing over one whose apps are all installed already
fn theme_for(catalogue: &Catalogue, installed: &HashSet<String>, day: u64) -> &'static Theme {
    let first = (day % THEMES.len() as u64) as usize;
    let turn = |n: usize| &THEMES[(first + n) % THEMES.len()];
    (0..THEMES.len())
        .map(turn)
        .find(|theme| theme.apps.iter().any(|(id, _)| catalogue.find(id).is_some_and(|i| !catalogue.apps[i].is_installed(installed))))
        .unwrap_or_else(|| turn(0))
}

/// The four on show. Each card has its own queue (the 1st, 5th, 9th of the set,
/// and so on), so that installing one app changes that card and no other. A card
/// whose queue is used up takes any that is left, or stays.
fn featured(catalogue: &Catalogue, installed: &HashSet<String>, theme: &Theme) -> Vec<(usize, &'static str)> {
    let apps: &'static [(&'static str, &'static str)] = theme.apps;
    let known: Vec<(usize, &'static str)> = apps.iter().filter_map(|&(id, name)| Some((catalogue.find(id)?, name))).collect();
    let wanted = |k: usize| !catalogue.apps[known[k].0].is_installed(installed);
    let mut shown: Vec<Option<usize>> = (0..SHOWN.min(known.len()))
        .map(|card| (card..known.len()).step_by(SHOWN).find(|&k| wanted(k)))
        .collect();
    for card in 0..shown.len() {
        if shown[card].is_none() {
            shown[card] = (0..known.len()).find(|&k| wanted(k) && !shown.contains(&Some(k)));
        }
    }
    shown.iter().enumerate().map(|(card, k)| known[k.unwrap_or(card)]).collect()
}

/// Popular on Flathub, but not offered up: Umfa already has Firefox, from
/// Mozilla, and Bazaar is another app store. Search still finds both.
const NOT_SUGGESTED: [&str; 2] = ["org.mozilla.firefox", "io.github.kolunmi.Bazaar"];

/// `popular` is Flathub's list of ids, empty until it has arrived
pub fn home(catalogue: &Catalogue, installed: &HashSet<String>, popular: &[String], day: u64) -> Value {
    let theme = theme_for(catalogue, installed, day);
    let cards = featured(catalogue, installed, theme);
    let popular: Vec<Value> = popular.iter()
        .filter(|id| !NOT_SUGGESTED.contains(&id.as_str()) && !cards.iter().any(|&(i, _)| catalogue.apps[i].id == **id))
        .filter_map(|id| catalogue.find(id))
        .take(6)
        .map(|i| row(catalogue, i, installed))
        .collect();
    let featured: Vec<Value> = cards.iter()
        .map(|&(i, name)| {
            let app = &catalogue.apps[i];
            let mut card = row(catalogue, i, installed);
            card["name"] = json!(name);
            card["shot"] = json!(app.screenshots.first());
            card["colour_light"] = json!(app.colour_light);
            card["colour_dark"] = json!(app.colour_dark);
            card
        })
        .collect();
    json!({
        "theme": { "eyebrow": theme.eyebrow, "heading": theme.heading, "blurb": theme.blurb, "caption": theme.caption },
        "featured": featured,
        "popular": popular,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"<?xml version="1.0"?>
<components>
  <component type="desktop-application">
    <id>org.example.Paint.desktop</id>
    <bundle type="flatpak" runtime="x">app/org.example.Paint/x86_64/stable</bundle>
    <name>Paint &amp; Draw</name>
    <name xml:lang="de">Malen</name>
    <summary>Draw pictures</summary>
    <summary xml:lang="pl">Rysuj</summary>
    <developer id="org.example"><name>Example Team</name><name xml:lang="de">Beispiel</name></developer>
    <project_license>GPL-3.0+</project_license>
    <description><p>A <em>simple</em> paint app.</p><ul><li>Brushes</li><li>Layers</li></ul></description>
    <description xml:lang="de"><p>Ein einfaches Malprogramm.</p></description>
    <icon type="cached" width="64" height="64">a.png</icon>
    <icon type="cached" width="128" height="128">b.png</icon>
    <icon type="cached" width="128" height="128" scale="2">c.png</icon>
    <url type="bugtracker">https://bugs.example.org</url>
    <url type="homepage">https://example.org</url>
    <categories><category>Graphics</category></categories>
    <branding>
      <color type="primary" scheme_preference="light">#aabbcc</color>
      <color type="primary" scheme_preference="dark">#112233</color>
      <color type="primary">red; drop table</color>
    </branding>
    <screenshots>
      <screenshot type="default">
        <image type="source">https://e.org/full.png</image>
        <image type="thumbnail" width="224" height="126">https://e.org/small.png</image>
        <image type="thumbnail" width="624" height="351">https://e.org/mid.png</image>
        <image type="thumbnail" width="752" height="423">https://e.org/big.png</image>
      </screenshot>
    </screenshots>
    <releases><release version="2.1" timestamp="200"/><release version="2.0" timestamp="100"/></releases>
    <custom><value key="flathub::verification::verified">true</value></custom>
  </component>
  <component type="desktop">
    <id>org.example.Chess</id>
    <name>Chess</name>
    <summary>Play a game of chess, or paint the board</summary>
    <project_license>LicenseRef-proprietary</project_license>
    <categories><category>Game</category></categories>
  </component>
  <component type="runtime"><id>org.example.Platform</id><name>Platform</name></component>
</components>"#;

    fn catalogue(lang: &str) -> Catalogue {
        Catalogue::new(read_catalogue(SAMPLE.as_bytes(), lang).unwrap(), PathBuf::from("/nowhere"))
    }

    #[test]
    fn reads_desktop_apps() {
        let apps = catalogue("en").apps;
        assert_eq!(apps.len(), 2);
        let paint = &apps[0];
        assert_eq!(paint.id, "org.example.Paint");
        assert_eq!(paint.bundle, "app/org.example.Paint/x86_64/stable");
        assert_eq!(paint.name, "Paint & Draw");
        assert_eq!(paint.summary, "Draw pictures");
        assert_eq!(paint.developer, "Example Team");
        assert_eq!(paint.description, "A simple paint app.\n•  Brushes\n•  Layers");
        assert_eq!(paint.icon, "b.png");
        assert_eq!(paint.homepage, "https://example.org");
        assert_eq!(paint.screenshots, ["https://e.org/mid.png"]);
        assert_eq!(paint.full_screenshots, ["https://e.org/big.png"]);
        assert_eq!((paint.colour_light.as_str(), paint.colour_dark.as_str()), ("#aabbcc", "#112233"));
        assert_eq!((paint.released, paint.version.as_str(), paint.verified), (200, "2.1", true));
        assert!(apps[1].proprietary() && !paint.proprietary());
    }

    #[test]
    fn takes_the_users_language() {
        let apps = catalogue("de").apps;
        assert_eq!(apps[0].name, "Malen");
        assert_eq!(apps[0].developer, "Beispiel");
        assert_eq!(apps[0].description, "Ein einfaches Malprogramm.");
        assert_eq!(apps[0].summary, "Draw pictures");
    }

    #[test]
    fn an_app_both_sources_have_is_listed_once() {
        const DEBS: &str = r#"<components origin="ubuntu-x-main">
          <component type="desktop-application"><id>paint.desktop</id><pkgname>paint</pkgname><name>Paint</name>
            <provides><id>org.example.Paint.desktop</id></provides>
            <launchable type="desktop-id">paint.desktop</launchable><releases><release version="1.9"/></releases></component>
          <component type="desktop-application"><id>org.example.Clock</id><pkgname>clock</pkgname><name>Clock</name></component>
        </components>"#;
        let mut debs = read_catalogue(DEBS.as_bytes(), "en").unwrap();
        for deb in &mut debs {
            deb.source = Source::Ubuntu;
            deb.package_version = deb.version.clone();
        }
        assert_eq!((debs[0].package.as_str(), debs[0].launcher.as_str(), debs[0].origin.as_str()), ("paint", "paint.desktop", "ubuntu-x-main"));
        let mut all = catalogue("en");
        ubuntu::merge(&mut all, debs);
        assert_eq!(all.apps.len(), 3);
        let paint = &all.apps[all.find("org.example.Paint").unwrap()];
        assert_eq!(paint.sources(), [Source::Flathub, Source::Ubuntu]);
        assert_eq!((paint.version.as_str(), paint.package_version.as_str()), ("2.1", "1.9"));
        let clock = &all.apps[all.find("org.example.Clock").unwrap()];
        assert_eq!(clock.sources(), [Source::Ubuntu]);

        let have = ubuntu::installed_marks("Package: paint\nStatus: install ok installed\n\nPackage: clock\nStatus: deinstall ok config-files\n");
        assert!(paint.is_installed(&have) && paint.installed_from(Source::Ubuntu, &have));
        assert!(!paint.installed_from(Source::Flathub, &have) && !clock.is_installed(&have));
    }

    #[test]
    #[ignore] // reads this computer's lists
    fn reads_ubuntus_lists() {
        let cache = std::env::temp_dir().join("umfa-store-ubuntu-test");
        let started = std::time::Instant::now();
        let debs = ubuntu::load(Path::new(ubuntu::DATA), &cache, "en");
        println!("{} Ubuntu apps in {:?}", debs.len(), started.elapsed());
        println!("without an icon: {}", debs.iter().filter(|a| a.icon_file.as_os_str().is_empty()).count());
        let mut all = Catalogue::load(&flatpak_folders(), "en").unwrap();
        let flathub = all.apps.len();
        ubuntu::merge(&mut all, debs);
        let both = all.apps.iter().filter(|a| a.sources().len() == 2).count();
        println!("Flathub {flathub}, both {both}, only Ubuntu {}", all.apps.len() - flathub);
        let mut have = installed(&flatpak_folders());
        have.extend(ubuntu::installed());
        println!("installed: {}", all.apps.iter().filter(|a| a.is_installed(&have)).count());
        let gimp = &all.apps[all.find("org.gimp.GIMP").unwrap()];
        println!("GIMP {:?} flathub {} ubuntu {} {}", gimp.sources(), gimp.version, gimp.package_version, gimp.package);
        assert!(all.apps.len() > flathub && both > 50);
    }

    #[test]
    fn home_shows_the_popular_apps_it_knows() {
        let ids = ["org.mozilla.firefox", "io.github.kolunmi.Bazaar", "org.example.Gone", "org.example.Chess", "org.example.Paint"].map(String::from);
        let home = home(&catalogue("en"), &HashSet::new(), &ids, 0);
        let shown: Vec<&str> = home["popular"].as_array().unwrap().iter().map(|row| row["id"].as_str().unwrap()).collect();
        assert_eq!(shown, ["org.example.Chess", "org.example.Paint"]);
    }

    #[test]
    fn swaps_an_installed_app_for_the_next_of_its_card() {
        let apps = |ids: &[&str]| ids.iter().map(|id| App { id: id.to_string(), name: id.to_string(), ..App::default() }).collect();
        let play: Vec<&str> = THEMES[2].apps.iter().map(|(id, _)| *id).collect();
        let all = Catalogue::new(apps(&play), PathBuf::new());
        let shown = |installed: &[usize]| -> Vec<usize> {
            let have: HashSet<String> = installed.iter().map(|&k| play[k].to_string()).collect();
            featured(&all, &have, &THEMES[2]).iter().map(|&(i, _)| i).collect()
        };
        assert_eq!(shown(&[]), [0, 1, 2, 3]);
        assert_eq!(shown(&[1]), [0, 5, 2, 3]);
        assert_eq!(shown(&[1, 0]), [4, 5, 2, 3]);
        assert_eq!(shown(&[1, 5]), [0, 4, 2, 3], "its queue is used up");
        assert_eq!(shown(&[0, 1, 2, 3, 4, 5, 6, 7, 8]), [0, 1, 2, 3], "nothing left to offer");
        // Only this theme's apps are here, so it is shown whatever the day
        for day in 0..3 {
            assert_eq!(theme_for(&all, &HashSet::new(), day).caption, "START PLAYING");
        }
        let mut both: Vec<&str> = play.clone();
        both.extend(THEMES[0].apps.iter().map(|(id, _)| *id));
        let both = Catalogue::new(apps(&both), PathBuf::new());
        assert_eq!(theme_for(&both, &HashSet::new(), 0).caption, "START CREATING");
        assert_eq!(theme_for(&both, &HashSet::new(), 2).caption, "START PLAYING");
        assert_eq!(theme_for(&both, &HashSet::new(), 3).caption, "START CREATING");
    }

    #[test]
    fn sorts_into_sections() {
        let apps = catalogue("en").apps;
        assert_eq!(browse(&apps, Section::Create), [0]);
        assert_eq!(browse(&apps, Section::Games), [1]);
        assert_eq!(browse(&apps, Section::Apps), [0]);
        assert!(browse(&apps, Section::Work).is_empty());
    }

    #[test]
    fn searches_names_before_summaries() {
        let apps = catalogue("en").apps;
        assert_eq!(search(&apps, "paint"), [0, 1]);
        assert_eq!(search(&apps, " CHESS "), [1]);
        assert_eq!(search(&apps, "draw example"), [0]);
        assert!(search(&apps, "paint nothing").is_empty());
        assert!(search(&apps, "  ").is_empty());
    }

    #[test]
    fn knows_the_look_and_refuses_odd_ids() {
        assert!(is_dark(""));
        assert!(is_dark("[General]\nColorScheme=UmfaDark\n"));
        assert!(!is_dark("[General]\nColorScheme=UmfaLight\n"));
        assert!(valid_id("org.gimp.GIMP"));
        assert!(!valid_id("--help"));
        assert!(!valid_id("org.example.a b"));
    }

    #[test]
    fn finds_installed_apps() {
        let root = std::env::temp_dir().join(format!("umfa-store-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("app/org.example.Here/current")).unwrap();
        fs::create_dir_all(root.join("app/org.example.Leftover")).unwrap();
        let found = installed(std::slice::from_ref(&root));
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(found.into_iter().collect::<Vec<_>>(), ["org.example.Here"]);
    }

    /// Against this computer's real catalogue: `cargo test -- --ignored`
    #[test]
    #[ignore]
    fn reads_the_real_catalogue() {
        let start = std::time::Instant::now();
        let catalogue = Catalogue::load(&flatpak_folders(), "en").unwrap();
        println!("{} apps in {:?}", catalogue.apps.len(), start.elapsed());
        for section in ["apps", "games", "create", "work", "utilities"] {
            println!("{section}: {}", browse(&catalogue.apps, Section::from_name(section).unwrap()).len());
        }
        for query in ["gimp", "video editor", "firefox", "office"] {
            let names: Vec<_> = search(&catalogue.apps, query).iter().take(5).map(|&i| catalogue.apps[i].name.clone()).collect();
            println!("{query}: {names:?}");
        }
        let all = &catalogue.apps;
        println!("without icon file: {}", all.iter().filter(|a| catalogue.icon_path(a).is_none()).count());
        println!("without summary: {}", all.iter().filter(|a| a.summary.is_empty()).count());
        println!("without description: {}", all.iter().filter(|a| a.description.is_empty()).count());
        println!("without screenshot: {}", all.iter().filter(|a| a.screenshots.is_empty()).count());
        println!("without developer: {}", all.iter().filter(|a| a.developer.is_empty()).count());
        println!("verified: {}", all.iter().filter(|a| a.verified).count());
        for theme in &THEMES {
            let missing: Vec<&str> = theme.apps.iter().map(|(id, _)| *id).filter(|id| catalogue.find(id).is_none()).collect();
            println!("{}: {} apps, missing {missing:?}", theme.caption, theme.apps.len());
        }
    }
}
