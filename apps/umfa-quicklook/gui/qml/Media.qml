import QtQuick
import QtMultimedia

// Music and video. Loaded only for those, so that the rest works without
// Qt Multimedia
Item {
    id: media
    property url source
    property bool video: false
    property color ink
    property color muted
    property color accent
    property color tonal
    readonly property bool failed: player.error !== MediaPlayer.NoError

    function toggle() { player.playbackState === MediaPlayer.PlayingState ? player.pause() : player.play() }
    function clock(ms) {
        const s = Math.floor(ms / 1000)
        return Math.floor(s / 60) + ":" + String(s % 60).padStart(2, "0")
    }

    MediaPlayer {
        id: player
        source: media.source
        videoOutput: out
        audioOutput: AudioOutput {}
        Component.onCompleted: player.play()
    }
    VideoOutput {
        id: out
        anchors { fill: parent; bottomMargin: 56 }
        visible: media.video
        MouseArea { anchors.fill: parent; onClicked: media.toggle() }
    }
    Txt {
        anchors { centerIn: parent; verticalCenterOffset: -28 }
        visible: !media.video
        text: "♪"
        font.pixelSize: 96
        color: media.muted
    }

    Item {
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: 16; rightMargin: 16 }
        height: 56
        Rectangle {
            id: button
            anchors.verticalCenter: parent.verticalCenter
            width: 34; height: 34; radius: 17
            color: media.tonal
            Txt {
                anchors.centerIn: parent
                text: player.playbackState === MediaPlayer.PlayingState ? "❚❚" : "▶"
                font.pixelSize: 12
                color: media.ink
            }
            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: media.toggle() }
        }
        Rectangle {
            id: track
            anchors { left: button.right; right: time.left; leftMargin: 14; rightMargin: 14; verticalCenter: parent.verticalCenter }
            height: 4; radius: 2
            color: media.tonal
            Rectangle {
                width: player.duration > 0 ? parent.width * player.position / player.duration : 0
                height: parent.height; radius: 2
                color: media.accent
            }
            MouseArea {
                anchors { fill: parent; topMargin: -12; bottomMargin: -12 }
                cursorShape: Qt.PointingHandCursor
                function seek(x) { if (player.seekable) player.position = player.duration * Math.max(0, Math.min(1, x / width)) }
                onPressed: mouse => seek(mouse.x)
                onPositionChanged: mouse => seek(mouse.x)
            }
        }
        Txt {
            id: time
            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
            text: media.clock(player.position) + " / " + media.clock(player.duration)
            color: media.muted
            font.pixelSize: 12
        }
    }
}
