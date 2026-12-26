import QtQuick

// Cutting and putting right. The original is never written over: what is made is
// saved as a copy beside it.
FocusScope {
    id: editor

    // `shape` is the frame's width over height in the photo's own dots, 0 if free
    readonly property var untouched: ({ turn: 0, mirror: false, crop: [0, 0, 1, 1], shape: 0, light: 0, contrast: 0, colour: 0, warmth: 0, sharpness: 0 })
    property var edit: untouched
    property var past: []
    property var future: []
    readonly property bool changed: JSON.stringify(Object.assign({}, edit, { shape: 0 })) !== JSON.stringify(untouched)
    readonly property bool portrait: shown.high > shown.wide
    property bool sure: false
    onEditChanged: sure = false

    function set(what) { edit = Object.assign({}, edit, what) }
    function remember() { past = past.concat([edit]); future = [] }
    // Nothing came of it
    function settle() { if (past.length && JSON.stringify(past[past.length - 1]) === JSON.stringify(edit)) past = past.slice(0, -1) }
    function undo() {
        if (!past.length) return
        future = [edit].concat(future)
        edit = past[past.length - 1]
        past = past.slice(0, -1)
    }
    function redo() {
        if (!future.length) return
        past = past.concat([edit])
        edit = future[0]
        future = future.slice(1)
    }
    function turnIt() {
        remember()
        const c = edit.crop
        // Seen in a mirror, the other way round
        set({ turn: (edit.turn + (edit.mirror ? 3 : 1)) % 4, crop: [1 - c[1] - c[3], c[0], c[3], c[2]], shape: edit.shape ? 1 / edit.shape : 0 })
    }
    function mirrorIt() {
        remember()
        const c = edit.crop
        set({ mirror: !edit.mirror, crop: [1 - c[0] - c[2], c[1], c[2], c[3]] })
    }
    // The largest frame of that shape, in the middle
    function choose(shape) {
        remember()
        if (shape === 0) set({ shape: 0 })
        else {
            const s = portrait && shape !== 1 ? 1 / shape : shape
            const whole = shown.wide / shown.high
            const w = Math.min(1, s / whole), h = Math.min(1, whole / s)
            set({ shape: s, crop: [(1 - w) / 2, (1 - h) / 2, w, h] })
        }
        settle()
    }
    function leave() {
        if (app.saving) return
        if (changed && !sure) { sure = true; return }
        app.editing = false
    }
    function save() {
        if (!changed || app.saving) return
        app.save(JSON.stringify(edit))
    }

    Shortcut { sequence: "Ctrl+Z"; enabled: !app.saving; onActivated: editor.undo() }
    Shortcut { sequences: ["Ctrl+Shift+Z", "Ctrl+Y"]; enabled: !app.saving; onActivated: editor.redo() }
    Shortcut { sequence: "Ctrl+S"; onActivated: editor.save() }

    Item {
        id: stage
        anchors.fill: parent
        Rectangle { anchors.fill: parent; color: app.dark ? "#0B0D11" : "#E4E6EB" }
        Image {
            anchors.fill: parent
            source: picture.source
            sourceSize: Qt.size(24, 24)
            fillMode: Image.PreserveAspectCrop
            autoTransform: true
            asynchronous: true
            opacity: 0.35
        }
        Item {
            id: area
            x: 24; y: 70
            width: parent.width - 322; height: parent.height - 94

            Image {
                id: picture
                // 1600 is `SHOWN` in core/src/edit.rs
                readonly property int most: app.photo ? Math.min(1600, Math.max(app.photo.size[0], app.photo.size[1]) || 1600) : 1600
                source: app.photo ? app.photo.url : ""
                sourceSize: Qt.size(most, most)
                autoTransform: true
                asynchronous: true
                visible: false
            }
            Item {
                id: shown
                readonly property bool sideways: editor.edit.turn % 2 === 1
                readonly property real wide: Math.max(1, sideways ? picture.implicitHeight : picture.implicitWidth)
                readonly property real high: Math.max(1, sideways ? picture.implicitWidth : picture.implicitHeight)
                readonly property real k: Math.min(area.width / wide, area.height / high)
                width: wide * k; height: high * k
                anchors.centerIn: parent
                visible: picture.status === Image.Ready

                Item {
                    anchors.fill: parent
                    transform: Scale { origin.x: shown.width / 2; xScale: editor.edit.mirror ? -1 : 1 }
                    Item {
                        anchors.centerIn: parent
                        width: picture.implicitWidth * shown.k; height: picture.implicitHeight * shown.k
                        rotation: editor.edit.turn * 90
                        ShaderEffect {
                            id: toned
                            anchors.fill: parent
                            visible: GraphicsInfo.api !== GraphicsInfo.Software && status !== ShaderEffect.Error
                            property var source: picture
                            property real light: editor.edit.light / 100
                            property real contrast: editor.edit.contrast / 100
                            property real colour: editor.edit.colour / 100
                            property real warmth: editor.edit.warmth / 100
                            property real sharpness: editor.edit.sharpness / 100
                            property size texel: Qt.size(1 / Math.max(1, picture.implicitWidth), 1 / Math.max(1, picture.implicitHeight))
                            fragmentShader: "qrc:/umfa/photos/adjust.frag.qsb"
                        }
                        // Without real graphics the sliders cannot be shown, only saved
                        Image { anchors.fill: parent; visible: !toned.visible; source: visible ? picture.source : ""; sourceSize: picture.sourceSize; autoTransform: true }
                    }
                }

                // What will be kept; the rest is dimmed
                Item {
                    id: frame
                    x: editor.edit.crop[0] * shown.width; y: editor.edit.crop[1] * shown.height
                    width: editor.edit.crop[2] * shown.width; height: editor.edit.crop[3] * shown.height
                    Rectangle { x: -frame.x; y: -frame.y; width: shown.width; height: frame.y; color: "#99000000" }
                    Rectangle { x: -frame.x; y: frame.height; width: shown.width; height: shown.height - frame.y - frame.height; color: "#99000000" }
                    Rectangle { x: -frame.x; width: frame.x; height: frame.height; color: "#99000000" }
                    Rectangle { x: frame.width; width: shown.width - frame.x - frame.width; height: frame.height; color: "#99000000" }
                    Rectangle { anchors.fill: parent; color: "transparent"; border.color: "#FFFFFF"; border.width: 1 }
                    Repeater {
                        model: 2
                        delegate: Item {
                            required property int index
                            anchors.fill: parent
                            Rectangle { x: parent.width * (parent.index + 1) / 3; width: 1; height: parent.height; color: "#66FFFFFF" }
                            Rectangle { y: parent.height * (parent.index + 1) / 3; height: 1; width: parent.width; color: "#66FFFFFF" }
                        }
                    }
                    Repeater {
                        model: [[0, 0], [1, 0], [0, 1], [1, 1]]
                        delegate: Item {
                            required property var modelData
                            x: modelData[0] * frame.width; y: modelData[1] * frame.height
                            Rectangle { x: parent.modelData[0] ? -20 : -3; y: parent.modelData[1] ? -1 : -3; width: 23; height: 4; radius: 2; color: "#FFFFFF" }
                            Rectangle { x: parent.modelData[0] ? -1 : -3; y: parent.modelData[1] ? -20 : -3; width: 4; height: 23; radius: 2; color: "#FFFFFF" }
                        }
                    }
                }

                // Corners are dragged to cut, the middle to move the frame
                MouseArea {
                    anchors.fill: parent
                    anchors.margins: -16
                    hoverEnabled: true
                    preventStealing: true
                    property string held: ""
                    property var was
                    property point from
                    property int ix: 0
                    property int iy: 0
                    function under(p) {
                        const c = editor.edit.crop
                        for (let j = 0; j < 2; j++)
                            for (let i = 0; i < 2; i++)
                                if (Math.abs(p.x - (c[0] + i * c[2]) * shown.width) < 24 && Math.abs(p.y - (c[1] + j * c[3]) * shown.height) < 24)
                                    return { what: "corner", i: i, j: j }
                        const x = p.x / shown.width, y = p.y / shown.height
                        return { what: x > c[0] && x < c[0] + c[2] && y > c[1] && y < c[1] + c[3] ? "move" : "" }
                    }
                    cursorShape: {
                        const at = under(mapToItem(shown, mouseX, mouseY))
                        const what = held || at.what
                        if (what === "move") return Qt.SizeAllCursor
                        if (what !== "corner") return Qt.ArrowCursor
                        return (held ? ix === iy : at.i === at.j) ? Qt.SizeFDiagCursor : Qt.SizeBDiagCursor
                    }
                    onPressed: mouse => {
                        const p = mapToItem(shown, mouse.x, mouse.y)
                        const at = under(p)
                        held = at.what
                        if (!held) return
                        ix = at.i || 0
                        iy = at.j || 0
                        was = editor.edit.crop
                        from = p
                        editor.remember()
                    }
                    onPositionChanged: mouse => {
                        if (!pressed || !held) return
                        const p = mapToItem(shown, mouse.x, mouse.y)
                        const dx = (p.x - from.x) / shown.width, dy = (p.y - from.y) / shown.height
                        const limit = (v, low, high) => Math.max(low, Math.min(high, v))
                        if (held === "move") {
                            editor.set({ crop: [limit(was[0] + dx, 0, 1 - was[2]), limit(was[1] + dy, 0, 1 - was[3]), was[2], was[3]] })
                            return
                        }
                        // The corner across stays put
                        const ax = was[0] + (1 - ix) * was[2], ay = was[1] + (1 - iy) * was[3]
                        const roomX = ix ? 1 - ax : ax, roomY = iy ? 1 - ay : ay
                        let w = limit((ix ? 1 : -1) * (was[0] + ix * was[2] + dx - ax), 0.05, roomX)
                        let h = limit((iy ? 1 : -1) * (was[1] + iy * was[3] + dy - ay), 0.05, roomY)
                        if (editor.edit.shape) {
                            const per = shown.wide / (editor.edit.shape * shown.high)
                            w = Math.min(Math.max(w, h / per), roomX, roomY / per)
                            h = w * per
                        }
                        editor.set({ crop: [ix ? ax : ax - w, iy ? ay : ay - h, w, h] })
                    }
                    onReleased: { if (held) editor.settle(); held = "" }
                }
            }
            Txt {
                anchors.centerIn: parent
                visible: picture.status === Image.Error
                text: "This photo cannot be edited on this computer."
                color: app.muted
            }
        }
    }

    Glass { behind: stage; x: 24; y: 16; width: 76; height: 40 }
    Row {
        x: 28; y: 20; spacing: 4
        Tool { icon: "undo"; name: "Undo"; enabled: editor.past.length > 0 && !app.saving; onClicked: editor.undo() }
        Tool { icon: "redo"; name: "Redo"; enabled: editor.future.length > 0 && !app.saving; onClicked: editor.redo() }
    }
    Txt { x: 112; width: parent.width - 322 - 176; y: 27; horizontalAlignment: Text.AlignHCenter; text: app.photo ? app.photo.name : ""; font.weight: Font.DemiBold }

    Glass {
        id: side
        behind: stage
        x: parent.width - width - 14; y: 14
        width: 260; height: parent.height - 28
        corner: 20
        thicken: 0.14
    }
    Flickable {
        x: side.x + 14; y: side.y + 14
        width: 232; height: side.height - 100
        contentHeight: controls.height + 8
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        enabled: picture.status === Image.Ready && !app.saving
        Column {
            id: controls
            x: 4; y: 4; width: 224; spacing: 12
            Txt { text: "Crop"; font.pixelSize: 15; font.weight: Font.DemiBold }
            Row {
                width: parent.width; spacing: 4
                Repeater {
                    model: [["Free", "Free", 0], ["Square", "Square", 1], ["4:3", "3:4", 4 / 3], ["16:9", "9:16", 16 / 9]]
                    delegate: Item {
                        id: chip
                        required property var modelData
                        readonly property real shape: editor.edit.shape
                        readonly property bool on: modelData[2] === 0 ? shape === 0
                            : Math.abs(shape - modelData[2]) < 0.001 || Math.abs(shape - 1 / modelData[2]) < 0.001
                        width: word.implicitWidth + 22; height: 28
                        activeFocusOnTab: true
                        Accessible.role: Accessible.RadioButton
                        Accessible.name: word.text
                        Accessible.checked: on
                        Keys.onSpacePressed: editor.choose(modelData[2])
                        Rectangle {
                            anchors.fill: parent; radius: 14
                            visible: chip.on || chip.activeFocus
                            border.width: chip.activeFocus ? 2 : 0
                            border.color: app.ink
                            gradient: Gradient {
                                GradientStop { position: 0; color: app.dark ? "#59FFFFFF" : "#FFFFFFFF" }
                                GradientStop { position: 0.5; color: app.dark ? "#24FFFFFF" : "#1F14151A" }
                                GradientStop { position: 1; color: app.dark ? "#40FFFFFF" : "#2614151A" }
                            }
                        }
                        Txt { id: word; anchors.centerIn: parent; text: chip.modelData[editor.portrait ? 1 : 0]; font.pixelSize: 12 }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: editor.choose(chip.modelData[2]) }
                    }
                }
            }
            Row {
                spacing: 8
                Button { text: "Turn"; implicitWidth: 108; onClicked: editor.turnIt() }
                Button { text: "Mirror"; implicitWidth: 108; onClicked: editor.mirrorIt() }
            }
            Item { width: 1; height: 2 }
            Txt { text: "Adjust"; font.pixelSize: 15; font.weight: Font.DemiBold }
            Repeater {
                model: [["Light", "light"], ["Contrast", "contrast"], ["Colour", "colour"], ["Warmth", "warmth"], ["Sharpness", "sharpness"]]
                delegate: Slide {
                    required property var modelData
                    name: modelData[0]
                    value: editor.edit[modelData[1]]
                    onBegan: editor.remember()
                    onMoved: to => { const what = {}; what[modelData[1]] = to; editor.set(what) }
                    onEnded: editor.settle()
                }
            }
        }
    }
    Column {
        x: side.x + 18; y: side.y + side.height - height - 16; width: 224; spacing: 8
        Txt { width: parent.width; text: "Your original photo is kept."; font.pixelSize: 12; opacity: 0.7; horizontalAlignment: Text.AlignHCenter }
        Row {
            spacing: 8
            Button { text: editor.sure ? "Discard?" : "Cancel"; implicitWidth: 88; enabled: !app.saving; onClicked: editor.leave() }
            Button { text: app.saving ? "Saving…" : "Save a copy"; main: true; implicitWidth: 128; enabled: editor.changed && !app.saving && picture.status === Image.Ready; onClicked: editor.save() }
        }
    }
}
