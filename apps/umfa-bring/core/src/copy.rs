//! Copying what a scan found into Home, never over anything.

use crate::{Kind, Missed, Places, Scan, Why};
use std::ffi::OsStr;
use std::fs::{self, File, FileTimes};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

/// A copy is made under this name, then given its own, so none is left half done
pub(crate) const PART: &str = ".umfa-bring.part";
/// Left free on the disk
pub(crate) const SPARE: u64 = 500_000_000;
/// The longest name Btrfs and ext4 take, in bytes. Windows counts differently,
/// and a Bengali or Hindi name it allows can be three times too long
pub(crate) const LONGEST: usize = 255;

#[derive(Debug, Clone, PartialEq)]
pub struct Progress {
    pub done: u64,
    pub total: u64,
    pub current: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub enum Ended {
    #[default]
    Done,
    Stopped,
    /// Nothing more will fit. Both in bytes
    NoRoom { need: u64, free: u64 },
    CannotWrite(String),
}

#[derive(Debug, Default)]
pub struct Report {
    pub copied: u64,
    pub bytes: u64,
    /// Were in Home already, the same
    pub already: u64,
    /// Given a number, another of that name being there
    pub kept_both: Vec<PathBuf>,
    /// Given a shorter name
    pub shortened: Vec<PathBuf>,
    pub missed: Vec<Missed>,
    pub ended: Ended,
}

/// How much room is left where a folder is
pub fn free_space(folder: &Path) -> Option<u64> {
    let out = Command::new("stat").args(["-f", "-c", "%a %S"]).arg(folder).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let mut numbers = text.split_whitespace().map(|n| n.parse::<u64>().ok());
    Some(numbers.next()??.saturating_mul(numbers.next()??))
}

/// The name, numbered if asked, cut to a length the disk takes
pub(crate) fn fitted(name: &OsStr, number: u32) -> PathBuf {
    let suffix = if number > 1 { format!(" ({number})") } else { String::new() };
    if number <= 1 && name.len() <= LONGEST {
        return name.into();
    }
    let name = name.to_string_lossy();
    // ".hidden" is all name, and a very long ending is not one
    let dot = name.rfind('.').filter(|&at| at > 0 && name.len() - at <= 20).unwrap_or(name.len());
    let (stem, ending) = name.split_at(dot);
    let mut cut = stem.len().min(LONGEST.saturating_sub(suffix.len() + ending.len()));
    while !stem.is_char_boundary(cut) {
        cut -= 1;
    }
    format!("{}{suffix}{ending}", &stem[..cut]).into()
}

/// Whether something that is not a folder is there
fn in_the_way(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| !m.is_dir())
}

/// The folder in Home for one on the drive, stepping round files that have its name
fn folder_for(base: &Path, within: &Path) -> PathBuf {
    let mut folder = base.to_path_buf();
    for part in within.iter() {
        let mut number = 1;
        while in_the_way(&folder.join(fitted(part, number))) {
            number += 1;
        }
        folder.push(fitted(part, number));
    }
    folder
}

fn same_contents(a: &Path, b: &Path) -> io::Result<bool> {
    let (mut a, mut b) = (File::open(a)?, File::open(b)?);
    let (mut one, mut two) = (vec![0; 1 << 16], vec![0; 1 << 16]);
    loop {
        let read = a.read(&mut one)?;
        if read == 0 {
            return Ok(b.read(&mut two)? == 0);
        }
        match b.read_exact(&mut two[..read]) {
            Ok(()) if one[..read] == two[..read] => {}
            Err(e) if e.kind() != io::ErrorKind::UnexpectedEof => return Err(e),
            _ => return Ok(false),
        }
    }
}

enum Spot {
    /// Already here, the same
    Have,
    Free(PathBuf, u32),
}

/// Where a file should go: under its name, or the first number after it that is
/// not taken by something else
fn spot(folder: &Path, name: &OsStr, from: &Path, size: u64) -> Spot {
    for number in 1.. {
        let path = folder.join(fitted(name, number));
        let Ok(there) = fs::symlink_metadata(&path) else { return Spot::Free(path, number) };
        // Read through, however alike size and date are: a file taken for a copy
        // is not brought, and the old drive may be erased next
        if there.is_file() && there.len() == size && same_contents(from, &path).unwrap_or(false) {
            return Spot::Have;
        }
    }
    unreachable!("a folder cannot hold that many files")
}

enum Failed {
    /// The drive would not give the file up: carry on with the next
    Read(io::Error),
    /// Home would not take it: no use carrying on
    Write(io::Error),
    Stopped,
}

