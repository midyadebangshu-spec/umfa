//! Warnings before something breaks: a failing disk, a worn battery, heat and
//! firmware updates. Reading contacts nothing; only "Look for firmware updates"
//! goes outside, to fwupd.org, when the person presses it.

use crate::{finish, line, open, run_all, Check};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;
use umfa_quick::ask;

type Finding = crate::Finding<Fix>;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Disk {
    pub name: String,
    /// It says itself that it is failing, or its last self-test found errors
    pub failing: bool,
    /// Damaged spots it has had to work around
    pub spots: u64,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Health {
    /// Only the disks that report their own health
    pub disks: Vec<Disk>,
    /// What the battery holds now, in percent of when new
    pub battery: Option<u32>,
    pub on_battery: bool,
    /// The processor's temperature, and the one above which it is too hot
    pub heat: Option<(u32, u32)>,
    /// Devices with newer firmware; None when that cannot be told
    pub firmware: Option<Vec<String>>,
    /// An update was installed here and takes effect at the next start
    pub restart: bool,
    pub power: String,
    /// The daily check is switched on
    pub daily: bool,
}

/// The disks in udisks' `GetManagedObjects`, those that report their health
pub fn disks(said: &str) -> Vec<Disk> {
    let Ok(answer) = serde_json::from_str::<Value>(said) else { return Vec::new() };
    let Some(objects) = answer["data"][0].as_object() else { return Vec::new() };
    let mut found: Vec<Disk> = objects
        .values()
        .filter_map(|object| {
            let drive = &object["org.freedesktop.UDisks2.Drive"];
            let model = drive["Model"]["data"].as_str()?.trim();
            let name = if model.is_empty() { "The disk".to_string() } else { model.replace('_', " ") };
            let selftest = |of: &Value| of["SmartSelftestStatus"]["data"].as_str().is_some_and(|s| s == "fatal" || s.starts_with("error"));
            let ata = &object["org.freedesktop.UDisks2.Drive.Ata"];
            // Never read is not the same as healthy
            if ata["SmartSupported"]["data"] == true && ata["SmartUpdated"]["data"].as_u64().unwrap_or(0) > 0 {
                let failing = ata["SmartFailing"]["data"] == true || selftest(ata);
                return Some(Disk { name, failing, spots: ata["SmartNumBadSectors"]["data"].as_i64().unwrap_or(0).max(0) as u64 });
            }
            let nvme = &object["org.freedesktop.UDisks2.NVMe.Controller"];
            if nvme["SmartUpdated"]["data"].as_u64().unwrap_or(0) > 0 {
                // "temperature" is heat, which has its own check
                let warned = nvme["SmartCriticalWarning"]["data"].as_array().is_some_and(|w| w.iter().any(|w| w != "temperature"));
                return Some(Disk { name, failing: warned || selftest(nvme), spots: 0 });
            }
            None
        })
        .collect();
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

fn number(path: &Path) -> Option<u64> {
    std::fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn text(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default().trim().to_string()
}

/// The fullest of the computer's own batteries now holds this much of new, and
/// whether it is running on one. A mouse's battery is not the computer's
fn battery(supplies: &Path) -> (Option<u32>, bool) {
    let mut worst: Option<u32> = None;
    let mut discharging = false;
    for supply in std::fs::read_dir(supplies).into_iter().flatten().flatten().map(|e| e.path()) {
        if text(&supply.join("type")) != "Battery" || text(&supply.join("scope")) == "Device" {
            continue;
        }
        discharging |= text(&supply.join("status")) == "Discharging";
        let holds = [("energy_full", "energy_full_design"), ("charge_full", "charge_full_design")]
            .iter()
            .find_map(|(full, new)| Some((number(&supply.join(full))?, number(&supply.join(new)).filter(|n| *n > 0)?)));
        if let Some((full, new)) = holds {
            let percent = (full * 100 / new).min(100) as u32;
            worst = Some(worst.map_or(percent, |w| w.min(percent)));
        }
    }
    (worst, discharging)
}

/// The processor's temperature and limit, in degrees
fn heat(monitors: &Path) -> Option<(u32, u32)> {
    let mut hottest: Option<(u64, u64)> = None;
    for monitor in std::fs::read_dir(monitors).into_iter().flatten().flatten().map(|e| e.path()) {
        if !["coretemp", "k10temp", "zenpower", "cpu_thermal"].contains(&text(&monitor.join("name")).as_str()) {
            continue;
        }
        for sensor in 1..=64 {
            let Some(now) = number(&monitor.join(format!("temp{sensor}_input"))) else { continue };
            let limit = number(&monitor.join(format!("temp{sensor}_crit"))).map_or(90_000, |crit| (crit.saturating_sub(10_000)).min(90_000));
            if hottest.is_none_or(|h| now > h.0) {
                hottest = Some((now, limit));
            }
        }
    }
    hottest.map(|(now, limit)| ((now / 1000) as u32, (limit / 1000) as u32))
}

/// Devices with an update in `fwupdmgr get-updates --json`
pub fn updates(said: &str) -> Option<Vec<String>> {
    let answer: Value = serde_json::from_str(&said[said.find('{')?..]).ok()?;
    let devices = answer["Devices"].as_array()?;
    Some(
        devices
            .iter()
            .filter(|d| d["Releases"].as_array().is_some_and(|r| !r.is_empty()))
            .map(|d| d["Name"].as_str().unwrap_or("A device").to_string())
            .collect(),
    )
}

/// Flags that keep fwupdmgr from asking questions, fetching or reporting anything
const QUIET: [&str; 2] = ["--no-unreported-check", "--no-metadata-check"];

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}

fn folder_of(variable: &str, usual: &str) -> PathBuf {
    std::env::var_os(variable).map(PathBuf::from).unwrap_or_else(|| home().join(usual)).join("umfa-help")
}

/// There is a file here when the person has switched the daily check off
fn off_switch() -> PathBuf {
    folder_of("XDG_CONFIG_HOME", ".config").join("no-daily-check")
}

pub fn read() -> Health {
    let objects = ask("busctl", &["--system", "--timeout=5", "--json=short", "call", "org.freedesktop.UDisks2", "/org/freedesktop/UDisks2", "org.freedesktop.DBus.ObjectManager", "GetManagedObjects"]);
    let (battery, on_battery) = battery(Path::new("/sys/class/power_supply"));
    // Twice, so that one busy instant is not called overheating
    let monitors = Path::new("/sys/class/hwmon");
    let first = heat(monitors);
    std::thread::sleep(Duration::from_millis(1000));
    let heat = first.into_iter().chain(heat(monitors)).min_by_key(|h| h.0);
    let words: Vec<String> = line(&["get-updates", "--json"]).into_iter().chain(line(&QUIET)).collect();
    let firmware = finish("fwupdmgr", &words, Duration::from_secs(60)).and_then(|done| updates(&done.1));
    let power = ask("powerprofilesctl", &["get"]).map(|p| p.trim().to_string()).unwrap_or_default();
    Health {
        disks: objects.as_deref().map(disks).unwrap_or_default(),
        battery,
        on_battery,
        heat,
        firmware,
        restart: false,
        power,
        daily: !off_switch().exists(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    /// Open Backup
    Backup,
    Power(String),
    /// Install the firmware updates
    Install,
    /// Ask fwupd.org what is new
    Look,
}

impl Fix {
    pub fn commands(&self) -> Vec<Vec<String>> {
        let fwupd = |words: &[&str]| line(words).into_iter().chain(line(&QUIET)).collect::<Vec<String>>();
        match self {
            Fix::Backup => vec![line(&["umfa-backup"])],
            Fix::Power(mode) => vec![line(&["powerprofilesctl", "set", mode])],
            // It asks for the password itself. The restart is left to the person
            Fix::Install => vec![fwupd(&["fwupdmgr", "update", "--assume-yes", "--no-reboot-check"])],
            Fix::Look => vec![fwupd(&["fwupdmgr", "refresh", "--force"])],
        }
    }
}

fn hot(now: &Health) -> bool {
    now.heat.is_some_and(|(degrees, limit)| degrees >= limit)
}

/// Below this, in percent of new, a battery is worn
const WORN: u32 = 70;

fn stops(now: &Health) -> Vec<Value> {
    let failing = now.disks.iter().any(|d| d.failing || d.spots > 0);
    let disk = match () {
        _ if now.disks.iter().any(|d| d.failing) => "Failing".to_string(),
        _ if failing => "Damaged spots".into(),
        _ if now.disks.is_empty() => "Cannot tell".into(),
        _ => "Healthy".into(),
    };
    let battery = now.battery.map_or_else(|| "None".to_string(), |p| format!("{p}% of new"));
    let heat = now.heat.map_or_else(|| "Cannot tell".to_string(), |h| format!("{}°C", h.0));
    let firmware = match &now.firmware {
        _ if now.restart => "Restart needed".to_string(),
        None => "Cannot tell".into(),
        Some(u) if u.is_empty() => "No update known".into(),
        Some(u) => format!("{} to install", u.len()),
    };
    // These stand side by side: any of them can be the one that is wrong
    let stop = |picture: &str, name: &str, how: &str, bad: bool| crate::stop(picture, name, how, if bad { "bad" } else { "ok" });
    vec![
        stop("space", "Disk", &disk, failing),
        stop("battery", "Battery", &battery, now.battery.is_some_and(|p| p < WORN)),
        stop("heat", "Heat", &heat, hot(now)),
        stop("chip", "Firmware", &firmware, now.restart || now.firmware.as_ref().is_some_and(|u| !u.is_empty())),
    ]
}

/// What puts heat down, where the computer has a choice of power
fn cool(now: &Health) -> Option<(String, Fix)> {
    (!now.power.is_empty() && now.power != "power-saver").then(|| ("Use power saver".to_string(), Fix::Power("power-saver".into())))
}

pub fn diagnose(now: &Health) -> Finding {
    let back_up = |found: Finding| found.with("Back up my files", Fix::Backup);
    if let Some(disk) = now.disks.iter().find(|d| d.failing) {
        return back_up(Finding::wrong("A disk is failing", &format!("{} reports that it is failing.", disk.name), "Back up your files now, then have the disk replaced. It can stop at any time.", stops(now)));
    }
    if hot(now) {
        let degrees = now.heat.map_or(0, |h| h.0);
        let found = Finding::wrong("The computer is very hot", &format!("The processor is at {degrees}°C."), "Heat makes it slow, and over time wears it out.", stops(now))
            .steps(&["Put it on a hard, flat surface, so that the air can get in.", "Blow the dust out of the vents.", "See what is busy on the Speed page."]);
        return match cool(now) {
            Some((label, fix)) => found.with(label, fix),
            None => found,
        };
    }
    if let Some(disk) = now.disks.iter().find(|d| d.spots > 0) {
        let spots = if disk.spots == 1 { "1 damaged spot".to_string() } else { format!("{} damaged spots", disk.spots) };
        return back_up(Finding::wrong("A disk has damaged spots", &format!("{} has worked around {spots}.", disk.name),
                                      "It may go on working for years, or get worse. Keep a backup, and look again in a while.", stops(now))).maybe();
    }
    if let Some(percent) = now.battery.filter(|p| *p < WORN) {
        return Finding::wrong("The battery is worn", &format!("It holds {percent}% of what it held when new."), "The computer works; it just does not last as long away from the charger.", stops(now))
            .steps(&["Keep the charger close.", "A repair shop can fit a new battery."]);
    }
    if now.restart {
        return Finding::wrong("Restart to finish the update", "The new firmware is put in as the computer starts.", "Keep the charger plugged in while it does.", stops(now))
            .steps(&["Save your work.", "Restart the computer."]);
    }
    if let Some(first) = now.firmware.as_ref().and_then(|u| u.first()) {
        let found = Finding::wrong("A firmware update is available", &format!("{first} has newer firmware."), "Keep the charger plugged in, and do not switch off while it installs.", stops(now));
        return if now.on_battery { found.steps(&["Plug in the charger.", "Press Check again."]) } else { found.with("Install it", Fix::Install) };
    }
    let mut seen = vec!["disk", "heat"];
    if now.disks.is_empty() {
        seen.remove(0);
    }
    if now.battery.is_some() {
        seen.push("battery");
    }
    Finding::fine("Nothing is about to break", &format!("Looked at: {}.", seen.join(", ")), "Looking for new firmware asks fwupd.org, so it is done only when you press it.", stops(now))
}

/// The warning due now, if any: (which, what to say). `last` is when each was last said
pub fn warning(now: &Health, last: &BTreeMap<String, u64>, time: u64) -> Option<(&'static str, String)> {
    if !now.daily {
        return None;
    }
    const DAY: u64 = 86_400;
    let firmware = now.firmware.as_ref().is_some_and(|u| !u.is_empty()) && !now.restart;
    let worn = now.battery.filter(|p| *p < WORN);
    [
        ("disk", now.disks.iter().any(|d| d.failing), 1, "A disk is failing. Back up your files now.".to_string()),
        ("heat", hot(now), 7, "The computer is very hot.".into()),
        ("spots", now.disks.iter().any(|d| d.spots > 0), 30, "A disk has damaged spots. Keep a backup.".into()),
        ("battery", worn.is_some(), 30, format!("The battery is worn: it holds {}% of new.", worn.unwrap_or(0))),
        ("firmware", firmware, 14, "A firmware update is available.".into()),
    ]
    .into_iter()
    // Not the same one again for a while; a little under, as the check is not to the minute
    .find(|(which, due, days, _)| *due && last.get(*which).is_none_or(|then| time.saturating_sub(*then) + DAY / 2 >= days * DAY))
    .map(|(which, _, _, said)| (which, format!("{said} Open Help to see what to do.")))
}

/// The daily run: at most one notice. Nothing here leaves the computer
pub fn watch(time: u64) -> Option<String> {
    let folder = folder_of("XDG_STATE_HOME", ".local/state");
    let kept = folder.join("warned.json");
    let mut last: BTreeMap<String, u64> = std::fs::read_to_string(&kept).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    // Once a day, however often the computer is logged in to
    if last.get("looked").is_some_and(|then| time.saturating_sub(*then) < 20 * 3600) {
        return None;
    }
    let said = warning(&read(), &last, time);
    last.insert("looked".into(), time);
    if let Some((which, _)) = &said {
        last.insert(which.to_string(), time);
    }
    if std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(kept, serde_json::to_string(&last).unwrap_or_default())).is_err() {
        // Better silent than the same notice at every login
        return None;
    }
    said.map(|s| s.1)
}

pub fn sample(which: &str) -> Option<Health> {
    let disk = |failing, spots| vec![Disk { name: "Sample disk".into(), failing, spots }];
    let fine = Health { disks: disk(false, 0), battery: Some(91), heat: Some((52, 90)), firmware: Some(Vec::new()), power: "balanced".into(), daily: true, ..Health::default() };
    Some(match which {
        "disk-failing" => Health { disks: disk(true, 12), ..fine },
        "disk-spots" => Health { disks: disk(false, 3), ..fine },
        "battery-worn" => Health { battery: Some(54), ..fine },
        "too-hot" => Health { heat: Some((97, 90)), ..fine },
        "firmware-update" => Health { firmware: Some(vec!["Sample dock".into()]), ..fine },
        "healthy" => fine,
        _ => return None,
    })
}

pub struct Checks;

impl Check for Checks {
    type State = Health;
    type Fix = Fix;

    const LIST: &'static str = "Warnings";

    fn sample(which: &str) -> Option<Health> {
        sample(which)
    }

    fn well() -> Health {
        sample("healthy").unwrap_or_default()
    }

    fn read() -> Health {
        read()
    }

    fn refresh(before: &Health) -> Health {
        Health { restart: before.restart, ..read() }
    }

    fn diagnose(now: &Health) -> Finding {
        diagnose(now)
    }

    fn run(fix: &Fix) -> bool {
        match fix {
            Fix::Backup => open(&["umfa-backup"]),
            // A large update takes a while to come down and be written
            _ => run_all(&fix.commands(), Duration::from_secs(30 * 60)),
        }
    }

    fn ran(now: &mut Health, fix: &Fix) {
        now.restart |= *fix == Fix::Install;
    }

    fn done(fix: &Fix) -> Option<&'static str> {
        (*fix == Fix::Look).then_some("Looked just now.")
    }

    fn undone(fix: &Fix, before: &Health) -> Option<Fix> {
        matches!(fix, Fix::Power(_)).then(|| Fix::Power(before.power.clone()))
    }

    fn pretend(now: &mut Health, fix: &Fix) {
        match fix {
            Fix::Power(mode) => {
                now.power = mode.clone();
                now.heat = now.heat.map(|(_, limit)| (if mode == "power-saver" { 71 } else { 97 }, limit));
            }
            Fix::Install => now.firmware = Some(Vec::new()),
            Fix::Backup | Fix::Look => {}
        }
    }

    fn opens(fix: &Fix) -> bool {
        *fix == Fix::Backup
    }

    fn more(now: &Health) -> Vec<(String, Fix)> {
        let offered = diagnose(now).action.map(|a| a.1);
        let mut more = Vec::new();
        if now.disks.iter().any(|d| d.failing || d.spots > 0) {
            more.push(("Back up my files".to_string(), Fix::Backup));
        }
        if hot(now) {
            more.extend(cool(now));
        }
        if let Some(updates) = &now.firmware {
            if !updates.is_empty() && !now.on_battery && !now.restart {
                more.push(("Install the firmware update".to_string(), Fix::Install));
            }
            more.push(("Look for firmware updates".to_string(), Fix::Look));
        }
        more.retain(|m| Some(&m.1) != offered.as_ref());
        more
    }

    /// Switches the daily check
    fn pick(now: &mut Health, what: &str, real: bool) {
        if what != "daily" {
            return;
        }
        let on = !now.daily;
        if real {
            let file = off_switch();
            let done = match on {
                true => std::fs::remove_file(&file),
                false => file.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(&file, "")),
            };
            if done.is_err() {
                return;
            }
        }
        now.daily = on;
    }

    fn items(now: &Health) -> Vec<Value> {
        vec![json!(["daily", "Check once a day and tell me", now.daily])]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_disks_say_of_themselves() {
        let drive = |model: &str| json!({ "data": model });
        let objects = json!({ "data": [{
            "/a": { "org.freedesktop.UDisks2.Drive": { "Model": drive("Old_Disk") },
                    "org.freedesktop.UDisks2.Drive.Ata": { "SmartSupported": {"data": true}, "SmartUpdated": {"data": 5}, "SmartFailing": {"data": false}, "SmartNumBadSectors": {"data": 8}, "SmartSelftestStatus": {"data": "success"} } },
            "/b": { "org.freedesktop.UDisks2.Drive": { "Model": drive("Fast") },
                    "org.freedesktop.UDisks2.NVMe.Controller": { "SmartUpdated": {"data": 5}, "SmartCriticalWarning": {"data": ["spare"]}, "SmartSelftestStatus": {"data": "success"} } },
            "/c": { "org.freedesktop.UDisks2.Drive": { "Model": drive("Warm") },
                    "org.freedesktop.UDisks2.NVMe.Controller": { "SmartUpdated": {"data": 5}, "SmartCriticalWarning": {"data": ["temperature"]} } },
            "/d": { "org.freedesktop.UDisks2.Drive": { "Model": drive("Stick") } },
        }] });
        let found = disks(&objects.to_string());
        assert_eq!(found.iter().map(|d| (d.name.as_str(), d.failing, d.spots)).collect::<Vec<_>>(), [("Fast", true, 0), ("Old Disk", false, 8), ("Warm", false, 0)]);
        assert!(disks("").is_empty());
    }

    #[test]
    fn reads_battery_heat_and_firmware() {
        let root = std::env::temp_dir().join(format!("umfa-help-health-{}", std::process::id()));
        let write = |file: &str, what: &str| {
            let path = root.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, what).unwrap();
        };
        for (file, what) in [("power/BAT0/type", "Battery"), ("power/BAT0/energy_full", "27000000"), ("power/BAT0/energy_full_design", "50000000"), ("power/BAT0/status", "Discharging"),
                             ("power/mouse/type", "Battery"), ("power/mouse/scope", "Device"), ("power/mouse/charge_full", "1"), ("power/mouse/charge_full_design", "100"),
                             ("mon/hwmon0/name", "coretemp"), ("mon/hwmon0/temp1_input", "97000"), ("mon/hwmon0/temp1_crit", "105000"), ("mon/hwmon1/name", "nvme"), ("mon/hwmon1/temp1_input", "120000")] {
            write(file, what);
        }
        assert_eq!(battery(&root.join("power")), (Some(54), true));
        assert_eq!(heat(&root.join("mon")), Some((97, 90)));
        std::fs::remove_dir_all(root).unwrap();
        assert_eq!(updates("Idle…\n{\"Devices\": [{\"Name\": \"Dock\", \"Releases\": [{}]}, {\"Name\": \"Disk\"}]}"), Some(vec!["Dock".to_string()]));
        assert_eq!(updates("{\"Error\": {}}"), None);
    }

    #[test]
    fn warns_once_and_not_again_too_soon() {
        let mut last = BTreeMap::new();
        let day = 86_400;
        let failing = sample("disk-failing").unwrap();
        assert_eq!(warning(&failing, &last, 100 * day).map(|w| w.0), Some("disk"));
        let worn = sample("battery-worn").unwrap();
        last.insert("battery".to_string(), 100 * day);
        assert_eq!(warning(&worn, &last, 110 * day), None);
        assert!(warning(&worn, &last, 130 * day).is_some());
        assert_eq!(warning(&sample("healthy").unwrap(), &last, 130 * day), None);
        assert_eq!(warning(&Health { daily: false, ..failing }, &last, 130 * day), None);
    }

    #[test]
    fn offers_what_fits_each_thing() {
        let offered = |which: &str| diagnose(&sample(which).unwrap()).action.map(|a| a.1);
        assert_eq!(offered("disk-failing"), Some(Fix::Backup));
        assert_eq!(offered("firmware-update"), Some(Fix::Install));
        assert_eq!(offered("battery-worn"), None);
        assert!(diagnose(&sample("healthy").unwrap()).fine);
        // Never on battery
        let unplugged = Health { on_battery: true, ..sample("firmware-update").unwrap() };
        assert!(diagnose(&unplugged).action.is_none() && Checks::more(&unplugged).iter().all(|m| m.1 != Fix::Install));
        // Nothing is fetched by looking
        assert!(line(&QUIET).iter().all(|f| f.starts_with("--no-")));
    }
}
