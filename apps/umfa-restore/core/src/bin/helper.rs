//! The part of Restore that runs as root.
//!
//!     umfa-restore-helper setup          at each start (umfa-restore-setup.service)
//!     umfa-restore-helper keep-boot      around each change apt makes (70umfa-restore-boot)
//!     umfa-restore-helper restore <n>    with pkexec, from the Restore app
//!     umfa-restore-helper undo           the same
//!
//! If the desktop will not open, restore from a text screen (Ctrl+Alt+F3):
//!     snapper list
//!     sudo umfa-restore-helper restore <n> && sudo reboot

use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};
use umfa_restore_core::{boot, disk, setup};

const TOP: &str = "/run/umfa-restore/top";

fn run(program: &str, args: &[&str]) -> Result<(), String> {
    let done = Command::new(program).args(args).status().map_err(|e| format!("{program} could not be started: {e}"))?;
    done.success().then_some(()).ok_or_else(|| format!("{program} failed"))
}

fn installing() -> bool {
    let Ok(processes) = fs::read_dir("/proc") else { return false };
    processes.flatten().any(|p| fs::read_to_string(p.path().join("comm")).is_ok_and(|name| name.trim() == "dpkg"))
}

/// `/boot`, where it is a partition of its own
fn own_boot() -> Option<&'static Path> {
    setup::boot_apart().then(|| Path::new("/boot"))
}

/// Copy the startup files into the system, so restore points hold them
fn keep_boot() -> Result<(), String> {
    // After a restore, until the restart, /boot belongs to the other system
    if Path::new(setup::PENDING).exists() || setup::device().is_none() {
        return Ok(());
    }
    let Some(live) = own_boot() else { return Ok(()) };
    let kept = Path::new("/").join(boot::KEPT);
    std::fs::create_dir_all(&kept).map_err(|e| format!("{}: {e}", kept.display()))?;
    boot::mirror(live, &kept)
}

/// Mount the top of the disk, do the work there, and let go again
fn on_top(work: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    if Path::new(setup::PENDING).exists() {
        return Err("Restart the computer first, to finish the last restore".into());
    }
    let device = setup::device().ok_or("This system's disk cannot be restored")?;
    if installing() {
        return Err("Something is being installed. Try again when it has finished".into());
    }
    fs::create_dir_all(TOP).map_err(|e| e.to_string())?;
    run("mount", &["-o", "subvolid=5", &device, TOP])?;
    let done = work(Path::new(TOP));
    if done.is_ok() {
        let _ = fs::write(setup::PENDING, "");
    }
    let _ = run("umount", &[TOP]);
    done
}

/// Look on the top of the disk for the system kept by the last restore
fn note_undo() -> Result<(), String> {
    let Some(device) = setup::device() else { return Ok(()) };
    fs::create_dir_all(TOP).map_err(|e| e.to_string())?;
    run("mount", &["-o", "subvolid=5,ro", &device, TOP])?;
    let kept = Path::new(TOP).join(disk::BEFORE).is_dir();
    let done = if kept { fs::write(setup::CAN_UNDO, "").map_err(|e| e.to_string()) } else { Ok(()) };
    let _ = run("umount", &[TOP]);
    done
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args[..] {
        ["setup"] => setup::prepare().and_then(|()| note_undo()).and_then(|()| keep_boot()),
        ["keep-boot"] => keep_boot(),
        ["restore", number] => match number.parse::<u64>() {
            Ok(number) => on_top(|top| disk::restore(top, number, &disk::Tool, own_boot())),
            Err(_) => Err("Not a restore point".into()),
        },
        ["undo"] => on_top(|top| disk::undo(top, own_boot())),
        _ => Err("usage: umfa-restore-helper setup | keep-boot | restore <number> | undo".into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}
