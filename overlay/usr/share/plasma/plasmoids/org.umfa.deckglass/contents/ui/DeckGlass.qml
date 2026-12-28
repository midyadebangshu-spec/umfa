// The same glass as on the search bar, for the panel. A panel is its own window and
// cannot see the desktop behind it, so it bends its own copy of the wallpaper.
// Plain QtQuick, so that the preview runs the same code as Plasma.
import QtQuick
import "../../../org.umfa.home/contents/ui" as Home

Item {
    id: deck
    property url wallpaper
    property size screenSize
    property point origin      // where this pane lies on the screen
    readonly property alias active: pane.active
    property alias light: pane.light
    property alias corner: pane.corner
    property alias frost: pane.frost
    property alias thicken: pane.thicken
    property alias shade: pane.shade

    // Laid out as the desktop lays out its wallpaper; drawn only through the glass
    Image {
        id: paper
        width: deck.screenSize.width
        height: deck.screenSize.height
        source: deck.wallpaper
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
        visible: false
    }
    Home.LiquidGlass {
        id: pane
        anchors.fill: parent
        source: paper.status === Image.Ready ? paper : null
        area: Qt.rect(deck.origin.x, deck.origin.y, deck.width, deck.height)
    }
}
