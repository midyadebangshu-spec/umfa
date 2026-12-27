import QtQuick
import QtQuick.Controls.impl

// The way something travels, and where it stops
Item {
    id: way
    property var stops: []          // [picture, name, how it is, "ok", "bad" or "off"]
    height: 108
    function middle(i) { return 70 + i * (width - 140) / Math.max(1, stops.length - 1) }

    Repeater {
        model: Math.max(0, way.stops.length - 1)
        delegate: Item {
            id: link
            required property int index
            readonly property string kind: way.stops[index + 1] ? way.stops[index + 1][3] : "off"
            x: way.middle(index) + 32
            y: 24
            width: way.middle(index + 1) - way.middle(index) - 64
            height: 2
            Rectangle { visible: link.kind === "ok"; width: parent.width; height: 2; radius: 1; color: window.muted }
            // Cut in the middle
            Rectangle { visible: link.kind === "bad"; width: parent.width / 2 - 12; height: 2; radius: 1; color: window.muted }
            Rectangle { visible: link.kind === "bad"; x: parent.width / 2 + 12; width: parent.width / 2 - 12; height: 2; radius: 1; color: window.line }
            IconImage { visible: link.kind === "bad"; x: parent.width / 2 - 7; y: -6; width: 14; height: 14; sourceSize: Qt.size(14, 14); source: "icons/cross.svg"; color: window.broken }
            Row {
                visible: link.kind === "off"
                spacing: 6
                Repeater { model: Math.floor(link.width / 12); Rectangle { width: 6; height: 2; radius: 1; color: window.line } }
            }
        }
    }
    Repeater {
        model: way.stops
        delegate: Item {
            id: stop
            required property var modelData
            required property int index
            readonly property string kind: modelData[3]
            x: way.middle(index) - 70
            width: 140
            Rectangle {
                x: 45; width: 50; height: 50; radius: 25
                color: stop.kind === "ok" ? window.tonal : "transparent"
                border.width: stop.kind === "ok" ? 0 : 2
                border.color: stop.kind === "bad" ? window.broken : window.line
                IconImage {
                    anchors.centerIn: parent; width: 22; height: 22; sourceSize: Qt.size(22, 22)
                    source: "icons/" + stop.modelData[0] + ".svg"
                    color: stop.kind === "bad" ? window.broken : stop.kind === "off" ? window.muted : window.ink
                }
            }
            Txt { y: 62; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: stop.modelData[1]; font.weight: Font.DemiBold
                  color: stop.kind === "off" ? window.muted : window.ink; wrapMode: Text.NoWrap; elide: Text.ElideRight }
            Txt { y: 82; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: stop.modelData[2]; font.pixelSize: 12
                  color: stop.kind === "bad" ? window.broken : window.muted; wrapMode: Text.NoWrap; elide: Text.ElideRight }
        }
    }
}
