//! Disk space: what could go, how big it is, and removing only what was ticked.
//! What is removed here is removed for good, and the person's own files start
//! unticked.

use crate::{finish, line, open};
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

pub const HELPER: &str = "/usr/bin/umfa-help-helper";
const PACKAGES: &str = "/var/cache/apt/archives";
/// A cache file touched this recently may be in use
const SETTLED: Duration = Duration::from_secs(24 * 60 * 60);
const GB: u64 = 1_000_000_000;
/// Smaller than this is not worth a line
const WORTH: u64 = 1_000_000;
const INSTALLERS: [&str; 7] = ["deb", "exe", "msi", "iso", "appimage", "flatpak", "run"];

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub key: &'static str,
    pub name: &'static str,
    pub about: String,
    pub bytes: u64,
    pub ticked: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Space {
    pub total: u64,
    pub free: u64,
    pub items: Vec<Item>,
    /// The installer files that were listed, so only those are ever removed
    pub installers: Vec<PathBuf>,
    /// Trying Umfa from a stick: the "disk" is a few GB held in memory
    pub live: bool,
}

/// Whether Umfa is being tried from a stick, nothing installed
pub fn live() -> bool {
    Path::new("/run/live/medium").exists()
}

impl Space {
    /// Under 5 GB, or under a tenth of a disk that is not huge. On a stick only a
    /// real shortage counts, or there would always be one
    pub fn full(&self) -> bool {
        let low = if self.live { self.total / 10 } else { (self.total / 10).clamp(5 * GB, 30 * GB) };
        self.total > 0 && self.free < low
    }
}

/// Files below a folder, staying on its drive and following no links
fn walk(folder: &Path, visit: &mut dyn FnMut(&Path, &fs::Metadata)) {
    let Ok(here) = fs::symlink_metadata(folder) else { return };
    if !here.is_dir() {
        return;
    }
    let Ok(entries) = fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(about) = fs::symlink_metadata(&path) else { continue };
        if about.is_dir() {
            if about.dev() == here.dev() {
                walk(&path, visit);
            }
        } else {
            visit(&path, &about);
        }
    }
}

/// The room a file takes on the disk
fn takes(about: &fs::Metadata) -> u64 {
    about.blocks() * 512
}

fn settled(about: &fs::Metadata, now: SystemTime) -> bool {
    about.modified().is_ok_and(|changed| now.duration_since(changed).is_ok_and(|age| age >= SETTLED))
}

fn caches(home: &Path) -> Vec<PathBuf> {
    let apps = fs::read_dir(home.join(".var/app")).into_iter().flatten().flatten().map(|app| app.path().join("cache"));
    std::iter::once(home.join(".cache")).chain(apps).collect()
}

fn bin(home: &Path) -> PathBuf {
    home.join(".local/share/Trash")
}

fn installers(downloads: &Path) -> Vec<(PathBuf, u64)> {
    let mut found: Vec<(PathBuf, u64)> = fs::read_dir(downloads)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let about = fs::symlink_metadata(&path).ok()?;
            let kind = path.extension()?.to_str()?.to_lowercase();
            (about.is_file() && INSTALLERS.contains(&kind.as_str())).then(|| (path, takes(&about)))
        })
        .collect();
    found.sort_by(|a, b| b.1.cmp(&a.1));
    found
}

/// What is in the person's own folders that could go
pub fn measure(home: &Path, downloads: &Path, now: SystemTime) -> (Vec<Item>, Vec<PathBuf>) {
    let item = |key, name, about: String, bytes, ticked| Item { key, name, about, bytes, ticked };
    let mut thrown = 0;
    let mut bin_bytes = 0;
    walk(&bin(home).join("files"), &mut |_, about| {
        thrown += 1;
        bin_bytes += takes(about);
    });
    walk(&bin(home).join("expunged"), &mut |_, about| bin_bytes += takes(about));
    let mut cache_bytes = 0;
    for folder in caches(home) {
        walk(&folder, &mut |_, about| {
            if settled(about, now) {
                cache_bytes += takes(about);
            }
        });
    }
    let found = installers(downloads);
    let names: Vec<String> = found.iter().take(3).filter_map(|f| f.0.file_name()?.to_str().map(String::from)).collect();
    let more = if found.len() > 3 { " and more" } else { "" };
    let items = vec![
        item("bin", "Empty the Bin", format!("{thrown} {} you have already thrown away", if thrown == 1 { "file" } else { "files" }), bin_bytes, true),
        item("cache", "App leftovers", "Apps make or download these again when they need them".into(), cache_bytes, true),
        item("installers", "Installers in Downloads", format!("Your own files: {}{more}", names.join(", ")), found.iter().map(|f| f.1).sum(), false),
    ];
    (items, found.into_iter().map(|f| f.0).collect())
}

