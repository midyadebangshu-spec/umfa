//! What the Settings app shows and changes. The screens hold no logic: they ask here.
//!
//! Something this computer does not have is `null`, and its row is left out.
//! Only the values listed here can be set.

pub mod dns;
pub mod encryption;
pub use umfa_quick::phone;
pub mod private;

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use umfa_quick::{ask, kde_setting};

pub const ACCENTS: [&str; 6] = ["#ffcc00", "#7c4dd4", "#2f6bd8", "#13808a", "#1f7a4d", "#b36f14"];
/// Minutes before the screen locks itself; 0 for never
pub const LOCK_MINUTES: [u32; 6] = [0, 1, 5, 10, 15, 30];
/// Sizes of everything on the screen, in percent
pub const SCALES: [u32; 3] = [100, 125, 150];
/// Pointer sizes Bibata has: normal, large, largest
pub const POINTERS: [u32; 3] = [24, 32, 48];
const ZOOMS: [&str; 2] = ["in", "reset"];
const MODES: [&str; 3] = ["power-saver", "balanced", "performance"];
const SCORING: &str = "Plugin-org.kde.ActivityManager.Resources.Scoring";

// The deck is Plasma's panel; only Plasma can say or set how it behaves, through a
// script of its own kind. Both are fixed: nothing from outside goes into them.
/// Prints how the deck behaves: "dodgewindows", "autohide" or "none"
const DECK_ASK: &str = "var p = panels(); for (var i = 0; i < p.length; i++) if (p[i].widgets('org.umfa.deckglass').length) { print(p[i].hiding); break; }";
const DECK_HIDE: &str = "var p = panels(); for (var i = 0; i < p.length; i++) if (p[i].widgets('org.umfa.deckglass').length) p[i].hiding = 'dodgewindows';";
const DECK_SHOW: &str = "var p = panels(); for (var i = 0; i < p.length; i++) if (p[i].widgets('org.umfa.deckglass').length) p[i].hiding = 'none';";

fn plasma_script(script: &str) -> Call {
    call("busctl", &["--user", "--timeout=2", "call", "org.kde.plasmashell", "/PlasmaShell", "org.kde.PlasmaShell", "evaluateScript", "s", script])
}

// ---------------------------------------------------------------- reading

/// What `busctl` gives back for DECK_ASK: `s "autohide\n"`. No deck, no answer
pub fn hides(said: &str) -> Option<bool> {
    let word = said.split('"').nth(1)?;
    let is = |mode: &str| word.starts_with(mode);
    Some(is("dodgewindows") || is("autohide")).filter(|hides| *hides || is("none"))
}

fn hide_deck() -> Value {
    let (program, arguments) = plasma_script(DECK_ASK);
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    json!(ask(program, &words).as_deref().and_then(hides))
}

fn config_home() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(".config"))
}

fn theme() -> Value {
    let Some(scheme) = kde_setting("kdeglobals", "General", "ColorScheme") else { return Value::Null };
    if kde_setting("kdeglobals", "KDE", "AutomaticLookAndFeel").as_deref() == Some("true") {
        return json!("automatic");
    }
    json!(if scheme.to_lowercase().contains("dark") { "dark" } else { "light" })
}

/// KDE writes a colour as "255,204,0"
pub fn hex(colour: &str) -> Option<String> {
    let parts: Vec<u8> = colour.split(',').filter_map(|p| p.trim().parse().ok()).collect();
    (parts.len() >= 3).then(|| format!("#{:02x}{:02x}{:02x}", parts[0], parts[1], parts[2]))
}

fn accent() -> Value {
    // Not set means Umfa's own yellow
    json!(kde_setting("kdeglobals", "General", "AccentColor").map(|c| hex(&c).unwrap_or_else(|| ACCENTS[0].into())))
}

/// The picture the desktop shows, from Plasma's own record of the desktop
pub fn wallpaper_in(appletsrc: &str) -> Option<String> {
    let mut here = false;
    for line in appletsrc.lines() {
        if line.starts_with('[') {
            here = line.ends_with("[Wallpaper][org.kde.image][General]");
        } else if let Some(path) = line.strip_prefix("Image=").filter(|_| here) {
            return Some(path.trim_start_matches("file://").trim_end_matches('/').to_string());
        }
    }
    None
}

