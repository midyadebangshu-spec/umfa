//! What Quick Settings shows, read from the system, and the commands that change
//! it. The panel widget holds no logic of its own: it asks here.
//!
//! Something this computer does not have (no battery, no Bluetooth) is `null`,
//! and the panel leaves its place out. Every call out has a time limit.

pub mod pair;
pub mod phone;

use serde_json::{json, Value};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const PATIENCE: Duration = Duration::from_secs(3);
const SINK: &str = "@DEFAULT_AUDIO_SINK@";
/// Darker than this and the screen looks switched off
const DIMMEST: u32 = 5;

/// What a program prints, or nothing if it is missing, fails or takes too long
pub fn ask(program: &str, arguments: &[&str]) -> Option<String> {
    let mut child = Command::new(program)
        .args(arguments)
        .env("LC_ALL", "C.UTF-8")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut pipe = child.stdout.take()?;
    // Read alongside, so a long answer cannot fill the pipe and stall the program
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        pipe.read_to_string(&mut text).map(|_| text)
    });
    let began = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return reader.join().ok()?.ok(),
            Ok(None) if began.elapsed() < PATIENCE => std::thread::sleep(Duration::from_millis(5)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

// ---------------------------------------------------------------- reading

/// One line of `nmcli -t`, where a colon inside a name is written "\:"
fn fields(line: &str) -> Vec<String> {
    let mut found = vec![String::new()];
    let mut letters = line.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '\\' => found.last_mut().unwrap().extend(letters.next()),
            ':' => found.push(String::new()),
            _ => found.last_mut().unwrap().push(letter),
        }
    }
    found
}

/// From `nmcli -t -f TYPE,STATE,CONNECTION device`: None without a Wi-Fi device,
/// else the network's name, empty while not connected
pub fn wifi_network(devices: &str) -> Option<String> {
    let mut wifi = devices.lines().map(fields).filter(|f| f.len() >= 3 && f[0] == "wifi").peekable();
    wifi.peek()?;
    Some(wifi.find(|f| f[1].starts_with("connected")).map(|f| f[2].clone()).unwrap_or_default())
}

fn wifi() -> Value {
    let Some(devices) = ask("nmcli", &["-t", "-f", "TYPE,STATE,CONNECTION", "device"]) else { return Value::Null };
    let Some(name) = wifi_network(&devices) else { return Value::Null };
    let on = ask("nmcli", &["-t", "radio", "wifi"]).is_some_and(|r| r.trim() == "enabled");
    json!({ "on": on, "name": name })
}

fn adapter() -> Option<String> {
    let mut names: Vec<String> = fs::read_dir("/sys/class/bluetooth")
        .ok()?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.starts_with("hci") && !n.contains(':'))
        .collect();
    names.sort();
    names.into_iter().next()
}

/// How many devices BlueZ says are connected
pub fn connected_devices(objects: &str) -> usize {
    let Ok(answer) = serde_json::from_str::<Value>(objects) else { return 0 };
    let Some(found) = answer["data"][0].as_object() else { return 0 };
    found.values().filter(|o| o["org.bluez.Device1"]["Connected"]["data"] == true).count()
}

fn bluetooth() -> Value {
    let Some(adapter) = adapter() else { return Value::Null };
    let path = format!("/org/bluez/{adapter}");
    let Some(powered) = ask("busctl", &["--system", "--timeout=2", "get-property", "org.bluez", &path, "org.bluez.Adapter1", "Powered"]) else {
        return Value::Null;
    };
    let on = powered.trim() == "b true";
    // Only asked while it is on: nothing is connected to a radio that is off
    let objects = on.then(|| ask("busctl", &["--system", "--timeout=2", "--json=short", "call", "org.bluez", "/", "org.freedesktop.DBus.ObjectManager", "GetManagedObjects"])).flatten();
    json!({ "on": on, "connected": objects.map_or(0, |o| connected_devices(&o)) })
}

/// "Volume: 0.45" or "Volume: 0.45 [MUTED]"
pub fn volume_level(said: &str) -> Option<(u32, bool)> {
    let mut words = said.split_whitespace().skip(1);
    let level: f64 = words.next()?.parse().ok()?;
    Some(((level * 100.0).round() as u32, said.contains("[MUTED]")))
}

fn volume() -> Value {
    match ask("wpctl", &["get-volume", SINK]).as_deref().and_then(volume_level) {
        Some((percent, muted)) => json!({ "percent": percent, "muted": muted }),
        None => Value::Null,
    }
}

fn read(file: &Path) -> Option<String> {
    fs::read_to_string(file).ok().map(|t| t.trim().to_string())
}

fn number(file: &Path) -> Option<u64> {
    read(file)?.parse().ok()
}

