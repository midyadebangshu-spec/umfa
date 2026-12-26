//! Disk encryption: whether the system's disk is encrypted, and changing the
//! password that unlocks it at startup. Encrypting is chosen when installing;
//! nothing here turns it on or off.
//!
//! Changing the password takes an administrator: `umfa-settings-disk`, run with
//! pkexec, is the only thing here that does. Passwords are handed to it on its
//! input, never on a command line, where other programs could read them.

use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

pub const HELPER: &str = "/usr/bin/umfa-settings-disk";
pub const WRONG: &str = "The current disk password is not right.";
const UNCHANGED: &str = "The disk password was not changed.";

// ---------------------------------------------------------------- reading

/// The device "/" is mounted from, from the text of /proc/self/mountinfo.
/// None where that is not a disk, as in the live system
pub fn root_source(mountinfo: &str) -> Option<&str> {
    mountinfo.lines().rev().find_map(|line| {
        let (left, right) = line.split_once(" - ")?;
        (left.split_whitespace().nth(4) == Some("/")).then(|| right.split_whitespace().nth(1))?
    })
    .filter(|source| source.starts_with("/dev/"))
}

/// The LUKS partition that `name` stands on, both as /sys/class/block names them.
/// A volume may lie between, so what is under it is looked through too
pub fn luks_under(sys: &Path, name: &str, depth: u8) -> Option<String> {
    let mut below: Vec<String> =
        fs::read_dir(sys.join(name).join("slaves")).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).collect();
    below.sort();
    if fs::read_to_string(sys.join(name).join("dm/uuid")).is_ok_and(|uuid| uuid.starts_with("CRYPT-LUKS")) {
        return below.into_iter().next();
    }
    below.iter().filter(|_| depth > 0).find_map(|under| luks_under(sys, under, depth - 1))
}

const SYS: &str = "/sys/class/block";

fn system_device() -> Option<String> {
    let mounts = fs::read_to_string("/proc/self/mountinfo").ok()?;
    let name = fs::canonicalize(root_source(&mounts)?).ok()?.file_name()?.to_str()?.to_string();
    Path::new(SYS).join(&name).exists().then_some(name)
}

fn system_partition() -> Option<String> {
    luks_under(Path::new(SYS), &system_device()?, 3).map(|name| format!("/dev/{name}"))
}

/// Null where it cannot be told. Else whether the system disk is encrypted, and
/// whether there is a helper to change its password with
pub fn state() -> Value {
    if system_device().is_none() {
        return Value::Null;
    }
    let on = system_partition().is_some();
    json!({ "on": on, "change": on && Path::new(HELPER).exists() })
}

// ---------------------------------------------------------------- changing

/// Why a new password cannot be used, if it cannot
pub fn problem(new: &str) -> Option<&'static str> {
    if new.len() < 8 {
        Some("Use at least 8 characters.")
    } else if !new.bytes().all(|b| (b' '..=b'~').contains(&b)) {
        // It is typed before the desktop has started, where another layout may not be there
        Some("Use only letters, numbers and symbols from an English keyboard.")
    } else if new.len() > 128 {
        Some("Use no more than 128 characters.")
    } else {
        None
    }
}

/// What the screen's three boxes must say before anything is tried
pub fn check(current: &str, new: &str, again: &str) -> Result<(), String> {
    let said = if current.is_empty() {
        "Enter the current disk password."
    } else if let Some(problem) = problem(new) {
        problem
    } else if new != again {
        "The two new passwords are not the same."
    } else if new == current {
        "The new password is the same as the current one."
    } else {
        return Ok(());
    };
    Err(said.into())
}

/// Runs `command`, with the two passwords on its input, a line each
fn give(mut command: Command, current: &str, new: &str) -> std::io::Result<std::process::Output> {
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn()?;
    if let Some(mut input) = child.stdin.take() {
        // One that has gone already says why when waited for
        let _ = input.write_all(format!("{current}\n{new}\n").as_bytes());
    }
    child.wait_with_output()
}

/// The last thing a program complained of
fn complaint(stderr: &[u8]) -> String {
    let text = String::from_utf8_lossy(stderr);
    text.lines().rev().map(str::trim).find(|l| !l.is_empty()).unwrap_or(UNCHANGED).to_string()
}

/// cryptsetup's own change: the old password's place is taken by the new one.
/// `more` is for the test, which works on a file
fn change_key(cryptsetup: &str, more: &[&str], disk: &str, current: &str, new: &str) -> Result<(), String> {
    let mut command = Command::new(cryptsetup);
    command.args(["luksChangeKey", "--batch-mode"]).args(more).arg(disk);
    let done = give(command, current, new).map_err(|e| format!("cryptsetup could not be started: {e}"))?;
    match done.status.code() {
        Some(0) => Ok(()),
        // Its code for a password that unlocks nothing
        Some(2) => Err(WRONG.into()),
        _ => Err(complaint(&done.stderr)),
    }
}

