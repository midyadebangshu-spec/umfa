import QtQuick
import QtQuick.Window
import org.umfa.monitor

// What the computer is doing, and what is doing it
Window {
    id: window
    width: 900
    height: 640
    minimumWidth: 760
    minimumHeight: 520
    visible: true
    title: "Monitor"
    color: paper

    Backend { id: backend; Component.onCompleted: start() }
    Timer { interval: 100; repeat: true; running: true; onTriggered: backend.poll() }

    // The last reading; empty until the first
    property var reading: ({})
    Connections { target: backend; function onStateChanged() { window.reading = JSON.parse(backend.state) } }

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
    // The graphs' lines, told apart by colour in this order
    readonly property var series: night ? ["#338ced", "#e76624", "#00a888", "#d28e05", "#e24d8b", "#0aac23", "#9887ef", "#eb6263"]
                                        : ["#257de0", "#f47230", "#00b894", "#f2a600", "#ee7fac", "#008a17", "#6a4ce2", "#ec4647"]

    function amount(bytes) {
        const units = ["B", "KB", "MB", "GB", "TB"]
        let value = bytes || 0, at = 0
        while (value >= 1000 && at < units.length - 1) { value /= 1024; at++ }
        return (at === 0 || value >= 100 || (at < 3 && value >= 10) ? Math.round(value) : value.toFixed(1)) + " " + units[at]
    }
    function lasting(seconds) {
        const minutes = Math.floor(seconds / 60), hours = Math.floor(minutes / 60), days = Math.floor(hours / 24)
        if (days) return days + " d " + hours % 24 + " h"
        return hours ? hours + " h " + minutes % 60 + " min" : minutes + " min"
    }

    property string page: "overview"

    Txt { x: 24; y: 18; text: "Monitor"; font.pixelSize: 22; font.weight: Font.DemiBold }
    Segmented {
        anchors { right: parent.right; rightMargin: 24 }
        y: 16
        width: 200
        options: [["overview", "Overview"], ["apps", "Apps"]]
        current: window.page
        onChosen: value => window.page = value
    }

    Item {
        anchors { fill: parent; leftMargin: 24; rightMargin: 24; topMargin: 62; bottomMargin: 16 }
        OverviewPage { id: overview; anchors.fill: parent; visible: window.page === "overview" }
        AppsPage { anchors.fill: parent; visible: window.page === "apps" }
    }

    Txt { anchors.centerIn: parent; visible: window.reading.cpu === undefined; text: "Reading…"; color: window.muted }

    // What could not be done
    Rectangle {
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 72 }
        width: said.implicitWidth + 32
        height: 40
        radius: 20
        color: window.ink
        opacity: hide.running ? 1 : 0
        visible: opacity > 0
        Behavior on opacity { NumberAnimation { duration: 200 * window.motion } }
        Txt { id: said; anchors.centerIn: parent; text: backend.message; color: window.paper; font.pixelSize: 13 }
        Timer { id: hide; interval: 4000 }
        Connections { target: backend; function onMessageChanged() { if (backend.message !== "") hide.restart(); else hide.stop() } }
    }

    // Pictures the window for checking: --page=apps --shot=<file>; --down shows the foot of the overview
    Timer {
        function value(name) {
            const found = Qt.application.arguments.find(a => String(a).startsWith(name))
            return found ? String(found).slice(name.length) : ""
        }
        interval: Number(value("--after=")) || 1200
        running: value("--shot=") !== "" && window.reading.cpu !== undefined
        onTriggered: {
            if (Qt.application.arguments.indexOf("--down") >= 0) overview.contentY = Math.max(0, overview.contentHeight - overview.height)
            window.contentItem.grabToImage(result => { result.saveToFile(value("--shot=")); Qt.quit() })
        }
        Component.onCompleted: if (value("--page=")) window.page = value("--page=")
    }
    // The window's colour is not part of the picture, so it is drawn too
    Rectangle { anchors.fill: parent; color: window.paper; z: -1 }
}
