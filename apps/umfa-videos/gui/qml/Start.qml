import QtQuick

// Shown before anything is open: open a file, or go on with one left part-way
Item {
    id: start
    property var recent: []     // [{ name, path, at, of }]

    Column {
        anchors.centerIn: parent
        width: Math.min(420, parent.width - 48)
        spacing: 10

        Rectangle {
            anchors.horizontalCenter: parent.horizontalCenter
            width: 64
            height: 64
            radius: 32
            color: window.tonal
            Image {
                anchors.centerIn: parent
                width: 28
                height: 28
                sourceSize: Qt.size(56, 56)
                source: "data:image/svg+xml;utf8," + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="#F1F3F6"><path d="M8 5l12 7-12 7z"/></svg>')
            }
        }
        Txt {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: "Videos"
            font.pixelSize: 22
            font.weight: Font.DemiBold
        }
        Txt {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: "Drop a video on this window, or open one."
            color: window.muted
        }
        Rectangle {
            anchors.horizontalCenter: parent.horizontalCenter
            width: label.implicitWidth + 40
            height: 36
            radius: 18
            color: window.accent
            border.width: activeFocus ? 2 : 0
            border.color: window.ink
            activeFocusOnTab: true
            Accessible.role: Accessible.Button
            Accessible.name: label.text
            Keys.onReturnPressed: window.choose(false)
            Txt {
                id: label
                anchors.centerIn: parent
                text: "Open a video"
                color: "#14151A"
                font.weight: Font.DemiBold
            }
            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: window.choose(false) }
        }

        Item { width: 1; height: 14; visible: start.recent.length > 0 }
        Item {
            width: parent.width
            height: 20
            visible: start.recent.length > 0
            Txt { anchors.verticalCenter: parent.verticalCenter; text: "Continue watching"; color: window.muted; font.pixelSize: 12 }
            Txt {
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                text: "Clear"
                color: window.muted
                font.pixelSize: 12
                font.underline: forget.containsMouse
                MouseArea { id: forget; anchors.fill: parent; anchors.margins: -8; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: window.forget() }
            }
        }
        Repeater {
            model: start.recent
            Rectangle {
                id: row
                required property var modelData
                width: parent.width
                height: 48
                radius: 12
                color: over.containsMouse ? window.tonal : "#14FFFFFF"
                Txt {
                    anchors { left: parent.left; right: left.left; leftMargin: 14; rightMargin: 12; verticalCenter: parent.verticalCenter }
                    text: row.modelData.name
                }
                Txt {
                    id: left
                    anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
                    text: Math.max(1, Math.round((row.modelData.of - row.modelData.at) / 60)) + " min left"
                    color: window.muted
                    font.pixelSize: 12
                }
                Rectangle {
                    anchors { left: parent.left; bottom: parent.bottom; leftMargin: 14; bottomMargin: 6 }
                    width: (parent.width - 28) * Math.min(1, row.modelData.at / row.modelData.of)
                    height: 2
                    radius: 1
                    color: window.accent
                }
                MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: window.load(row.modelData.path) }
            }
        }
    }
}
