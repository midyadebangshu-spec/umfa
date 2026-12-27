//! The part of Restore that runs as root.
//!
//!     umfa-restore-helper setup          at each start (umfa-restore-setup.service)
//!     umfa-restore-helper keep-boot      around each change apt makes (70umfa-restore-boot)
//!     umfa-restore-helper restore <n>    with pkexec, from the Restore app
//!     umfa-restore-helper undo           the same
//!     umfa-restore-helper boot-menu <device>   from the boot menu, before the system starts
//!
//! If the desktop will not open, restore from a text screen (Ctrl+Alt+F3):
//!     snapper list
//!     sudo umfa-restore-helper restore <n> && sudo reboot

use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};
use umfa_restore_core::{boot, disk, menu, setup};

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

/// What the startup script takes to mean: restart now
const RESTORED: u8 = 10;
const BOOT: &str = "/run/umfa-restore/boot";

/// `/boot` of the installed system, mounted, where it is a partition of its own
fn mount_boot(top: &Path) -> Result<Option<&'static Path>, String> {
    let fstab = fs::read_to_string(top.join(disk::SYSTEM).join("etc/fstab")).unwrap_or_default();
    let Some((what, kind)) = setup::listed_at(&fstab, "/boot") else { return Ok(None) };
    let device = match what.strip_prefix("UUID=") {
        Some(uuid) => {
            let found = Command::new("blkid").args(["-U", uuid.trim_matches('"')]).output().map_err(|e| format!("blkid could not be started: {e}"))?;
            String::from_utf8_lossy(&found.stdout).trim().to_string()
        }
        None => what,
    };
    fs::create_dir_all(BOOT).map_err(|e| e.to_string())?;
    run("mount", &["-t", &kind, &device, BOOT]).map_err(|_| "The startup files cannot be reached".to_string())?;
    Ok(Some(Path::new(BOOT)))
}

/// Asks on the text screen which day to go back to, and does it
fn boot_menu(device: &str) -> ExitCode {
    let work = || -> Result<bool, String> {
        fs::create_dir_all(TOP).map_err(|e| e.to_string())?;
        run("mount", &["-t", "btrfs", "-o", "subvolid=5", device, TOP])?;
        let top = Path::new(TOP);
        menu::use_zone(top);
        let done = match menu::choose(&menu::entries(top, &menu::local), &mut std::io::stdin().lock(), &mut std::io::stdout()) {
            None => Ok(false),
            Some(number) => {
                println!("Going back. Do not switch the computer off.");
                let done = mount_boot(top).and_then(|live| disk::restore(top, number, &disk::Tool, live));
                let _ = run("umount", &[BOOT]);
                done.map(|()| true)
            }
        };
        let _ = run("umount", &[TOP]);
        done
    };
    match work() {
        Ok(true) => {
            println!("Done. The computer starts again in 5 seconds.");
            std::thread::sleep(std::time::Duration::from_secs(5));
            ExitCode::from(RESTORED)
        }
        Ok(false) => ExitCode::SUCCESS,
        Err(problem) => {
            println!("\nIt could not go back: {problem}\nPress Enter to start the computer.");
            let _ = std::io::stdin().read_line(&mut String::new());
            ExitCode::SUCCESS
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    if let ["boot-menu", device] = args[..] {
        return boot_menu(device);
    }
    let done = match args[..] {
        ["setup"] => setup::prepare().and_then(|()| note_undo()).and_then(|()| keep_boot()),
        ["keep-boot"] => keep_boot(),
        ["restore", number] => match number.parse::<u64>() {
            Ok(number) => on_top(|top| disk::restore(top, number, &disk::Tool, own_boot())),
            Err(_) => Err("Not a restore point".into()),
        },
        ["undo"] => on_top(|top| disk::undo(top, own_boot())),
        _ => Err("usage: umfa-restore-helper setup | keep-boot | restore <number> | undo | boot-menu <device>".into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}
