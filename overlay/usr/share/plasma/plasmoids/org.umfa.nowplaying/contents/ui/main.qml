// The Now playing widget: the link to Plasma. What you see is NowPlayingView.qml;
// the players come from Plasma's own list of them (MPRIS), as its Media Player
// widget takes them. The wallpaper reader is the clock's.
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasmoid
import org.kde.plasma.private.mpris as Mpris
import "../../../org.umfa.clock/contents/ui" as Clock

PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    preferredRepresentation: fullRepresentation

    property var players: []

    function gather() {
        const list = []
        for (let i = 0; i < each.count; i++) {
            const one = each.objectAt(i)
            if (one && one.worth) list.push(one)
        }
        players = list
    }

    Mpris.Mpris2Model { id: model }
    // One object for each player, saying what the view wants to know
    Instantiator {
        id: each
        model: model
        delegate: QtObject {
            required property var container
            required property bool isMultiplexer
            readonly property string name: container ? container.identity : ""
            readonly property string title: container ? container.track : ""
            readonly property string artist: container ? container.artist : ""
            readonly property string art: container ? container.artUrl : ""
            readonly property bool playing: !!container && container.playbackStatus === Mpris.PlaybackStatus.Playing
            readonly property bool paused: !!container && container.playbackStatus === Mpris.PlaybackStatus.Paused
            // Plasma tells these in microseconds
            readonly property real position: container ? container.position / 1e6 : 0
            readonly property real length: container ? container.length / 1e6 : 0
            readonly property bool canPlay: !!container && (playing ? container.canPause : container.canPlay)
            readonly property bool canPrevious: !!container && container.canGoPrevious
            readonly property bool canNext: !!container && container.canGoNext
            readonly property bool canSeek: !!container && container.canSeek
            readonly property bool canRaise: !!container && container.canRaise
            // The first row only repeats whichever player Plasma would pick. A
            // player with nothing open has nothing to show
            readonly property bool worth: !isMultiplexer && (title !== "" || playing || paused)
            onWorthChanged: Qt.callLater(root.gather)
        }
        onObjectAdded: Qt.callLater(root.gather)
        onObjectRemoved: Qt.callLater(root.gather)
    }

    function player(number) { return players[number] ? players[number].container : null }

    fullRepresentation: NowPlayingView {
        id: view
        Layout.minimumWidth: 252
        Layout.minimumHeight: 136
        Layout.preferredWidth: implicitWidth
        Layout.preferredHeight: implicitHeight
        players: root.players
        onPlayPause: number => root.player(number)?.PlayPause()
        onPrevious: number => root.player(number)?.Previous()
        onNext: number => root.player(number)?.Next()
        onRaise: number => root.player(number)?.Raise()
        onSeek: (number, seconds) => {
            const it = root.player(number)
            if (it) it.position = Math.round(seconds * 1e6)
        }
        dark: Kirigami.Theme.backgroundColor.hslLightness < 0.5
        wallpaper: paper.path
        screenSize: Qt.size(Plasmoid.containment.screenGeometry.width, Plasmoid.containment.screenGeometry.height)
        // The desktop fills the screen, so a place on it is a place on the screen
        origin: Qt.point(Kirigami.ScenePosition.x, Kirigami.ScenePosition.y)

        // Players do not say where they have got to: ask the one on show
        Timer {
            interval: 1000; repeat: true
            running: !!root.players[view.current] && root.players[view.current].playing
            onTriggered: root.player(view.current)?.updatePosition()
        }
        onCurrentChanged: root.player(current)?.updatePosition()
    }
    Clock.WallpaperPath { id: paper }
}
