//! A person's own files on a Windows drive, found, measured and copied into
//! Home. No Qt here. See `docs/BRING-FILES.md`.
//!
//! The drive is only ever read, and nothing in Home is written over.

pub mod browsers;
mod copy;
mod db;
pub mod drives;
pub mod sample;
pub mod session;
#[cfg(test)]
mod tests;

pub use copy::{copy, free_space, Ended, Progress, Report};

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Documents,
    Pictures,
    Music,
    Videos,
    Desktop,
    Downloads,
    /// A folder on another drive, such as D:. The number is its place in
    /// `Scan::offered`
    Folder(u16),
}

impl Kind {
    pub const ALL: [Kind; 6] = [Kind::Documents, Kind::Pictures, Kind::Music, Kind::Videos, Kind::Desktop, Kind::Downloads];

    /// The folder's name in Windows, and in an English Home. Another drive's
    /// folders have their names in `Scan::offered`
    pub fn name(self) -> &'static str {
        match self {
            Kind::Documents => "Documents",
            Kind::Pictures => "Pictures",
            Kind::Music => "Music",
            Kind::Videos => "Videos",
            Kind::Desktop => "Desktop",
            Kind::Downloads => "Downloads",
            Kind::Folder(_) => "",
        }
    }

    /// Its line in `user-dirs.dirs`
    fn key(self) -> &'static str {
        match self {
            Kind::Documents => "XDG_DOCUMENTS_DIR",
            Kind::Pictures => "XDG_PICTURES_DIR",
            Kind::Music => "XDG_MUSIC_DIR",
            Kind::Videos => "XDG_VIDEOS_DIR",
            Kind::Desktop => "XDG_DESKTOP_DIR",
            Kind::Downloads => "XDG_DOWNLOAD_DIR",
            Kind::Folder(_) => "",
        }
    }
}

/// Someone with files on the drive
#[derive(Debug, Clone, PartialEq)]
pub struct Person {
    pub name: String,
    pub folder: PathBuf,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub kind: Kind,
    pub from: PathBuf,
    /// Where it sits inside its Documents, Pictures and so on
    pub within: PathBuf,
    pub size: u64,
    pub modified: SystemTime,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Why {
    /// A link, or a file that is not really on this drive
    Link,
    Unreadable(String),
}

/// Something that does not come across
#[derive(Debug, Clone, PartialEq)]
pub struct Missed {
    pub kind: Kind,
    pub path: PathBuf,
    pub why: Why,
}

/// One thing to tick on another drive
#[derive(Debug, Clone, PartialEq)]
pub struct Offered {
    /// The drive's name, which is also its folder in Home
    pub drive: String,
    /// Empty for the files loose at the top of the drive
    pub folder: String,
}

/// What one person has, and what other drives hold
#[derive(Debug, Default)]
pub struct Scan {
    pub files: Vec<Found>,
    pub folders: Vec<(Kind, PathBuf)>,
    pub missed: Vec<Missed>,
    /// Their own folders that are none of the kinds, so are not brought
    pub elsewhere: Vec<String>,
    /// From other drives: `Kind::Folder(n)` is the nth of these
    pub offered: Vec<Offered>,
}

impl Scan {
    /// How many files of a kind, and their size in bytes
    pub fn total(&self, kind: Kind) -> (u64, u64) {
        self.files.iter().filter(|f| f.kind == kind).fold((0, 0), |(count, size), f| (count + 1, size + f.size))
    }

