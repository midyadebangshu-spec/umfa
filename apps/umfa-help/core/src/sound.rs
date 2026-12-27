//! No sound: read what PipeWire has, decide what is in the way, and fix that one
//! thing. Every fix can be put back, except restarting the sound service.
//!
//! None of this needs a password: the sound belongs to the person.

use crate::{line, run_all, Check};
use serde_json::Value;
use std::process::{Command, Stdio};
use std::time::Duration;
use umfa_quick::{ask, volume_level};

type Finding = crate::Finding<Fix>;

const DEFAULT: &str = "@DEFAULT_AUDIO_SINK@";
/// Quieter than this and nothing is heard
const SILENT: u32 = 5;
/// What the volume is set to when it was too low to hear
const AUDIBLE: u32 = 50;
const SERVICES: [&str; 3] = ["wireplumber.service", "pipewire.service", "pipewire-pulse.service"];
const TEST_SOUNDS: [&str; 2] = ["/usr/share/sounds/ocean/stereo/audio-test-signal.oga", "/usr/share/sounds/freedesktop/stereo/audio-test-signal.oga"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    // In the order they are offered
    Headphones,
    Bluetooth,
    Usb,
    Speakers,
    Screen,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Output {
    pub id: u32,
    pub kind: Kind,
    pub label: String,
    /// False only when the card says nothing is in the socket
    pub plugged: bool,
}

/// An app that has sound open, with its own volume beside the computer's
#[derive(Clone, Debug, PartialEq)]
pub struct App {
    pub id: u32,
    pub name: String,
    pub muted: bool,
    pub volume: u32,
    pub playing: bool,
}

impl App {
    fn silent(&self) -> bool {
        self.muted || self.volume < SILENT
    }
}

/// A way a sound card can be set up, when it is not set up that way now
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub card: u32,
    pub index: u32,
    pub now: u32,
    pub screen: bool,
    pub priority: u64,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sound {
    pub running: bool,
    pub outputs: Vec<Output>,
    /// The id of the output in use
    pub chosen: Option<u32>,
    pub volume: u32,
    pub muted: bool,
    pub playing: bool,
    pub apps: Vec<App>,
    pub cards: usize,
    /// Set-ups with an output that could be switched on
    pub spare: Vec<Profile>,
}

impl Sound {
    pub fn output(&self) -> Option<&Output> {
        self.outputs.iter().find(|o| Some(o.id) == self.chosen)
    }

    /// The other places the sound could go, best first
    pub fn others(&self) -> Vec<&Output> {
        let mut others: Vec<&Output> = self.outputs.iter().filter(|o| Some(o.id) != self.chosen && o.plugged).collect();
        others.sort_by_key(|o| o.kind as u8);
        others
    }

    /// The app that cannot be heard, one that is playing before one that is not
    fn silent_app(&self) -> Option<&App> {
        self.apps.iter().filter(|a| a.silent()).max_by_key(|a| a.playing)
    }

    fn profile(&self, screen_too: bool) -> Option<&Profile> {
        // Speakers before a screen, then the card's own order of preference
        self.spare.iter().filter(|p| screen_too || !p.screen).max_by_key(|p| (!p.screen, p.priority))
    }
}

pub(crate) fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or("")
}

pub(crate) fn number(value: &Value) -> Option<u32> {
    value.as_u64().or_else(|| value.as_str()?.parse().ok()).and_then(|n| u32::try_from(n).ok())
}

