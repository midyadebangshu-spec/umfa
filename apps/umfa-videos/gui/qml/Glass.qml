import QtQuick

// A pane of the deck's glass over the picture. It must lie directly in the window,
// as the picture does, so that both count from the same corner. Where the effect
// cannot run it is a dark tint.
Item {
    id: pane
    property real corner: 0      // 0 makes a capsule
    property real thicken: 0.06  // more cover, under much lettering

    Rectangle {
        anchors.fill: parent
        radius: pane.corner > 0 ? pane.corner : height / 2
        visible: !(glass.item && glass.item.active)
        color: "#D916181D"
        border.color: "#33FFFFFF"
    }
    readonly property Item effect: glass.item
    Loader {
        id: glass
        anchors.fill: parent
        Component.onCompleted: setSource(window.glassSource, { source: window.picture, bright: true })
        onLoaded: {
            item.corner = Qt.binding(() => pane.corner)
            item.thicken = Qt.binding(() => pane.thicken)
            item.area = Qt.binding(() => Qt.rect(pane.x, pane.y, pane.width, pane.height))
        }
    }
}