/// Where wallpapers are kept. The preview points this elsewhere
fn wallpaper_folder() -> PathBuf {
    std::env::var_os("UMFA_WALLPAPERS").map(PathBuf::from).unwrap_or_else(|| "/usr/share/wallpapers".into())
}

/// The installed wallpapers: a name, the folder that sets it, and a picture of it
pub fn wallpapers_in(folder: &Path) -> Vec<Value> {
    let mut found: Vec<(String, PathBuf, PathBuf)> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let package = entry.path();
            let picture = |of: &str| {
                let mut files: Vec<PathBuf> = fs::read_dir(package.join("contents").join(of))
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|f| f.path())
                    .filter(|f| matches!(f.extension().and_then(|e| e.to_str()), Some("jpg" | "jpeg" | "png" | "webp")))
                    .collect();
                files.sort();
                files.pop()
            };
            let image = picture("images")?;
            let name = entry.file_name().into_string().ok()?;
            Some((name, package, image))
        })
        .collect();
    // Umfa's own first
    found.sort_by_key(|(name, ..)| (name != "Umfa", name.to_lowercase()));
    found.into_iter().map(|(name, package, image)| json!({ "name": name, "path": package, "picture": image })).collect()
}

fn wallpaper() -> Value {
    let kept = fs::read_to_string(config_home().join("plasma-org.kde.plasma.desktop-appletsrc"));
    json!(kept.ok().and_then(|text| wallpaper_in(&text)))
}

/// Is the firewall switched on, by ufw's own settings file
pub fn firewall_in(conf: &str) -> bool {
    field(conf, "ENABLED") == Some("yes")
}

/// Null where there is no ufw
fn firewall() -> Value {
    json!(fs::read_to_string("/etc/ufw/ufw.conf").ok().map(|conf| firewall_in(&conf)))
}

/// True where the file is, for a row that only opens something; else null
fn installed(file: &str) -> Value {
    json!(Path::new(file).exists().then_some(true))
}

fn animations() -> Value {
    json!(kde_setting("kdeglobals", "KDE", "AnimationDurationFactor").map(|f| f.parse::<f64>().map_or(true, |f| f > 0.0)))
}

fn recent() -> Value {
    json!(kde_setting("kactivitymanagerd-pluginsrc", SCORING, "what-to-remember").map(|w| w != "2"))
}

fn lock_after() -> Value {
    let minutes = kde_setting("kscreenlockerrc", "Daemon", "Autolock").map(|auto| {
        if auto == "false" {
            return 0;
        }
        // Plasma's own figure when nothing is set
        kde_setting("kscreenlockerrc", "Daemon", "Timeout").and_then(|t| t.parse().ok()).unwrap_or(5)
    });
    json!(minutes)
}

/// The modes in `powerprofilesctl list`: a line ending in ":" that names one
pub fn modes_in(list: &str) -> Vec<&'static str> {
    MODES.into_iter().filter(|mode| list.lines().any(|l| l.trim_start_matches(['*', ' ']).strip_suffix(':') == Some(*mode))).collect()
}

fn power() -> Value {
    let Some(now) = ask("powerprofilesctl", &["get"]) else { return Value::Null };
    let modes = ask("powerprofilesctl", &["list"]).map(|l| modes_in(&l)).unwrap_or_default();
    json!({ "now": now.trim(), "modes": modes })
}

fn gigabytes(bytes: u64) -> String {
    format!("{:.0} GB", bytes as f64 / 1e9)
}

/// The value after "name:" or "name=" on the first line that has it
pub fn field<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    text.lines()
        .find_map(|l| l.strip_prefix(name)?.trim_start().strip_prefix([':', '=']))
        .map(|v| v.trim().trim_matches('"'))
}

