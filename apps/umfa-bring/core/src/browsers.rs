//! Bookmarks and Firefox's saved passwords from the old drive.
//!
//! Firefox itself is not changed. Its files are put into a profile only while
//! that holds nothing of the person's; otherwise bookmarks become a file to
//! import.

use crate::{child, db, folders_in};
use serde_json::Value;
use std::fs;
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub enum Source {
    /// A Firefox profile folder
    Firefox(PathBuf),
    /// The `Bookmarks` files of a browser built on Chromium
    Chromium(Vec<PathBuf>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Browser {
    pub name: &'static str,
    pub source: Source,
}

impl Browser {
    /// What to say beside it before copying. Passwords go only into a profile,
    /// which Firefox here makes when it is first opened
    pub fn about(&self, home: &Path) -> &'static str {
        match &self.source {
            Source::Firefox(profile) if has_passwords(profile) && profile_here(home).is_none() => "for passwords, first open Firefox here once and close it",
            _ => self.holds(),
        }
    }

    /// What it has to bring
    pub fn holds(&self) -> &'static str {
        match &self.source {
            Source::Firefox(profile) if has_passwords(profile) => "bookmarks, history and saved passwords",
            Source::Firefox(_) => "bookmarks and history",
            Source::Chromium(_) => "bookmarks",
        }
    }
}

/// A bookmark or a folder of them
#[derive(Debug, Clone, PartialEq)]
pub enum Mark {
    Link { name: String, url: String },
    Folder { name: String, marks: Vec<Mark> },
}

/// The file made where Firefox cannot be given the files themselves
pub const FILE: &str = "Bookmarks from Windows";
/// Kept in a profile that was filled: what was there before, and a sign not to
/// do it twice
const BEFORE: &str = "before-bring";

fn down(from: &Path, names: &[&str]) -> Option<PathBuf> {
    names.iter().try_fold(from.to_path_buf(), |at, name| child(&at, name))
}

fn size(file: &Path) -> u64 {
    fs::metadata(file).map(|m| m.len()).unwrap_or(0)
}

/// Both files are needed to read a password. Firefox 151 also writes a
/// `logins.db`, a copy it does not read; a later one may
fn has_passwords(profile: &Path) -> bool {
    let logins = fs::read_to_string(profile.join("logins.json")).ok();
    let saved = logins.and_then(|text| serde_json::from_str::<Value>(&text).ok()).is_some_and(|read| read["logins"].as_array().is_some_and(|l| !l.is_empty()));
    saved && profile.join("key4.db").is_file()
}

/// The lines of an ini file, each with the section it is in
fn ini(file: &Path) -> Vec<(String, String, String)> {
    let mut section = String::new();
    let mut lines = Vec::new();
    for line in fs::read_to_string(file).unwrap_or_default().lines() {
        let line = line.trim();
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.into();
        } else if let Some((key, value)) = line.split_once('=') {
            lines.push((section.clone(), key.into(), value.into()));
        }
    }
    lines
}

/// The profile Windows' Firefox used: the one its installs name, or else the one
/// with the most in it
fn windows_profile(firefox: &Path) -> Option<PathBuf> {
    let named: Vec<String> = ini(&firefox.join("installs.ini")).into_iter().filter(|(_, key, _)| key == "Default").map(|(_, _, value)| value).collect();
    let profiles = folders_in(&child(firefox, "Profiles")?);
    profiles
        .into_iter()
        .map(|(name, folder)| (named.iter().any(|n| n.ends_with(&name)), size(&folder.join("places.sqlite")), folder))
        .filter(|(_, places, _)| *places > 0)
        .max_by_key(|(named, places, _)| (*named, *places))
        .map(|(_, _, folder)| folder)
}

/// The `Bookmarks` file of each of a Chromium browser's profiles
fn chromium(user_data: &Path) -> Vec<PathBuf> {
    folders_in(user_data).into_iter().map(|(_, profile)| profile.join("Bookmarks")).filter(|file| file.is_file()).collect()
}

/// The browsers a person's folder holds bookmarks of
pub fn find(person: &Path) -> Vec<Browser> {
    let mut found = Vec::new();
    if let Some(profile) = down(person, &["AppData", "Roaming", "Mozilla", "Firefox"]).and_then(|at| windows_profile(&at)) {
        found.push(Browser { name: "Firefox", source: Source::Firefox(profile) });
    }
    let others: [(&str, &[&str]); 3] =
        [("Chrome", &["Google", "Chrome"]), ("Edge", &["Microsoft", "Edge"]), ("Brave", &["BraveSoftware", "Brave-Browser"])];
    for (name, at) in others {
        let data = down(person, &["AppData", "Local"]).and_then(|local| down(&local, at)).and_then(|app| child(&app, "User Data"));
        let files = data.map(|data| chromium(&data)).unwrap_or_default();
        if files.iter().any(|file| !marks_in_chromium(file).is_empty()) {
            found.push(Browser { name, source: Source::Chromium(files) });
        }
    }
    found
}

