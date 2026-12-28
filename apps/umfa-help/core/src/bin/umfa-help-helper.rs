//! The part of Help that runs as administrator. It does the few things listed
//! below and nothing else: it never runs a command it is given.
//!
//!     umfa-help-helper finish-update     (with pkexec)
//!     umfa-help-helper clean-packages    the same
//!     umfa-help-helper deck-menus        by umfa-deck-menus.service, when apps change
//!
//! `repair-startup` works only from the Umfa USB stick. It takes no disk or
//! folder: it finds the one installed system itself.

use std::fs::File;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use umfa_help_core::{deck, drivers, startup};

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

/// The firmware Debian names for this computer and that is not installed
fn install_drivers() -> bool {
    if Path::new("/etc/snapper/configs/root").exists() {
        run("/usr/bin/snapper", &["-c", "root", "create", "--description", "Before Help installed a driver", "--cleanup-algorithm", "number"]);
    }
    run("/usr/bin/apt-get", &["update"]);
    let wanted: Vec<String> = drivers::recommended(&said("/usr/bin/isenkram-lookup", &[]))
        .into_iter()
        .map(|w| w.package)
        .filter(|p| !installed(p))
        .collect();
    let mut words = vec!["-y", "--no-remove", "install"];
    words.extend(wanted.iter().map(String::as_str));
    wanted.is_empty() || run("/usr/bin/apt-get", &words)
}

/// What a program prints
fn said(program: &str, words: &[&str]) -> String {
    Command::new(program)
        .env_clear()
        .env("PATH", "/usr/sbin:/usr/bin:/sbin:/bin")
        .args(words)
        .output()
        .map(|done| String::from_utf8_lossy(&done.stdout).trim().to_string())
        .unwrap_or_default()
}

/// Where the installed system is put together, to work inside it
const AT: &str = "/run/umfa-repair";

/// The disk that the partition `what` (a path or "UUID=…") lies on
fn disk_of(what: &str) -> Option<String> {
    let partition = match what.strip_prefix("UUID=") {
        Some(uuid) => said("/usr/sbin/blkid", &["-U", uuid.trim_matches('"')]),
        None => what.to_string(),
    };
    let parent = said("/usr/bin/lsblk", &["-n", "-d", "-o", "PKNAME", &partition]);
    (!parent.is_empty()).then(|| format!("/dev/{parent}"))
}

/// With the system mounted at `AT`: GRUB installed again, and its menu written
fn mend(device: &str) -> Result<(), String> {
    let fstab = std::fs::read_to_string(format!("{AT}/etc/fstab")).map_err(|_| "No installed system on this disk")?;
    if !Path::new(&format!("{AT}/usr/sbin/grub-install")).exists() {
        return Err("The installed system has no GRUB to put back".into());
    }
    let must = |done: bool, what: &str| done.then_some(()).ok_or_else(|| format!("{what} failed"));
    let mounts = startup::mounts(&fstab);
    for (what, at) in &mounts {
        must(run("/usr/bin/mount", &[what, &format!("{AT}{at}")]), at)?;
    }
    for dir in ["/dev", "/proc", "/sys"] {
        let inside = format!("{AT}{dir}");
        must(run("/usr/bin/mount", &["--rbind", dir, &inside]) && run("/usr/bin/mount", &["--make-rslave", &inside]), dir)?;
    }
    must(run("/usr/bin/mount", &["-t", "tmpfs", "tmpfs", &format!("{AT}/run")]), "/run")?;
    let folders: Vec<String> = std::fs::read_dir(format!("{AT}/boot/efi/EFI"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|folder| folder.path().join("grubx64.efi").exists())
        .filter_map(|folder| folder.file_name().into_string().ok())
        .collect();
    let starts_from = mounts.iter().find(|m| m.1 == "/boot").map_or(device, |m| m.0.as_str());
    let command = startup::reinstall(&fstab, &folders, Path::new("/sys/firmware/efi").exists(), disk_of(starts_from).as_deref())?;
    let mut inside = vec![AT];
    inside.extend(command.iter().map(String::as_str));
    // Debian keeps chroot in sbin
    let chroot = if Path::new("/usr/bin/chroot").exists() { "/usr/bin/chroot" } else { "/usr/sbin/chroot" };
    must(run(chroot, &inside), "grub-install")?;
    must(run(chroot, &[AT, "update-grub"]), "update-grub")
}

fn repair_startup() -> Result<(), String> {
    if !Path::new("/run/live/medium").exists() {
        return Err("This is done from the Umfa USB stick".into());
    }
    let startup::Disk::Found(device) = startup::disks(&said("/usr/bin/lsblk", &["--json", "-o", "PATH,FSTYPE,UUID"])) else {
        return Err("Not exactly one installed system was found".into());
    };
    std::fs::create_dir_all(AT).map_err(|e| e.to_string())?;
    if !run("/usr/bin/mount", &["-t", "btrfs", "-o", "subvol=@", &device, AT]) {
        return Err("The disk could not be opened".into());
    }
    let done = mend(&device);
    run("/usr/bin/umount", &["-R", AT]);
    done
}

/// Writes the boot menu and what it starts, on the installed system
fn update_menu() -> bool {
    run("/usr/sbin/update-initramfs", &["-u"]) && run("/usr/sbin/update-grub", &[])
}

/// "Get help" on the deck: the copies of the apps' menu entries, made again
fn deck_menus() -> bool {
    let sources = deck::SOURCES.map(Path::new);
    deck::make(&sources, Path::new(deck::MADE)).map_err(|e| eprintln!("{e}")).is_ok()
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
        ["update-menu"] => update_menu(),
        ["deck-menus"] => deck_menus(),
        ["repair-startup"] => repair_startup().map_err(|problem| eprintln!("{problem}")).is_ok(),
        _ => {
            eprintln!("Use: umfa-help-helper finish-update|clean-packages|start-bluetooth|start-printing|camera-driver|reinstall PACKAGE|install-drivers|update-menu|repair-startup|deck-menus");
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