fn about() -> Value {
    let read = |file: &str| fs::read_to_string(file).unwrap_or_default();
    let memory = field(&read("/proc/meminfo"), "MemTotal")
        .and_then(|v| v.split_whitespace().next()?.parse::<u64>().ok())
        // What the maker calls 4 GB is 4 x 1024^3, less what the firmware keeps
        .map(|kb| format!("{:.1} GB", kb as f64 / 1024.0 / 1024.0));
    let disk = ask("df", &["-B1", "--output=size,avail", "/"]).and_then(|said| {
        let figures: Vec<u64> = said.lines().nth(1)?.split_whitespace().filter_map(|n| n.parse().ok()).collect();
        Some(format!("{} free of {}", gigabytes(*figures.get(1)?), gigabytes(*figures.first()?)))
    });
    json!({
        "system": field(&read("/etc/os-release"), "PRETTY_NAME").unwrap_or("Umfa"),
        "kernel": read("/proc/sys/kernel/osrelease").trim(),
        "processor": field(&read("/proc/cpuinfo"), "model name"),
        "memory": memory,
        "disk": disk,
        "computer": read("/etc/hostname").trim(),
    })
}

fn user() -> Value {
    let login = std::env::var("USER").unwrap_or_default();
    let full = ask("getent", &["passwd", &login])
        .and_then(|line| Some(line.split(':').nth(4)?.split(',').next()?.trim().to_string()))
        .filter(|name| !name.is_empty());
    json!({ "name": full.unwrap_or(login) })
}

/// The screens that are on, and the size the first is drawn at, from `kscreen-doctor -j`
pub fn screens(said: &str) -> (Vec<String>, Option<u32>) {
    let all: Value = serde_json::from_str(said).unwrap_or_default();
    let on: Vec<&Value> = all["outputs"].as_array().into_iter().flatten().filter(|o| o["enabled"] == true).collect();
    let names = on.iter().filter_map(|o| o["name"].as_str().map(str::to_string)).collect();
    let size = on.first().and_then(|o| o["scale"].as_f64()).map(|s| (s * 100.0).round() as u32);
    (names, size)
}

/// The nearest of the sizes offered, so the switch never shows a wrong one
fn scale() -> Value {
    let size = ask("kscreen-doctor", &["-j"]).and_then(|said| screens(&said).1);
    json!(size.and_then(|size| SCALES.into_iter().min_by_key(|s| s.abs_diff(size))))
}

fn pointer() -> Value {
    if ask("kreadconfig6", &["--version"]).is_none() {
        return Value::Null;
    }
    let size = kde_setting("kcminputrc", "Mouse", "cursorSize").and_then(|s| s.parse::<u32>().ok()).unwrap_or(POINTERS[0]);
    json!(POINTERS.into_iter().min_by_key(|p| p.abs_diff(size)))
}

/// Everything the screens show
pub fn state() -> Value {
    let (mut state, rest) = std::thread::scope(|scope| {
        let quick = scope.spawn(umfa_quick::status);
        let rest = umfa_quick::together(&[
            ("theme", theme),
            ("accent", accent),
            ("wallpaper", wallpaper),
            ("wallpapers", || json!(wallpapers_in(&wallpaper_folder()))),
            ("animations", animations),
            ("hidedeck", hide_deck),
            ("scale", scale),
            ("pointer", pointer),
            ("recent", recent),
            ("encryption", encryption::state),
            ("firewall", firewall),
            ("permissions", || installed("/usr/share/applications/kcm_app-permissions.desktop")),
            ("vaults", || installed("/usr/share/plasma/plasmoids/org.kde.plasma.vault")),
            ("addresses", private::state),
            ("dns", dns::state),
            ("lock", lock_after),
            ("power", power),
            ("about", about),
            ("user", user),
        ]);
        (quick.join().expect("Quick Settings' reading"), rest)
    });
    let all = state.as_object_mut().expect("an object");
    all.remove("dark");
    // Settings lists them all; Quick Settings' own name for the first is not needed
    let phones = all.remove("phone").map_or(Value::Null, |mut phone| phone["devices"].take());
    all.insert("phones".into(), phones);
    all.extend(rest.as_object().expect("an object").clone());
    state
}

/// Are KDE's colours dark? Umfa's are, until someone chooses otherwise
pub fn dark() -> bool {
    kde_setting("kdeglobals", "General", "ColorScheme").is_none_or(|s| s.is_empty() || s.to_lowercase().contains("dark"))
}

// ---------------------------------------------------------------- changing

