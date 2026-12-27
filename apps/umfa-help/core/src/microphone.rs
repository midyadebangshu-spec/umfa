//! The microphone: the sound system's other direction. Like `sound`, but for
//! what the computer hears. None of it needs a password.

use crate::sound::{self, list, number, text, App};
use crate::{line, run_all, Check};
use serde_json::Value;
use std::time::Duration;
use umfa_quick::{ask, volume_level};

type Finding = crate::Finding<Fix>;

const DEFAULT: &str = "@DEFAULT_AUDIO_SOURCE@";
/// Lower than this and nobody can hear the person
const SILENT: u32 = 10;
const AUDIBLE: u32 = 80;
const TEST_SECONDS: &str = "4";

#[derive(Clone, Debug, PartialEq)]
pub struct Input {
    pub id: u32,
    pub label: String,
}

/// A card's set-up that would switch a microphone on
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub card: u32,
    pub index: u32,
    pub now: u32,
    pub priority: u64,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Microphone {
    pub running: bool,
    pub inputs: Vec<Input>,
    pub chosen: Option<u32>,
    pub volume: u32,
    pub muted: bool,
    /// Apps that are listening
    pub apps: Vec<App>,
    pub spare: Vec<Profile>,
}

impl Microphone {
    fn input(&self) -> Option<&Input> {
        self.inputs.iter().find(|i| Some(i.id) == self.chosen)
    }
}

/// What `pw-dump` prints
pub fn parse(dump: &str) -> Option<Microphone> {
    let objects: Vec<Value> = serde_json::from_str(dump).ok()?;
    let mut now = Microphone { running: true, ..Microphone::default() };
    let wanted = objects
        .iter()
        .filter(|o| text(&o["props"], "metadata.name") == "default")
        .flat_map(|o| list(&o["metadata"]))
        .find(|entry| text(entry, "key") == "default.audio.source")
        .map_or("", |entry| text(&entry["value"], "name"));
    let cards: Vec<&Value> = objects.iter().filter(|o| text(&o["info"]["props"], "media.class") == "Audio/Device").collect();
    for object in &objects {
        let props = &object["info"]["props"];
        match text(props, "media.class") {
            // A level meter listens to the speakers, not to the person
            "Stream/Input/Audio" if ["stream.monitor", "stream.capture.sink"].iter().all(|key| props[*key] != true && text(props, key) != "true") => {
                now.apps.extend(sound::app(object));
            }
            "Audio/Source" | "Audio/Source/Virtual" => {
                let Some(id) = number(&object["id"]) else { continue };
                let name = text(props, "node.name");
                // Nothing in the socket it belongs to: not a microphone that can be used
                let part = number(&props["card.profile.device"]);
                let card = cards.iter().find(|c| number(&c["id"]) == number(&props["device.id"]));
                let mut routes = card
                    .map(|c| list(&c["info"]["params"]["EnumRoute"]))
                    .unwrap_or_default()
                    .iter()
                    .filter(|r| text(r, "direction") == "Input" && part.is_some_and(|part| list(&r["devices"]).iter().any(|d| number(d) == Some(part))))
                    .peekable();
                if routes.peek().is_some() && routes.all(|r| text(r, "available") == "no") {
                    continue;
                }
                let lower = name.to_lowercase();
                let label = if lower.starts_with("bluez") || lower.contains(".usb-") { text(props, "node.description") } else { "Built-in microphone" };
                if name == wanted {
                    now.chosen = Some(id);
                }
                now.inputs.push(Input { id, label: label.to_string() });
            }
            _ => {}
        }
    }
    for card in cards {
        let params = &card["info"]["params"];
        let Some(id) = number(&card["id"]) else { continue };
        let current = list(&params["Profile"]).first().and_then(|p| number(&p["index"])).unwrap_or(0);
        for profile in list(&params["EnumProfile"]) {
            let (Some(index), true) = (number(&profile["index"]), text(profile, "name").contains("input:")) else { continue };
            if index != current && text(profile, "available") == "yes" {
                now.spare.push(Profile { card: id, index, now: current, priority: profile["priority"].as_u64().unwrap_or(0) });
            }
        }
    }
    Some(now)
}

pub fn read() -> Microphone {
    let stopped = sound::stopped();
    let Some(mut now) = ask("pw-dump", &[]).as_deref().and_then(parse) else {
        return Microphone::default();
    };
    now.running = !stopped;
    if let Some((volume, muted)) = ask("wpctl", &["get-volume", DEFAULT]).as_deref().and_then(volume_level) {
        now.volume = volume;
        now.muted = muted;
    }
    now
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    Restart,
    Profile { card: u32, index: u32, now: u32 },
    Use(u32),
    Unmute,
    Mute,
    Volume(u32),
    AppMute { id: u32, muted: bool },
    AppVolume { id: u32, percent: u32 },
}