fn copy_one(from: &Path, to: &Path, modified: SystemTime, stop: &AtomicBool, wrote: &mut dyn FnMut(u64)) -> Result<(), Failed> {
    let part = to.with_file_name(PART);
    let _ = fs::remove_file(&part);
    let mut source = File::open(from).map_err(Failed::Read)?;
    let mut copy = File::options().write(true).create_new(true).open(&part).map_err(Failed::Write)?;
    let mut block = vec![0; 1 << 20];
    let done = loop {
        if stop.load(Ordering::Relaxed) {
            break Err(Failed::Stopped);
        }
        match source.read(&mut block) {
            Ok(0) => break Ok(()),
            Ok(n) => match copy.write_all(&block[..n]) {
                Ok(()) => wrote(n as u64),
                Err(e) => break Err(Failed::Write(e)),
            },
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => break Err(Failed::Read(e)),
        }
    };
    let done = done.and_then(|()| {
        // On the disk before it counts: the old drive may be erased next
        copy.set_times(FileTimes::new().set_modified(modified)).and_then(|()| copy.sync_all()).map_err(Failed::Write)?;
        // A link fails where a file already is, which a rename would write over
        match fs::hard_link(&part, to) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() != io::ErrorKind::AlreadyExists && !to.exists() => fs::rename(&part, to).map_err(Failed::Write),
            Err(e) => Err(Failed::Write(e)),
        }
    });
    let _ = fs::remove_file(&part);
    done
}

fn cannot_write(e: io::Error, need: u64, at: &Path) -> Ended {
    // 28 is "no space left on device"
    if e.raw_os_error() == Some(28) {
        Ended::NoRoom { need, free: free_space(at).unwrap_or(0) }
    } else {
        Ended::CannotWrite(e.to_string())
    }
}

/// Copies the chosen kinds. `free` is the room left where Home is. Running it
/// again carries on from where it stopped
pub fn copy(scan: &Scan, kinds: &[Kind], places: &Places, free: u64, stop: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Report {
    let mut report = Report::default();
    report.missed = scan.missed.iter().filter(|m| kinds.contains(&m.kind)).cloned().collect();
    let chosen = || scan.files.iter().filter(|f| kinds.contains(&f.kind));
    let total: u64 = chosen().map(|f| f.size).sum();

    // Before anything is written: will what is not here yet fit? After a run
    // that stopped, this reads what came across, which takes a while
    let mut need = 0;
    let mut here_already = Vec::new();
    for file in chosen() {
        progress(Progress { done: 0, total, current: file.within.clone() });
        if stop.load(Ordering::Relaxed) {
            report.ended = Ended::Stopped;
            return report;
        }
        let folder = folder_for(places.get(file.kind), file.within.parent().unwrap_or(Path::new("")));
        let name = file.within.file_name().unwrap_or_default();
        let have = matches!(spot(&folder, name, &file.from, file.size), Spot::Have);
        here_already.push(have);
        need += if have { 0 } else { file.size };
    }
    if need > 0 && need.saturating_add(SPARE) > free {
        report.ended = Ended::NoRoom { need, free };
        return report;
    }

    let mut done = 0;
    for (file, have) in chosen().zip(here_already) {
        if stop.load(Ordering::Relaxed) {
            report.ended = Ended::Stopped;
            return report;
        }
        let folder = folder_for(places.get(file.kind), file.within.parent().unwrap_or(Path::new("")));
        let name = file.within.file_name().unwrap_or_default();
        progress(Progress { done, total, current: file.within.clone() });
        // What was here a moment ago still is, so it is not read again
        match if have { Spot::Have } else { spot(&folder, name, &file.from, file.size) } {
            Spot::Have => report.already += 1,
            Spot::Free(to, number) => {
                if let Err(e) = fs::create_dir_all(&folder) {
                    report.ended = cannot_write(e, need, places.get(file.kind).parent().unwrap_or(Path::new("/")));
                    return report;
                }
                let mut here = done;
                let copied = copy_one(&file.from, &to, file.modified, stop, &mut |n| {
                    here += n;
                    progress(Progress { done: here.min(total), total, current: file.within.clone() });
                });
                match copied {
                    Ok(()) => {
                        report.copied += 1;
                        report.bytes += file.size;
                        if name.len() > LONGEST {
                            report.shortened.push(to.clone());
                        }
                        if number > 1 {
                            report.kept_both.push(to);
                        }
                    }
                    Err(Failed::Read(e)) => {
                        report.missed.push(Missed { kind: file.kind, path: file.from.clone(), why: Why::Unreadable(e.to_string()) })
                    }
                    Err(Failed::Write(e)) => {
                        report.ended = cannot_write(e, need, &folder);
                        return report;
                    }
                    Err(Failed::Stopped) => {
                        report.ended = Ended::Stopped;
                        return report;
                    }
                }
            }
        }
        done += file.size;
    }
    // Empty folders are theirs too
    for (kind, within) in scan.folders.iter().filter(|(kind, _)| kinds.contains(kind)) {
        let folder = folder_for(places.get(*kind), within);
        if !folder.is_dir() {
            if let Err(e) = fs::create_dir_all(&folder) {
                report.ended = cannot_write(e, need, places.get(*kind));
                return report;
            }
        }
        if within.file_name().is_some_and(|name| name.len() > LONGEST) {
            report.shortened.push(folder);
        }
    }
    progress(Progress { done: total, total, current: PathBuf::new() });
    report
}
