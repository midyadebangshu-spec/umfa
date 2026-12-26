use super::*;
use std::os::unix::fs::PermissionsExt;
use std::sync::atomic::Ordering;

#[test]
fn reads_progress_and_the_list_of_dates() {
    let status = r#"{"message_type":"status","percent_done":0.25,"current_files":["/home/a/x"]}"#;
    assert_eq!(progress_in(status), Some(Progress { done: 0.25, current: "/home/a/x".into() }));
    assert_eq!(progress_in(r#"{"message_type":"summary"}"#), None);
    assert_eq!(progress_in("not json"), None);
    let list = r#"[{"id":"a1","time":"2026-12-25T09:00:00+05:30","paths":["/home/a"],"hostname":"pc"},
                   {"id":"b2","time":"2026-12-26T09:00:00+05:30","paths":["/home/a"],"hostname":"pc"}]"#;
    assert_eq!(backups_in(list).unwrap().iter().map(|b| b.id.as_str()).collect::<Vec<_>>(), ["b2", "a1"]);
    assert_eq!(backups_in("[]"), Ok(Vec::new()));
    assert!(backups_in("").is_err());
}

#[test]
fn lists_only_what_is_directly_in_a_folder() {
    let lines = [
        r#"{"message_type":"snapshot","paths":["/home/a"]}"#,
        r#"{"message_type":"node","type":"dir","path":"/home/a"}"#,
        r#"{"message_type":"node","type":"file","path":"/home/a/b.txt","size":3}"#,
        r#"{"message_type":"node","type":"dir","path":"/home/a/Zoo"}"#,
        r#"{"message_type":"node","type":"file","path":"/home/a/Zoo/deep.txt","size":1}"#,
    ];
    let found = entries_in(lines.into_iter(), "/home/a");
    assert_eq!(found, [Entry { name: "Zoo".into(), folder: true, size: 0 }, Entry { name: "b.txt".into(), folder: false, size: 3 }]);
}

#[test]
fn refuses_a_way_out_of_home_and_takes_names_as_they_are() {
    for bad in ["/etc/passwd", "../other", "a/../../b"] {
        assert!(inside_home(bad).is_err(), "{bad}");
    }
    assert!(inside_home("").is_ok() && inside_home("Documents/a b.txt").is_ok());
    assert_eq!(literally("a[1]*?.txt"), r"a\[1\]\*\?.txt");
}

#[test]
fn a_drive_that_is_not_there_is_said_so() {
    let store = Store::new(Path::new("/nowhere/at/all"), None);
    assert_eq!(store.set_up(), Err(Problem::NotThere));
    assert_eq!(store.backups(), Err(Problem::NotThere));
    assert_eq!(store.tidy(&AtomicBool::new(false)), Err(Problem::NotThere));
}

struct Scratch(PathBuf);
impl Scratch {
    fn new(name: &str) -> Scratch {
        let at = std::env::temp_dir().join(format!("umfa-backup-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&at);
        for folder in ["home", "drive", "into"] {
            fs::create_dir_all(at.join(folder)).unwrap();
        }
        Scratch(at)
    }
    fn put(&self, path: &str, text: &str) {
        let path = self.0.join("home").join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    fn store(&self, password: Option<&str>) -> Store {
        let program = std::env::var("UMFA_RESTIC").unwrap_or_else(|_| "restic".into());
        Store { program, cache: Some(self.0.join("cache")), ..Store::new(&self.0.join("drive"), password) }
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn read(path: PathBuf) -> String {
    fs::read_to_string(path).unwrap_or_else(|_| "(missing)".into())
}

/// The whole round, against restic itself
fn round(password: Option<&str>, name: &str) {
    let at = Scratch::new(name);
    let store = at.store(password);
    let (home, into, stop) = (at.0.join("home"), at.0.join("into"), AtomicBool::new(false));
    let odd = ["Documents/a[1].txt", "Documents/b*.txt", "Documents/-dash.txt", "Documents/নথি.txt", "Pictures: old/x.jpg"];
    for path in odd {
        at.put(path, path);
    }
    at.put("Documents/letter.txt", "first words");
    at.put("Documents/a1.txt", "not the one with brackets");
    at.put(".var/app/org.mozilla.thunderbird/mail", "kept");
    for left in [".cache/big", ".var/app/org.mozilla.thunderbird/cache/c", ".local/share/Trash/files/t", ".local/share/flatpak/app", ".config/umfa-backup/password"] {
        at.put(left, "left out");
    }

    assert_eq!(store.backups(), Err(Problem::NotThere));
    store.set_up().unwrap();
    store.set_up().unwrap();
    let made = store.back_up(&home, &stop, &mut |_| {}).unwrap();
    assert_eq!((made.files, made.some_unread), (8, false));
    assert!(made.added > 0);

    at.put("Documents/letter.txt", "second words, and more of them");
    store.back_up(&home, &stop, &mut |_| {}).unwrap();
    let dates = store.backups().unwrap();
    assert_eq!(dates.len(), 2);
    let (new, old) = (&dates[0], &dates[1]);
    assert_eq!(old.home, fs::canonicalize(&home).unwrap().to_string_lossy());

    let top: Vec<String> = store.files(new, "").unwrap().into_iter().map(|e| e.name).collect();
    assert_eq!(top, [".config", ".local", ".var", "Documents", "Pictures: old"]);
    assert_eq!(store.files(new, "Documents").unwrap().len(), 6);

    // One file, as it was at the older date
    let back = store.bring_back(old, "Documents/letter.txt", &into, &stop, &mut |_| {}).unwrap();
    assert_eq!(read(back.join("letter.txt")), "first words");
    assert_eq!(fs::read_dir(&back).unwrap().count(), 1);
    // Names that look like patterns bring only themselves
    for path in odd {
        let file = Path::new(path).file_name().unwrap();
        let back = store.bring_back(new, path, &into, &stop, &mut |_| {}).unwrap();
        assert_eq!(read(back.join(file)), path);
        assert_eq!(fs::read_dir(&back).unwrap().count(), 1, "{path}");
    }
    // A folder
    let back = store.bring_back(new, "Documents", &into, &stop, &mut |_| {}).unwrap();
    assert_eq!(read(back.join("Documents/letter.txt")), "second words, and more of them");
    // Everything, into a folder of its own each time, and nothing that was left out
    let all = store.bring_back(new, "", &into, &stop, &mut |_| {}).unwrap();
    assert!(all.file_name().unwrap().to_string_lossy().ends_with(')'));
    assert_eq!(read(all.join(".var/app/org.mozilla.thunderbird/mail")), "kept");
    for left in [".cache", ".var/app/org.mozilla.thunderbird/cache", ".local/share/Trash", ".local/share/flatpak", ".config/umfa-backup/password"] {
        assert!(all.join(left).symlink_metadata().is_err(), "{left}");
    }
    assert!(store.bring_back(new, "Documents/never.txt", &into, &stop, &mut |_| {}).is_err());

    // Three of one day: tidying keeps the newest, and the very first while there is room
    store.back_up(&home, &stop, &mut |_| {}).unwrap();
    let latest = store.backups().unwrap()[0].id.clone();
    store.tidy(&stop).unwrap();
    assert_eq!(store.backups().unwrap().iter().map(|b| b.id.clone()).collect::<Vec<_>>(), [latest, old.id.clone()]);

    // A file that cannot be read is said, and the rest is kept
    let locked = home.join("Documents/a1.txt");
    at.put("Documents/a1.txt", "changed, then locked away");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
    assert!(store.back_up(&home, &stop, &mut |_| {}).unwrap().some_unread);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o644)).unwrap();

    stop.store(true, Ordering::SeqCst);
    assert_eq!(store.back_up(&home, &stop, &mut |_| {}), Err(Problem::Stopped));
}

/// `UMFA_RESTIC=/path/to/restic cargo test -- --ignored`
#[test]
#[ignore]
fn restic_round_with_a_password() {
    round(Some("correct horse battery"), "with");
    let at = Scratch::new("wrong");
    at.store(Some("the right one")).set_up().unwrap();
    assert_eq!(at.store(Some("another")).set_up(), Err(Problem::WrongPassword));
    assert_eq!(at.store(None).set_up(), Err(Problem::WrongPassword));
    assert_eq!(at.store(Some("another")).backups(), Err(Problem::WrongPassword));
    assert!(at.store(Some("")).set_up().is_err());
    // A drive inside Home would be copied into itself
    assert!(at.store(Some("the right one")).back_up(&at.0, &AtomicBool::new(false), &mut |_| {}).is_err());
}

#[test]
#[ignore]
fn restic_round_without_a_password() {
    round(None, "without");
}

#[test]
#[ignore]
fn a_backup_stopped_halfway_leaves_the_drive_usable() {
    let at = Scratch::new("halfway");
    // Enough, and unlike itself enough, that restic is still at it when the first word comes
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let noise: Vec<u8> = (0..384 << 17)
        .flat_map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed.to_le_bytes()
        })
        .collect();
    fs::write(at.0.join("home/large"), noise).unwrap();
    let (store, home, stop) = (at.store(Some("a password")), at.0.join("home"), AtomicBool::new(false));
    store.set_up().unwrap();
    assert_eq!(store.back_up(&home, &stop, &mut |_| stop.store(true, Ordering::SeqCst)), Err(Problem::Stopped));
    assert_eq!(store.backups(), Ok(Vec::new()));
    assert_eq!(fs::read_dir(at.0.join("drive").join(FOLDER).join("locks")).unwrap().count(), 0);
    stop.store(false, Ordering::SeqCst);
    store.back_up(&home, &stop, &mut |_| {}).unwrap();
    assert_eq!(store.backups().unwrap().len(), 1);
}