/// Removes what is ticked from the person's own folders. Returns what could not be removed
pub fn remove(home: &Path, listed: &[PathBuf], keys: &[&str], now: SystemTime) -> usize {
    let mut failed = 0;
    if keys.contains(&"bin") {
        for part in ["files", "info", "expunged"] {
            for entry in fs::read_dir(bin(home).join(part)).into_iter().flatten().flatten() {
                let path = entry.path();
                // A link to a folder is removed as a link, not followed
                let folder = fs::symlink_metadata(&path).is_ok_and(|m| m.is_dir());
                let done = if folder { fs::remove_dir_all(&path) } else { fs::remove_file(&path) };
                failed += usize::from(done.is_err());
            }
        }
    }
    if keys.contains(&"cache") {
        for folder in caches(home) {
            let mut old = Vec::new();
            walk(&folder, &mut |path, about| {
                if settled(about, now) {
                    old.push(path.to_path_buf());
                }
            });
            for path in old {
                failed += usize::from(fs::remove_file(&path).is_err());
                // Folders left empty go too, up to the cache itself
                let mut parent = path.parent();
                while let Some(empty) = parent.filter(|p| *p != folder && fs::remove_dir(p).is_ok()) {
                    parent = empty.parent();
                }
            }
        }
    }
    if keys.contains(&"installers") {
        for path in listed {
            if fs::symlink_metadata(path).is_ok_and(|m| m.is_file()) {
                failed += usize::from(fs::remove_file(path).is_err());
            }
        }
    }
    failed
}

/// "685.1 MB", as flatpak writes it
pub fn size_of(text: &str) -> Option<u64> {
    let mut words = text.split(|c: char| c.is_whitespace() || c == '\u{a0}').filter(|w| !w.is_empty());
    let number: f64 = words.next()?.replace(',', ".").parse().ok()?;
    let unit = match words.next()? {
        "bytes" | "B" => 1.0,
        "kB" | "KB" => 1e3,
        "MB" => 1e6,
        "GB" => 1e9,
        _ => return None,
    };
    Some((number * unit) as u64)
}

/// The "name branch" pairs in what `flatpak uninstall --unused` offers to remove
pub fn unused(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|row| {
            let cells: Vec<&str> = row.split('\t').map(str::trim).filter(|c| !c.is_empty()).collect();
            let first = cells.first()?.strip_suffix('.')?;
            first.parse::<u32>().ok()?;
            let at = cells.iter().skip(1).position(|c| c.matches('.').count() >= 2)? + 1;
            Some((cells[at].to_string(), cells.get(at + 1)?.to_string()))
        })
        .collect()
}

/// Parts of Flatpak apps that no app uses any more
fn flatpak_unused() -> u64 {
    // The only way to have flatpak list them is to ask it to remove them, so it
    // is told no. Without that answer, it must not run at all
    let Ok(mut child) = Command::new("flatpak").args(["uninstall", "--unused"]).env("LC_ALL", "C.UTF-8").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return 0 };
    let answered = child.stdin.take().is_some_and(|mut to| to.write_all(b"n\nn\nn\n").is_ok());
    if !answered {
        let _ = child.kill();
    }
    let Ok(done) = child.wait_with_output() else { return 0 };
    let offered = unused(&String::from_utf8_lossy(&done.stdout));
    let sizes = finish("flatpak", &line(&["list", "--runtime", "--columns=application,branch,size"]), Duration::from_secs(20)).map(|d| d.1).unwrap_or_default();
    sizes
        .lines()
        .filter_map(|row| {
            let cells: Vec<&str> = row.split('\t').collect();
            let [name, branch, size] = cells[..] else { return None };
            offered.iter().any(|(n, b)| n == name && b == branch).then(|| size_of(size)).flatten()
        })
        .sum()
}

