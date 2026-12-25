import QtQuick

// An app in a list: no box until the pointer is on it, then it lifts
Item {
    id: line
    property string appId
    property string name
    property string summary
    property url icon
    // Said where it matters: what an installed app takes up
    property string size: ""
    implicitHeight: 68
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: name
    Keys.onReturnPressed: window.open(appId, picture)
    Keys.onSpacePressed: window.open(appId, picture)
    HoverHandler { id: over }

    Item {
        width: parent.width
        height: parent.height
        y: over.hovered ? -3 : 0
        Behavior on y { NumberAnimation { duration: 200 * window.motion; easing.type: Easing.OutBack } }
        Rectangle {
            anchors.fill: parent
            radius: 14
            color: window.soft
            opacity: over.hovered || line.activeFocus ? 1 : 0
            border.width: line.activeFocus ? 2 : 0
            border.color: window.ink
            Behavior on opacity { NumberAnimation { duration: 160 * window.motion } }
        }
        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: window.open(line.appId, picture) }
        AppIcon {
            id: picture
            x: 10
            anchors.verticalCenter: parent.verticalCenter
            width: 48
            height: 48
            source: line.icon
            name: line.name
            scale: over.hovered ? 1.12 : 1
            Behavior on scale { NumberAnimation { duration: 200 * window.motion; easing.type: Easing.OutBack } }
        }
        Column {
            anchors { left: parent.left; leftMargin: 70; right: weight.left; rightMargin: 12; verticalCenter: parent.verticalCenter }
            spacing: 3
            Txt { width: parent.width; text: line.name; font.weight: Font.DemiBold }
            Txt { width: parent.width; text: line.summary; color: window.muted; font.pixelSize: 12 }
        }
        Txt {
            id: weight
            anchors { right: action.left; rightMargin: line.size ? 12 : 0; verticalCenter: parent.verticalCenter }
            width: line.size ? implicitWidth : 0
            text: line.size
            color: window.muted
            font.pixelSize: 12
        }
        Pill {
            id: action
            anchors { right: parent.right; rightMargin: 10; verticalCenter: parent.verticalCenter }
            implicitHeight: 30
            progress: window.percentOf(line.appId)
            text: window.pillText(line.appId)
            onClicked: window.act(line.appId, picture)
        }
    }
}