pub(crate) fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// One app's stream. None for the system's own beeps, which are often off on purpose
pub(crate) fn app(object: &Value) -> Option<App> {
    let info = &object["info"];
    let props = &info["props"];
    if matches!(text(props, "media.role"), "event" | "Notification") {
        return None;
    }
    let name = [text(props, "application.name"), text(props, "node.name")].into_iter().find(|n| !n.is_empty())?;
    let name = if name.chars().count() > 24 { name.chars().take(23).chain(['…']).collect() } else { name.to_string() };
    let set = &list(&info["params"]["Props"]).first()?;
    // Stored as strength; people, and `wpctl`, think of it as its cube root
    let strength = list(&set["channelVolumes"]).iter().filter_map(Value::as_f64).fold(None, |most: Option<f64>, v| Some(most.map_or(v, |m| m.max(v))));
    let volume = strength.map_or(100, |s| (s.cbrt() * 100.0).round() as u32);
    Some(App { id: number(&object["id"])?, name, muted: set["mute"].as_bool().unwrap_or(false), volume, playing: text(info, "state") == "running" })
}

/// What `pw-dump` prints. The computer's own volume is not in it in a usable form
pub fn parse(dump: &str) -> Option<Sound> {
    let objects: Vec<Value> = serde_json::from_str(dump).ok()?;
    let mut sound = Sound { running: true, ..Sound::default() };
    let mut wanted = String::new();
    let cards: Vec<&Value> = objects.iter().filter(|o| text(&o["info"]["props"], "media.class") == "Audio/Device").collect();
    sound.cards = cards.len();
    for object in &objects {
        if text(&object["props"], "metadata.name") == "default" {
            for entry in list(&object["metadata"]) {
                if text(entry, "key") == "default.audio.sink" {
                    wanted = text(&entry["value"], "name").to_string();
                }
            }
        }
    }
    for object in &objects {
        let info = &object["info"];
        let props = &info["props"];
        match text(props, "media.class") {
            "Stream/Output/Audio" => {
                sound.playing |= text(info, "state") == "running";
                sound.apps.extend(app(object));
            }
            "Audio/Sink" => {
                let name = text(props, "node.name").to_lowercase();
                // PipeWire's stand-in for when there is nowhere to play
                if name == "auto_null" {
                    continue;
                }
                let Some(id) = number(&object["id"]) else { continue };
                let card = cards.iter().find(|c| number(&c["id"]) == number(&props["device.id"]));
                let part = number(&props["card.profile.device"]);
                let routes = |from: &str| {
                    card.map(|c| list(&c["info"]["params"][from])).unwrap_or_default().iter().filter(move |r| {
                        text(r, "direction") == "Output" && part.is_some_and(|part| list(&r["devices"]).iter().any(|d| number(d) == Some(part)) || number(&r["device"]) == Some(part))
                    })
                };
                let headphones = routes("Route").any(|r| text(r, "name").contains("headphone"));
                let mut every = routes("EnumRoute").peekable();
                let plugged = every.peek().is_none() || every.any(|r| text(r, "available") != "no");
                let kind = if name.starts_with("bluez") {
                    Kind::Bluetooth
                } else if name.contains("hdmi") {
                    Kind::Screen
                } else if name.contains(".usb-") {
                    Kind::Usb
                } else if headphones || name.contains("headphone") {
                    Kind::Headphones
                } else {
                    Kind::Speakers
                };
                let label = match kind {
                    Kind::Screen => "Your screen".to_string(),
                    Kind::Speakers => "Speakers".to_string(),
                    Kind::Headphones => "Headphones".to_string(),
                    Kind::Bluetooth | Kind::Usb => text(props, "node.description").to_string(),
                };
                if text(props, "node.name") == wanted {
                    sound.chosen = Some(id);
                }
                sound.outputs.push(Output { id, kind, label, plugged });
            }
            _ => {}
        }
    }
    for card in cards {
        let params = &card["info"]["params"];
        let Some(id) = number(&card["id"]) else { continue };
        let now = list(&params["Profile"]).first().and_then(|p| number(&p["index"])).unwrap_or(0);
        for profile in list(&params["EnumProfile"]) {
            let name = text(profile, "name");
            let (Some(index), true) = (number(&profile["index"]), name.contains("output:")) else { continue };
            if index != now && text(profile, "available") != "no" {
                sound.spare.push(Profile { card: id, index, now, screen: name.contains("output:hdmi"), priority: profile["priority"].as_u64().unwrap_or(0) });
            }
        }
    }
    Some(sound)
}

