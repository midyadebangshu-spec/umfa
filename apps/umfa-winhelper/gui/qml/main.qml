import QtQuick
import QtQuick.Window
import org.umfa.winhelper

// Shown when a .exe or .msi is opened: what the file is, what to use instead,
// and a button to run it with Wine
Window {
    id: window
    width: 480
    height: page.implicitHeight + 48
    minimumWidth: width
    maximumWidth: width
    minimumHeight: height
    maximumHeight: height
    visible: true
    flags: Qt.Dialog
    title: "Windows program"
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

    readonly property bool ready: backend.state === "ready"
    readonly property bool choosing: ready || backend.state === "nowine"
    readonly property bool suggested: choosing && backend.suggestionTitle !== ""

    Timer { interval: 250; repeat: true; running: backend.state === "starting"; onTriggered: if (backend.poll()) Qt.quit() }

    Shortcut { sequences: [StandardKey.Cancel]; onActivated: Qt.quit() }

    component Words: Text {
        color: window.ink
        font.family: "Inter"
        font.pixelSize: 13
        lineHeight: 1.25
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
        spacing: 16

        Item {
            width: parent.width
            height: Math.max(48, names.implicitHeight)
            // A plain window, drawn so it does not depend on an icon theme
            Rectangle {
                width: 48
                height: 48
                radius: 8
                color: window.surface
                border.color: window.edge
                Rectangle { x: 10; y: 12; width: 28; height: 24; radius: 3; color: "transparent"; border.width: 2; border.color: window.muted }
                Rectangle { x: 10; y: 18; width: 28; height: 2; color: window.muted }
            }
            Column {
                id: names
                x: 64
                width: parent.width - 64
                anchors.verticalCenter: parent.verticalCenter
                spacing: 2
                Words {
                    width: parent.width
                    text: backend.fileName
                    font.pixelSize: 22
                    font.weight: Font.DemiBold
                    wrapMode: Text.WrapAnywhere
                    maximumLineCount: 2
                    elide: Text.ElideRight
                }
                Words { width: parent.width; visible: text !== ""; text: backend.detail; color: window.muted; font.pixelSize: 12; elide: Text.ElideRight; maximumLineCount: 1 }
            }
        }

        Words { width: parent.width; visible: text !== ""; text: backend.message }

        Rectangle {
            visible: window.suggested
            width: parent.width
            height: advice.implicitHeight + 32
            radius: 12
            color: window.surface
            border.color: window.edge
            Column {
                id: advice
                x: 16
                y: 16
                width: parent.width - 32
                spacing: 8
                Words { width: parent.width; text: backend.suggestionTitle; font.weight: Font.DemiBold }
                Words { width: parent.width; text: backend.suggestionText; color: window.muted }
                Button {
                    visible: backend.suggestionButton !== ""
                    label: backend.suggestionButton
                    main: true
                    onPressed: if (backend.takeSuggestion()) Qt.quit()
                }
            }
        }

        Item {
            visible: window.ready
            width: parent.width
            height: warning.implicitHeight
            Rectangle {
                y: 1
                width: 16
                height: 16
                radius: 8
                color: "transparent"
                border.width: 2
                border.color: window.caution
                Text { anchors.centerIn: parent; text: "!"; color: window.caution; font.pixelSize: 11; font.weight: Font.Bold }
            }
            Words { id: warning; x: 28; width: parent.width - 28; text: backend.warning; color: window.muted }
        }

        Row {
            anchors.right: parent.right
            spacing: 8
            topPadding: 4
            // Holds the focus at first, so a stray Enter can never run anything
            Button {
                label: window.choosing ? "Cancel" : "Close"
                focus: true
                onPressed: Qt.quit()
            }
            Button {
                visible: backend.state === "nowine"
                label: "Open Discover"
                main: backend.suggestionButton === ""
                onPressed: if (backend.openDiscover()) Qt.quit()
            }
            Button {
                visible: window.ready
                label: window.suggested ? "Run with Wine anyway" : "Run with Wine"
                // Not the yellow button when the advice is to do something else
                main: !window.suggested
                onPressed: backend.run()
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
