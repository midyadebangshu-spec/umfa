// One player's page of the carousel. `host` is NowPlayingView.qml.
import QtQuick

Item {
    id: page
    property var host
    property var player       // null while the list is changing
    property int number

    readonly property bool large: host.large
    readonly property real textLeft: large ? 132 : 80
    readonly property real textWidth: width - textLeft - 14
    // Where the bar and the buttons go: under everything, or beside the large picture
    readonly property real barLeft: large ? textLeft : 14
    readonly property real barWidth: width - barLeft - 14
    readonly property real length: player ? player.length : 0
    readonly property real part: length > 0 ? Math.max(0, Math.min(1, player.position / length)) : 0

    component Words: Text {
        textFormat: Text.PlainText     // what players say is not to be read as markup
        elide: Text.ElideRight
        color: page.host.ink
        font.family: "Inter"
        font.pixelSize: 12
    }

    Cover {
        x: 14
        y: page.large ? 16 : 14
        width: page.large ? 104 : 56
        height: width
        art: page.player ? page.player.art : ""
        ink: page.host.muted
        fill: page.host.tonal
    }
    Column {
        x: page.textLeft
        y: page.large ? 13 : 16
        width: page.textWidth
        spacing: 1
        Words { width: parent.width; text: page.player ? page.player.name : ""; color: page.host.muted; font.pixelSize: 10 }
        Words {
            width: parent.width
            text: page.player ? page.player.title || "Unknown" : ""
            font.weight: Font.DemiBold
            font.pixelSize: page.large ? 16 : 13
        }
        Words { width: parent.width; text: page.player ? page.player.artist : ""; color: page.host.muted; font.pixelSize: 11 }
    }
    // A press on the picture or the name opens the player
    MouseArea {
        x: 14; y: 14
        width: page.width - 28
        height: 56
        cursorShape: page.player && page.player.canRaise ? Qt.PointingHandCursor : Qt.ArrowCursor
        onClicked: page.host.raise(page.number)
    }

    // How far it has got. A live stream has no length, and so no bar
    Item {
        x: page.barLeft
        y: page.large ? 66 : 74
        width: page.barWidth
        height: 14
        visible: page.length > 0
        Rectangle {
            y: 5
            width: parent.width
            height: 4
            radius: 2
            color: page.host.dark ? "#30FFFFFF" : "#1F14151A"
            Rectangle { width: parent.width * page.part; height: 4; radius: 2; color: page.host.ink }
        }
        Words {
            visible: page.large
            y: 12
            text: page.host.clock(page.player ? page.player.position : 0)
            color: page.host.muted
            font.pixelSize: 10
        }
        Words {
            visible: page.large
            anchors.right: parent.right
            y: 12
            text: page.host.clock(page.length)
            color: page.host.muted
            font.pixelSize: 10
        }
        MouseArea {
            anchors.fill: parent
            enabled: !!page.player && page.player.canSeek
            cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
            onClicked: mouse => page.host.seek(page.number, page.length * Math.max(0, Math.min(1, mouse.x / width)))
        }
    }

    component Press: Rectangle {
        id: press
        property string kind
        property string label
        property bool main: false
        property bool usable: true
        signal clicked()
        width: 32
        height: 32
        radius: 16
        color: main ? page.host.ink : area.containsMouse && usable ? page.host.tonal : "transparent"
        opacity: usable ? 1 : 0.35
        scale: area.pressed && usable ? 0.94 : 1
        Accessible.role: Accessible.Button
        Accessible.name: label
        Glyph {
            anchors.centerIn: parent
            kind: press.kind
            ink: press.main ? (page.host.dark ? "#14151A" : "#FFFFFF") : page.host.ink
        }
        MouseArea {
            id: area
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: press.usable ? Qt.PointingHandCursor : Qt.ArrowCursor
            onClicked: if (press.usable) press.clicked()
        }
    }
    Row {
        x: page.barLeft + (page.barWidth - width) / 2
        y: page.large ? 90 : 88
        spacing: 16
        Press {
            kind: "previous"; label: "Previous"
            usable: !!page.player && page.player.canPrevious
            onClicked: page.host.previous(page.number)
        }
        Press {
            main: true
            kind: page.player && page.player.playing ? "pause" : "play"
            label: page.player && page.player.playing ? "Pause" : "Play"
            usable: !!page.player && page.player.canPlay
            onClicked: page.host.playPause(page.number)
        }
        Press {
            kind: "next"; label: "Next"
            usable: !!page.player && page.player.canNext
            onClicked: page.host.next(page.number)
        }
    }
}
