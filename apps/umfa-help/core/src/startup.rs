//! How the computer starts. On an installed system: whether an earlier day and
//! the memory test are in the boot menu. From the Umfa USB stick: putting the
//! boot menu back, as after Windows has replaced it.

use crate::space::HELPER;
use crate::{finish, line, open, run_all, stop, Check};
use serde_json::Value;
use std::path::Path;
use std::time::Duration;
use umfa_restore_core::setup;

type Finding = crate::Finding<Fix>;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Days {
    Ready,
    /// The disk allows it, but the menu was written without it
    Missing,
    /// Not laid out as Umfa lays it out
    #[default]
    NoLayout,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Memory {
    Ready,
    /// The test is not signed, so the computer will not start it
    SecureBoot,
    #[default]
    Missing,
}

/// The installed system, looked for from the USB stick
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Disk {
    #[default]
    None,
    Found(String),
    Locked,
    Several,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Startup {
    /// Running from the USB stick
    pub live: bool,
    pub days: Days,
    pub memory: Memory,
    pub disk: Disk,
    pub repaired: bool,
}

fn walk(node: &Value, systems: &mut Vec<(String, String)>, locked: &mut bool) {
    let text = |key: &str| node[key].as_str().unwrap_or("").to_string();
    let children = node["children"].as_array();
    match text("fstype").as_str() {
        "btrfs" => systems.push((text("uuid"), text("path"))),
        "crypto_LUKS" if children.map_or(true, |c| c.is_empty()) => *locked = true,
        _ => {}
    }
    children.into_iter().flatten().for_each(|child| walk(child, systems, locked));
}

/// The system that could be Umfa's, from `lsblk --json -o PATH,FSTYPE,UUID`
pub fn disks(json: &str) -> Disk {
    let read: Value = serde_json::from_str(json).unwrap_or_default();
    let (mut systems, mut locked) = (Vec::new(), false);
    read["blockdevices"].as_array().into_iter().flatten().for_each(|node| walk(node, &mut systems, &mut locked));
    // One file system over two disks is listed twice
    systems.sort();
    systems.dedup_by(|a, b| a.0 == b.0);
    match systems.len() {
        0 if locked => Disk::Locked,
        0 => Disk::None,
        1 => Disk::Found(systems.remove(0).1),
        _ => Disk::Several,
    }
}

/// The partitions to mount inside the installed system before GRUB is put back
pub fn mounts(fstab: &str) -> Vec<(String, &'static str)> {
    ["/boot", "/boot/efi"].into_iter().filter_map(|at| Some((setup::listed_at(fstab, at)?.0, at))).collect()
}

/// The command that installs GRUB again, run inside the installed system.
/// `folders` are those in the EFI partition that hold a GRUB; `disk` is where
/// an older computer (no EFI) starts from
pub fn reinstall(fstab: &str, folders: &[String], uefi: bool, disk: Option<&str>) -> Result<Vec<String>, &'static str> {
    if setup::listed_at(fstab, "/boot/efi").is_some() {
        if !uefi {
            return Err("Start the USB stick in UEFI mode, as this system was installed");
        }
        // Debian's signed GRUB looks for its menu under "debian"
        let name = folders.iter().find(|f| f.eq_ignore_ascii_case("debian")).or_else(|| folders.iter().find(|f| !f.eq_ignore_ascii_case("boot")));
        let name = name.map_or("debian", String::as_str);
        return Ok(line(&["grub-install", "--target=x86_64-efi", "--efi-directory=/boot/efi", &format!("--bootloader-id={name}")]));
    }
    let disk = disk.ok_or("The disk the computer starts from could not be told")?;
    Ok(line(&["grub-install", "--target=i386-pc", disk]))
}

fn secure_boot() -> bool {
    std::fs::read("/sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c").is_ok_and(|bytes| bytes.last() == Some(&1))
}

pub fn read() -> Startup {
    let live = Path::new("/run/live/medium").exists();
    if live {
        let listed = finish("lsblk", &line(&["--json", "-o", "PATH,FSTYPE,UUID"]), Duration::from_secs(20)).map(|done| done.1).unwrap_or_default();
        return Startup { live, disk: disks(&listed), ..Startup::default() };
    }
    let mounted = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    let ours = setup::mounted(&mounted, "/").is_some_and(|(kind, _, root)| kind == "btrfs" && root == "/@");
    let days = if !ours || !Path::new("/etc/grub.d/15_umfa_restore").exists() {
        Days::NoLayout
    } else {
        // A menu only root may read is taken to be complete
        let missing = std::fs::read_to_string("/boot/grub/grub.cfg").is_ok_and(|menu| !menu.contains("umfa-restore"));
        if missing { Days::Missing } else { Days::Ready }
    };
    let uefi = Path::new("/sys/firmware/efi").exists();
    // memtest86+ 8 has one file for both ways of starting; before it there was one each
    let old = if uefi { "/boot/memtest86+x64.efi" } else { "/boot/memtest86+x64.bin" };
    let memory = match ["/boot/mt86+x64", old].iter().any(|test| Path::new(test).exists()) {
        false => Memory::Missing,
        true if uefi && secure_boot() => Memory::SecureBoot,
        true => Memory::Ready,
    };
    Startup { live, days, memory, ..Startup::default() }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    /// From the USB stick
    Repair,
    /// On the installed system
    Menu,
    Files,
}

impl Fix {
    pub fn commands(&self) -> Vec<Vec<String>> {
        match self {
            Fix::Repair => vec![line(&["pkexec", HELPER, "repair-startup"])],
            Fix::Menu => vec![line(&["pkexec", HELPER, "update-menu"])],
            Fix::Files => vec![line(&["dolphin"])],
        }
    }
}

fn from_stick(now: &Startup) -> Finding {
    let row = |how: &str, state: &str| vec![stop("drive", "Installed system", how, state)];
    if now.repaired {
        return Finding::fine("The boot menu was repaired", "Restart the computer and take out the USB stick.", "", row("Repaired", "ok"));
    }
    match &now.disk {
        Disk::Found(at) => Finding::fine("Repair how the computer starts", "Puts the boot menu back, for example after installing Windows.",
                                         "Your files and apps are not touched.", row(&format!("Found on {at}"), "ok"))
            .with("Repair the boot menu", Fix::Repair),
        Disk::Locked => Finding::fine("The disk is locked", "Unlock it first, with its password.", "", row("Locked", "no"))
            .with("Open Files", Fix::Files)
            .steps(&["In Files, click the disk with a lock and type its password.", "Come back here and press Check again."]),
        Disk::Several => Finding::fine("More than one system was found", "Unplug the other disks, then press Check again.", "", row("More than one", "no")),
        Disk::None => Finding::absent("No installed system was found", "There is nothing to repair from here.", ""),
    }
}

pub fn diagnose(now: &Startup) -> Finding {
    if now.live {
        return from_stick(now);
    }
    let (days, days_state) = match now.days {
        Days::Ready => ("In the boot menu", "ok"),
        Days::Missing => ("Not in the boot menu", "bad"),
        Days::NoLayout => ("Needs a disk laid out by Umfa", "no"),
    };
    let (memory, memory_state) = match now.memory {
        Memory::Ready => ("In the boot menu. Let it run until it says Pass", "ok"),
        Memory::SecureBoot => ("Needs Secure Boot switched off", "no"),
        Memory::Missing => ("Not installed", "no"),
    };
    let stops = vec![stop("update", "Earlier days", days, days_state), stop("chip", "Memory test", memory, memory_state)];
    match now.days {
        Days::Missing => Finding::wrong("An earlier day cannot be chosen at startup", "The boot menu needs to be written again.", "It asks for your password.", stops)
            .with("Add it to the boot menu", Fix::Menu),
        Days::Ready => Finding::fine("If the desktop will not open", "An earlier day can be chosen as the computer starts. Your files stay.", "", stops)
            .steps(&["Restart the computer.", "In the boot menu, choose Go back to an earlier day.",
                     "If no menu appears, start from the Umfa USB stick, open Help and choose Startup."]),
        Days::NoLayout => Finding::fine("If the computer will not start", "The boot menu can be repaired from the Umfa USB stick.", "", stops)
            .steps(&["Start the computer from the Umfa USB stick.", "Open Help and choose Startup."]),
    }
}

pub fn sample(which: &str) -> Option<Startup> {
    let installed = Startup { days: Days::Ready, memory: Memory::Ready, ..Startup::default() };
    let stick = Startup { live: true, disk: Disk::Found("/dev/sda2".into()), ..Startup::default() };
    Some(match which {
        "startup-ok" => installed,
        "startup-secure" => Startup { memory: Memory::SecureBoot, ..installed },
        "startup-no-menu" => Startup { days: Days::Missing, ..installed },
        "live-found" => stick,
        "live-locked" => Startup { disk: Disk::Locked, ..stick },
        "live-none" => Startup { disk: Disk::None, ..stick },
        _ => return None,
    })
}

pub struct Checks;

impl Check for Checks {
    type State = Startup;
    type Fix = Fix;

    fn sample(which: &str) -> Option<Startup> {
        sample(which)
    }

    fn well() -> Startup {
        sample("startup-ok").unwrap_or_default()
    }

    fn read() -> Startup {
        read()
    }

    fn refresh(before: &Startup) -> Startup {
        Startup { repaired: before.repaired, ..read() }
    }

    fn diagnose(now: &Startup) -> Finding {
        diagnose(now)
    }

    fn run(fix: &Fix) -> bool {
        match fix {
            Fix::Files => open(&["dolphin"]),
            // Writing GRUB again looks at every disk, which can be slow
            _ => run_all(&fix.commands(), Duration::from_secs(10 * 60)),
        }
    }

    fn undone(_: &Fix, _: &Startup) -> Option<Fix> {
        None
    }

    fn pretend(now: &mut Startup, fix: &Fix) {
        if *fix == Fix::Menu {
            now.days = Days::Ready;
        }
    }

    fn opens(fix: &Fix) -> bool {
        *fix == Fix::Files
    }

    fn ran(now: &mut Startup, fix: &Fix) {
        now.repaired |= *fix == Fix::Repair;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_one_system_that_could_be_umfas() {
        let tree = |devices: &str| disks(&format!("{{\"blockdevices\": [{devices}]}}"));
        let stick = r#"{"path": "/dev/sdb", "fstype": "iso9660", "uuid": "s"}"#;
        let plain = r#"{"path": "/dev/sda", "fstype": null, "uuid": null, "children": [{"path": "/dev/sda2", "fstype": "btrfs", "uuid": "a"}]}"#;
        let shut = r#"{"path": "/dev/sda3", "fstype": "crypto_LUKS", "uuid": "l"}"#;
        let unlocked = r#"{"path": "/dev/sda3", "fstype": "crypto_LUKS", "uuid": "l", "children": [{"path": "/dev/mapper/luks-l", "fstype": "btrfs", "uuid": "a"}]}"#;
        assert_eq!(tree(&format!("{stick},{plain}")), Disk::Found("/dev/sda2".into()));
        assert_eq!(tree(&format!("{stick},{shut}")), Disk::Locked);
        assert_eq!(tree(unlocked), Disk::Found("/dev/mapper/luks-l".into()));
        assert_eq!(tree(&format!("{plain},{}", r#"{"path": "/dev/sdc1", "fstype": "btrfs", "uuid": "b"}"#)), Disk::Several);
        assert_eq!(tree(stick), Disk::None);
        assert_eq!(disks("nonsense"), Disk::None);
    }

    #[test]
    fn installs_grub_the_way_the_system_was_installed() {
        let uefi = "UUID=1 / btrfs subvol=/@ 0 0\nUUID=2 /boot ext4 d 0 2\nUUID=3 /boot/efi vfat d 0 1\n";
        assert_eq!(mounts(uefi), [("UUID=2".to_string(), "/boot"), ("UUID=3".to_string(), "/boot/efi")]);
        let name = |folders: &[&str]| reinstall(uefi, &line(folders), true, None).unwrap().pop().unwrap();
        assert_eq!(name(&["BOOT", "umfa", "debian"]), "--bootloader-id=debian");
        assert_eq!(name(&["Boot", "umfa"]), "--bootloader-id=umfa");
        assert_eq!(name(&[]), "--bootloader-id=debian");
        assert!(reinstall(uefi, &[], false, Some("/dev/sda")).is_err());
        let older = "UUID=1 / btrfs subvol=/@ 0 0\n";
        assert_eq!(reinstall(older, &[], true, Some("/dev/sda")).unwrap(), ["grub-install", "--target=i386-pc", "/dev/sda"]);
        assert!(reinstall(older, &[], false, None).is_err() && mounts(older).is_empty());
    }

    #[test]
    fn offers_only_what_fits_where_it_runs() {
        let action = |name: &str| diagnose(&sample(name).unwrap()).action.map(|a| a.1);
        assert_eq!(action("startup-ok"), None);
        assert_eq!(action("startup-no-menu"), Some(Fix::Menu));
        assert_eq!(action("live-found"), Some(Fix::Repair));
        assert_eq!(action("live-locked"), Some(Fix::Files));
        assert_eq!(action("live-none"), None);
        let mut done = sample("live-found").unwrap();
        Checks::ran(&mut done, &Fix::Repair);
        assert_eq!(diagnose(&done).action, None);
    }
}
