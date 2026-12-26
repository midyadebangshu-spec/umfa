//! The drives a backup can go to: any but the one the system is on, since a
//! copy there would be lost along with what it copies.

use serde_json::Value;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone, PartialEq)]
pub struct Drive {
    /// The filesystem's own ID, which stays when it is plugged in again
    pub uuid: String,
    pub name: String,
    /// /dev/…
    pub device: String,
    pub size: u64,
    /// Known only while mounted
    pub free: Option<u64>,
    pub mounted: Option<PathBuf>,
}

/// What a person's files can be kept on. Not the install stick (iso9660)
const KINDS: [&str; 7] = ["ext4", "ext3", "btrfs", "xfs", "exfat", "vfat", "ntfs"];
/// Smaller ones are start-up and recovery partitions
const SMALLEST: u64 = 2_000_000_000;

/// lsblk writes numbers as numbers, older ones as text
fn number(value: &Value) -> Option<u64> {
    value.as_u64().or_else(|| value.as_str()?.parse().ok())
}

fn mounts(device: &Value) -> impl Iterator<Item = &str> {
    device["mountpoints"].as_array().into_iter().flatten().filter_map(Value::as_str)
}

fn children(device: &Value) -> impl Iterator<Item = &Value> {
    device["children"].as_array().into_iter().flatten()
}

fn holds_the_system(device: &Value) -> bool {
    mounts(device).any(|m| m == "/") || children(device).any(holds_the_system)
}

fn gather(device: &Value, model: &str, found: &mut Vec<Drive>) {
    let model = device["model"].as_str().unwrap_or(model).trim();
    let usable = KINDS.contains(&device["fstype"].as_str().unwrap_or(""))
        && number(&device["size"]).is_some_and(|size| size >= SMALLEST)
        && !mounts(device).any(|m| m == "[SWAP]" || m.starts_with("/boot"));
    if let (true, Some(uuid), Some(path)) = (usable, device["uuid"].as_str(), device["path"].as_str()) {
        let name = [device["label"].as_str().unwrap_or("").trim(), model, "Drive"].into_iter().find(|n| !n.is_empty()).unwrap_or("Drive");
        let mounted = mounts(device).next().map(PathBuf::from);
        found.push(Drive {
            uuid: uuid.into(),
            name: name.into(),
            device: path.into(),
            size: number(&device["size"]).unwrap_or(0),
            free: mounted.as_ref().and_then(|_| number(&device["fsavail"])),
            mounted,
        });
    }
    for child in children(device) {
        gather(child, model, found);
    }
}

/// From `lsblk --json --bytes`
pub fn drives_in(json: &str) -> Vec<Drive> {
    let read: Value = serde_json::from_str(json).unwrap_or(Value::Null);
    let mut found = Vec::new();
    for disk in read["blockdevices"].as_array().into_iter().flatten() {
        if !holds_the_system(disk) && !matches!(disk["type"].as_str(), Some("loop" | "rom")) {
            gather(disk, "", &mut found);
        }
    }
    found
}

pub fn list() -> Vec<Drive> {
    Command::new("lsblk")
        .args(["--json", "--bytes", "-o", "PATH,TYPE,FSTYPE,LABEL,UUID,MODEL,SIZE,FSAVAIL,MOUNTPOINTS"])
        .output()
        .map(|out| drives_in(&String::from_utf8_lossy(&out.stdout)))
        .unwrap_or_default()
}

fn udisks(what: &str, device: &str, ask: bool) -> bool {
    let mut command = Command::new("udisksctl");
    command.args([what, "-b", device]);
    if !ask {
        command.arg("--no-user-interaction");
    }
    command.output().is_ok_and(|out| out.status.success())
}

/// Opens a drive that is plugged in but not yet mounted, as Dolphin would. `ask`
/// lets the desktop ask for a password, which only a person at it can answer
pub fn mount(device: &str, ask: bool) -> bool {
    udisks("mount", device, ask)
}

/// Never asks, and does nothing to a drive something else is using
pub fn unmount(device: &str) {
    udisks("unmount", device, false);
}

#[cfg(test)]
mod tests {
    use super::*;

    const LSBLK: &str = r#"{"blockdevices": [
      {"path":"/dev/loop0","type":"loop","fstype":"ext4","uuid":"l","size":9000000000,"mountpoints":["/snap/x"]},
      {"path":"/dev/sda","type":"disk","model":"Inside","size":500000000000,"mountpoints":[null],"children":[
        {"path":"/dev/sda1","type":"part","fstype":"vfat","uuid":"e","size":500000000,"mountpoints":["/boot/efi"]},
        {"path":"/dev/sda2","type":"part","fstype":"crypto_LUKS","uuid":"c","size":400000000000,"mountpoints":[null],"children":[
          {"path":"/dev/mapper/root","type":"crypt","fstype":"btrfs","uuid":"r","size":400000000000,"mountpoints":["/home","/"]}]},
        {"path":"/dev/sda3","type":"part","fstype":"ext4","uuid":"same-disk","size":90000000000,"mountpoints":[null]}]},
      {"path":"/dev/sdb","type":"disk","model":"SanDisk Ultra ","size":64000000000,"mountpoints":[null],"children":[
        {"path":"/dev/sdb1","type":"part","fstype":"exfat","label":"","uuid":"U1","size":"63000000000","fsavail":"41000000000","mountpoints":["/media/a/U1"]}]},
      {"path":"/dev/sdc","type":"disk","fstype":"ext4","label":"Photos","uuid":"U2","size":1000000000000,"mountpoints":[null]},
      {"path":"/dev/sdd","type":"disk","fstype":"iso9660","uuid":"stick","size":8000000000,"mountpoints":["/cdrom"]},
      {"path":"/dev/sde","type":"disk","fstype":"vfat","uuid":"tiny","size":500000000,"mountpoints":[null]}
    ]}"#;

    #[test]
    fn offers_other_drives_and_never_the_systems_own() {
        let found = drives_in(LSBLK);
        assert_eq!(found.iter().map(|d| (d.uuid.as_str(), d.name.as_str())).collect::<Vec<_>>(), [("U1", "SanDisk Ultra"), ("U2", "Photos")]);
        assert_eq!((found[0].free, found[0].mounted.as_deref()), (Some(41_000_000_000), Some(std::path::Path::new("/media/a/U1"))));
        assert_eq!((found[1].free, found[1].mounted.as_ref()), (None, None));
        assert!(drives_in("not json").is_empty());
    }
}
