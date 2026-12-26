//! Changing the password that unlocks an encrypted system disk.
//!
//!     umfa-settings-disk     (with pkexec)
//!
//! It takes no arguments: the current password and the new one come in on its
//! input, a line each, and the disk is the one the system is on.

use std::io::BufRead;

fn main() {
    let mut lines = std::io::stdin().lock().lines().map_while(Result::ok);
    let done = match (std::env::args().len(), lines.next(), lines.next()) {
        (1, Some(current), Some(new)) => umfa_settings_core::encryption::change(&current, &new),
        _ => Err("Use: umfa-settings-disk, with the current and the new password on its input".into()),
    };
    if let Err(error) = done {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