/// Is a sound service stopped or failed. A socket that will start it counts as running
pub(crate) fn stopped() -> bool {
    let is = |what: &str, unit: &str| Command::new("systemctl").args(["--user", "--quiet", what, unit]).stdin(Stdio::null()).status().map(|s| s.success());
    SERVICES.iter().any(|unit| {
        let failed = is("is-failed", unit).unwrap_or(false);
        let active = is("is-active", unit).unwrap_or(true);
        let socket = unit.replace(".service", ".socket");
        failed || (!active && (*unit == SERVICES[0] || !is("is-active", &socket).unwrap_or(true)))
    })
}

/// How this computer's sound is now
pub fn read() -> Sound {
    let stopped = stopped();
    let Some(mut sound) = ask("pw-dump", &[]).as_deref().and_then(parse) else {
        return Sound::default();
    };
    sound.running = !stopped;
    if let Some((volume, muted)) = ask("wpctl", &["get-volume", DEFAULT]).as_deref().and_then(volume_level) {
        sound.volume = volume;
        sound.muted = muted;
    }
    sound
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    Restart,
    /// Switch a card's output on
    Profile { card: u32, index: u32, now: u32 },
    Unmute,
    Mute,
    Volume(u32),
    /// Send the sound to this output
    Use(u32),
    /// One app's own mute and volume
    AppMute { id: u32, muted: bool },
    AppVolume { id: u32, percent: u32 },
}

impl Fix {
    /// The programs to run, in order
    pub fn commands(&self) -> Vec<Vec<String>> {
        match self {
            // A service that failed too often is not started again until told to forget that
            Fix::Restart => vec![line(&[&["systemctl", "--user", "reset-failed"], &SERVICES[..]].concat()), line(&[&["systemctl", "--user", "restart"], &SERVICES[..]].concat())],
            Fix::Profile { card, index, .. } => vec![line(&["wpctl", "set-profile", &card.to_string(), &index.to_string()])],
            Fix::Unmute => vec![line(&["wpctl", "set-mute", DEFAULT, "0"])],
            Fix::Mute => vec![line(&["wpctl", "set-mute", DEFAULT, "1"])],
            Fix::Volume(percent) => vec![line(&["wpctl", "set-volume", DEFAULT, &format!("{percent}%")])],
            Fix::Use(id) => vec![line(&["wpctl", "set-default", &id.to_string()])],
            Fix::AppMute { id, muted } => vec![line(&["wpctl", "set-mute", &id.to_string(), if *muted { "1" } else { "0" }])],
            Fix::AppVolume { id, percent } => vec![line(&["wpctl", "set-volume", &id.to_string(), &format!("{percent}%")])],
        }
    }

    /// What puts things back as they were in `before`
    pub fn undone(&self, before: &Sound) -> Option<Fix> {
        match *self {
            Fix::Restart => None,
            Fix::Profile { card, index, now } => Some(Fix::Profile { card, index: now, now: index }),
            Fix::Unmute => Some(Fix::Mute),
            Fix::Mute => Some(Fix::Unmute),
            Fix::Volume(_) => Some(Fix::Volume(before.volume)),
            Fix::Use(_) => before.chosen.map(Fix::Use),
            Fix::AppMute { id, muted } => Some(Fix::AppMute { id, muted: !muted }),
            Fix::AppVolume { id, .. } => before.apps.iter().find(|a| a.id == id).map(|a| Fix::AppVolume { id, percent: a.volume }),
        }
    }

}

/// A short sound through whatever is chosen
pub fn play_test() -> bool {
    let Some(file) = TEST_SOUNDS.iter().find(|f| std::path::Path::new(f).exists()) else { return false };
    run_all(&[line(&["pw-play", file])], Duration::from_secs(20))
}

const APPS: usize = 0;
const VOLUME: usize = 1;
const GOES_TO: usize = 2;

