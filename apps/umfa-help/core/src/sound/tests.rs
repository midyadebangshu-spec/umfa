use super::*;
use serde_json::json;

/// A card with speakers and a screen's output, both set up, as `pw-dump` has it
fn dump(wanted: &str, speakers: &str, extra: Value) -> String {
    let route = |index: u32, name: &str, available: &str| json!({ "index": index, "direction": "Output", "name": name, "available": available, "devices": [index] });
    let sink = |id: u32, part: u32, name: &str| json!({ "id": id, "type": "PipeWire:Interface:Node", "info": { "state": "suspended",
        "props": { "media.class": "Audio/Sink", "node.name": name, "node.description": "Built-in Audio", "device.id": 46, "card.profile.device": part } } });
    let mut objects = vec![
        json!({ "id": 46, "type": "PipeWire:Interface:Device", "info": { "props": { "media.class": "Audio/Device" }, "params": {
            "Profile": [{ "index": 1 }],
            "EnumProfile": [
                { "index": 0, "name": "off", "available": "yes", "priority": 0 },
                { "index": 1, "name": "output:analog-stereo+input:analog-stereo", "available": "unknown", "priority": 6565 },
                { "index": 3, "name": "output:hdmi-stereo", "available": "yes", "priority": 5900 },
                { "index": 4, "name": "output:iec958-stereo", "available": "no", "priority": 5500 } ],
            "EnumRoute": [route(0, "analog-output-speaker", speakers), route(1, "hdmi-output-0", "yes")],
            "Route": [route(0, "analog-output-speaker", speakers)] } } }),
        sink(50, 0, "alsa_output.pci-0000_00_1b.0.analog-stereo"),
        sink(51, 1, "alsa_output.pci-0000_00_1b.0.hdmi-stereo"),
        json!({ "id": 35, "type": "PipeWire:Interface:Metadata", "props": { "metadata.name": "default" },
                "metadata": [{ "key": "default.audio.sink", "value": { "name": wanted } }] }),
    ];
    objects.extend(extra.as_array().cloned().unwrap_or_default());
    Value::Array(objects).to_string()
}

const SPEAKERS: &str = "alsa_output.pci-0000_00_1b.0.analog-stereo";
const SCREEN: &str = "alsa_output.pci-0000_00_1b.0.hdmi-stereo";

fn heard(sound: Sound) -> Sound {
    Sound { volume: 70, ..sound }
}

#[test]
fn reads_the_outputs_and_the_one_in_use() {
    let playing = json!([{ "id": 70, "info": { "state": "running", "props": { "media.class": "Stream/Output/Audio" } } }]);
    let sound = parse(&dump(SCREEN, "unknown", playing)).unwrap();
    assert_eq!(sound.output().unwrap().kind, Kind::Screen);
    assert_eq!(sound.others().iter().map(|o| (o.id, o.kind)).collect::<Vec<_>>(), [(50, Kind::Speakers)]);
    assert!(sound.playing && sound.running);
    // Switched off, the other card set-ups; not the one in use, nor the unplugged one
    assert_eq!(sound.spare.iter().map(|p| p.index).collect::<Vec<_>>(), [3]);
}

#[test]
fn offers_the_speakers_when_sound_goes_to_the_screen() {
    let found = diagnose(&heard(parse(&dump(SCREEN, "unknown", json!([]))).unwrap()));
    assert!(!found.fine && !found.certain);
    assert_eq!(found.action, Some(("Use the speakers".into(), Fix::Use(50))));
    assert_eq!(found.stops[2][3], "bad");
    assert_eq!(found.stops[3][3], "off");
}

#[test]
fn leaves_the_screen_alone_when_nothing_else_is_plugged_in() {
    let mut sound = heard(parse(&dump(SCREEN, "no", json!([]))).unwrap());
    sound.spare.clear();
    assert!(diagnose(&sound).fine);
}

#[test]
fn says_muted_before_too_quiet_and_both_before_where_it_goes() {
    let base = parse(&dump(SCREEN, "unknown", json!([]))).unwrap();
    assert_eq!(diagnose(&Sound { muted: true, volume: 0, ..base.clone() }).action.unwrap().1, Fix::Unmute);
    assert_eq!(diagnose(&Sound { volume: 4, ..base.clone() }).action.unwrap().1, Fix::Volume(50));
    assert_eq!(diagnose(&Sound { running: false, muted: true, ..base }).action.unwrap().1, Fix::Restart);
}

#[test]
fn says_fine_when_it_is() {
    let found = diagnose(&heard(parse(&dump(SPEAKERS, "unknown", json!([]))).unwrap()));
    assert!(found.fine && found.action.is_none());
    assert_eq!(found.head, "It is going to: Speakers, at 70%.");
    assert!(found.stops.iter().all(|s| s[3] == "ok"));
}

#[test]
fn switches_an_output_on_when_the_card_is_off() {
    let off = json!([{ "id": 46, "info": { "props": { "media.class": "Audio/Device" }, "params": { "Profile": [{ "index": 0 }], "EnumProfile": [
        { "index": 0, "name": "off", "available": "yes" },
        { "index": 2, "name": "output:hdmi-stereo", "available": "yes", "priority": 9000 },
        { "index": 1, "name": "output:analog-stereo", "available": "yes", "priority": 6000 } ] } } },
        { "id": 33, "info": { "props": { "media.class": "Audio/Sink", "node.name": "auto_null" } } }]);
    let sound = parse(&off.to_string()).unwrap();
    assert!(sound.outputs.is_empty());
    // Speakers before a screen, whatever the card prefers
    assert_eq!(diagnose(&sound).action.unwrap().1, Fix::Profile { card: 46, index: 1, now: 0 });
}

