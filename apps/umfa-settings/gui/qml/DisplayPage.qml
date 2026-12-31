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

    Label { text: "Easier to see"; topPadding: 4 }
    Card {
        Setting {
            icon: "appearance"
            title: "Size of everything"
            detail: "Text, icons and buttons"
            visible: typeof window.system.scale === "number"
            Segmented {
                width: 210
                options: [[100, "100%"], [125, "125%"], [150, "150%"]]
                current: window.system.scale
                onChosen: value => window.change("scale", value)
            }
        }
        Setting {
            icon: "tune"
            title: "Pointer size"
            detail: "The arrow you move"
            visible: typeof window.system.pointer === "number"
            Segmented {
                width: 240
                options: [[24, "Normal"], [32, "Large"], [48, "Largest"]]
                current: window.system.pointer
                onChosen: value => window.change("pointer", value)
            }
        }
        Setting {
            icon: "search"
            title: "Magnifier"
            detail: "Or hold Win and press + or −"
            visible: typeof window.system.pointer === "number"
            Pill { text: "Zoom in"; onClicked: window.change("zoom", "in") }
            Pill { text: "Back to normal"; onClicked: window.change("zoom", "reset") }
        }
    }
}
