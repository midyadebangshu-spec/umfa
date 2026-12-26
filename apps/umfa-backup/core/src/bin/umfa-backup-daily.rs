//! Run by `umfa-backup.timer`. It shows nothing unless there is something to say.

use std::sync::atomic::AtomicBool;
use std::time::SystemTime;
use umfa_backup_core::session::Restic;
use umfa_backup_core::{daily, settings_folder};

fn main() {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    // Nobody is waiting, so nothing may ask for a password
    let mut restic = Restic { ask: false, ..Restic::here() };
    // Stopping is by signal, which restic gets too and tidies up after
    if let Some(said) = daily::run(&mut restic, &settings_folder(), now, &AtomicBool::new(false)) {
        daily::notify(&said);
    }
}
