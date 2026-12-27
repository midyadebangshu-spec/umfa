//! Everything the first-run screens do to the system, with no Qt in it.

use std::io;
use std::path::PathBuf;
use std::process::{Child, Command};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Level {
    Lite,
    Balanced,
    Full,
}

impl Level {
    pub fn name(self) -> &'static str {
        match self {
            Level::Lite => "Lite",
            Level::Balanced => "Balanced",
            Level::Full => "Full",
        }
    }

    pub fn from_name(name: &str) -> Option<Level> {
        [Level::Lite, Level::Balanced, Level::Full].into_iter().find(|l| l.name() == name)
    }
}

// Installed memory reads a little under the advertised size, hence 6 and 14 rather than 8 and 16.
pub fn pick_level(ram_gib: f64, accelerated: bool) -> Level {
    if !accelerated || ram_gib < 6.0 {
        Level::Lite
    } else if ram_gib < 14.0 {
        Level::Balanced
    } else {
        Level::Full
    }
}

pub fn ram_gib(meminfo: &str) -> f64 {
    meminfo
        .lines()
        .find_map(|l| l.strip_prefix("MemTotal:"))
        .and_then(|l| l.split_whitespace().next())
        .and_then(|kb| kb.parse::<f64>().ok())
        .map_or(0.0, |kb| kb / 1024.0 / 1024.0)
}

/// Graphics drivers that draw on the processor, so effects are expensive.
pub fn is_software_driver(driver: &str) -> bool {
    ["bochs-drm", "bochs", "qxl", "cirrus", "simpledrm", "simple-framebuffer", "vboxvideo"].contains(&driver)
}

fn accelerated() -> bool {
    let Ok(nodes) = std::fs::read_dir("/sys/class/drm") else { return false };
    nodes.flatten().any(|node| {
        node.file_name().to_string_lossy().starts_with("renderD")
            && std::fs::read_link(node.path().join("device/driver"))
                .ok()
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                .is_some_and(|driver| !is_software_driver(&driver))
    })
}

pub fn detect_level() -> Level {
    let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    pick_level(ram_gib(&meminfo), accelerated())
}

/// (file, group, key, value) for KDE's own switches.
pub fn level_settings(level: Level) -> [(&'static str, &'static str, &'static str, &'static str); 5] {
    let lite = level == Level::Lite;
    let on = if lite { "false" } else { "true" };
    [
        ("kwinrc", "Plugins", "blurEnabled", on),
        ("kwinrc", "Plugins", "contrastEnabled", on),
        ("kwinrc", "Effect-blur", "BlurStrength", if level == Level::Full { "12" } else { "6" }),
        ("kdeglobals", "KDE", "AnimationDurationFactor", if lite { "0.25" } else { "1" }),
        ("baloofilerc", "General", "only basic indexing", if lite { "true" } else { "false" }),
    ]
}

fn write_config(file: &str, group: &str, key: &str, value: &str) -> io::Result<()> {
    Command::new("kwriteconfig6")
        .args(["--file", file, "--group", group, "--key", key, value])
        .status()
        .map(|_| ())
}

/// `choice` is "Automatic" or a level name; returns the level that was applied.
pub fn apply_level(choice: &str) -> io::Result<Level> {
    let level = Level::from_name(choice).unwrap_or_else(detect_level);
    for (file, group, key, value) in level_settings(level) {
        write_config(file, group, key, value)?;
    }
    // Screens of our own read the level from here
    write_config("umfarc", "General", "VisualLevel", level.name())?;
    write_config("umfarc", "General", "VisualChoice", choice)?;
    // Makes a running window manager pick the change up; harmless if there is none
    let _ = Command::new("busctl")
        .args(["--user", "call", "org.kde.KWin", "/KWin", "org.kde.KWin", "reconfigure"])
        .status();
    Ok(level)
}

pub fn set_theme(dark: bool) -> io::Result<Child> {
    let theme = if dark { "org.umfa.dark" } else { "org.umfa.light" };
    Command::new("plasma-apply-lookandfeel").args(["--apply", theme]).spawn()
}

pub const AUTO_UPDATE_FILE: &str = "/etc/apt/apt.conf.d/20auto-upgrades";

