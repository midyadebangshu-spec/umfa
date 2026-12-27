//! On made-up folders laid out as Windows lays them.

use crate::copy::{fitted, LONGEST, PART, SPARE};
use crate::*;
use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn folder(name: &str) -> PathBuf {
    let at = std::env::temp_dir().join(format!("umfa-bring-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&at);
    fs::create_dir_all(&at).unwrap();
    at
}

fn then() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_600_000_000)
}

fn write(at: &Path, text: &str) {
    fs::create_dir_all(at.parent().unwrap()).unwrap();
    fs::write(at, text).unwrap();
    fs::File::options().write(true).open(at).unwrap().set_modified(then()).unwrap();
}

/// A drive with one person on it, and an empty Home
fn made(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let at = folder(name);
    let (drive, home) = (at.join("drive"), at.join("home"));
    fs::create_dir_all(&home).unwrap();
    let asha = drive.join("Users/asha");
    write(&asha.join("Documents/letter.txt"), "Dear");
    write(&asha.join("Documents/Work/plan.txt"), "Plan");
    write(&asha.join("Pictures/cat.jpg"), "cat");
    write(&asha.join("Music/song.mp3"), "la");
    (at, drive, home)
}

fn everything(under: &Path) -> Vec<String> {
    fn walk(folder: &Path, under: &Path, found: &mut Vec<String>) {
        for entry in fs::read_dir(folder).unwrap().map(Result::unwrap) {
            found.push(entry.path().strip_prefix(under).unwrap().to_string_lossy().into_owned());
            if entry.file_type().unwrap().is_dir() {
                walk(&entry.path(), under, found);
            }
        }
    }
    let mut found = Vec::new();
    walk(under, under, &mut found);
    found.sort();
    found
}

fn bring(drive: &Path, home: &Path) -> Report {
    let scan = scan(&people(drive)[0]);
    copy(&scan, &Kind::ALL, &Places::of(home), u64::MAX, &AtomicBool::new(false), &mut |_| {})
}

#[test]
fn finds_the_people_and_what_is_theirs() {
    let (at, drive, _) = made("find");
    let users = drive.join("Users");
    for no_one in ["Public/Documents/a", "Default/Documents/a", "tools/Stuff/a"] {
        write(&users.join(no_one), "");
    }
    symlink(users.join("asha"), users.join("All Users")).unwrap();
    let found = people(&drive);
    assert_eq!(found.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["asha"]);

    let asha = users.join("asha");
    for junk in ["Documents/desktop.ini", "Documents/~$letter.docx", "Pictures/Thumbs.db", "Desktop/Firefox.lnk", "AppData/Local/x"] {
        write(&asha.join(junk), "junk");
    }
    // OneDrive holds Desktop and Documents instead, and some files loose
    write(&asha.join("OneDrive/Documents/cloud.txt"), "up");
    write(&asha.join("OneDrive/Desktop/note.txt"), "n");
    write(&asha.join("OneDrive/loose.docx"), "x");
    write(&asha.join("Projects/site/index.html"), "x");
    write(&asha.join("NTUSER.DAT"), "x");
    fs::create_dir(asha.join("Links")).unwrap();
    symlink("/etc", asha.join("Documents/My Music")).unwrap();
    symlink("/etc/passwd", asha.join("Documents/online.pdf")).unwrap();

    let scan = scan(&found[0]);
    assert_eq!(scan.total(Kind::Documents), (3, 10));
    assert_eq!(scan.total(Kind::Desktop), (1, 1));
    assert_eq!(scan.total(Kind::Pictures), (1, 3));
    assert_eq!(scan.total(Kind::Downloads), (0, 0));
    assert_eq!(scan.elsewhere, ["Projects", "OneDrive/loose.docx"]);
    // A link is not followed, and Windows' own folder links are not spoken of
    assert_eq!(scan.missed, [Missed { kind: Kind::Documents, path: asha.join("Documents/online.pdf"), why: Why::Link }]);
    // A folder Windows moved to another drive leaves a link behind
    symlink("/mnt/d/Videos", asha.join("Videos")).unwrap();
    let moved = crate::scan(&found[0]).missed;
    assert!(moved.contains(&Missed { kind: Kind::Videos, path: asha.join("Videos"), why: Why::Link }));
    assert!(people(&at.join("nothing")).is_empty());
    fs::remove_dir_all(at).unwrap();
}

