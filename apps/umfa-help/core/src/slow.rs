//! A slow computer: what is busy now, from Monitor's readings, and what starts
//! by itself. Looking needs no password, and nothing here needs one.

use crate::space::{drive, folder, live, Space};
use crate::{line, open, run_all, Check};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::Duration;
use umfa_quick::ask;

type Finding = crate::Finding<Fix>;

/// Memory fuller than this, in percent, slows everything
const CROWDED: f64 = 90.0;
/// One app using this much of the whole processor is worth naming
const BUSY: f64 = 40.0;
const LONG_UP: u64 = 14;

/// An app that may be closed, and what it takes
#[derive(Clone, Debug, PartialEq, Default)]
pub struct App {
    pub pid: u32,
    pub start: u64,
    pub name: String,
    pub processor: f64,
    pub memory: u64,
}

/// Something that starts when the person logs in
#[derive(Clone, Debug, PartialEq)]
pub struct Start {
    pub file: String,
    pub name: String,
    pub on: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Slow {
    /// "power-saver", "balanced" or "performance"; empty where there is no choice
    pub power: String,
    pub processor: f64,
    pub memory: f64,
    pub disk_full: bool,
    pub days_up: u64,
    pub apps: Vec<App>,
    pub startup: Vec<Start>,
}

/// The name in a menu or autostart entry, and whether it is switched on
pub fn entry(text: &str) -> Option<(String, bool)> {
    let group = text.lines().skip_while(|l| l.trim() != "[Desktop Entry]").skip(1).take_while(|l| !l.starts_with('['));
    let (mut name, mut on) = (None, true);
    for row in group {
        match row.split_once('=') {
            Some((key, value)) if key.trim() == "Name" => name = name.or_else(|| Some(value.trim().to_string())),
            Some((key, value)) if key.trim() == "Hidden" => on = value.trim() != "true",
            _ => {}
        }
    }
    Some((name?, on))
}

/// The entry switched on or off, everything else as it was
pub fn switched(text: &str, on: bool) -> String {
    let mut out = String::new();
    for row in text.lines().filter(|l| !l.split_once('=').is_some_and(|(key, _)| key.trim() == "Hidden")) {
        out += row;
        out += "\n";
        if row.trim() == "[Desktop Entry]" && !on {
            out += "Hidden=true\n";
        }
    }
    out
}

/// The person's own autostart folder. The system's parts of the desktop are not listed
fn starts() -> PathBuf {
    let config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    config.join("autostart")
}

fn startup() -> Vec<Start> {
    let mut found: Vec<Start> = std::fs::read_dir(starts())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let file = e.file_name().into_string().ok().filter(|f| f.ends_with(".desktop"))?;
            let (name, on) = entry(&std::fs::read_to_string(e.path()).ok()?)?;
            Some(Start { file, name, on })
        })
        .collect();
    found.sort_by_key(|s| s.name.to_lowercase());
    found
}

/// Monitor's apps that the person could close, from two readings a moment apart
fn busy() -> (f64, f64, Vec<App>) {
    let mut monitor = umfa_monitor_core::Monitor::new(false);
    monitor.read();
    std::thread::sleep(Duration::from_millis(1000));
    let now = monitor.read();
    let number = |v: &Value| v.as_f64().unwrap_or(0.0);
    let apps = now["apps"]
        .as_array()
        .into_iter()
        .flatten()
        // Not this app, and nothing that belongs to the system
        .filter(|a| a["why"] == "" && a["program"] != "umfa-help")
        .map(|a| App {
            pid: a["pid"].as_u64().unwrap_or(0) as u32,
            start: a["start"].as_str().and_then(|s| s.parse().ok()).unwrap_or(0),
            name: a["name"].as_str().unwrap_or("").to_string(),
            processor: number(&a["cpu"]),
            memory: a["memory"].as_u64().unwrap_or(0),
        })
        .collect();
    (number(&now["cpu"]["percent"]), number(&now["memory"]["percent"]), apps)
}

