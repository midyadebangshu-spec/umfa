// What is playing, one page for each player: swipe, scroll or press a dot to go
// from one to another. Medium and large (wide). Plain QtQuick: it shows
// `players` and says what was pressed.
import QtQuick
import "../../../org.umfa.clock/contents/ui" as Clock

Clock.WidgetPane {
    id: view
    // Each: name, title, artist, art, playing, position and length in seconds,
    // canPlay, canPrevious, canNext, canSeek, canRaise. As it stands these are
    // examples, for the Widgets app; Plasma gives its own.
    property var players: [
        { name: "Spotify", title: "Morning Light", artist: "Sample Artist", art: "", playing: true, position: 74, length: 215,
          canPlay: true, canPrevious: true, canNext: true, canSeek: true, canRaise: true },
        { name: "Firefox", title: "How to plant a kitchen garden", artist: "A video channel", art: "", playing: false, position: 312, length: 840,
          canPlay: true, canPrevious: false, canNext: true, canSeek: true, canRaise: true },
        { name: "Videos", title: "holiday.mp4", artist: "", art: "", playing: false, position: 12, length: 95,
          canPlay: true, canPrevious: false, canNext: false, canSeek: true, canRaise: true }
    ]
    // The page on show
    readonly property alias current: pages.currentIndex
    signal playPause(int number)
    signal previous(int number)
    signal next(int number)
    signal seek(int number, real seconds)
    signal raise(int number)

    readonly property bool large: width >= 320
    readonly property color tonal: dark ? "#24FFFFFF" : "#1414151A"

    function clock(seconds) {
        const s = Math.max(0, Math.floor(seconds)), h = Math.floor(s / 3600), m = Math.floor(s / 60) % 60
        const two = n => (n < 10 ? "0" : "") + n
        return (h ? h + ":" + two(m) : m) + ":" + two(s % 60)
    }
    function turn(by) { show(pages.currentIndex + by) }
    function show(number) {
        if (number < 0 || number >= players.length) return
        shown = players[number]
        pages.currentIndex = number
    }

    // The player on show, to stay on it when others come and go
    property var shown: null
    function follow() {
        const at = players.indexOf(shown)
        if (at >= 0 && at !== pages.currentIndex) {
            pages.currentIndex = at
            pages.positionViewAtIndex(at, ListView.Beginning)
        }
        shown = players[pages.currentIndex] || null
    }
    onPlayersChanged: Qt.callLater(follow)

    // When a player starts, and the one on show is silent, go to it
    readonly property var sounding: players.filter(p => p.playing)
    property var sounded: []
    onSoundingChanged: {
        // (not the index: the list may only just have changed under it)
        const now = players.indexOf(shown) >= 0 ? shown : players[pages.currentIndex]
        const fresh = sounding.find(p => sounded.indexOf(p) < 0)
        if (fresh && !(now && now.playing)) show(players.indexOf(fresh))
        sounded = sounding
    }
    Component.onCompleted: follow()

    implicitWidth: 252
    implicitHeight: 136
    activeFocusOnTab: true
    Keys.onLeftPressed: turn(-1)
    Keys.onRightPressed: turn(1)
    Keys.onSpacePressed: if (players.length) playPause(pages.currentIndex)
    Accessible.role: Accessible.Grouping
    Accessible.name: {
        const p = players[current]
        return p ? "Now playing, " + p.title + (p.artist ? ", " + p.artist : "") + ", " + p.name : "Nothing is playing"
    }

    Column {
        visible: view.players.length === 0
        anchors.centerIn: parent
        spacing: 4
        Text { anchors.horizontalCenter: parent.horizontalCenter; text: "♪"; color: view.muted; font.pixelSize: 30 }
        Text { anchors.horizontalCenter: parent.horizontalCenter; text: "Nothing is playing"; color: view.muted; font.family: "Inter"; font.pixelSize: 12 }
    }

    // The pane stays; the pages slide over it
    ListView {
        id: pages
        anchors { fill: parent; leftMargin: 1; rightMargin: 1 }
        clip: true
        orientation: ListView.Horizontal
        snapMode: ListView.SnapOneItem
        highlightRangeMode: ListView.StrictlyEnforceRange
        boundsBehavior: Flickable.DragOverBounds
        highlightMoveDuration: 260
        interactive: count > 1
        // By number, so that a page is not made again each time a second passes
        model: view.players.length
        // Only a swipe by hand changes which player is wanted; a shorter list does not
        onCurrentIndexChanged: if (moving) view.shown = view.players[currentIndex] || null
        delegate: PlayerPage {
            required property int index
            width: pages.width
            height: pages.height
            host: view
            number: index
            player: view.players[index] || null
        }
    }
    // The wheel and two fingers on a touchpad turn one page at a time
    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.NoButton
        property real gathered: 0
        Timer { id: rest; interval: 350 }
        onWheel: wheel => {
            if (view.players.length < 2) { wheel.accepted = false; return }
            if (rest.running) { rest.restart(); return }
            const by = Math.abs(wheel.angleDelta.x) > Math.abs(wheel.angleDelta.y) ? wheel.angleDelta.x : wheel.angleDelta.y
            gathered += by
            if (Math.abs(gathered) >= 90) {
                view.turn(gathered < 0 ? 1 : -1)
                gathered = 0
                rest.restart()
            }
        }
    }

    // The dots; the one for the page on show is drawn out long
    Row {
        visible: view.players.length > 1
        x: (view.large ? 132 + (view.width - 132 - 14 - width) / 2 : (view.width - width) / 2)
        y: view.height - 11
        spacing: 5
        Repeater {
            model: view.players.length
            Rectangle {
                required property int index
                width: view.current === index ? 14 : 5
                height: 5
                radius: 2.5
                color: view.current === index ? view.ink : view.dark ? "#73FFFFFF" : "#5914151A"
                Behavior on width { NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
                MouseArea {
                    anchors.fill: parent
                    anchors.margins: -4
                    cursorShape: Qt.PointingHandCursor
                    onClicked: view.show(index)
                }
            }
        }
    }
}
