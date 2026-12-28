import QtQuick

// A switch with a name, as a glass capsule. Yellow only in the circle, and only while on
Item {
    id: tile
    property string icon: ""
    property string title: ""
    property string detail: ""
    property bool active: false
    // It has a settings page: an arrow on the right opens it
    property bool more: false
    property string moreName: title + " settings"
    signal clicked()
    signal openMore()
    // Offers help on a right click or the menu key, where this is something Help looks at
    property bool offers: false
    signal menu(var item, real x, real y)

    implicitHeight: 60
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: title + ", " + detail
    Keys.onMenuPressed: if (offers) menu(tile, width / 2, height / 2)
    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()
    HoverHandler { id: over }

    Glass {
        width: parent.width
        height: parent.height
        y: over.hovered ? -2 : 0
        color: tile.active ? view.lit : view.soft
        border.width: tile.activeFocus ? 2 : 1
        border.color: tile.activeFocus ? view.ink : view.rim
        scale: press.pressed ? 0.97 : 1
        Behavior on y { NumberAnimation { duration: 180 * view.motion; easing.type: Easing.OutBack } }
        Behavior on scale { NumberAnimation { duration: 90 * view.motion } }
        Behavior on color { ColorAnimation { duration: 160 * view.motion } }

        MouseArea {
            id: press
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            acceptedButtons: tile.offers ? Qt.LeftButton | Qt.RightButton : Qt.LeftButton
            onClicked: mouse => {
                if (mouse.button === Qt.RightButton) tile.menu(press, mouse.x, mouse.y)
                else tile.clicked()
            }
        }
        Rectangle {
            id: badge
            x: 10
            anchors.verticalCenter: parent.verticalCenter
            width: 34
            height: 34
            radius: 17
            color: tile.active ? "#FFCC00" : view.soft
            scale: over.hovered ? 1.1 : 1
            Behavior on scale { NumberAnimation { duration: 200 * view.motion; easing.type: Easing.OutBack } }
            Behavior on color { ColorAnimation { duration: 160 * view.motion } }
            Glyph { anchors.centerIn: parent; mark: tile.icon; color: tile.active ? "#14151A" : view.ink }
        }
        Column {
            anchors { left: badge.right; leftMargin: 9; right: arrow.visible ? arrow.left : parent.right; rightMargin: arrow.visible ? 2 : 8; verticalCenter: parent.verticalCenter }
            spacing: 1
            Text { width: parent.width; text: tile.title; textFormat: Text.PlainText; elide: Text.ElideRight; color: view.ink; font.family: "Inter"; font.pixelSize: 13; font.weight: Font.DemiBold }
            Text { width: parent.width; text: tile.detail; textFormat: Text.PlainText; elide: Text.ElideRight; color: view.muted; font.family: "Inter"; font.pixelSize: 12 }
        }
        Item {
            id: arrow
            visible: tile.more
            anchors { right: parent.right; rightMargin: 2; top: parent.top; bottom: parent.bottom }
            width: 28
            activeFocusOnTab: tile.more
            Accessible.role: Accessible.Button
            Accessible.name: tile.moreName
            Keys.onReturnPressed: tile.openMore()
            Rectangle { width: 1; height: 28; anchors.verticalCenter: parent.verticalCenter; color: view.rim }
            Glyph { anchors.centerIn: parent; mark: "next"; size: 14; color: hit.containsMouse || arrow.activeFocus ? view.ink : view.muted }
            MouseArea { id: hit; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: tile.openMore() }
        }
    }
}
