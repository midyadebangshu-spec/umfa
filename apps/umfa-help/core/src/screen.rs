//! A second screen, or a screen at the wrong size, from KDE's `kscreen-doctor`.
//! Only the size the screen itself asks for is ever set.

use crate::{line, run_all, settings, Check};
use serde_json::Value;
use std::time::Duration;
use umfa_quick::ask;

type Finding = crate::Finding<Fix>;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Screen {
    /// As KDE names the socket, "HDMI-A-1"
    pub name: String,
    pub enabled: bool,
    pub mode: String,
    pub size: (u64, u64),
    /// The size and mode the screen asks for
    pub best_mode: String,
    pub best: (u64, u64),
    /// Where the picture ends, to put another screen beside it
    pub right: i64,
    pub mirrors: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Screens {
    /// False where the screens cannot be asked about
    pub known: bool,
    pub screens: Vec<Screen>,
}

/// What `kscreen-doctor -j` prints
pub fn parse(json: &str) -> Option<Screens> {
    let answer: Value = serde_json::from_str(json).ok()?;
    let id = |value: &Value| value.as_str().map(str::to_string).or_else(|| value.as_u64().map(|n| n.to_string())).unwrap_or_default();
    let screens = answer["outputs"]
        .as_array()?
        .iter()
        .filter(|o| o["connected"] == true)
        .map(|output| {
            let modes = output["modes"].as_array().map_or(&[][..], Vec::as_slice);
            let size = |mode: &Value| (mode["size"]["width"].as_u64().unwrap_or(0), mode["size"]["height"].as_u64().unwrap_or(0));
            let named = |wanted: &str| modes.iter().find(|m| id(&m["id"]) == wanted);
            let mode = id(&output["currentModeId"]);
            let best = output["preferredModes"].as_array().into_iter().flatten().filter_map(|p| named(&id(p))).max_by_key(|m| (size(m).0 * size(m).1, m["refreshRate"].as_f64().unwrap_or(0.0) as u64));
            let now = named(&mode).map(size).unwrap_or_default();
            // Turned on its side, the picture is as wide as the mode is high
            let wide = if matches!(output["rotation"].as_u64(), Some(2 | 8)) { now.1 } else { now.0 };
            let scale = output["scale"].as_f64().filter(|s| *s > 0.0).unwrap_or(1.0);
            Screen {
                name: output["name"].as_str().unwrap_or("").to_string(),
                enabled: output["enabled"] == true,
                size: now,
                best: best.map(size).unwrap_or_default(),
                best_mode: best.map(|m| id(&m["id"])).unwrap_or_default(),
                right: output["pos"]["x"].as_i64().unwrap_or(0) + (wide as f64 / scale).round() as i64,
                mirrors: output["replicationSource"].as_u64().unwrap_or(0) != 0,
                mode,
            }
        })
        .collect();
    Some(Screens { known: true, screens })
}

pub fn read() -> Screens {
    ask("kscreen-doctor", &["-j"]).as_deref().and_then(parse).unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    Enable { name: String, x: i64 },
    Disable(String),
    Mode { name: String, mode: String },
    /// KDE's display page
    Setup,
}

impl Fix {
    pub fn commands(&self) -> Vec<Vec<String>> {
        match self {
            Fix::Enable { name, x } => vec![line(&["kscreen-doctor", &format!("output.{name}.enable"), &format!("output.{name}.position.{x},0")])],
            Fix::Disable(name) => vec![line(&["kscreen-doctor", &format!("output.{name}.disable")])],
            Fix::Mode { name, mode } => vec![line(&["kscreen-doctor", &format!("output.{name}.mode.{mode}")])],
            Fix::Setup => Vec::new(),
        }
    }
}

const SCREEN: usize = 1;
const PICTURE: usize = 2;

fn label(name: &str) -> &'static str {
    if ["eDP", "LVDS", "DSI"].iter().any(|p| name.starts_with(p)) { "Built-in screen" }
    else if name.starts_with("HDMI") { "HDMI screen" }
    else if name.starts_with("DP") { "DisplayPort screen" }
    else { "Screen" }
}

fn shape(size: (u64, u64)) -> String {
    format!("{}×{}", size.0, size.1)
}

fn way(screen: Option<&Screen>, at: Option<(usize, &str, &str)>) -> Vec<Value> {
    let name = screen.map_or("Screen", |s| label(&s.name));
    let size = screen.map_or_else(String::new, |s| shape(s.size));
    crate::way(&[("computer", "This computer", "Sees it"), ("screen", "Screen", name), ("picture", "Picture", &size)], at)
}

