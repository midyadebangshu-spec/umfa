//! Takes the hidden details out of a file: where a photo was taken, who wrote a
//! document, which phone filmed a video.
//!
//! Nothing is re-encoded, so pictures and sound stay exactly as they were. A
//! file that cannot be understood is refused rather than half cleaned.

mod office;
mod photo;
mod video;

use std::collections::BTreeSet;
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

pub const LOCATION: &str = "Location";
pub const CAMERA: &str = "Camera or phone";
pub const DATE: &str = "Date and time";
pub const NAMES: &str = "Names and captions";
pub const EDITING: &str = "Editing details";
pub const NOTES: &str = "Notes and comments";
pub const PREVIEW: &str = "Small preview picture";
pub const HIDDEN: &str = "Extra data hidden after the end";
pub const OTHER: &str = "Other camera and app details";
pub const AUTHOR: &str = "Author, title and dates";
pub const PROGRAM: &str = "Program and company";
pub const FIELDS: &str = "Custom fields";
pub const TAGS: &str = "Titles and tags";

/// What a file carries besides what it shows
#[derive(Default, Debug, Clone, PartialEq)]
pub struct Report {
    /// What will be removed
    pub found: BTreeSet<&'static str>,
    /// What this cannot remove, said plainly
    pub stays: BTreeSet<&'static str>,
}

/// Read whole into memory below this; videos are never read whole
const LARGEST: u64 = 600 * 1024 * 1024;

const UNKNOWN: &str = "This kind of file is not supported yet";
const DAMAGED: &str = "This file is damaged, or not what its name says";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Jpeg,
    Png,
    Webp,
    Video,
    Mp3,
    Office,
}

/// By what is in the file, not by its name; the name only tells a document
/// from any other zip, and an MP3 from noise
fn kind(path: &Path) -> Result<Kind, String> {
    let mut start = Vec::with_capacity(12);
    fs::File::open(path).and_then(|f| f.take(12).read_to_end(&mut start)).map_err(|_| "This file cannot be opened")?;
    let ending = path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase();
    let at = |from: usize, what: &[u8]| start.get(from..from + what.len()) == Some(what);
    Ok(if at(0, b"\xFF\xD8\xFF") {
        Kind::Jpeg
    } else if at(0, b"\x89PNG\r\n\x1a\n") {
        Kind::Png
    } else if at(0, b"RIFF") && at(8, b"WEBP") {
        Kind::Webp
    } else if at(4, b"ftyp") && !["heic", "heif", "avif", "cr3"].contains(&ending.as_str()) || at(4, b"moov") || at(4, b"wide") {
        Kind::Video
    } else if at(0, b"PK\x03\x04") && ["docx", "xlsx", "pptx", "odt", "ods", "odp", "odg"].contains(&ending.as_str()) {
        Kind::Office
    } else if ending == "mp3" && (at(0, b"ID3") || start.first() == Some(&0xFF)) {
        Kind::Mp3
    } else {
        return Err(UNKNOWN.into());
    })
}

/// The cleaned bytes of a file small enough to hold, and what was in it
fn stripped(kind: Kind, path: &Path) -> Result<(Vec<u8>, Report), String> {
    if fs::metadata(path).map_err(|_| "This file cannot be opened")?.len() > LARGEST {
        return Err("This file is too large".into());
    }
    let bytes = fs::read(path).map_err(|_| "This file cannot be opened")?;
    let mut report = Report::default();
    let clean = match kind {
        Kind::Jpeg => photo::jpeg(&bytes, &mut report),
        Kind::Png => photo::png(&bytes, &mut report),
        Kind::Webp => photo::webp(&bytes, &mut report),
        Kind::Office => office::clean(&bytes, &mut report),
        Kind::Mp3 => Some(mp3(&bytes, &mut report)),
        Kind::Video => None,
    };
    Ok((clean.ok_or(DAMAGED)?, report))
}

/// Look, without changing anything
pub fn inspect(path: &Path) -> Result<Report, String> {
    match kind(path)? {
        Kind::Video => {
            let mut file = fs::File::open(path).map_err(|_| "This file cannot be opened")?;
            Ok(video::scan(&mut file).ok_or(DAMAGED)?.1)
        }
        kind => Ok(stripped(kind, path)?.1),
    }
}

