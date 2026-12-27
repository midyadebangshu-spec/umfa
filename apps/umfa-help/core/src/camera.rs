//! The camera: is one there, did it start, is something else holding it, and was
//! an app told it may not use it. Camera names are shown on the screen only.

use crate::space::HELPER;
use crate::{line, run_all, Check};
use serde_json::Value;
use std::path::Path;
use std::time::Duration;
use umfa_quick::ask;

type Finding = crate::Finding<Fix>;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Camera {
    /// The cameras' names
    pub cameras: Vec<String>,
    /// A camera is in a USB socket, whether or not it started
    pub plugged: bool,
    /// The driver for USB cameras is loaded
    pub driver: bool,
    /// The program that has a camera open
    pub used_by: Option<String>,
    /// An app that was told no: its id and name
    pub denied: Option<(String, String)>,
}

/// The first app `flatpak permissions devices camera` says may not use it
pub fn denied(rows: &str) -> Option<String> {
    rows.lines().find_map(|row| {
        let words: Vec<&str> = row.split_whitespace().collect();
        match words[..] {
            ["devices", "camera", app, "no", ..] => Some(app.to_string()),
            _ => None,
        }
    })
}

fn read_line(path: impl AsRef<Path>) -> String {
    std::fs::read_to_string(path).unwrap_or_default().trim().to_string()
}

fn entries(folder: &str) -> impl Iterator<Item = std::fs::DirEntry> {
    std::fs::read_dir(folder).into_iter().flatten().flatten()
}

/// The person's own program that holds a camera open
fn holder() -> Option<String> {
    entries("/proc").find_map(|process| {
        let number = process.file_name().into_string().ok()?;
        number.parse::<u32>().ok()?;
        let open = entries(&format!("/proc/{number}/fd")).any(|fd| std::fs::read_link(fd.path()).is_ok_and(|to| to.to_string_lossy().starts_with("/dev/video")));
        if !open {
            return None;
        }
        let name = read_line(format!("/proc/{number}/comm"));
        // The sound and picture system holds it for apps, without saying which
        Some(if ["pipewire", "wireplumber"].contains(&name.as_str()) { "Another app".to_string() } else { name })
    })
}

/// An app's name from its menu entry, else the last part of its id
fn app_name(id: &str) -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    [format!("{home}/.local/share/flatpak"), "/var/lib/flatpak".to_string()]
        .iter()
        .find_map(|base| {
            let entry = std::fs::read_to_string(format!("{base}/exports/share/applications/{id}.desktop")).ok()?;
            entry.lines().find_map(|row| row.strip_prefix("Name=")).map(str::to_string)
        })
        .unwrap_or_else(|| id.rsplit('.').next().unwrap_or(id).to_string())
}

pub fn read() -> Camera {
    let mut cameras: Vec<String> = entries("/sys/class/video4linux")
        // A camera shows up more than once; the first of each is the picture
        .filter(|video| read_line(video.path().join("index")) == "0")
        .map(|video| read_line(video.path().join("name")))
        .collect();
    cameras.sort();
    let plugged = entries("/sys/bus/usb/devices").any(|device| read_line(device.path().join("bInterfaceClass")) == "0e");
    let used_by = if cameras.is_empty() { None } else { holder() };
    let denied = ask("flatpak", &["permissions", "devices", "camera"]).as_deref().and_then(denied).map(|id| {
        let name = app_name(&id);
        (id, name)
    });
    Camera { cameras, plugged, driver: Path::new("/sys/module/uvcvideo").exists(), used_by, denied }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    Driver,
    Allow(String),
    Deny(String),
}

impl Fix {
    pub fn commands(&self) -> Vec<Vec<String>> {
        let permit = |app: &str, answer: &str| vec![line(&["flatpak", "permission-set", "devices", "camera", app, answer])];
        match self {
            Fix::Driver => vec![line(&["pkexec", HELPER, "camera-driver"])],
            Fix::Allow(app) => permit(app, "yes"),
            Fix::Deny(app) => permit(app, "no"),
        }
    }
}

const DRIVER: usize = 1;
const APP: usize = 2;

fn way(now: &Camera, at: Option<(usize, &str, &str)>) -> Vec<Value> {
    let name = now.cameras.first().map_or("Plugged in", String::as_str);
    crate::way(&[("camera", "Camera", name), ("computer", "This computer", "Sees it"), ("app", "Apps", "Can use it")], at)
}

