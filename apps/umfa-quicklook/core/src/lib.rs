//! What a file is and what there is to show of it. No Qt. Files are only ever read.

use std::cmp::Ordering;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::Read;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::UNIX_EPOCH;

/// How much of a text file is shown
pub const TEXT_LIMIT: usize = 100_000;
/// How many of a folder's items are listed
pub const LIST_LIMIT: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Image,
    Animation,
    Text,
    Pdf,
    Audio,
    Video,
    Folder,
    Other,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Kind::Image => "image",
            Kind::Animation => "animation",
            Kind::Text => "text",
            Kind::Pdf => "pdf",
            Kind::Audio => "audio",
            Kind::Video => "video",
            Kind::Folder => "folder",
            Kind::Other => "other",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub folder: bool,
    pub size: u64,
}

#[derive(Debug, Clone)]
pub struct Look {
    pub path: PathBuf,
    pub name: String,
    pub kind: Kind,
    /// "PNG image", "Word document", "Folder"
    pub kind_name: String,
    pub size: u64,
    /// Milliseconds since 1970, or 0 when unknown
    pub modified: u64,
    pub text: String,
    /// The text or the list is not all of it
    pub cut: bool,
    pub entries: Vec<Entry>,
    /// Items in a folder
    pub count: usize,
    pub pages: u32,
    /// Height of a PDF page over its width
    pub ratio: f64,
    /// Why nothing can be shown
    pub problem: String,
}

fn extension(path: &Path) -> String {
    path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

fn kind_name(kind: Kind, ext: &str) -> String {
    let upper = ext.to_uppercase();
    match ext {
        "doc" | "docx" | "odt" => "Word document".into(),
        "xls" | "xlsx" | "ods" => "Spreadsheet".into(),
        "ppt" | "pptx" | "odp" => "Presentation".into(),
        "zip" | "7z" | "rar" | "tar" | "gz" | "xz" | "zst" => format!("{upper} archive"),
        "exe" | "msi" => "Windows program".into(),
        "iso" => "Disc image".into(),
        _ => match kind {
            Kind::Folder => "Folder".into(),
            Kind::Pdf => "PDF document".into(),
            Kind::Text if ext.is_empty() || ext == "txt" => "Text".into(),
            Kind::Text => format!("{upper} text"),
            _ => {
                let what = match kind {
                    Kind::Image | Kind::Animation => "image",
                    Kind::Audio => "audio",
                    Kind::Video => "video",
                    _ => "file",
                };
                if ext.is_empty() || ext.len() > 5 {
                    let mut all = what.to_string();
                    all[..1].make_ascii_uppercase();
                    all
                } else {
                    format!("{upper} {what}")
                }
            }
        },
    }
}

/// By the first bytes where they are certain, then by the name, then by whether it reads as text
fn kind_of(path: &Path, head: &[u8]) -> Kind {
    let ext = extension(path);
    if head.starts_with(b"%PDF-") {
        return Kind::Pdf;
    }
    if head.starts_with(b"GIF8") {
        return Kind::Animation;
    }
    if head.starts_with(b"\x89PNG") || head.starts_with(b"\xff\xd8\xff") || (head.starts_with(b"RIFF") && head.get(8..12) == Some(b"WEBP")) {
        return Kind::Image;
    }
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "bmp" | "webp" | "svg" | "ico" => Kind::Image,
        "mp3" | "flac" | "ogg" | "oga" | "opus" | "wav" | "m4a" | "aac" => Kind::Audio,
        "mp4" | "m4v" | "mkv" | "webm" | "mov" | "avi" | "mpg" | "mpeg" | "wmv" | "flv" | "3gp" | "ogv" => Kind::Video,
        _ if reads_as_text(head) => Kind::Text,
        _ => Kind::Other,
    }
}

/// UTF-8 with no zero bytes. A letter cut in half at the end of `head` is allowed
fn reads_as_text(head: &[u8]) -> bool {
    !head.contains(&0)
        && match std::str::from_utf8(head) {
            Ok(_) => true,
            Err(e) => e.error_len().is_none(),
        }
}

/// Names as a file manager sorts them: without case, and "2" before "10"
pub fn natural(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    let number = |it: &mut std::iter::Peekable<std::str::Chars>| {
        let mut n = String::new();
        while let Some(c) = it.peek().filter(|c| c.is_ascii_digit()) {
            n.push(*c);
            it.next();
        }
        n.trim_start_matches('0').to_string()
    };
    loop {
        let order = match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return a.cmp(b),
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let (m, n) = (number(&mut x), number(&mut y));
                (m.len(), m).cmp(&(n.len(), n))
            }
            (Some(c), Some(d)) => {
                x.next();
                y.next();
                c.to_lowercase().cmp(d.to_lowercase())
            }
        };
        if order != Ordering::Equal {
            return order;
        }
    }
}

