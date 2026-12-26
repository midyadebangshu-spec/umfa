import QtQuick

// With nothing open: a way to open a file, and those read lately. With a
// locked file: its password.
Item {
    id: start
    readonly property var recent: window.reading.recent || []
    readonly property bool locked: window.reading.locked === true
    function focusPassword() { password.forceActiveFocus() }
    onLockedChanged: { password.text = ""; if (locked) password.children[0].forceActiveFocus() }

    Column {
        anchors.centerIn: parent
        width: 440
        spacing: 16

        Column {
            visible: start.locked
            width: parent.width
            spacing: 12
            Txt { anchors.horizontalCenter: parent.horizontalCenter; width: Math.min(implicitWidth, parent.width); text: window.reading.name || ""; font.pixelSize: 22; font.weight: Font.DemiBold }
            Txt { anchors.horizontalCenter: parent.horizontalCenter; text: "This document is locked with a password."; color: window.muted }
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: 8
                Field { id: password; name: "Password"; onAccepted: window.unlock(text) }
                Button { text: "Unlock"; main: true; enabled: password.text !== ""; onClicked: window.unlock(password.text) }
            }
            Button { anchors.horizontalCenter: parent.horizontalCenter; text: "Open another"; onClicked: window.choose() }
        }

        Button { visible: !start.locked; anchors.horizontalCenter: parent.horizontalCenter; text: "Open a document"; main: true; onClicked: window.choose() }
        Txt { visible: !start.locked; anchors.horizontalCenter: parent.horizontalCenter; text: "Or drop a PDF file here."; color: window.muted }

        Rectangle {
            visible: !start.locked && start.recent.length > 0
            width: parent.width
            height: list.height + 12
            radius: 14
            color: window.card
            border.color: window.edge
            Column {
                id: list
                x: 6; y: 6
                width: parent.width - 12
                Repeater {
                    model: start.recent
                    Rectangle {
                        id: row
                        required property var modelData
                        width: list.width
                        height: 46
                        radius: 10
                        color: over.containsMouse ? window.tonal : "transparent"
                        border.width: activeFocus ? 2 : 0
                        border.color: window.ink
                        activeFocusOnTab: true
                        Accessible.role: Accessible.Button
                        Accessible.name: modelData.name
                        Keys.onReturnPressed: window.open(modelData.path)
                        Txt { x: 12; y: 6; width: parent.width - 24; text: row.modelData.name; font.weight: Font.DemiBold }
                        Txt { x: 12; y: 25; width: parent.width - 24; text: row.modelData.folder; color: window.muted; font.pixelSize: 12; elide: Text.ElideMiddle }
                        MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: window.open(row.modelData.path) }
                    }
                }
            }
        }
    }
}
