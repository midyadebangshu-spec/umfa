//! Bluetooth: is there any, is it on, and are the person's devices connected.
//! Device names are shown on the screen only; they stay out of titles and stop
//! names, which go into the report.

use crate::space::HELPER;
use crate::{line, run_all, settings, Check};
use serde_json::Value;
use std::time::Duration;
use umfa_quick::ask;

type Finding = crate::Finding<Fix>;

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub address: String,
    pub name: String,
    pub connected: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Bluetooth {
    /// The adapter's name, "hci0"; none when the computer has no Bluetooth
    pub adapter: Option<String>,
    /// Switched off by a key or switch on the computer
    pub switch_off: bool,
    pub blocked: bool,
    pub service: bool,
    pub on: bool,
    /// Paired devices
    pub devices: Vec<Device>,
}

/// Whether Bluetooth is blocked in software, and by a switch, from `rfkill`
pub fn blocks(rows: &str) -> (bool, bool) {
    let ours: Vec<Vec<&str>> = rows.lines().map(|r| r.split_whitespace().collect()).filter(|w: &Vec<&str>| w.first() == Some(&"bluetooth")).collect();
    (ours.iter().any(|w| w.get(1) == Some(&"blocked")), ours.iter().any(|w| w.get(2) == Some(&"blocked")))
}

/// Paired devices in what BlueZ says it has
pub fn paired(objects: &str) -> Vec<Device> {
    let Ok(answer) = serde_json::from_str::<Value>(objects) else { return Vec::new() };
    let mut devices: Vec<Device> = answer["data"][0]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(_, object)| {
            let device = &object["org.bluez.Device1"];
            if device["Paired"]["data"] != true {
                return None;
            }
            let address = device["Address"]["data"].as_str()?.to_string();
            let name = device["Alias"]["data"].as_str().unwrap_or(&address).to_string();
            Some(Device { address, name, connected: device["Connected"]["data"] == true })
        })
        .collect();
    devices.sort_by(|a, b| a.name.cmp(&b.name));
    devices
}

fn adapter() -> Option<String> {
    let mut names: Vec<String> = std::fs::read_dir("/sys/class/bluetooth")
        .ok()?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.starts_with("hci") && !n.contains(':'))
        .collect();
    names.sort();
    names.into_iter().next()
}

pub fn read() -> Bluetooth {
    let (blocked, switch_off) = blocks(&ask("rfkill", &["-n", "--output", "TYPE,SOFT,HARD"]).unwrap_or_default());
    let mut now = Bluetooth { adapter: adapter(), blocked, switch_off, ..Bluetooth::default() };
    let Some(adapter) = now.adapter.clone() else { return now };
    // Not asked over the bus first: asking would start the service and hide that it had stopped
    now.service = ask("systemctl", &["is-active", "bluetooth.service"]).is_some_and(|s| s.trim() == "active");
    if now.service {
        let path = format!("/org/bluez/{adapter}");
        now.on = ask("busctl", &["--system", "--timeout=2", "get-property", "org.bluez", &path, "org.bluez.Adapter1", "Powered"]).is_some_and(|p| p.trim() == "b true");
        let objects = ask("busctl", &["--system", "--timeout=2", "--json=short", "call", "org.bluez", "/", "org.freedesktop.DBus.ObjectManager", "GetManagedObjects"]);
        now.devices = objects.as_deref().map(paired).unwrap_or_default();
    }
    now
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    Start,
    Unblock,
    Block,
    On(String),
    Off(String),
    Connect(String),
    Disconnect(String),
    /// KDE's Bluetooth page, to pair a device
    Pair,
}

impl Fix {
    pub fn commands(&self) -> Vec<Vec<String>> {
        let power = |adapter: &str, on: &str| line(&["busctl", "--system", "--timeout=5", "set-property", "org.bluez", &format!("/org/bluez/{adapter}"), "org.bluez.Adapter1", "Powered", "b", on]);
        match self {
            Fix::Start => vec![line(&["pkexec", HELPER, "start-bluetooth"])],
            Fix::Unblock => vec![line(&["rfkill", "unblock", "bluetooth"])],
            Fix::Block => vec![line(&["rfkill", "block", "bluetooth"])],
            Fix::On(adapter) => vec![power(adapter, "true")],
            Fix::Off(adapter) => vec![power(adapter, "false")],
            Fix::Connect(address) => vec![line(&["bluetoothctl", "--timeout", "20", "connect", address])],
            Fix::Disconnect(address) => vec![line(&["bluetoothctl", "--timeout", "10", "disconnect", address])],
            Fix::Pair => Vec::new(),
        }
    }
}

const ADAPTER: usize = 1;
const ON: usize = 2;
const DEVICE: usize = 3;

fn way(at: Option<(usize, &str, &str)>) -> Vec<Value> {
    crate::way(&[("computer", "This computer", "Fine"), ("bluetooth", "Bluetooth", "Working"), ("power", "Switched on", "Yes"), ("headphones", "Device", "Connected")], at)
}

