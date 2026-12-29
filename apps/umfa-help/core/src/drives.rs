//! A USB drive that does not show: is it seen, is there anything readable on it,
//! is it open. Drive names are shown on the screen only.

use crate::{line, open, run_all, Check};
use serde_json::Value;
use std::time::Duration;
use umfa_quick::ask;

type Finding = crate::Finding<Fix>;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Drive {
    /// The part to open, such as "/dev/sdb1"
    pub device: String,
    pub label: String,
    pub size: u64,
    /// What is on it, such as "ntfs"; empty when nothing readable is
    pub filesystem: String,
    pub mounted: Option<String>,
    pub read_only: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Drives {
    pub drives: Vec<Drive>,
    /// A storage device is in a socket but the system made no drive of it
    pub unseen: bool,
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or("")
}

fn mounts(part: &Value) -> impl Iterator<Item = &str> {
    part["mountpoints"].as_array().into_iter().flatten().filter_map(Value::as_str)
}

/// USB drives in `lsblk`'s answer, one part of each. The drive the system runs
/// from is left out. Also whether any USB disk is listed at all
pub fn parse(lsblk: &str, live: bool) -> (Vec<Drive>, bool) {
    let Ok(answer) = serde_json::from_str::<Value>(lsblk) else { return (Vec::new(), false) };
    let disks: Vec<&Value> = answer["blockdevices"].as_array().into_iter().flatten().filter(|d| text(d, "tran") == "usb" && text(d, "type") == "disk").collect();
    let any = !disks.is_empty();
    let drives = disks
        .into_iter()
        .filter_map(|disk| {
            // The disk itself, and whatever is inside its parts
            let mut parts = vec![disk];
            let mut at = 0;
            while at < parts.len() {
                parts.extend(parts[at]["children"].as_array().into_iter().flatten());
                at += 1;
            }
            let system = parts.iter().flat_map(|p| mounts(p)).any(|m| m == "/" || m.starts_with("/run/live") || m.starts_with("/boot"));
            // The stick Umfa is being tried from does not always show where it is open
            let started_from = live && parts.iter().any(|p| text(p, "fstype") == "iso9660");
            let size = disk["size"].as_u64().unwrap_or(0);
            // An empty card reader is a disk of no size
            if system || started_from || size == 0 {
                return None;
            }
            let readable = |p: &&Value| !["", "swap", "LVM2_member", "linux_raid_member"].contains(&text(p, "fstype"));
            let largest = |p: &&&Value| p["size"].as_u64().unwrap_or(0);
            // The one already open, else the largest with something on it
            let part = parts.iter().filter(|p| readable(p)).filter(|p| mounts(p).next().is_some()).max_by_key(largest)
                .or_else(|| parts.iter().filter(|p| readable(p)).max_by_key(largest))
                .copied()
                .unwrap_or(disk);
            Some(Drive {
                device: text(part, "path").to_string(),
                label: text(part, "label").to_string(),
                size,
                filesystem: if readable(&part) { text(part, "fstype").to_string() } else { String::new() },
                mounted: mounts(part).next().map(str::to_string),
                read_only: false,
            })
        })
        .collect();
    (drives, any)
}

/// Whether `/proc/self/mounts` shows this device open for reading only
pub fn reads_only(mounts: &str, device: &str) -> bool {
    mounts.lines().any(|row| {
        let mut words = row.split(' ');
        words.next() == Some(device) && words.nth(2).is_some_and(|options| options.split(',').any(|o| o == "ro"))
    })
}

fn storage_plugged() -> bool {
    std::fs::read_dir("/sys/bus/usb/devices").into_iter().flatten().flatten().any(|d| std::fs::read_to_string(d.path().join("bInterfaceClass")).is_ok_and(|c| c.trim() == "08"))
}

pub fn read() -> Drives {
    let listed = ask("lsblk", &["-J", "-b", "-o", "PATH,TYPE,TRAN,FSTYPE,LABEL,SIZE,MOUNTPOINTS"]).unwrap_or_default();
    let (mut drives, any) = parse(&listed, crate::space::live());
    let held = std::fs::read_to_string("/proc/self/mounts").unwrap_or_default();
    drives.iter_mut().for_each(|d| d.read_only = d.mounted.is_some() && reads_only(&held, &d.device));
    Drives { drives, unseen: !any && storage_plugged() }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    Mount(String),
    Unmount(String),
    /// Show a folder in Files; empty for Files itself
    Show(String),
}

impl Fix {
    pub fn commands(&self) -> Vec<Vec<String>> {
        match self {
            Fix::Mount(device) => vec![line(&["udisksctl", "mount", "--no-user-interaction", "-b", device])],
            Fix::Unmount(device) => vec![line(&["udisksctl", "unmount", "--no-user-interaction", "-b", device])],
            Fix::Show(_) => Vec::new(),
        }
    }
}

const COMPUTER: usize = 1;
const CONTENTS: usize = 2;
const FILES: usize = 3;

fn way(at: Option<(usize, &str, &str)>) -> Vec<Value> {
    crate::way(&[("drive", "Drive", "Plugged in"), ("computer", "This computer", "Sees it"), ("box", "Contents", "Readable"), ("folder", "Files", "Open")], at)
}

fn size(bytes: u64) -> String {
    match bytes {
        b if b >= 1_000_000_000_000 => format!("{:.1} TB", b as f64 / 1e12),
        b if b >= 1_000_000_000 => format!("{} GB", (b + 500_000_000) / 1_000_000_000),
        b => format!("{} MB", (b + 500_000) / 1_000_000),
    }
}

fn called(drive: &Drive) -> String {
    match drive.label.as_str() {
        "" => format!("The {} drive", size(drive.size)),
        label => format!("\"{label}\" ({})", size(drive.size)),
    }
}

pub fn diagnose(now: &Drives) -> Finding {
    let locked = |d: &&Drive| d.filesystem == "crypto_LUKS" || d.filesystem == "BitLocker";
    if let Some(drive) = now.drives.iter().find(|d| d.mounted.is_none() && !d.filesystem.is_empty() && !locked(d)) {
        let detail = match drive.filesystem.as_str() {
            "ntfs" => "If this does not work, plug it into a Windows computer and eject it there properly.",
            _ => "Umfa can open it.",
        };
        return Finding::wrong("A drive is not open", &format!("{} is plugged in but not open.", called(drive)), detail, way(Some((FILES, "Files", "Not open"))))
            .with("Open it", Fix::Mount(drive.device.clone()));
    }
    if let Some(drive) = now.drives.iter().find(|d| d.mounted.is_none() && locked(d)) {
        return Finding::wrong("A drive is locked", &format!("{} needs its password.", called(drive)), "", way(Some((CONTENTS, "Contents", "Locked"))))
            .steps(&["Open Files and click the drive on the left.", "Type the password it was locked with."]).with("Open Files", Fix::Show(String::new()));
    }
    if let Some(drive) = now.drives.iter().find(|d| d.read_only) {
        let detail = if drive.filesystem == "ntfs" { "Windows did not close it properly. Plug it into Windows, eject it there, then bring it back." }
                     else { "It may have a lock switch on its side. If not, the drive may be failing: copy your files off it." };
        return Finding::wrong("A drive can only be read", &format!("{} opens, but nothing can be saved to it.", called(drive)), detail, way(Some((FILES, "Files", "Read only"))))
            .with("Show in Files", Fix::Show(drive.mounted.clone().unwrap_or_default())).maybe();
    }
    if let Some(drive) = now.drives.iter().find(|d| d.filesystem.is_empty()) {
        return Finding::wrong("A drive has nothing readable on it", &format!("{} is seen, but Umfa cannot read it.", called(drive)), "If it holds files you need, do not format it: ask someone to help recover them.",
                              way(Some((CONTENTS, "Contents", "Not readable"))))
            .steps(&["Try it in the computer it was last used in.", "If it is new or you do not need what is on it, format it."]);
    }
    if let Some(drive) = now.drives.first() {
        return Finding::fine("The drive is working", &format!("{} is open.", called(drive)), "Eject it in Files before pulling it out.", way(None))
            .with("Show in Files", Fix::Show(drive.mounted.clone().unwrap_or_default()));
    }
    if now.unseen {
        return Finding::wrong("A drive did not start", "Something is plugged in, but it is not answering.", "Umfa cannot fix this from here. Try these:", way(Some((COMPUTER, "This computer", "Not answering"))))
            .steps(&["Unplug it, wait a few seconds, and plug it into another socket.", "Try another cable.", "Try it on another computer. It may be broken."]);
    }
    Finding::absent("No USB drive is seen", "Nothing that stores files is plugged in.", "If one is: try another socket, straight into the computer, and another cable.")
}

pub fn sample(which: &str) -> Option<Drives> {
    let drive = Drive { device: "/dev/sdz1".into(), label: "Photos".into(), size: 32_000_000_000, filesystem: "vfat".into(), mounted: Some("/media/you/Photos".into()), read_only: false };
    let with = |drive: Drive| Drives { drives: vec![drive], unseen: false };
    Some(match which {
        "no-drive" => Drives::default(),
        "drive-unseen" => Drives { unseen: true, ..Drives::default() },
        "unopened" => with(Drive { mounted: None, ..drive }),
        "locked" => with(Drive { mounted: None, filesystem: "crypto_LUKS".into(), label: String::new(), ..drive }),
        "blank-drive" => with(Drive { mounted: None, filesystem: String::new(), label: String::new(), ..drive }),
        "read-only" => with(Drive { filesystem: "ntfs".into(), read_only: true, ..drive }),
        "drive-ok" => with(drive),
        _ => return None,
    })
}

pub struct Checks;

impl Check for Checks {
    type State = Drives;
    type Fix = Fix;

    fn sample(which: &str) -> Option<Drives> {
        sample(which)
    }

    fn well() -> Drives {
        sample("drive-ok").unwrap_or_default()
    }

    fn read() -> Drives {
        read()
    }

    fn diagnose(now: &Drives) -> Finding {
        diagnose(now)
    }

    fn run(fix: &Fix) -> bool {
        if let Fix::Show(folder) = fix {
            return if folder.is_empty() { open(&["dolphin"]) } else { open(&["dolphin", folder]) };
        }
        let done = run_all(&fix.commands(), Duration::from_secs(60));
        std::thread::sleep(Duration::from_millis(700));
        done
    }

    fn undone(fix: &Fix, _: &Drives) -> Option<Fix> {
        match fix {
            Fix::Mount(device) => Some(Fix::Unmount(device.clone())),
            _ => None,
        }
    }

    fn pretend(now: &mut Drives, fix: &Fix) {
        for drive in &mut now.drives {
            match fix {
                Fix::Mount(_) => drive.mounted = Some("/media/you/Photos".into()),
                Fix::Unmount(_) => drive.mounted = None,
                Fix::Show(_) => {}
            }
        }
    }

    fn opens(fix: &Fix) -> bool {
        matches!(fix, Fix::Show(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_out_the_systems_own_drive() {
        let lsblk = r#"{"blockdevices":[
            {"path":"/dev/sda","type":"disk","tran":"usb","size":16000000000,"fstype":null,"mountpoints":[null],"children":[{"path":"/dev/sda1","type":"part","size":15000000000,"fstype":"ext4","mountpoints":["/"]}]},
            {"path":"/dev/sdb","type":"disk","tran":"usb","size":64000000000,"fstype":null,"mountpoints":[null],"children":[
                {"path":"/dev/sdb1","type":"part","size":200000000,"fstype":"vfat","mountpoints":[null]},{"path":"/dev/sdb2","type":"part","size":63000000000,"fstype":"ntfs","label":"Work","mountpoints":[null]}]},
            {"path":"/dev/sdc","type":"disk","tran":"usb","size":0,"fstype":null,"mountpoints":[null]}]}"#;
        let (drives, any) = parse(lsblk, false);
        assert!(any);
        assert_eq!(drives, [Drive { device: "/dev/sdb2".into(), label: "Work".into(), size: 64_000_000_000, filesystem: "ntfs".into(), mounted: None, read_only: false }]);
        assert!(reads_only("/dev/sdb2 /media/x fuseblk ro,nosuid 0 0\n", "/dev/sdb2") && !reads_only("/dev/sdb2 /media/x vfat rw,errors=remount-ro 0 0\n", "/dev/sdb2"));
    }

    #[test]
    fn leaves_out_the_stick_umfa_is_tried_from() {
        let lsblk = r#"{"blockdevices":[
            {"path":"/dev/sda","type":"disk","tran":"usb","size":31000000000,"fstype":"iso9660","label":"Umfa 0.1","mountpoints":[null],"children":[
                {"path":"/dev/sda1","type":"part","size":4500000000,"fstype":"iso9660","mountpoints":[null]},{"path":"/dev/sda2","type":"part","size":3400000,"fstype":"vfat","mountpoints":[null]}]}]}"#;
        assert!(parse(lsblk, true).0.is_empty());
        assert_eq!(parse(lsblk, false).0.len(), 1);
    }

    #[test]
    fn opens_before_anything_else() {
        let found = |which: &str| diagnose(&sample(which).unwrap());
        assert_eq!(found("unopened").action.map(|a| a.1), Some(Fix::Mount("/dev/sdz1".into())));
        assert!(found("no-drive").absent && found("drive-ok").fine && !found("read-only").certain);
        assert_eq!(found("blank-drive").action, None);
        // The drive's own name is not in what goes into the report
        assert!(!found("unopened").title.contains("Photos"));
    }
}
