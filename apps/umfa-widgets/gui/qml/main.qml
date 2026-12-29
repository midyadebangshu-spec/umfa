import QtQuick
import QtQuick.Window
import org.umfa.widgets

// The widgets there are, to put on the home screen
Window {
    id: window
    width: 900
    height: 640
    minimumWidth: 640
    minimumHeight: 480
    visible: true
    title: "Widgets"
    color: paper

    Backend { id: backend; Component.onCompleted: start() }
    Timer { interval: 100; repeat: true; running: true; onTriggered: backend.poll() }

    property var reading: ({})
    Connections {
        target: backend
        function onStateChanged() { window.reading = JSON.parse(backend.state) }
        function onAddedChanged() { if (backend.added !== "") { window.justAdded = backend.added; forget.restart() } }
    }
    property string justAdded: ""
    Timer { id: forget; interval: 2000; onTriggered: window.justAdded = "" }

    property date now: new Date()
    Timer { interval: 1000; repeat: true; running: true; onTriggered: window.now = new Date() }

    readonly property var look: reading.look || ({})
    readonly property bool night: look.dark !== false
    readonly property color paper: night ? "#0E1014" : "#F3F4F7"
    readonly property color card: night ? "#171A22" : "#FFFFFF"
    readonly property color edge: night ? "#12FFFFFF" : "#0F14151A"
    readonly property color tonal: night ? "#242A36" : "#ECEEF2"
    readonly property color ink: night ? "#F1F3F6" : "#14151A"
    readonly property color muted: night ? "#9BA3AF" : "#5F6673"
    readonly property color accent: look.accent || "#FFCC00"

    readonly property var widgets: {
        const words = search.text.trim().toLowerCase()
        return (reading.widgets || []).filter(w => (w.title + " " + w.about).toLowerCase().indexOf(words) >= 0)
    }
    property string current: ""

    Txt { x: 24; y: 18; text: "Widgets"; font.pixelSize: 22; font.weight: Font.DemiBold }
    Txt { x: 24; y: 52; text: "Press Add, or drag one to your home screen."; color: window.muted }

    Rectangle {
        anchors { right: parent.right; rightMargin: 24 }
        y: 24
        width: 240; height: 36; radius: 18
        color: window.card
        border.width: 1
        border.color: search.activeFocus ? window.muted : window.edge
        TextInput {
            id: search
            anchors { fill: parent; leftMargin: 16; rightMargin: 16 }
            verticalAlignment: TextInput.AlignVCenter
            clip: true
            focus: true
            color: window.ink
            font.family: "Inter"
            font.pixelSize: 13
            activeFocusOnTab: true
            Keys.onEscapePressed: text = ""
            Txt { anchors.verticalCenter: parent.verticalCenter; visible: parent.text === ""; text: "Search widgets"; color: window.muted }
        }
    }

    Flickable {
        id: scroll
        anchors { fill: parent; topMargin: 88; leftMargin: 24; rightMargin: 24 }
        contentHeight: grid.height + 24
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Grid {
            id: grid
            columns: Math.max(2, Math.floor((scroll.width + 14) / 276))
            spacing: 14
            readonly property real cell: (scroll.width - (columns - 1) * spacing) / columns
            Repeater {
                model: window.widgets
                Card {
                    required property var modelData
                    widget: modelData
                    width: grid.cell
                    current: window.current === widget.id
                    added: window.justAdded === widget.id
                    onPointed: window.current = widget.id
                    onAdd: size => backend.add(widget.id, size)
                    // Keep the card in hand in sight
                    onActiveFocusChanged: if (activeFocus) scroll.contentY = Math.max(Math.min(scroll.contentY, y), y + height + 24 - scroll.height)
                }
            }
        }
    }

    Txt {
        anchors.centerIn: parent
        visible: window.widgets.length === 0
        text: window.reading.widgets === undefined ? "Looking…" : search.text ? "No widget by that name" : "No widgets are installed"
        color: window.muted
    }

    // What could not be done
    Rectangle {
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 24 }
        width: Math.min(parent.width - 48, said.implicitWidth + 32)
        height: 40
        radius: 20
        color: window.ink
        visible: backend.message !== ""
        Txt { id: said; anchors.centerIn: parent; width: parent.width - 32; horizontalAlignment: Text.AlignHCenter; text: backend.message; color: window.paper }
    }

    // Pictures the window for checking: --shot=<file>
    Timer {
        function value(name) {
            const found = Qt.application.arguments.find(a => String(a).startsWith(name))
            return found ? String(found).slice(name.length) : ""
        }
        interval: 1500
        running: value("--shot=") !== ""
        onTriggered: window.contentItem.grabToImage(r => { r.saveToFile(value("--shot=")); Qt.quit() })
    }
}