fn backlight() -> Option<PathBuf> {
    fs::read_dir("/sys/class/backlight").ok()?.flatten().map(|e| e.path()).next()
}

fn brightness() -> Value {
    let level = || {
        let screen = backlight()?;
        let full = number(&screen.join("max_brightness")).filter(|&m| m > 0)?;
        Some((number(&screen.join("brightness"))? * 100 + full / 2) / full)
    };
    json!(level())
}

/// Minutes until empty, or until full while charging
pub fn minutes_left(now: u64, full: u64, rate: u64, charging: bool) -> Option<u64> {
    let to_go = if charging { full.saturating_sub(now) } else { now };
    // A rate of nothing, or nothing to go, gives no time worth showing
    (rate > 0 && to_go > 0).then(|| to_go * 60 / rate)
}

fn battery() -> Value {
    let supplies = fs::read_dir("/sys/class/power_supply").into_iter().flatten().flatten().map(|e| e.path());
    for supply in supplies {
        let is = |file: &str, value: &str| read(&supply.join(file)).as_deref() == Some(value);
        // A mouse or keyboard has a battery too: not the computer's
        if !is("type", "Battery") || is("scope", "Device") {
            continue;
        }
        let Some(percent) = number(&supply.join("capacity")) else { continue };
        let charging = is("status", "Charging");
        let pair = |now: &str, full: &str, rate: &str| {
            Some((number(&supply.join(now))?, number(&supply.join(full))?, number(&supply.join(rate))?))
        };
        let minutes = pair("energy_now", "energy_full", "power_now")
            .or_else(|| pair("charge_now", "charge_full", "current_now"))
            .and_then(|(now, full, rate)| minutes_left(now, full, rate, charging));
        return json!({ "percent": percent.min(100), "charging": charging, "minutes": minutes });
    }
    Value::Null
}

/// One value from KDE's settings: None where KDE is not, empty where it is not set
pub fn kde_setting(file: &str, group: &str, key: &str) -> Option<String> {
    ask("kreadconfig6", &["--file", file, "--group", group, "--key", key]).map(|v| v.trim().to_string())
}

fn dark() -> Value {
    json!(kde_setting("kdeglobals", "General", "ColorScheme").map(|scheme| scheme.to_lowercase().contains("dark")))
}

fn night() -> Value {
    json!(kde_setting("kwinrc", "NightColor", "Active").map(|on| on == "true"))
}

/// The devices KDE Connect knows of, and the name of the first paired one in reach
fn phone() -> Value {
    named(phone::state())
}

fn named(devices: Value) -> Value {
    let Some(all) = devices.as_array() else { return Value::Null };
    let here = all.iter().find(|d| d["paired"] == true && d["reachable"] == true);
    let name = here.and_then(|d| d["name"].as_str()).unwrap_or_default().to_string();
    json!({ "name": name, "devices": devices })
}

/// Asks several things at once, so that one slow answer does not hold up the rest
pub fn together(questions: &[(&str, fn() -> Value)]) -> Value {
    std::thread::scope(|scope| {
        let asked: Vec<_> = questions.iter().map(|&(name, question)| (name, scope.spawn(question))).collect();
        Value::Object(asked.into_iter().map(|(name, answer)| (name.to_string(), answer.join().unwrap_or(Value::Null))).collect())
    })
}

pub fn status() -> Value {
    together(&[
        ("wifi", wifi),
        ("bluetooth", bluetooth),
        ("dark", dark),
        ("night", night),
        ("phone", phone),
        ("volume", volume),
        ("brightness", brightness),
        ("battery", battery),
    ])
}

/// Only what the deck shows all the time
pub fn glance() -> Value {
    together(&[("wifi", wifi), ("bluetooth", bluetooth), ("battery", battery)])
}

// ---------------------------------------------------------------- changing

/// A change the panel may ask for. Nothing else gets through
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Change {
    Wifi(bool),
    Bluetooth(bool),
    Muted(bool),
    Dark(bool),
    Night(bool),
    Volume(u32),
    Brightness(u32),
}

impl Change {
    pub fn parse(key: &str, value: &str) -> Option<Change> {
        let switch = || match value {
            "on" => Some(true),
            "off" => Some(false),
            _ => None,
        };
        let level = || value.parse::<u32>().ok().filter(|&l| l <= 100);
        Some(match key {
            "wifi" => Change::Wifi(switch()?),
            "bluetooth" => Change::Bluetooth(switch()?),
            "mute" => Change::Muted(switch()?),
            "dark" => Change::Dark(switch()?),
            "night" => Change::Night(switch()?),
            "volume" => Change::Volume(level()?),
            "brightness" => Change::Brightness(level()?.max(DIMMEST)),
            _ => return None,
        })
    }
}