pub fn read() -> Slow {
    let (processor, memory, apps) = busy();
    let (total, free) = drive(&folder("DOCUMENTS", "Documents").parent().map_or_else(|| "/".into(), |p| p.to_string_lossy().into_owned()));
    let up = std::fs::read_to_string("/proc/uptime").unwrap_or_default().split_whitespace().next().and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
    let power = ask("powerprofilesctl", &["get"]).map(|p| p.trim().to_string()).unwrap_or_default();
    Slow { power, processor, memory, disk_full: Space { total, free, live: live(), ..Space::default() }.full(), days_up: up as u64 / 86_400, apps, startup: startup() }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    Power(&'static str),
    /// Ask an app to close
    Close { pid: u32, start: u64 },
    /// To the Disk space page
    MakeRoom,
    Monitor,
}

const PROCESSOR: usize = 0;
const MEMORY: usize = 1;
const DISK: usize = 2;
const POWER: usize = 3;

fn way(now: &Slow, at: Option<(usize, &str, &str)>) -> Vec<Value> {
    let processor = format!("{:.0}% busy", now.processor);
    let memory = format!("{:.0}% used", now.memory);
    let power = match now.power.as_str() {
        "power-saver" => "Saving",
        "performance" => "Performance",
        _ => "Normal",
    };
    // These stand side by side, not one after another: the others are not "unreached"
    [("cpu", "Processor", processor.as_str()), ("box", "Memory", memory.as_str()), ("space", "Disk", "Has room"), ("power", "Power", power)]
        .iter()
        .enumerate()
        .map(|(i, &(picture, name, how))| match at {
            Some((place, name_there, how_there)) if i == place => crate::stop(picture, name_there, how_there, "bad"),
            _ => crate::stop(picture, name, how, "ok"),
        })
        .collect()
}

pub fn diagnose(now: &Slow) -> Finding {
    if now.power == "power-saver" {
        return Finding::wrong("Power saving is slowing it down", "The computer is set to save power.", "That makes it slower on purpose. Normal power uses a little more battery.",
                              way(now, Some((POWER, "Power", "Saving")))).with("Use normal power", Fix::Power("balanced"));
    }
    if now.disk_full {
        return Finding::wrong("The disk is nearly full", "A full disk slows everything down.", "Free some space first.", way(now, Some((DISK, "Disk", "Nearly full"))))
            .with("Make room", Fix::MakeRoom);
    }
    let close = |app: &App| Fix::Close { pid: app.pid, start: app.start };
    let save = "Save your work in it first. It is asked to close, as when you close it yourself.";
    if now.memory >= CROWDED {
        let how = format!("{:.0}% used", now.memory);
        let found = Finding::wrong("The memory is nearly full", "There is too much open at once.", "Close what you are not using.", way(now, Some((MEMORY, "Memory", &how))));
        return match now.apps.iter().max_by_key(|a| a.memory) {
            Some(app) => Finding { head: format!("{} is using the most memory.", app.name), detail: save.into(), ..found }.with(format!("Close {}", app.name), close(app)),
            None => found,
        };
    }
    if let Some(app) = now.apps.iter().filter(|a| a.processor >= BUSY).max_by(|a, b| a.processor.total_cmp(&b.processor)) {
        let how = format!("{:.0}% busy", now.processor);
        return Finding::wrong(&format!("{} is keeping the computer busy", app.name), &format!("It is using {:.0}% of the processor.", app.processor),
                              &format!("If it is doing something you asked for, wait. {save}"), way(now, Some((PROCESSOR, "Processor", &how))))
            .with(format!("Close {}", app.name), close(app)).maybe();
    }
    if now.days_up >= LONG_UP {
        return Finding::wrong("The computer has not restarted in a while", &format!("It has been on for {} days.", now.days_up), "Restarting clears what has piled up.",
                              way(now, Some((MEMORY, "Memory", "Long running"))))
            .steps(&["Save your work.", "Restart the computer."]).maybe();
    }
    let below = if now.startup.is_empty() { "" } else { " Below is what starts with the computer." };
    Finding::fine("Nothing is slowing it down right now", &format!("The processor is {:.0}% busy and memory {:.0}% used.", now.processor, now.memory),
                  &format!("Slow at other times? Open this page while it is slow.{below}"), way(now, None))
        .with("Open Monitor", Fix::Monitor)
}

pub fn sample(which: &str) -> Option<Slow> {
    let app = |name: &str, processor, memory| App { pid: 4000, start: 1, name: name.into(), processor, memory };
    let start = |name: &str, on| Start { file: format!("{}.desktop", name.to_lowercase()), name: name.into(), on };
    let fine = Slow { power: "balanced".into(), processor: 12.0, memory: 54.0, apps: vec![app("Firefox", 6.0, 900_000_000)], startup: vec![start("Chat", true), start("Cloud drive", true)], ..Slow::default() };
    Some(match which {
        "power-saver" => Slow { power: "power-saver".into(), ..fine },
        "memory" => Slow { memory: 96.0, ..fine },
        "busy-app" => Slow { processor: 92.0, apps: vec![app("Firefox", 81.0, 900_000_000)], ..fine },
        "long-up" => Slow { days_up: 23, ..fine },
        "slow-ok" => fine,
        _ => return None,
    })
}

pub struct Checks;

impl Check for Checks {
    type State = Slow;
    type Fix = Fix;

    const LIST: &'static str = "Starts with the computer";

    fn sample(which: &str) -> Option<Slow> {
        sample(which)
    }

    fn well() -> Slow {
        sample("slow-ok").unwrap_or_default()
    }

    fn read() -> Slow {
        read()
    }

    fn diagnose(now: &Slow) -> Finding {
        diagnose(now)
    }

    fn run(fix: &Fix) -> bool {
        let done = match fix {
            Fix::Power(mode) => run_all(&[line(&["powerprofilesctl", "set", mode])], Duration::from_secs(10)),
            Fix::Close { pid, start } => umfa_monitor_core::end(*pid, *start, false).is_ok(),
            Fix::Monitor => return open(&["umfa-monitor"]),
            Fix::MakeRoom => return true,
        };
        // An app takes a moment to close
        std::thread::sleep(Duration::from_millis(2000));
        done
    }

    fn undone(fix: &Fix, before: &Slow) -> Option<Fix> {
        match fix {
            Fix::Power(_) if before.power == "power-saver" => Some(Fix::Power("power-saver")),
            _ => None,
        }
    }

    fn pretend(now: &mut Slow, fix: &Fix) {
        match fix {
            Fix::Power(mode) => now.power = mode.to_string(),
            Fix::Close { pid, .. } => {
                now.apps.retain(|a| a.pid != *pid);
                (now.memory, now.processor) = (48.0, 9.0);
            }
            _ => {}
        }
    }

    fn opens(fix: &Fix) -> bool {
        matches!(fix, Fix::Monitor | Fix::MakeRoom)
    }

    fn goto(fix: &Fix) -> Option<&'static str> {
        (*fix == Fix::MakeRoom).then_some("space")
    }

    /// Switches one of the things that start by themselves
    fn pick(now: &mut Slow, file: &str, real: bool) {
        let Some(start) = now.startup.iter_mut().find(|s| s.file == file) else { return };
        let on = !start.on;
        if real {
            let path = starts().join(&start.file);
            let written = std::fs::read_to_string(&path).and_then(|text| std::fs::write(&path, switched(&text, on)));
            if written.is_err() {
                return;
            }
        }
        start.on = on;
    }

    fn items(now: &Slow) -> Vec<Value> {
        now.startup.iter().map(|s| json!([s.file, s.name, s.on])).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_a_start_off_and_on_again_leaving_the_rest() {
        let text = "[Desktop Entry]\nName=Chat\nExec=chat\n[Desktop Action x]\nName=Other\n";
        let off = switched(text, false);
        assert_eq!(entry(&off), Some(("Chat".into(), false)));
        assert_eq!(switched(&off, true), text);
    }

    #[test]
    fn names_one_thing_at_a_time() {
        let action = |which: &str| diagnose(&sample(which).unwrap()).action.map(|a| a.1);
        assert_eq!(action("power-saver"), Some(Fix::Power("balanced")));
        assert_eq!(action("memory"), Some(Fix::Close { pid: 4000, start: 1 }));
        assert_eq!(action("busy-app"), Some(Fix::Close { pid: 4000, start: 1 }));
        assert_eq!(action("slow-ok"), Some(Fix::Monitor));
        assert!(diagnose(&sample("slow-ok").unwrap()).fine && !diagnose(&sample("long-up").unwrap()).fine);
    }
}
