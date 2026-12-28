//! An update stuck: see whether one stopped halfway, software is left broken,
//! or another updater is at work, and finish it. Looking needs no password;
//! mending does (`umfa-help-helper`), and makes a restore point first.

use crate::{finish, line, Check};
use serde_json::Value;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::Duration;

use crate::space::HELPER;

type Finding = crate::Finding<Fix>;

/// Less room than this and an update cannot finish
const ROOM: u64 = 1_000_000_000;
const LOCKS: [&str; 2] = ["/var/lib/dpkg/lock-frontend", "/var/lib/dpkg/lock"];
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Updates {
    /// Something is installing right now
    pub busy: bool,
    /// Something was left unfinished
    pub half: bool,
    /// Software is missing parts it needs
    pub broken: bool,
    pub free: u64,
    /// When software last changed, "24 December"
    pub changed: String,
}

/// Whether `/proc/locks` shows the file with this number held. The file's drive
/// is not compared: btrfs gives it another number there
pub fn locked(locks: &str, number: u64) -> bool {
    locks.lines().any(|row| row.split_whitespace().find(|word| word.matches(':').count() == 2).and_then(|at| at.rsplit(':').next()?.parse::<u64>().ok()) == Some(number))
}

/// Whether the package list names anything unpacked or set up only in part. It is read
/// here and not asked of `dpkg --audit`, which in the boot test of build 27 did not say so
pub fn unfinished(status: &str) -> bool {
    status.lines().filter_map(|row| row.strip_prefix("Status: ")).any(|row| {
        let words: Vec<&str> = row.split_whitespace().collect();
        matches!(words[..], [_, "reinstreq", _] | [_, _, "half-installed" | "unpacked" | "half-configured" | "triggers-awaited" | "triggers-pending"])
    })
}

/// The last "End-Date: 2026-12-24  10:00:00" of apt's history, as "24 December"
pub fn last_change(history: &str) -> Option<String> {
    let date = history.lines().rev().find_map(|row| row.strip_prefix("End-Date: "))?.split_whitespace().next()?;
    let mut parts = date.split('-').skip(1);
    let month: usize = parts.next()?.parse().ok()?;
    let day: u32 = parts.next()?.parse().ok()?;
    Some(format!("{day} {}", MONTHS.get(month.checked_sub(1)?)?))
}

pub fn read() -> Updates {
    let held = std::fs::read_to_string("/proc/locks").unwrap_or_default();
    let busy = LOCKS.iter().any(|file| std::fs::metadata(file).is_ok_and(|m| locked(&held, m.ino())));
    let said = |program: &str, words: &[&str]| finish(program, &line(words), Duration::from_secs(60));
    // dpkg keeps a journal of what it had not finished writing down
    let journal = std::fs::read_dir("/var/lib/dpkg/updates").into_iter().flatten().flatten().any(|e| e.file_name().to_string_lossy().chars().all(|c| c.is_ascii_digit()));
    let half = !busy && (journal || std::fs::read_to_string("/var/lib/dpkg/status").is_ok_and(|list| unfinished(&list)));
    // Takes no lock, so it needs no password
    let broken = !busy && !half && said("apt-get", &["-o", "Debug::NoLocking=true", "check", "-q"]).is_some_and(|done| !done.0);
    let changed = std::fs::read_to_string("/var/log/apt/history.log").ok().as_deref().and_then(last_change).unwrap_or_default();
    let folder = if Path::new("/var").is_dir() { "/var" } else { "/" };
    Updates { busy, half, broken, free: crate::space::drive(folder).1, changed }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    /// Finish what stopped and repair what is missing
    Finish,
    /// The disk is full: to the Disk space page
    MakeRoom,
}

impl Fix {
    pub fn commands(&self) -> Vec<Vec<String>> {
        match self {
            Fix::Finish => vec![line(&["pkexec", HELPER, "finish-update"])],
            Fix::MakeRoom => Vec::new(),
        }
    }
}

/// The way an update goes, stopped at Installing with words `how`
fn way(broken: Option<&str>) -> Vec<Value> {
    let stops = [("download", "Downloaded", "Fine"), ("shield", "Checked", "Genuine"), ("box", "Installing", "Fine"), ("done", "Finished", "Yes")];
    crate::way(&stops, broken.map(|how| (2, "Installing", how)))
}

