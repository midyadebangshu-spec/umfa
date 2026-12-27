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

/// A package's name and nothing else: it goes to apt as an argument
fn named(package: &str) -> bool {
    let fits = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "+-.".contains(c);
    package.starts_with(|c: char| c.is_ascii_alphanumeric()) && package.chars().all(fits)
}

fn installed(package: &str) -> bool {
    Command::new("/usr/bin/dpkg-query")
        .env_clear()
        .args(["-W", "-f=${db:Status-Status}", package])
        .output()
        .is_ok_and(|done| done.stdout == b"installed")
}

/// Puts an installed package's files back. Only ever one that is already here
fn reinstall(package: &str) -> bool {
    if !(named(package) && installed(package)) {
        return false;
    }
    // apt cannot fetch a package it has no list for
    run("/usr/bin/apt-get", &["update"]);
    run("/usr/bin/apt-get", &[&["-y", "--no-remove"], &KEEP[..], &["install", "--reinstall", package]].concat())
}

/// The drivers Ubuntu recommends for this computer, chosen by Ubuntu's own tool
fn install_drivers() -> bool {
    if Path::new("/etc/snapper/configs/root").exists() {
        run("/usr/bin/snapper", &["-c", "root", "create", "--description", "Before Help installed a driver", "--cleanup-algorithm", "number"]);
    }
    run("/usr/bin/apt-get", &["update"]);
    run("/usr/bin/ubuntu-drivers", &["install"])
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let done = match words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["finish-update"] => finish_update(),
        ["clean-packages"] => run("/usr/bin/apt-get", &["clean"]),
        ["start-bluetooth"] => run("/usr/bin/systemctl", &["restart", "bluetooth.service"]),
        ["start-printing"] => run("/usr/bin/systemctl", &["restart", "cups.service"]),
        ["camera-driver"] => run("/usr/sbin/modprobe", &["uvcvideo"]),
        ["reinstall", package] => reinstall(package),
        ["install-drivers"] => install_drivers(),
        _ => {
            eprintln!("Use: umfa-help-helper finish-update|clean-packages|start-bluetooth|start-printing|camera-driver|reinstall PACKAGE|install-drivers");
            false
        }
    };
    if done {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::named;

    #[test]
    fn takes_nothing_but_a_package_name() {
        assert!(named("firefox") && named("libstdc++6") && named("gtk4.0-bin"));
        for bad in ["", "-o", "--purge", "a b", "a=1", "a/b", "A", "x;y", "../x"] {
            assert!(!named(bad), "{bad}");
        }
    }
}
