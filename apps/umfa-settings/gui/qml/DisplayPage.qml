import QtQuick

Page {
    name: "display"
    readonly property bool lit: typeof window.system.brightness === "number"
    readonly property int brightness: lit ? window.system.brightness : 100

    // This screen, as bright and as warm as it is set
    Surface {
        width: parent.width
        height: 262
        Row {
            anchors.centerIn: parent
            spacing: 40
            Column {
                Rectangle {
                    width: 368
                    height: 212
                    radius: 14
                    color: "#05070A"
                    border.width: 1
                    border.color: "#3A404C"
                    Desk {
                        anchors { fill: parent; margins: 6 }
                        radius: 9
                        around: "#05070A"
                        picture: window.wallpaperPicture
                        dark: (100 - brightness) / 100
                        warm: window.system.night === true
                    }
                }
                Rectangle { anchors.horizontalCenter: parent.horizontalCenter; width: 40; height: 12; color: window.tonal }
                Rectangle { anchors.horizontalCenter: parent.horizontalCenter; width: 104; height: 5; radius: 2.5; color: window.tonal }
            }
            Column {
                visible: lit
                spacing: 8
                Tube { height: 204; name: "Brightness"; icon: "sun"; lowest: 5; amount: brightness; onMoved: amount => window.change("brightness", amount) }
                Txt { anchors.horizontalCenter: parent.horizontalCenter; text: brightness + "%"; font.weight: Font.DemiBold }
            }
        }
    }
    Card {
        Setting {
            icon: "moon"
            title: "Night light"
            detail: "Warmer colours, easier on the eyes after dark"
            visible: typeof window.system.night === "boolean"
            Toggle { Accessible.name: "Night light"; on: window.system.night === true; onFlipped: on => window.flip("night", on) }
        }
        Setting {
            icon: "display"
            title: "Screens"
            detail: "Resolution, scaling and where each screen sits"
            Pill { text: "Open"; onClicked: window.openPage("display") }
        }
    }
}