#[derive(Debug, PartialEq, Clone)]
pub enum Change {
    /// What Quick Settings can change too
    Quick(umfa_quick::Change),
    /// "light", "dark" or "automatic"
    Theme(&'static str),
    Accent(&'static str),
    Animations(bool),
    /// The deck slides away until the pointer asks for it
    HideDeck(bool),
    /// Text, icons and buttons on every screen, in percent
    Scale(u32),
    PointerSize(u32),
    /// The magnifier: "in" or "reset"
    Zoom(&'static str),
    RecentFiles(bool),
    LockAfter(u32),
    Power(&'static str),
    Wallpaper(String),
    /// A made-up address on one saved Wi-Fi network, by its ID
    PrivateAddress(String, bool),
    /// "off", or where lookups go, encrypted (see `dns`)
    PrivateDns(String),
}

impl Change {
    pub fn parse(key: &str, value: &str) -> Option<Change> {
        let switch = || match value {
            "on" => Some(true),
            "off" => Some(false),
            _ => None,
        };
        let one_of = |all: &[&'static str]| all.iter().find(|v| **v == value).copied();
        Some(match key {
            "theme" => Change::Theme(one_of(&["light", "dark", "automatic"])?),
            "accent" => Change::Accent(one_of(&ACCENTS)?),
            "animations" => Change::Animations(switch()?),
            "hidedeck" => Change::HideDeck(switch()?),
            "scale" => Change::Scale(value.parse().ok().filter(|s| SCALES.contains(s))?),
            "pointer" => Change::PointerSize(value.parse().ok().filter(|s| POINTERS.contains(s))?),
            "zoom" => Change::Zoom(one_of(&ZOOMS)?),
            "recent" => Change::RecentFiles(switch()?),
            "lock" => Change::LockAfter(value.parse().ok().filter(|m| LOCK_MINUTES.contains(m))?),
            "power" => Change::Power(one_of(&MODES)?),
            "dns" => Change::PrivateDns(dns::known(value).then(|| value.to_string())?),
            // Only a wallpaper that is installed
            "wallpaper" => Change::Wallpaper(
                wallpapers_in(&wallpaper_folder()).iter().any(|w| w["path"] == value).then(|| value.to_string())?,
            ),
            "wifi" | "bluetooth" | "mute" | "night" | "volume" | "brightness" => Change::Quick(umfa_quick::Change::parse(key, value)?),
            _ => {
                let id = key.strip_prefix("addresses:").filter(|id| private::is_id(id))?;
                Change::PrivateAddress(id.to_string(), switch()?)
            }
        })
    }

    /// Which place in the state it belongs to
    pub fn place(&self) -> &'static str {
        match self {
            Change::Quick(change) => umfa_quick::place(*change),
            Change::Theme(_) => "theme",
            Change::Accent(_) => "accent",
            Change::Animations(_) => "animations",
            Change::HideDeck(_) => "hidedeck",
            Change::Scale(_) => "scale",
            Change::PointerSize(_) => "pointer",
            Change::Zoom(_) => "pointer",
            Change::RecentFiles(_) => "recent",
            Change::LockAfter(_) => "lock",
            Change::Power(_) => "power",
            Change::Wallpaper(_) => "wallpaper",
            Change::PrivateAddress(..) => "addresses",
            Change::PrivateDns(_) => "dns",
        }
    }
}

type Call = (&'static str, Vec<String>);

fn call(program: &'static str, arguments: &[&str]) -> Call {
    (program, arguments.iter().map(|a| a.to_string()).collect())
}

fn write(file: &str, group: &str, key: &str, value: &str) -> Call {
    call("kwriteconfig6", &["--file", file, "--group", group, "--key", key, value])
}

/// The programs to run for a change, in order (Quick Settings' own are not listed)
pub fn calls(change: &Change) -> Vec<Call> {
    let truth = |on: bool| if on { "true" } else { "false" };
    let reload_windows = call("busctl", &["--user", "--timeout=2", "call", "org.kde.KWin", "/KWin", "org.kde.KWin", "reconfigure"]);
    match change {
        Change::Quick(_) => Vec::new(),
        Change::Theme("automatic") => vec![
            write("kdeglobals", "KDE", "DefaultLightLookAndFeel", "org.umfa.light"),
            write("kdeglobals", "KDE", "DefaultDarkLookAndFeel", "org.umfa.dark"),
            write("kdeglobals", "KDE", "AutomaticLookAndFeel", "true"),
        ],
        Change::Theme(which) => vec![
            write("kdeglobals", "KDE", "AutomaticLookAndFeel", "false"),
            umfa_quick::fade(),
            call("plasma-apply-lookandfeel", &["--apply", &format!("org.umfa.{which}")]),
        ],
        Change::Accent(colour) => vec![call("plasma-apply-colorscheme", &["--accent-color", colour])],
        Change::HideDeck(on) => vec![plasma_script(if *on { DECK_HIDE } else { DECK_SHOW })],
        Change::Animations(on) => vec![write("kdeglobals", "KDE", "AnimationDurationFactor", if *on { "1" } else { "0" }), reload_windows],
        // The screens' names are asked for first (see `apply`)
        Change::Scale(_) => Vec::new(),
        Change::PointerSize(size) => vec![
            call("kwriteconfig6", &["--notify", "--file", "kcminputrc", "--group", "Mouse", "--key", "cursorSize", &size.to_string()]),
            // KWin reads the pointer again when told it changed (5 is that news)
            call("busctl", &["--user", "emit", "/KGlobalSettings", "org.kde.KGlobalSettings", "notifyChange", "ii", "5", "0"]),
        ],
        Change::Zoom(way) => {
            let action = if *way == "in" { "view_zoom_in" } else { "view_actual_size" };
            vec![call("busctl", &["--user", "--timeout=2", "call", "org.kde.kglobalaccel", "/component/kwin", "org.kde.kglobalaccel.Component", "invokeShortcut", "s", action])]
        }
        Change::RecentFiles(on) => vec![write("kactivitymanagerd-pluginsrc", SCORING, "what-to-remember", if *on { "0" } else { "2" })],
        Change::LockAfter(minutes) => {
            let mut steps = vec![write("kscreenlockerrc", "Daemon", "Autolock", truth(*minutes > 0))];
            if *minutes > 0 {
                steps.push(write("kscreenlockerrc", "Daemon", "Timeout", &minutes.to_string()));
            }
            steps.push(call("busctl", &["--user", "--timeout=2", "call", "org.freedesktop.ScreenSaver", "/ScreenSaver", "org.kde.screensaver", "configure"]));
            steps
        }
        Change::Power(mode) => vec![call("powerprofilesctl", &["set", mode])],
        Change::Wallpaper(path) => vec![call("plasma-apply-wallpaperimage", &[path])],
        Change::PrivateAddress(id, on) => vec![("nmcli", private::arguments(id, *on))],
        Change::PrivateDns(choice) => vec![call("pkexec", &[dns::HELPER, choice])],
    }
}

/// What `kscreen-doctor` is told for one size on every screen
pub fn scale_words(screens: &[String], percent: u32) -> Vec<String> {
    screens.iter().map(|name| format!("output.{name}.scale.{}", f64::from(percent) / 100.0)).collect()
}

/// These are only nudges to a running program: their failing changes nothing saved
fn is_nudge(program: &str, arguments: &[String]) -> bool {
    program == "busctl" && arguments.iter().any(|a| a == "reconfigure" || a == "configure" || a == "org.kde.KWin.BlendChanges")
}

pub fn apply(change: &Change) -> Result<(), String> {
    if let Change::Quick(change) = change {
        return umfa_quick::apply(*change);
    }
    if let Change::Scale(percent) = change {
        let failed = || "That could not be changed here.".to_string();
        let names = screens(&ask("kscreen-doctor", &["-j"]).ok_or_else(failed)?).0;
        let words = scale_words(&names, *percent);
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        return ask("kscreen-doctor", &words).filter(|_| !names.is_empty()).map(|_| ()).ok_or_else(failed);
    }
    // Waits for a password, so not under the time limit the rest have
    if let Change::PrivateDns(choice) = change {
        return dns::ask_for(choice);
    }
    for (program, arguments) in calls(change) {
        let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
        if ask(program, &words).is_none() && !is_nudge(program, &arguments) {
            return Err("That could not be changed here.".into());
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- other pages

/// What a button opens: KDE's page for what Umfa has not drawn yet, or another app
pub fn page(what: &str) -> Option<(&'static str, &'static [&'static str])> {
    Some(match what {
        "appearance" => ("kcmshell6", &["kcm_lookandfeel"]),
        "wallpaper" => ("kcmshell6", &["kcm_wallpaper"]),
        "display" => ("kcmshell6", &["kcm_kscreen"]),
        "network" => ("kcmshell6", &["kcm_networkmanagement"]),
        "bluetooth" => ("kcmshell6", &["kcm_bluetooth"]),
        "sound" => ("kcmshell6", &["kcm_pulseaudio"]),
        "history" => ("kcmshell6", &["kcm_recentFiles"]),
        "firewall" => ("kcmshell6", &["kcm_firewall"]),
        "permissions" => ("kcmshell6", &["kcm_app-permissions"]),
        // The tray's Vaults widget, in a window of its own
        "vaults" => ("plasmawindowed", &["org.kde.plasma.vault"]),
        "lock" => ("kcmshell6", &["kcm_screenlocker"]),
        "phone" => ("kcmshell6", &["kcm_kdeconnect"]),
        "apps" => ("kcmshell6", &["kcm_componentchooser"]),
        "accounts" => ("kcmshell6", &["kcm_users"]),
        "power" => ("kcmshell6", &["kcm_powerdevilprofilesconfig"]),
        "all" => ("systemsettings", &[]),
        "store" => ("plasma-discover", &[]),
        _ => return None,
    })
}

pub fn open(what: &str) -> Result<(), String> {
    let (program, arguments) = page(what).ok_or("No such page.")?;
    Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|mut child| {
            // Waited for elsewhere, so it does not linger as a zombie
            std::thread::spawn(move || child.wait());
        })
        .map_err(|_| "That page is not on this computer.".into())
}

// ---------------------------------------------------------------- the preview

/// What a laptop running Umfa might have, for trying the screens elsewhere
pub fn sample() -> Value {
    let mut sample = umfa_quick::sample();
    // Under Settings' own name, below
    sample.as_object_mut().expect("an object").remove("phone");
    for (name, value) in [
        ("theme", json!("dark")),
        ("accent", json!(ACCENTS[0])),
        ("wallpaper", Value::Null),
        ("animations", json!(true)),
        ("hidedeck", json!(true)),
        ("scale", json!(100)),
        ("pointer", json!(POINTERS[0])),
        ("recent", json!(true)),
        ("lock", json!(5)),
        ("power", json!({ "now": "balanced", "modes": MODES })),
        ("dns", json!("off")),
        ("encryption", json!({ "on": true, "change": true })),
        ("firewall", json!(true)),
        ("permissions", json!(true)),
        ("vaults", json!(true)),
        ("phones", phone::sample()),
        ("addresses", json!([
            { "id": "00000000-0000-0000-0000-000000000001", "name": "Home", "on": false },
            { "id": "00000000-0000-0000-0000-000000000002", "name": "Hotel Guest", "on": true },
            { "id": "00000000-0000-0000-0000-000000000003", "name": "Office", "on": false },
        ])),
    ] {
        sample[name] = value;
    }
    sample
}

fn pretend(state: &mut Value, change: &Change) {
    match change {
        Change::Quick(change) => umfa_quick::pretend(state, *change),
        Change::Theme(which) => state["theme"] = json!(which),
        Change::Accent(colour) => state["accent"] = json!(colour),
        Change::Animations(on) => state["animations"] = json!(on),
        Change::HideDeck(on) => state["hidedeck"] = json!(on),
        Change::Scale(percent) => state["scale"] = json!(percent),
        Change::PointerSize(size) => state["pointer"] = json!(size),
        Change::Zoom(_) => {}
        Change::RecentFiles(on) => state["recent"] = json!(on),
        Change::LockAfter(minutes) => state["lock"] = json!(minutes),
        Change::Power(mode) => state["power"]["now"] = json!(mode),
        Change::PrivateDns(choice) => state["dns"] = json!(choice),
        Change::Wallpaper(path) => state["wallpaper"] = json!(path),
        Change::PrivateAddress(id, on) => {
            for network in state["addresses"].as_array_mut().into_iter().flatten() {
                if network["id"] == id.as_str() {
                    network["on"] = json!(on);
                }
            }
        }
    }
}

/// What the screens ask for, in the order they asked
#[derive(PartialEq, Clone)]
pub enum Ask {
    Change(String, String),
    /// The disk's password: the current one, the new one, and the new one again
    DiskPassword(String, String, String),
    /// What to do with a phone, its id, and the files to send, one to a line
    Phone(String, String, String),
    Open(String),
    Refresh,
}

/// A slider being dragged asks far faster than the system answers: of the
/// changes to one setting that are waiting, only the last is made
pub fn latest(waiting: Vec<Ask>) -> Vec<Ask> {
    let mut kept: Vec<Ask> = Vec::new();
    for ask in waiting {
        if let Ask::Change(key, _) = &ask {
            kept.retain(|k| !matches!(k, Ask::Change(other, _) if other == key));
        }
        kept.push(ask);
    }
    kept
}

/// Reads and changes, for real or, in the preview, partly pretended.
///
/// The preview (`UMFA_SETTINGS_PREVIEW=1`) fills in what this computer does not
/// have with sample values, which change nothing. `=all` makes everything a sample.
pub struct Session {
    preview: bool,
    everything: bool,
    pretended: Value,
    /// The places that are samples, as of the last reading
    samples: Vec<String>,
}

impl Session {
    /// `theme` is the one the preview starts in, "light" or "dark"
    pub fn new(preview: Option<&str>, theme: Option<&str>) -> Self {
        let mut pretended = sample();
        if let Some(theme @ ("light" | "dark")) = theme {
            pretended["theme"] = json!(theme);
        }
        Session { preview: preview.is_some_and(|p| !p.is_empty()), everything: preview == Some("all"), pretended, samples: Vec::new() }
    }

    /// Should the app itself be dark, with `state` as just read
    pub fn dark(&self, state: &Value) -> bool {
        match state["theme"].as_str() {
            Some("light") => false,
            Some("dark") => true,
            _ => dark(),
        }
    }

    pub fn state(&mut self) -> Value {
        let mut state = state();
        self.samples.clear();
        if self.preview {
            for (place, value) in self.pretended.as_object().into_iter().flatten() {
                if self.everything || state[place].is_null() {
                    state[place] = value.clone();
                    self.samples.push(place.clone());
                }
            }
        }
        state["samples"] = json!(self.samples);
        state
    }

    pub fn change(&mut self, key: &str, value: &str) -> Result<(), String> {
        let change = Change::parse(key, value).ok_or("That is not a setting.")?;
        if self.samples.iter().any(|s| s == change.place()) {
            pretend(&mut self.pretended, &change);
            return Ok(());
        }
        apply(&change)
    }

    /// Passwords are not a setting with a value to show, so not a `Change`
    pub fn change_disk_password(&mut self, current: &str, new: &str, again: &str) -> Result<(), String> {
        encryption::check(current, new, again)?;
        if self.samples.iter().any(|s| s == "encryption") {
            // The preview refuses "wrong", to show what that looks like
            return if current == "wrong" { Err(encryption::WRONG.into()) } else { Ok(()) };
        }
        encryption::ask_for(current, new)
    }

    /// Pairing, ringing and sending; gives what to say when it is done
    pub fn phone(&mut self, what: &str, id: &str, files: &str) -> Result<Option<String>, String> {
        if self.samples.iter().any(|s| s == "phones") {
            phone::calls(what, id, files).ok_or("That cannot be done.")?;
            phone::pretend(&mut self.pretended["phones"], what, id);
        } else {
            phone::run(what, id, files)?;
        }
        Ok(phone::done(what, files))
    }

    /// A page is only opened for real
    pub fn open(&self, what: &str) -> Result<(), String> {
        if self.everything {
            return Err(format!("Preview: this would open {what}."));
        }
        open(what)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lets_only_known_values_through() {
        assert_eq!(Change::parse("theme", "automatic"), Some(Change::Theme("automatic")));
        assert_eq!(Change::parse("lock", "0"), Some(Change::LockAfter(0)));
        assert_eq!(Change::parse("volume", "40"), Some(Change::Quick(umfa_quick::Change::Volume(40))));
        for (key, value) in [("theme", "x"), ("accent", "#000000"), ("lock", "7"), ("power", "turbo"), ("wallpaper", "/etc/passwd"), ("dark", "on"), ("rm", "-rf")] {
            assert_eq!(Change::parse(key, value), None, "{key} {value}");
        }
    }

    #[test]
    fn says_what_it_would_run() {
        let line = |c: Change| calls(&c).into_iter().map(|(p, a)| format!("{p} {}", a.join(" "))).collect::<Vec<_>>();
        assert_eq!(line(Change::Theme("light")).last().unwrap(), "plasma-apply-lookandfeel --apply org.umfa.light");
        assert!(line(Change::Theme("automatic")).last().unwrap().ends_with("AutomaticLookAndFeel true"));
        assert_eq!(line(Change::LockAfter(0)).len(), 2);
        assert_eq!(line(Change::LockAfter(10)).len(), 3);
    }

    #[test]
    fn reads_what_kde_and_the_system_write() {
        assert_eq!(hex("255,204,0").as_deref(), Some("#ffcc00"));
        assert_eq!(hex(""), None);
        let kept = "[Containments][1]\nImage=no\n[Containments][1][Wallpaper][org.kde.image][General]\nImage=file:///usr/share/wallpapers/Umfa/\n";
        assert_eq!(wallpaper_in(kept).as_deref(), Some("/usr/share/wallpapers/Umfa"));
        assert_eq!(modes_in("  performance:\n    Driver: x\n* balanced:\n  power-saver:\n"), ["power-saver", "balanced", "performance"]);
        assert_eq!(field("PRETTY_NAME=\"Umfa 26.04\"\n", "PRETTY_NAME"), Some("Umfa 26.04"));
        assert_eq!(field("MemTotal:  4000 kB", "MemTotal"), Some("4000 kB"));
        assert!(firewall_in("# ufw.conf\nENABLED=yes\nLOGLEVEL=low\n"));
        assert!(!firewall_in("ENABLED=no\n") && !firewall_in(""));
    }

    #[test]
    fn sizes_the_screens_and_the_pointer() {
        let said = r#"{"outputs":[{"name":"HDMI-1","enabled":false,"scale":2},{"name":"eDP-1","enabled":true,"scale":1.25}]}"#;
        assert_eq!(screens(said), (vec!["eDP-1".to_string()], Some(125)));
        assert_eq!(screens("nonsense"), (Vec::new(), None));
        assert_eq!(scale_words(&["eDP-1".to_string()], 150), ["output.eDP-1.scale.1.5"]);
        assert_eq!(Change::parse("scale", "125"), Some(Change::Scale(125)));
        assert_eq!(Change::parse("pointer", "48"), Some(Change::PointerSize(48)));
        for (key, value) in [("scale", "400"), ("pointer", "36"), ("zoom", "out of here")] {
            assert_eq!(Change::parse(key, value), None, "{key} {value}");
        }
        assert!(calls(&Change::Zoom("in"))[0].1.ends_with(&["view_zoom_in".to_string()]));
    }

    #[test]
    fn asks_plasma_about_the_deck() {
        assert_eq!(hides("s \"dodgewindows\\n\"\n"), Some(true));
        assert_eq!(hides("s \"autohide\\n\"\n"), Some(true));
        assert_eq!(hides("s \"none\\n\"\n"), Some(false));
        assert_eq!(hides("s \"\""), None);
        assert_eq!(hides(""), None);
        assert_eq!(Change::parse("hidedeck", "off"), Some(Change::HideDeck(false)));
        let (program, words) = calls(&Change::HideDeck(true)).remove(0);
        assert_eq!(program, "busctl");
        assert!(words.last().unwrap().ends_with("hiding = 'dodgewindows';"));
    }

    #[test]
    fn a_preview_pretends_only_where_there_is_nothing() {
        let mut session = Session::new(Some("all"), None);
        session.state();
        session.change("theme", "light").unwrap();
        let now = session.state();
        assert_eq!(now["theme"], "light");
        assert!(!session.dark(&now));
        assert!(session.open("display").is_err());
    }

    #[test]
    fn keeps_only_the_newest_of_a_dragged_slider() {
        let set = |key: &str, value: &str| Ask::Change(key.into(), value.into());
        let waiting = vec![set("volume", "10"), set("wifi", "off"), set("volume", "30"), Ask::Refresh];
        assert!(latest(waiting) == [set("wifi", "off"), set("volume", "30"), Ask::Refresh]);
    }
}