/// (size, free) of the drive a folder is on
pub fn drive(folder: &str) -> (u64, u64) {
    let said = finish("df", &line(&["-B1", "--output=size,avail", folder]), Duration::from_secs(5)).map(|d| d.1).unwrap_or_default();
    let mut numbers = said.split_whitespace().filter_map(|w| w.parse().ok());
    (numbers.next().unwrap_or(0), numbers.next().unwrap_or(0))
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| "/nonexistent".into()))
}

/// A folder of the person's, by the name the desktop gives it ("DOWNLOAD")
pub fn folder(kind: &str, usual: &str) -> PathBuf {
    let said = finish("xdg-user-dir", &line(&[kind]), Duration::from_secs(3)).map(|d| PathBuf::from(d.1.trim()));
    // With none set it answers with the home folder itself
    said.filter(|path| path.is_absolute() && *path != home()).unwrap_or_else(|| home().join(usual))
}

pub fn read() -> Space {
    let home = home();
    let (total, free) = drive(&home.to_string_lossy());
    let (mut items, installers) = measure(&home, &folder("DOWNLOAD", "Downloads"), SystemTime::now());
    let downloaded = fs::read_dir(PACKAGES).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "deb")).filter_map(|e| e.metadata().ok()).map(|m| takes(&m)).sum();
    items.insert(2, Item { key: "packages", name: "Downloaded update files", about: "Already installed. Asks for your password".into(), bytes: downloaded, ticked: true });
    items.insert(3, Item { key: "flatpak", name: "Unused app parts", about: "Left behind by apps you updated or removed".into(), bytes: flatpak_unused(), ticked: true });
    items.retain(|item| item.bytes >= WORTH);
    Space { total, free, items, installers, live: live() }
}

/// Removes what was ticked. Returns how many things could not be removed
pub fn clean(space: &Space, keys: &[&str]) -> usize {
    // Only what was offered
    let keys: Vec<&str> = keys.iter().copied().filter(|key| space.items.iter().any(|i| i.key == *key)).collect();
    let mut failed = remove(&home(), &space.installers, &keys, SystemTime::now());
    let ran = |program, words: &[&str], patience| usize::from(!finish(program, &line(words), Duration::from_secs(patience)).is_some_and(|d| d.0));
    if keys.contains(&"packages") {
        failed += ran("pkexec", &[HELPER, "clean-packages"], 180);
    }
    if keys.contains(&"flatpak") {
        failed += ran("flatpak", &["uninstall", "--unused", "-y", "--noninteractive"], 600);
    }
    failed
}

/// The largest of the person's own files, hidden folders aside
pub fn biggest(home: &Path, how_many: usize) -> Vec<(u64, PathBuf)> {
    let mut found = Vec::new();
    walk(home, &mut |path, about| {
        let hidden = path.strip_prefix(home).is_ok_and(|p| p.components().any(|part| part.as_os_str().to_string_lossy().starts_with('.')));
        if !hidden && about.is_file() {
            found.push((takes(about), path.to_path_buf()));
        }
    });
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.truncate(how_many);
    found
}

/// Made-up disks, so the screens can be seen without touching this computer's
pub fn sample(which: &str) -> Option<Space> {
    let item = |key, name, about: &str, bytes, ticked| Item { key, name, about: about.into(), bytes, ticked };
    let items = vec![
        item("bin", "Empty the Bin", "214 files you have already thrown away", 3_100_000_000, true),
        item("cache", "App leftovers", "Apps make or download these again when they need them", 1_200_000_000, true),
        item("packages", "Downloaded update files", "Already installed. Asks for your password", 600_000_000, true),
        item("flatpak", "Unused app parts", "Left behind by apps you updated or removed", 900_000_000, true),
        item("installers", "Installers in Downloads", "Your own files: setup.exe, printer.deb", 1_400_000_000, false),
    ];
    match which {
        "full" => Some(Space { total: 118 * GB, free: 9 * GB, items, installers: Vec::new(), live: false }),
        "roomy" => Some(Space { total: 500 * GB, free: 320 * GB, items: items[..2].to_vec(), installers: Vec::new(), live: false }),
        _ => None,
    }
}

