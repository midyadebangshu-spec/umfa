import QtQuick

// What was looked at, a line each, in the order it travels: the reading and its state
Panel {
    id: way
    property var stops: []          // [picture, name, how it is, "ok", "bad", "off" or "no"]
    height: stops.length * 36 + 2

    Column {
        y: 1; width: parent.width
        Repeater {
            model: way.stops
            delegate: Item {
                id: stop
                required property var modelData
                required property int index
                readonly property string kind: modelData[3]
                width: way.width; height: 36
                Rectangle { visible: stop.index > 0; x: 1; width: parent.width - 2; height: 1; color: window.line }
                Glyph { x: 14; anchors.verticalCenter: parent.verticalCenter; pic: stop.modelData[0]; color: stop.kind === "bad" ? window.broken : window.muted }
                Txt { x: 40; width: 148; anchors.verticalCenter: parent.verticalCenter; text: stop.modelData[1]; font.weight: Font.DemiBold
                      color: stop.kind === "off" ? window.muted : window.ink; wrapMode: Text.NoWrap; elide: Text.ElideRight }
                Txt { x: 196; width: parent.width - 196 - 112; anchors.verticalCenter: parent.verticalCenter; text: stop.modelData[2]
                      color: stop.kind === "bad" ? window.broken : window.muted; wrapMode: Text.NoWrap; elide: Text.ElideRight }
                Tag { anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
                      label: stop.kind === "ok" ? "OK" : stop.kind === "bad" ? "Problem" : stop.kind === "no" ? "Not available" : "Not checked"; bad: stop.kind === "bad" }
            }
        }
    }
}