fn chromium_mark(node: &Value) -> Option<Mark> {
    let name = node["name"].as_str().unwrap_or("").to_string();
    match node["type"].as_str()? {
        "url" => Some(Mark::Link { name, url: node["url"].as_str()?.into() }),
        "folder" => Some(Mark::Folder { name, marks: node["children"].as_array().into_iter().flatten().filter_map(chromium_mark).collect() }),
        _ => None,
    }
}

/// Folders with nothing in them say nothing
fn not_empty(mark: &Mark) -> bool {
    !matches!(mark, Mark::Folder { marks, .. } if marks.is_empty())
}

pub fn marks_in_chromium(file: &Path) -> Vec<Mark> {
    let read: Value = fs::read_to_string(file).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or(Value::Null);
    ["bookmark_bar", "other", "synced"].iter().filter_map(|root| chromium_mark(&read["roots"][root])).filter(not_empty).collect()
}

/// Reads a copy of a profile's bookmarks, as reading may change the database
struct Places {
    at: PathBuf,
}

impl Places {
    fn of(profile: &Path, scratch: &Path) -> Option<Places> {
        let _ = fs::remove_dir_all(scratch);
        fs::DirBuilder::new().recursive(true).mode(0o700).create(scratch).ok()?;
        for name in ["places.sqlite", "places.sqlite-wal"] {
            if profile.join(name).is_file() {
                fs::copy(profile.join(name), scratch.join(name)).ok()?;
                // What is on an old drive may be marked as not to be written
                fs::set_permissions(scratch.join(name), fs::Permissions::from_mode(0o600)).ok()?;
            }
        }
        Some(Places { at: scratch.join("places.sqlite") })
    }

    fn rows(&self, sql: &str) -> Option<Vec<Vec<Option<String>>>> {
        db::rows(&self.at, sql)
    }

    fn count(&self, sql: &str) -> Option<u64> {
        self.rows(sql)?.first()?.first()?.as_deref()?.parse().ok()
    }
}

impl Drop for Places {
    fn drop(&mut self) {
        if let Some(folder) = self.at.parent() {
            let _ = fs::remove_dir_all(folder);
        }
    }
}

