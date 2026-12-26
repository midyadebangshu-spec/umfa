import QtQuick

// One photo, as large as it can be, with glass controls floating over it. With the
// details open the photo moves aside, so that nothing covers it.
Item {
    id: viewer
    readonly property bool details: app.screen === "info"
    readonly property real room: details ? width - 276 : width

    Item {
        id: stage
        anchors.fill: parent
        // Behind the photo, its own colours, very soft: a tiny copy drawn large
        Image { anchors.fill: parent; source: app.photo.thumb; sourceSize: Qt.size(24, 16); fillMode: Image.PreserveAspectCrop; smooth: true }
        Rectangle { anchors.fill: parent; color: app.dark ? "#8C08090C" : "#B3F4F5F7" }
        Image {
            x: viewer.details ? 12 : 0
            width: viewer.room - (viewer.details ? 12 : 0)
            height: parent.height
            source: app.photo.full
            fillMode: Image.PreserveAspectFit
            mipmap: true
        }
    }

    // Back to the folder
    Glass {
        behind: stage
        x: 14; y: 14
        width: back.width + 24; height: 40
    }
    Row {
        id: back
        x: 26; y: 14; height: 40; spacing: 8
        Tool { icon: "grid"; width: 24; anchors.verticalCenter: parent.verticalCenter }
        Txt { text: "Holiday"; font.weight: Font.DemiBold; anchors.verticalCenter: parent.verticalCenter }
        Txt { text: (app.current + 1) + " of " + app.photos.length; color: app.ink; opacity: 0.65; font.pixelSize: 12; anchors.verticalCenter: parent.verticalCenter }
    }

    // What can be done with this photo
    Glass {
        behind: stage
        x: parent.width - width - 14; y: 14
        width: tools.width + 12; height: 40
    }
    Row {
        id: tools
        x: parent.width - width - 20; y: 14; height: 40; spacing: 2
        component Gap: Item { width: 11; height: 40; Rectangle { anchors.centerIn: parent; width: 1; height: 18; color: app.ink; opacity: 0.25 } }
        Tool { icon: "minus"; anchors.verticalCenter: parent.verticalCenter }
        Txt { text: "Fit"; width: 30; horizontalAlignment: Text.AlignHCenter; font.pixelSize: 12; anchors.verticalCenter: parent.verticalCenter }
        Tool { icon: "plus"; anchors.verticalCenter: parent.verticalCenter }
        Gap {}
        Tool { icon: "rotate"; anchors.verticalCenter: parent.verticalCenter }
        Tool { icon: "edit"; anchors.verticalCenter: parent.verticalCenter }
        Tool { icon: "heart"; anchors.verticalCenter: parent.verticalCenter }
        Tool { icon: "info"; lit: viewer.details; anchors.verticalCenter: parent.verticalCenter }
        Gap {}
        Tool { icon: "bin"; anchors.verticalCenter: parent.verticalCenter }
    }

    // Before and after
    Glass { behind: stage; x: 14; y: 300; width: 40; height: 40 }
    Tool { icon: "left"; x: 18; y: 304 }
    Glass { behind: stage; x: viewer.room - 54; y: 300; width: 40; height: 40 }
    Tool { icon: "right"; x: viewer.room - 50; y: 304 }

    // The photos around this one. A drop of water lies under the one on show
    Glass {
        id: strip
        behind: stage
        readonly property int shown: viewer.details ? 8 : 11
        width: shown * 56 + 36; height: 66
        x: Math.round((viewer.room - width) / 2); y: parent.height - height - 12
        corner: 22
    }
    Row {
        x: strip.x + 18; y: strip.y; height: strip.height; spacing: 4
        Repeater {
            model: strip.shown
            delegate: Item {
                required property int index
                readonly property int which: (app.current - Math.floor(strip.shown / 2) + index + app.photos.length) % app.photos.length
                readonly property bool here: which === app.current
                width: here ? 64 : 52; height: strip.height
                Rectangle {
                    visible: parent.here
                    anchors.centerIn: parent
                    width: parent.width + 8; height: 58; radius: 17
                    gradient: Gradient {
                        GradientStop { position: 0; color: "#B3FFFFFF" }
                        GradientStop { position: 0.45; color: "#47FFFFFF" }
                        GradientStop { position: 1; color: "#80FFFFFF" }
                    }
                }
                Rounded {
                    anchors.centerIn: parent
                    width: parent.here ? 64 : 52; height: parent.here ? 50 : 40
                    corner: parent.here ? 12 : 8
                    source: app.photos[parent.which].thumb
                }
            }
        }
    }

    // The details
    Glass {
        visible: viewer.details
        behind: stage
        x: parent.width - width - 14; y: 66
        width: 250; height: parent.height - 66 - 14
        corner: 20
        thicken: 0.14
    }
    Column {
        visible: viewer.details
        x: parent.width - 250 + 2; y: 84; width: 218; spacing: 14
        Column {
            width: parent.width; spacing: 3
            Txt { width: parent.width; text: app.photo.name; font.pixelSize: 15; font.weight: Font.DemiBold }
            Txt { text: "Saturday 12 December 2026, 17:42"; font.pixelSize: 12; opacity: 0.7 }
        }
        Column {
            width: parent.width; spacing: 9
            Repeater {
                model: [["Size", "3840 × 2160"], ["File", "4.2 MB, JPEG"], ["Camera", "Canon EOS 250D"],
                        ["Settings", "1/125 s, f/8, ISO 100"], ["Folder", "Pictures/Holiday"]]
                delegate: Item {
                    required property var modelData
                    width: 218; height: 18
                    Txt { text: parent.modelData[0]; opacity: 0.65; font.pixelSize: 12; anchors.verticalCenter: parent.verticalCenter }
                    Txt { anchors.right: parent.right; text: parent.modelData[1]; font.pixelSize: 12; anchors.verticalCenter: parent.verticalCenter }
                }
            }
        }
        Rectangle { width: parent.width; height: 1; color: app.ink; opacity: 0.18 }
        Column {
            width: parent.width; spacing: 8
            Txt { text: "This photo says where it was taken"; font.weight: Font.DemiBold; font.pixelSize: 12 }
            Txt { text: "35.4913° N, 138.6094° E"; font.pixelSize: 12; opacity: 0.7 }
            Button { text: "Remove location" }
        }
        Rectangle { width: parent.width; height: 1; color: app.ink; opacity: 0.18 }
        Column {
            spacing: 8
            Button { text: "Use as wallpaper"; width: 160 }
            Button { text: "Print"; width: 160 }
        }
    }
}
