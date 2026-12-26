import QtQuick
import QtQuick.Window
import org.umfa.metadata

// "Remove Metadata" from a file's right-click menu: what each file carries
// besides what it shows, and a button to take it out
Window {
    id: window
    width: 460
    // The height follows what is shown, which arrives after the window is up.
    // Do not lock it with a minimum and maximum: a window manager then holds the
    // window at its first, empty size and cuts the rest off
    height: page.implicitHeight + 48
    minimumWidth: width
    maximumWidth: width
    visible: true
    flags: Qt.Dialog
    title: "Remove Metadata"
    color: paper

    Backend { id: backend; Component.onCompleted: start() }

    readonly property bool night: backend.dark
    readonly property color paper: night ? "#0E1014" : "#FFFFFF"
    readonly property color surface: night ? "#15181E" : "#F4F5F7"
    readonly property color raised: night ? "#252A35" : "#E2E5EA"
    readonly property color edge: night ? "#2A2F3A" : "#D8DBE1"
    readonly property color ink: night ? "#F1F3F6" : "#14151A"
    readonly property color muted: night ? "#9BA3AF" : "#5F6673"
    readonly property color caution: night ? "#FFA94D" : "#9A5300"

    readonly property bool busy: backend.state === "reading" || backend.state === "working"
    readonly property bool done: backend.state === "done"
    readonly property var rows: JSON.parse(backend.files || "[]")
    property bool replace: false

    Timer { interval: 120; repeat: true; running: window.busy; onTriggered: backend.poll() }
    Shortcut { sequences: [StandardKey.Cancel]; onActivated: Qt.quit() }

    component Words: Text {
        color: window.ink
        font.family: "Inter"
        font.pixelSize: 13
        lineHeight: 1.2
        wrapMode: Text.WordWrap
        textFormat: Text.PlainText
    }

    component Button: Rectangle {
        id: button
        property string label
        property bool main: false
        signal pressed()
        implicitWidth: Math.max(96, caption.implicitWidth + 32)
        implicitHeight: 36
        radius: 8
        opacity: enabled ? 1 : 0.45
        color: main ? (hover.containsMouse ? "#FFD633" : "#FFCC00") : (hover.containsMouse ? window.edge : window.raised)
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.name: label
        Accessible.onPressAction: pressed()
        Keys.onSpacePressed: pressed()
        Keys.onReturnPressed: pressed()
        Keys.onEnterPressed: pressed()
        Rectangle { anchors { fill: parent; margins: -3 } radius: 11; color: "transparent"; border.width: 2; border.color: window.muted; visible: button.activeFocus }
        Text {
            id: caption
            anchors.centerIn: parent
            text: button.label
            color: button.main ? "#14151A" : window.ink
            font.family: "Inter"
            font.pixelSize: 13
            font.weight: Font.Medium
        }
        MouseArea { id: hover; anchors.fill: parent; hoverEnabled: true; onClicked: button.pressed() }
    }

    Column {
        id: page
        x: 24
        y: 24
        width: window.width - 48
        spacing: 14

        Column {
            width: parent.width
            spacing: 3
            Words {
                width: parent.width
                text: window.done ? "Done" : "Remove metadata"
                font.pixelSize: 22
                font.weight: Font.DemiBold
            }
            Words {
                width: parent.width
                text: backend.state === "reading" ? "Looking…" : backend.state === "working" ? "Removing…" : backend.heading
                color: window.muted
                font.pixelSize: 12
                elide: Text.ElideMiddle
                wrapMode: Text.NoWrap
            }
        }

        Rectangle {
            visible: window.rows.length > 0
            width: parent.width
            height: list.height + 8
            radius: 12
            color: window.surface
            border.color: window.edge
            ListView {
                id: list
                x: 4
                y: 4
                width: parent.width - 8
                height: Math.min(contentHeight, 260)
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                model: window.rows
                delegate: Item {
                    id: row
                    required property var modelData
                    width: list.width
                    height: Math.max(52, said.implicitHeight + 16)
                    Column {
                        id: said
                        x: 12
                        width: parent.width - 24
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: 2
                        Words { width: parent.width; text: row.modelData.name; elide: Text.ElideMiddle; wrapMode: Text.NoWrap }
                        Words {
                            width: parent.width
                            text: row.modelData.says
                            font.pixelSize: 12
                            color: row.modelData.bad ? window.caution : window.muted
                        }
                    }
                }
            }
        }

        Words {
            width: parent.width
            visible: text !== ""
            text: backend.stays
            font.pixelSize: 12
            color: window.caution
        }

        // Off unless asked for: the originals cannot be brought back
        Item {
            id: choice
            visible: !window.done && backend.any
            width: parent.width
            height: 40
            activeFocusOnTab: true
            Accessible.role: Accessible.CheckBox
            Accessible.name: "Replace the original files"
            Accessible.checked: window.replace
            Accessible.onPressAction: window.replace = !window.replace
            Keys.onSpacePressed: window.replace = !window.replace
            Column {
                anchors.verticalCenter: parent.verticalCenter
                width: parent.width - 60
                spacing: 2
                Words { width: parent.width; text: "Replace the original files" }
                Words {
                    width: parent.width
                    text: window.replace ? "The details are gone for good" : "Off: a clean copy is saved beside each one"
                    font.pixelSize: 12
                    color: window.muted
                }
            }
            Rectangle {
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                width: 40
                height: 22
                radius: 11
                color: window.replace ? "#FFCC00" : window.raised
                border.width: choice.activeFocus ? 2 : 0
                border.color: window.muted
                Rectangle {
                    y: 3
                    x: window.replace ? 21 : 3
                    width: 16
                    height: 16
                    radius: 8
                    color: window.replace ? "#14151A" : window.ink
                    Behavior on x { NumberAnimation { duration: 120 } }
                }
            }
            MouseArea { anchors.fill: parent; onClicked: window.replace = !window.replace }
        }

        Row {
            anchors.right: parent.right
            spacing: 8
            Button {
                label: window.done || !backend.any ? "Close" : "Cancel"
                enabled: backend.state !== "working"
                onPressed: Qt.quit()
            }
            Button {
                visible: !window.done && (backend.any || window.busy)
                enabled: !window.busy
                main: true
                label: window.replace ? "Remove and replace" : "Remove metadata"
                onPressed: backend.remove(window.replace)
            }
        }
    }

    // Pictures the window for checking: --shot=<file>
    Timer {
        readonly property string shot: {
            const found = Qt.application.arguments.find(a => String(a).startsWith("--shot="))
            return found ? String(found).slice(7) : ""
        }
        interval: 800
        running: shot !== ""
        onTriggered: window.contentItem.grabToImage(result => { result.saveToFile(shot); Qt.quit() })
    }
    Rectangle { anchors.fill: parent; color: window.paper; z: -1 }
}
