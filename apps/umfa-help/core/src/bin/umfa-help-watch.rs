//! Run by `umfa-help-watch.timer`, once a day. It shows nothing unless there is
//! something to say, and sends nothing anywhere.

use std::process::Command;
use std::time::SystemTime;

fn main() {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    if let Some(said) = umfa_help_core::health::watch(now) {
        // A desktop notice. `busctl` comes with systemd
        let _ = Command::new("busctl")
            .args(["--user", "--", "call", "org.freedesktop.Notifications", "/org/freedesktop/Notifications", "org.freedesktop.Notifications", "Notify", "susssasa{sv}i"])
            .args(["Help", "0", "umfa-help", "Help", &said, "0", "1", "desktop-entry", "s", "org.umfa.help"])
            // Stays until it is read
            .arg("0")
            .status();
        println!("{said}");
    }
}
