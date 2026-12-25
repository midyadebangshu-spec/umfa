import QtQuick

// A line's colour, its name and what it reads
Row {
    id: key
    property color colour: "transparent"
    property string label: ""
    property string value: ""
    readonly property alias pointed: over.hovered
    spacing: 6
    Rectangle { visible: key.colour.a > 0; anchors.verticalCenter: parent.verticalCenter; width: 14; height: 10; radius: 3; color: key.colour }
    Txt { text: key.label; color: window.muted; font.pixelSize: 12 }
    Txt { text: key.value; font.pixelSize: 12; font.weight: Font.DemiBold }
    HoverHandler { id: over }
}
