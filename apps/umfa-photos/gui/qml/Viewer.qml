import QtQuick

// One photo, as large as it can be, with glass controls floating over it. With the
// details open the photo moves aside, so that nothing covers it.
FocusScope {
    id: viewer
    readonly property bool side: app.details && !app.slideshow
    readonly property real room: side ? width - 276 : width
    readonly property string url: app.photo ? app.photo.url : ""
    // The photo's own longer side, where the file says. A small one is not loaded
    // larger than it is
    readonly property int longest: app.photo ? Math.max(app.photo.size[0], app.photo.size[1]) : 0
    readonly property bool moving: app.photo !== null && app.photo.name.toLowerCase().endsWith(".gif")

    property real zoom: 1
    property int turn: 0
    onUrlChanged: { zoom = 1; turn = 0; sure = false }
    function zoomBy(by) {
        // The middle stays where it is
        const before = zoom
        zoom = Math.max(1, Math.min(8, zoom * by))
        const k = zoom / before
        pan.contentX = Math.max(0, Math.min(pan.contentWidth - pan.width, (pan.contentX + pan.width / 2) * k - pan.width / 2))
        pan.contentY = Math.max(0, Math.min(pan.contentHeight - pan.height, (pan.contentY + pan.height / 2) * k - pan.height / 2))
    }
    function fit() { zoom = 1 }
    function turnIt() { turn = (turn + 1) % 4; zoom = 1 }

    // Removing the location cannot be taken back, so it is asked twice
    property bool sure: false
    onSideChanged: sure = false

    Item {
        id: stage
        anchors.fill: parent
        Rectangle { anchors.fill: parent; color: app.dark ? "#08090C" : "#F4F5F7" }
        // Behind the photo, its own colours, very soft: a tiny copy drawn large
        Image {
            anchors.fill: parent
            visible: !app.slideshow
            source: viewer.url
            sourceSize: Qt.size(24, 24)
            fillMode: Image.PreserveAspectCrop
            autoTransform: true
            asynchronous: true
            opacity: 0.4
        }
        Flickable {
            id: pan
            x: viewer.side ? 12 : 0
            width: viewer.room - x
            height: parent.height
            contentWidth: Math.max(width, shown.width)
            contentHeight: Math.max(height, shown.height)
            interactive: viewer.zoom > 1
            boundsBehavior: Flickable.StopAtBounds
            Item {
                id: shown
                readonly property bool sideways: viewer.turn % 2 === 1
                readonly property Item picture: film.item
                readonly property real wide: picture && picture.implicitWidth > 0 ? picture.implicitWidth : 4
                readonly property real high: picture && picture.implicitHeight > 0 ? picture.implicitHeight : 3
                // Never larger than it is, until asked
                readonly property real fitted: Math.min(1, pan.width / (sideways ? high : wide), pan.height / (sideways ? wide : high))
                width: (sideways ? high : wide) * fitted * viewer.zoom
                height: (sideways ? wide : high) * fitted * viewer.zoom
                x: (pan.contentWidth - width) / 2
                y: (pan.contentHeight - height) / 2
                Loader {
                    id: film
                    anchors.centerIn: parent
                    width: shown.sideways ? shown.height : shown.width
                    height: shown.sideways ? shown.width : shown.height
                    rotation: viewer.turn * 90
                    sourceComponent: viewer.moving ? gif : still
                }
                Component {
                    id: still
                    Image {
                        source: viewer.url
                        readonly property int most: viewer.longest > 0 ? Math.min(3200, viewer.longest) : 3200
                        sourceSize: Qt.size(most, most)
                        fillMode: Image.PreserveAspectFit
                        autoTransform: true
                        asynchronous: true
                        mipmap: true
                    }
                }
                Component {
                    id: gif
                    AnimatedImage { source: viewer.url; fillMode: Image.PreserveAspectFit; playing: viewer.visible }
                }
            }
        }
        MouseArea {
            anchors.fill: pan
            acceptedButtons: Qt.LeftButton
            propagateComposedEvents: true
            onPressed: mouse => { if (viewer.zoom > 1) mouse.accepted = false }
            onDoubleClicked: viewer.zoomBy(2)
            onClicked: if (app.slideshow) app.slideshow = false
            onWheel: event => viewer.zoomBy(event.angleDelta.y > 0 ? 1.15 : 1 / 1.15)
        }
        Txt {
            anchors.centerIn: pan
            visible: film.item !== null && film.item.status === Image.Error
            text: "This photo cannot be shown on this computer."
            color: app.muted
        }
    }

    // Dragging over words: the drag is measured against the photo as it is shown
    MouseArea {
        id: pick
        x: pan.x
        width: pan.width
        height: parent.height
        visible: app.picking && !app.slideshow
        cursorShape: Qt.CrossCursor
        preventStealing: true
        property point from
        property point to
        // Where a point of the screen is on the photo, as parts of it from 0 to 1
        function spot(p) {
            const at = mapToItem(shown, p.x, p.y)
            return Qt.point(Math.max(0, Math.min(1, at.x / shown.width)), Math.max(0, Math.min(1, at.y / shown.height)))
        }
        onPressed: mouse => { from = Qt.point(mouse.x, mouse.y); to = from }
        onPositionChanged: mouse => to = Qt.point(mouse.x, mouse.y)
        onReleased: {
            const a = spot(from), b = spot(to)
            const part = [Math.min(a.x, b.x), Math.min(a.y, b.y), Math.abs(a.x - b.x), Math.abs(a.y - b.y)]
            from = to
            // A click, or a drag beside the photo, reads nothing
            if (part[2] > 0.01 && part[3] > 0.01) app.readWords(part, viewer.turn)
        }
        Rectangle {
            visible: pick.pressed
            x: Math.min(pick.from.x, pick.to.x); y: Math.min(pick.from.y, pick.to.y)
            width: Math.abs(pick.from.x - pick.to.x); height: Math.abs(pick.from.y - pick.to.y)
            color: "#26FFCC00"
            border.width: 1
            border.color: app.accent
            radius: 4
        }
        Rectangle {
            visible: !pick.pressed
            anchors.horizontalCenter: parent.horizontalCenter
            y: 66
            width: hint.implicitWidth + 28; height: 32; radius: 16
            color: app.dark ? "#3A4150" : "#14151A"
            Txt { id: hint; anchors.centerIn: parent; text: "Drag over the words to copy them"; color: "#FFFFFF" }
        }
    }

    // Back to the folder
    Glass {
        behind: stage
        visible: !app.slideshow
        x: 14; y: 14
        width: back.width + 24; height: 40
    }
    Row {
        id: back
        visible: !app.slideshow
        x: 26; y: 14; height: 40; spacing: 8
        Tool { icon: "grid"; name: "All photos"; width: 24; anchors.verticalCenter: parent.verticalCenter; onClicked: app.showFolder() }
        Txt { text: app.folderName; width: Math.min(implicitWidth, viewer.width - tools.width - 190); font.weight: Font.DemiBold; anchors.verticalCenter: parent.verticalCenter }
        Txt { text: (app.current + 1) + " of " + app.photos.length; opacity: 0.65; font.pixelSize: 12; anchors.verticalCenter: parent.verticalCenter }
    }

    // What can be done with this photo
    Glass {
        behind: stage
        visible: !app.slideshow
        x: parent.width - width - 14; y: 14
        width: tools.width + 12; height: 40
    }
    Row {
        id: tools
        visible: !app.slideshow
        x: parent.width - width - 20; y: 14; height: 40; spacing: 2
        component Gap: Item { width: 11; height: 40; Rectangle { anchors.centerIn: parent; width: 1; height: 18; color: app.ink; opacity: 0.25 } }
        Tool { icon: "minus"; name: "Smaller"; enabled: viewer.zoom > 1; anchors.verticalCenter: parent.verticalCenter; onClicked: viewer.zoomBy(0.8) }
        Txt {
            text: viewer.zoom > 1.01 ? Math.round(viewer.zoom * 100) + "%" : "Fit"
            width: 36; horizontalAlignment: Text.AlignHCenter; font.pixelSize: 12; anchors.verticalCenter: parent.verticalCenter
            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: viewer.fit() }
        }
        Tool { icon: "plus"; name: "Larger"; enabled: viewer.zoom < 8; anchors.verticalCenter: parent.verticalCenter; onClicked: viewer.zoomBy(1.25) }
        Gap {}
        Tool { icon: "rotate"; name: "Turn the view"; anchors.verticalCenter: parent.verticalCenter; onClicked: viewer.turnIt() }
        Tool {
            icon: "edit"
            name: "Edit"
            enabled: app.photo !== null && app.photo.editable && film.item !== null && film.item.status === Image.Ready
            anchors.verticalCenter: parent.verticalCenter
            onClicked: app.startEdit()
        }
        Tool {
            icon: "text"
            name: "Copy text"
            lit: app.picking
            enabled: app.photo !== null && !viewer.moving && film.item !== null && film.item.status === Image.Ready
            anchors.verticalCenter: parent.verticalCenter
            onClicked: app.picking = !app.picking
        }
        Tool {
            icon: "heart"
            name: app.photo && app.photo.favourite ? "Not a favourite" : "Favourite"
            lit: app.photo !== null && app.photo.favourite
            tint: lit ? app.accent : app.ink
            anchors.verticalCenter: parent.verticalCenter
            onClicked: app.favourite()
        }
        Tool {
            icon: "phone"
            name: "Send to phone"
            lit: app.phones.length > 0
            anchors.verticalCenter: parent.verticalCenter
            // A second press puts the list of phones away
            onClicked: if (app.phones.length) app.phones = []; else app.sendToPhone("")
        }
        Tool { icon: "info"; name: "Details"; lit: app.details; anchors.verticalCenter: parent.verticalCenter; onClicked: app.details = !app.details }
        Gap {}
        Tool { icon: "bin"; name: "Move to Bin"; anchors.verticalCenter: parent.verticalCenter; onClicked: app.bin() }
    }

    // Before and after
    Glass { behind: stage; visible: previous.visible; x: 14; y: Math.round(parent.height / 2 - 20); width: 40; height: 40 }
    Tool { id: previous; visible: !app.slideshow && app.photos.length > 1; icon: "left"; x: 18; y: Math.round(parent.height / 2 - 16); onClicked: app.step(-1) }
    Glass { behind: stage; visible: previous.visible; x: viewer.room - 54; y: Math.round(parent.height / 2 - 20); width: 40; height: 40 }
    Tool { visible: previous.visible; icon: "right"; x: viewer.room - 50; y: Math.round(parent.height / 2 - 16); onClicked: app.step(1) }

    // The photos around this one. A drop of water lies under the one on show and
    // glides to the next
    Glass {
        id: strip
        behind: stage
        visible: !app.slideshow && app.photos.length > 1
        readonly property int most: Math.max(3, Math.floor((viewer.room - 100) / 60))
        width: Math.min(app.photos.length, most) * 60 + 36; height: 66
        x: Math.round((viewer.room - width) / 2); y: parent.height - height - 12
        corner: 22
    }
    ListView {
        id: row
        // Each photo's place; the one on show is kept in the middle where it can be
        readonly property int cell: 60
        readonly property real there: count * cell + 8 <= width ? -(width - count * cell) / 2
            : Math.max(-4, Math.min(count * cell + 4 - width, (app.current + 0.5) * cell - width / 2))
        visible: strip.visible
        x: strip.x + 14; y: strip.y
        width: strip.width - 28; height: strip.height
        orientation: ListView.Horizontal
        clip: true
        interactive: false
        model: app.photos.length
        contentX: there
        onThereChanged: contentX = there
        onContentWidthChanged: contentX = there
        Behavior on contentX { NumberAnimation { duration: 260 * app.motion; easing.type: Easing.OutCubic } }
        Rectangle {
            parent: row.contentItem
            x: app.current * row.cell + (row.cell - width) / 2
            y: (row.height - height) / 2
            width: 68; height: 58; radius: 17
            gradient: Gradient {
                GradientStop { position: 0; color: "#B3FFFFFF" }
                GradientStop { position: 0.45; color: "#47FFFFFF" }
                GradientStop { position: 1; color: "#80FFFFFF" }
            }
            Behavior on x { NumberAnimation { duration: 260 * app.motion; easing.type: Easing.OutBack } }
        }
        delegate: Item {
            required property int index
            readonly property bool here: index === app.current
            width: row.cell; height: row.height
            z: 1
            Thumb {
                anchors.centerIn: parent
                width: parent.here ? 60 : 52; height: parent.here ? 50 : 40
                corner: parent.here ? 12 : 8
                source: app.photos[parent.index] ? app.photos[parent.index].url : ""
            }
            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: app.current = parent.index
                onWheel: event => app.step(event.angleDelta.y > 0 ? -1 : 1)
            }
        }
    }

    // The details
    Glass {
        visible: viewer.side
        behind: stage
        x: parent.width - width - 14; y: 66
        width: 250; height: parent.height - 66 - 14
        corner: 20
        thicken: 0.14
    }
    Flickable {
        visible: viewer.side
        x: parent.width - 248; y: 72
        width: 218; height: parent.height - 92
        contentHeight: told.height + 24
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        Column {
            id: told
            readonly property var facts: app.facts || ({})
            readonly property bool jpeg: app.photo !== null && /\.jpe?g$/i.test(app.photo.name)
            y: 12; width: parent.width; spacing: 14
            Column {
                width: parent.width; spacing: 3
                Txt { width: parent.width; text: app.photo ? app.photo.name : ""; font.pixelSize: 15; font.weight: Font.DemiBold; wrapMode: Text.WrapAnywhere; maximumLineCount: 2 }
                Txt {
                    readonly property var at: told.facts.when
                    text: at ? Qt.formatDateTime(new Date(at[0], at[1] - 1, at[2], at[3], at[4]), "d MMMM yyyy, hh:mm") : ""
                    font.pixelSize: 12; opacity: 0.7
                }
            }
            Column {
                width: parent.width; spacing: 9
                Repeater {
                    model: [["Size", told.facts.width ? told.facts.width + " × " + told.facts.height : ""], ["File", told.facts.file],
                            ["Camera", told.facts.camera], ["Settings", told.facts.settings], ["Folder", told.facts.folder]].filter(row => row[1])
                    delegate: Item {
                        required property var modelData
                        width: 218; height: Math.max(18, value.height)
                        Txt { text: parent.modelData[0]; opacity: 0.65; font.pixelSize: 12 }
                        Txt { id: value; x: 66; width: parent.width - x; horizontalAlignment: Text.AlignRight; text: parent.modelData[1]; font.pixelSize: 12; wrapMode: Text.WrapAnywhere }
                    }
                }
            }
            Rectangle { width: parent.width; height: 1; color: app.ink; opacity: 0.18; visible: told.facts.located === true }
            Column {
                visible: told.facts.located === true
                width: parent.width; spacing: 8
                Txt { width: parent.width; text: "This photo says where it was taken"; font.weight: Font.DemiBold; font.pixelSize: 12; wrapMode: Text.WordWrap }
                Txt { visible: text !== ""; text: told.facts.place || ""; font.pixelSize: 12; opacity: 0.7 }
                Button {
                    visible: told.jpeg
                    text: viewer.sure ? "Yes, remove it for good" : "Remove location"
                    onClicked: {
                        if (!viewer.sure) { viewer.sure = true; return }
                        viewer.sure = false
                        app.removeLocation()
                    }
                }
                Txt { visible: !told.jpeg; width: parent.width; wrapMode: Text.WordWrap; font.pixelSize: 12; opacity: 0.7; text: "To take it out, use Remove Metadata in Files." }
            }
            Rectangle { width: parent.width; height: 1; color: app.ink; opacity: 0.18 }
            Column {
                spacing: 8
                Button { text: "Use as wallpaper"; width: 160; onClicked: app.wallpaper() }
                Button { text: "Print"; width: 160; onClicked: app.print_photo() }
            }
        }
    }

    // Which phone, when more than one is connected
    Glass {
        visible: choose.visible
        behind: stage
        x: choose.x - 10; y: choose.y - 10
        width: choose.width + 20; height: choose.height + 20
        corner: 16
        thicken: 0.14
    }
    Column {
        id: choose
        visible: !app.slideshow && app.phones.length > 0
        x: parent.width - width - 24; y: 72
        width: 200; spacing: 8
        Repeater {
            model: app.phones
            delegate: Button {
                required property var modelData
                text: modelData.name
                width: 200
                onClicked: app.sendToPhone(modelData.id)
            }
        }
    }
}