pub fn diagnose(now: &Bluetooth) -> Finding {
    if now.switch_off {
        return Finding::wrong("Bluetooth is switched off", "A key or switch on your computer has turned it off.", "Umfa cannot press it for you.", way(Some((ON, "Switched on", "Switched off"))))
            .steps(&["Find the wireless or aeroplane key, often on the top row of the keyboard, and press it.", "Check again."]);
    }
    let Some(adapter) = &now.adapter else {
        return Finding::absent("This computer has no Bluetooth", "Umfa cannot see any Bluetooth hardware.", "A small Bluetooth stick in a USB socket adds it. Some laptops switch it off with a key.");
    };
    if now.blocked {
        return Finding::wrong("Bluetooth is turned off", "Wireless devices cannot connect.", "Umfa can turn it on.", way(Some((ON, "Switched on", "Off")))).with("Turn Bluetooth on", Fix::Unblock);
    }
    if !now.service {
        return Finding::wrong("Bluetooth has stopped", "The part of the system that runs it is not working.", "Starting it asks for your password.", way(Some((ADAPTER, "Bluetooth", "Stopped"))))
            .with("Start Bluetooth", Fix::Start);
    }
    if !now.on {
        return Finding::wrong("Bluetooth is turned off", "Wireless devices cannot connect.", "Umfa can turn it on.", way(Some((ON, "Switched on", "Off")))).with("Turn Bluetooth on", Fix::On(adapter.clone()));
    }
    let connected: Vec<&str> = now.devices.iter().filter(|d| d.connected).map(|d| d.name.as_str()).collect();
    if !connected.is_empty() {
        return Finding::fine("Bluetooth is working", &format!("Connected: {}.", connected.join(", ")), "Headphones connected but silent? The Sound page sends sound to them.", way(None))
            .with("Add a device", Fix::Pair);
    }
    if let Some(device) = now.devices.first() {
        return Finding::wrong("A Bluetooth device is not connected", &format!("\"{}\" is paired but not connected.", device.name), "Switch it on and keep it close first. Not using it now? Then nothing is wrong.",
                              way(Some((DEVICE, "Device", "Not connected")))).with("Connect it", Fix::Connect(device.address.clone())).maybe();
    }
    Finding::fine("Bluetooth is on", "No device is paired yet.", "Switch your device on, hold its pairing button, then add it.", way(None)).with("Add a device", Fix::Pair)
}

pub fn sample(which: &str) -> Option<Bluetooth> {
    let device = |connected| Device { address: "00:00:00:00:00:00".into(), name: "Headphones".into(), connected };
    let fine = Bluetooth { adapter: Some("hci0".into()), service: true, on: true, devices: vec![device(true)], ..Bluetooth::default() };
    Some(match which {
        "no-bluetooth" => Bluetooth::default(),
        "bt-off" => Bluetooth { on: false, ..fine },
        "bt-switch" => Bluetooth { switch_off: true, on: false, ..fine },
        "bt-stopped" => Bluetooth { service: false, on: false, devices: Vec::new(), ..fine },
        "bt-away" => Bluetooth { devices: vec![device(false)], ..fine },
        "bt-ok" => fine,
        _ => return None,
    })
}

pub struct Checks;

impl Check for Checks {
    type State = Bluetooth;
    type Fix = Fix;

    fn sample(which: &str) -> Option<Bluetooth> {
        sample(which)
    }

    fn well() -> Bluetooth {
        sample("bt-ok").unwrap_or_default()
    }

    fn read() -> Bluetooth {
        read()
    }

    fn diagnose(now: &Bluetooth) -> Finding {
        diagnose(now)
    }

    fn run(fix: &Fix) -> bool {
        if *fix == Fix::Pair {
            return settings("kcm_bluetooth");
        }
        let done = run_all(&fix.commands(), Duration::from_secs(120));
        std::thread::sleep(Duration::from_millis(1500));
        done
    }

    fn undone(fix: &Fix, _: &Bluetooth) -> Option<Fix> {
        match fix {
            Fix::Unblock => Some(Fix::Block),
            Fix::On(adapter) => Some(Fix::Off(adapter.clone())),
            Fix::Connect(address) => Some(Fix::Disconnect(address.clone())),
            _ => None,
        }
    }

    fn pretend(now: &mut Bluetooth, fix: &Fix) {
        let connected = |now: &mut Bluetooth, is: bool| now.devices.iter_mut().for_each(|d| d.connected = is);
        match fix {
            Fix::Start => (now.service, now.on) = (true, true),
            Fix::Unblock => (now.blocked, now.on) = (false, true),
            Fix::Block => (now.blocked, now.on) = (true, false),
            Fix::On(_) => now.on = true,
            Fix::Off(_) => now.on = false,
            Fix::Connect(_) => connected(now, true),
            Fix::Disconnect(_) => connected(now, false),
            Fix::Pair => {}
        }
    }

    fn opens(fix: &Fix) -> bool {
        *fix == Fix::Pair
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_paired_devices_and_blocks() {
        let objects = r#"{"data":[{"/org/bluez/hci0/a":{"org.bluez.Device1":{"Paired":{"data":true},"Address":{"data":"AA"},"Alias":{"data":"Mouse"},"Connected":{"data":false}}},
            "/org/bluez/hci0/b":{"org.bluez.Device1":{"Paired":{"data":false},"Address":{"data":"BB"}}}}]}"#;
        assert_eq!(paired(objects), [Device { address: "AA".into(), name: "Mouse".into(), connected: false }]);
        assert_eq!(blocks("wlan unblocked unblocked\nbluetooth blocked unblocked\n"), (true, false));
    }

    #[test]
    fn offers_one_step_at_a_time() {
        let action = |which: &str| diagnose(&sample(which).unwrap()).action.map(|a| a.1);
        assert_eq!(action("bt-off"), Some(Fix::On("hci0".into())));
        assert_eq!(action("bt-stopped"), Some(Fix::Start));
        assert_eq!(action("bt-away"), Some(Fix::Connect("00:00:00:00:00:00".into())));
        assert_eq!(action("bt-switch"), None);
        assert!(diagnose(&sample("no-bluetooth").unwrap()).absent);
        assert!(diagnose(&sample("bt-ok").unwrap()).fine);
    }
}
