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

    // Opened from a right click elsewhere: --about=<page>, --about=apps:<app>, or
    // --about=media with the file after it
    function about() {
        const words = Qt.application.arguments.slice(1).map(String)
        const given = words.find(word => word.startsWith("--about="))
        if (!given) return ""
        const [page, thing] = given.slice(8).split(/:(.*)/)
        if (page !== "space" && !window.checks.some(check => check[0] === page)) return ""
        window.page = page
        const file = words.find(word => word.startsWith("/"))
        if (page === "media" && file) return "pick:media:" + file
        return thing ? "pick:" + page + ":" + thing : "check:" + page
    }
    Backend { id: backend; Component.onCompleted: start(window.about()) }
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
    readonly property var everyday: [["sound", "sound", "Sound"], ["internet", "internet", "Internet"], ["space", "space", "Disk space"], ["updates", "update", "Updates"], ["health", "shield", "Health"], ["startup", "power", "Startup"]]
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
        Rectangle { anchors.right: parent.right; width: 1; height: parent.height; color: window.line }
        component Heading: Item {
            property alias text: words.text
            width: 168; height: 22
            Txt { id: words; x: 12; anchors.bottom: parent.bottom; anchors.bottomMargin: 2; font.pixelSize: 12; font.weight: Font.DemiBold; color: window.muted }
        }
        component Entry: Rectangle {
            id: entry
            property var check
            readonly property bool here: check[0] === window.page
            width: 168; height: 31; radius: 6
            color: here ? window.tonal : "transparent"
            border.width: activeFocus ? 2 : 0
            border.color: window.ink
            activeFocusOnTab: true
            Keys.onReturnPressed: window.page = check[0]
            Keys.onSpacePressed: window.page = check[0]
            Glyph { x: 12; anchors.verticalCenter: parent.verticalCenter; pic: entry.check[1]; color: entry.here ? window.ink : window.muted }
            Txt { x: 38; anchors.verticalCenter: parent.verticalCenter; text: entry.check[2]; font.weight: entry.here ? Font.DemiBold : Font.Normal }
            Rectangle { visible: entry.check[0] !== "home" && window.surely(entry.check[0]); x: parent.width - 18; anchors.verticalCenter: parent.verticalCenter; width: 6; height: 6; radius: 1; color: window.broken }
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
            Panel {
                id: rows
                visible: window.troubled.length > 0
                y: 68; width: parent.width; height: visible ? window.troubled.length * 44 + 2 : 0
                Column {
                    y: 1; width: parent.width
                    Repeater {
                        model: window.troubled
                        delegate: Item {
                            id: row
                            required property var modelData
                            required property int index
                            readonly property string which: modelData[0]
                            readonly property bool surely: window.surely(which)
                            width: parent.width; height: 44
                            Rectangle { visible: row.index > 0; x: 1; width: parent.width - 2; height: 1; color: window.line }
                            Glyph { x: 14; anchors.verticalCenter: parent.verticalCenter; pic: row.modelData[1]; color: row.surely ? window.broken : window.ink }
                            Txt { x: 40; width: 100; anchors.verticalCenter: parent.verticalCenter; text: row.modelData[2]; font.weight: Font.DemiBold; wrapMode: Text.NoWrap; elide: Text.ElideRight }
                            Txt { x: 146; width: parent.width - 146 - 176; anchors.verticalCenter: parent.verticalCenter; text: window.of(row.which).head || ""
                                  color: row.surely ? window.broken : window.muted; wrapMode: Text.NoWrap; elide: Text.ElideRight }
                            Tag { anchors.right: see.left; anchors.rightMargin: 10; anchors.verticalCenter: parent.verticalCenter; label: row.surely ? "Problem" : "Check"; bad: row.surely }
                            Button { id: see; anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter; label: "See why"; main: row.index === 0; onChosen: window.page = row.which }
                        }
                    }
                }
            }
            Txt { id: restHead; y: rows.visible ? rows.y + rows.height + 16 : 68; text: window.troubled.length > 0 ? "Everything else" : "All checks"
                  font.pixelSize: 12; font.weight: Font.DemiBold; color: window.muted }
            Panel {
                id: rest
                y: restHead.y + restHead.height + 6; width: parent.width; height: lines * 34 + 2
                readonly property int lines: Math.ceil(window.others.length / 3)
                Grid {
                    x: 1; y: 1; columns: 3
                    Repeater {
                        model: window.others
                        delegate: Item {
                            id: tile
                            required property var modelData
                            required property int index
                            readonly property var found: window.of(modelData[0])
                            // An app or a file is picked on its page
                            readonly property string state: found.checked !== true ? "…" : !found.absent ? "OK" : ["apps", "media"].indexOf(modelData[0]) >= 0 ? "Choose" : "None"
                            width: (rest.width - 2) / 3; height: 34
                            activeFocusOnTab: true
                            Keys.onReturnPressed: window.page = modelData[0]
                            Keys.onSpacePressed: window.page = modelData[0]
                            Rectangle { anchors.fill: parent; anchors.margins: 2; radius: 6; visible: over.containsMouse || tile.activeFocus; color: window.tonal
                                        border.width: tile.activeFocus ? 2 : 0; border.color: window.ink }
                            Rectangle { visible: tile.index % 3 < 2; anchors.right: parent.right; width: 1; height: parent.height; color: window.line }
                            Rectangle { visible: Math.floor(tile.index / 3) < rest.lines - 1; anchors.bottom: parent.bottom; width: parent.width; height: 1; color: window.line }
                            Glyph { x: 12; anchors.verticalCenter: parent.verticalCenter; pic: tile.modelData[1]; color: window.muted }
                            Txt { x: 38; anchors.verticalCenter: parent.verticalCenter; text: tile.modelData[2]; color: tile.found.absent ? window.muted : window.ink }
                            Tag { anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter; label: tile.state }
                            MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: window.page = tile.modelData[0] }
                        }
                    }
                }
            }
            Panel {
                id: restore
                y: rest.y + rest.height + 16; width: parent.width; height: 48
                Txt { x: 14; y: 6; text: "Something else is wrong?"; font.weight: Font.DemiBold }
                Txt { x: 14; y: 25; width: parent.width - 14 - 150; text: "Go back to how this computer was on an earlier day."; font.pixelSize: 12; color: window.muted; wrapMode: Text.NoWrap; elide: Text.ElideRight }
                Button { anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter; label: "Open Restore"; onChosen: backend.ask("restore") }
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
