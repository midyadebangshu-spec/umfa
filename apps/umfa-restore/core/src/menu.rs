//! "Go back to an earlier day" from the boot menu, for when the desktop will not
//! open. It runs before the system starts, on a text screen, as root. The list
//! is read from the restore points themselves: nothing else is running yet.

use crate::{disk, history};
use std::fs;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

/// As many as fit a small screen
const SHOWN: usize = 12;

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub number: u64,
    /// "2026-12-26 10:42:40": world time as `entry` reads it, local in the list
    pub when: String,
    pub what: String,
}

fn tag<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let (_, rest) = xml.split_once(&format!("<{name}>"))?;
    rest.split_once(&format!("</{name}>")).map(|(value, _)| value.trim())
}

/// One point's `info.xml`; nothing for the half of a change that cannot be gone back to
pub fn entry(number: u64, xml: &str) -> Option<Entry> {
    let kind = tag(xml, "type")?;
    if kind == "post" {
        return None;
    }
    let when: String = tag(xml, "date")?.chars().take(19).collect();
    let said = tag(xml, "description").unwrap_or("");
    let what = match (kind, said) {
        ("pre", _) => "Before a change to the system",
        (_, "") => "Restore point",
        (_, said) => said,
    };
    Some(Entry { number, when, what: plain(what) })
}

/// Short enough for one line, with nothing that could upset the screen
fn plain(what: &str) -> String {
    what.chars().filter(|c| !c.is_control()).take(56).collect()
}

/// Where the installed system keeps its time zone, as seen from the top
fn zone(top: &Path) -> PathBuf {
    let system = top.join(disk::SYSTEM);
    let named = system.join("etc/localtime");
    match fs::read_link(&named) {
        Ok(to) if to.is_absolute() => system.join(to.strip_prefix("/").unwrap_or(&to)),
        Ok(to) => system.join("etc").join(to),
        Err(_) => named,
    }
}

/// World time as the person's own clock would have shown it. Call `use_zone` first
pub fn local(utc: &str) -> Option<String> {
    let at = history::seconds(utc)? - history::seconds("1970-01-01 00:00:00")?;
    let at: libc::time_t = at.try_into().ok()?;
    // SAFETY: localtime_r reads `at` and fills `parts`, both of which live here
    let parts = unsafe {
        let mut parts: libc::tm = std::mem::zeroed();
        (!libc::localtime_r(&at, &mut parts).is_null()).then_some(parts)?
    };
    Some(format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        parts.tm_year + 1900,
        parts.tm_mon + 1,
        parts.tm_mday,
        parts.tm_hour,
        parts.tm_min,
        parts.tm_sec
    ))
}

/// Before any call to `local`: the installed system's time zone, not the startup image's
pub fn use_zone(top: &Path) {
    std::env::set_var("TZ", format!(":{}", zone(top).display()));
}

