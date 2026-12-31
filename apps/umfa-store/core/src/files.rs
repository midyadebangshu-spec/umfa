//! Apps that came as a file, from the person or from GitHub. A .deb is handed to
//! PackageKit. An AppImage has no installer: it is copied to the store's folder
//! and added to the app menu. What the store installed is noted down, so that it
//! can be listed and removed again.

use crate::{debian, App, Source};
use serde_json::{json, Value};
use std::fs;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FileKind {
    Deb,
    AppImage,
}

/// A file that has been looked at but not installed
#[derive(Clone, Debug)]
pub struct Offer {
    pub kind: FileKind,
    pub path: PathBuf,
    pub name: String,
    pub version: String,
    pub summary: String,
    /// The .deb's package name
    pub package: String,
}

/// Lower case letters, digits and dashes: safe in a file name and an id
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
        if out.len() >= 40 {
            break;
        }
    }
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() { "app".into() } else { out }
}

/// "Obsidian-1.5.3-x86_64.AppImage" is Obsidian, version 1.5.3
pub fn name_and_version(file: &str) -> (String, String) {
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    let mut name = Vec::new();
    let mut version = String::new();
    for part in stem.split(['-', '_', ' ']) {
        let bare = part.strip_prefix('v').unwrap_or(part);
        if bare.starts_with(|c: char| c.is_ascii_digit()) && bare.contains('.') {
            version = bare.to_string();
            break;
        }
        if ["x86", "64", "amd64", "x86_64", "x64", "linux"].contains(&part.to_ascii_lowercase().as_str()) {
            break;
        }
        name.push(part);
    }
    let name = if name.is_empty() { stem.to_string() } else { name.join(" ") };
    (name, version)
}

fn start_of(path: &Path) -> io::Result<[u8; 11]> {
    let mut start = [0u8; 11];
    fs::File::open(path)?.read_exact(&mut start)?;
    Ok(start)
}

/// What the file is, by its first bytes. Nothing in it is run.
pub fn inspect(path: &Path) -> Result<Offer, String> {
    let file = path.file_name().and_then(|n| n.to_str()).ok_or("That is not a file.")?.to_string();
    let start = start_of(path).map_err(|e| format!("Could not read {file}: {e}"))?;
    if &start[..8] == b"!<arch>\n" && file.to_ascii_lowercase().ends_with(".deb") {
        let fields = Command::new("dpkg-deb")
            .arg("-f")
            .arg(path)
            .args(["Package", "Version", "Description"])
            .output()
            .map_err(|e| format!("Could not read the package: {e}"))?;
        let text = String::from_utf8_lossy(&fields.stdout);
        let field = |name: &str| text.lines().find_map(|l| l.strip_prefix(name)).unwrap_or_default().trim().to_string();
        let package = field("Package:");
        if !fields.status.success() || package.is_empty() {
            return Err(format!("{file} is not a package that can be read."));
        }
        return Ok(Offer {
            kind: FileKind::Deb,
            path: path.to_path_buf(),
            name: package.clone(),
            version: field("Version:"),
            summary: field("Description:"),
            package,
        });
    }
    // An ELF program marked "AI", type 2
    if &start[..4] == b"\x7fELF" && &start[8..11] == b"AI\x02" {
        let (name, version) = name_and_version(&file);
        return Ok(Offer {
            kind: FileKind::AppImage,
            path: path.to_path_buf(),
            name,
            version,
            summary: "AppImage".into(),
            package: String::new(),
        });
    }
    Err(format!("{file} is not a .deb or an AppImage."))
}

// An AppImage carries its picture inside. Its own first part can unpack single
// files, which is asked for only once the person has said to install it.

const PICTURE_LIMIT: u64 = 4_000_000;
/// Linux's number for "text file busy"
const BUSY: i32 = 26;

