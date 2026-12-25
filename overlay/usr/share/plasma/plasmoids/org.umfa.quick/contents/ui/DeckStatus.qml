// What the deck shows: Wi-Fi and Bluetooth while something is connected, the battery
// where there is one, and the sliders that lead into Quick Settings.
// Plain QtQuick, so that the previews run the same code as Plasma.
import QtQuick

Row {
    id: marks
    property var glance: ({})   // what `umfa-quick glance` says
    property color ink: "white"
    readonly property var wifi: glance.wifi && glance.wifi.on && glance.wifi.name ? glance.wifi : null
    readonly property bool bluetooth: !!(glance.bluetooth && glance.bluetooth.on && glance.bluetooth.connected > 0)
    readonly property var battery: glance.battery || null
    height: 22
    spacing: 10

    Glyph {
        anchors.verticalCenter: parent.verticalCenter
        visible: marks.wifi !== null
        mark: "wifi"
        size: 18
        color: marks.ink
    }
    Glyph {
        anchors.verticalCenter: parent.verticalCenter
        visible: marks.bluetooth
        mark: "bluetooth"
        size: 18
        color: marks.ink
    }
    // The battery, filled as far as it is charged: green while charging, red when low
    Item {
        anchors.verticalCenter: parent.verticalCenter
        visible: marks.battery !== null
        width: 24
        height: 12
        readonly property real percent: marks.battery ? marks.battery.percent : 0
        Rectangle { width: 21; height: 12; radius: 3.5; color: "transparent"; border.width: 1.5; border.color: marks.ink; antialiasing: true }
        Rectangle { x: 22; y: 3.5; width: 2; height: 5; radius: 1; color: marks.ink }
        Rectangle {
            x: 3; y: 3
            width: Math.max(1, 15 * parent.percent / 100)
            height: 6
            radius: 1.5
            color: marks.battery && marks.battery.charging ? "#37B45A" : parent.percent <= 15 ? "#E5484D" : marks.ink
        }
    }
    // Two sliders, drawn here: as a picture it came out garbled on the panel
    Item {
        id: sliders
        width: 22
        height: 22
        readonly property real unit: width / 24
        Repeater {
            // Each stroke: where it starts, its height and its length, on a 24 by 24 grid
            model: [[3, 7, 11], [18, 7, 3], [3, 17, 5], [12, 17, 9]]
            Rectangle {
                required property var modelData
                x: modelData[0] * sliders.unit
                y: (modelData[1] - 1) * sliders.unit
                width: modelData[2] * sliders.unit
                height: 2 * sliders.unit
                radius: height / 2
                color: marks.ink
                antialiasing: true
            }
        }
        Repeater {
            model: [[16, 7], [10, 17]]     // the two knobs
            Rectangle {
                required property var modelData
                x: (modelData[0] - 3.6) * sliders.unit
                y: (modelData[1] - 3.6) * sliders.unit
                width: 7.2 * sliders.unit
                height: width
                radius: width / 2
                color: "transparent"
                border.width: 2 * sliders.unit
                border.color: marks.ink
                antialiasing: true
            }
        }
    }
}