pub fn diagnose(now: &Updates) -> Finding {
    if now.busy {
        return Finding::wrong("An update is running", "The system is installing something right now.", "Wait for it to finish, then check again. Keep the computer on.", way(Some("Running"))).maybe();
    }
    if (now.half || now.broken) && now.free < ROOM {
        return Finding::wrong("There is no room to finish an update", "The disk is too full.", "Free some space, then finish the update.", way(Some("No room"))).with("Make room", Fix::MakeRoom);
    }
    let asks = "It takes a few minutes and asks for your password. Keep the computer plugged in. Where it can, Umfa makes a restore point first.";
    if now.half {
        return Finding::wrong("An update stopped halfway", "Some software was not fully installed.", asks, way(Some("Stopped"))).with("Finish the update", Fix::Finish);
    }
    if now.broken {
        return Finding::wrong("Some software is broken", "A program is missing a part it needs.", asks, way(Some("Broken"))).with("Repair it", Fix::Finish);
    }
    let detail = if now.changed.is_empty() { String::new() } else { format!("Software last changed on {}.", now.changed) };
    Finding::fine("Updates are fine", "No update is stuck.", &detail, way(None))
}

/// Made-up states, so the screens can be seen without touching this computer
pub fn sample(which: &str) -> Option<Updates> {
    let fine = Updates { free: 40 * ROOM, changed: "24 December".into(), ..Updates::default() };
    Some(match which {
        "half" => Updates { half: true, ..fine },
        "broken" => Updates { broken: true, ..fine },
        "busy" => Updates { busy: true, ..fine },
        "no-room" => Updates { half: true, free: ROOM / 10, ..fine },
        "current" => fine,
        _ => return None,
    })
}

pub struct Checks;

impl Check for Checks {
    type State = Updates;
    type Fix = Fix;

    fn sample(which: &str) -> Option<Updates> {
        sample(which)
    }

    fn well() -> Updates {
        sample("current").unwrap_or_default()
    }

    fn read() -> Updates {
        read()
    }

    fn diagnose(now: &Updates) -> Finding {
        diagnose(now)
    }

    fn run(fix: &Fix) -> bool {
        // A repair may have much to do, and waits for the password first
        crate::run_all(&fix.commands(), Duration::from_secs(30 * 60))
    }

    fn undone(_: &Fix, _: &Updates) -> Option<Fix> {
        // Going back is Restore's job
        None
    }

    fn opens(fix: &Fix) -> bool {
        *fix == Fix::MakeRoom
    }

    fn goto(fix: &Fix) -> Option<&'static str> {
        (*fix == Fix::MakeRoom).then_some("space")
    }

    fn pretend(now: &mut Updates, fix: &Fix) {
        if *fix == Fix::Finish {
            *now = Self::well();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sees_a_held_lock_by_the_files_number() {
        let locks = "1: POSIX  ADVISORY  WRITE 812 103:02:5243 0 EOF\n2: FLOCK  ADVISORY  WRITE 99 00:19:77 0 EOF\n";
        assert!(locked(locks, 5243) && locked(locks, 77));
        assert!(!locked(locks, 524));
    }

    #[test]
    fn finds_software_left_unfinished_in_the_package_list() {
        let list = |status: &str| format!("Package: a\nStatus: install ok installed\n\nPackage: b\nStatus: {status}\n");
        for status in ["install ok unpacked", "install ok half-configured", "install ok half-installed", "install ok triggers-pending", "install reinstreq installed"] {
            assert!(unfinished(&list(status)), "{status}");
        }
        for status in ["install ok installed", "deinstall ok config-files", "purge ok not-installed", "hold ok installed"] {
            assert!(!unfinished(&list(status)), "{status}");
        }
    }

    #[test]
    fn says_when_software_last_changed() {
        let history = "Start-Date: 2026-11-30  09:00:00\nEnd-Date: 2026-11-30  09:01:00\nStart-Date: 2026-12-04  10:00:00\nEnd-Date: 2026-12-04  10:00:09\n";
        assert_eq!(last_change(history).as_deref(), Some("4 December"));
        assert_eq!(last_change(""), None);
    }

    #[test]
    fn says_wait_before_anything_and_room_before_repair() {
        let action = |which: &str| diagnose(&sample(which).unwrap()).action.map(|a| a.1);
        assert_eq!(action("busy"), None);
        assert_eq!(action("no-room"), Some(Fix::MakeRoom));
        assert_eq!(action("half"), Some(Fix::Finish));
        assert_eq!(action("broken"), Some(Fix::Finish));
        assert!(diagnose(&sample("current").unwrap()).fine);
        assert_eq!(Fix::Finish.commands()[0], line(&["pkexec", "/usr/bin/umfa-help-helper", "finish-update"]));
    }
}
