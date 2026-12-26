import QtQuick

// A card of choices over the controls: tracks, speeds or the files of the folder
Glass {
    id: menu
    property string heading
    property var rows: []       // [{ name, on }]
    property real most: 300     // the tallest it may be
    signal picked(int index)

    corner: 14
    thicken: 0.24
    height: Math.min(most, 40 + 36 * rows.length + 8)

    // Keeps a click between the rows from reaching the video
    MouseArea { anchors.fill: parent; onWheel: wheel => wheel.accepted = true }
    Txt {
        x: 16
        y: 14
        text: menu.heading
        font.pixelSize: 12
        color: window.muted
    }
    ListView {
        id: list
        anchors { fill: parent; topMargin: 40; bottomMargin: 8; leftMargin: 8; rightMargin: 8 }
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        model: menu.rows
        delegate: Rectangle {
            id: row
            required property var modelData
            required property int index
            width: list.width
            height: 36
            radius: 9
            color: over.containsMouse ? window.tonal : "transparent"
            Txt {
                anchors { left: parent.left; right: dot.left; leftMargin: 8; rightMargin: 8; verticalCenter: parent.verticalCenter }
                text: row.modelData.name
                font.weight: row.modelData.on ? Font.DemiBold : Font.Normal
            }
            Rectangle {
                id: dot
                anchors { right: parent.right; rightMargin: 10; verticalCenter: parent.verticalCenter }
                width: 7
                height: 7
                radius: 3.5
                color: window.accent
                visible: row.modelData.on === true
            }
            MouseArea {
                id: over
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: menu.picked(row.index)
            }
        }
    }
}