pub struct Session {
    sample: bool,
    pub space: Space,
    biggest: Vec<(u64, PathBuf)>,
    note: String,
    checked: bool,
}

impl Session {
    pub fn new(made_up: Option<&str>) -> Session {
        let space = made_up.map(|words| words.split(',').find_map(sample).or_else(|| sample("roomy")).unwrap_or_default());
        Session { sample: made_up.is_some(), space: space.unwrap_or_default(), biggest: Vec::new(), note: String::new(), checked: false }
    }

    pub fn check(&mut self) {
        if !self.sample {
            self.space = read();
        }
        self.note.clear();
        self.checked = true;
    }

    /// Removes what was ticked, then measures again
    pub fn free(&mut self, keys: &[&str]) {
        let before = self.space.free;
        let failed = if self.sample {
            let gone: u64 = self.space.items.iter().filter(|i| keys.contains(&i.key)).map(|i| i.bytes).sum();
            self.space.items.retain(|i| !keys.contains(&i.key));
            self.space.free += gone;
            0
        } else {
            let failed = clean(&self.space, keys);
            self.space = read();
            failed
        };
        let freed = words(self.space.free.saturating_sub(before));
        self.note = match failed {
            0 => format!("Freed {freed}."),
            _ => format!("Freed {freed}. Some things could not be removed."),
        };
        self.biggest.clear();
    }

    pub fn find_biggest(&mut self) {
        self.biggest = if self.sample {
            [(4_200_000_000, "Videos/holiday.mp4"), (2_100_000_000, "Downloads/film.mkv"), (900_000_000, "Documents/scans.pdf")].map(|(size, path)| (size, PathBuf::from("/home/you").join(path))).to_vec()
        } else {
            biggest(&home(), 8)
        };
    }

    /// Shows a file in Files. Only one that was listed
    pub fn show(&self, path: &str) {
        if !self.sample && self.biggest.iter().any(|f| f.1 == Path::new(path)) {
            open(&["dolphin", "--select", path]);
        }
    }

    pub fn json(&self) -> Value {
        let items: Vec<Value> = self.space.items.iter().map(|i| json!({ "key": i.key, "name": i.name, "about": i.about, "bytes": i.bytes, "ticked": i.ticked })).collect();
        let biggest: Vec<Value> = self.biggest.iter().map(|(bytes, path)| {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let folder = path.parent().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            json!({ "name": name, "folder": folder, "bytes": bytes, "path": path.to_string_lossy() })
        }).collect();
        let head = format!("{} free of {}", words(self.space.free), words(self.space.total));
        json!({ "checked": self.checked, "fine": !self.space.full(), "title": if self.space.full() { "Your disk is nearly full" } else { "There is room on your disk" },
                "head": head, "total": self.space.total, "free": self.space.free, "items": items, "biggest": biggest, "note": self.note })
    }
}

