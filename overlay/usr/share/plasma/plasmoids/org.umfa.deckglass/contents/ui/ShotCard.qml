// The small picture that rests in the corner after a screenshot. A click opens it to
// look at and edit; left alone, it leaves after five seconds. The window holding it is
// 16 px bigger all round. Plain QtQuick, so that the preview runs it too.
import QtQuick

Item {
    id: card
    property url picture
    property real pictureWidth: 200
    property real pictureHeight: 112
    property bool still: false
    property bool shown: false
    property real away: 1             // 0 in place, 1 gone off to the right
    signal edit()

    implicitWidth: pictureWidth + 32
    implicitHeight: pictureHeight + 32

    function show(url) {
        leave.stop()
        picture = ""
        picture = url
        away = 0
        shown = true
        if (!pointer.hovered) stay.restart()
    }
    function close() {
        if (!shown) return
        shown = false
        stay.stop()
        leave.restart()
    }
    NumberAnimation { id: leave; target: card; property: "away"; to: 1; duration: card.still ? 0 : 280; easing.type: Easing.InCubic }
    Timer { id: stay; interval: 5000; onTriggered: card.close() }

    Item {
        id: held
        x: 16 + card.away * (card.pictureWidth + 16)
        y: 16
        width: card.pictureWidth
        height: card.pictureHeight
        opacity: 1 - card.away
        scale: pointer.hovered ? 1.05 : 1
        Behavior on scale { NumberAnimation { duration: card.still ? 0 : 140; easing.type: Easing.OutCubic } }

        HoverHandler {
            id: pointer
            onHoveredChanged: if (hovered) stay.stop(); else if (card.shown) stay.restart()
        }
        Rectangle { y: 7; width: parent.width; height: parent.height; radius: 10; color: "#55000000" }
        Rectangle {
            anchors.fill: parent
            radius: 10
            color: "white"
            Image {
                anchors.fill: parent
                anchors.margins: 3
                source: card.picture
                sourceSize.width: 600
                fillMode: Image.PreserveAspectCrop
                cache: false
                smooth: true
                mipmap: true
            }
        }
        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            Accessible.role: Accessible.Button
            Accessible.name: "Edit the screenshot"
            onClicked: { card.edit(); card.close() }
        }
        Rectangle {      // what a click does
            visible: pointer.hovered
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            anchors.bottomMargin: 8
            width: words.implicitWidth + 18
            height: 22
            radius: 11
            color: "#cc14151a"
            Text { id: words; anchors.centerIn: parent; text: "Click to edit"; color: "white"; font.family: "Inter"; font.pixelSize: 12 }
        }
        Rectangle {      // put it away
            visible: pointer.hovered
            x: parent.width - 28
            y: 6
            width: 22
            height: 22
            radius: 11
            color: "#cc14151a"
            Text { anchors.centerIn: parent; text: "×"; color: "white"; font.pixelSize: 15 }
            MouseArea { anchors.fill: parent; Accessible.role: Accessible.Button; Accessible.name: "Close"; onClicked: card.close() }
        }
    }
}