/// Write a copy without the hidden details, or with `replace` put it in place of
/// the original. Returns the file that is now clean.
pub fn clean(path: &Path, replace: bool) -> Result<PathBuf, String> {
    let kind = kind(path)?;
    // A link's target is what holds the details
    let path = if replace { fs::canonicalize(path).map_err(|_| "This file cannot be opened")? } else { path.to_owned() };
    let (target, file) = if replace { beside(&path) } else { fresh(&path) }.map_err(|_| "Nothing can be saved in this folder")?;
    let result = write(kind, &path, &target, file).and_then(|()| {
        // Never hand back a copy that still tells something
        match inspect(&target) {
            Ok(after) if after.found.is_empty() => Ok(()),
            _ => Err("Some details could not be removed".into()),
        }
    });
    if let Err(why) = result {
        let _ = fs::remove_file(&target);
        return Err(why);
    }
    if replace {
        if fs::rename(&target, &path).is_err() {
            let _ = fs::remove_file(&target);
            return Err("The original could not be replaced".into());
        }
        return Ok(path);
    }
    Ok(target)
}

fn write(kind: Kind, source: &Path, target: &Path, mut file: fs::File) -> Result<(), String> {
    const FULL: &str = "It could not be saved; is the disk full?";
    if kind == Kind::Video {
        // Copied as it is, then the details are blanked where they lie, so
        // nothing else in the file moves
        let mut from = fs::File::open(source).map_err(|_| "This file cannot be opened")?;
        let (patches, _) = video::scan(&mut from).ok_or(DAMAGED)?;
        from.seek(SeekFrom::Start(0)).map_err(|_| DAMAGED)?;
        std::io::copy(&mut from, &mut file).map_err(|_| FULL)?;
        for patch in patches {
            file.seek(SeekFrom::Start(patch.at)).and_then(|_| file.write_all(&patch.bytes)).map_err(|_| FULL)?;
        }
    } else {
        file.write_all(&stripped(kind, source)?.0).map_err(|_| FULL)?;
    }
    if let Ok(meta) = fs::metadata(source) {
        let _ = fs::set_permissions(target, meta.permissions());
    }
    file.sync_all().map_err(|_| FULL.into())
}

/// "photo (clean).jpg", or "(clean 2)" and so on: never over another file
fn fresh(path: &Path) -> std::io::Result<(PathBuf, fs::File)> {
    let stem = path.file_stem().unwrap_or_default();
    for n in 1..1000 {
        let mut name = stem.to_owned();
        name.push(if n == 1 { " (clean)".into() } else { format!(" (clean {n})") });
        if let Some(ending) = path.extension() {
            name.push(".");
            name.push(ending);
        }
        let target = path.with_file_name(name);
        match fs::OpenOptions::new().write(true).create_new(true).open(&target) {
            Ok(file) => return Ok((target, file)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::ErrorKind::AlreadyExists.into())
}

/// A working file in the same folder, so that taking the original's place is one
/// step. It keeps the ending, which tells what kind of file it is
fn beside(path: &Path) -> std::io::Result<(PathBuf, fs::File)> {
    let ending = path.extension().and_then(|e| e.to_str()).unwrap_or("part");
    let target = path.with_file_name(format!(".umfa-metadata-{}.{ending}", std::process::id()));
    let _ = fs::remove_file(&target);
    let file = fs::OpenOptions::new().write(true).create_new(true).open(&target)?;
    Ok((target, file))
}

/// Drops the tags before and after the sound
fn mp3(mut bytes: &[u8], report: &mut Report) -> Vec<u8> {
    while bytes.len() > 10 && bytes.starts_with(b"ID3") {
        let size = bytes[6..10].iter().fold(0usize, |size, b| (size << 7) | usize::from(b & 0x7F));
        let whole = 10 + size + if bytes[5] & 0x10 != 0 { 10 } else { 0 };
        report.found.insert(TAGS);
        bytes = bytes.get(whole..).unwrap_or_default();
    }
    loop {
        let n = bytes.len();
        if n >= 128 && bytes[n - 128..].starts_with(b"TAG") {
            bytes = &bytes[..n - 128];
        } else if n >= 32 && bytes[n - 32..].starts_with(b"APETAGEX") {
            let number = |from: usize| u32::from_le_bytes([bytes[from], bytes[from + 1], bytes[from + 2], bytes[from + 3]]);
            let header = if number(n - 12) & 0x8000_0000 != 0 { 32 } else { 0 };
            bytes = &bytes[..n.saturating_sub((number(n - 20) as usize).max(32) + header)];
        } else {
            break;
        }
        report.found.insert(TAGS);
    }
    bytes.to_vec()
}

#[cfg(test)]
mod tests;