/// Unpacks what matches `pattern` into `work`/squashfs-root
fn unpack(program: &Path, work: &Path, pattern: &str) {
    let mut unpacking = Command::new(program);
    unpacking
        .arg("--appimage-extract")
        .arg(pattern)
        .current_dir(work)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let started = Instant::now();
    // A program only just copied cannot be started while another one that is
    // starting still holds it open: "text file busy", gone in a moment
    let mut running = loop {
        match unpacking.spawn() {
            Ok(running) => break running,
            Err(e) if e.raw_os_error() == Some(BUSY) && started.elapsed() < Duration::from_secs(2) => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(_) => return,
        }
    };
    while matches!(running.try_wait(), Ok(None)) {
        if started.elapsed() > Duration::from_secs(20) {
            let _ = running.kill();
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The file's bytes and kind, if it is a picture and really lies under `root`
fn read_picture(root: &Path, path: &Path) -> Option<(Vec<u8>, &'static str)> {
    let real = fs::canonicalize(path).ok()?;
    let about = fs::metadata(&real).ok()?;
    if !real.starts_with(fs::canonicalize(root).ok()?) || !about.is_file() || about.len() > PICTURE_LIMIT {
        return None;
    }
    let bytes = fs::read(real).ok()?;
    if bytes.starts_with(b"\x89PNG") {
        Some((bytes, "png"))
    } else if String::from_utf8_lossy(&bytes[..bytes.len().min(2000)]).contains("<svg") {
        Some((bytes, "svg"))
    } else {
        None
    }
}

/// One picture by name, following its links as long as they stay inside
fn picture(program: &Path, work: &Path, name: &str) -> Option<(Vec<u8>, &'static str)> {
    let root = work.join("squashfs-root");
    let mut wanted = name.to_string();
    for _ in 0..4 {
        unpack(program, work, &wanted);
        let path = root.join(&wanted);
        let Ok(target) = fs::read_link(&path) else { return read_picture(&root, &path) };
        let next = Path::new(&wanted).parent().unwrap_or(Path::new("")).join(target);
        if !next.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir)) {
            return None;
        }
        wanted = next.to_str()?.trim_start_matches("./").to_string();
    }
    None
}

/// ".DirIcon" is where an AppImage says its picture is; some only have the file
fn icon_inside(program: &Path, work: &Path) -> Option<(Vec<u8>, &'static str)> {
    if let Some(found) = picture(program, work, ".DirIcon") {
        return Some(found);
    }
    unpack(program, work, "*.png");
    unpack(program, work, "*.svg");
    let mut names: Vec<String> = fs::read_dir(work.join("squashfs-root"))
        .ok()?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with(".png") || n.ends_with(".svg"))
        .collect();
    names.sort();
    names.iter().filter_map(|name| picture(program, work, name)).max_by_key(|(bytes, _)| bytes.len())
}

/// The store's own folder, and the app menu's
#[derive(Clone, Debug)]
pub struct Library {
    pub folder: PathBuf,
    pub menu: PathBuf,
}

impl Library {
    pub fn of_this_user() -> Library {
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
            .unwrap_or_else(std::env::temp_dir);
        Library { folder: data.join("umfa-store"), menu: data.join("applications") }
    }

    fn appimage(&self, slug: &str) -> PathBuf {
        self.folder.join(format!("{slug}.AppImage"))
    }

    fn record(&self, slug: &str) -> PathBuf {
        self.folder.join(format!("{slug}.json"))
    }

    fn entry(&self, slug: &str) -> PathBuf {
        self.menu.join(format!("umfa-appimage-{slug}.desktop"))
    }

