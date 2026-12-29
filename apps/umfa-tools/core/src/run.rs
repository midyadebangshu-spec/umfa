//! Running a job. The program never gets the real name of the result: it works
//! in a new, empty folder beside it, and what it made is moved into place only
//! when it is there and not empty, and never over anything.

use crate::plan::Job;
use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

#[derive(Debug, PartialEq)]
pub enum Done {
    Saved(PathBuf),
    /// The job was to make it smaller, and did not: nothing is kept
    NotSmaller,
    Cancelled,
}

#[derive(Debug)]
pub struct Failed {
    /// A plain sentence
    pub says: String,
    /// The program's last lines
    pub details: String,
}

impl Failed {
    fn new(says: impl Into<String>) -> Self {
        Failed { says: says.into(), details: String::new() }
    }
}

/// The folder the program works in: removed with what is in it, unless moved
struct Workshop(PathBuf);

impl Workshop {
    fn beside(output: &Path) -> std::io::Result<Self> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let parent = output.parent().unwrap_or(Path::new("/"));
        loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!(".umfa-tools-{}-{n}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Workshop(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
    }
}

impl Drop for Workshop {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// How long a sound or video file plays
fn duration(input: &Path) -> Option<f64> {
    let out = Command::new("/usr/bin/ffprobe")
        .args(["-v", "error", "-protocol_whitelist", "file", "-show_entries", "format=duration", "-of", "csv=p=0"])
        .arg(input)
        .stdin(Stdio::null())
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout).trim().parse().ok().filter(|d| *d > 0.0)
}

/// Sends a program's lines as they come. ffmpeg and others end some with \r
fn listen(from: impl Read + Send + 'static, to: Sender<String>) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut reader = BufReader::new(from);
        let mut line = Vec::new();
        while reader.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
            for part in String::from_utf8_lossy(&line).split(['\r', '\n']).filter(|p| !p.is_empty()) {
                let _ = to.send(part.to_string());
            }
            line.clear();
        }
    })
}

/// `progress` gets the part done, 0 to 1, when the program says
pub fn run(job: &Job, cancel: &AtomicBool, mut progress: impl FnMut(f64)) -> Result<Done, Failed> {
    if job.output.symlink_metadata().is_ok() {
        return Err(Failed::new("Something with that name is there already."));
    }
    let workshop = Workshop::beside(&job.output).map_err(|e| Failed {
        says: explain(&e.to_string()),
        details: e.to_string(),
    })?;
    let total = if job.progress { job.length.or_else(|| duration(&job.inputs[0])) } else { None };

    let mut command = Command::new(Path::new("/usr/bin").join(&job.program));
    if job.progress {
        command.args(["-progress", "pipe:1", "-nostats"]);
    }
    let mut child = command
        .args(&job.args)
        .current_dir(&workshop.0)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Failed::new(format!("{} could not be started: {e}", job.program)))?;
    let (send, lines) = mpsc::channel();
    let listeners = [
        listen(child.stdout.take().expect("piped"), send.clone()),
        listen(child.stderr.take().expect("piped"), send),
    ];

    let mut tail: VecDeque<String> = VecDeque::new();
    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(Done::Cancelled);
        }
        match lines.recv_timeout(Duration::from_millis(100)) {
            Ok(line) => {
                if let (Some(total), Some(at)) = (total, line.strip_prefix("out_time_us=")) {
                    if let Ok(at) = at.parse::<f64>() {
                        progress((at / 1e6 / total).clamp(0.0, 1.0));
                    }
                } else if !(job.progress && is_report(&line)) {
                    tail.push_back(line);
                    if tail.len() > 30 {
                        tail.pop_front();
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            // Both ends are closed: the program is done, or as good as
            Err(RecvTimeoutError::Disconnected) => {
                if child.try_wait().is_ok_and(|s| s.is_some()) {
                    break;
                }
                thread::sleep(Duration::from_millis(50));
            }
        }
    }
    listeners.into_iter().for_each(|l| drop(l.join()));
    let status = child.wait().map_err(|e| Failed::new(e.to_string()))?;
    let details = Vec::from(tail).join("\n");
    let failed = || Failed { says: explain(&details), details: details.clone() };
    // ffmpeg can refuse and still report success: the result has to be there
    // (not "folder/.", which cannot be moved)
    let made = if job.folder { workshop.0.clone() } else { workshop.0.join(&job.made) };
    if !status.success() || !filled(&made, job.folder) {
        return Err(failed());
    }
    if job.must_shrink {
        let size = |p: &Path| fs::metadata(p).map(|m| m.len()).unwrap_or(0);
        if size(&made) >= size(&job.inputs[0]) {
            return Ok(Done::NotSmaller);
        }
    }
    move_into_place(&made, &job.output, job.folder).map_err(|e| Failed {
        says: if e.kind() == std::io::ErrorKind::AlreadyExists {
            "Something with that name appeared meanwhile.".into()
        } else {
            explain(&e.to_string())
        },
        details: e.to_string(),
    })?;
    progress(1.0);
    Ok(Done::Saved(job.output.clone()))
}

/// A line of `-progress`, which says nothing about a fault
fn is_report(line: &str) -> bool {
    line.split_once('=').is_some_and(|(key, _)| !key.contains(' '))
}

fn filled(made: &Path, folder: bool) -> bool {
    let full = |p: &Path| fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() > 0);
    if !folder {
        return full(made);
    }
    let Ok(entries) = fs::read_dir(made) else { return false };
    let files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    !files.is_empty() && files.iter().all(|f| full(f))
}

/// The name is taken first, so that nothing made meanwhile is written over; then
/// the result replaces what only we made
fn move_into_place(made: &Path, output: &Path, folder: bool) -> std::io::Result<()> {
    if folder {
        fs::create_dir(output)?;
    } else {
        OpenOptions::new().write(true).create_new(true).open(output)?;
    }
    fs::rename(made, output).inspect_err(|_| {
        let _ = if folder { fs::remove_dir(output) } else { fs::remove_file(output) };
    })
}

/// The usual faults, in plain words
pub(crate) fn explain(details: &str) -> String {
    let text = details.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| text.contains(w));
    if has(&["no space left", "disk quota"]) {
        "There is not enough free space."
    } else if has(&["permission denied", "read-only file system", "operation not permitted"]) {
        "Umfa may not read the file, or may not save in that folder."
    } else if has(&["password", "encrypted"]) {
        "The file is locked with a password."
    } else if has(&["invalid data found", "moov atom not found", "may not be a pdf", "couldn't read xref", "damaged"]) {
        "The file seems to be damaged, or not the kind its name says."
    } else {
        "It did not work."
    }
    .into()
}
