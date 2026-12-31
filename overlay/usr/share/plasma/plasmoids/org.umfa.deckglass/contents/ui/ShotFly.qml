// A screenshot has been taken: the screen flashes, the picture pulls back a little
// and flies to the corner. As big as the screen it is on. Plain QtQuick, so that the
// preview runs the same code as Plasma.
import QtQuick

Item {
    id: fly
    property url picture
    property bool still: false        // animations are switched off
    property real cardWidth: 200
    property real margin: 16
    readonly property real aspect: shot.implicitWidth > 0 ? Math.min(1, shot.implicitHeight / shot.implicitWidth)
        : height / Math.max(1, width)
    readonly property real cardHeight: Math.round(cardWidth * aspect)
    property real shrink: 0           // 0 filling the screen, 1 held a little smaller
    property real glide: 0            // the way across to the corner
    property real drop: 0             // the way down: slower to start, so the path curves
    signal landed()

    function start(url) {
        run.stop()
        shrink = 0
        glide = 0
        drop = 0
        flash.opacity = 0
        picture = ""
        picture = url
        if (still) landed()
        else run.start()
    }
    function mix(a, b, t) { return a + (b - a) * t }

    Rectangle {      // shadow
        x: frame.x
        y: frame.y + 7
        width: frame.width
        height: frame.height
        radius: frame.radius
        color: "#55000000"
        opacity: fly.glide
        visible: frame.visible
    }
    Rectangle {
        id: frame
        x: fly.mix(fly.mix(0, fly.width * 0.05, fly.shrink), fly.width - fly.margin - fly.cardWidth, fly.glide)
        y: fly.mix(fly.mix(0, fly.height * 0.05, fly.shrink), fly.height - fly.margin - fly.cardHeight, fly.drop)
        width: fly.mix(fly.mix(fly.width, fly.width * 0.9, fly.shrink), fly.cardWidth, fly.glide)
        height: fly.mix(fly.mix(fly.height, fly.height * 0.9, fly.shrink), fly.cardHeight, fly.glide)
        radius: 10 * Math.max(fly.shrink, fly.glide)
        color: "white"
        visible: shot.status === Image.Ready
        Image {
            id: shot
            anchors.fill: parent
            anchors.margins: 3 * Math.max(fly.shrink, fly.glide)
            source: fly.picture
            fillMode: Image.PreserveAspectCrop
            cache: false
            smooth: true
            mipmap: true
        }
    }
    Rectangle {
        id: flash
        anchors.fill: parent
        color: "white"
        opacity: 0
    }

    SequentialAnimation {
        id: run
        PropertyAction { target: flash; property: "opacity"; value: 0.9 }
        ParallelAnimation {
            NumberAnimation { target: flash; property: "opacity"; to: 0; duration: 300; easing.type: Easing.OutQuad }
            NumberAnimation { target: fly; property: "shrink"; to: 1; duration: 260; easing.type: Easing.OutCubic }
        }
        PauseAnimation { duration: 140 }
        ParallelAnimation {
            NumberAnimation { target: fly; property: "glide"; to: 1; duration: 520; easing.type: Easing.InOutCubic }
            NumberAnimation { target: fly; property: "drop"; to: 1; duration: 520; easing.type: Easing.InCubic }
        }
        ScriptAction { script: fly.landed() }
    }
}
