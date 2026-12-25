import QtQuick

Page {
    id: page
    name: "power"
    readonly property var battery: window.system.battery || null
    readonly property var power: window.system.power || null
    readonly property bool choosable: !!power && power.modes.length > 1
    function lasting(b) {
        if (!b.minutes) return b.charging ? "Charging" : "On battery or full"
        const time = Math.floor(b.minutes / 60) + " h " + (b.minutes % 60) + " min"
        return b.charging ? time + " until full" : time + " left"
    }

    Surface {
        width: parent.width
        height: 180
        // How full the battery is, as a ring
        Item {
            id: ring
            x: 30
            anchors.verticalCenter: parent.verticalCenter
            width: 126
            height: 126
            readonly property real full: page.battery ? page.battery.percent / 100 : 1
            readonly property color ink: !page.battery ? window.tonal : page.battery.charging ? "#37B45A" : page.battery.percent <= 15 ? "#E5484D" : window.ink
            readonly property color track: window.tonal
            property real shown: full
            Behavior on shown { NumberAnimation { duration: 500 * window.motion; easing.type: Easing.OutCubic } }
            onShownChanged: arc.requestPaint()
            onInkChanged: arc.requestPaint()
            onTrackChanged: arc.requestPaint()
            Canvas {
                id: arc
                anchors.fill: parent
                onPaint: {
                    const c = getContext("2d"), mid = width / 2, r = mid - 7
                    c.reset()
                    c.lineWidth = 11
                    c.lineCap = "round"
                    c.strokeStyle = ring.track
                    c.beginPath(); c.arc(mid, mid, r, 0, 2 * Math.PI); c.stroke()
                    c.strokeStyle = ring.ink
                    c.beginPath(); c.arc(mid, mid, r, -Math.PI / 2, -Math.PI / 2 + 2 * Math.PI * Math.max(0.001, ring.shown)); c.stroke()
                }
            }
            Txt { anchors.centerIn: parent; visible: !!page.battery; text: page.battery ? page.battery.percent + "%" : ""; font.pixelSize: 27; font.weight: Font.DemiBold }
            Tile { anchors.centerIn: parent; visible: !page.battery; size: 48; icon: "plug" }
        }
        Column {
            anchors { left: ring.right; leftMargin: 32; right: parent.right; rightMargin: 30; verticalCenter: parent.verticalCenter }
            spacing: 4
            Txt { width: parent.width; text: page.battery ? page.lasting(page.battery) : "Plugged in"; font.pixelSize: 17; font.weight: Font.DemiBold }
            Txt { width: parent.width; text: page.battery ? "Battery" : "This computer has no battery"; color: window.muted }
            Item { width: 1; height: 10; visible: page.choosable }
            Segmented {
                visible: page.choosable
                width: Math.min(parent.width, 340)
                options: (page.power ? page.power.modes : []).map(m => [m, { "power-saver": "Battery saver", "balanced": "Balanced", "performance": "Performance" }[m]])
                current: page.power ? page.power.now : ""
                onChosen: value => window.change("power", value)
            }
        }
    }
    Card {
        Setting {
            icon: "power"
            title: "Sleep and lid"
            detail: "When to sleep, dim the screen or shut down"
            Pill { text: "Open"; onClicked: window.openPage("power") }
        }
    }
}
