import QtQuick

Page {
    id: page
    name: "sound"
    readonly property var volume: window.system.volume || null
    readonly property int heard: volume && !volume.muted ? volume.percent : 0

    Surface {
        width: parent.width
        height: 224
        visible: !!page.volume
        Tube {
            x: 32
            anchors.verticalCenter: parent.verticalCenter
            height: 180
            name: "Volume"
            icon: page.volume && page.volume.muted ? "mute" : "sound"
            dimmed: !!page.volume && page.volume.muted
            amount: page.volume ? page.volume.percent : 0
            onMoved: amount => window.change("volume", amount)
        }
        Column {
            x: 112
            anchors.verticalCenter: parent.verticalCenter
            spacing: 4
            Txt { text: (page.volume ? page.volume.percent : 0) + "%"; font.pixelSize: 44; font.weight: Font.DemiBold }
            Txt { text: page.volume && page.volume.muted ? "Muted" : "Output volume"; color: window.muted }
        }
        // The sound leaving the speaker: further rings the louder it is
        Item {
            anchors { right: parent.right; rightMargin: 64; verticalCenter: parent.verticalCenter }
            width: 150
            height: 150
            Repeater {
                model: 3
                Rectangle {
                    required property int index
                    readonly property bool reached: page.heard > index * 33
                    anchors.centerIn: parent
                    width: 84 + index * 33
                    height: width
                    radius: width / 2
                    color: "transparent"
                    border.width: 2
                    border.color: window.ink
                    opacity: reached ? 0.34 - index * 0.09 : 0.05
                    scale: reached ? 1 : 0.9
                    Behavior on opacity { NumberAnimation { duration: 220 * window.motion } }
                    Behavior on scale { NumberAnimation { duration: 320 * window.motion; easing.type: Easing.OutBack } }
                }
            }
            Tile { anchors.centerIn: parent; size: 56; radius: 28; icon: page.heard ? "sound" : "mute" }
        }
    }
    Card {
        Setting {
            icon: "mute"
            title: "Mute"
            detail: "Silence everything"
            visible: !!page.volume
            Toggle { Accessible.name: "Mute"; on: !!page.volume && page.volume.muted; onFlipped: on => window.flip("mute", on) }
        }
        Setting {
            icon: "headphones"
            title: "Devices"
            detail: "Speakers, headphones, microphone and each app's volume"
            Pill { text: "Open"; onClicked: window.openPage("sound") }
        }
    }
}
