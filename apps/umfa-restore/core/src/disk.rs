//! Moving subvolumes about, on the top of the Btrfs disk. Everything here runs
//! as root. The rule: whatever fails, there is still a system under `@`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const SYSTEM: &str = "@";
pub const BEFORE: &str = "@before-restore";
const DISCARD: &str = "@discard";

/// What needs `btrfs` itself; renaming is a plain rename
pub trait Btrfs {
    /// A writable copy of the subvolume `from`, named `to`
    fn copy(&self, from: &Path, to: &Path) -> Result<(), String>;
    fn delete(&self, what: &Path) -> Result<(), String>;
}

pub struct Tool;

impl Tool {
    fn run(args: &[&std::ffi::OsStr]) -> Result<(), String> {
        let out = Command::new("btrfs").args(args).output().map_err(|e| format!("btrfs could not be started: {e}"))?;
        if out.status.success() {
            return Ok(());
        }
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

impl Btrfs for Tool {
    fn copy(&self, from: &Path, to: &Path) -> Result<(), String> {
        Tool::run(&["subvolume".as_ref(), "snapshot".as_ref(), from.as_os_str(), to.as_os_str()])
    }
    fn delete(&self, what: &Path) -> Result<(), String> {
        Tool::run(&["subvolume".as_ref(), "delete".as_ref(), "--recursive".as_ref(), what.as_os_str()])
    }
}

fn rename(from: &Path, to: &Path) -> Result<(), String> {
    fs::rename(from, to).map_err(|e| format!("Could not rename {} to {}: {e}", from.display(), to.display()))
}

/// Where restore point `number` lies, if it holds a whole system
pub fn point(top: &Path, number: u64) -> Result<PathBuf, String> {
    let path = top.join("@snapshots").join(number.to_string()).join("snapshot");
    if path.join("etc/fstab").is_file() && path.join("usr").is_dir() {
        return Ok(path);
    }
    Err(format!("Restore point {number} is missing or incomplete"))
}

/// Make restore point `number` the system. The system as it is now is kept as
/// `@before-restore`, in place of the one kept the last time.
pub fn restore(top: &Path, number: u64, disk: &dyn Btrfs) -> Result<(), String> {
    let from = point(top, number)?;
    let (system, before, discard) = (top.join(SYSTEM), top.join(BEFORE), top.join(DISCARD));
    if !system.is_dir() {
        return Err("This disk is not laid out as Umfa lays it out".into());
    }
    if discard.exists() {
        disk.delete(&discard)?;
    }
    let had_one = before.exists();
    if had_one {
        rename(&before, &discard)?;
    }
    let undo_rename = |problem: String| {
        if had_one {
            let _ = fs::rename(&discard, &before);
        }
        problem
    };
    rename(&system, &before).map_err(undo_rename)?;
    if let Err(problem) = disk.copy(&from, &system) {
        rename(&before, &system)?;
        return Err(undo_rename(problem));
    }
    if had_one {
        // Left for next time if it cannot go now
        let _ = disk.delete(&discard);
    }
    Ok(())
}

/// Swap the system with the one kept before the last restore
pub fn undo(top: &Path) -> Result<(), String> {
    let (system, before, held) = (top.join(SYSTEM), top.join(BEFORE), top.join("@swapping"));
    if !before.is_dir() {
        return Err("There is no restore to undo".into());
    }
    rename(&system, &held)?;
    if let Err(problem) = rename(&before, &system) {
        rename(&held, &system)?;
        return Err(problem);
    }
    rename(&held, &before)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    /// Plain folders stand for subvolumes
    struct Folders {
        fail_copy: Cell<bool>,
    }

    impl Btrfs for Folders {
        fn copy(&self, from: &Path, to: &Path) -> Result<(), String> {
            if self.fail_copy.get() {
                return Err("no space".into());
            }
            build(to, &read(from));
            Ok(())
        }
        fn delete(&self, what: &Path) -> Result<(), String> {
            fs::remove_dir_all(what).map_err(|e| e.to_string())
        }
    }

    fn build(root: &Path, mark: &str) {
        fs::create_dir_all(root.join("usr")).unwrap();
        fs::create_dir_all(root.join("etc")).unwrap();
        fs::write(root.join("etc/fstab"), mark).unwrap();
    }
    fn read(root: &Path) -> String {
        fs::read_to_string(root.join("etc/fstab")).unwrap_or_default()
    }

    struct Disk(PathBuf);
    impl Disk {
        fn new(name: &str) -> Disk {
            let top = std::env::temp_dir().join(format!("umfa-restore-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&top);
            build(&top.join(SYSTEM), "now");
            build(&top.join("@snapshots/7/snapshot"), "seven");
            Disk(top)
        }
        fn at(&self, name: &str) -> String {
            read(&self.0.join(name))
        }
    }
    impl Drop for Disk {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn going_back_keeps_the_system_that_was_left() {
        let disk = Disk::new("back");
        let btrfs = Folders { fail_copy: Cell::new(false) };
        restore(&disk.0, 7, &btrfs).unwrap();
        assert_eq!((disk.at(SYSTEM), disk.at(BEFORE)), ("seven".into(), "now".into()));
        // A second restore replaces what was kept
        build(&disk.0.join("@snapshots/8/snapshot"), "eight");
        restore(&disk.0, 8, &btrfs).unwrap();
        assert_eq!((disk.at(SYSTEM), disk.at(BEFORE)), ("eight".into(), "seven".into()));
        assert!(!disk.0.join(DISCARD).exists());
    }

    #[test]
    fn a_failed_copy_leaves_everything_as_it_was() {
        let disk = Disk::new("fail");
        build(&disk.0.join(BEFORE), "older");
        let btrfs = Folders { fail_copy: Cell::new(true) };
        assert_eq!(restore(&disk.0, 7, &btrfs), Err("no space".to_string()));
        assert_eq!((disk.at(SYSTEM), disk.at(BEFORE)), ("now".into(), "older".into()));
    }

    #[test]
    fn a_missing_or_half_point_is_refused_before_anything_moves() {
        let disk = Disk::new("missing");
        fs::create_dir_all(disk.0.join("@snapshots/9/snapshot")).unwrap();
        let btrfs = Folders { fail_copy: Cell::new(false) };
        assert!(restore(&disk.0, 3, &btrfs).is_err());
        assert!(restore(&disk.0, 9, &btrfs).is_err());
        assert_eq!(disk.at(SYSTEM), "now");
        assert!(!disk.0.join(BEFORE).exists());
    }

    #[test]
    fn undo_swaps_back_and_forth() {
        let disk = Disk::new("undo");
        assert!(undo(&disk.0).is_err());
        restore(&disk.0, 7, &Folders { fail_copy: Cell::new(false) }).unwrap();
        undo(&disk.0).unwrap();
        assert_eq!((disk.at(SYSTEM), disk.at(BEFORE)), ("now".into(), "seven".into()));
        undo(&disk.0).unwrap();
        assert_eq!(disk.at(SYSTEM), "seven");
    }
}
