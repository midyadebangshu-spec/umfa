import QtQuick

Page {
    id: page
    name: "network"
    readonly property var wifi: window.system.wifi || null
    readonly property var bluetooth: window.system.bluetooth || null

    Row {
        width: parent.width
        spacing: 12
        Link {
            visible: !!page.wifi
            icon: "network"
            title: "Wi-Fi"
            on: !!page.wifi && page.wifi.on
            joined: on && !!page.wifi.name
            says: !page.wifi ? "" : !page.wifi.on ? "Off" : page.wifi.name || "Not connected"
            detail: joined ? "Connected" : on ? "Choose a network below" : "Turn on to see networks"
            onFlipped: on => window.flip("wifi", on)
        }
        Link {
            visible: !!page.bluetooth
            icon: "bluetooth"
            title: "Bluetooth"
            on: !!page.bluetooth && page.bluetooth.on
            joined: on && page.bluetooth.connected > 0
            says: !on ? "Off" : page.bluetooth.connected === 1 ? "1 device" : page.bluetooth.connected ? page.bluetooth.connected + " devices" : "On"
            detail: joined ? "Connected" : on ? "Nothing connected" : "Turn on to pair a device"
            onFlipped: on => window.flip("bluetooth", on)
        }
    }
    Card {
        Setting {
            icon: "globe"
            title: "Networks"
            detail: "Choose a network, or set up a cable or VPN"
            Pill { text: "Open"; onClicked: window.openPage("network") }
        }
        Setting {
            icon: "link"
            title: "Devices"
            detail: "Pair headphones, a mouse or a phone"
            Pill { text: "Open"; onClicked: window.openPage("bluetooth") }
        }
    }

    // One of the two radios, large: lit while something is connected to it
    component Link: Surface {
        id: link
        property string icon: ""
        property string title: ""
        property string says: ""
        property string detail: ""
        property bool on: false
        property bool joined: false
        signal flipped(bool on)
        width: (parent.width - 12) / 2
        height: 138
        Tile {
            x: 16
            y: 16
            size: 42
            radius: 21
            icon: link.icon
            color: link.joined ? window.accent : window.tonal
            ink: link.joined ? "#14151A" : window.ink
            Behavior on color { ColorAnimation { duration: 220 * window.motion } }
        }
        Toggle { anchors { right: parent.right; rightMargin: 16 } y: 26; Accessible.name: link.title; on: link.on; onFlipped: on => link.flipped(on) }
        Column {
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 16 }
            spacing: 2
            Txt { text: link.title; color: window.muted; font.pixelSize: 12 }
            Txt { width: parent.width; text: link.says; font.pixelSize: 17; font.weight: Font.DemiBold }
            Txt { width: parent.width; text: link.detail; color: window.muted; font.pixelSize: 12 }
        }
    }
}
