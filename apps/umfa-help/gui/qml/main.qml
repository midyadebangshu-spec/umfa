import QtQuick
import QtQuick.Window
import org.umfa.help

// Finds out what is wrong and puts it right
Window {
    id: window
    width: 900
    height: 640
    minimumWidth: 800
    minimumHeight: 600
    visible: true
    title: "Help"
    color: paper

    Backend { id: backend; Component.onCompleted: start() }
    Timer { interval: 100; repeat: true; running: true; onTriggered: backend.poll() }

    // The last thing found; empty until the first
    property var found: ({})
    Connections { target: backend; function onStateChanged() { window.found = JSON.parse(backend.state) } }

    readonly property var look: found.look || ({})
    readonly property bool night: look.dark !== false
    readonly property color paper: night ? "#0E1014" : "#FFFFFF"
    readonly property color card: night ? "#171A22" : "#F5F6F8"
    readonly property color tonal: night ? "#242A36" : "#E6E8ED"
    readonly property color line: night ? "#2A303D" : "#DDE0E6"
    readonly property color ink: night ? "#F1F3F6" : "#14151A"
    readonly property color muted: night ? "#9BA3AF" : "#5F6673"
    readonly property color broken: night ? "#FF7A7A" : "#B3261E"
    readonly property color accent: look.accent || "#FFCC00"

    // [page, picture, name]
    readonly property var everyday: [["sound", "sound", "Sound"], ["internet", "internet", "Internet"], ["space", "space", "Disk space"], ["updates", "update", "Updates"]]
    readonly property var devices: [["bluetooth", "bluetooth", "Bluetooth"], ["printer", "printer", "Printer"], ["microphone", "mic", "Microphone"],
                                    ["camera", "camera", "Camera"], ["drives", "drive", "USB drive"], ["screen", "screen", "Screen"]]
    readonly property var software: [["slow", "cpu", "Speed"], ["apps", "app", "Apps"], ["media", "note", "Playback"], ["drivers", "chip", "Drivers"]]
    readonly property var checks: everyday.concat(devices, software)
    function of(which) { return found[which] || ({}) }
    function wrong(which) { return of(which).checked === true && !of(which).fine }
    // Red only for what is surely wrong
    function surely(which) { return wrong(which) && of(which).certain !== false }
    readonly property bool checking: checks.some(check => of(check[0]).checked !== true)
    // What is surely wrong before what may be on purpose
    readonly property var troubled: checks.filter(check => surely(check[0])).concat(checks.filter(check => wrong(check[0]) && !surely(check[0])))
    readonly property var troubles: troubled.map(check => check[0])
    readonly property var others: checks.filter(check => !wrong(check[0]))

    function amount(bytes) {
        if (bytes >= 1e10) return Math.round(bytes / 1e9) + " GB"
        if (bytes >= 1e9) return (bytes / 1e9).toFixed(1) + " GB"
        if (bytes >= 1e6) return Math.round(bytes / 1e6) + " MB"
        return Math.round(bytes / 1e3) + " kB"
    }

    property string page: "home"

    Rectangle { anchors.fill: parent; color: window.paper; z: -1 }

    Rectangle {
        id: side
        width: 188
        height: parent.height
        color: window.card
        component Heading: Item {
            property alias text: words.text
            width: 168; height: 22
            Txt { id: words; x: 14; anchors.bottom: parent.bottom; anchors.bottomMargin: 2; font.pixelSize: 12; color: window.muted }
        }
        component Entry: Rectangle {
            id: entry
            property var check
            readonly property bool here: check[0] === window.page
            width: 168; height: 33; radius: 17
            color: here ? window.tonal : "transparent"
            border.width: activeFocus ? 2 : 0
            border.color: window.ink
            activeFocusOnTab: true
            Keys.onReturnPressed: window.page = check[0]
            Keys.onSpacePressed: window.page = check[0]
            Glyph { x: 14; anchors.verticalCenter: parent.verticalCenter; pic: entry.check[1]; color: entry.here ? window.ink : window.muted }
            Txt { x: 40; anchors.verticalCenter: parent.verticalCenter; text: entry.check[2]; font.weight: entry.here ? Font.DemiBold : Font.Normal }
            Rectangle { visible: entry.check[0] !== "home" && window.surely(entry.check[0]); x: parent.width - 18; anchors.verticalCenter: parent.verticalCenter; width: 7; height: 7; radius: 4; color: window.broken }
            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: window.page = entry.check[0] }
        }
        Flickable {
            x: 10; y: 10; width: 168; height: parent.height - 44
            contentHeight: entries.height
            boundsBehavior: Flickable.StopAtBounds
            clip: true
            Column {
                id: entries
                width: 168
                Entry { check: ["home", "overview", "Overview"] }
                Repeater { model: window.everyday; delegate: Entry { required property var modelData; check: modelData } }
                Heading { text: "Devices" }
                Repeater { model: window.devices; delegate: Entry { required property var modelData; check: modelData } }
                Heading { text: "Apps and speed" }
                Repeater { model: window.software; delegate: Entry { required property var modelData; check: modelData } }
            }
        }
        Txt { x: 20; width: 150; anchors.bottom: parent.bottom; anchors.bottomMargin: 12; text: "Nothing about you is sent."; font.pixelSize: 12; color: window.muted }
    }

    Item {
        x: side.width + 32; y: 28; width: parent.width - side.width - 64; height: parent.height - 56

        // Everything at a glance: what needs a look in rows, the rest small
        Flickable {
            anchors.fill: parent
            visible: window.page === "home"
            contentHeight: save.y + save.height
            boundsBehavior: Flickable.StopAtBounds
            clip: true
            Txt {
                text: window.troubles.length === 1 ? "One thing needs a look" : window.troubles.length > 1 ? window.troubles.length + " things need a look"
                    : window.checking ? "Checking…" : "Everything looks fine"
                font.pixelSize: 22; font.weight: Font.DemiBold
            }
            Txt { y: 34; text: backend.busy ? "Checking…" : "Checked just now."; color: window.muted }
            Button { anchors.right: parent.right; y: 4; label: "Check again"; enabled: !backend.busy; onChosen: backend.ask("check") }
            Rectangle {
                id: rows
                visible: window.troubled.length > 0
                y: 70; width: parent.width; height: visible ? window.troubled.length * 52 + 8 : 0; radius: 14; color: window.card
                Column {
                    y: 4; width: parent.width
                    Repeater {
                        model: window.troubled
                        delegate: Item {
                            id: row
                            required property var modelData
                            required property int index
                            readonly property string which: modelData[0]
                            readonly property color flag: window.surely(which) ? window.broken : window.ink
                            width: parent.width; height: 52
                            Rectangle { visible: row.index > 0; x: 62; width: parent.width - 62; height: 1; color: window.line }
                            Rectangle { x: 14; anchors.verticalCenter: parent.verticalCenter; width: 34; height: 34; radius: 17; color: window.tonal
                                        Glyph { anchors.centerIn: parent; across: 18; pic: row.modelData[1]; color: row.flag } }
                            Txt { x: 62; y: 8; text: row.modelData[2]; font.weight: Font.DemiBold }
                            Txt { x: 62; y: 28; width: parent.width - 62 - 130; text: window.of(row.which).head || ""; font.pixelSize: 12; color: row.flag; wrapMode: Text.NoWrap; elide: Text.ElideRight }
                            Button { anchors.right: parent.right; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter; label: "See why"; main: row.index === 0; onChosen: window.page = row.which }
                        }
                    }
                }
            }
            Grid {
                id: rest
                y: rows.visible ? rows.y + rows.height + 12 : 70
                width: parent.width; columns: 4; spacing: 8
                Repeater {
                    model: window.others
                    delegate: Rectangle {
                        id: tile
                        required property var modelData
                        readonly property var found: window.of(modelData[0])
                        width: (rest.width - 24) / 4; height: 36; radius: 12
                        color: over.containsMouse ? window.tonal : window.card
                        border.width: activeFocus ? 2 : 0
                        border.color: window.ink
                        activeFocusOnTab: true
                        Keys.onReturnPressed: window.page = modelData[0]
                        Keys.onSpacePressed: window.page = modelData[0]
                        Glyph { x: 12; anchors.verticalCenter: parent.verticalCenter; pic: tile.modelData[1]; color: tile.found.absent ? window.muted : window.ink }
                        Txt { x: 36; anchors.verticalCenter: parent.verticalCenter; text: tile.modelData[2]; color: tile.found.absent ? window.muted : window.ink }
                        Glyph { visible: tile.found.checked === true && !tile.found.absent; x: parent.width - 26; anchors.verticalCenter: parent.verticalCenter; pic: "tick"; color: window.muted }
                        Txt { visible: tile.found.checked !== true || !!tile.found.absent; anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
                              // An app or a file is picked on its page
                              text: tile.found.checked !== true ? "…" : ["apps", "media"].indexOf(tile.modelData[0]) >= 0 ? "›" : "–"; font.pixelSize: 12; color: window.muted }
                        MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: window.page = tile.modelData[0] }
                    }
                }
            }
            Rectangle {
                id: restore
                y: rest.y + rest.height + 14; width: parent.width; height: 52; radius: 14; color: "transparent"; border.color: window.line
                Txt { x: 18; y: 7; text: "Something else is wrong?"; font.weight: Font.DemiBold }
                Txt { x: 18; y: 28; width: parent.width - 18 - 150; text: "Go back to how this computer was on an earlier day."; font.pixelSize: 12; color: window.muted; wrapMode: Text.NoWrap; elide: Text.ElideRight }
                Button { anchors.right: parent.right; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter; label: "Open Restore"; onChosen: backend.ask("restore") }
            }
            Button { id: save; y: restore.y + restore.height + 12; label: "Save a report"; enabled: !backend.busy; onChosen: backend.ask("report") }
            Txt { anchors.verticalCenter: save.verticalCenter; x: save.width + 14; width: parent.width - x; text: window.found.said || "A text file to show someone who can help."; font.pixelSize: 12; color: window.muted }
        }

        Repeater {
            model: window.checks.filter(check => check[0] !== "space").map(check => check[0])
            delegate: FindingPage {
                required property string modelData
                anchors.fill: parent
                visible: window.page === modelData
                which: modelData
                found: window.found[modelData] || ({})
                busy: backend.busy
                onAsked: what => backend.ask(what)
                onWanted: where => window.page = where
            }
        }
        SpacePage {
            anchors.fill: parent
            visible: window.page === "space"
            found: window.found.space || ({})
            busy: backend.busy
            onAsked: what => backend.ask(what)
        }
    }

    // Pictures the window for checking: --page=sound --shot=<file>
    Timer {
        function value(name) {
            const word = Qt.application.arguments.find(a => String(a).startsWith(name))
            return word ? String(word).slice(name.length) : ""
        }
        interval: 1200
        running: value("--shot=") !== "" && !window.checking
        onTriggered: window.contentItem.grabToImage(result => { result.saveToFile(value("--shot=")); Qt.quit() })
        Component.onCompleted: if (value("--page=")) window.page = value("--page=")
    }
}
