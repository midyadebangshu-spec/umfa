import QtQuick
import QtQuick.Window
import org.umfa.backup

// Backup: copies of Home on another drive, and bringing them back
Window {
    id: window
    width: 900
    height: 640
    minimumWidth: 760
    minimumHeight: 560
    visible: true
    title: "Backup"
    color: paper

    Backend { id: backend; Component.onCompleted: start() }
    Timer { interval: 100; repeat: true; running: true; onTriggered: backend.poll() }
    // A drive plugged in or pulled out
    Timer { interval: 4000; repeat: true; running: window.visible && window.working === ""; onTriggered: backend.refresh() }

    property var reading: ({})
    Connections { target: backend; function onStateChanged() { window.reading = JSON.parse(backend.state) } }

    readonly property string working: backend.working
    readonly property real fraction: backend.fraction
    readonly property string current: backend.current
    readonly property bool ready: reading.drives !== undefined
    readonly property var look: reading.look || ({})
    readonly property bool night: look.dark !== false
    readonly property color paper: night ? "#0E1014" : "#F3F4F7"
    readonly property color card: night ? "#171A22" : "#FFFFFF"
    readonly property color edge: night ? "#12FFFFFF" : "#0F14151A"
    readonly property color line: night ? "#242935" : "#E9EBEF"
    readonly property color tonal: night ? "#242A36" : "#ECEEF2"
    readonly property color ink: night ? "#F1F3F6" : "#14151A"
    readonly property color muted: night ? "#9BA3AF" : "#5F6673"
    readonly property color accent: look.accent || "#FFCC00"
    readonly property real motion: look.motion === false ? 0 : 1

    property bool bringing: false
    readonly property string view: !ready ? "" : !reading.drive ? "setup" : bringing && reading.drive.there ? "bring" : "home"

    function setUp(uuid, password, again, protect) { backend.setUp(uuid, password, again, protect) }
    function backUp() { backend.backUp() }
    function browse(index, folder) { backend.browse(index, folder) }
    function bringBack(what) { backend.bringBack(what) }
    function leave() { backend.leave() }
    function setDaily(on) { backend.setDaily(on) }
    function stop() { backend.stop() }
    // Opens on the newest date
    function bring() { bringing = true; backend.browse(0, "") }
    function home() { bringing = false; backend.browse(-1, "") }

    function when(date) {
        const at = new Date(String(date))
        const days = Math.round((new Date().setHours(0, 0, 0, 0) - new Date(at).setHours(0, 0, 0, 0)) / 86400000)
        const day = days === 0 ? "Today" : days === 1 ? "Yesterday" : Qt.formatDate(at, at.getFullYear() === new Date().getFullYear() ? "d MMMM" : "d MMMM yyyy")
        return day + ", " + Qt.formatTime(at, "HH:mm")
    }

    Txt { x: 24; y: 18; text: window.view === "bring" ? "Bring files back" : "Backup"; font.pixelSize: 22; font.weight: Font.DemiBold }
    Txt {
        x: 24; y: 52
        color: window.muted
        text: window.view === "bring" ? "They go into a new folder in Home. Nothing there now is written over."
            : "Keep a copy of your files on another drive."
    }

    Item {
        id: stage
        anchors { fill: parent; leftMargin: 24; rightMargin: 24; topMargin: 84; bottomMargin: 56 }
        SetupPage { anchors.fill: parent; visible: window.view === "setup" }
        HomePage { anchors.fill: parent; visible: window.view === "home" }
        BringPage { anchors.fill: parent; visible: window.view === "bring" }
        Txt { anchors.centerIn: parent; visible: !window.ready; text: "Looking for drives…"; color: window.muted }
    }

    // What went wrong, or what was done
    Row {
        id: note
        readonly property string said: window.reading.said || ""
        readonly property string done: window.reading.done || ""
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 13 }
        spacing: 12
        visible: window.working === "" && (said !== "" || done !== "")
        Txt {
            anchors.verticalCenter: parent.verticalCenter
            width: Math.min(implicitWidth, window.width - 200)
            text: note.said || note.done
            color: note.said ? window.ink : window.muted
            font.weight: note.said ? Font.DemiBold : Font.Normal
        }
        Button { visible: (window.reading.restored || "") !== ""; text: "Open folder"; onClicked: backend.openRestored() }
    }
    Txt {
        id: stay
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 20 }
        visible: false
        text: "Still working. Press Stop first, or leave this window open."
        font.weight: Font.DemiBold
    }
    onWorkingChanged: if (working === "") stay.visible = false
    // Closing would leave restic running with nothing to show for it
    onClosing: close => {
        if (working === "backup" || working === "restore") { close.accepted = false; stay.visible = true }
    }
}
