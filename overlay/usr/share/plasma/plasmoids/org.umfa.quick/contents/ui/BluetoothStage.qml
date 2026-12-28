// The card on its glass, growing out of the corner and back into it. Plain QtQuick,
// so that the preview on any PC runs the same code as Plasma's window does.
import QtQuick
import "../../../org.umfa.deckglass/contents/ui" as Deck

Item {
    id: stage
    property var watch
    property bool dark: true
    property real motion: 1
    property url wallpaper
    property size screenSize
    property point origin              // where this item is on the screen
    readonly property int room: 28     // round the card, for its shadow
    readonly property int gap: 12      // to the screen's edges
    signal settings()

    implicitWidth: card.implicitWidth + room + gap
    implicitHeight: card.implicitHeight + room + gap
    // 0 away, 1 out
    property real out: watch && watch.shown ? 1 : 0
    Behavior on out { NumberAnimation { duration: 320 * stage.motion; easing.type: stage.watch && stage.watch.shown ? Easing.OutBack : Easing.InCubic; easing.overshoot: 1.1 } }
    // Time since this device appeared, and since what is happening changed
    property real t: 0
    property real u: 0
    Connections {
        target: stage.watch
        function onFresh() { stage.t = 0 }
        function onModeChanged() { stage.u = 0 }
        function onShownChanged() { if (stage.watch.shown) { stage.t = 0; stage.u = 0 } }
    }
    FrameAnimation {
        running: stage.motion > 0 && !!stage.watch && stage.watch.shown
        onTriggered: { stage.t += frameTime; stage.u += frameTime }
    }

    Item {
        id: pane
        x: stage.room
        y: stage.room
        width: card.implicitWidth
        height: card.implicitHeight
        transformOrigin: Item.BottomRight
        scale: 0.55 + 0.45 * stage.out
        opacity: Math.max(0, Math.min(1, stage.out * 1.6))
        Deck.DeckGlass {
            id: glass
            anchors.fill: parent
            corner: 20
            frost: 14
            thicken: stage.dark ? 0.34 : 0.45
            light: !stage.dark
            wallpaper: stage.wallpaper
            screenSize: stage.screenSize
            origin: Qt.point(stage.origin.x + pane.x, stage.origin.y + pane.y)
        }
        // Where the glass cannot be drawn, a plain pane
        Rectangle {
            anchors.fill: parent
            visible: !glass.active
            radius: 20
            color: stage.dark ? "#F0121419" : "#F2F4F5F8"
            border.width: 1
            border.color: stage.dark ? "#24FFFFFF" : "#1F14151A"
        }
        HoverHandler { onHoveredChanged: if (stage.watch) stage.watch.hovered = hovered }
        MouseArea { anchors.fill: parent }
        BluetoothCard {
            id: card
            anchors.fill: parent
            focus: true
            Keys.onEscapePressed: stage.watch.close()
            dark: stage.dark
            motion: stage.motion
            t: stage.t
            u: stage.u
            mode: stage.watch ? stage.watch.mode : "searching"
            name: stage.watch ? stage.watch.name : ""
            kind: stage.watch ? stage.watch.kind : "other"
            battery: stage.watch ? stage.watch.battery : -1
            code: stage.watch ? stage.watch.code : ""
            typed: stage.watch ? stage.watch.typed : 0
            more: stage.watch ? stage.watch.more : 0
            adding: stage.watch ? stage.watch.adding : false
            onAct: stage.watch.act()
            onDismiss: stage.watch.close()
            onAnother: stage.watch.another()
            onSettings: stage.settings()
        }
    }
}