impl Fix {
    pub fn commands(&self) -> Vec<Vec<String>> {
        let set = |what: &str, to: &str, value: &str| vec![line(&["wpctl", what, to, value])];
        match self {
            // The same services play and listen
            Fix::Restart => sound::Fix::Restart.commands(),
            Fix::Profile { card, index, .. } => set("set-profile", &card.to_string(), &index.to_string()),
            Fix::Use(id) => vec![line(&["wpctl", "set-default", &id.to_string()])],
            Fix::Unmute => set("set-mute", DEFAULT, "0"),
            Fix::Mute => set("set-mute", DEFAULT, "1"),
            Fix::Volume(percent) => set("set-volume", DEFAULT, &format!("{percent}%")),
            Fix::AppMute { id, muted } => set("set-mute", &id.to_string(), if *muted { "1" } else { "0" }),
            Fix::AppVolume { id, percent } => set("set-volume", &id.to_string(), &format!("{percent}%")),
        }
    }
}

const MIC: usize = 0;
const LEVEL: usize = 1;
const APPS: usize = 2;

fn way(now: &Microphone, at: Option<(usize, &str, &str)>) -> Vec<Value> {
    let level = format!("{}%", now.volume);
    let apps = if now.apps.is_empty() { "None listening" } else { "Listening" };
    crate::way(&[("mic", "Microphone", now.input().map_or("None", |i| &i.label)), ("volume", "Level", &level), ("app", "Apps", apps), ("done", "Others", "Should hear you")], at)
}

pub fn diagnose(now: &Microphone) -> Finding {
    if !now.running {
        return Finding::wrong("The microphone is not working", "The part of the system that handles sound has stopped.", "Restarting it takes a few seconds.",
                              way(now, Some((MIC, "Sound service", "Stopped")))).with("Restart sound", Fix::Restart);
    }
    if now.input().is_none() {
        let stops = || way(now, Some((MIC, "Microphone", "Not chosen")));
        if let Some(input) = now.inputs.first() {
            return Finding::wrong("No microphone is chosen", &format!("{} is there but not in use.", input.label), "Umfa can choose it.", stops()).with("Use it", Fix::Use(input.id));
        }
        if let Some(p) = now.spare.iter().max_by_key(|p| p.priority) {
            return Finding::wrong("The microphone is switched off", "The sound card is set up to play only.", "Umfa can switch the microphone on.", stops())
                .with("Switch it on", Fix::Profile { card: p.card, index: p.index, now: p.now });
        }
        return Finding::absent("No microphone was found", "Umfa cannot see one.", "Plug in a microphone or a headset. A laptop's own may have a key that switches it off.");
    }
    if now.muted {
        return Finding::wrong("The microphone is muted", "Nobody can hear you.", "A key on the keyboard or a button on the headset may have done it.", way(now, Some((LEVEL, "Level", "Muted"))))
            .with("Unmute the microphone", Fix::Unmute);
    }
    if now.volume < SILENT {
        let how = format!("{}%", now.volume);
        return Finding::wrong("The microphone is turned all the way down", "It is too quiet for others to hear you.", "Umfa can turn it up.", way(now, Some((LEVEL, "Level", &how))))
            .with("Turn it up", Fix::Volume(AUDIBLE));
    }
    if let Some(app) = now.apps.iter().find(|a| a.muted || a.volume < SILENT) {
        let name = &app.name;
        let (title, how, label, fix) = match app.muted {
            true => (format!("{name} cannot hear you"), "Muted", format!("Unmute it in {name}"), Fix::AppMute { id: app.id, muted: false }),
            false => (format!("{name} can hardly hear you"), "Turned down", format!("Turn it up for {name}"), Fix::AppVolume { id: app.id, percent: 100 }),
        };
        return Finding::wrong(&title, &format!("The microphone is off or low for {name} alone."), "If you did that on purpose, leave it as it is.", way(now, Some((APPS, name, how))))
            .with(label, fix).maybe();
    }
    let label = now.input().map_or("", |i| &i.label);
    Finding::fine("The microphone looks fine", &format!("{label} is listening at {}%.", now.volume),
                  "Try it below. If one app still cannot hear you, look for the mute button inside that app.", way(now, None))
}

pub fn sample(which: &str) -> Option<Microphone> {
    let fine = Microphone { running: true, inputs: vec![Input { id: 60, label: "Built-in microphone".into() }], chosen: Some(60), volume: 80, ..Microphone::default() };
    Some(match which {
        "mic-muted" => Microphone { muted: true, ..fine },
        "mic-quiet" => Microphone { volume: 0, ..fine },
        "no-mic" => Microphone { inputs: Vec::new(), chosen: None, ..fine },
        "mic-app" => Microphone { apps: vec![App { id: 80, name: "Firefox".into(), muted: true, volume: 100, playing: true }], ..fine },
        "mic-ok" => fine,
        _ => return None,
    })
}

