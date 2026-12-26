use super::*;
use std::fs;

/// restic itself, with a folder standing for the drive
struct OneDrive {
    restic: Restic,
    drive: PathBuf,
    plugged: std::rc::Rc<std::cell::Cell<bool>>,
    /// Plugged in, but not yet opened
    closed: bool,
}

impl Copies for OneDrive {
    fn drives(&mut self) -> Vec<Drive> {
        let drive = Drive { uuid: "U1".into(), name: "Stick".into(), device: "/dev/null".into(), size: 64_000_000_000, free: Some(41_000_000_000), mounted: (!self.closed).then(|| self.drive.clone()) };
        self.plugged.get().then_some(drive).into_iter().collect()
    }
    fn mount(&mut self, drive: &Drive) -> Result<PathBuf, Problem> {
        Ok(drive.mounted.clone().unwrap_or_else(|| self.drive.clone()))
    }
    fn holds_backups(&self, at: &Path) -> bool {
        self.restic.holds_backups(at)
    }
    fn set_up(&mut self, at: &Path, password: Option<&str>) -> Result<(), Problem> {
        self.restic.set_up(at, password)
    }
    fn back_up(&mut self, at: &Path, password: Option<&str>, stop: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Result<Made, Problem> {
        self.restic.back_up(at, password, stop, progress)
    }
    fn tidy(&mut self, at: &Path, password: Option<&str>, stop: &AtomicBool) -> Result<(), Problem> {
        self.restic.tidy(at, password, stop)
    }
    fn backups(&mut self, at: &Path, password: Option<&str>) -> Result<Vec<Backup>, Problem> {
        self.restic.backups(at, password)
    }
    fn files(&mut self, at: &Path, password: Option<&str>, backup: &Backup, folder: &str) -> Result<Vec<Entry>, Problem> {
        self.restic.files(at, password, backup, folder)
    }
    fn bring_back(&mut self, at: &Path, password: Option<&str>, backup: &Backup, what: &str, stop: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Result<PathBuf, Problem> {
        self.restic.bring_back(at, password, backup, what, stop, progress)
    }
}

#[test]
fn writes_sizes_as_a_person_reads_them() {
    assert_eq!(size(0), "0 B");
    assert_eq!(size(1_500), "1.5 KB");
    assert_eq!(size(41_000_000_000), "41 GB");
    assert_eq!(size(999_999), "1.0 MB");
}

/// `UMFA_RESTIC=/path/to/restic cargo test -- --ignored`
#[test]
#[ignore]
fn a_person_goes_through_it_and_comes_back_later() {
    let at = std::env::temp_dir().join(format!("umfa-backup-session-{}", std::process::id()));
    let _ = fs::remove_dir_all(&at);
    for folder in ["home/Documents", "drive", "config"] {
        fs::create_dir_all(at.join(folder)).unwrap();
    }
    fs::write(at.join("home/Documents/letter.txt"), "words").unwrap();
    let plugged = std::rc::Rc::new(std::cell::Cell::new(true));
    let session = || {
        let program = std::env::var("UMFA_RESTIC").unwrap_or_else(|_| "restic".into());
        let restic = Restic { program, home: at.join("home"), cache: Some(at.join("cache")), ask: false };
        Session::new(OneDrive { restic, drive: at.join("drive"), plugged: plugged.clone(), closed: false }, Some(at.join("config")))
    };
    let stop = AtomicBool::new(false);

    let mut first = session();
    first.refresh();
    assert_eq!(first.view()["drive"], Value::Null);
    assert_eq!(first.view()["drives"][0]["used"], false);
    first.set_up("U1", "short", "short", true);
    assert!(first.view()["said"].as_str().unwrap().contains("8 characters"));
    first.set_up("U1", "long enough", "long enougH", true);
    assert!(first.view()["said"].as_str().unwrap().contains("not the same"));
    assert!(!at.join("drive").join(crate::FOLDER).exists());
    first.set_up("U1", "long enough", "long enough", true);
    assert_eq!((first.view()["said"].as_str(), first.view()["drive"]["name"].as_str()), (Some(""), Some("Stick")));
    assert_eq!(first.view()["last"], "");
    first.back_up(&stop, &mut |_| {});
    assert_eq!(first.view()["done"], "Backed up.");
    assert_eq!(first.view()["dates"].as_array().unwrap().len(), 1);
    assert_eq!(first.view()["last"].as_str().unwrap().len(), 19);

    // Opened again later: it remembers, and asks for nothing
    let mut later = session();
    later.refresh();
    assert_eq!((later.view()["said"].as_str(), later.view()["dates"].as_array().unwrap().len()), (Some(""), 1));
    later.browse(0, "Documents");
    assert_eq!(later.view()["open"]["files"][0]["name"], "letter.txt");
    fs::remove_file(at.join("home/Documents/letter.txt")).unwrap();
    later.bring_back("Documents/letter.txt", &stop, &mut |_| {});
    let restored = PathBuf::from(later.view()["restored"].as_str().unwrap());
    assert_eq!(fs::read_to_string(restored.join("letter.txt")).unwrap(), "words");

    // Found plugged in but unopened, it is opened and its dates are read
    let mut unopened = session();
    unopened.copies.closed = true;
    unopened.refresh();
    assert_eq!((unopened.view()["said"].as_str(), unopened.view()["dates"].as_array().unwrap().len()), (Some(""), 1));

    // Two days on, the daily run makes one by itself, and the open app sees it
    let days_on = now() + 2 * 24 * 60 * 60;
    let program = std::env::var("UMFA_RESTIC").unwrap_or_else(|_| "restic".into());
    let restic = Restic { program, home: at.join("home"), cache: Some(at.join("cache")), ask: false };
    let mut unattended = OneDrive { restic, drive: at.join("drive"), plugged: plugged.clone(), closed: false };
    fs::write(at.join("home/Documents/new.txt"), "more").unwrap();
    assert_eq!(crate::daily::run(&mut unattended, &at.join("config"), days_on, &stop), None);
    later.refresh();
    later.browse(0, "Documents");
    assert_eq!(later.view()["open"]["files"][0]["name"], "new.txt");
    assert_eq!(crate::settings::times(&at.join("config"), "U1").done, days_on);

    plugged.set(false);
    later.refresh();
    assert_eq!((later.view()["drive"]["there"].as_bool(), later.view()["open"].is_null()), (Some(false), true));
    later.back_up(&stop, &mut |_| {});
    assert_eq!(later.view()["said"], "The backup drive is not there.");
    plugged.set(true);

    // Another drive chosen, then this one again: its own password opens it
    later.leave();
    assert_eq!((later.view()["drive"].is_null(), later.view()["drives"][0]["used"].as_bool()), (true, Some(true)));
    assert!(!at.join("config/password").exists());
    later.set_up("U1", "not the one", "", true);
    assert_eq!(later.view()["said"], "The backup password is not right.");
    assert!(later.view()["drive"].is_null());
    later.set_up("U1", "long enough", "", true);
    // Both dates: the one made by hand and the daily run's
    assert_eq!((later.view()["drive"]["there"].as_bool(), later.view()["dates"].as_array().unwrap().len()), (Some(true), 2));
    fs::remove_dir_all(&at).unwrap();
}
