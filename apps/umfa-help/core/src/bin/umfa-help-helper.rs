//! The part of Help that runs as administrator. It does these two things and
//! nothing else: it never runs a command it is given.
//!
//!     umfa-help-helper finish-update     (with pkexec)
//!     umfa-help-helper clean-packages    the same

use std::fs::File;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

/// Keep the settings files already there, so nothing stops to ask a question
const KEEP: [&str; 4] = ["-o", "Dpkg::Options::=--force-confdef", "-o", "Dpkg::Options::=--force-confold"];

/// What the programs print goes here, not back to Help: were it a pipe to Help,
/// closing the window would stop an installation partway
const LOG: &str = "/var/log/umfa-help.log";

fn log() -> Stdio {
    File::options().create(true).append(true).open(LOG).map_or_else(|_| Stdio::null(), Stdio::from)
}

fn run(program: &str, words: &[&str]) -> bool {
    Command::new(program)
        .args(words)
        .env_clear()
        .env("PATH", "/usr/sbin:/usr/bin:/sbin:/bin")
        .env("LC_ALL", "C.UTF-8")
        .env("HOME", "/root")
        .env("DEBIAN_FRONTEND", "noninteractive")
        .stdin(Stdio::null())
        .stdout(log())
        .stderr(log())
        .status()
        .is_ok_and(|done| done.success())
}

fn finish_update() -> bool {
    // Where the disk can keep restore points, one is made first
    if Path::new("/etc/snapper/configs/root").exists() {
        run("/usr/bin/snapper", &["-c", "root", "create", "--description", "Before Help finished an update", "--cleanup-algorithm", "number"]);
    }
    let configure = ["--configure", "-a", "--force-confdef", "--force-confold"];
    // May fail until the missing parts are fetched, so it is run again after
    run("/usr/bin/dpkg", &configure);
    // --no-remove: never mends by taking software away
    let fetched = run("/usr/bin/apt-get", &[&["-y", "--no-remove"], &KEEP[..], &["-f", "install"]].concat());
    run("/usr/bin/dpkg", &configure) && fetched
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let done = match words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["finish-update"] => finish_update(),
        ["clean-packages"] => run("/usr/bin/apt-get", &["clean"]),
        ["start-bluetooth"] => run("/usr/bin/systemctl", &["restart", "bluetooth.service"]),
        ["start-printing"] => run("/usr/bin/systemctl", &["restart", "cups.service"]),
        ["camera-driver"] => run("/usr/sbin/modprobe", &["uvcvideo"]),
        _ => {
            eprintln!("Use: umfa-help-helper finish-update|clean-packages|start-bluetooth|start-printing|camera-driver");
            false
        }
    };
    if done {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
