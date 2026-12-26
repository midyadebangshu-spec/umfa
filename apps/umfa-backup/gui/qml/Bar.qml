import QtQuick

// How far a piece of work has come, what it is on, and a way to stop it
Item {
    id: bar
    property string title: ""
    height: 62
    Txt { id: words; text: bar.title + "  " + Math.round(window.fraction * 100) + "%"; font.weight: Font.DemiBold }
    Rectangle {
        y: 24
        width: parent.width - stop.width - 16
        height: 6
        radius: 3
        color: window.tonal
        Rectangle {
            width: parent.width * window.fraction
            height: 6
            radius: 3
            color: window.accent
            Behavior on width { NumberAnimation { duration: 250 * window.motion } }
        }
    }
    Txt { y: 40; width: parent.width - stop.width - 16; text: window.current; color: window.muted; font.pixelSize: 12; elide: Text.ElideMiddle }
    Button { id: stop; anchors.right: parent.right; y: 12; text: "Stop"; onClicked: window.stop() }
}
