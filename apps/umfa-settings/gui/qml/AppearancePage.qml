import QtQuick

Page {
    id: page
    name: "appearance"
    // How many pictures fit in a row, the last being "Add picture"
    readonly property var pictures: (window.system.wallpapers || []).slice(0, 7)

    Desk { width: parent.width; height: 184; radius: 14; around: window.paper; picture: window.wallpaperPicture }

    Label { text: "Theme"; visible: !!window.system.theme; topPadding: 4 }
    Row {
        id: themes
        width: parent.width
        spacing: 14
        visible: !!window.system.theme
        Repeater {
            model: [["light", "Light", "Bright, soft and calm"], ["dark", "Dark", "Deep and calm, easy on the eyes"], ["automatic", "Automatic", "Switches at sunset"]]
            ThemeCard {
                required property var modelData
                width: Math.floor((themes.width - 2 * themes.spacing) / 3)
                which: modelData[0]
                title: modelData[1]
                detail: modelData[2]
            }
        }
    }

    Label { text: "Wallpaper"; topPadding: 4 }
    Flow {
        id: walls
        width: parent.width
        spacing: 12
        readonly property real cell: Math.floor((width - 3 * spacing) / 4)
        Repeater {
            model: page.pictures
            Column {
                id: wall
                required property var modelData
                readonly property bool current: window.system.wallpaper === modelData.path
                width: walls.cell
                spacing: 5
                Item {
                    width: parent.width
                    height: 72
                    activeFocusOnTab: true
                    Accessible.role: Accessible.RadioButton
                    Accessible.name: wall.modelData.name
                    Accessible.checked: wall.current
                    Keys.onReturnPressed: window.change("wallpaper", wall.modelData.path)
                    Keys.onSpacePressed: window.change("wallpaper", wall.modelData.path)
                    Image {
                        anchors.fill: parent
                        source: "file://" + wall.modelData.picture
                        sourceSize.width: 400
                        fillMode: Image.PreserveAspectCrop
                        asynchronous: true
                        clip: true
                    }
                    Corners { radius: 12 }
                    Rectangle {
                        anchors.fill: parent
                        radius: 12
                        color: "transparent"
                        border.width: wall.current || parent.activeFocus ? 2 : 1
                        border.color: parent.activeFocus ? window.ink : wall.current ? window.accent : window.line
                    }
                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: window.change("wallpaper", wall.modelData.path) }
                }
                Txt { width: parent.width; text: wall.modelData.name; font.pixelSize: 12; font.weight: wall.current ? Font.DemiBold : Font.Normal; color: wall.current ? window.ink : window.muted }
            }
        }
        Column {
            width: walls.cell
            spacing: 5
            Rectangle {
                width: parent.width
                height: 72
                radius: 12
                color: window.card
                border.width: activeFocus ? 2 : 1
                border.color: activeFocus ? window.ink : window.line
                activeFocusOnTab: true
                Accessible.role: Accessible.Button
                Accessible.name: "Add picture"
                Keys.onReturnPressed: window.openPage("wallpaper")
                Keys.onSpacePressed: window.openPage("wallpaper")
                Txt { anchors.centerIn: parent; text: "+  Add picture"; color: window.muted; font.pixelSize: 12; font.weight: Font.DemiBold }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: window.openPage("wallpaper") }
            }
            Txt { text: "Your pictures"; font.pixelSize: 12; color: window.muted }
        }
    }

    Card {
        Setting {
            icon: "accent"
            title: "Accent colour"
            detail: "Used for buttons, switches and highlights"
            visible: !!window.system.accent
            Repeater {
                model: [["#ffcc00", "Yellow"], ["#7c4dd4", "Purple"], ["#2f6bd8", "Blue"], ["#13808a", "Teal"], ["#1f7a4d", "Green"], ["#b36f14", "Amber"]]
                Item {
                    id: dot
                    required property var modelData
                    readonly property bool current: window.system.accent === modelData[0]
                    width: 22
                    height: 22
                    activeFocusOnTab: true
                    Accessible.role: Accessible.RadioButton
                    Accessible.name: modelData[1]
                    Accessible.checked: current
                    Keys.onReturnPressed: window.change("accent", modelData[0])
                    Keys.onSpacePressed: window.change("accent", modelData[0])
                    Rectangle {
                        anchors.fill: parent
                        radius: 11
                        color: "transparent"
                        border.width: dot.current || dot.activeFocus ? 2 : 0
                        border.color: dot.activeFocus ? window.ink : dot.modelData[0]
                    }
                    Rectangle { anchors.centerIn: parent; width: 14; height: 14; radius: 7; color: dot.modelData[0] }
                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: window.change("accent", dot.modelData[0]) }
                }
            }
        }
        Setting {
            icon: "motion"
            title: "Animations"
            detail: "Smooth transitions when windows open and close"
            visible: typeof window.system.animations === "boolean"
            Toggle { Accessible.name: "Animations"; on: window.system.animations === true; onFlipped: on => window.flip("animations", on) }
        }
        Setting {
            icon: "display"
            title: "Hide the deck"
            detail: "It slides away until the pointer reaches the bottom of the screen"
            visible: typeof window.system.hidedeck === "boolean"
            Toggle { Accessible.name: "Hide the deck"; on: window.system.hidedeck === true; onFlipped: on => window.flip("hidedeck", on) }
        }
        Setting {
            icon: "tune"
            title: "More appearance options"
            detail: "Text, icons, pointer and window style"
            Pill { text: "Open"; onClicked: window.openPage("appearance") }
        }
    }
}
