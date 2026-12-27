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
    readonly property var checks: [["sound", "sound", "Sound"], ["internet", "internet", "Internet"], ["space", "space", "Disk space"], ["updates", "update", "Updates"]]
    function of(which) { return found[which] || ({}) }
    function wrong(which) { return of(which).checked === true && !of(which).fine }
    // Red only for what is surely wrong
    function surely(which) { return wrong(which) && of(which).certain !== false }
    readonly property bool checking: checks.some(check => of(check[0]).checked !== true)
    readonly property var troubles: checks.filter(check => wrong(check[0])).map(check => check[0])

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
        Column {
            x: 10; y: 12; width: 168; spacing: 2
            Repeater {
                model: [["home", "overview", "Overview"]].concat(window.checks)
                delegate: Rectangle {
                    id: entry
                    required property var modelData
                    readonly property bool here: modelData[0] === window.page
                    width: 168; height: 36; radius: 18
                    color: here ? window.tonal : "transparent"
                    border.width: activeFocus ? 2 : 0
                    border.color: window.ink
                    activeFocusOnTab: true
                    Keys.onReturnPressed: window.page = modelData[0]
                    Keys.onSpacePressed: window.page = modelData[0]
                    Glyph { x: 14; anchors.verticalCenter: parent.verticalCenter; pic: entry.modelData[1]; color: entry.here ? window.ink : window.muted }
                    Txt { x: 40; anchors.verticalCenter: parent.verticalCenter; text: entry.modelData[2]; font.weight: entry.here ? Font.DemiBold : Font.Normal }
                    Rectangle { visible: entry.modelData[0] !== "home" && window.surely(entry.modelData[0]); x: parent.width - 18; anchors.verticalCenter: parent.verticalCenter; width: 7; height: 7; radius: 4; color: window.broken }
                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: window.page = entry.modelData[0] }
                }
            }
        }
        Txt { x: 20; width: 150; anchors.bottom: parent.bottom; anchors.bottomMargin: 16; text: "Nothing about you is sent."; font.pixelSize: 12; color: window.muted }
    }

    Item {
        x: side.width + 32; y: 28; width: parent.width - side.width - 64; height: parent.height - 56

        // Everything at a glance
        Item {
            anchors.fill: parent
            visible: window.page === "home"
            Txt {
                text: window.troubles.length === 1 ? "One thing needs a look" : window.troubles.length > 1 ? window.troubles.length + " things need a look"
                    : window.checking ? "Checking…" : "Everything looks fine"
                font.pixelSize: 22; font.weight: Font.DemiBold
            }
            Txt { y: 34; text: backend.busy ? "Checking…" : "Checked just now."; color: window.muted }
            Button { anchors.right: parent.right; y: 4; label: "Check again"; enabled: !backend.busy; onChosen: backend.ask("check") }
            Rectangle {
                id: rows
                y: 70; width: parent.width; height: 4 * 64 + 8; radius: 14; color: window.card
                Column {
                    y: 4; width: parent.width
                    Repeater {
                        model: window.checks
                        delegate: Item {
                            id: row
                            required property var modelData
                            required property int index
                            readonly property string which: modelData[0]
                            readonly property bool wrong: window.found[which] !== undefined && window.wrong(which)
                            readonly property bool known: window.found[which] !== undefined && window.of(which).checked === true
                            readonly property color flag: window.of(which).certain === false ? window.ink : window.broken
                            width: parent.width; height: 64
                            Rectangle { visible: row.index > 0; x: 62; width: parent.width - 62; height: 1; color: window.line }
                            Rectangle { x: 14; anchors.verticalCenter: parent.verticalCenter; width: 36; height: 36; radius: 18; color: window.tonal
                                        Glyph { anchors.centerIn: parent; across: 18; pic: row.modelData[1]; color: row.wrong ? row.flag : window.ink } }
                            Txt { x: 62; y: 13; text: row.modelData[2]; font.weight: Font.DemiBold }
                            Txt { x: 62; y: 34; width: parent.width - 62 - 130; text: row.known ? window.of(row.which).head : "Checking…"; font.pixelSize: 12; color: row.wrong ? row.flag : window.muted; wrapMode: Text.NoWrap; elide: Text.ElideRight }
                            Button { visible: row.wrong; anchors.right: parent.right; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter; label: "See why"; main: window.troubles[0] === row.which; onChosen: window.page = row.which }
                            Glyph { visible: row.known && !row.wrong; anchors.right: parent.right; anchors.rightMargin: 24; anchors.verticalCenter: parent.verticalCenter; across: 18; pic: "tick"; color: window.muted }
                        }
                    }
                }
            }
            Rectangle {
                id: restore
                y: rows.y + rows.height + 16; width: parent.width; height: 68; radius: 14; color: "transparent"; border.color: window.line
                Txt { x: 18; y: 15; text: "Something else is wrong?"; font.weight: Font.DemiBold }
                Txt { x: 18; y: 37; width: parent.width - 18 - 150; text: "Go back to how this computer was on an earlier day."; font.pixelSize: 12; color: window.muted; wrapMode: Text.NoWrap; elide: Text.ElideRight }
                Button { anchors.right: parent.right; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter; label: "Open Restore"; onChosen: backend.ask("restore") }
            }
            Button { id: save; y: restore.y + restore.height + 16; label: "Save a report"; enabled: !backend.busy; onChosen: backend.ask("report") }
            Txt { anchors.verticalCenter: save.verticalCenter; x: save.width + 14; width: parent.width - x; text: window.found.said || "A text file to show someone who can help."; font.pixelSize: 12; color: window.muted }
        }

        Repeater {
            model: ["sound", "internet", "updates"]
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