#[test]
fn offers_the_folders_of_another_drive() {
    let (at, drive, home) = made("drives");
    let d = at.join("d");
    write(&d.join("Films/film.mp4"), "moving");
    write(&d.join("Photos/2024/a.jpg"), "a");
    write(&d.join("notes.txt"), "n");
    write(&d.join("pagefile.sys"), "windows");
    for theirs_not in ["$RECYCLE.BIN/x", "System Volume Information/x", "Program Files/x", "found.000/x", ".hidden/x"] {
        write(&d.join(theirs_not), "x");
    }
    fs::create_dir(d.join("Empty")).unwrap();
    let mut scan = scan(&people(&drive)[0]);
    scan.add_drive(&d, "Data");
    scan.add_drive(&d, "Data");
    scan.add_drive(&at.join("nothing"), "");
    let named: Vec<_> = scan.offered.iter().map(|o| (o.drive.as_str(), o.folder.as_str())).collect();
    assert_eq!(named, [("Data", "Films"), ("Data", "Photos"), ("Data", ""), ("Data (2)", "Films"), ("Data (2)", "Photos"), ("Data (2)", "")]);
    assert_eq!((scan.total(Kind::Folder(0)), scan.total(Kind::Folder(2))), ((1, 6), (1, 1)));

    // A file of the drive's name is in the way, and Films is not ticked
    write(&home.join("Data"), "mine");
    let report = copy(&scan, &[Kind::Folder(1), Kind::Folder(2)], &Places::of(&home), u64::MAX, &AtomicBool::new(false), &mut |_| {});
    assert_eq!((report.copied, report.ended), (2, Ended::Done));
    assert_eq!(everything(&home), ["Data", "Data (2)", "Data (2)/Photos", "Data (2)/Photos/2024", "Data (2)/Photos/2024/a.jpg", "Data (2)/notes.txt"]);
    // A drive with people on it offers its other folders, not theirs again
    let mut own = Scan::default();
    write(&drive.join("Work/plan.txt"), "p");
    own.add_drive(&drive, "Old");
    assert_eq!(own.offered, [Offered { drive: "Old".into(), folder: "Work".into() }]);
    fs::remove_dir_all(at).unwrap();
}

#[test]
fn copies_with_the_dates_and_leaves_the_drive_alone() {
    let (at, drive, home) = made("copy");
    fs::create_dir_all(drive.join("Users/asha/Documents/Empty")).unwrap();
    let before = everything(&drive);
    let mut last = None;
    let scan = scan(&people(&drive)[0]);
    let report = copy(&scan, &[Kind::Documents, Kind::Pictures], &Places::of(&home), u64::MAX, &AtomicBool::new(false), &mut |p| last = Some(p));
    assert_eq!((report.copied, report.bytes, report.ended), (3, 11, Ended::Done));
    assert_eq!(last.map(|p| (p.done, p.total)), Some((11, 11)));
    // Music was not chosen
    assert_eq!(
        everything(&home),
        ["Documents", "Documents/Empty", "Documents/Work", "Documents/Work/plan.txt", "Documents/letter.txt", "Pictures", "Pictures/cat.jpg"]
    );
    assert_eq!(fs::read_to_string(home.join("Documents/Work/plan.txt")).unwrap(), "Plan");
    assert_eq!(fs::metadata(home.join("Pictures/cat.jpg")).unwrap().modified().unwrap(), then());
    assert_eq!(everything(&drive), before);
    fs::remove_dir_all(at).unwrap();
}

#[test]
fn writes_over_nothing() {
    let (at, drive, home) = made("over");
    // Theirs already: one different, one the same but for its date, a file where
    // a folder should be
    write(&home.join("Documents/letter.txt"), "Mine");
    fs::create_dir_all(home.join("Pictures")).unwrap();
    fs::write(home.join("Pictures/cat.jpg"), "cat").unwrap();
    write(&home.join("Documents/Work"), "a file");

    let report = bring(&drive, &home);
    assert_eq!((report.copied, report.already), (3, 1));
    assert_eq!(report.kept_both, [home.join("Documents/letter (2).txt")]);
    for (file, text) in [("letter.txt", "Mine"), ("letter (2).txt", "Dear"), ("Work", "a file"), ("Work (2)/plan.txt", "Plan")] {
        assert_eq!(fs::read_to_string(home.join("Documents").join(file)).unwrap(), text, "{file}");
    }
    // Again: nothing new
    let before = everything(&home);
    let again = bring(&drive, &home);
    assert_eq!((again.copied, again.already, again.ended), (0, 4, Ended::Done));
    assert_eq!(everything(&home), before);
    fs::remove_dir_all(at).unwrap();
}