    /// Adds what is at the top of another drive, such as D:. It goes into a
    /// folder of Home named after the drive
    pub fn add_drive(&mut self, drive: &Path, name: &str) {
        let name = name.trim().replace('/', "-");
        let name = if name.is_empty() || name.starts_with('.') { "Other drive" } else { &name };
        // Two drives of one name keep apart
        let mut home = name.to_string();
        for number in 2.. {
            if !self.offered.iter().any(|o| o.drive == home) {
                break;
            }
            home = format!("{name} ({number})");
        }
        // Where Users holds people, their files are brought as theirs
        let lived_in = !people(drive).is_empty();
        let mut loose = Vec::new();
        for entry in entries(drive).unwrap_or_default() {
            let top = entry.file_name().to_string_lossy().into_owned();
            let lower = top.to_lowercase();
            let windows = lower.starts_with('$') || lower.starts_with("found.") || NOT_THEIRS.contains(&lower.as_str());
            if windows || lower.starts_with('.') || left_out(&lower) || (lived_in && lower == "users") {
                continue;
            }
            match entry.file_type() {
                Ok(t) if t.is_dir() => {
                    let kind = Kind::Folder(self.offered.len() as u16);
                    let within = Path::new(&home).join(entry.file_name());
                    let before = (self.files.len(), self.missed.len(), self.folders.len());
                    self.folders.push((kind, within.clone()));
                    walk(kind, &entry.path(), &within, self);
                    if (self.files.len(), self.missed.len()) == (before.0, before.1) {
                        self.folders.truncate(before.2);
                    } else {
                        self.offered.push(Offered { drive: home.clone(), folder: top });
                    }
                }
                // Page and hibernation files are Windows' own
                _ if lower.ends_with(".sys") => {}
                _ => loose.push(entry),
            }
        }
        if loose.is_empty() {
            return;
        }
        let kind = Kind::Folder(self.offered.len() as u16);
        for entry in loose {
            add(kind, &entry, Path::new(&home).join(entry.file_name()), self);
        }
        self.offered.push(Offered { drive: home, folder: String::new() });
    }
}

/// Folders in `Users` that are no one's
const NOT_PEOPLE: [&str; 6] = ["public", "default", "default user", "all users", "defaultuser0", "wdagutilityaccount"];
/// What Windows puts in a person's folder that holds nothing of theirs
const WINDOWS_OWN: [&str; 10] =
    ["appdata", "contacts", "favorites", "links", "saved games", "searches", "3d objects", "microsoftedgebackups", "intelgraphicsprofiles", "tracing"];
/// What is at the top of a drive and is Windows' or a program's, not theirs.
/// Installed programs do not come across
const NOT_THEIRS: [&str; 18] = [
    "windows",
    "windows.old",
    "program files",
    "program files (x86)",
    "programdata",
    "windowsapps",
    "wpsystem",
    "xboxgames",
    "wudownloadcache",
    "deliveryoptimization",
    "system volume information",
    "recovery",
    "perflogs",
    "msocache",
    "config.msi",
    "documents and settings",
    "bootmgr",
    "bootnxt",
];
/// The links Windows keeps inside Documents, to folders brought anyway
const FOLDER_LINKS: [&str; 3] = ["my music", "my pictures", "my videos"];

/// What is in a folder, in the order of the names
fn entries(folder: &Path) -> std::io::Result<Vec<fs::DirEntry>> {
    let mut all = fs::read_dir(folder)?.collect::<std::io::Result<Vec<_>>>()?;
    all.sort_by_key(fs::DirEntry::file_name);
    Ok(all)
}

/// The folders inside one, links not counted
fn folders_in(folder: &Path) -> Vec<(String, PathBuf)> {
    let all = entries(folder).unwrap_or_default();
    let real = all.into_iter().filter(|e| e.file_type().is_ok_and(|t| t.is_dir()));
    real.map(|e| (e.file_name().to_string_lossy().into_owned(), e.path())).collect()
}

/// Windows does not mind capitals, so neither does this
fn child(folder: &Path, name: &str) -> Option<PathBuf> {
    folders_in(folder).into_iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, path)| path)
}

/// "OneDrive", or "OneDrive - Some Company"
fn is_onedrive(name: &str) -> bool {
    name.to_lowercase().starts_with("onedrive")
}

/// The person's folder, and OneDrive's inside it, which may hold Desktop,
/// Documents and Pictures instead
fn homes(person: &Path) -> Vec<PathBuf> {
    let onedrives = folders_in(person).into_iter().filter(|(name, _)| is_onedrive(name)).map(|(_, path)| path);
    std::iter::once(person.to_path_buf()).chain(onedrives).collect()
}

/// The people with files on a drive
pub fn people(drive: &Path) -> Vec<Person> {
    let Some(users) = child(drive, "Users") else { return Vec::new() };
    folders_in(&users)
        .into_iter()
        .filter(|(name, _)| !NOT_PEOPLE.contains(&name.to_lowercase().as_str()))
        .filter(|(_, folder)| folders_in(folder).iter().any(|(n, _)| is_onedrive(n) || Kind::ALL.iter().any(|k| n.eq_ignore_ascii_case(k.name()))))
        .map(|(name, folder)| Person { name, folder })
        .collect()
}

/// Windows' and Office's own bits and pieces
fn left_out(name: &str) -> bool {
    matches!(name, "desktop.ini" | "thumbs.db" | "$recycle.bin") || name.ends_with(".lnk") || name.starts_with("~$")
}