/// What this project's own PC reports with nothing in any socket
#[test]
fn says_nothing_is_plugged_in() {
    let nothing = json!([{ "id": 46, "info": { "props": { "media.class": "Audio/Device" }, "params": { "Profile": [{ "index": 0 }], "EnumProfile": [
        { "index": 0, "name": "off", "available": "yes" }, { "index": 2, "name": "output:analog-stereo", "available": "no" } ] } } },
        { "id": 33, "info": { "props": { "media.class": "Audio/Sink", "node.name": "auto_null" } } }]);
    let found = diagnose(&parse(&nothing.to_string()).unwrap());
    assert_eq!(found.head, "Nothing is plugged in that can play sound.");
    assert!(found.action.is_none() && !found.steps.is_empty());
}

#[test]
fn knows_headphones_and_wireless_by_name() {
    let extra = json!([{ "id": 60, "info": { "props": { "media.class": "Audio/Sink", "node.name": "bluez_output.AA_BB.1", "node.description": "Buds" } } }]);
    let sound = heard(parse(&dump(SCREEN, "unknown", extra)).unwrap());
    assert_eq!(diagnose(&sound).action, Some(("Use Buds".into(), Fix::Use(60))));
}

#[test]
fn every_fix_but_a_restart_can_be_put_back() {
    let before = Sound { volume: 2, chosen: Some(51), ..Checks::well() };
    assert_eq!(Fix::Unmute.undone(&before), Some(Fix::Mute));
    assert_eq!(Fix::Volume(50).undone(&before), Some(Fix::Volume(2)));
    assert_eq!(Fix::Use(50).undone(&before), Some(Fix::Use(51)));
    assert_eq!(Fix::Profile { card: 46, index: 1, now: 3 }.undone(&before), Some(Fix::Profile { card: 46, index: 3, now: 1 }));
    assert_eq!(Fix::Restart.undone(&before), None);
}

#[test]
fn runs_only_these_programs() {
    let said = |fix: Fix| fix.commands().iter().map(|c| c.join(" ")).collect::<Vec<_>>().join("; ");
    assert_eq!(said(Fix::Use(50)), "wpctl set-default 50");
    assert_eq!(said(Fix::Unmute), "wpctl set-mute @DEFAULT_AUDIO_SINK@ 0");
    assert_eq!(said(Fix::Volume(50)), "wpctl set-volume @DEFAULT_AUDIO_SINK@ 50%");
    assert_eq!(said(Fix::Profile { card: 46, index: 1, now: 0 }), "wpctl set-profile 46 1");
    assert!(said(Fix::Restart).ends_with("systemctl --user restart wireplumber.service pipewire.service pipewire-pulse.service"));
}

#[test]
fn every_made_up_state_is_mended_by_its_own_button() {
    for which in ["muted", "quiet", "screen", "stopped", "app"] {
        let mut sound = sample(which).unwrap();
        let (_, fix) = diagnose(&sound).action.unwrap();
        Checks::pretend(&mut sound, &fix);
        assert!(diagnose(&sound).fine, "{which}");
    }
    assert!(diagnose(&sample("nothing").unwrap()).action.is_none());
}

/// An app's stream, as `pw-dump` has it
fn stream(id: u32, name: &str, role: &str, mute: bool, strength: f64, state: &str) -> Value {
    json!({ "id": id, "info": { "state": state, "props": { "media.class": "Stream/Output/Audio", "application.name": name, "media.role": role },
        "params": { "Props": [{ "mute": mute, "channelVolumes": [strength, strength] }] } } })
}

fn with(streams: Value) -> Sound {
    heard(parse(&dump(SPEAKERS, "unknown", streams)).unwrap())
}

#[test]
fn finds_an_app_muted_on_its_own() {
    let sound = with(json!([stream(70, "Music", "Music", true, 1.0, "idle"), stream(71, "Firefox", "", true, 0.125, "running")]));
    let found = diagnose(&sound);
    assert!(!found.fine && !found.certain);
    // The one that is playing comes first
    assert_eq!(found.title, "Firefox is muted");
    assert_eq!(found.action, Some(("Unmute Firefox".into(), Fix::AppMute { id: 71, muted: false })));
    assert_eq!(found.stops[0][1], "Firefox");
    assert_eq!(found.stops[1][3], "off");
}

#[test]
fn finds_an_app_turned_down_and_can_put_it_back() {
    let sound = with(json!([stream(70, "Music", "Music", false, 0.0, "running")]));
    let (label, fix) = diagnose(&sound).action.unwrap();
    assert_eq!((label.as_str(), fix.commands()[0].join(" ")), ("Turn Music up", "wpctl set-volume 70 100%".to_string()));
    assert_eq!(fix.undone(&sound), Some(Fix::AppVolume { id: 70, percent: 0 }));
}

#[test]
fn leaves_beeps_and_audible_apps_alone() {
    // An eighth of the strength is half on the slider
    let sound = with(json!([stream(70, "Beeps", "event", true, 1.0, "idle"), stream(71, "Music", "Music", false, 0.125, "running")]));
    assert_eq!(sound.apps.iter().map(|a| (a.id, a.volume)).collect::<Vec<_>>(), [(71, 50)]);
    assert!(diagnose(&sound).fine);
}

#[test]
fn says_an_app_before_guessing_about_the_screen() {
    let sound = heard(parse(&dump(SCREEN, "unknown", json!([stream(70, "Music", "Music", true, 1.0, "running")]))).unwrap());
    assert_eq!(diagnose(&sound).action.unwrap().1, Fix::AppMute { id: 70, muted: false });
}
