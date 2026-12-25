import QtQuick

// One joined switch: a single track, and a knob that slides to the chosen mode
Rectangle {
    id: control
    // [name, words]
    property var options: []
    property string current: ""
    signal chosen(string name)
    readonly property int at: Math.max(0, options.findIndex(o => o[0] === current))
    // Each part is as wide as its word, with the room left over shared out
    readonly property real spare: {
        let words = 0
        for (let i = 0; i < parts.count; i++) words += parts.itemAt(i) ? parts.itemAt(i).wanted : 0
        return (width - 6 - words) / Math.max(1, options.length)
    }
    readonly property Item part: parts.count > at ? parts.itemAt(at) : null

    implicitHeight: 34
    radius: height / 2
    color: window.night ? "#1B1F28" : "#E4E7EC"
    border.width: activeFocus ? 2 : 0
    border.color: window.ink
    activeFocusOnTab: true
    Accessible.role: Accessible.PageTabList
    Accessible.name: "Mode: " + (options[at] ? options[at][1] : "")
    Keys.onLeftPressed: if (at > 0) chosen(options[at - 1][0])
    Keys.onRightPressed: if (at < options.length - 1) chosen(options[at + 1][0])

    Rectangle {
        x: control.part ? row.x + control.part.x : 3
        y: 3
        width: control.part ? control.part.width : 0
        height: control.height - 6
        radius: height / 2
        color: window.night ? "#3D4556" : "#FFFFFF"
        border.width: 1
        border.color: window.night ? "#1FFFFFFF" : "#1414151A"
        Behavior on x { NumberAnimation { duration: 220 * window.motion; easing.type: Easing.OutCubic } }
        Behavior on width { NumberAnimation { duration: 220 * window.motion; easing.type: Easing.OutCubic } }
    }
    Row {
        id: row
        x: 3
        Repeater {
            id: parts
            model: control.options
            Item {
                id: part
                required property var modelData
                required property int index
                readonly property real wanted: word.implicitWidth
                width: wanted + control.spare
                height: control.height
                Txt { id: word; anchors.centerIn: parent; text: part.modelData[1]; font.pixelSize: 12; font.weight: Font.DemiBold; color: part.index === control.at ? window.ink : window.muted }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: control.chosen(part.modelData[0]) }
            }
        }
    }
}
