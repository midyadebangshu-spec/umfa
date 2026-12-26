import QtQuick
import QtQuick.Window
import org.umfa.mpv
import org.umfa.videos

// The video player. The picture fills the window; the controls lie over it on the
// deck's glass and leave while a film plays and the pointer rests.
Window {
    id: window
    width: 900
    height: 640
    minimumWidth: 640
    minimumHeight: 360
    visible: true
    color: "#000000"
    title: backend.title !== "" ? backend.title : "Videos"

    // A film is best in the dark, whatever the rest of the system wears
    readonly property color ink: "#F1F3F6"
    readonly property color muted: "#B4B9C3"
    readonly property color accent: "#FFCC00"
    readonly property color tonal: "#2EFFFFFF"
    readonly property url glassSource: backend.glassSource
    readonly property bool plain: backend.dropSource === ""      // the Lite level
    readonly property Item picture: view
    readonly property bool full: visibility === Window.FullScreen
    property int before: Window.Windowed

    property string menu: ""        // "", "subtitles", "audio", "speed" or "queue"
    property bool idle: false
    property bool broken: false
    readonly property bool calm: idle && backend.playing && menu === "" && !resting.hovered && !backend.soundOnly
    readonly property bool shown: backend.open && !calm
    readonly property var speeds: [0.5, 0.75, 1, 1.25, 1.5, 1.75, 2]
    readonly property var audioTracks: JSON.parse(backend.audio)
    readonly property var subtitleTracks: JSON.parse(backend.subtitles)
    readonly property var queue: JSON.parse(backend.queue)

    // Subtitles move up out of the way of the controls
    readonly property int subtitleFloor: shown ? Math.floor(100 - 6000 / height) : 100
    onSubtitleFloorChanged: backend.placeSubtitles(subtitleFloor)

    function stir() { idle = false; rest.restart() }
    function load(what) { menu = ""; backend.load(what); stir() }
    function forget() { backend.clearRecent() }
    function choose(subtitles) {
        menu = ""
        dialog.forSubtitles = subtitles
        if (dialog.item) dialog.open()
        else dialog.active = true
    }
    function fullscreen() {
        if (full) visibility = before
        else { before = visibility; visibility = Window.FullScreen }
    }
    function louder(by) { backend.chooseVolume(backend.volume + by); stir() }
    function faster(by) {
        const at = speeds.findIndex(s => Math.abs(s - backend.speed) < 0.01)
        backend.chooseSpeed(speeds[Math.max(0, Math.min(speeds.length - 1, (at < 0 ? 2 : at) + by))])
    }
    function clock(seconds) {
        const s = Math.max(0, Math.floor(seconds)), h = Math.floor(s / 3600), m = Math.floor(s / 60) % 60
        const two = n => String(n).padStart(2, "0")
        return (h ? h + ":" + two(m) : m) + ":" + two(s % 60)
    }
    function toggleMenu(name) { menu = menu === name ? "" : name; stir() }

    onClosing: backend.leave()
    Backend { id: backend }
    Timer { interval: 200; repeat: true; running: true; onTriggered: backend.poll() }
    Timer { id: rest; interval: 2500; running: true; onTriggered: window.idle = true }
    Loader {
        id: dialog
        property bool forSubtitles: false
        function open() { item.forSubtitles = forSubtitles; item.open() }
        active: false
        source: "OpenDialog.qml"
        onLoaded: open()
    }

    MpvView {
        id: view
        anchors.fill: parent
        handle: backend.handle
        onReady: backend.start()
        onFailed: window.broken = true
    }

    Item {
        anchors.fill: parent
        focus: true
        Keys.onPressed: event => {
            const far = event.modifiers & Qt.ShiftModifier ? 30 : 5
            event.accepted = true
            if (event.modifiers & Qt.ControlModifier && event.key === Qt.Key_O) window.choose(false)
            else if (event.modifiers & Qt.ControlModifier) event.accepted = false
            else if (event.key === Qt.Key_Space || event.key === Qt.Key_K) backend.toggle()
            else if (event.key === Qt.Key_Left) backend.skip(-far)
            else if (event.key === Qt.Key_Right) backend.skip(far)
            else if (event.key === Qt.Key_Up) window.louder(5)
            else if (event.key === Qt.Key_Down) window.louder(-5)
            else if (event.key === Qt.Key_M) backend.toggleMute()
            else if (event.key === Qt.Key_F || event.key === Qt.Key_F11) window.fullscreen()
            else if (event.key === Qt.Key_N) backend.step(1)
            else if (event.key === Qt.Key_P) backend.step(-1)
            else if (event.key === Qt.Key_BracketLeft) window.faster(-1)
            else if (event.key === Qt.Key_BracketRight) window.faster(1)
            else if (event.key === Qt.Key_Escape && window.menu !== "") window.menu = ""
            else if (event.key === Qt.Key_Escape && window.full) window.fullscreen()
            else event.accepted = false
            if (event.accepted) window.stir()
        }
    }

    MouseArea {
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: window.calm ? Qt.BlankCursor : Qt.ArrowCursor
        onPositionChanged: window.stir()
        onClicked: {
            if (window.menu !== "") window.menu = ""
            else if (backend.open) backend.toggle()
        }
        // The first of the two clicks paused it: put that back
        onDoubleClicked: if (backend.open) { backend.toggle(); window.fullscreen() }
        onWheel: wheel => window.louder(wheel.angleDelta.y > 0 ? 5 : -5)
    }
    DropArea {
        anchors.fill: parent
        onDropped: drop => { if (drop.hasUrls && drop.urls.length) window.load(drop.urls[0].toString()) }
    }

    Txt {
        anchors.centerIn: parent
        visible: backend.open && backend.soundOnly && backend.problem === ""
        text: "♪"
        font.pixelSize: 96
        color: window.muted
    }

    Start {
        anchors.fill: parent
        visible: !backend.open && backend.problem === ""
        recent: JSON.parse(backend.recent)
    }

    // The name of what is playing, and the way to another
    Glass {
        id: name
        x: 16
        y: window.shown ? 16 : 4
        width: Math.min(words.implicitWidth + 32, window.width - 96)
        height: 40
        opacity: window.shown ? 1 : 0
        visible: opacity > 0
        Behavior on opacity { NumberAnimation { duration: 180 } }
        Behavior on y { NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
        Txt {
            id: words
            anchors { fill: parent; leftMargin: 16; rightMargin: 16 }
            verticalAlignment: Text.AlignVCenter
            text: backend.title
        }
    }
    Glass {
        x: window.width - width - 16
        y: name.y
        width: 40
        height: 40
        opacity: name.opacity
        visible: name.visible
        Button {
            anchors.centerIn: parent
            label: "Open a video"
            shape: '<path d="M3 7a1 1 0 011-1h5l2 2h9a1 1 0 011 1v9a1 1 0 01-1 1H4a1 1 0 01-1-1z"/>'
            onClicked: window.choose(false)
        }
    }

    Glass {
        id: pill
        width: Math.min(window.width - 32, 880)
        height: 56
        x: (window.width - width) / 2
        y: window.height - height - (window.shown ? 16 : 4)
        opacity: window.shown ? 1 : 0
        visible: opacity > 0
        Behavior on opacity { NumberAnimation { duration: 180 } }
        Behavior on y { NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
        readonly property var buttons: [previous, play, next, sound, captions, voices, pace, files, grow].filter(b => b.visible)

        HoverHandler { id: resting }
        MouseArea { anchors.fill: parent; hoverEnabled: true; onPositionChanged: window.stir() }
        // The deck's water drop runs to whichever button the pointer is on
        Loader {
            anchors.fill: parent
            Component.onCompleted: setSource(backend.dropSource, { watch: pill, light: false, findIcons: () => pill.buttons })
            onLoaded: item.behind = Qt.binding(() => pill.effect)
        }

        Row {
            id: left
            x: 12
            anchors.verticalCenter: parent.verticalCenter
            spacing: 4
            Button {
                id: previous
                label: "Previous"
                visible: window.queue.length > 1
                shape: '<path d="M6 6v12"/><path d="M19 6l-10 6 10 6z" fill="INK"/>'
                onClicked: backend.step(-1)
            }
            Button {
                id: play
                strong: true
                label: backend.playing ? "Pause" : "Play"
                shape: backend.playing ? '<path d="M9 6v12M15 6v12" stroke-width="2.6"/>' : '<path d="M8 5.5l11 6.5-11 6.5z" fill="INK"/>'
                onClicked: backend.toggle()
            }
            Button {
                id: next
                label: "Next"
                visible: window.queue.length > 1
                shape: '<path d="M18 6v12"/><path d="M5 6l10 6-10 6z" fill="INK"/>'
                onClicked: backend.step(1)
            }
        }

        Row {
            id: right
            anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
            spacing: 2
            Button {
                id: sound
                label: backend.muted ? "Unmute" : "Mute"
                shape: '<path d="M4 9h4l5-4v14l-5-4H4z"/>' + (backend.muted ? '<path d="M16 9.5l5 5M21 9.5l-5 5"/>' : '<path d="M16.5 9a4 4 0 010 6M19 6.5a8 8 0 010 11"/>')
                onClicked: backend.toggleMute()
            }
            Item {
                width: 64
                height: 36
                visible: window.width >= 760
                Rectangle {
                    anchors.verticalCenter: parent.verticalCenter
                    width: 56
                    height: 4
                    radius: 2
                    color: window.tonal
                    Rectangle { width: parent.width * (backend.muted ? 0 : backend.volume / 100); height: 4; radius: 2; color: window.ink }
                }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    function set(x) { backend.chooseVolume(Math.round(Math.max(0, Math.min(1, x / 56)) * 100)) }
                    onPressed: mouse => set(mouse.x)
                    onPositionChanged: mouse => { if (pressed) set(mouse.x) }
                }
            }
            Button {
                id: captions
                label: "Subtitles"
                marked: window.subtitleTracks.some(t => t.on)
                shape: '<rect x="3" y="5" width="18" height="14" rx="3"/><path d="M7 14.5h4M14 14.5h3M7 11h2M12 11h5"/>'
                onClicked: window.toggleMenu("subtitles")
            }
            Button {
                id: voices
                label: "Audio track"
                visible: window.audioTracks.length > 1
                shape: '<path d="M9 18V6l10-2v11.5"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="16.5" cy="16" r="2.5"/>'
                onClicked: window.toggleMenu("audio")
            }
            Button {
                id: pace
                label: "Speed"
                marked: Math.abs(backend.speed - 1) > 0.01
                shape: '<path d="M4.5 17.5a9 9 0 1115 0"/><path d="M12 14l4-4.5"/><circle cx="12" cy="14" r="1.4" fill="INK"/>'
                onClicked: window.toggleMenu("speed")
            }
            Button {
                id: files
                label: "Files in this folder"
                visible: window.queue.length > 1
                shape: '<path d="M4 6h16M4 12h10M4 18h10"/><path d="M17 12.5l4 3-4 3z" fill="INK"/>'
                onClicked: window.toggleMenu("queue")
            }
            Button {
                id: grow
                label: window.full ? "Leave full screen" : "Full screen"
                shape: window.full ? '<path d="M9 4v5H4M20 9h-5V4M15 20v-5h5M4 15h5v5"/>' : '<path d="M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5"/>'
                onClicked: window.fullscreen()
            }
        }

        // Where the film is, in the room left between the two
        Item {
            anchors { left: left.right; right: right.left; leftMargin: 14; rightMargin: 14; top: parent.top; bottom: parent.bottom }
            Txt { id: now; anchors.verticalCenter: parent.verticalCenter; text: window.clock(line.held >= 0 ? line.held : backend.position); font.pixelSize: 12 }
            Txt { id: whole; anchors { right: parent.right; verticalCenter: parent.verticalCenter } text: window.clock(backend.duration); font.pixelSize: 12; color: window.muted }
            Item {
                id: line
                property real held: -1      // where the knob is being dragged to
                readonly property real part: backend.duration > 0 ? Math.max(0, Math.min(1, (held >= 0 ? held : backend.position) / backend.duration)) : 0
                anchors { left: now.right; right: whole.left; leftMargin: 10; rightMargin: 10; verticalCenter: parent.verticalCenter }
                height: 24
                Rectangle {
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width
                    height: 4
                    radius: 2
                    color: window.tonal
                    Rectangle { width: parent.width * line.part; height: 4; radius: 2; color: window.accent }
                }
                Rectangle {
                    x: line.width * line.part - 6
                    anchors.verticalCenter: parent.verticalCenter
                    width: 12
                    height: 12
                    radius: 6
                    color: window.ink
                    visible: scrub.containsMouse || scrub.pressed
                }
                MouseArea {
                    id: scrub
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    function at(x) { return backend.duration * Math.max(0, Math.min(1, x / width)) }
                    onPressed: mouse => { line.held = at(mouse.x); backend.seek(line.held) }
                    onPositionChanged: mouse => { window.stir(); if (pressed) { line.held = at(mouse.x); backend.seek(line.held) } }
                    onReleased: line.held = -1
                    onCanceled: line.held = -1
                }
                // The time under the pointer
                Rectangle {
                    visible: scrub.containsMouse && backend.duration > 0
                    x: Math.max(0, Math.min(line.width - width, scrub.mouseX - width / 2))
                    y: -24
                    width: there.implicitWidth + 14
                    height: 22
                    radius: 7
                    color: "#F016181D"
                    Txt { id: there; anchors.centerIn: parent; text: window.clock(scrub.at(scrub.mouseX)); font.pixelSize: 12 }
                }
            }
        }
    }

    Menu {
        id: card
        readonly property var anchor: ({ subtitles: captions, audio: voices, speed: pace, queue: files })[window.menu]
        readonly property bool wide: window.menu === "queue"
        visible: window.menu !== "" && window.shown
        width: wide ? 320 : 240
        most: window.height - 56 - 16 - 8 - 72
        x: anchor ? Math.max(16, Math.min(window.width - width - 16, pill.x + right.x + anchor.x + anchor.width / 2 - width / 2)) : 0
        y: pill.y - height - 8
        heading: ({ subtitles: "Subtitles", audio: "Audio", speed: "Speed", queue: "In this folder" })[window.menu] || ""
        rows: {
            if (window.menu === "subtitles")
                return [{ name: "Off", on: !window.subtitleTracks.some(t => t.on) }].concat(window.subtitleTracks, [{ name: "Add a subtitle file…" }])
            if (window.menu === "audio") return window.audioTracks
            if (window.menu === "speed") return window.speeds.map(s => ({ name: s === 1 ? "Normal" : s + "×", on: Math.abs(s - backend.speed) < 0.01 }))
            return window.menu === "queue" ? window.queue : []
        }
        onPicked: index => {
            const menu = window.menu
            window.menu = ""
            if (menu === "audio") backend.chooseAudio(window.audioTracks[index].id)
            else if (menu === "speed") backend.chooseSpeed(window.speeds[index])
            else if (menu === "queue") backend.jump(index)
            else if (index === 0) backend.chooseSubtitle(0)
            else if (index <= window.subtitleTracks.length) backend.chooseSubtitle(window.subtitleTracks[index - 1].id)
            else window.choose(true)
        }
    }

    Glass {
        visible: backend.problem !== "" || window.broken
        width: Math.min(420, window.width - 48)
        height: 120
        x: (window.width - width) / 2
        y: (window.height - height) / 2
        corner: 14
        thicken: 0.2
        Txt {
            anchors { left: parent.left; right: parent.right; margins: 20 }
            y: 26
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            text: window.broken ? "Video cannot be shown on this computer" : backend.problem
        }
        Rectangle {
            anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 18 }
            visible: !window.broken
            width: another.implicitWidth + 36
            height: 34
            radius: 17
            color: window.tonal
            Txt { id: another; anchors.centerIn: parent; text: "Open another" }
            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: window.choose(false) }
        }
    }
}
