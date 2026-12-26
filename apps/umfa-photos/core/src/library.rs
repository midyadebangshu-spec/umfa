//! The folders of photos, the favourites, and the two things done to a file.

use crate::exif;
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::UNIX_EPOCH;

/// Files taken to be photos. Whether one can be drawn depends on the computer
const KINDS: [&str; 12] = ["jpg", "jpeg", "png", "gif", "webp", "bmp", "tif", "tiff", "heic", "heif", "avif", "svg"];

pub fn is_photo(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| KINDS.contains(&e.to_ascii_lowercase().as_str()))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Photo {
    pub path: PathBuf,
    pub name: String,
    /// When it was taken: year, month, day, hour, minute
    pub when: [u32; 5],
    /// Width and height as it is seen; 0 where the file does not say
    pub size: [u32; 2],
}

/// A file's time, by this computer's clock
pub fn local(seconds: i64) -> [u32; 5] {
    let time = seconds as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // Writes only into `tm`
    if unsafe { libc::localtime_r(&time, &mut tm) }.is_null() {
        return [1970, 1, 1, 0, 0];
    }
    [(tm.tm_year + 1900).max(0) as u32, (tm.tm_mon + 1) as u32, tm.tm_mday as u32, tm.tm_hour as u32, tm.tm_min as u32]
}

/// The camera's time where there is one, or else the file's
pub fn photo(path: &Path) -> Option<Photo> {
    let meta = fs::metadata(path).ok().filter(|m| m.is_file())?;
    let name = path.file_name()?.to_str()?.to_string();
    path.to_str()?;
    let changed = meta.modified().ok().and_then(|m| m.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64);
    let facts = exif::read(path, exif::HEAD);
    let when = facts.taken.unwrap_or_else(|| local(changed));
    Some(Photo { path: path.to_path_buf(), name, when, size: [facts.width, facts.height] })
}

/// The newest first
pub fn sort(photos: &mut [Photo]) {
    photos.sort_by(|a, b| b.when.cmp(&a.when).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
}

/// The photos in a folder, not in the folders within it
pub fn scan(folder: &Path) -> std::io::Result<Vec<Photo>> {
    let mut photos: Vec<Photo> = fs::read_dir(folder)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| is_photo(p) && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')))
        .filter_map(|p| photo(&p))
        .collect();
    sort(&mut photos);
    Ok(photos)
}

/// The Pictures folder, by the name the person's system gives it
pub fn pictures(home: &Path, config: &Path) -> PathBuf {
    let dirs = fs::read_to_string(config.join("user-dirs.dirs")).unwrap_or_default();
    dirs.lines()
        .find_map(|l| l.trim().strip_prefix("XDG_PICTURES_DIR=\""))
        .and_then(|v| v.strip_suffix('"'))
        .map(|v| match v.strip_prefix("$HOME/") {
            Some(rest) => home.join(rest),
            None => PathBuf::from(v),
        })
        // "$HOME/" alone means there is no such folder
        .filter(|p| p.is_absolute() && p != home && !p.starts_with("$HOME"))
        .unwrap_or_else(|| home.join("Pictures"))
}

/// The folders inside `folder`, by name
pub fn folders(folder: &Path) -> Vec<(String, PathBuf)> {
    let mut found: Vec<(String, PathBuf)> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .filter_map(|p| Some((p.file_name()?.to_str()?.to_string(), p.clone())))
        .filter(|(name, _)| !name.starts_with('.'))
        .collect();
    found.sort_by_key(|(name, _)| name.to_lowercase());
    found
}

pub fn favourites(file: &Path) -> Vec<PathBuf> {
    let read: Value = fs::read_to_string(file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    read["favourites"].as_array().into_iter().flatten().filter_map(|p| p.as_str().map(PathBuf::from)).collect()
}

/// Kept on this computer only, readable by the person only
pub fn keep_favourites(file: &Path, paths: &[PathBuf]) -> std::io::Result<()> {
    let list: Vec<&str> = paths.iter().filter_map(|p| p.to_str()).collect();
    let folder = file.parent().ok_or(std::io::ErrorKind::NotFound)?;
    fs::DirBuilder::new().recursive(true).mode(0o700).create(folder)?;
    let half = file.with_extension(format!("{}.new", std::process::id()));
    fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&half)?.write_all(json!({ "favourites": list }).to_string().as_bytes())?;
    fs::rename(half, file)
}

fn done(command: &mut Command) -> bool {
    command.output().is_ok_and(|o| o.status.success())
}

/// To the Bin, never deleted outright. `path` is a full one
pub fn bin(path: &Path) -> Result<(), String> {
    if done(Command::new("gio").args(["trash", "--"]).arg(path)) || done(Command::new("kioclient").arg("move").arg(path).arg("trash:/")) {
        return Ok(());
    }
    Err("It could not be moved to the Bin.".into())
}

pub fn wallpaper(path: &Path) -> Result<(), String> {
    if done(Command::new("plasma-apply-wallpaperimage").arg(path)) {
        return Ok(());
    }
    Err("The wallpaper could not be changed.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test;

    #[test]
    fn lists_photos_newest_first_by_when_they_were_taken() {
        let at = test::folder("scan");
        fs::write(at.join("camera.jpg"), test::jpeg(true, 1)).unwrap();
        for (name, seconds) in [("old.PNG", 100_000u64), ("new.png", 4_000_000_000), ("notes.txt", 1), (".hidden.jpg", 1)] {
            fs::write(at.join(name), b"x").unwrap();
            fs::File::options().write(true).open(at.join(name)).unwrap().set_modified(UNIX_EPOCH + std::time::Duration::from_secs(seconds)).unwrap();
        }
        fs::create_dir(at.join("Holiday.jpg")).unwrap();
        fs::create_dir(at.join(".cache")).unwrap();
        let names: Vec<String> = scan(&at).unwrap().into_iter().map(|p| p.name).collect();
        assert_eq!(names, ["new.png", "camera.jpg", "old.PNG"]);
        assert_eq!(folders(&at).into_iter().map(|f| f.0).collect::<Vec<_>>(), ["Holiday.jpg"]);
        fs::remove_dir_all(at).unwrap();
    }

    #[test]
    fn finds_the_pictures_folder() {
        let at = test::folder("dirs");
        let home = Path::new("/home/a");
        assert_eq!(pictures(home, &at), Path::new("/home/a/Pictures"));
        for (line, want) in [("\"$HOME/Bilder\"", "/home/a/Bilder"), ("\"/data/photos\"", "/data/photos"), ("\"$HOME/\"", "/home/a/Pictures")] {
            fs::write(at.join("user-dirs.dirs"), format!("# made by the system\nXDG_PICTURES_DIR={line}\n")).unwrap();
            assert_eq!(pictures(home, &at), Path::new(want), "{line}");
        }
        fs::remove_dir_all(at).unwrap();
    }

    #[test]
    fn keeps_favourites() {
        let at = test::folder("fav");
        let file = at.join("umfa/photos.json");
        assert!(favourites(&file).is_empty());
        keep_favourites(&file, &["/a.jpg".into(), "/b \"c\".png".into()]).unwrap();
        assert_eq!(favourites(&file), [PathBuf::from("/a.jpg"), "/b \"c\".png".into()]);
        fs::remove_dir_all(at).unwrap();
    }
}