pub fn diagnose(now: &Screens) -> Finding {
    if !now.known {
        return Finding::absent("Screens cannot be checked here", "Umfa could not ask about them.", "The display settings show what is connected.").with("Open display settings", Fix::Setup);
    }
    let used = now.screens.iter().filter(|s| s.enabled).count();
    if let Some(screen) = now.screens.iter().find(|s| !s.enabled) {
        // With nothing else lit there is nothing to put it beside, and nobody to read this
        let x = now.screens.iter().filter(|s| s.enabled).map(|s| s.right).max().unwrap_or(0);
        return Finding::wrong("A second screen is switched off", &format!("Your {} is connected but not used.", label(&screen.name)), "If you switched it off on purpose, leave it.",
                              way(Some(screen), Some((PICTURE, "Picture", "Off")))).with("Switch it on", Fix::Enable { name: screen.name.clone(), x }).maybe();
    }
    if let Some(screen) = now.screens.iter().find(|s| !s.best_mode.is_empty() && s.size.0 * s.size.1 < s.best.0 * s.best.1) {
        let how = shape(screen.size);
        return Finding::wrong("A screen is not at its sharpest", &format!("Your {} is showing {how}. It can show {}.", label(&screen.name), shape(screen.best)),
                              "A lower size makes things bigger but blurry. Settings can make them bigger and keep them sharp.", way(Some(screen), Some((PICTURE, "Picture", &how))))
            .with(format!("Use {}", shape(screen.best)), Fix::Mode { name: screen.name.clone(), mode: screen.best_mode.clone() }).maybe();
    }
    let first = now.screens.first();
    if now.screens.iter().any(|s| s.mirrors) {
        return Finding::wrong("Both screens show the same picture", "One is copying the other.", "To have more room, set them side by side in the display settings.", way(first, Some((SCREEN, "Screen", "Copying"))))
            .with("Open display settings", Fix::Setup).maybe();
    }
    let head = match (used, first) {
        (1, Some(screen)) => format!("{}, {}.", label(&screen.name), shape(screen.size)),
        _ => format!("{used} screens are in use."),
    };
    let title = if used > 1 { "Your screens look right" } else { "Your screen looks right" };
    Finding::fine(title, &head, "A second screen plugged in but not working? Check its cable, that it is switched on, and that it is set to the socket you used.", way(first, None))
        .with("Open display settings", Fix::Setup)
}

pub fn sample(which: &str) -> Option<Screens> {
    let built_in = Screen { name: "eDP-1".into(), enabled: true, mode: "1".into(), size: (1366, 768), best_mode: "1".into(), best: (1366, 768), right: 1366, mirrors: false };
    let second = Screen { name: "HDMI-A-1".into(), mode: "7".into(), size: (1920, 1080), best_mode: "7".into(), best: (1920, 1080), right: 3286, ..built_in.clone() };
    let with = |screens: Vec<Screen>| Screens { known: true, screens };
    Some(match which {
        "second-off" => with(vec![built_in, Screen { enabled: false, ..second }]),
        "low-res" => with(vec![built_in, Screen { mode: "9".into(), size: (1024, 768), ..second }]),
        "one-screen" => with(vec![built_in]),
        _ => return None,
    })
}

pub struct Checks;

impl Check for Checks {
    type State = Screens;
    type Fix = Fix;

    fn sample(which: &str) -> Option<Screens> {
        sample(which)
    }

    fn well() -> Screens {
        sample("one-screen").unwrap_or_default()
    }

    fn read() -> Screens {
        read()
    }

    fn diagnose(now: &Screens) -> Finding {
        diagnose(now)
    }

    fn run(fix: &Fix) -> bool {
        if *fix == Fix::Setup {
            return settings("kcm_kscreen");
        }
        let done = run_all(&fix.commands(), Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(2000));
        done
    }

    fn undone(fix: &Fix, before: &Screens) -> Option<Fix> {
        match fix {
            Fix::Enable { name, .. } => Some(Fix::Disable(name.clone())),
            Fix::Mode { name, .. } => before.screens.iter().find(|s| s.name == *name).map(|s| Fix::Mode { name: name.clone(), mode: s.mode.clone() }),
            _ => None,
        }
    }

    fn pretend(now: &mut Screens, fix: &Fix) {
        for screen in &mut now.screens {
            match fix {
                Fix::Enable { name, .. } if *name == screen.name => screen.enabled = true,
                Fix::Disable(name) if *name == screen.name => screen.enabled = false,
                Fix::Mode { name, mode } if *name == screen.name => {
                    screen.mode = mode.clone();
                    screen.size = if *mode == screen.best_mode { screen.best } else { (1024, 768) };
                }
                _ => {}
            }
        }
    }

    fn opens(fix: &Fix) -> bool {
        *fix == Fix::Setup
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_kscreen_says() {
        let json = r#"{"outputs":[{"name":"eDP-1","connected":true,"enabled":true,"currentModeId":"2","preferredModes":["1"],"scale":1.25,"pos":{"x":0,"y":0},"rotation":1,
            "modes":[{"id":"1","size":{"width":1920,"height":1080},"refreshRate":60},{"id":"2","size":{"width":1280,"height":720},"refreshRate":60}]},
            {"name":"DP-1","connected":false,"modes":[]}]}"#;
        let now = parse(json).unwrap();
        assert_eq!(now.screens, [Screen { name: "eDP-1".into(), enabled: true, mode: "2".into(), size: (1280, 720), best_mode: "1".into(), best: (1920, 1080), right: 1024, mirrors: false }]);
        assert_eq!(diagnose(&now).action.map(|a| a.1), Some(Fix::Mode { name: "eDP-1".into(), mode: "1".into() }));
    }

    #[test]
    fn switches_on_beside_the_others() {
        let found = diagnose(&sample("second-off").unwrap());
        assert_eq!(found.action.map(|a| a.1), Some(Fix::Enable { name: "HDMI-A-1".into(), x: 1366 }));
        assert!(diagnose(&sample("one-screen").unwrap()).fine);
        assert!(diagnose(&Screens::default()).absent);
    }
}