#[test]
fn shortens_names_the_disk_cannot_take() {
    // Windows allows 255 letters; in Bengali that is 765 bytes. Linux cannot make
    // such a file here, so the shortening is tried by itself
    let long = format!("{}.docx", "ক".repeat(200));
    let short = fitted(OsStr::new(&long), 1);
    let short = short.to_str().unwrap();
    assert!(short.len() <= LONGEST && short.ends_with("ক.docx"), "{}", short.len());
    let second = fitted(OsStr::new(&long), 2);
    let second = second.to_str().unwrap();
    assert!(second.len() <= LONGEST && second.ends_with("ক (2).docx"));
    assert_eq!(fitted(OsStr::new("a.txt"), 1), Path::new("a.txt"));
    assert_eq!(fitted(OsStr::new("a.txt"), 3), Path::new("a (3).txt"));
    assert_eq!(fitted(OsStr::new(".hidden"), 2), Path::new(".hidden (2)"));
    let at = folder("long");
    fs::write(at.join(short), "x").unwrap();
    fs::write(at.join(second), "x").unwrap();
    fs::remove_dir_all(at).unwrap();
}

#[test]
fn stops_leaving_no_half_file_and_carries_on() {
    let (at, drive, home) = made("stop");
    write(&drive.join("Users/asha/Videos/film.mp4"), &"f".repeat(3 << 20));
    let stop = AtomicBool::new(false);
    let scan = scan(&people(&drive)[0]);
    // Stop part of the way through the film
    let report = copy(&scan, &[Kind::Videos], &Places::of(&home), u64::MAX, &stop, &mut |p| {
        if p.done > 0 {
            stop.store(true, Ordering::Relaxed);
        }
    });
    assert_eq!((report.copied, report.ended), (0, Ended::Stopped));
    assert_eq!(everything(&home), ["Videos"]);
    // What a power cut would leave is cleared away
    fs::write(home.join("Videos").join(PART), "half").unwrap();
    let report = bring(&drive, &home);
    assert_eq!((report.copied, report.ended), (5, Ended::Done));
    assert!(!everything(&home).iter().any(|f| f.ends_with(PART)));
    fs::remove_dir_all(at).unwrap();
}

#[test]
fn says_there_is_no_room_before_writing_anything() {
    let (at, drive, home) = made("room");
    let scan = scan(&people(&drive)[0]);
    let go = |free| copy(&scan, &Kind::ALL, &Places::of(&home), free, &AtomicBool::new(false), &mut |_| {});
    assert_eq!(go(SPARE + 12).ended, Ended::NoRoom { need: 13, free: SPARE + 12 });
    assert!(everything(&home).is_empty());
    assert_eq!(go(SPARE + 13).ended, Ended::Done);
    // All there now, so no room is needed
    assert_eq!(go(0).ended, Ended::Done);
    assert!(free_space(&home).is_some_and(|free| free > 0));
    fs::remove_dir_all(at).unwrap();
}

#[test]
fn lists_what_cannot_be_read_and_carries_on() {
    let (at, drive, home) = made("unread");
    let shut = drive.join("Users/asha/Documents/letter.txt");
    fs::set_permissions(&shut, fs::Permissions::from_mode(0)).unwrap();
    // The administrator can read anything, so there is nothing to try
    if fs::File::open(&shut).is_err() {
        let report = bring(&drive, &home);
        assert_eq!((report.copied, report.ended), (3, Ended::Done));
        assert!(matches!(&report.missed[..], [Missed { path, why: Why::Unreadable(_), .. }] if *path == shut));
        assert!(!home.join("Documents/letter.txt").exists() && !home.join("Documents").join(PART).exists());
    }
    fs::remove_dir_all(at).unwrap();
}

#[test]
fn goes_into_the_folders_this_home_uses() {
    let at = folder("places");
    fs::create_dir(at.join(".config")).unwrap();
    let set = "# set by the desktop\nXDG_DOCUMENTS_DIR=\"$HOME/কাগজ\"\nXDG_MUSIC_DIR=\"$HOME/\"\nXDG_VIDEOS_DIR=\"/data/films\"\n";
    fs::write(at.join(".config/user-dirs.dirs"), set).unwrap();
    let places = Places::of(&at);
    assert_eq!(places.get(Kind::Documents), at.join("কাগজ"));
    assert_eq!(places.get(Kind::Music), at.join("Music"));
    assert_eq!(places.get(Kind::Videos), Path::new("/data/films"));
    assert_eq!(places.get(Kind::Downloads), at.join("Downloads"));
    fs::remove_dir_all(at).unwrap();
}
