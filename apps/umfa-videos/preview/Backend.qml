import QtQml

// A stand-in for the Rust backend and mpv, for preview.sh only
QtObject {
    property string scene: "playing"
    property var handle: 1
    property string title: scene === "start" ? "" : "Summer trip.mkv"
    property bool open: scene !== "start"
    property bool playing: false
    property bool soundOnly: false
    property real position: 754
    property real duration: 5400
    property int volume: 70
    property bool muted: false
    property real speed: 1
    property string audio: JSON.stringify([{ id: 1, name: "Hindi", on: true }, { id: 2, name: "English — Commentary", on: false }])
    property string subtitles: JSON.stringify([{ id: 1, name: "English", on: true }, { id: 2, name: "Bengali", on: false }])
    property string queue: JSON.stringify([{ name: "Holi.mkv", on: false }, { name: "Summer trip.mkv", on: true }, { name: "Wedding.mp4", on: false }])
    property string recent: JSON.stringify([{ name: "Summer trip.mkv", path: "file:///a.mkv", at: 754, of: 5400 },
                                            { name: "Lecture 4 — Operating systems.mp4", path: "file:///b.mp4", at: 2400, of: 3100 }])
    property string problem: scene === "problem" ? "This file could not be played" : ""
    property string glassSource: ""
    property string dropSource: ""

    function start() {}
    function load(what) { console.log("load: " + what) }
    function toggle() { playing = !playing }
    function seek(to) { position = to }
    function skip(by) { position = Math.max(0, Math.min(duration, position + by)) }
    function chooseVolume(v) { volume = Math.max(0, Math.min(100, v)); muted = false }
    function toggleMute() { muted = !muted }
    function chooseSpeed(s) { speed = s }
    function chooseAudio(id) { console.log("audio: " + id) }
    function chooseSubtitle(id) { console.log("subtitle: " + id) }
    function placeSubtitles(percent) {}
    function step(by) { console.log("step: " + by) }
    function jump(to) { console.log("jump: " + to) }
    function clearRecent() { recent = "[]" }
    function poll() {}
    function leave() {}
}