type Call = (&'static str, Vec<String>);

fn call(program: &'static str, arguments: &[&str]) -> Call {
    (program, arguments.iter().map(|a| a.to_string()).collect())
}

/// Asks the window manager to hold the picture and cross-fade into what comes next,
/// for a change of light and dark. A nicety: without it the colours just jump
pub fn fade() -> Call {
    call("busctl", &["--user", "--timeout=2", "call", "org.kde.KWin", "/org/kde/KWin/BlendChanges", "org.kde.KWin.BlendChanges", "start", "i", "300"])
}

/// The programs to run for a change, in order. `screen` is the backlight's name
/// and full value, `adapter` Bluetooth's name.
pub fn calls(change: Change, screen: Option<(&str, u64)>, adapter: Option<&str>) -> Vec<Call> {
    let on_off = |on: bool| if on { "on" } else { "off" };
    let truth = |on: bool| if on { "true" } else { "false" };
    match change {
        Change::Wifi(on) => vec![call("nmcli", &["radio", "wifi", on_off(on)])],
        Change::Bluetooth(on) => adapter.map_or_else(Vec::new, |name| {
            vec![call("busctl", &["--system", "--timeout=2", "set-property", "org.bluez", &format!("/org/bluez/{name}"), "org.bluez.Adapter1", "Powered", "b", truth(on)])]
        }),
        Change::Muted(on) => vec![call("wpctl", &["set-mute", SINK, if on { "1" } else { "0" }])],
        // Turning it up is asking to hear it
        Change::Volume(level) => vec![
            call("wpctl", &["set-volume", SINK, &format!("{level}%")]),
            call("wpctl", &["set-mute", SINK, "0"]),
        ],
        Change::Brightness(level) => screen.map_or_else(Vec::new, |(name, full)| {
            let value = (full * u64::from(level) / 100).max(1).to_string();
            // Asked of logind, which lets the person at the screen do this without a password
            vec![call("busctl", &["--system", "--timeout=2", "call", "org.freedesktop.login1", "/org/freedesktop/login1/session/auto", "org.freedesktop.login1.Session", "SetBrightness", "ssu", "backlight", name, &value])]
        }),
        Change::Dark(on) => vec![fade(), call("plasma-apply-lookandfeel", &["--apply", if on { "org.umfa.dark" } else { "org.umfa.light" }])],
        Change::Night(on) => {
            let mut steps = vec![call("kwriteconfig6", &["--file", "kwinrc", "--group", "NightColor", "--key", "Active", "--type", "bool", truth(on)])];
            if on {
                // Warm straight away, not only after sunset
                steps.push(call("kwriteconfig6", &["--file", "kwinrc", "--group", "NightColor", "--key", "Mode", "Constant"]));
            }
            steps.push(call("busctl", &["--user", "--timeout=2", "call", "org.kde.KWin", "/KWin", "org.kde.KWin", "reconfigure"]));
            steps
        }
    }
}

pub fn apply(change: Change) -> Result<(), String> {
    let screen = backlight().and_then(|s| Some((s.file_name()?.to_str()?.to_string(), number(&s.join("max_brightness"))?)));
    let steps = calls(change, screen.as_ref().map(|(n, f)| (n.as_str(), *f)), adapter().as_deref());
    if steps.is_empty() {
        return Err("This computer does not have that.".into());
    }
    for (program, arguments) in steps {
        let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
        // The cross-fade is only for the eyes: the change goes on without it
        let fading = arguments.contains(&"org.kde.KWin.BlendChanges");
        if ask(program, &arguments).is_none() && !fading {
            return Err(format!("{program} did not work."));
        }
    }
    Ok(())
}

/// What a button or arrow in the panel opens
pub fn page(what: &str) -> Option<(&'static str, &'static [&'static str])> {
    Some(match what {
        "all" => ("systemsettings", &[]),
        "screenshot" => ("spectacle", &[]),
        "lock" => ("busctl", &["--user", "call", "org.freedesktop.ScreenSaver", "/ScreenSaver", "org.freedesktop.ScreenSaver", "Lock"]),
        // KDE's own screen, which asks before it shuts anything down
        "power" => ("busctl", &["--user", "call", "org.kde.LogoutPrompt", "/LogoutPrompt", "org.kde.LogoutPrompt", "promptAll"]),
        "wifi" => ("kcmshell6", &["kcm_networkmanagement"]),
        "bluetooth" => ("kcmshell6", &["kcm_bluetooth"]),
        "sound" => ("kcmshell6", &["kcm_pulseaudio"]),
        "phone" => ("umfa-settings", &["--page=phone"]),
        // Umfa Help, from a right click
        "help" => ("umfa-help", &[]),
        "help-internet" => ("umfa-help", &["--about=internet"]),
        "help-bluetooth" => ("umfa-help", &["--about=bluetooth"]),
        "help-sound" => ("umfa-help", &["--about=sound"]),
        _ => return None,
    })
}

// ---------------------------------------------------------------- for the preview

/// A laptop that has everything, for trying the panel on a computer that does not
pub fn sample() -> Value {
    json!({
        "wifi": { "on": true, "name": "Home network" },
        "bluetooth": { "on": true, "connected": 2 },
        "dark": true,
        "night": false,
        "phone": named(phone::sample()),
        "volume": { "percent": 62, "muted": false },
        "brightness": 80,
        "battery": { "percent": 87, "charging": false, "minutes": 200 },
    })
}

/// The change made to the sample only
pub fn pretend(state: &mut Value, change: Change) {
    match change {
        Change::Wifi(on) => state["wifi"]["on"] = json!(on),
        Change::Bluetooth(on) => state["bluetooth"]["on"] = json!(on),
        Change::Muted(on) => state["volume"]["muted"] = json!(on),
        Change::Dark(on) => state["dark"] = json!(on),
        Change::Night(on) => state["night"] = json!(on),
        Change::Volume(level) => state["volume"] = json!({ "percent": level, "muted": false }),
        Change::Brightness(level) => state["brightness"] = json!(level),
    }
}

/// A phone button pressed on the sample
pub fn pretend_phone(state: &mut Value, what: &str, id: &str) {
    let mut devices = state["phone"]["devices"].take();
    phone::pretend(&mut devices, what, id);
    state["phone"] = named(devices);
}

/// Which place in the status a change belongs to
pub fn place(change: Change) -> &'static str {
    match change {
        Change::Wifi(_) => "wifi",
        Change::Bluetooth(_) => "bluetooth",
        Change::Muted(_) | Change::Volume(_) => "volume",
        Change::Dark(_) => "dark",
        Change::Night(_) => "night",
        Change::Brightness(_) => "brightness",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_network_from_nmcli() {
        assert_eq!(wifi_network("ethernet:unavailable:\nwifi:connected:Flat 4\\: upstairs\n").as_deref(), Some("Flat 4: upstairs"));
        assert_eq!(wifi_network("wifi:unavailable:\n").as_deref(), Some(""));
        assert_eq!(wifi_network("ethernet:connected:Wired\n"), None);
    }

    #[test]
    fn reads_volume_devices_and_battery_time() {
        assert_eq!(volume_level("Volume: 0.45 [MUTED]\n"), Some((45, true)));
        assert_eq!(volume_level("nonsense"), None);
        let objects = r#"{"data":[{"/a":{"org.bluez.Device1":{"Connected":{"type":"b","data":true}}},"/b":{"org.bluez.Device1":{"Connected":{"type":"b","data":false}}},"/c":{}}]}"#;
        assert_eq!(connected_devices(objects), 1);
        assert_eq!(minutes_left(30, 60, 20, false), Some(90));
        assert_eq!(minutes_left(30, 60, 30, true), Some(60));
        assert_eq!(minutes_left(30, 60, 0, false), None);
    }

    #[test]
    fn lets_only_known_changes_through() {
        assert_eq!(Change::parse("wifi", "off"), Some(Change::Wifi(false)));
        assert_eq!(Change::parse("volume", "100"), Some(Change::Volume(100)));
        assert_eq!(Change::parse("brightness", "0"), Some(Change::Brightness(DIMMEST)));
        for (key, value) in [("volume", "101"), ("volume", "50%"), ("wifi", "1"), ("rm", "on"), ("volume", "5; reboot")] {
            assert_eq!(Change::parse(key, value), None, "{key} {value}");
        }
        assert!(["all", "screenshot", "lock", "power"].iter().all(|p| page(p).is_some()) && page("rm").is_none());
    }

    #[test]
    fn says_what_it_would_run() {
        let line = |c: Change| calls(c, Some(("panel", 200)), Some("hci0")).into_iter().map(|(p, a)| format!("{p} {}", a.join(" "))).collect::<Vec<_>>();
        assert_eq!(line(Change::Wifi(false)), ["nmcli radio wifi off"]);
        assert_eq!(line(Change::Volume(40))[0], "wpctl set-volume @DEFAULT_AUDIO_SINK@ 40%");
        assert!(line(Change::Brightness(50))[0].ends_with("SetBrightness ssu backlight panel 100"));
        assert_eq!(line(Change::Night(false)).len(), 2);
        // The cross-fade is asked for before the colours change
        let dark = line(Change::Dark(true));
        assert!(dark[0].contains("BlendChanges start") && dark[1] == "plasma-apply-lookandfeel --apply org.umfa.dark");
        assert!(calls(Change::Brightness(50), None, None).is_empty());
    }
}
