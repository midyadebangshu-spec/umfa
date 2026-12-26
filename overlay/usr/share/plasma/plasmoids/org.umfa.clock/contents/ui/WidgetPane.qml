// The pane a desktop widget stands on: the deck's glass, or a solid pane where
// that cannot be drawn. Used by the clock and the calendar. Plain QtQuick, so
// that the preview on any PC runs the same code as Plasma.
import QtQuick
import "../../../org.umfa.deckglass/contents/ui" as Deck

Item {
    id: pane
    property bool dark: true
    property url wallpaper
    property size screenSize
    property point origin      // where this pane lies on the screen
    readonly property int corner: 18
    readonly property color ink: dark ? "#F6F7FA" : "#14151A"
    readonly property color muted: dark ? "#C3C9D3" : "#4A505C"

    Deck.DeckGlass {
        id: glass
        anchors.fill: parent
        corner: pane.corner
        frost: 12
        // Much lettering, and little yellow wanted: more cover than the deck's,
        // or the wallpaper colours the pane and today's mark is lost on it
        thicken: pane.dark ? 0.14 : 0.36
        light: !pane.dark
        wallpaper: pane.wallpaper
        screenSize: pane.screenSize
        origin: pane.origin
    }
    Rectangle {
        anchors.fill: parent
        visible: !glass.active
        radius: pane.corner
        color: pane.dark ? "#F0121419" : "#F2FFFFFF"
        border.width: 1
        border.color: pane.dark ? "#24FFFFFF" : "#1F14151A"
    }
}
