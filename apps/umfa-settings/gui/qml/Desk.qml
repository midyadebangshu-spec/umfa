import QtQuick

// A small picture of this desktop: the wallpaper, a window and the deck
Item {
    id: desk
    property string picture: ""
    property bool dim: window.night
    property color around: window.card
    property int radius: 14
    property real dark: 0       // 0 to 1: how far the screen is turned down
    property bool warm: false

    Rectangle { anchors.fill: parent; color: window.tonal }
    Image {
        anchors.fill: parent
        source: desk.picture === "" ? "" : "file://" + desk.picture
        sourceSize.width: 900
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
        clip: true
    }
    // A window
    Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter
        y: parent.height * 0.14
        width: parent.width * 0.42
        height: parent.height * 0.54
        radius: 8
        color: desk.dim ? "#F214171E" : "#F4FFFFFF"
        border.width: 1
        border.color: desk.dim ? "#22FFFFFF" : "#1A14151A"
        Row {
            x: 8
            y: 7
            spacing: 4
            Repeater { model: 3; Rectangle { width: 5; height: 5; radius: 2.5; color: desk.dim ? "#3A404C" : "#C9CDD4" } }
        }
        Column {
            x: 12
            y: 22
            spacing: 6
            Repeater {
                model: [0.55, 0.78, 0.66]
                Rectangle { required property real modelData; width: (desk.width * 0.42 - 24) * modelData; height: 4; radius: 2; color: desk.dim ? "#333945" : "#D5D8DE" }
            }
        }
        Rectangle { anchors { right: parent.right; bottom: parent.bottom; margins: 9 } width: 34; height: 10; radius: 5; color: window.accent }
    }
    // The deck
    Rectangle {
        id: dock
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 8 }
        width: row.width + 16
        height: 20
        radius: 10
        color: desk.dim ? "#CC14171E" : "#D8FFFFFF"
        Row {
            id: row
            anchors.centerIn: parent
            spacing: 4
            Repeater { model: 5; Rectangle { width: 11; height: 11; radius: 3.5; color: desk.dim ? "#E6E9EF" : "#4A505C" } }
            Item { width: 10; height: 1 }
            Rectangle { anchors.verticalCenter: parent.verticalCenter; width: 20; height: 4; radius: 2; color: desk.dim ? "#9BA3AF" : "#8A909C" }
        }
    }
    Rectangle { anchors.fill: parent; color: "#FF8A1E"; opacity: desk.warm ? 0.18 : 0; Behavior on opacity { NumberAnimation { duration: 300 * window.motion } } }
    Rectangle { anchors.fill: parent; color: "#000000"; opacity: desk.dark * 0.72 }
    Corners { radius: desk.radius; colour: desk.around }
}
