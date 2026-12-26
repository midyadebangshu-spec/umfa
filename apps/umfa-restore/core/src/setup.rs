//! Whether this system can be restored, and readying Snapper on one that can.

use std::fs;
use std::path::Path;

/// Set by a restore until the restart: the running system is then no longer `@`
pub const PENDING: &str = "/run/umfa-restore-pending";

/// The device and the subvolume mounted at `at`, from the text of /proc/self/mountinfo
pub fn mounted(mountinfo: &str, at: &str) -> Option<(String, String, String)> {
    mountinfo.lines().rev().find_map(|line| {
        let (left, right) = line.split_once(" - ")?;
        let mut left = left.split_whitespace();
        let root = left.nth(3)?;
        let point = left.next()?;
        let mut right = right.split_whitespace();
        let (kind, device) = (right.next()?, right.next()?);
        (point == at).then(|| (kind.to_string(), device.to_string(), root.to_string()))
    })
}

/// The disk's device, when the system is on it the way Umfa installs it
pub fn layout(mountinfo: &str) -> Option<String> {
    // With the kernels on a partition of their own, going back would leave them out of step
    if mounted(mountinfo, "/boot").is_some() {
        return None;
    }
    let (kind, device, root) = mounted(mountinfo, "/")?;
    let (points_kind, _, points_root) = mounted(mountinfo, "/.snapshots")?;
    (kind == "btrfs" && root == "/@" && points_kind == "btrfs" && points_root == "/@snapshots").then_some(device)
}

pub fn device() -> Option<String> {
    layout(&fs::read_to_string("/proc/self/mountinfo").ok()?)
}

const CONFIG: &str = r#"# Written by umfa-restore-helper on the first start
SUBVOLUME="/"
FSTYPE="btrfs"
ALLOW_USERS=""
ALLOW_GROUPS="sudo"
SYNC_ACL="yes"
TIMELINE_CREATE="no"
NUMBER_CLEANUP="yes"
NUMBER_MIN_AGE="1800"
NUMBER_LIMIT="20"
NUMBER_LIMIT_IMPORTANT="4"
"#;

/// /etc/default/snapper, naming our configuration
pub fn listed(defaults: &str) -> String {
    let mut lines: Vec<&str> = defaults.lines().filter(|l| !l.trim_start().starts_with("SNAPPER_CONFIGS=")).collect();
    lines.push("SNAPPER_CONFIGS=\"root\"");
    lines.join("\n") + "\n"
}

/// Run as root at each start. Does nothing on a disk that cannot be restored,
/// so apt takes no snapshots there; nothing already set is changed.
pub fn prepare() -> Result<(), String> {
    if device().is_none() {
        return Ok(());
    }
    let config = Path::new("/etc/snapper/configs/root");
    if config.exists() {
        return Ok(());
    }
    let said = |e: std::io::Error| e.to_string();
    fs::create_dir_all("/etc/snapper/configs").map_err(said)?;
    fs::write(config, CONFIG).map_err(said)?;
    let defaults = fs::read_to_string("/etc/default/snapper").unwrap_or_default();
    fs::write("/etc/default/snapper", listed(&defaults)).map_err(said)
}

/// Set at each start when a system from before a restore is still kept, which
/// only root can see; the screen offers to undo the restore then.
pub const CAN_UNDO: &str = "/run/umfa-restore-can-undo";

#[cfg(test)]
mod tests {
    use super::*;

    const UMFA: &str = "29 1 0:26 /@ / rw,relatime shared:1 - btrfs /dev/sda2 rw,subvol=/@\n\
40 29 0:26 /@snapshots /.snapshots rw,relatime shared:2 - btrfs /dev/sda2 rw,subvol=/@snapshots\n";

    #[test]
    fn only_umfas_own_layout_can_be_restored() {
        assert_eq!(layout(UMFA), Some("/dev/sda2".into()));
        assert_eq!(layout("29 1 8:2 / / rw shared:1 - ext4 /dev/sda2 rw\n"), None);
        // After a restore, until the restart, the running system has another name
        assert_eq!(layout(&UMFA.replace("/@ / ", "/@before-restore / ")), None);
        assert_eq!(layout(UMFA.lines().next().unwrap()), None);
        assert_eq!(layout(&format!("{UMFA}50 29 8:3 / /boot rw - ext4 /dev/sda3 rw\n")), None);
    }

    #[test]
    fn the_configuration_is_named_once() {
        let text = listed("# a note\nSNAPPER_CONFIGS=\"\"\nOTHER=1\n");
        assert_eq!(text, "# a note\nOTHER=1\nSNAPPER_CONFIGS=\"root\"\n");
        assert_eq!(listed(&text), text);
    }
}