pub fn auto_updates_enabled(config: &str) -> bool {
    config
        .lines()
        .any(|l| l.starts_with("APT::Periodic::Unattended-Upgrade") && l.contains("\"1\""))
}

pub fn auto_updates() -> bool {
    auto_updates_enabled(&std::fs::read_to_string(AUTO_UPDATE_FILE).unwrap_or_default())
}

/// Needs an administrator, so the system asks for the password.
pub fn set_auto_updates(on: bool) -> io::Result<Child> {
    Command::new("pkexec")
        .args(["/usr/libexec/umfa-auto-updates", if on { "on" } else { "off" }])
        .spawn()
}

/// (name, address the search words are added to). The first is the default.
/// Used by the home screen's search bar only; Firefox keeps its own setting.
pub const ENGINES: &[(&str, &str)] = &[
    ("DuckDuckGo", "https://duckduckgo.com/?q="),
    ("Google", "https://www.google.com/search?q="),
    ("Bing", "https://www.bing.com/search?q="),
    ("Brave Search", "https://search.brave.com/search?q="),
    ("Startpage", "https://www.startpage.com/sp/search?query="),
];

pub fn set_engine(name: &str) -> io::Result<()> {
    let (name, url) = ENGINES
        .iter()
        .find(|e| e.0 == name)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "unknown search engine"))?;
    write_config("umfarc", "Search", "Engine", name)?;
    write_config("umfarc", "Search", "Url", url)
}

pub fn open(what: &str) -> io::Result<Child> {
    let command = match what {
        "files" => "dolphin",
        "store" => "plasma-discover",
        "settings" => "systemsettings",
        "bring" => "umfa-bring",
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "unknown place")),
    };
    Command::new(command).spawn()
}

/// Whether there is a drive to bring files over from
pub fn windows_drive() -> bool {
    !umfa_bring_core::drives::list().is_empty()
}

fn done_marker() -> PathBuf {
    let config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")
    });
    config.join("umfa/first-run-done")
}

/// The live system keeps its root in memory on top of the image.
pub fn is_live(mounts: &str) -> bool {
    mounts.lines().any(|l| {
        let mut f = l.split_whitespace().skip(1);
        f.next() == Some("/") && f.next() == Some("overlay")
    })
}

pub fn should_show() -> bool {
    !done_marker().exists() && !is_live(&std::fs::read_to_string("/proc/mounts").unwrap_or_default())
}

pub fn mark_done() -> io::Result<()> {
    let marker = done_marker();
    if let Some(dir) = marker.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(marker, "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_follow_memory_and_graphics() {
        assert_eq!(pick_level(3.7, true), Level::Lite);
        assert_eq!(pick_level(32.0, false), Level::Lite);
        assert_eq!(pick_level(7.6, true), Level::Balanced);
        assert_eq!(pick_level(15.4, true), Level::Full);
        assert_eq!(ram_gib("MemTotal:        4194304 kB\n"), 4.0);
        assert!(is_software_driver("qxl") && !is_software_driver("i915"));
    }

    #[test]
    fn lite_turns_effects_off() {
        let lite = level_settings(Level::Lite);
        assert_eq!(lite[0].3, "false");
        assert_eq!(lite[3].3, "0.25");
        assert_eq!(level_settings(Level::Full)[0].3, "true");
        assert_eq!(Level::from_name("Automatic"), None);
    }

    #[test]
    fn duckduckgo_is_the_default() {
        assert_eq!(ENGINES[0].0, "DuckDuckGo");
        assert!(ENGINES.iter().all(|e| e.1.starts_with("https://") && e.1.ends_with('=')));
        assert!(set_engine("nope").is_err());
    }

    #[test]
    fn reads_update_setting_and_live_root() {
        assert!(auto_updates_enabled("APT::Periodic::Unattended-Upgrade \"1\";\n"));
        assert!(!auto_updates_enabled("APT::Periodic::Unattended-Upgrade \"0\";\n"));
        assert!(is_live("overlay / overlay rw 0 0\n"));
        assert!(!is_live("/dev/sda2 / btrfs rw 0 0\noverlay /var/lib/x overlay rw 0 0\n"));
    }
}