/// The items of a folder that are not hidden: folders first, then by name
fn listed(folder: &Path) -> std::io::Result<Vec<(PathBuf, bool)>> {
    let mut all: Vec<(PathBuf, bool)> = fs::read_dir(folder)?
        .flatten()
        .filter(|e| !e.file_name().as_bytes().starts_with(b"."))
        .map(|e| {
            let path = e.path();
            let folder = path.is_dir();
            (path, folder)
        })
        .collect();
    all.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| natural(&a.0.to_string_lossy(), &b.0.to_string_lossy())));
    Ok(all)
}

/// What the arrows go through: the files beside `path`, `path` among them
pub fn neighbours(path: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = path.parent().and_then(|p| listed(p).ok()).unwrap_or_default().into_iter().map(|e| e.0).collect();
    if !all.iter().any(|p| p == path) {
        all.insert(0, path.to_path_buf());
    }
    all
}

pub fn look(path: &Path) -> Look {
    let name = path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned();
    let mut look = Look {
        path: path.to_path_buf(),
        name,
        kind: Kind::Other,
        kind_name: "File".into(),
        size: 0,
        modified: 0,
        text: String::new(),
        cut: false,
        entries: Vec::new(),
        count: 0,
        pages: 0,
        ratio: 1.414,
        problem: String::new(),
    };
    let meta = match fs::metadata(path) {
        Ok(meta) => meta,
        Err(_) => {
            look.problem = "This file can't be opened".into();
            return look;
        }
    };
    look.modified = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64);
    let ext = extension(path);
    if meta.is_dir() {
        look.kind = Kind::Folder;
        look.kind_name = "Folder".into();
        match listed(path) {
            Ok(all) => {
                look.count = all.len();
                look.cut = all.len() > LIST_LIMIT;
                look.entries = all
                    .into_iter()
                    .take(LIST_LIMIT)
                    .map(|(p, folder)| Entry {
                        name: p.file_name().unwrap_or_default().to_string_lossy().into_owned(),
                        folder,
                        size: fs::metadata(&p).map_or(0, |m| m.len()),
                    })
                    .collect();
            }
            Err(_) => look.problem = "This folder can't be opened".into(),
        }
        return look;
    }
    look.size = meta.len();
    // Reading a pipe or a device could wait for ever
    if !meta.is_file() {
        look.problem = "There is nothing to show for this".into();
        return look;
    }
    let mut head = Vec::new();
    if File::open(path).and_then(|f| f.take(TEXT_LIMIT as u64).read_to_end(&mut head)).is_err() {
        look.problem = "This file can't be opened".into();
        return look;
    }
    look.kind = kind_of(path, &head);
    look.kind_name = kind_name(look.kind, &ext);
    match look.kind {
        Kind::Text => {
            look.cut = look.size > head.len() as u64;
            look.text = String::from_utf8_lossy(&head).trim_end_matches('\u{fffd}').to_string();
        }
        Kind::Pdf => match pdf_info(path) {
            Some((pages, ratio)) => (look.pages, look.ratio) = (pages, ratio),
            None => look.problem = "This PDF can't be shown here. It may be locked with a password".into(),
        },
        _ => {}
    }
    look
}

/// Pages and the first page's shape, from `pdfinfo`'s report
fn read_info(report: &str) -> Option<(u32, f64)> {
    let field = |name: &str| report.lines().find_map(|l| l.strip_prefix(name));
    let pages: u32 = field("Pages:")?.trim().parse().ok()?;
    let ratio = field("Page size:").and_then(|line| {
        let mut words = line.split_whitespace();
        let width: f64 = words.next()?.parse().ok()?;
        let height: f64 = words.nth(1)?.parse().ok()?;
        (width > 0.0 && height > 0.0).then_some(height / width)
    });
    (pages > 0).then(|| (pages, ratio.unwrap_or(1.414).clamp(0.2, 5.0)))
}

fn pdf_info(path: &Path) -> Option<(u32, f64)> {
    let out = Command::new("pdfinfo").arg(path).env("LC_ALL", "C").output().ok()?;
    out.status.success().then(|| read_info(&String::from_utf8_lossy(&out.stdout))).flatten()
}

