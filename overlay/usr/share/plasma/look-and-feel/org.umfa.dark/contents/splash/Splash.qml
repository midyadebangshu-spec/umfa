import QtQuick

// Shown between login and the desktop: the same logo animation as the boot splash.
Rectangle {
    id: root
    color: "#000000"
    // Plasma sets this as start-up goes on; the animation does not depend on it
    property int stage

    property real clock: 0
    NumberAnimation on clock { from: 0; to: 1000; duration: 1000 }
    function ease(p) { return 1 - Math.pow(1 - Math.max(0, Math.min(1, p)), 3) }

    Column {
        anchors.centerIn: parent
        spacing: 48

        Item {
            id: mark
            width: 220
            height: 240
            readonly property real gold: root.ease(root.clock / 450)
            readonly property real white: root.ease((root.clock - 300) / 450)
            Item {
                width: parent.width
                height: parent.height * mark.gold
                clip: true
                Image { source: "images/mark-gold.svg"; width: 220; height: 240; sourceSize: Qt.size(440, 480) }
            }
            Item {
                y: parent.height - height
                width: parent.width
                height: parent.height * mark.white
                clip: true
                Image { y: -parent.y; source: "images/mark-white.svg"; width: 220; height: 240; sourceSize: Qt.size(440, 480) }
            }
        }
        Image {
            anchors.horizontalCenter: parent.horizontalCenter
            source: "images/wordmark.svg"
            width: 192
            sourceSize.width: 384
            fillMode: Image.PreserveAspectFit
            opacity: root.ease((root.clock - 700) / 300)
        }
    }
}
