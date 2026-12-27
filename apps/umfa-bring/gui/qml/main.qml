import QtQuick
import QtQuick.Window
import org.umfa.bring

// Bring my files: from a Windows drive into Home
Window {
    id: window
    width: 900
    height: 640
    minimumWidth: 760
    minimumHeight: 560
    visible: true
    title: "Bring my files"
    color: paper

    Backend { id: backend; Component.onCompleted: start() }
    Timer { interval: 100; repeat: true; running: true; onTriggered: backend.poll() }
    // A drive plugged in or pulled out
    Timer { interval: 4000; repeat: true; running: window.visible && window.working === "" && window.view === "found"; onTriggered: backend.refresh() }

    property var reading: ({})
    Connections { target: backend; function onStateChanged() { window.reading = JSON.parse(backend.state) } }

    readonly property string working: backend.working
    readonly property real fraction: backend.fraction
    readonly property string current: backend.current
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
    readonly property string view: reading.page || ""

    function lookInside() { backend.look() }
    function choose(who) { backend.choose(who) }
    function copyTicked(ids) { backend.copyTicked(JSON.stringify(ids)) }
    function back() { backend.back() }
    function stop() { backend.stop() }
    function openHome() { backend.openHome() }

    function size(bytes) {
        return bytes < 1e3 ? bytes + " bytes" : bytes < 1e6 ? Math.floor(bytes / 1e3) + " KB"
            : bytes < 1e9 ? (bytes / 1e6).toFixed(1) + " MB" : bytes < 1e12 ? (bytes / 1e9).toFixed(1) + " GB" : (bytes / 1e12).toFixed(1) + " TB"
    }

    Txt { x: 24; y: 18; text: "Bring my files"; font.pixelSize: 22; font.weight: Font.DemiBold }
    Txt {
        x: 24; y: 52
        width: parent.width - 48
        color: window.muted
        text: window.view === "who" ? "Whose files?"
            : window.view === "choose" ? (window.reading.who ? "Tick what to copy from " + window.reading.who + "'s files and the other drives." : "Tick what to copy.")
            : window.view === "done" ? "Your files are in Home."
            : "Copy your files from Windows. The old drive is only read."
    }

    Item {
        id: stage
        anchors { fill: parent; leftMargin: 24; rightMargin: 24; topMargin: 84; bottomMargin: 20 }
        FoundPage { anchors.fill: parent; visible: window.view === "found" && window.working !== "copying" }
        WhoPage { anchors.fill: parent; visible: window.view === "who" }
        ChoosePage { anchors.fill: parent; visible: window.view === "choose" && window.working !== "copying" }
        DonePage { anchors.fill: parent; visible: window.view === "done" }
        Bar {
            width: Math.min(parent.width, 600)
            anchors.centerIn: parent
            visible: window.working === "copying"
            title: window.fraction > 0 ? "Copying" : "Getting ready"
        }
    }

    Txt {
        id: stay
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 60 }
        visible: false
        text: "Still copying. Press Stop first, or leave this window open."
        font.weight: Font.DemiBold
    }
    onWorkingChanged: if (working !== "copying") stay.visible = false
    onClosing: close => {
        if (working === "copying") { close.accepted = false; stay.visible = true }
        else backend.closeDown()
    }
}
