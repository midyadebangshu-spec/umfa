import QtQuick

// More than one person has files: whose
Flickable {
    id: page
    contentHeight: column.height
    clip: true
    boundsBehavior: Flickable.StopAtBounds

    Column {
        id: column
        width: Math.min(page.width, 600)
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: 12

        Panel {
            width: parent.width
            Repeater {
                model: window.reading.people || []
                Item {
                    id: row
                    required property var modelData
                    required property int index
                    width: parent.width
                    height: 52
                    activeFocusOnTab: true
                    Accessible.role: Accessible.Button
                    Accessible.name: modelData.name
                    function pick() { if (window.working === "") window.choose(index) }
                    Keys.onSpacePressed: pick()
                    Keys.onReturnPressed: pick()
                    Rectangle { x: 14; width: parent.width - 28; height: 1; color: window.line; visible: row.index > 0 }
                    Rectangle { anchors { fill: parent; margins: 4 } radius: 10; color: press.containsMouse ? window.tonal : "transparent"; border.width: row.activeFocus ? 2 : 0; border.color: window.ink }
                    Txt { x: 18; y: 8; width: parent.width - 36; text: row.modelData.name; font.weight: Font.DemiBold }
                    Txt { x: 18; y: 28; text: "On " + row.modelData.drive; color: window.muted; font.pixelSize: 12 }
                    MouseArea { id: press; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: row.pick() }
                }
            }
        }
        Button { text: "Back"; onClicked: window.back() }
    }
}
