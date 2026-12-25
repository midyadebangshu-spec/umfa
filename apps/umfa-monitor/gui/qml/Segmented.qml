import QtQuick

// One switch with several places: the raised part slides to the one chosen
Rectangle {
    id: control
    property var options: []      // [value, words]
    property var current
    signal chosen(var value)
    readonly property int at: Math.max(0, options.findIndex(o => o[0] === current))
    readonly property real cell: (width - 8) / Math.max(1, options.length)
    implicitHeight: 32
    radius: height / 2
    color: window.tonal

    Rectangle {
        x: 4 + control.at * control.cell
        y: 4
        width: control.cell
        height: control.height - 8
        radius: height / 2
        color: window.night ? "#3A4150" : "#FFFFFF"
        border.width: 1
        border.color: window.night ? "#24FFFFFF" : "#1214151A"
        Behavior on x { NumberAnimation { duration: 320 * window.motion; easing.type: Easing.OutBack; easing.overshoot: 1.3 } }
    }
    Row {
        x: 4
        y: 4
        Repeater {
            model: control.options
            Item {
                id: place
                required property var modelData
                required property int index
                width: control.cell
                height: control.height - 8
                activeFocusOnTab: true
                Accessible.role: Accessible.RadioButton
                Accessible.name: modelData[1]
                Accessible.checked: control.at === index
                Keys.onReturnPressed: control.chosen(modelData[0])
                Keys.onSpacePressed: control.chosen(modelData[0])
                Txt {
                    anchors.centerIn: parent
                    text: place.modelData[1]
                    font.pixelSize: 12
                    font.weight: control.at === place.index || place.activeFocus ? Font.DemiBold : Font.Normal
                    color: control.at === place.index ? window.ink : window.muted
                }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: control.chosen(place.modelData[0]) }
            }
        }
    }
}