pub fn diagnose(now: &Camera) -> Finding {
    if now.cameras.is_empty() {
        if !now.plugged {
            return Finding::absent("No camera was found", "Umfa cannot see one.", "Look for a camera switch or key on your computer. A separate camera? Unplug it and plug it in again.");
        }
        let stops = way(now, Some((DRIVER, "This computer", "Not started")));
        return match now.driver {
            false => Finding::wrong("The camera's driver is not loaded", "A camera is plugged in, but the computer is not using it.", "Loading the driver asks for your password.", stops)
                .with("Load the driver", Fix::Driver),
            true => Finding::wrong("The camera did not start", "A camera is plugged in, but it is not answering.", "Umfa cannot fix this from here. Try these:", stops)
                .steps(&["Unplug the camera and plug it into another socket.", "Restart the computer."]),
        };
    }
    if let Some((id, name)) = &now.denied {
        return Finding::wrong(&format!("{name} may not use the camera"), &format!("{name} was told no."), "If you meant that, leave it as it is.", way(now, Some((APP, name, "Not allowed"))))
            .with(format!("Allow {name}"), Fix::Allow(id.clone())).maybe();
    }
    if let Some(app) = &now.used_by {
        return Finding::wrong("The camera is in use", &format!("{app} has it open."), "Only one app can use it at a time. In a call right now? Then nothing is wrong.",
                              way(now, Some((APP, app, "Using it"))))
            .steps(&["Close that app completely.", "Then open the app that needs the camera."]).maybe();
    }
    let head = format!("{} is ready.", now.cameras.join(", "));
    Finding::fine("The camera looks ready", &head, "If an app still shows nothing, close it and open it again, and check which camera it has chosen.", way(now, None))
}

pub fn sample(which: &str) -> Option<Camera> {
    let fine = Camera { cameras: vec!["Web camera".into()], plugged: true, driver: true, ..Camera::default() };
    Some(match which {
        "no-camera" => Camera { driver: true, ..Camera::default() },
        "camera-driver" => Camera { plugged: true, ..Camera::default() },
        "camera-busy" => Camera { used_by: Some("Another app".into()), ..fine },
        "camera-denied" => Camera { denied: Some(("org.mozilla.firefox".into(), "Firefox".into())), ..fine },
        "camera-ok" => fine,
        _ => return None,
    })
}

pub struct Checks;

impl Check for Checks {
    type State = Camera;
    type Fix = Fix;

    fn sample(which: &str) -> Option<Camera> {
        sample(which)
    }

    fn well() -> Camera {
        sample("camera-ok").unwrap_or_default()
    }

    fn read() -> Camera {
        read()
    }

    fn diagnose(now: &Camera) -> Finding {
        diagnose(now)
    }

    fn run(fix: &Fix) -> bool {
        let done = run_all(&fix.commands(), Duration::from_secs(120));
        std::thread::sleep(Duration::from_millis(1000));
        done
    }

    fn undone(fix: &Fix, _: &Camera) -> Option<Fix> {
        match fix {
            Fix::Allow(app) => Some(Fix::Deny(app.clone())),
            _ => None,
        }
    }

    fn pretend(now: &mut Camera, fix: &Fix) {
        match fix {
            Fix::Driver => *now = Self::well(),
            Fix::Allow(_) => now.denied = None,
            Fix::Deny(app) => now.denied = Some((app.clone(), "Firefox".into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_who_was_told_no() {
        let rows = "devices\tcamera\torg.a.Yes\tyes\t0x00\ndevices\tcamera\torg.b.No\tno\t0x00\ndevices\tmicrophone\torg.c.Mic\tno\n";
        assert_eq!(denied(rows).as_deref(), Some("org.b.No"));
    }

    #[test]
    fn says_what_is_in_the_way() {
        let found = |which: &str| diagnose(&sample(which).unwrap());
        assert!(found("no-camera").absent && found("camera-ok").fine);
        assert_eq!(found("camera-driver").action.map(|a| a.1), Some(Fix::Driver));
        assert_eq!(found("camera-denied").action.map(|a| a.1), Some(Fix::Allow("org.mozilla.firefox".into())));
        assert!(!found("camera-busy").certain);
    }
}