fn marks_in_firefox(profile: &Path, scratch: &Path) -> Option<Vec<Mark>> {
    let places = Places::of(profile, scratch)?;
    // id, parent, type (1 a bookmark, 2 a folder), title, its own name, address
    let rows = places.rows(
        "select b.id, b.parent, b.type, b.title, b.guid, p.url from moz_bookmarks b \
         left join moz_places p on p.id = b.fk order by b.parent, b.position",
    )?;
    fn under(rows: &[Vec<Option<String>>], parent: &str, depth: u8) -> Vec<Mark> {
        let mut marks = Vec::new();
        for row in rows.iter().filter(|r| r[1].as_deref() == Some(parent)) {
            let text = |at: usize| row[at].clone().unwrap_or_default();
            match row[2].as_deref() {
                Some("1") if !text(5).is_empty() && !text(5).starts_with("place:") => marks.push(Mark::Link { name: text(3), url: text(5) }),
                // No real tree is this deep; a damaged one could go round
                Some("2") if depth < 32 => marks.push(Mark::Folder { name: text(3), marks: under(rows, &text(0), depth + 1) }),
                _ => {}
            }
        }
        marks.retain(not_empty);
        marks
    }
    let roots = [("toolbar_____", "Bookmarks toolbar"), ("menu________", "Bookmarks menu"), ("unfiled_____", "Other bookmarks"), ("mobile______", "Mobile")];
    let found = roots.iter().filter_map(|(guid, name)| {
        let root = rows.iter().find(|r| r[4].as_deref() == Some(guid))?;
        Some(Mark::Folder { name: name.to_string(), marks: under(&rows, root[0].as_deref()?, 0) })
    });
    Some(found.filter(not_empty).collect())
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn write_marks(marks: &[Mark], depth: usize, into: &mut String) {
    let space = "    ".repeat(depth);
    for mark in marks {
        match mark {
            Mark::Link { name, url } => into.push_str(&format!("{space}<DT><A HREF=\"{}\">{}</A>\n", escaped(url), escaped(name))),
            Mark::Folder { name, marks } => {
                into.push_str(&format!("{space}<DT><H3>{}</H3>\n{space}<DL><p>\n", escaped(name)));
                write_marks(marks, depth + 1, into);
                into.push_str(&format!("{space}</DL><p>\n"));
            }
        }
    }
}

/// The form every browser imports
pub fn page(marks: &[Mark]) -> String {
    let mut page = String::from(
        "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n\
         <TITLE>Bookmarks</TITLE>\n<H1>Bookmarks</H1>\n<DL><p>\n",
    );
    write_marks(marks, 1, &mut page);
    page.push_str("</DL><p>\n");
    page
}

/// Writes the file under its name, or a numbered one, over nothing
fn save(text: &str, folder: &Path) -> std::io::Result<PathBuf> {
    fs::create_dir_all(folder)?;
    for number in 1.. {
        let name = if number > 1 { format!("{FILE} ({number}).html") } else { format!("{FILE}.html") };
        let path = folder.join(name);
        if fs::symlink_metadata(&path).is_err() {
            fs::File::options().write(true).create_new(true).open(&path)?.write_all(text.as_bytes())?;
            return Ok(path);
        }
        if fs::read_to_string(&path).is_ok_and(|there| there == text) {
            return Ok(path);
        }
    }
    unreachable!("a folder cannot hold that many files")
}

/// The profile Umfa's Firefox opens, if it has been run
pub fn profile_here(home: &Path) -> Option<PathBuf> {
    // Older Firefox, then 147 and after for someone new to it
    for root in [home.join(".mozilla/firefox"), home.join(".config/mozilla/firefox")] {
        let profiles = ini(&root.join("profiles.ini"));
        let installs = ini(&root.join("installs.ini"));
        let paths: Vec<&String> = profiles.iter().filter(|(_, key, _)| key == "Path").map(|(_, _, value)| value).collect();
        let default = profiles.iter().find(|(_, key, value)| key == "Default" && value == "1");
        let marked = default.and_then(|(section, ..)| profiles.iter().find(|(s, key, _)| s == section && key == "Path"));
        let chosen = installs
            .iter()
            .find(|(_, key, _)| key == "Default")
            .map(|(_, _, value)| value)
            .or(marked.map(|(_, _, value)| value))
            .or((paths.len() == 1).then(|| paths[0]));
        // `join` takes a whole path as it is
        if let Some(profile) = chosen.map(|path| root.join(path)).filter(|p| p.is_dir()) {
            return Some(profile);
        }
    }
    None
}

/// Firefox holds a lock on this file while it has a profile open. The `lock`
/// link beside it is left behind on closing, so it says nothing
fn open_now(profile: &Path) -> bool {
    let Ok(file) = fs::metadata(profile.join(".parentlock")) else { return false };
    // By inode alone: Btrfs shows different device numbers in the two places
    let inode = format!(":{}", file.ino());
    let held = |line: &str| line.split_whitespace().any(|part| part.matches(':').count() == 2 && part.ends_with(&inode));
    // A list that cannot be read counts as open
    fs::read_to_string("/proc/locks").map_or(true, |locks| locks.lines().any(held))
}

/// Whether a profile holds nothing anyone would miss: no passwords, no bookmarks
/// but Firefox's own, hardly any history. Not knowing counts as holding something
fn unused(profile: &Path, scratch: &Path) -> bool {
    if has_passwords(profile) {
        return false;
    }
    if !profile.join("places.sqlite").is_file() {
        return true;
    }
    let Some(places) = Places::of(profile, scratch) else { return false };
    let bookmarks = places.count(
        "select count(*) from moz_bookmarks b join moz_places p on p.id = b.fk \
         where p.url not like 'place:%' and p.url not like 'https://%mozilla.org/%' and p.url not like 'about:%'",
    );
    let visits = places.count("select count(*) from moz_historyvisits");
    bookmarks == Some(0) && visits.is_some_and(|visits| visits <= 20)
}

/// Puts a Firefox profile's files into an unused one, keeping what was there
fn fill(from: &Path, into: &Path) -> std::io::Result<()> {
    let before = into.join(BEFORE);
    fs::create_dir_all(&before)?;
    let passwords = has_passwords(from);
    let mut groups = vec![
        ["places.sqlite", "places.sqlite-wal", "places.sqlite-shm"].as_slice(),
        ["favicons.sqlite", "favicons.sqlite-wal", "favicons.sqlite-shm"].as_slice(),
    ];
    if passwords {
        groups.push(["key4.db", "logins.json"].as_slice());
    }
    for group in groups {
        // A group that is not on the old drive is left as it is here
        if !from.join(group[0]).is_file() {
            continue;
        }
        for name in group {
            if into.join(name).is_file() {
                fs::rename(into.join(name), before.join(name))?;
            }
            // The -shm file is remade from the others
            if !name.ends_with("-shm") && from.join(name).is_file() {
                fs::copy(from.join(name), into.join(name))?;
                fs::set_permissions(into.join(name), fs::Permissions::from_mode(0o600))?;
            }
        }
    }
    Ok(())
}

const IMPORT: &str = "In Firefox: Bookmarks, Manage bookmarks, Import and Backup, Import Bookmarks from HTML.";

/// Brings the chosen browsers over, and says what was done, a line each.
/// `documents` takes the bookmarks file; `scratch` is a folder to work in
pub fn bring(chosen: &[&Browser], home: &Path, documents: &Path, scratch: &Path) -> Vec<String> {
    let mut lines = Vec::new();
    let mut for_file = Vec::new();
    for browser in chosen {
        match &browser.source {
            Source::Chromium(files) => {
                let marks: Vec<Mark> = files.iter().flat_map(|file| marks_in_chromium(file)).collect();
                for_file.push(Mark::Folder { name: browser.name.into(), marks });
            }
            Source::Firefox(from) => {
                let here = profile_here(home);
                match &here {
                    Some(here) if here.join(BEFORE).is_dir() => {
                        lines.push("Firefox: its files were brought before.".into());
                        continue;
                    }
                    Some(here) if unused(here, scratch) => {
                        lines.push(match () {
                            _ if open_now(here) => "Firefox: close Firefox here, then copy again.".into(),
                            _ => match fill(from, here) {
                                Ok(()) => format!("Firefox: {} are in Firefox.", browser.holds()),
                                Err(e) => format!("Firefox: its files could not be copied: {e}"),
                            },
                        });
                        continue;
                    }
                    _ => {}
                }
                match marks_in_firefox(from, scratch) {
                    Some(marks) if !marks.is_empty() => for_file.push(Mark::Folder { name: "Firefox".into(), marks }),
                    Some(_) => {}
                    None => lines.push("Firefox: its bookmarks could not be read.".into()),
                }
                if has_passwords(from) {
                    lines.push(match here {
                        None => "Firefox passwords: open Firefox here once, close it, then copy again.".into(),
                        Some(_) => "Firefox passwords were not brought, as Firefox here already has things of its own. Export them on the old computer.".into(),
                    });
                }
            }
        }
    }
    if !for_file.is_empty() {
        match save(&page(&for_file), documents) {
            Ok(file) => {
                lines.push(format!("Bookmarks are in {}.", file.strip_prefix(home).unwrap_or(&file).display()));
                lines.push(IMPORT.into());
            }
            Err(e) => lines.push(format!("The bookmarks file could not be written: {e}")),
        }
    }
    if chosen.iter().any(|b| matches!(b.source, Source::Chromium(_))) {
        lines.push("Saved passwords of Chrome, Edge and Brave cannot be read. Export them in Windows, then import them in Firefox.".into());
    }
    lines
}

/// What a person has in `AppData`, for the sample and the tests
pub(crate) fn made_up(person: &Path) {
    let write = |at: PathBuf, text: &str| {
        fs::create_dir_all(at.parent().unwrap_or(&at)).expect("the sample's folders");
        fs::write(at, text).expect("the sample's files");
    };
    let chrome = r#"{"roots":{"bookmark_bar":{"type":"folder","name":"Bookmarks bar","children":[
        {"type":"url","name":"Bank & post","url":"https://example.org/?a=1&b=2"},
        {"type":"folder","name":"পড়াশোনা","children":[{"type":"url","name":"কলেজ","url":"https://example.edu/"}]}]},
        "other":{"type":"folder","name":"Other","children":[]}}}"#;
    write(person.join("AppData/Local/Google/Chrome/User Data/Default/Bookmarks"), chrome);
    let firefox = person.join("AppData/Roaming/Mozilla/Firefox");
    let profile = firefox.join("Profiles/abc.default-release");
    write(firefox.join("installs.ini"), "[308046B0AF4A39CB]\nDefault=Profiles/abc.default-release\nLocked=1\n");
    write(profile.join("logins.json"), r#"{"logins":[{"hostname":"https://example.org"}]}"#);
    write(profile.join("key4.db"), "the key");
    for sql in [
        "create table moz_places (id integer primary key, url text)",
        "create table moz_historyvisits (id integer primary key, place_id integer)",
        "create table moz_bookmarks (id integer primary key, parent integer, type integer, position integer, title text, guid text, fk integer)",
        "insert into moz_places values (1, 'https://example.net/news'), (2, 'place:sort=8')",
        "insert into moz_bookmarks values (1,0,2,0,'','root________',null), (2,1,2,0,'menu','menu________',null), \
         (3,1,2,1,'toolbar','toolbar_____',null), (4,3,1,0,'News <today>','aaaaaaaaaaaa',1), (5,2,1,0,'Most visited','bbbbbbbbbbbb',2)",
    ] {
        db::make(&profile.join("places.sqlite"), sql).expect("the sample's bookmarks");
    }
}

#[cfg(test)]
mod tests;