/// The way the sound travels, broken at `at` with `how`
fn way(sound: &Sound, at: Option<(usize, &str, &str)>) -> Vec<Value> {
    let output = sound.output();
    let goes = output.map_or("Nowhere", |o| o.label.as_str());
    let picture = if output.is_some_and(|o| o.kind == Kind::Screen) { "screen" } else { "speaker" };
    let level = format!("{}%", sound.volume);
    let apps = if sound.playing { "Playing" } else { "Nothing playing" };
    crate::way(&[("note", "Apps", apps), ("volume", "Volume", &level), (picture, "Goes to", goes), ("sound", "You", "Should hear it")], at)
}

/// The one thing to do first
pub fn diagnose(sound: &Sound) -> Finding {
    if !sound.running {
        return Finding::wrong("No sound", "The part of the system that plays sound has stopped.", "Restarting it takes a few seconds. Apps that were playing may need to start again.",
                              way(sound, Some((VOLUME, "Sound service", "Stopped")))).with("Restart sound", Fix::Restart);
    }
    let Some(output) = sound.output() else {
        let stops = way(sound, Some((GOES_TO, "Goes to", "Nowhere")));
        if let Some(p) = sound.profile(true) {
            return Finding::wrong("No sound", "The sound output is switched off.", "Umfa can switch it on.", stops).with("Switch it on", Fix::Profile { card: p.card, index: p.index, now: p.now });
        }
        if let Some(other) = sound.others().first() {
            return Finding::wrong("No sound", "No place is chosen for the sound.", "Umfa can choose one.", stops).with(use_words(other), Fix::Use(other.id));
        }
        return if sound.cards > 0 {
            Finding::wrong("No sound", "Nothing is plugged in that can play sound.", "Umfa cannot fix this from here. Try these:", stops)
                .steps(&["Plug speakers or headphones into the computer.", "If the speakers are in your screen, check its cable.", "Wireless speakers or headphones? Switch them on and connect them."])
        } else {
            Finding::wrong("No sound", "This computer has no sound hardware that Umfa can see.", "Restarting the sound service sometimes finds it.", stops)
                .steps(&["Restart the computer.", "Try USB or wireless speakers or headphones."])
                .with("Restart sound", Fix::Restart)
        };
    };
    if sound.muted {
        return Finding::wrong("Sound is turned off", "The sound is muted.", "Often a key on the keyboard was pressed by mistake.", way(sound, Some((VOLUME, "Volume", "Muted")))).with("Turn sound on", Fix::Unmute);
    }
    if sound.volume < SILENT {
        let how = format!("{}%", sound.volume);
        return Finding::wrong("The volume is all the way down", "It is too quiet to hear.", "Umfa can set it to half.", way(sound, Some((VOLUME, "Volume", &how)))).with("Turn the volume up", Fix::Volume(AUDIBLE));
    }
    // It may well have been silenced on purpose
    if let Some(app) = sound.silent_app() {
        let name = &app.name;
        let (title, head, how, label, fix) = if app.muted {
            (format!("{name} is muted"), format!("{name} is muted. Other sound is not."), "Muted".to_string(), format!("Unmute {name}"), Fix::AppMute { id: app.id, muted: false })
        } else {
            (format!("{name} is turned all the way down"), format!("{name} is too quiet to hear. Other sound is not."), format!("{}%", app.volume),
             format!("Turn {name} up"), Fix::AppVolume { id: app.id, percent: 100 })
        };
        return Finding::wrong(&title, &head, "If you did that on purpose, leave it as it is.", way(sound, Some((APPS, name, &how)))).with(label, fix).maybe();
    }
    // A television or a screen with speakers is a fine place for sound, so this is only a guess
    if output.kind == Kind::Screen {
        let spare = sound.profile(false);
        let fix = sound.others().iter().find(|o| o.kind != Kind::Screen).map(|o| (use_words(o), Fix::Use(o.id)))
            .or_else(|| spare.map(|p| ("Use the speakers".to_string(), Fix::Profile { card: p.card, index: p.index, now: p.now })));
        if let Some((label, fix)) = fix {
            return Finding::wrong("Sound is going to your screen", "If your screen has no speakers, you will hear nothing.", "This often happens after plugging in an HDMI cable.",
                                  way(sound, Some((GOES_TO, "Goes to", "Your screen")))).with(label, fix).maybe();
        }
    }
    Finding::fine("Sound looks fine", &format!("It is going to: {}, at {}%.", output.label, sound.volume),
                  "Play a test sound to make sure. One app silent? Start it playing, then check again.", way(sound, None))
}

