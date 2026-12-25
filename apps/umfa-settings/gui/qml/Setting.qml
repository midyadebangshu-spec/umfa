import QtQuick

// One row of a Card: its picture and what it is on the left, its control on the right
Item {
    id: row
    property string icon: ""
    property string title: ""
    property string detail: ""
    default property alias control: holder.data
    readonly property int inset: icon === "" ? 16 : 52
    width: parent ? parent.width : 0
    height: 52

    // A line above every row but the first one shown
    Rectangle { x: row.inset; width: parent.width - x; height: 1; color: window.line; visible: row.y > 0 }
    Tile { visible: row.icon !== ""; x: 12; anchors.verticalCenter: parent.verticalCenter; icon: row.icon }
    Column {
        anchors { left: parent.left; leftMargin: row.inset; right: holder.left; rightMargin: 12; verticalCenter: parent.verticalCenter }
        spacing: 1
        Txt { width: parent.width; text: row.title; font.weight: Font.DemiBold }
        Txt { width: parent.width; visible: row.detail !== ""; text: row.detail; color: window.muted; font.pixelSize: 12 }
    }
    Row {
        id: holder
        anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
        spacing: 10
    }
}
