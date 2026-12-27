use super::*;
use std::os::unix::fs::symlink;

fn folder(name: &str) -> PathBuf {
    let at = std::env::temp_dir().join(format!("umfa-bring-{}-web-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&at);
    fs::create_dir_all(&at).unwrap();
    at
}

/// A person with Chrome and Firefox, an empty Home, and room to work
fn made(name: &str) -> (PathBuf, Vec<Browser>, PathBuf, PathBuf) {
    let at = folder(name);
    made_up(&at.join("person"));
    let found = find(&at.join("person"));
    fs::create_dir_all(at.join("home")).unwrap();
    (at.join("home"), found, at.join("scratch"), at)
}

/// Umfa's Firefox after it has been opened once
fn firefox_here(home: &Path, bookmark: Option<&str>) -> PathBuf {
    let root = home.join(".mozilla/firefox");
    let profile = root.join("xyz.default-release");
    fs::create_dir_all(&profile).unwrap();
    let profiles = "[Profile1]\nName=old\nIsRelative=1\nPath=old.default\nDefault=1\n\n[Profile0]\nName=default-release\nIsRelative=1\nPath=xyz.default-release\n";
    fs::write(root.join("profiles.ini"), profiles).unwrap();
    fs::write(root.join("installs.ini"), "[ABC]\nDefault=xyz.default-release\n").unwrap();
    fs::write(profile.join("key4.db"), "its own key").unwrap();
    for sql in [
        "create table moz_places (id integer primary key, url text)",
        "create table moz_historyvisits (id integer primary key, place_id integer)",
        "create table moz_bookmarks (id integer primary key, parent integer, type integer, position integer, title text, guid text, fk integer)",
        "insert into moz_places values (1, 'https://support.mozilla.org/products/firefox')",
        "insert into moz_bookmarks values (1,0,1,0,'Get help','aaaaaaaaaaaa',1)",
    ] {
        db::make(&profile.join("places.sqlite"), sql).unwrap();
    }
    if let Some(url) = bookmark {
        db::make(&profile.join("places.sqlite"), &format!("insert into moz_places values (2, '{url}')")).unwrap();
        db::make(&profile.join("places.sqlite"), "insert into moz_bookmarks values (2,0,1,1,'Mine','bbbbbbbbbbbb',2)").unwrap();
    }
    profile
}

fn go(found: &[Browser], home: &Path, scratch: &Path) -> Vec<String> {
    let all: Vec<&Browser> = found.iter().collect();
    bring(&all, home, &home.join("Documents"), scratch)
}

fn read(file: PathBuf) -> String {
    fs::read_to_string(file).unwrap()
}

#[test]
fn finds_the_browsers_and_the_profile_windows_used() {
    let (_, found, _, at) = made("find");
    assert_eq!(found.iter().map(|b| (b.name, b.holds())).collect::<Vec<_>>(), [("Firefox", "bookmarks, history and saved passwords"), ("Chrome", "bookmarks")]);
    // A larger profile that Windows did not use is passed over
    let other = at.join("person/AppData/Roaming/Mozilla/Firefox/Profiles/zzz.old");
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join("places.sqlite"), vec![0; 100_000]).unwrap();
    assert!(matches!(&find(&at.join("person"))[0].source, Source::Firefox(p) if p.ends_with("abc.default-release")));
    fs::remove_dir_all(at).unwrap();
}

#[test]
fn makes_a_bookmarks_file_where_firefox_has_not_been_run() {
    let (home, found, scratch, at) = made("file");
    let lines = go(&found, &home, &scratch);
    assert!(lines[0].starts_with("Firefox passwords: open Firefox here once"), "{lines:?}");
    assert_eq!(lines[1], "Bookmarks are in Documents/Bookmarks from Windows.html.");
    let page = read(home.join("Documents/Bookmarks from Windows.html"));
    for part in ["<H3>Firefox</H3>", "<H3>Bookmarks toolbar</H3>", ">News &lt;today&gt;</A>", "<H3>Chrome</H3>", ">Bank &amp; post</A>", "?a=1&amp;b=2", "<H3>পড়াশোনা</H3>", ">কলেজ</A>"] {
        assert!(page.contains(part), "{part} in {page}");
    }
    // Firefox's own searches, and folders with nothing in them
    assert!(!page.contains("place:") && !page.contains("Bookmarks menu") && !page.contains("<H3>Other</H3>"));
    // The same again makes no second file; a changed one is not written over
    go(&found, &home, &scratch);
    assert!(!home.join("Documents/Bookmarks from Windows (2).html").exists());
    fs::write(home.join("Documents/Bookmarks from Windows.html"), "mine").unwrap();
    go(&found, &home, &scratch);
    assert_eq!(read(home.join("Documents/Bookmarks from Windows.html")), "mine");
    assert!(home.join("Documents/Bookmarks from Windows (2).html").is_file());
    assert!(!scratch.exists());
    fs::remove_dir_all(at).unwrap();
}

#[test]
fn fills_a_firefox_that_holds_nothing_and_keeps_what_was_there() {
    let (home, found, scratch, at) = made("fill");
    let profile = firefox_here(&home, None);
    let Source::Firefox(from) = &found[0].source else { panic!() };
    let lines = bring(&[&found[0]], &home, &home.join("Documents"), &scratch);
    assert_eq!(lines, ["Firefox: bookmarks, history and saved passwords are in Firefox."]);
    for name in ["places.sqlite", "key4.db", "logins.json"] {
        assert_eq!(fs::read(profile.join(name)).unwrap(), fs::read(from.join(name)).unwrap(), "{name}");
        assert_eq!(fs::metadata(profile.join(name)).unwrap().permissions().mode() & 0o777, 0o600);
    }
    assert_eq!(read(profile.join("before-bring/key4.db")), "its own key");
    assert!(profile.join("before-bring/places.sqlite").is_file() && !home.join("Documents").exists());
    assert_eq!(bring(&[&found[0]], &home, &home.join("Documents"), &scratch), ["Firefox: its files were brought before."]);
    fs::remove_dir_all(at).unwrap();
}

#[test]
fn waits_for_firefox_here_to_be_closed() {
    let (home, found, scratch, at) = made("open");
    let profile = firefox_here(&home, None);
    // As while Firefox runs
    let lock = fs::File::create(profile.join(".parentlock")).unwrap();
    lock.lock().unwrap();
    assert_eq!(bring(&[&found[0]], &home, &home.join("Documents"), &scratch), ["Firefox: close Firefox here, then copy again."]);
    assert!(!profile.join("before-bring").exists() && !home.join("Documents").exists());
    drop(lock);
    // As after it closes: the file and the link stay
    symlink("127.0.1.1:+4242", profile.join("lock")).unwrap();
    assert!(bring(&[&found[0]], &home, &home.join("Documents"), &scratch)[0].ends_with("are in Firefox."));
    fs::remove_dir_all(at).unwrap();
}

#[test]
fn leaves_alone_a_firefox_in_use() {
    let (home, found, scratch, at) = made("used");
    let profile = firefox_here(&home, Some("https://example.com/mine"));
    let before = fs::read(profile.join("places.sqlite")).unwrap();
    let lines = bring(&[&found[0]], &home, &home.join("Documents"), &scratch);
    assert!(lines[0].starts_with("Firefox passwords were not brought"), "{lines:?}");
    assert!(home.join("Documents/Bookmarks from Windows.html").is_file());
    assert_eq!(fs::read(profile.join("places.sqlite")).unwrap(), before);
    assert_eq!(read(profile.join("key4.db")), "its own key");
    assert!(!profile.join("before-bring").exists() && !profile.join("logins.json").exists());
    fs::remove_dir_all(at).unwrap();
}