pub struct Checks;

impl Check for Checks {
    type State = Microphone;
    type Fix = Fix;

    fn sample(which: &str) -> Option<Microphone> {
        sample(which)
    }

    fn well() -> Microphone {
        sample("mic-ok").unwrap_or_default()
    }

    fn read() -> Microphone {
        read()
    }

    fn diagnose(now: &Microphone) -> Finding {
        diagnose(now)
    }

    fn run(fix: &Fix) -> bool {
        let done = run_all(&fix.commands(), Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(if *fix == Fix::Restart { 3000 } else { 700 }));
        done
    }

    fn undone(fix: &Fix, before: &Microphone) -> Option<Fix> {
        match *fix {
            Fix::Restart => None,
            Fix::Profile { card, index, now } => Some(Fix::Profile { card, index: now, now: index }),
            Fix::Use(_) => before.chosen.map(Fix::Use),
            Fix::Unmute => Some(Fix::Mute),
            Fix::Mute => Some(Fix::Unmute),
            Fix::Volume(_) => Some(Fix::Volume(before.volume)),
            Fix::AppMute { id, muted } => Some(Fix::AppMute { id, muted: !muted }),
            Fix::AppVolume { id, .. } => before.apps.iter().find(|a| a.id == id).map(|a| Fix::AppVolume { id, percent: a.volume }),
        }
    }

    fn pretend(now: &mut Microphone, fix: &Fix) {
        match *fix {
            Fix::Restart => now.running = true,
            Fix::Profile { .. } => {}
            Fix::Use(id) => now.chosen = Some(id),
            Fix::Unmute => now.muted = false,
            Fix::Mute => now.muted = true,
            Fix::Volume(percent) => now.volume = percent,
            Fix::AppMute { id, muted } => now.apps.iter_mut().filter(|a| a.id == id).for_each(|a| a.muted = muted),
            Fix::AppVolume { id, percent } => now.apps.iter_mut().filter(|a| a.id == id).for_each(|a| a.volume = percent),
        }
    }

    fn trial(now: &Microphone) -> Option<(&'static str, &'static str)> {
        let finding = diagnose(now);
        (finding.fine && !finding.absent).then_some(("Record and play back", "Say something now. You will hear it back."))
    }

    /// Records a few seconds into the person's own memory-only folder, plays it, removes it
    fn try_out(_: &mut Microphone) -> &'static str {
        let Some(folder) = std::env::var_os("XDG_RUNTIME_DIR") else { return "The recording could not be made." };
        let file = std::path::Path::new(&folder).join("umfa-help-test.wav");
        let path = file.to_string_lossy().into_owned();
        // `timeout` ends the recording the gentle way, so the file is finished properly
        run_all(&[line(&["timeout", "-s", "INT", TEST_SECONDS, "pw-record", &path])], Duration::from_secs(15));
        let recorded = std::fs::metadata(&file).is_ok_and(|m| m.len() > 1000);
        let played = recorded && run_all(&[line(&["pw-play", &path])], Duration::from_secs(20));
        let _ = std::fs::remove_file(&file);
        if played { "Did you hear yourself? The recording is deleted." } else { "The recording could not be made." }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hears_only_real_microphones_and_listeners() {
        let dump = r#"[{"props":{"metadata.name":"default"},"metadata":[{"key":"default.audio.source","value":{"name":"alsa_input.pci"}}]},
            {"id":60,"info":{"props":{"media.class":"Audio/Source","node.name":"alsa_input.pci"}}},
            {"id":90,"info":{"props":{"media.class":"Stream/Input/Audio","application.name":"Meter","stream.monitor":"true"}}},
            {"id":91,"info":{"props":{"media.class":"Stream/Input/Audio","application.name":"Firefox"},"params":{"Props":[{"mute":true}]}}}]"#;
        let now = parse(dump).unwrap();
        assert_eq!((now.chosen, now.inputs.len()), (Some(60), 1));
        assert_eq!(now.apps.iter().map(|a| (a.name.as_str(), a.muted)).collect::<Vec<_>>(), [("Firefox", true)]);
    }

    #[test]
    fn offers_one_step_at_a_time() {
        let action = |which: &str| diagnose(&sample(which).unwrap()).action.map(|a| a.1);
        assert_eq!(action("mic-muted"), Some(Fix::Unmute));
        assert_eq!(action("mic-quiet"), Some(Fix::Volume(80)));
        assert_eq!(action("mic-app"), Some(Fix::AppMute { id: 80, muted: false }));
        assert!(diagnose(&sample("no-mic").unwrap()).absent);
        assert!(Checks::trial(&Checks::well()).is_some() && Checks::trial(&sample("mic-muted").unwrap()).is_none());
    }
}
