import QtQuick

// A pane of the deck's glass over the picture, as Umfa Videos does it. It must lie
// directly in the screen, as the picture does, so that both count from the same
// corner. Where the effect cannot run, or on the Lite level, it is a plain tint.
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
        border.color: app.dark ? "#33FFFFFF" : "#1F14151A"
    }
    Loader {
        id: glass
        anchors.fill: parent
        Component.onCompleted: if (app.glassSource.toString() !== "") setSource(app.glassSource, { source: pane.behind, bright: true })
        onLoaded: {
            item.light = Qt.binding(() => !app.dark)
            item.corner = Qt.binding(() => pane.corner)
            item.thicken = Qt.binding(() => pane.thicken)
            item.area = Qt.binding(() => Qt.rect(pane.x, pane.y, pane.width, pane.height))
        }
    }
    // Nothing beneath the pane is pressed through it
    MouseArea { anchors.fill: parent; onWheel: event => event.accepted = true }
}
