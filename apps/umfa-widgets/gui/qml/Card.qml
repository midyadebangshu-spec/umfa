import QtQuick

// One widget: how it looks, its name, its sizes and the button that adds it.
// `window` is main.qml's
Rectangle {
    id: card
    property var widget
    property int size: Math.max(0, widget.sizes.findIndex(s => s.name === "M"))
    property bool current: false   // under the pointer or the keyboard
    property bool added: false
    signal add(int size)
    signal pointed()

    height: 268
    radius: 14
    color: window.card
    border.width: 1
    border.color: current ? window.muted : window.edge
    activeFocusOnTab: true
    onActiveFocusChanged: if (activeFocus) pointed()
    Keys.onReturnPressed: add(size)
    Keys.onEnterPressed: add(size)
    Keys.onLeftPressed: size = Math.max(0, size - 1)
    Keys.onRightPressed: size = Math.min(widget.sizes.length - 1, size + 1)
    Accessible.role: Accessible.ListItem
    Accessible.name: widget.title + ", " + widget.about

    HoverHandler { onHoveredChanged: if (hovered) card.pointed() }

    // The widget itself, drawn by its own screen and shrunk to fit
    Rectangle {
        id: stage
        x: 10; y: 10
        width: parent.width - 20
        height: 150
        radius: 10
        color: window.paper
        clip: true
        readonly property var shape: card.widget.sizes[card.size]

        Loader {
            id: drawn
            anchors.centerIn: parent
            // A wide one is drawn narrower, so that it can still be read
            width: Math.min(stage.shape.width, stage.width + 24)
            height: stage.shape.height
            scale: Math.min(1, (stage.width - 16) / width, (stage.height - 16) / height)
            enabled: false   // only to look at
            source: card.widget.view
            onLoaded: {
                item.dark = Qt.binding(() => window.night)
                if (item.now !== undefined) item.now = Qt.binding(() => window.now)
            }
        }
        Txt { anchors.centerIn: parent; visible: drawn.status === Loader.Error; text: "No preview"; color: window.muted }

        // Dragged to the home screen, the way Plasma's own list does it: the
        // desktop reads the widget's name from this type. It arrives in its usual size
        Item {
            id: carried
            Drag.dragType: Drag.Automatic
            Drag.supportedActions: Qt.MoveAction | Qt.LinkAction
            Drag.mimeData: ({ "text/x-plasmoidservicename": card.widget.id })
        }
        Item { id: nothing }   // what a drag moves here: the card stays put
        MouseArea {
            id: hold
            anchors.fill: parent
            cursorShape: Qt.OpenHandCursor
            drag.target: nothing
            // Set, not bound: starting a drag from a binding loops back into it
            drag.onActiveChanged: carried.Drag.active = drag.active
            preventStealing: true   // or the list takes the drag to scroll
            onPressed: stage.grabToImage(picture => carried.Drag.imageSource = picture.url)
        }
    }

    Txt { x: 14; y: 172; width: parent.width - 28; text: card.widget.title; font.pixelSize: 15; font.weight: Font.DemiBold }
    Txt { x: 14; y: 194; width: parent.width - 28; text: card.widget.about; color: window.muted; font.pixelSize: 12 }

    Row {
        x: 12
        anchors.verticalCenter: button.verticalCenter
        spacing: 4
        visible: card.widget.sizes.length > 1
        Repeater {
            model: card.widget.sizes
            Rectangle {
                required property var modelData
                required property int index
                width: 28; height: 28; radius: 14
                color: card.size === index ? window.tonal : "transparent"
                Txt {
                    anchors.centerIn: parent
                    text: parent.modelData.name
                    font.pixelSize: 12
                    font.weight: Font.DemiBold
                    color: card.size === parent.index ? window.ink : window.muted
                }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: card.size = parent.index }
            }
        }
    }

    // Yellow only on the card in hand, so that there is one yellow button
    Rectangle {
        id: button
        anchors { right: parent.right; rightMargin: 12; bottom: parent.bottom; bottomMargin: 12 }
        width: 86; height: 32; radius: 16
        color: card.current ? window.accent : window.tonal
        scale: press.pressed ? 0.97 : 1
        Txt {
            anchors.centerIn: parent
            text: card.added ? "Added" : "Add"
            font.pixelSize: 12
            font.weight: Font.DemiBold
            color: card.current ? "#14151A" : window.ink
        }
        MouseArea { id: press; anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: card.add(card.size) }
    }
}
