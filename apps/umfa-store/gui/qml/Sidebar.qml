import QtQuick
import QtQuick.Controls.impl

// A panel floating beside the pages: search, the sections, and what is being
// worked on
Item {
    id: side
    width: 246
    property alias field: entry
    // The chosen one; empty while search results are shown
    property string current: "home"

    Rectangle {
        id: panel
        anchors { fill: parent; margins: 10; rightMargin: 0 }
        radius: 18
        border.width: 1
        border.color: window.night ? "#12FFFFFF" : "#1214151A"
        gradient: Gradient {
            GradientStop { position: 0; color: window.night ? "#1B1F28" : "#FFFFFF" }
            GradientStop { position: 0.7; color: window.night ? "#12151B" : "#F3F4F7" }
        }
    }

    Row {
        x: 30
        y: 28
        spacing: 11
        Image { width: 22; height: 24; sourceSize: Qt.size(44, 48); source: window.night ? "icons/mark.svg" : "icons/mark-ink.svg" }
        Txt { anchors.verticalCenter: parent.verticalCenter; text: "Software Store"; font.pixelSize: 15; font.weight: Font.DemiBold }
    }

    Rectangle {
        x: 20
        y: 70
        width: side.width - 30
        height: 36
        radius: 12
        color: window.night ? "#47000000" : "#ECEEF2"
        border.width: entry.activeFocus ? 2 : 0
        border.color: window.muted
        IconImage { x: 12; anchors.verticalCenter: parent.verticalCenter; width: 16; height: 16; sourceSize: Qt.size(16, 16); source: "icons/search.svg"; color: window.muted }
        Txt { x: 38; anchors.verticalCenter: parent.verticalCenter; text: "Search apps"; color: window.muted; font.pixelSize: 13; visible: entry.text === "" }
        Rectangle {
            anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter }
            width: shortcut.implicitWidth + 12
            height: 20
            radius: 6
            color: "#2E7F8796"
            visible: entry.text === "" && !entry.activeFocus
            Txt { id: shortcut; anchors.centerIn: parent; text: "Ctrl F"; color: window.muted; font.pixelSize: 12; font.weight: Font.DemiBold }
        }
        TextInput {
            id: entry
            anchors { fill: parent; leftMargin: 38; rightMargin: 12 }
            verticalAlignment: TextInput.AlignVCenter
            color: window.ink
            selectionColor: "#FFCC00"
            selectedTextColor: "#14151A"
            font.family: "Inter"
            font.pixelSize: 13
            clip: true
            activeFocusOnTab: true
            Accessible.name: "Search apps"
            onTextEdited: window.typed()
        }
    }

    Item {
        id: links
        x: 20
        y: 120
        width: side.width - 30

        // The highlight stretches over the way and then gathers, like a drop
        Rectangle {
            id: drop
            property real goal: 0
            width: parent.width
            height: 38
            radius: 12
            visible: side.current !== ""
            color: window.night ? "#17FFFFFF" : "#FFFFFF"
            border.width: 1
            border.color: window.night ? "#14FFFFFF" : "#1414151A"
            Behavior on y { NumberAnimation { duration: 240 * window.motion; easing.type: Easing.OutBack; easing.overshoot: 1.1 } }
            Behavior on height { NumberAnimation { duration: 200 * window.motion; easing.type: Easing.OutCubic } }
            Timer { id: gather; interval: 150 * window.motion; onTriggered: { drop.y = drop.goal; drop.height = 38 } }
        }

        function follow() {
            for (let i = 0; i < entries.count; i++) {
                const item = entries.itemAt(i)
                if (!item || item.name !== side.current) continue
                drop.goal = item.y
                if (window.motion === 0 || drop.y === item.y) { drop.y = item.y; drop.height = 38; return }
                const from = drop.y
                drop.y = Math.min(from, item.y)
                drop.height = Math.abs(item.y - from) + 38
                gather.restart()
            }
        }

        Column {
            width: parent.width
            spacing: 2
            Repeater {
                id: entries
                model: window.sections
                Item {
                    id: link
                    required property var modelData
                    readonly property string name: modelData[0]
                    readonly property bool divider: name === ""
                    readonly property bool current: side.current === name
                    width: parent.width
                    height: divider ? 19 : 38
                    activeFocusOnTab: !divider
                    Accessible.role: Accessible.Button
                    Accessible.name: modelData[1]
                    Keys.onReturnPressed: window.go(name)
                    Keys.onSpacePressed: window.go(name)
                    Rectangle { visible: link.divider; anchors.centerIn: parent; width: parent.width - 24; height: 1; color: window.line }
                    Rectangle { anchors.fill: parent; radius: 12; color: "transparent"; border.width: link.activeFocus ? 2 : 0; border.color: window.ink }
                    IconImage {
                        x: 12
                        anchors.verticalCenter: parent.verticalCenter
                        width: 20
                        height: 20
                        sourceSize: Qt.size(20, 20)
                        source: link.divider ? "" : "icons/" + link.modelData[2] + (link.current ? "-on" : "") + ".svg"
                        color: link.current || over.containsMouse ? window.ink : window.muted
                        scale: over.containsMouse ? 1.18 : 1
                        Behavior on scale { NumberAnimation { duration: 180 * window.motion; easing.type: Easing.OutBack } }
                    }
                    Txt {
                        x: 44
                        anchors.verticalCenter: parent.verticalCenter
                        text: link.modelData[1]
                        color: link.current || over.containsMouse ? window.ink : window.muted
                        font.weight: link.current ? Font.DemiBold : Font.Normal
                    }
                    // How much is installed, and how many updates wait
                    Txt {
                        anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
                        visible: link.name === "installed" && backend.installedCount > 0
                        text: backend.installedCount
                        color: window.muted
                        font.pixelSize: 12
                    }
                    Rectangle {
                        anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter }
                        visible: link.name === "updates" && window.pending.apps.length > 0
                        width: Math.max(20, due.implicitWidth + 10)
                        height: 20
                        radius: 10
                        color: "#3D7F8796"
                        Txt { id: due; anchors.centerIn: parent; text: window.pending.apps.length; font.pixelSize: 12; font.weight: Font.DemiBold }
                    }
                    MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; enabled: !link.divider && !backend.loading; onClicked: window.go(link.name) }
                }
            }
        }
    }
    onCurrentChanged: links.follow()

    // What is being installed or removed, wherever one browses
    Rectangle {
        id: busy
        readonly property bool on: backend.jobId !== ""
        readonly property bool app: backend.jobId !== "*" && !backend.jobId.startsWith("source.")
        anchors { left: panel.left; right: panel.right; bottom: panel.bottom; margins: 10 }
        height: 58
        radius: 14
        color: window.night ? "#1A7F8796" : "#147F8796"
        opacity: on ? 1 : 0
        visible: opacity > 0
        Behavior on opacity { NumberAnimation { duration: 260 * window.motion } }
        AppIcon { x: 10; anchors.verticalCenter: parent.verticalCenter; width: 32; height: 32; visible: busy.app; source: busy.app ? backend.jobIcon : ""; name: backend.jobName }
        Column {
            anchors { left: parent.left; leftMargin: busy.app ? 52 : 12; right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
            spacing: 7
            Item {
                width: parent.width
                height: what.height
                Txt { id: what; width: parent.width - 40; text: backend.jobId === "*" ? "Updating apps" : backend.jobName; font.pixelSize: 13; font.weight: Font.DemiBold }
                Txt { anchors.right: parent.right; text: backend.jobPercent + "%"; color: window.muted; font.pixelSize: 13; font.weight: Font.DemiBold }
            }
            Rectangle {
                width: parent.width
                height: 4
                radius: 2
                color: window.line
                Rectangle { height: 4; radius: 2; color: "#FFCC00"; width: parent.width * backend.jobPercent / 100 }
            }
        }
        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            onClicked: if (backend.jobId === "*") window.go("updates"); else if (busy.app) window.open(backend.jobId, null); else window.go("add")
        }
    }
}