fn walk(kind: Kind, folder: &Path, within: &Path, scan: &mut Scan) {
    let unreadable = |path: &Path, e: std::io::Error| Missed { kind, path: path.into(), why: Why::Unreadable(e.to_string()) };
    let all = match entries(folder) {
        Ok(all) => all,
        Err(e) => return scan.missed.push(unreadable(folder, e)),
    };
    for entry in all {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if left_out(&name) {
            continue;
        }
        let within = within.join(entry.file_name());
        match entry.file_type() {
            Ok(t) if t.is_dir() => {
                scan.folders.push((kind, within.clone()));
                walk(kind, &entry.path(), &within, scan);
            }
            Ok(t) if t.is_symlink() && FOLDER_LINKS.contains(&name.as_str()) => {}
            _ => add(kind, &entry, within, scan),
        }
    }
}

/// Something that is not a folder
fn add(kind: Kind, entry: &fs::DirEntry, within: PathBuf, scan: &mut Scan) {
    let path = entry.path();
    let why = match entry.file_type() {
        Ok(t) if t.is_file() => match entry.metadata().and_then(|m| Ok((m.len(), m.modified()?))) {
            Ok((size, modified)) => return scan.files.push(Found { kind, from: path, within, size, modified }),
            Err(e) => Why::Unreadable(e.to_string()),
        },
        // A link is never followed: it may lead anywhere
        Ok(_) => Why::Link,
        Err(e) => Why::Unreadable(e.to_string()),
    };
    scan.missed.push(Missed { kind, path, why });
}

/// Looks through everything of one person's. Reads names and sizes only
pub fn scan(person: &Person) -> Scan {
    let mut scan = Scan::default();
    for (at, home) in homes(&person.folder).iter().enumerate() {
        let onedrive = (at > 0).then(|| home.file_name().unwrap_or_default().to_string_lossy().into_owned());
        for kind in Kind::ALL {
            if let Some(folder) = child(home, kind.name()) {
                walk(kind, &folder, Path::new(""), &mut scan);
            }
        }
        for entry in entries(home).unwrap_or_default() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let lower = name.to_lowercase();
            let Ok(t) = entry.file_type() else { continue };
            if let Some(kind) = Kind::ALL.into_iter().find(|k| lower.eq_ignore_ascii_case(k.name())) {
                // Moved elsewhere in Windows, leaving a link: say so
                if t.is_symlink() {
                    scan.missed.push(Missed { kind, path: entry.path(), why: Why::Link });
                }
                continue;
            }
            if lower.starts_with('.') || left_out(&lower) {
                continue;
            }
            let theirs = match &onedrive {
                // Loose files in OneDrive are theirs too
                Some(_) => t.is_file() || (t.is_dir() && entries(&entry.path()).is_ok_and(|e| !e.is_empty())),
                None => t.is_dir() && !is_onedrive(&name) && !WINDOWS_OWN.contains(&lower.as_str()) && entries(&entry.path()).is_ok_and(|e| !e.is_empty()),
            };
            if theirs {
                scan.elsewhere.push(match &onedrive {
                    Some(drive) => format!("{drive}/{name}"),
                    None => name,
                });
            }
        }
    }
    scan
}

/// Where each kind goes in Home, by the names this Home uses
#[derive(Debug, Clone)]
pub struct Places {
    kinds: [PathBuf; 6],
    /// Other drives' folders sit straight in it, under the drive's name
    home: PathBuf,
}

impl Places {
    pub fn of(home: &Path) -> Places {
        let set = fs::read_to_string(home.join(".config/user-dirs.dirs")).unwrap_or_default();
        let kinds = Kind::ALL.map(|kind| {
            let named = set
                .lines()
                .filter_map(|line| line.trim().strip_prefix(kind.key())?.strip_prefix('='))
                .filter_map(|value| {
                    let value = value.trim_matches('"');
                    match value.strip_prefix("$HOME") {
                        // "$HOME" alone means there is no such folder
                        Some(rest) => Some(rest.trim_start_matches('/')).filter(|r| !r.is_empty()).map(|r| home.join(r)),
                        None => Some(PathBuf::from(value)).filter(|p| p.is_absolute()),
                    }
                })
                .last();
            named.unwrap_or_else(|| home.join(kind.name()))
        });
        Places { kinds, home: home.into() }
    }

    pub fn get(&self, kind: Kind) -> &Path {
        Kind::ALL.iter().position(|&k| k == kind).map_or(&self.home, |at| &self.kinds[at])
    }
}
