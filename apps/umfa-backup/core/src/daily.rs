//! The run nobody watches, every hour or so: back up to the chosen drive once a
//! day while it is plugged in, and say so when a month has gone by without one.

use crate::drives::Drive;
use crate::session::{plain, Copies};
use crate::settings::{self, Settings};
use crate::Problem;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::AtomicBool;

const DAY: u64 = 24 * 60 * 60;
/// Short of a day, so that the hour of the backup does not creep later
const ENOUGH: u64 = 20 * 60 * 60;
const OVERDUE: u64 = 30 * DAY;
/// How long before saying again that a backup is overdue
const AGAIN: u64 = 7 * DAY;

/// Has it been `wait` since `then`. A clock set back counts as long ago
fn since(then: u64, now: u64, wait: u64) -> bool {
    now < then || now - then >= wait
}

/// One backup, on a drive that may first have to be opened. The newest date
fn back_up(copies: &mut impl Copies, drive: &Drive, password: Option<&str>, stop: &AtomicBool) -> Result<Option<String>, Problem> {
    let at = copies.mount(drive)?;
    let made = copies.back_up(&at, password, stop, &mut |_| {});
    let newest = made.and_then(|_| {
        // The backup is made by now; trouble after it can wait for the app
        let _ = copies.tidy(&at, password, stop);
        Ok(copies.backups(&at, password).ok().and_then(|dates| dates.first().map(|b| plain(&b.time))))
    });
    // Left as it was found, so that it can be pulled out as before
    if drive.mounted.is_none() {
        copies.close(drive);
    }
    newest
}

/// Does whatever is due at `now`, and gives back what the person should be told
pub fn run(copies: &mut impl Copies, folder: &Path, now: u64, stop: &AtomicBool) -> Option<String> {
    let (Settings { drive: uuid, name, protected, daily }, password) = settings::load(folder);
    if uuid.is_empty() {
        return None;
    }
    // Held by a backup the person started, this run has nothing to add
    let _lock = settings::lock(folder)?;
    let mut times = settings::times(folder, &uuid);
    if times.chosen == 0 {
        times.chosen = now;
    }
    let mut said = None;
    let drive = copies.drives().into_iter().find(|d| d.uuid == uuid);
    let there = drive.is_some();
    if let Some(drive) = drive.filter(|_| daily && since(times.done, now, ENOUGH)) {
        let made = match (protected, password.as_deref()) {
            (true, None) => Err(Problem::WrongPassword),
            (protected, password) => back_up(copies, &drive, password.filter(|_| protected), stop),
        };
        match made {
            Ok(newest) => {
                times.done = now;
                times.last = newest.unwrap_or(times.last);
            }
            Err(Problem::Stopped | Problem::Busy | Problem::NotThere) => {}
            Err(problem) if since(times.warned, now, DAY) => {
                times.warned = now;
                said = Some(format!("Today's backup could not be made. {problem}"));
            }
            Err(_) => {}
        }
    }
    let newest = times.done.max(times.chosen);
    if said.is_none() && now.saturating_sub(newest) >= OVERDUE && since(times.reminded, now, AGAIN) {
        times.reminded = now;
        let how = if there { "Open Backup to make one.".to_string() } else { format!("Plug in {name} to make one.") };
        said = Some(match times.done {
            0 => format!("Nothing has been backed up yet. {how}"),
            done => format!("No backup for {} days. {how}", now.saturating_sub(done) / DAY),
        });
    }
    // Another drive may have been chosen while the backup ran
    if settings::load(folder).0.drive == uuid {
        let _ = settings::save_times(folder, &times);
    }
    said
}

/// A desktop notice. `busctl` comes with systemd, so nothing more is needed
pub fn notify(body: &str) {
    let _ = Command::new("busctl")
        .args(["--user", "--", "call", "org.freedesktop.Notifications", "/org/freedesktop/Notifications", "org.freedesktop.Notifications", "Notify", "susssasa{sv}i"])
        // Name, nothing replaced, picture, title, words, no buttons, one hint
        .args(["Backup", "0", "drive-harddisk", "Backup", body, "0", "1", "desktop-entry", "s", "org.umfa.backup"])
        // Stays until it is read
        .arg("0")
        .status();
}

#[cfg(test)]
mod tests;
