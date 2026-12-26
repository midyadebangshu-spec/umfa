import QtQuick
import QtQuick.Controls.impl

// Every photo of a folder, by the day it was taken
Item {
    id: folder

    Rectangle {
        id: side
        width: 188; height: parent.height
        color: app.card
        Column {
            x: 10; y: 14; width: 168; spacing: 2
            Repeater {
                model: [["folder", "Pictures"], ["camera", "Camera"], ["screen", "Screenshots"], ["heart", "Favourites"], ["", ""],
                        ["folder", "Holiday"], ["folder", "Family"], ["folder", "Scans"], ["", ""], ["bin", "Bin"]]
                delegate: Item {
                    required property var modelData
                    width: 168; height: modelData[0] ? 34 : 13
                    readonly property bool here: modelData[1] === "Holiday"
                    Rectangle { visible: !parent.modelData[0]; anchors.centerIn: parent; width: parent.width - 16; height: 1; color: app.line }
                    Rectangle { anchors.fill: parent; radius: 10; color: app.tonal; visible: parent.here }
                    IconImage {
                        visible: parent.modelData[0] !== ""
                        x: 10; anchors.verticalCenter: parent.verticalCenter
                        width: 16; height: 16; sourceSize: Qt.size(16, 16)
                        source: parent.modelData[0] ? "icons/" + parent.modelData[0] + ".svg" : ""
                        color: parent.here ? app.ink : app.muted
                    }
                    Txt { x: 36; anchors.verticalCenter: parent.verticalCenter; text: parent.modelData[1]; font.weight: parent.here ? Font.DemiBold : Font.Normal }
                }
            }
        }
    }

    Item {
        x: side.width + 22; width: parent.width - side.width - 44; height: parent.height
        Txt { id: heading; y: 16; text: "Holiday"; font.pixelSize: 22; font.weight: Font.DemiBold }
        Txt { x: heading.width + 10; anchors.baseline: heading.baseline; text: app.photos.length + " photos"; color: app.muted; font.pixelSize: 12 }
        Row {
            anchors.right: parent.right; y: 15; spacing: 8
            Rectangle {
                width: 168; height: 32; radius: 16; color: app.tonal
                IconImage { x: 12; anchors.verticalCenter: parent.verticalCenter; width: 14; height: 14; sourceSize: Qt.size(14, 14); source: "icons/search.svg"; color: app.muted }
                Txt { x: 34; anchors.verticalCenter: parent.verticalCenter; text: "Search by name"; color: app.muted; font.pixelSize: 12 }
            }
            Button { text: "Slideshow" }
        }

        Column {
            y: 64; spacing: 10
            Repeater {
                model: [["Saturday 12 December", 0, 10], ["Friday 11 December", 10, 5], ["Sunday 6 December", 15, 5]]
                delegate: Column {
                    id: day
                    required property var modelData
                    spacing: 8
                    Txt { text: day.modelData[0]; font.weight: Font.DemiBold }
                    Grid {
                        columns: 5; spacing: 6
                        Repeater {
                            model: day.modelData[2]
                            delegate: Item {
                                required property int index
                                readonly property int which: (day.modelData[1] + index) % app.photos.length
                                width: 128; height: 94
                                // The one last looked at
                                Rectangle { visible: parent.which === app.current; anchors.fill: parent; anchors.margins: -3; radius: 13; color: "transparent"; border.width: 2; border.color: app.ink }
                                Rounded { anchors.fill: parent; corner: 10; source: app.photos[parent.which].thumb }
                            }
                        }
                    }
                }
            }
        }
    }
}
