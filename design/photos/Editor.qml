import QtQuick

// Cutting and putting right. The original is never written over unasked.
Item {
    id: editor

    Item {
        id: stage
        anchors.fill: parent
        Rectangle { anchors.fill: parent; color: app.dark ? "#0B0D11" : "#E4E6EB" }
        Image { x: 24; y: 70; width: 576; height: 546; source: app.photo.full; sourceSize: Qt.size(24, 16); opacity: 0.35; fillMode: Image.PreserveAspectCrop }
        Image {
            id: shown
            x: 24; y: 70; width: 576; height: 546
            source: app.photo.full
            fillMode: Image.PreserveAspectFit
            mipmap: true
        }
        // What will be kept
        Item {
            id: crop
            readonly property real top_: shown.y + (shown.height - shown.paintedHeight) / 2
            x: shown.x + 46; y: top_ + 22
            width: shown.paintedWidth - 100; height: shown.paintedHeight - 44
            // What is cut away is dimmed
            Rectangle { x: -46; y: -22; width: shown.paintedWidth; height: 22; color: "#99000000" }
            Rectangle { x: -46; y: parent.height; width: shown.paintedWidth; height: 22; color: "#99000000" }
            Rectangle { x: -46; width: 46; height: parent.height; color: "#99000000" }
            Rectangle { x: parent.width; width: 54; height: parent.height; color: "#99000000" }
            Rectangle { anchors.fill: parent; color: "transparent"; border.color: "#FFFFFF"; border.width: 1 }
            Repeater {
                model: 2
                delegate: Item {
                    required property int index
                    anchors.fill: parent
                    Rectangle { x: parent.width * (parent.index + 1) / 3; width: 1; height: parent.height; color: "#66FFFFFF" }
                    Rectangle { y: parent.height * (parent.index + 1) / 3; height: 1; width: parent.width; color: "#66FFFFFF" }
                }
            }
            Repeater {
                model: [[0, 0], [1, 0], [0, 1], [1, 1]]
                delegate: Item {
                    required property var modelData
                    x: modelData[0] * crop.width; y: modelData[1] * crop.height
                    Rectangle { x: parent.modelData[0] ? -20 : -3; y: -3 + (parent.modelData[1] ? 2 : 0); width: 23; height: 4; radius: 2; color: "#FFFFFF" }
                    Rectangle { y: parent.modelData[1] ? -20 : -3; x: -3 + (parent.modelData[0] ? 2 : 0); height: 23; width: 4; radius: 2; color: "#FFFFFF" }
                }
            }
        }
    }

    Glass { behind: stage; x: 24; y: 16; width: 76; height: 40 }
    Row {
        x: 28; y: 20; spacing: 4
        Tool { icon: "undo" }
        Tool { icon: "undo"; transform: Scale { origin.x: 16; xScale: -1 } opacity: 0.4 }
    }
    Txt { x: 24; width: 576; y: 27; horizontalAlignment: Text.AlignHCenter; text: app.photo.name; font.weight: Font.DemiBold }

    Glass {
        id: side
        behind: stage
        x: parent.width - width - 14; y: 14
        width: 260; height: parent.height - 28
        corner: 20
        thicken: 0.14
    }
    Column {
        x: side.x + 18; y: side.y + 18; width: 224; spacing: 12
        Txt { text: "Crop"; font.pixelSize: 15; font.weight: Font.DemiBold }
        Flow {
            width: parent.width; spacing: 4
            Repeater {
                model: ["Free", "Square", "4:3", "16:9"]
                delegate: Item {
                    required property string modelData
                    required property int index
                    width: word.implicitWidth + 24; height: 28
                    Rectangle {
                        anchors.fill: parent; radius: 14
                        visible: parent.index === 0
                        gradient: Gradient {
                            GradientStop { position: 0; color: app.dark ? "#59FFFFFF" : "#FFFFFFFF" }
                            GradientStop { position: 0.5; color: app.dark ? "#24FFFFFF" : "#1F14151A" }
                            GradientStop { position: 1; color: app.dark ? "#40FFFFFF" : "#2614151A" }
                        }
                    }
                    Txt { id: word; anchors.centerIn: parent; text: parent.modelData; font.pixelSize: 12 }
                }
            }
        }
        Row {
            spacing: 8
            Button { text: "Turn"; implicitWidth: 108 }
            Button { text: "Mirror"; implicitWidth: 108 }
        }
        Item { width: 1; height: 2 }
        Txt { text: "Adjust"; font.pixelSize: 15; font.weight: Font.DemiBold }
        Repeater {
            model: [["Light", 0.62], ["Contrast", 0.54], ["Colour", 0.58], ["Warmth", 0.5], ["Sharpness", 0.5]]
            delegate: Item {
                required property var modelData
                readonly property int value: Math.round((modelData[1] - 0.5) * 100)
                width: 224; height: 38
                Txt { text: parent.modelData[0]; font.pixelSize: 12 }
                Txt { anchors.right: parent.right; text: (parent.value > 0 ? "+" : "") + parent.value; font.pixelSize: 12; opacity: 0.65 }
                Rectangle { y: 26; width: parent.width; height: 4; radius: 2; color: app.ink; opacity: 0.22 }
                // From the middle, which is the photo as it was
                Rectangle { y: 26; x: Math.min(0.5, parent.modelData[1]) * parent.width; width: Math.abs(parent.modelData[1] - 0.5) * parent.width; height: 4; color: app.ink }
                Rectangle { y: 20; x: parent.modelData[1] * parent.width - 8; width: 16; height: 16; radius: 8; color: "#FFFFFF"; border.color: "#3314151A" }
            }
        }
    }
    Column {
        x: side.x + 18; y: side.y + side.height - height - 16; width: 224; spacing: 8
        Txt { width: parent.width; text: "Your original photo is kept."; font.pixelSize: 12; opacity: 0.7; horizontalAlignment: Text.AlignHCenter }
        Row {
            spacing: 8
            Button { text: "Cancel"; implicitWidth: 88 }
            Button { text: "Save a copy"; main: true; implicitWidth: 128 }
        }
    }
}