    /// Notes down what was installed, so that it can be listed and removed
    pub fn note(&self, offer: &Offer, source: Source) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let slug = slug(&offer.name);
        let record = json!({
            "name": offer.name, "version": offer.version, "summary": offer.summary,
            "package": offer.package, "github": source == Source::GitHub,
        });
        fs::write(self.record(&slug), record.to_string())
    }

    fn write_entry(&self, slug: &str, name: &str, icon: Option<&Path>) -> io::Result<()> {
        // The rules for a .desktop file's Exec line
        let quoted: String = self.appimage(slug).to_string_lossy().chars()
            .flat_map(|c| if "\"`$\\".contains(c) { vec!['\\', '\\', c] } else if c == '%' { vec!['%', '%'] } else { vec![c] })
            .collect();
        let name: String = name.chars().filter(|c| !c.is_control()).collect();
        let icon = icon.map_or_else(|| "application-x-executable".into(), |p| p.to_string_lossy().replace('\\', "\\\\"));
        fs::write(
            self.entry(slug),
            format!("[Desktop Entry]\nType=Application\nName={name}\nExec=\"{quoted}\"\nIcon={icon}\nTerminal=false\nCategories=Utility;\n"),
        )
    }

    /// Puts the AppImage's picture beside it, names it in the menu entry and
    /// notes it down; an empty note means there was none to take
    fn take_icon(&self, slug: &str) -> io::Result<()> {
        let mut record: Value = serde_json::from_slice(&fs::read(self.record(slug))?)?;
        let work = self.folder.join(format!("{slug}.unpacking"));
        let _ = fs::remove_dir_all(&work);
        fs::create_dir_all(&work)?;
        let found = icon_inside(&self.appimage(slug), &work);
        fs::remove_dir_all(&work)?;
        let mut file = String::new();
        if let Some((bytes, kind)) = found {
            file = format!("{slug}.{kind}");
            fs::write(self.folder.join(&file), bytes)?;
            self.write_entry(slug, record["name"].as_str().unwrap_or(slug), Some(&self.folder.join(&file)))?;
        }
        record["icon"] = json!(file);
        fs::write(self.record(slug), record.to_string())
    }

    /// For AppImages added before their pictures were taken: each is tried once
    pub fn add_missing_icons(&self) {
        let Ok(entries) = fs::read_dir(&self.folder) else { return };
        for path in entries.flatten().map(|e| e.path()) {
            let Some(slug) = path.file_stem().and_then(|s| s.to_str()) else { continue };
            if path.extension().is_none_or(|e| e != "json") || !self.appimage(slug).is_file() {
                continue;
            }
            let tried = fs::read(&path).ok()
                .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
                .is_none_or(|record| !record["icon"].is_null());
            if !tried {
                let _ = self.take_icon(slug);
            }
        }
    }

    pub fn add_appimage(&self, offer: &Offer, source: Source) -> io::Result<()> {
        use std::os::unix::fs::PermissionsExt;
        fs::create_dir_all(&self.folder)?;
        fs::create_dir_all(&self.menu)?;
        let slug = slug(&offer.name);
        // A newer copy takes the place of the old one and its picture
        self.forget(&slug)?;
        let program = self.appimage(&slug);
        fs::copy(&offer.path, &program)?;
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755))?;
        self.write_entry(&slug, &offer.name, None)?;
        self.note(offer, source)?;
        // Without a picture it is still installed
        let _ = self.take_icon(&slug);
        Ok(())
    }

    /// Forgets an app; an AppImage's file and menu entry go with it
    pub fn forget(&self, slug: &str) -> io::Result<()> {
        let pictures = ["png", "svg"].map(|kind| self.folder.join(format!("{slug}.{kind}")));
        for path in [self.appimage(slug), self.entry(slug), self.record(slug)].into_iter().chain(pictures) {
            match fs::remove_file(&path) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
        }
        Ok(())
    }

    /// The AppImage's file, if the app is one
    pub fn program(&self, id: &str) -> Option<PathBuf> {
        let program = self.appimage(id.strip_prefix("file.")?);
        program.is_file().then_some(program)
    }

    pub fn app(offer: &Offer, source: Source) -> App {
        App {
            source,
            id: format!("file.{}", slug(&offer.name)),
            name: offer.name.clone(),
            summary: offer.summary.clone(),
            version: offer.version.clone(),
            package: offer.package.clone(),
            ..App::default()
        }
    }

    /// Everything noted down, and whether each is still there
    pub fn apps(&self, packages: &std::collections::HashSet<String>) -> Vec<(App, bool)> {
        let Ok(entries) = fs::read_dir(&self.folder) else { return Vec::new() };
        let mut found = Vec::new();
        for path in entries.flatten().map(|e| e.path()) {
            if path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            let Some(record) = fs::read(&path).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else { continue };
            let text = |key: &str| record[key].as_str().unwrap_or_default().to_string();
            let offer = Offer {
                kind: if text("package").is_empty() { FileKind::AppImage } else { FileKind::Deb },
                path: PathBuf::new(),
                name: text("name"),
                version: text("version"),
                summary: text("summary"),
                package: text("package"),
            };
            if offer.name.is_empty() {
                continue;
            }
            let source = if record["github"] == true { Source::GitHub } else { Source::File };
            let here = match offer.kind {
                FileKind::Deb => packages.contains(&debian::mark(&offer.package)),
                FileKind::AppImage => self.appimage(&slug(&offer.name)).is_file(),
            };
            let mut app = Library::app(&offer, source);
            if offer.kind == FileKind::AppImage {
                app.installed_size = fs::metadata(self.appimage(&slug(&offer.name))).map_or(0, |m| m.len());
            }
            let picture = text("icon");
            if !picture.is_empty() && !picture.contains('/') && self.folder.join(&picture).is_file() {
                app.icon_file = self.folder.join(picture);
            }
            found.push((app, here));
        }
        found.sort_by(|a, b| a.0.name.cmp(&b.0.name));
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_from_file_names() {
        assert_eq!(name_and_version("Obsidian-1.5.3-x86_64.AppImage"), ("Obsidian".into(), "1.5.3".into()));
        assert_eq!(name_and_version("Cool_App_v2.0.AppImage"), ("Cool App".into(), "2.0".into()));
        assert_eq!(name_and_version("Thing-x86_64.AppImage"), ("Thing".into(), String::new()));
        assert_eq!(slug("../My App! (beta)"), "my-app-beta");
        assert_eq!(slug("!!!"), "app");
    }

    #[test]
    fn waits_for_a_program_that_is_still_held_open() {
        use std::os::unix::fs::PermissionsExt;
        let work = std::env::temp_dir().join(format!("umfa-busy-{}", std::process::id()));
        let _ = fs::remove_dir_all(&work);
        fs::create_dir_all(&work).unwrap();
        let program = work.join("Toy.AppImage");
        fs::write(&program, "#!/bin/sh\n: > ran\n").unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        // Open for writing, as it is for a moment while another program starts
        let held = fs::OpenOptions::new().append(true).open(&program).unwrap();
        let letting_go = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(100));
            drop(held);
        });
        unpack(&program, &work, ".DirIcon");
        letting_go.join().unwrap();
        assert!(work.join("ran").is_file());
        fs::remove_dir_all(&work).unwrap();
    }

    #[test]
    fn takes_the_picture_an_appimage_names_and_no_file_outside_it() {
        use std::os::unix::fs::PermissionsExt;
        let root = std::env::temp_dir().join(format!("umfa-icon-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let library = Library { folder: root.join("data"), menu: root.join("menu") };
        let outside = root.join("secret.svg");
        fs::write(&outside, "<svg>secret</svg>").unwrap();
        // A script that unpacks a link and its picture, as a real one would
        let script = |link: &str| format!(
            "#!/bin/sh\nmkdir -p squashfs-root/art\ncase \"$2\" in\n.DirIcon) ln -sf '{link}' squashfs-root/.DirIcon;;\nart/toy.svg) echo '<svg/>' > squashfs-root/art/toy.svg;;\nesac\n"
        );
        let file = root.join("Toy.AppImage");
        let offer = Offer { kind: FileKind::AppImage, path: file.clone(), name: "Toy".into(), version: String::new(), summary: String::new(), package: String::new() };

        fs::write(&file, script("art/toy.svg")).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
        library.add_appimage(&offer, Source::File).unwrap();
        let picture = library.folder.join("toy.svg");
        assert_eq!(fs::read_to_string(&picture).unwrap(), "<svg/>\n");
        assert!(fs::read_to_string(library.entry("toy")).unwrap().contains(&format!("Icon={}\n", picture.display())));
        assert_eq!(library.apps(&Default::default())[0].0.icon_file, picture);

        fs::write(&file, script(outside.to_str().unwrap())).unwrap();
        library.add_appimage(&offer, Source::File).unwrap();
        assert!(!picture.exists() && library.apps(&Default::default())[0].0.icon_file.as_os_str().is_empty());
        assert!(fs::read_to_string(library.entry("toy")).unwrap().contains("Icon=application-x-executable"));
        library.forget("toy").unwrap();
        assert_eq!(fs::read_dir(&library.folder).unwrap().count(), 0);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_appimage_is_added_listed_and_removed() {
        let root = std::env::temp_dir().join(format!("umfa-files-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let library = Library { folder: root.join("data \"q\""), menu: root.join("menu") };
        let file = root.join("Toy-1.0.AppImage");
        fs::write(&file, b"\x7fELF\x02\x01\x01\x00AI\x02rest").unwrap();
        let offer = inspect(&file).unwrap();
        assert_eq!((offer.kind, offer.name.as_str(), offer.version.as_str()), (FileKind::AppImage, "Toy", "1.0"));
        library.add_appimage(&offer, Source::File).unwrap();
        let entry = fs::read_to_string(library.entry("toy")).unwrap();
        assert!(entry.contains("Name=Toy\n") && entry.contains("data \\\\\"q\\\\\"/toy.AppImage\""), "{entry}");
        assert!(library.program("file.toy").is_some());
        let listed = library.apps(&Default::default());
        assert_eq!((listed.len(), listed[0].0.id.as_str(), listed[0].1), (1, "file.toy", true));
        library.forget("toy").unwrap();
        assert!(library.apps(&Default::default()).is_empty() && library.program("file.toy").is_none());
        assert!(!library.entry("toy").exists());

        fs::write(&file, b"just some text here").unwrap();
        assert!(inspect(&file).unwrap_err().contains("not a .deb or an AppImage"));
        fs::remove_dir_all(&root).unwrap();
    }
}
