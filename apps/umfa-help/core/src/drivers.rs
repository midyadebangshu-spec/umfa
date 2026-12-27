//! A missing driver: what Ubuntu recommends and is not installed, and hardware
//! with nothing driving it. Installing is left to Ubuntu's own tool.

use crate::space::HELPER;
use crate::{finish, line, run_all, Check};
use serde_json::Value;
use std::time::Duration;
use umfa_quick::ask;

type Finding = crate::Finding<Fix>;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Wanted {
    pub device: String,
    pub package: String,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Drivers {
    /// Ubuntu's tool could be asked
    pub known: bool,
    /// Recommended and not installed
    pub wanted: Vec<Wanted>,
    /// Kinds of hardware with no driver at all: "Wi-Fi", "Graphics"
    pub idle: Vec<&'static str>,
}

/// The recommended package of each device in `ubuntu-drivers devices`
pub fn recommended(said: &str) -> Vec<Wanted> {
    let mut found = Vec::new();
    let mut device = String::new();
    for row in said.lines() {
        let Some((key, rest)) = row.split_once(':') else {
            if row.starts_with("==") {
                device.clear();
            }
            continue;
        };
        match key.trim() {
            "model" => device = rest.trim().to_string(),
            "driver" if rest.trim().ends_with("recommended") => {
                if let Some(package) = rest.split_whitespace().next() {
                    found.push(Wanted { device: device.clone(), package: package.to_string() });
                }
            }
            _ => {}
        }
    }
    found
}

/// The kind of a PCI device worth telling about, from its class number
pub fn kind(class: &str) -> Option<&'static str> {
    match class.get(..6)? {
        "0x0280" => Some("Wi-Fi"),
        "0x0200" => Some("Network"),
        "0x0401" | "0x0403" => Some("Sound"),
        _ => class.starts_with("0x03").then_some("Graphics"),
    }
}

fn idle() -> Vec<&'static str> {
    let mut found: Vec<&'static str> = std::fs::read_dir("/sys/bus/pci/devices")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|d| !d.path().join("driver").exists())
        .filter_map(|d| kind(std::fs::read_to_string(d.path().join("class")).ok()?.trim()))
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}

pub fn read() -> Drivers {
    // It can take ten seconds and more, and prints nothing when nothing is needed
    let said = finish("ubuntu-drivers", &line(&["devices"]), Duration::from_secs(90)).filter(|done| done.0).map(|done| done.1);
    let installed = |package: &str| ask("dpkg-query", &["-W", "-f=${db:Status-Status}", package]).is_some_and(|s| s.trim() == "installed");
    let wanted = said.as_deref().map(recommended).unwrap_or_default().into_iter().filter(|w| !installed(&w.package)).collect();
    Drivers { known: said.is_some(), wanted, idle: idle() }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    Install,
}

impl Fix {
    pub fn commands(&self) -> Vec<Vec<String>> {
        vec![line(&["pkexec", HELPER, "install-drivers"])]
    }
}

const DRIVER: usize = 1;

fn way(hardware: &str, at: Option<(usize, &str, &str)>) -> Vec<Value> {
    crate::way(&[("computer", "Hardware", hardware), ("box", "Driver", "In place"), ("done", "Working", "Yes")], at)
}

pub fn diagnose(now: &Drivers) -> Finding {
    if let Some(first) = now.wanted.first() {
        let found = Finding::wrong("A driver is available", &format!("{} is recommended for {}.", first.package, if first.device.is_empty() { "your hardware" } else { &first.device }),
                                   "It is downloaded, so you need to be online. It asks for your password. Restart the computer after.", way("Found", Some((DRIVER, "Driver", "Not installed"))))
            .with("Install the driver", Fix::Install);
        // With nothing driving it, something does not work now; otherwise a free driver is standing in
        return if now.idle.is_empty() { found.maybe() } else { found };
    }
    if let Some(kind) = now.idle.first() {
        return Finding::wrong(&format!("{kind} has no driver"), "The computer has the hardware but cannot use it.", "Ubuntu has no driver to offer for it right now.",
                                   way(kind, Some((DRIVER, "Driver", "None"))))
            .steps(&["Connect to the internet, by cable or by sharing a phone's connection over USB.", "Install the latest updates, restart, and check again."]);
    }
    if !now.known {
        return Finding::absent("Drivers cannot be checked here", "Ubuntu's driver tool did not answer.", "");
    }
    Finding::fine("No driver is missing", "Your hardware has what it needs.", "", way("Found", None))
}

pub fn sample(which: &str) -> Option<Drivers> {
    let wanted = vec![Wanted { device: "Sample graphics card".into(), package: "nvidia-driver-580".into() }];
    let fine = Drivers { known: true, ..Drivers::default() };
    Some(match which {
        "driver-wanted" => Drivers { wanted, ..fine },
        "no-driver" => Drivers { idle: vec!["Wi-Fi"], ..fine },
        "drivers-ok" => fine,
        _ => return None,
    })
}

pub struct Checks;

impl Check for Checks {
    type State = Drivers;
    type Fix = Fix;

    fn sample(which: &str) -> Option<Drivers> {
        sample(which)
    }

    fn well() -> Drivers {
        sample("drivers-ok").unwrap_or_default()
    }

    fn read() -> Drivers {
        read()
    }

    fn diagnose(now: &Drivers) -> Finding {
        diagnose(now)
    }

    fn run(fix: &Fix) -> bool {
        // A large driver takes a while to come down and be built
        run_all(&fix.commands(), Duration::from_secs(60 * 60))
    }

    fn undone(_: &Fix, _: &Drivers) -> Option<Fix> {
        // Going back is Restore's job
        None
    }

    fn pretend(now: &mut Drivers, _: &Fix) {
        now.wanted.clear();
        now.idle.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_recommended_drivers() {
        let said = "== /sys/devices/pci0000:00/x ==\nmodalias : pci:v1\nvendor   : Maker\nmodel    : Card A\ndriver   : thing-580 - distro non-free recommended\ndriver   : free-thing - distro free builtin\n== /sys/y ==\nmodel : B\ndriver : other - distro free\n";
        assert_eq!(recommended(said), [Wanted { device: "Card A".into(), package: "thing-580".into() }]);
        assert_eq!((kind("0x030000"), kind("0x028000"), kind("0x060000")), (Some("Graphics"), Some("Wi-Fi"), None));
    }

    #[test]
    fn is_sure_only_when_something_is_idle() {
        assert!(!diagnose(&sample("driver-wanted").unwrap()).certain);
        assert_eq!(diagnose(&sample("no-driver").unwrap()).action, None);
        assert!(diagnose(&sample("drivers-ok").unwrap()).fine);
    }
}
