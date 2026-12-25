import QtQuick

// One of a few, joined in one track, with a knob that slides to the chosen one
Rectangle {
    id: control
    property var options: []
    property string current: ""
    signal chosen(string name)
    readonly property int at: Math.max(0, options.indexOf(current))
    readonly property int cell: 104
    implicitWidth: cell * options.length + 6
    implicitHeight: 34
    radius: height / 2
    color: window.tonal
    border.width: activeFocus ? 2 : 0
    border.color: window.ink
    activeFocusOnTab: true
    Accessible.role: Accessible.PageTabList
    Accessible.name: "Install from"
    Keys.onLeftPressed: if (at > 0) chosen(options[at - 1])
    Keys.onRightPressed: if (at < options.length - 1) chosen(options[at + 1])
    Rectangle {
        x: 3 + control.at * control.cell
        y: 3
        width: control.cell
        height: control.height - 6
        radius: height / 2
        color: window.night ? "#3D4556" : "#FFFFFF"
        border.width: 1
        border.color: window.night ? "#1FFFFFFF" : "#1414151A"
        Behavior on x { NumberAnimation { duration: 220 * window.motion; easing.type: Easing.OutCubic } }
    }
    Row {
        x: 3
        Repeater {
            model: control.options
            Item {
                id: part
                required property string modelData
                width: control.cell
                height: control.height
                Txt { anchors.centerIn: parent; text: part.modelData; font.pixelSize: 13; font.weight: Font.DemiBold; color: part.modelData === control.current ? window.ink : window.muted }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: control.chosen(part.modelData) }
            }
        }
    }
}
