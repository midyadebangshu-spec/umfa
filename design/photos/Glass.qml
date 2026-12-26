import QtQuick

// A pane of the deck's glass over the picture, as Umfa Videos does it. It must lie
// directly in the screen, as the stage does, so that both count from the same
// corner. Where the effect cannot run it is a plain tint.
Item {
    id: pane
    property real corner: 0      // 0 makes a capsule
    property real thicken: 0     // more cover, under much lettering
    property Item behind: null   // what it bends

    Rectangle {
        anchors.fill: parent
        radius: pane.corner > 0 ? pane.corner : height / 2
        visible: !(glass.item && glass.item.active)
        color: app.dark ? "#D916181D" : "#E6FFFFFF"
    }
    Loader {
        id: glass
        anchors.fill: parent
        Component.onCompleted: setSource(app.glassSource, { source: pane.behind, bright: true })
        onLoaded: {
            item.light = Qt.binding(() => !app.dark)
            item.corner = Qt.binding(() => pane.corner)
            item.thicken = Qt.binding(() => pane.thicken)
            item.area = Qt.binding(() => Qt.rect(pane.x, pane.y, pane.width, pane.height))
        }
    }
}
