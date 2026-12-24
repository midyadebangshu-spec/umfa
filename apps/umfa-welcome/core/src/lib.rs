//! Everything the welcome screen does to the system, with no Qt in it.

use std::io::{self, Write};
use std::process::{Child, Command, Stdio};

/// (name shown to the user, language code, country code)
pub const LANGUAGES: &[(&str, &str, &str)] = &[
    ("English (United States)", "en", "US"),
    ("English (United Kingdom)", "en", "GB"),
    ("English (India)", "en", "IN"),
    ("বাংলা", "bn", "IN"),
    ("हिन्दी", "hi", "IN"),
    ("தமிழ்", "ta", "IN"),
    ("తెలుగు", "te", "IN"),
    ("मराठी", "mr", "IN"),
    ("Español", "es", "ES"),
    ("Français", "fr", "FR"),
    ("Deutsch", "de", "DE"),
    ("Italiano", "it", "IT"),
    ("Português (Brasil)", "pt", "BR"),
    ("Русский", "ru", "RU"),
    ("العربية", "ar", "EG"),
    ("简体中文", "zh", "CN"),
    ("日本語", "ja", "JP"),
    ("한국어", "ko", "KR"),
];

#[derive(Debug, Clone, PartialEq)]
pub enum Network {
    Wired { connected: bool },
    Wifi { ssid: String, secured: bool, connected: bool },
}

impl Network {
    pub fn label(&self) -> String {
        let state = |c: &bool| if *c { " (connected)" } else { "" };
        match self {
            Network::Wired { connected } => format!("Wired network{}", state(connected)),
            Network::Wifi { ssid, connected, .. } => format!("Wi-Fi: {ssid}{}", state(connected)),
        }
    }

    pub fn connected(&self) -> bool {
        match self {
            Network::Wired { connected } | Network::Wifi { connected, .. } => *connected,
        }
    }
}

/// Split one line of `nmcli -t` output; nmcli escapes ':' and '\' with a backslash.
fn fields(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.last_mut().unwrap().extend(chars.next()),
            ':' => out.push(String::new()),
            _ => out.last_mut().unwrap().push(c),
        }
    }
    out
}

/// Parse `nmcli -t -f TYPE,STATE device status`.
pub fn parse_wired(output: &str) -> Vec<Network> {
    output
        .lines()
        .map(fields)
        .filter(|f| f.len() == 2 && f[0] == "ethernet")
        .map(|f| Network::Wired { connected: f[1] == "connected" })
        .collect()
}

/// Parse `nmcli -t -f IN-USE,SECURITY,SSID device wifi list`, one entry per network name.
pub fn parse_wifi(output: &str) -> Vec<Network> {
    let mut list: Vec<Network> = Vec::new();
    for f in output.lines().map(fields).filter(|f| f.len() == 3 && !f[2].is_empty()) {
        let (in_use, secured, name) = (f[0] == "*", !f[1].is_empty() && f[1] != "--", &f[2]);
        match list.iter_mut().find(|n| matches!(n, Network::Wifi { ssid, .. } if ssid == name)) {
            Some(Network::Wifi { connected, .. }) => *connected |= in_use,
            _ => list.push(Network::Wifi { ssid: name.clone(), secured, connected: in_use }),
        }
    }
    list
}

fn nmcli(args: &[&str]) -> String {
    Command::new("nmcli")
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

pub fn networks() -> Vec<Network> {
    let mut list = parse_wired(&nmcli(&["-t", "-f", "TYPE,STATE", "device", "status"]));
    list.extend(parse_wifi(&nmcli(&["-t", "-f", "IN-USE,SECURITY,SSID", "device", "wifi", "list"])));
    list
}

/// Join a Wi-Fi network. The password goes through stdin so it never shows in the process list.
pub fn connect_wifi(ssid: &str, password: &str) -> io::Result<Child> {
    let mut command = Command::new("nmcli");
    if !password.is_empty() {
        command.arg("--ask");
    }
    let mut child = command
        .args(["device", "wifi", "connect", ssid])
        .stdin(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        writeln!(stdin, "{password}")?;
    }
    Ok(child)
}

/// Kubuntu's helper generates the locale and sets the keyboard. Extra language packs need internet.
pub fn set_language(index: usize, online: bool) -> io::Result<Child> {
    let (_, language, country) = LANGUAGES
        .get(index)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no such language"))?;
    Command::new("sudo")
        .args(["/usr/libexec/change-system-language", language, country])
        .arg(if online { "y" } else { "n" })
        .spawn()
}

pub fn start_installer() -> io::Result<Child> {
    Command::new("xhost").arg("si:localuser:root").status()?;
    Command::new("sudo")
        .args(["QT_QPA_PLATFORMTHEME=kde", "calamares", "-D8"])
        .spawn()
}

/// Ending this temporary compositor lets the live session script go on to the desktop.
pub fn start_desktop() -> io::Result<()> {
    Command::new("killall").arg("kwin_wayland").status().map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wired_devices_only() {
        let out = "wifi:disconnected\nethernet:connected\nloopback:connected (externally)\n";
        assert_eq!(parse_wired(out), vec![Network::Wired { connected: true }]);
    }

    #[test]
    fn wifi_names_are_unescaped_and_merged() {
        let out = " :WPA2:Cafe\\: 2nd floor\n*:WPA2:Home\n :WPA2:Home\n ::Open\n :WPA2:\n";
        let wifi = |s: &str, secured, connected| Network::Wifi { ssid: s.into(), secured, connected };
        assert_eq!(
            parse_wifi(out),
            vec![wifi("Cafe: 2nd floor", true, false), wifi("Home", true, true), wifi("Open", false, false)]
        );
    }
}