fn use_words(output: &Output) -> String {
    match output.kind {
        Kind::Speakers => "Use the speakers".into(),
        Kind::Headphones => "Use the headphones".into(),
        Kind::Screen => "Use the screen".into(),
        Kind::Bluetooth | Kind::Usb => format!("Use {}", output.label),
    }
}

/// Made-up states, to look at the screens without touching this computer's sound
pub fn sample(which: &str) -> Option<Sound> {
    let output = |id, kind, label: &str| Output { id, kind, label: label.into(), plugged: true };
    let speakers = output(50, Kind::Speakers, "Speakers");
    let screen = output(51, Kind::Screen, "Your screen");
    let fine = Sound { running: true, outputs: vec![speakers, screen], chosen: Some(50), volume: 70, playing: true, cards: 1, ..Sound::default() };
    Some(match which {
        "muted" => Sound { muted: true, ..fine },
        "quiet" => Sound { volume: 0, ..fine },
        "screen" => Sound { chosen: Some(51), ..fine },
        "stopped" => Sound { running: false, ..fine },
        "nothing" => Sound { outputs: Vec::new(), chosen: None, playing: false, ..fine },
        "app" => Sound { apps: vec![App { id: 70, name: "Firefox".into(), muted: true, volume: 100, playing: true }], ..fine },
        "fine" => fine,
        _ => return None,
    })
}

pub struct Checks;

impl Check for Checks {
    type State = Sound;
    type Fix = Fix;

    fn sample(which: &str) -> Option<Sound> {
        sample(which)
    }

    fn well() -> Sound {
        sample("fine").unwrap_or_default()
    }

    fn read() -> Sound {
        read()
    }

    fn diagnose(sound: &Sound) -> Finding {
        diagnose(sound)
    }

    fn run(fix: &Fix) -> bool {
        let done = run_all(&fix.commands(), Duration::from_secs(20));
        // The sound system takes a moment to show a change, and longer to start again
        std::thread::sleep(Duration::from_millis(if *fix == Fix::Restart { 3000 } else { 700 }));
        done
    }

    fn undone(fix: &Fix, before: &Sound) -> Option<Fix> {
        fix.undone(before)
    }

    fn trial(sound: &Sound) -> Option<(&'static str, &'static str)> {
        (sound.running && sound.output().is_some()).then_some(("Play a test sound", "Playing a test sound…"))
    }

    fn try_out(_: &mut Sound) -> &'static str {
        if play_test() { "Did you hear it?" } else { "The test sound could not be played." }
    }

    fn pretend(sound: &mut Sound, fix: &Fix) {
        match *fix {
            Fix::Restart => sound.running = true,
            Fix::Profile { .. } => {}
            Fix::Unmute => sound.muted = false,
            Fix::Mute => sound.muted = true,
            Fix::Volume(percent) => sound.volume = percent,
            Fix::Use(id) => sound.chosen = Some(id),
            Fix::AppMute { id, muted } => sound.apps.iter_mut().filter(|a| a.id == id).for_each(|a| a.muted = muted),
            Fix::AppVolume { id, percent } => sound.apps.iter_mut().filter(|a| a.id == id).for_each(|a| a.volume = percent),
        }
    }
}

#[cfg(test)]
mod tests;
