//! The drives Windows files can be on, and opening them to read.

use serde_json::Value;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone, PartialEq)]
pub struct Drive {
    /// /dev/…
    pub device: String,
    /// The drive's own name; empty where it has none
    pub label: String,
    /// What it is inside: the maker's name for the disk
    pub model: String,
    pub size: u64,
    /// Encrypted with BitLocker, so that nothing on it can be read yet
    pub locked: bool,
    /// Where it is open already
    pub mounted: Option<PathBuf>,
}

/// Windows' own repair partition, which holds nothing of anyone's
const RECOVERY: &str = "de94bba4-06d1-4d40-a16a-bfd50179d6ac";
/// Smaller ones are Windows' start-up partitions
const SMALLEST: u64 = 1_000_000_000;

fn gather(device: &Value, model: &str, found: &mut Vec<Drive>) {
    let text = |key: &str| device[key].as_str().unwrap_or("").trim().to_string();
    let model = device["model"].as_str().unwrap_or(model).trim();
    let kind = text("fstype");
    // lsblk writes numbers as numbers, older ones as text
    let size = device["size"].as_u64().or_else(|| device["size"].as_str()?.parse().ok()).unwrap_or(0);
    let locked = kind == "BitLocker";
    if (locked || kind == "ntfs") && size >= SMALLEST && !text("parttype").eq_ignore_ascii_case(RECOVERY) && text("type") != "rom" {
        let mounted = device["mountpoints"].as_array().into_iter().flatten().find_map(Value::as_str).map(PathBuf::from);
        found.push(Drive { device: text("path"), label: text("label"), model: model.into(), size, locked, mounted });
    }
    for child in device["children"].as_array().into_iter().flatten() {
        gather(child, model, found);
    }
}

/// From `lsblk --json --bytes`
pub fn drives_in(json: &str) -> Vec<Drive> {
    let read: Value = serde_json::from_str(json).unwrap_or(Value::Null);
    let mut found = Vec::new();
    for disk in read["blockdevices"].as_array().into_iter().flatten() {
        gather(disk, "", &mut found);
    }
    found
}

pub fn list() -> Vec<Drive> {
    Command::new("lsblk")
        .args(["--json", "--bytes", "-o", "PATH,TYPE,FSTYPE,LABEL,MODEL,SIZE,PARTTYPE,MOUNTPOINTS"])
        .output()
        .map(|out| drives_in(&String::from_utf8_lossy(&out.stdout)))
        .unwrap_or_default()
}

/// Opens a drive read-only and says where. The desktop asks for a password where
/// one is needed
pub fn mount(device: &str) -> Option<PathBuf> {
    let out = Command::new("udisksctl").args(["mount", "-b", device, "-o", "ro"]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    list().into_iter().find(|d| d.device == device)?.mounted
}

/// Never asks, and does nothing to a drive something else is using
pub fn unmount(device: &str) {
    let _ = Command::new("udisksctl").args(["unmount", "-b", device, "--no-user-interaction"]).output();
}

#[cfg(test)]
mod tests {
    use super::*;

    const LSBLK: &str = r#"{"blockdevices": [
      {"path":"/dev/loop0","type":"loop","fstype":"squashfs","size":90000000,"mountpoints":["/snap/x"]},
      {"path":"/dev/nvme0n1","type":"disk","model":"Inside ","size":500000000000,"mountpoints":[null],"children":[
        {"path":"/dev/nvme0n1p1","type":"part","fstype":"vfat","size":500000000,"mountpoints":["/boot/efi"]},
        {"path":"/dev/nvme0n1p3","type":"part","fstype":"ntfs","label":"Windows","size":200000000000,"mountpoints":[null]},
        {"path":"/dev/nvme0n1p4","type":"part","fstype":"ntfs","label":"WinRE","size":15000000000,"parttype":"DE94BBA4-06D1-4D40-A16A-BFD50179D6AC","mountpoints":[null]},
        {"path":"/dev/nvme0n1p5","type":"part","fstype":"ntfs","size":500000000,"mountpoints":[null]},
        {"path":"/dev/nvme0n1p6","type":"part","fstype":"ext4","size":200000000000,"mountpoints":["/"]}]},
      {"path":"/dev/sdb","type":"disk","model":"Old","size":64000000000,"mountpoints":[null],"children":[
        {"path":"/dev/sdb1","type":"part","fstype":"BitLocker","size":"63000000000","mountpoints":[null]}]},
      {"path":"/dev/sdc","type":"disk","fstype":"ntfs","label":"Data","size":1000000000000,"mountpoints":["/media/a/Data"]}
    ]}"#;

    #[test]
    fn finds_windows_drives_and_not_its_own_partitions() {
        let found = drives_in(LSBLK);
        let named: Vec<_> = found.iter().map(|d| (d.device.as_str(), d.label.as_str(), d.model.as_str(), d.locked)).collect();
        assert_eq!(named, [("/dev/nvme0n1p3", "Windows", "Inside", false), ("/dev/sdb1", "", "Old", true), ("/dev/sdc", "Data", "", false)]);
        assert_eq!(found[2].mounted.as_deref(), Some(std::path::Path::new("/media/a/Data")));
        assert!(drives_in("not json").is_empty());
    }
}
