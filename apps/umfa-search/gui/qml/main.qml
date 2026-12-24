import QtQuick
import QtQuick.Controls.impl
import QtQuick.Window
import org.umfa.search

// The search box: apps, settings, files and the web. Opened with Alt+Space.
Window {
    id: window
    width: 672
    height: card.height + 32
    visible: true
    color: "transparent"
    flags: Qt.Dialog | Qt.FramelessWindowHint
    title: "Search"

    Backend { id: backend; Component.onCompleted: start() }

    readonly property bool night: backend.dark
    readonly property color paper: night ? "#0E1014" : "#FFFFFF"
    readonly property color ink: night ? "#F1F3F6" : "#14151A"
    readonly property color muted: night ? "#9BA3AF" : "#5F6673"
    readonly property color edge: night ? "#2A2F3A" : "#D8DBE1"
    readonly property color picked: night ? "#26FFCC00" : "#FFF3C4"
    readonly property color accentText: night ? "#FFCC00" : "#7A5600"
    readonly property bool motion: backend.level !== "Lite"

    // Close when the user clicks somewhere else
    property bool wasActive: false
    onActiveChanged: {
        if (active) wasActive = true
        else if (wasActive && !backend.keepOpen) Qt.quit()
    }

    Timer { interval: 100; repeat: true; running: backend.indexing; onTriggered: backend.poll() }

    ListModel { id: rows }
    Connections {
        target: backend
        function onResultsChanged() {
            rows.clear()
            const found = JSON.parse(backend.results || "[]")
            for (let i = 0; i < found.length; i++) rows.append(found[i])
            list.currentIndex = rows.count ? 0 : -1
            list.positionViewAtBeginning()
        }
    }

    function open(index) {
        if (backend.activate(index)) Qt.quit()
    }

    Rectangle {
        id: card
        x: 16
        y: 16
        width: parent.width - 32
        height: field.height + (rows.count ? list.height + 16 : 0) + (note.visible ? note.height + 8 : 0)
        radius: 16
        color: window.paper
        border.color: window.edge

        opacity: 0
        scale: window.motion ? 0.96 : 1
        Component.onCompleted: { opacity = 1; scale = 1 }
        Behavior on opacity { NumberAnimation { duration: window.motion ? 180 : 80 } }
        Behavior on scale { NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }

        Item {
            id: field
            width: parent.width
            height: 64

            // Magnifying glass, drawn so it does not depend on an icon theme
            Item {
                x: 24
                anchors.verticalCenter: parent.verticalCenter
                width: 20
                height: 20
                Rectangle { width: 14; height: 14; radius: 7; color: "transparent"; border.width: 2; border.color: window.accentText }
                Rectangle { x: 11; y: 13; width: 8; height: 2; radius: 1; rotation: 45; color: window.accentText }
            }
            Text {
                x: 60
                anchors.verticalCenter: parent.verticalCenter
                visible: input.text === ""
                text: "Search apps, settings and files"
                color: window.muted
                font.family: "Inter"
                font.pixelSize: 20
            }
            TextInput {
                id: input
                anchors { left: parent.left; leftMargin: 60; right: parent.right; rightMargin: 24; verticalCenter: parent.verticalCenter }
                color: window.ink
                selectionColor: "#FFCC00"
                selectedTextColor: "#14151A"
                font.family: "Inter"
                font.pixelSize: 20
                clip: true
                focus: true
                Accessible.role: Accessible.EditableText
                Accessible.name: "Search"
                onTextChanged: backend.search(text)
                Keys.onDownPressed: list.incrementCurrentIndex()
                Keys.onUpPressed: list.decrementCurrentIndex()
                Keys.onReturnPressed: window.open(list.currentIndex)
                Keys.onEnterPressed: window.open(list.currentIndex)
                Keys.onEscapePressed: Qt.quit()
            }
        }

        Rectangle { y: field.height; width: parent.width; height: 1; color: window.edge; visible: rows.count > 0 }

        ListView {
            id: list
            x: 8
            y: field.height + 8
            width: parent.width - 16
            height: Math.min(contentHeight, 432)
            clip: true
            model: rows
            boundsBehavior: Flickable.StopAtBounds
            highlightMoveDuration: window.motion ? 120 : 0
            highlightResizeDuration: 0
            highlight: Rectangle { radius: 8; color: window.picked }

            section.property: "group"
            section.delegate: Item {
                required property string section
                width: list.width
                height: 28
                Text {
                    x: 12
                    anchors.verticalCenter: parent.verticalCenter
                    text: parent.section
                    color: window.muted
                    font.family: "Inter"
                    font.pixelSize: 12
                    font.weight: Font.DemiBold
                }
            }

            delegate: Item {
                id: row
                required property int index
                required property string name
                required property string detail
                required property string icon
                width: list.width
                height: 48
                Accessible.role: Accessible.ListItem
                Accessible.name: name + ", " + detail

                Item {
                    x: 12
                    anchors.verticalCenter: parent.verticalCenter
                    width: 32
                    height: 32
                    // Shown when the icon theme has no picture for it
                    Rectangle {
                        anchors.fill: parent
                        radius: 8
                        visible: picture.status !== Image.Ready
                        color: window.edge
                        Text { anchors.centerIn: parent; text: row.name.charAt(0).toUpperCase(); color: window.ink; font.pixelSize: 14; font.weight: Font.DemiBold }
                    }
                    IconImage {
                        id: picture
                        anchors.fill: parent
                        sourceSize: Qt.size(32, 32)
                        name: row.icon.startsWith("/") ? "" : row.icon
                        source: row.icon.startsWith("/") ? "file://" + row.icon : ""
                    }
                }
                Column {
                    x: 56
                    width: parent.width - 68
                    anchors.verticalCenter: parent.verticalCenter
                    Text { width: parent.width; elide: Text.ElideRight; text: row.name; textFormat: Text.PlainText; color: window.ink; font.family: "Inter"; font.pixelSize: 14; font.weight: Font.Medium }
                    Text { width: parent.width; elide: Text.ElideMiddle; text: row.detail; textFormat: Text.PlainText; visible: text !== ""; color: window.muted; font.family: "Inter"; font.pixelSize: 12 }
                }
                MouseArea {
                    anchors.fill: parent
                    hoverEnabled: true
                    onPositionChanged: list.currentIndex = row.index
                    onClicked: window.open(row.index)
                }
            }
        }

        Text {
            id: note
            x: 20
            y: card.height - height - 8
            width: parent.width - 40
            visible: text !== ""
            text: backend.message || (backend.indexing && input.text !== "" ? "Still looking through your files…" : "")
            wrapMode: Text.WordWrap
            color: window.muted
            font.family: "Inter"
            font.pixelSize: 12
        }
    }
}