/// The whole points under `top`, newest first, in local time and named as
/// the Restore app names them
pub fn entries(top: &Path, local: &dyn Fn(&str) -> Option<String>) -> Vec<Entry> {
    // apt's log is apart from the system, in @log
    let changes = fs::read_to_string(top.join("@log/apt/history.log")).map(|log| history::parse(&log)).unwrap_or_default();
    let mut found: Vec<Entry> = fs::read_dir(top.join("@snapshots"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|folder| {
            let number: u64 = folder.file_name().to_str()?.parse().ok()?;
            disk::point(top, number).ok()?;
            let xml = fs::read_to_string(folder.path().join("info.xml")).ok()?;
            let mut found = entry(number, &xml)?;
            found.when = local(&found.when).unwrap_or(found.when);
            if tag(&xml, "type") == Some("pre") {
                let (title, detail) = history::describe(&changes, &found.when);
                found.what = plain(&if detail.is_empty() { title } else { format!("{title}: {detail}") });
            }
            Some(found)
        })
        .collect();
    found.sort_by(|a, b| b.number.cmp(&a.number));
    found.truncate(SHOWN);
    found
}

fn line(input: &mut dyn BufRead) -> Option<String> {
    let mut said = String::new();
    (input.read_line(&mut said).ok()? > 0).then(|| said.trim().to_lowercase())
}

/// Shows the list and asks. The point's number, or nothing to change nothing
pub fn choose(entries: &[Entry], input: &mut dyn BufRead, screen: &mut dyn Write) -> Option<u64> {
    let _ = writeln!(screen, "\n\nUmfa Restore: go back to an earlier day\n\nThe system and apps go back. Your files stay as they are.\n");
    if entries.is_empty() {
        let _ = writeln!(screen, "There is no earlier day to go back to.\nPress Enter to start the computer.");
        line(input);
        return None;
    }
    for (i, entry) in entries.iter().enumerate() {
        let _ = writeln!(screen, "  {:>2}   {}  {}", i + 1, &entry.when[..entry.when.len().min(16)], entry.what);
    }
    let _ = writeln!(screen, "   0   Change nothing and start the computer\n");
    loop {
        let _ = write!(screen, "Type a number, then press Enter: ");
        let _ = screen.flush();
        match line(input)?.parse::<usize>() {
            Ok(0) => return None,
            Ok(at) if at <= entries.len() => {
                let entry = &entries[at - 1];
                let _ = write!(screen, "Go back to {}? Type y, then press Enter: ", &entry.when[..entry.when.len().min(16)]);
                let _ = screen.flush();
                if line(input)? == "y" {
                    return Some(entry.number);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn xml(kind: &str, description: &str) -> String {
        format!("<?xml version=\"1.0\"?>\n<snapshot>\n  <type>{kind}</type>\n  <num>7</num>\n  <date>2026-12-26 05:12:40</date>\n  <description>{description}</description>\n</snapshot>\n")
    }

    #[test]
    fn lists_only_what_can_be_gone_back_to() {
        assert_eq!(entry(7, &xml("pre", "apt")), Some(Entry { number: 7, when: "2026-12-26 05:12:40".into(), what: "Before a change to the system".into() }));
        assert_eq!(entry(8, &xml("single", "Saved by you")).map(|e| e.what), Some("Saved by you".into()));
        assert_eq!(entry(9, &xml("post", "apt")), None);
        assert_eq!(entry(9, "nothing"), None);

        let top = std::env::temp_dir().join(format!("umfa-menu-{}", std::process::id()));
        let _ = fs::remove_dir_all(&top);
        for (number, whole) in [(2, true), (11, true), (12, false)] {
            let at = top.join(format!("@snapshots/{number}"));
            fs::create_dir_all(at.join("snapshot/usr")).unwrap();
            if whole {
                fs::create_dir_all(at.join("snapshot/etc")).unwrap();
                fs::write(at.join("snapshot/etc/fstab"), "x").unwrap();
            }
            fs::write(at.join("info.xml"), xml("single", "")).unwrap();
        }
        let as_is = |utc: &str| Some(utc.to_string());
        assert_eq!(entries(&top, &as_is).iter().map(|e| e.number).collect::<Vec<_>>(), [11, 2]);

        // Named after what apt did, going by the local time it notes
        fs::write(top.join("@snapshots/11/info.xml"), xml("pre", "apt")).unwrap();
        fs::create_dir_all(top.join("@log/apt")).unwrap();
        fs::write(top.join("@log/apt/history.log"), "Start-Date: 2026-12-26  10:42:41\nInstall: gimp:amd64 (3.0)\n").unwrap();
        let india = |_: &str| Some("2026-12-26 10:42:40".to_string());
        assert_eq!(entries(&top, &india)[0].what, "Before installing: gimp");
        fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn times_are_told_by_the_installed_systems_clock() {
        // One test alone reads and sets the zone
        let top = std::env::temp_dir().join(format!("umfa-zone-{}", std::process::id()));
        let _ = fs::remove_dir_all(&top);
        let system = top.join("@");
        fs::create_dir_all(system.join("etc")).unwrap();
        fs::create_dir_all(system.join("usr/share/zoneinfo/Asia")).unwrap();
        fs::copy("/usr/share/zoneinfo/Asia/Kolkata", system.join("usr/share/zoneinfo/Asia/Kolkata")).unwrap();
        std::os::unix::fs::symlink("/usr/share/zoneinfo/Asia/Kolkata", system.join("etc/localtime")).unwrap();
        use_zone(&top);
        assert_eq!(local("2026-12-26 20:12:40").as_deref(), Some("2026-12-27 01:42:40"));
        assert_eq!(local("nonsense"), None);
        std::env::remove_var("TZ");
        fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn goes_back_only_when_asked_twice() {
        let list = [entry(11, &xml("single", "")).unwrap()];
        let ask = |typed: &str| choose(&list, &mut typed.as_bytes(), &mut Vec::new());
        assert_eq!(ask("1\ny\n"), Some(11));
        assert_eq!(ask("1\nn\n0\n"), None);
        assert_eq!(ask("9\nabc\n0\n"), None);
        // The screen going away changes nothing
        assert_eq!(ask("1\n"), None);
        assert_eq!(ask(""), None);
        assert_eq!(choose(&[], &mut "\n".as_bytes(), &mut Vec::new()), None);
    }
}