/// Draw page `page` (from 1) of a PDF into `folder` and give the picture's path
pub fn draw_page(path: &Path, page: u32, folder: &Path, name: &str) -> Option<PathBuf> {
    let stem = folder.join(name);
    let number = page.to_string();
    let done = Command::new("pdftoppm")
        .args(["-f", &number, "-l", &number, "-singlefile", "-png", "-scale-to", "1400"])
        .arg(path)
        .arg(&stem)
        .status()
        .ok()?
        .success();
    let picture = stem.with_extension("png");
    (done && picture.is_file()).then_some(picture)
}

fn hex(byte: u8) -> Option<u8> {
    (byte as char).to_digit(16).map(|d| d as u8)
}

/// What a file manager hands over: a path or a `file://` address
pub fn from_argument(argument: &OsStr, here: &Path) -> PathBuf {
    let bytes = argument.as_bytes();
    let Some(address) = bytes.strip_prefix(b"file://") else { return here.join(argument) };
    let mut plain = Vec::with_capacity(address.len());
    let mut i = 0;
    while i < address.len() {
        match (address[i], address.get(i + 1).copied().and_then(hex), address.get(i + 2).copied().and_then(hex)) {
            (b'%', Some(high), Some(low)) => {
                plain.push(high * 16 + low);
                i += 3;
            }
            (other, ..) => {
                plain.push(other);
                i += 1;
            }
        }
    }
    PathBuf::from(std::ffi::OsString::from_vec(plain))
}

/// A path as a web address, for the screen to load
pub fn address(path: &Path) -> String {
    let mut out = String::from("file://");
    for &byte in path.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Dir {
            let dir = std::env::temp_dir().join(format!("umfa-quicklook-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Dir(dir)
        }
        fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
            let path = self.0.join(name);
            fs::write(&path, bytes).unwrap();
            path
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn files_are_known_by_their_bytes_then_their_name() {
        let dir = Dir::new("kinds");
        let kind = |name: &str, bytes: &[u8]| look(&dir.file(name, bytes)).kind;
        assert_eq!(kind("photo", b"\x89PNG\r\n\x1a\n\0\0"), Kind::Image);
        assert_eq!(kind("moving.png", b"GIF89a\0"), Kind::Animation);
        assert_eq!(kind("song.MP3", b"ID3\0"), Kind::Audio);
        assert_eq!(kind("film.mkv", b"\x1a\x45\xdf\xa3"), Kind::Video);
        assert_eq!(kind("notes", "héllo\n".as_bytes()), Kind::Text);
        assert_eq!(kind("program.bin", b"\x7fELF\0\0\0"), Kind::Other);
        assert_eq!(look(&dir.file("a.docx", b"PK\x03\x04\0")).kind_name, "Word document");
        assert_eq!(look(&dir.file("b.jpg", b"\xff\xd8\xff\0")).kind_name, "JPG image");
        assert_eq!(look(&dir.0.join("not-there")).problem, "This file can't be opened");
    }

    #[test]
    fn long_text_is_cut_and_a_broken_last_letter_dropped() {
        let dir = Dir::new("long");
        let mut bytes = vec![b'a'; TEXT_LIMIT - 1];
        bytes.extend_from_slice("é and more".as_bytes());
        let seen = look(&dir.file("long.txt", &bytes));
        assert_eq!(seen.kind, Kind::Text);
        assert!(seen.cut);
        assert_eq!(seen.text.len(), TEXT_LIMIT - 1);
    }

    #[test]
    fn folders_come_first_and_numbers_count() {
        let dir = Dir::new("order");
        dir.file("page10.txt", b"");
        dir.file("Page2.txt", b"");
        dir.file(".secret", b"");
        fs::create_dir(dir.0.join("zoo")).unwrap();
        let seen = look(&dir.0);
        assert_eq!(seen.count, 3);
        assert_eq!(seen.entries.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["zoo", "Page2.txt", "page10.txt"]);
        // A hidden file asked for by name is still among its neighbours
        assert_eq!(neighbours(&dir.0.join(".secret"))[0], dir.0.join(".secret"));
    }

    #[test]
    fn addresses_go_both_ways() {
        let path = Path::new("/home/a b/100% #1?.txt");
        let written = address(path);
        assert_eq!(written, "file:///home/a%20b/100%25%20%231%3F.txt");
        assert_eq!(from_argument(OsStr::new(&written), Path::new("/")), path);
        assert_eq!(from_argument(OsStr::new("b.txt"), Path::new("/a")), Path::new("/a/b.txt"));
    }

    #[test]
    fn the_pdf_report_is_read() {
        assert_eq!(read_info("Title: x\nPages:           3\nPage size:      600 x 900 pts\n"), Some((3, 1.5)));
        assert_eq!(read_info("Syntax Error\n"), None);
    }
}
