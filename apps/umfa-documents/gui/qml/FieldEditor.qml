import QtQuick

// The form's field being filled in, laid over its place on the page. The page
// itself shows what every other field holds. `window` is main.qml's
FocusScope {
    id: editor
    // The Pages this lies on
    property var scroller
    property var field: null
    property int page: 0
    // The list of a drop-down or list box, and where its keys are
    property bool listed: false
    property int pointed: 0
    // What the writing was when it was opened or last sent
    property string was: ""

    readonly property string kind: field ? field.kind : ""
    readonly property bool choosing: kind === "drop" || kind === "list"
    readonly property bool typing: kind === "line" || kind === "password" || (kind === "drop" && field.typed)
    readonly property bool boxed: kind === "tick" || kind === "radio"
    readonly property var paper: field && scroller.sizes[page] ? scroller.sizes[page] : [1, 1]
    readonly property real paperWidth: Math.round(paper[0] * scroller.scale_)
    readonly property real paperHeight: Math.round(paper[1] * scroller.scale_)
    readonly property real letters: Math.max(11, Math.min(height * 0.65, 11 * scroller.scale_))

    visible: field !== null
    x: field ? Math.round((scroller.contentWidth - paperWidth) / 2) + field.at[0] * paperWidth : 0
    y: field ? (scroller.tops[page] || 0) + field.at[1] * paperHeight : 0
    width: field ? Math.max(field.at[2] * paperWidth, typing || kind === "lines" ? 60 : 8) : 0
    height: field ? Math.max(field.at[3] * paperHeight, typing || kind === "lines" ? 22 : 8) : 0

    function open(onPage, what) {
        commit()
        page = onPage
        field = what
        line.text = typing ? what.text : ""
        many.text = what.kind === "lines" ? what.text : ""
        was = written()
        listed = choosing
        pointed = what.chosen.length ? what.chosen[0] : 0
        const into = what.kind === "lines" ? many : typing ? line : box
        into.forceActiveFocus()
        if (into === line) line.cursorPosition = line.length
        if (into === many) many.cursorPosition = many.length
        if (choosing) options.positionViewAtIndex(pointed, ListView.Contain)
    }
    // A click puts the cursor where it was, so that nothing typed is lost;
    // coming by Tab, the whole of it is selected
    function cursorAt(x, y) {
        if (typing) line.cursorPosition = line.positionAt(x - line.x, line.height / 2)
        else if (kind === "lines") many.cursorPosition = many.positionAt(x - tall.x, y - tall.y)
    }
    function selectAll() { if (typing) line.selectAll() }
    function written() { return kind === "lines" ? many.text : line.text }
    // Sends what was typed, if it is new. True if it was sent
    function commit() {
        if (!field || !(typing || kind === "lines")) return false
        const words = written()
        if (words === was) return false
        was = words
        send({ text: words }, { text: words })
        return true
    }
    function send(what, now) {
        window.fill(page, field.id, what, now)
        field = Object.assign({}, field, now)
    }
    function close() {
        commit()
        field = null
    }
    // Forgotten, with nothing sent
    function drop() { field = null }
    function leave() { close(); scroller.forceActiveFocus() }
    function step(forward) { commit(); window.nextField(page, field.id, forward) }
    function toggle() {
        if (kind === "radio" && field.on) return
        send({ on: !field.on }, { on: !field.on })
    }
    function choose(i) {
        if (field.several) {
            const chosen = field.chosen.includes(i) ? field.chosen.filter(c => c !== i) : field.chosen.concat([i]).sort((a, b) => a - b)
            send({ choose: chosen }, { chosen: chosen })
            return
        }
        if (field.typed) was = line.text = field.options[i]
        send({ choose: [i] }, { chosen: [i], text: field.options[i] })
        listed = false
    }
    function point(by) {
        if (!listed) { listed = true; return }
        pointed = Math.max(0, Math.min(field.options.length - 1, pointed + by))
        options.positionViewAtIndex(pointed, ListView.Contain)
    }

    // Looked at a moment later: the focus may only be passing from one part of
    // this to another
    onActiveFocusChanged: if (!activeFocus) Qt.callLater(gone)
    function gone() { if (!activeFocus && field && window.active) close() }

    // Keys a field does not use itself must not turn the pages
    Keys.onPressed: event => {
        if (!field) return
        if (event.key === Qt.Key_Tab || event.key === Qt.Key_Backtab) step(event.key === Qt.Key_Tab && !(event.modifiers & Qt.ShiftModifier))
        else if (event.key === Qt.Key_Escape) listed ? listed = false : leave()
        else if (choosing && event.key === Qt.Key_Down) point(1)
        else if (choosing && event.key === Qt.Key_Up) point(-1)
        else if (choosing && (event.key === Qt.Key_Space || event.key === Qt.Key_Return || event.key === Qt.Key_Enter)) {
            if (listed && !(typing && line.text !== field.text)) choose(pointed)
            else if (typing) leave()
            else listed = true
        } else if (boxed && event.key === Qt.Key_Space) toggle()
        else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) leave()
        event.accepted = true
    }

    // Ticks and lists, which have nothing to type in
    Item { id: box; anchors.fill: parent; focus: true }
    Rectangle {
        visible: !editor.typing && editor.kind !== "lines"
        anchors { fill: parent; margins: -3 }
        radius: editor.kind === "radio" ? width / 2 : 3
        color: "transparent"
        border.width: 2
        border.color: "#14151A"
    }
    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        enabled: editor.boxed || (editor.choosing && !editor.typing)
        onClicked: editor.boxed ? editor.toggle() : editor.listed = !editor.listed
    }

    // Writing
    Rectangle {
        visible: editor.typing || editor.kind === "lines"
        anchors.fill: parent
        color: "#FFFFFF"
        border.width: 2
        border.color: "#14151A"
    }
    TextInput {
        id: line
        visible: editor.typing
        anchors { fill: parent; leftMargin: 4; rightMargin: 4 }
        verticalAlignment: TextInput.AlignVCenter
        clip: true
        color: "#14151A"
        font.family: "Inter"; font.pixelSize: editor.letters
        echoMode: editor.kind === "password" ? TextInput.Password : TextInput.Normal
        maximumLength: editor.field && editor.field.most > 0 ? editor.field.most : 32767
        selectByMouse: true
        activeFocusOnTab: false
        Accessible.name: editor.field ? editor.field.label : ""
        TapHandler { onTapped: if (editor.choosing) editor.listed = true }
    }
    Flickable {
        id: tall
        visible: editor.kind === "lines"
        anchors { fill: parent; margins: 3 }
        clip: true
        contentWidth: width
        contentHeight: many.height
        boundsBehavior: Flickable.StopAtBounds
        TextEdit {
            id: many
            width: tall.width
            height: Math.max(implicitHeight, tall.height)
            wrapMode: TextEdit.Wrap
            color: "#14151A"
            font.family: "Inter"; font.pixelSize: Math.max(11, 10 * editor.scroller.scale_)
            selectByMouse: true
            Accessible.name: editor.field ? editor.field.label : ""
            // Here Enter is a new line, and Tab is not written
            Keys.onReturnPressed: event => event.accepted = false
            Keys.onEnterPressed: event => event.accepted = false
            Keys.onTabPressed: editor.step(true)
            Keys.onBacktabPressed: editor.step(false)
            Keys.onEscapePressed: editor.leave()
            onTextChanged: {
                const most = editor.field ? editor.field.most : 0
                if (most > 0 && length > most) remove(most, length)
            }
            onCursorRectangleChanged: {
                const c = cursorRectangle
                if (c.y < tall.contentY) tall.contentY = c.y
                else if (c.y + c.height > tall.contentY + tall.height) tall.contentY = c.y + c.height - tall.height
            }
        }
    }

    // The choices
    Rectangle {
        id: list
        visible: editor.choosing && editor.listed
        readonly property real tallest: visible ? Math.min(editor.field.options.length, 7) * 30 + 8 : 0
        // Above the field where there is no room under it
        y: editor.y + editor.height + tallest + 6 > editor.scroller.contentY + editor.scroller.height && editor.y - tallest - 6 > editor.scroller.contentY ? -tallest - 4 : editor.height + 4
        width: Math.max(editor.width, 200)
        height: tallest
        radius: 10
        color: window.card
        border.color: window.line
        MouseArea { anchors.fill: parent }
        ListView {
            id: options
            anchors { fill: parent; margins: 4 }
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: editor.choosing ? editor.field.options : []
            delegate: Rectangle {
                id: option
                required property int index
                required property string modelData
                readonly property bool chosen: editor.field !== null && (editor.field.chosen || []).includes(index)
                width: ListView.view.width
                height: 30
                radius: 6
                color: over.containsMouse || editor.pointed === index ? window.tonal : "transparent"
                Txt {
                    x: 8
                    width: parent.width - 34
                    anchors.verticalCenter: parent.verticalCenter
                    text: option.modelData
                    font.weight: option.chosen ? Font.DemiBold : Font.Normal
                }
                Txt { visible: option.chosen; anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter } text: "✓" }
                Accessible.role: Accessible.ListItem
                Accessible.name: modelData
                MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: editor.choose(option.index) }
            }
        }
    }
}