/// A size in the words the screen uses
pub fn words(bytes: u64) -> String {
    let value = bytes as f64;
    match bytes {
        b if b >= 10 * GB => format!("{:.0} GB", value / 1e9),
        b if b >= GB => format!("{:.1} GB", value / 1e9),
        b if b >= 1_000_000 => format!("{:.0} MB", value / 1e6),
        _ => format!("{:.0} kB", value / 1e3),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up home folder of its own for each test
    fn made_up(name: &str) -> PathBuf {
        let home = std::env::temp_dir().join(format!("umfa-help-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        for folder in [".local/share/Trash/files/old", ".local/share/Trash/info", ".cache/app/deep", ".var/app/x.y.z/cache", "Downloads", "Documents"] {
            fs::create_dir_all(home.join(folder)).unwrap();
        }
        for file in [".local/share/Trash/files/old/a", ".local/share/Trash/info/a.trashinfo", ".cache/app/deep/old", ".var/app/x.y.z/cache/old",
                     "Downloads/setup.EXE", "Downloads/photo.jpg", "Documents/letter.txt", ".cache/app/new"] {
            fs::write(home.join(file), vec![1u8; 8192]).unwrap();
        }
        let long_ago = SystemTime::now() - 3 * SETTLED;
        for file in [".cache/app/deep/old", ".var/app/x.y.z/cache/old"] {
            fs::File::options().write(true).open(home.join(file)).unwrap().set_modified(long_ago).unwrap();
        }
        home
    }

    #[test]
    fn counts_the_bin_old_leftovers_and_installers() {
        let home = made_up("count");
        let (items, listed) = measure(&home, &home.join("Downloads"), SystemTime::now());
        assert_eq!(items.iter().map(|i| (i.key, i.ticked, i.bytes > 0)).collect::<Vec<_>>(), [("bin", true, true), ("cache", true, true), ("installers", false, true)]);
        assert_eq!(items[0].about, "1 file you have already thrown away");
        assert_eq!(listed, [home.join("Downloads/setup.EXE")]);
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn removes_only_what_was_ticked() {
        let home = made_up("remove");
        let (_, listed) = measure(&home, &home.join("Downloads"), SystemTime::now());
        let kept = |file: &str| home.join(file).exists();
        assert_eq!(remove(&home, &listed, &["cache"], SystemTime::now()), 0);
        assert!(!kept(".cache/app/deep") && !kept(".var/app/x.y.z/cache/old"));
        assert!(kept(".cache/app/new") && kept(".local/share/Trash/files/old/a") && kept("Downloads/setup.EXE"));
        assert_eq!(remove(&home, &listed, &["bin"], SystemTime::now()), 0);
        assert!(!kept(".local/share/Trash/files/old") && kept(".local/share/Trash/files") && kept("Downloads/setup.EXE"));
        assert_eq!(remove(&home, &listed, &["installers"], SystemTime::now()), 0);
        assert!(!kept("Downloads/setup.EXE") && kept("Downloads/photo.jpg") && kept("Documents/letter.txt"));
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn never_follows_a_link_out_of_what_it_is_removing() {
        let home = made_up("link");
        std::os::unix::fs::symlink(home.join("Documents"), home.join(".cache/app/to-documents")).unwrap();
        std::os::unix::fs::symlink(home.join("Documents"), home.join(".local/share/Trash/files/to-documents")).unwrap();
        remove(&home, &[], &["bin", "cache"], SystemTime::now() + 3 * SETTLED);
        assert!(home.join("Documents/letter.txt").exists());
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn biggest_leaves_hidden_folders_out() {
        let home = made_up("biggest");
        fs::write(home.join("Documents/large"), vec![1u8; 100_000]).unwrap();
        let found = biggest(&home, 2);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].1, home.join("Documents/large"));
        assert!(found.iter().all(|f| !f.1.to_string_lossy().contains("/.cache/")));
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn reads_flatpaks_offer_and_sizes() {
        let offer = "These runtimes are pinned:\n  runtime/org.a.B/x86_64/1\n\n 1.\t   \torg.freedesktop.Platform\t24.08\tr\n 2.\t   \torg.gtk.Gtk3theme.Yaru\t3.22\tr\n\nProceed? [Y/n]: n\n";
        assert_eq!(unused(offer), [("org.freedesktop.Platform".to_string(), "24.08".to_string()), ("org.gtk.Gtk3theme.Yaru".into(), "3.22".into())]);
        assert_eq!(size_of("685.1\u{a0}MB"), Some(685_100_000));
        assert_eq!(size_of("1.2 GB"), Some(1_200_000_000));
    }

    #[test]
    fn says_full_by_what_is_left() {
        let disk = |total: u64, free: u64| Space { total: total * GB, free: free * GB, ..Space::default() }.full();
        assert!(disk(118, 9) && disk(32, 4) && disk(2000, 20));
        assert!(!disk(118, 40) && !disk(2000, 100));
        // On a stick, 1.2 GB free of 2 is not a full disk; almost nothing left is
        let stick = |free: u64| Space { total: 2 * GB, free, live: true, ..Space::default() }.full();
        assert!(!stick(12 * GB / 10) && stick(GB / 10));
    }

    #[test]
    fn freeing_pretend_space_leaves_the_unticked() {
        let mut session = Session::new(Some("full"));
        session.check();
        session.free(&["bin", "cache"]);
        assert!(session.space.items.iter().any(|i| i.key == "installers"));
        assert_eq!(session.json()["note"], "Freed 4.3 GB.");
    }
}