/// The helper's whole job. It finds the disk itself, and is never told which
pub fn change(current: &str, new: &str) -> Result<(), String> {
    if current.is_empty() {
        return Err(WRONG.into());
    }
    if let Some(problem) = problem(new) {
        return Err(problem.into());
    }
    let disk = system_partition().ok_or("This computer's system disk is not encrypted.")?;
    change_key("cryptsetup", &[], &disk, current, new)
}

/// What Settings does: asks the helper, which asks for the login password
pub fn ask_for(current: &str, new: &str) -> Result<(), String> {
    let mut command = Command::new("pkexec");
    command.arg(HELPER);
    // No time limit: a person is typing
    let done = give(command, current, new).map_err(|_| UNCHANGED.to_string())?;
    match done.status.code() {
        Some(0) => Ok(()),
        // pkexec's codes for a password box that was closed or refused
        Some(126 | 127) | None => Err(UNCHANGED.into()),
        _ => Err(complaint(&done.stderr)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;

    #[test]
    fn finds_the_disk_the_system_is_on() {
        let ours = "29 1 0:26 /@ / rw shared:1 - btrfs /dev/mapper/luks-1a2b rw,subvol=/@\n50 29 8:2 / /boot rw - ext4 /dev/sda2 rw\n";
        assert_eq!(root_source(ours), Some("/dev/mapper/luks-1a2b"));
        assert_eq!(root_source("29 1 0:26 / / rw - overlay overlay rw\n"), None);

        let sys = std::env::temp_dir().join(format!("umfa-sys-{}", std::process::id()));
        let _ = fs::remove_dir_all(&sys);
        let device = |name: &str, uuid: Option<&str>, on: &str| {
            fs::create_dir_all(sys.join(name).join("slaves").join(on)).unwrap();
            if let Some(uuid) = uuid {
                fs::create_dir_all(sys.join(name).join("dm")).unwrap();
                fs::write(sys.join(name).join("dm/uuid"), uuid).unwrap();
            }
        };
        device("dm-0", Some("CRYPT-LUKS2-1a2b-luks-1a2b\n"), "sda3");
        // A volume on top of the encrypted one
        device("dm-1", Some("LVM-abc\n"), "dm-0");
        fs::create_dir_all(sys.join("sda2")).unwrap();
        assert_eq!(luks_under(&sys, "dm-0", 3).as_deref(), Some("sda3"));
        assert_eq!(luks_under(&sys, "dm-1", 3).as_deref(), Some("sda3"));
        assert_eq!(luks_under(&sys, "sda2", 3), None);
        fs::remove_dir_all(sys).unwrap();
    }

    #[test]
    fn refuses_a_password_that_could_lock_someone_out() {
        assert_eq!(check("old", "long enough!", "long enough!"), Ok(()));
        for (current, new, again) in [
            ("", "long enough!", "long enough!"),
            ("old", "short", "short"),
            ("old", "pässwörd-long", "pässwörd-long"),
            ("old", "two\nlines here", "two\nlines here"),
            ("old", "long enough!", "long enough?"),
            ("same password", "same password", "same password"),
        ] {
            assert!(check(current, new, again).is_err(), "{new:?}");
        }
        assert!(problem(&"a".repeat(129)).is_some() && problem(&"a".repeat(128)).is_none());
    }

    #[test]
    fn a_preview_changes_no_password() {
        let mut session = Session::new(Some("all"), None);
        assert_eq!(session.state()["encryption"]["on"], true);
        assert_eq!(session.change_disk_password("old one", "new password", "new password"), Ok(()));
        assert_eq!(session.change_disk_password("wrong", "new password", "new password"), Err(WRONG.to_string()));
        assert!(session.change_disk_password("old one", "short", "short").is_err());
    }

    /// Against cryptsetup itself, on a file, which needs no administrator:
    /// `UMFA_CRYPTSETUP=/path/to/cryptsetup cargo test -- --ignored`
    #[test]
    #[ignore]
    fn cryptsetup_takes_the_passwords_this_way() {
        let program = std::env::var("UMFA_CRYPTSETUP").unwrap_or_else(|_| "cryptsetup".into());
        let file = std::env::temp_dir().join(format!("umfa-luks-{}", std::process::id()));
        fs::File::create(&file).unwrap().set_len(32 << 20).unwrap();
        let disk = file.to_str().unwrap();
        let run = |args: &[&str], password: &str| {
            let mut child = Command::new(&program).args(args).args(["--disable-locks", "--key-file=-", disk])
                .stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
            child.stdin.take().unwrap().write_all(password.as_bytes()).unwrap();
            child.wait().unwrap().success()
        };
        let unlocks = |password: &str| run(&["open", "--test-passphrase"], password);
        assert!(run(&["luksFormat", "--batch-mode", "--type", "luks2", "--pbkdf", "pbkdf2", "--pbkdf-force-iterations", "1000"], "first password"));
        let change = |current: &str, new: &str| change_key(&program, &["--disable-locks"], disk, current, new);
        assert_eq!(change("not it at all", "second password"), Err(WRONG.to_string()));
        assert!(unlocks("first password") && !unlocks("second password"));
        assert_eq!(change("first password", "second password"), Ok(()));
        assert!(unlocks("second password") && !unlocks("first password"));
        fs::remove_file(file).unwrap();
    }
}
