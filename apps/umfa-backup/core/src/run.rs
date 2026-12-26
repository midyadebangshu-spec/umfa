//! Running restic: its lines handed on as they come, stopped when asked, and
//! what went wrong put in plain words.

use serde_json::Value;
use std::fmt;
use std::io::{BufRead, BufReader, Read};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    WrongPassword,
    /// The drive is not plugged in, or holds no backups
    NotThere,
    Full,
    /// Another backup is using the drive
    Busy,
    /// Asked to stop
    Stopped,
    Other(String),
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Problem::WrongPassword => "The backup password is not right.",
            Problem::NotThere => "The backup drive is not there.",
            Problem::Full => "The backup drive is full.",
            Problem::Busy => "Another backup is using the drive.",
            Problem::Stopped => "Stopped.",
            Problem::Other(said) => said,
        })
    }
}

/// What restic's exit code and last words mean
pub fn problem(code: Option<i32>, stderr: &str) -> Problem {
    let low = stderr.to_lowercase();
    if low.contains("no space left on device") || low.contains("disk quota exceeded") || low.contains("file too large") {
        return Problem::Full;
    }
    match code {
        Some(10) => Problem::NotThere,
        Some(11) => Problem::Busy,
        Some(12) => Problem::WrongPassword,
        _ if low.contains("permission denied") || low.contains("read-only file system") => {
            Problem::Other("You are not allowed to write to this drive.".into())
        }
        _ => {
            let last = stderr.lines().rev().map(str::trim).find(|l| !l.is_empty()).unwrap_or("restic stopped unexpectedly.");
            // With --json its last word is a line of JSON
            let read: Option<String> = serde_json::from_str::<Value>(last).ok().and_then(|v| v["message"].as_str().map(str::to_string));
            Problem::Other(read.unwrap_or_else(|| last.to_string()))
        }
    }
}

/// How a run that did its work ended
#[derive(Debug, PartialEq, Eq)]
pub enum Ran {
    All,
    /// A backup was made, but some files could not be read
    SomeUnread,
}

/// Runs `command`, handing `line` each line it prints. `stop`, set from another
/// thread, interrupts it, which lets restic take its lock off the drive
pub fn run(mut command: Command, stop: &AtomicBool, line: &mut dyn FnMut(&str)) -> Result<Ran, Problem> {
    if stop.load(Ordering::SeqCst) {
        return Err(Problem::Stopped);
    }
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => Problem::Other("Backup needs restic, which is not installed.".into()),
            _ => Problem::Other(format!("restic could not be started: {e}")),
        })?;
    let out = BufReader::new(child.stdout.take().expect("piped"));
    let mut err = child.stderr.take().expect("piped");
    // Read as it comes, or restic would wait for room to write
    let complaints = thread::spawn(move || {
        let mut said = Vec::new();
        let _ = err.read_to_end(&mut said);
        String::from_utf8_lossy(&said).into_owned()
    });
    let pid = child.id().to_string();
    let done = AtomicBool::new(false);
    let status = thread::scope(|scope| {
        scope.spawn(|| {
            while !done.load(Ordering::SeqCst) {
                if stop.load(Ordering::SeqCst) {
                    let _ = Command::new("kill").args(["-INT", &pid]).status();
                    break;
                }
                thread::sleep(Duration::from_millis(100));
            }
        });
        for bytes in out.split(b'\n').map_while(Result::ok) {
            line(&String::from_utf8_lossy(&bytes));
        }
        let status = child.wait();
        done.store(true, Ordering::SeqCst);
        status
    });
    let said = complaints.join().unwrap_or_default();
    let status = status.map_err(|e| Problem::Other(e.to_string()))?;
    match status.code() {
        Some(0) => Ok(Ran::All),
        _ if stop.load(Ordering::SeqCst) => Err(Problem::Stopped),
        Some(3) => Ok(Ran::SomeUnread),
        code => Err(problem(code, &said)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_went_wrong_in_plain_words() {
        assert_eq!(problem(Some(12), ""), Problem::WrongPassword);
        assert_eq!(problem(Some(10), ""), Problem::NotThere);
        assert_eq!(problem(Some(1), "Fatal: write /media/x/data: no space left on device"), Problem::Full);
        let json = "{\"message_type\":\"exit_error\",\"code\":1,\"message\":\"Fatal: something else\"}\n";
        assert_eq!(problem(Some(1), json), Problem::Other("Fatal: something else".into()));
        assert_eq!(problem(None, ""), Problem::Other("restic stopped unexpectedly.".into()));
    }

    #[test]
    fn a_drive_that_cannot_be_written_to_is_said_so() {
        let said = "Fatal: create repository at /media/a/x failed: mkdir /media/a/x/data: permission denied";
        assert_eq!(problem(Some(1), said).to_string(), "You are not allowed to write to this drive.");
    }

    #[test]
    fn a_stop_interrupts_what_is_running() {
        let stop = AtomicBool::new(false);
        let mut command = Command::new("sh");
        // `exec`, so that the interrupt reaches the program doing the waiting
        command.args(["-c", "echo started; exec sleep 30"]);
        let started = std::time::Instant::now();
        let ran = run(command, &stop, &mut |_| stop.store(true, Ordering::SeqCst));
        assert_eq!(ran, Err(Problem::Stopped));
        assert!(started.elapsed() < Duration::from_secs(10));
    }
}
