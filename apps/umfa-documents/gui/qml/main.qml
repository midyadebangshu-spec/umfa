import QtQuick
import QtQuick.Window
import org.umfa.documents

// Documents: reading and printing PDF files
Window {
    id: window
    width: 900
    height: 640
    minimumWidth: 640
    minimumHeight: 420
    visible: true
    title: reading.name ? (unsaved ? "• " : "") + reading.name + " — Documents" : "Documents"
    color: paper

    Backend { id: backend; Component.onCompleted: start() }
    Timer { interval: 25; repeat: true; running: true; onTriggered: backend.poll() }

    property var reading: ({})
    property var pages: []
    property int serial: 0
    readonly property bool open_: pages.length > 0 && reading.locked !== true
    // The arrow keys move through the pages without a click first
    onOpen_Changed: if (open_) Qt.callLater(view.forceActiveFocus)

    // What has been drawn and found, by page
    property var drawn: ({})
    property var smalls: ({})
    property var links: ({})
    property var hits: ({})
    property var asked: ({})

    property string fit: "width"
    property real zoom: 1
    property bool sideShown: true
    readonly property int page: view.current

    property var selection: []
    property int selectionPage: -1
    property string selected: ""

    property bool searching: false
    property string term: ""

    // Marking
    property bool marking: false
    property string tool: ""
    readonly property bool textTool: tool === "highlight" || tool === "underline" || tool === "strike"
    property var paints: ({ highlight: "#FFD600", underline: "#E5484D", strike: "#E5484D", note: "#FFD600", draw: "#3D8BFD" })
    readonly property string paint: paints[tool] || "#FFD600"
    property var marks: ({})
    readonly property bool unsaved: reading.changed === true
    // The words selected, from where to where
    property var span: []
    property bool leaving: false
    // The fields of a form, by page
    property var fields: ({})
    signal remarked(int page)
    property int hitPage: -1
    property int hitIndex: -1
    property bool searchDone: true
    readonly property int hitCount: Object.values(hits).reduce((n, list) => n + list.length, 0)

    readonly property var look: reading.look || ({})
    readonly property bool night: look.dark !== false
    readonly property color paper: night ? "#0E1014" : "#E4E6EB"
    readonly property color card: night ? "#171A22" : "#FFFFFF"
    readonly property color edge: night ? "#12FFFFFF" : "#0F14151A"
    readonly property color line: night ? "#242935" : "#D8DBE1"
    readonly property color tonal: night ? "#242A36" : "#ECEEF2"
    readonly property color ink: night ? "#F1F3F6" : "#14151A"
    readonly property color muted: night ? "#9BA3AF" : "#5F6673"
    readonly property color accent: look.accent || "#FFCC00"
    readonly property real motion: look.motion === false ? 0 : 1

    Connections {
        target: backend
        function onStateChanged() {
            const now = JSON.parse(backend.state)
            const fresh = now.serial !== window.serial
            const another = now.file !== window.reading.file
            const news = now.told !== window.reading.told
            window.reading = now
            if (news && now.said) note.show(now.said)
            if (!fresh) return
            window.drawn = ({}); window.smalls = ({}); window.links = ({}); window.marks = ({}); window.fields = ({}); window.asked = ({})
            view.editor.drop()
            window.clearSelection()
            window.forgetHits()
            window.pages = now.locked ? [] : now.pages
            window.serial = now.serial
            if (another) {
                window.marking = false
                window.tool = ""
                window.searching = false
                window.term = ""
                view.contentX = 0
                Qt.callLater(view.go, now.start)
            } else if (window.term !== "") {
                // Turned: the places found have moved
                window.find(window.term)
            }
            Qt.callLater(view.ask)
        }
        function onDrawn(page, small, url, width, links) {
            const into = Object.assign({}, small ? window.smalls : window.drawn)
            into[page] = url
            if (small) { window.smalls = into; return }
            window.drawn = into
            const on = JSON.parse(links)
            const to = Object.assign({}, window.links)
            to[page] = on.links
            window.links = to
            const made = Object.assign({}, window.marks)
            made[page] = on.marks
            window.marks = made
            const filled = Object.assign({}, window.fields)
            filled[page] = on.fields
            window.fields = filled
        }
        // `all` when a field was filled, which may show on other pages too.
        // `page` is -1 if there is no page to go to
        function onRedrawn(page, all) {
            if (all) window.asked = ({})
            delete window.asked["p" + page]
            delete window.asked["s" + page]
            window.clearSelection()
            const made = Object.assign({}, window.marks)
            delete made[page]
            window.marks = made
            // Out of sight, old drawings are let go of; in sight, they stay
            // until the new ones are there
            const kept = Object.assign({}, window.drawn)
            for (const p of Object.keys(kept).map(Number))
                if ((all || p === page) && (p < view.first || p > view.last)) delete kept[p]
            window.drawn = kept
            if (page >= 0 && (page < view.first || page > view.last)) view.go(page)
            window.remarked(all ? -1 : page)
            Qt.callLater(view.ask)
        }
        function onFieldAt(page, field) {
            const what = JSON.parse(field)
            view.reveal(page, what.at)
            view.editor.open(page, what)
            view.editor.selectAll()
        }
        function onSaved(ok) {
            const then = save_.after
            save_.after = null
            if (ok && then) then()
        }
        function onFound(page, areas) {
            const list = JSON.parse(areas)
            if (!list.length || window.term === "") return
            const all = Object.assign({}, window.hits)
            all[page] = list
            window.hits = all
            // Shows the first from where one is reading
            if (window.hitPage < 0 && page >= window.page) window.showHit(page, 0)
        }
        function onSearched() {
            window.searchDone = true
            if (window.hitPage < 0 && window.hitCount) window.step(1)
        }
        function onSelected(page, areas, text) {
            window.selectionPage = page
            window.selection = JSON.parse(areas)
            window.selected = text
        }
        function onPrinters(list) { print_.prepare(JSON.parse(list)) }
    }

    // Each page is asked for once at each size
    function want(page, width, small) {
        const key = (small ? "s" : "p") + page
        if (asked[key] === width) return
        // Put last, so that the list is in the order asked
        delete asked[key]
        asked[key] = width
        // A page let go of to save room has to be asked for again: fewer are
        // remembered here than the engine keeps
        const kept = Object.keys(asked).filter(k => k[0] === key[0])
        const most = small ? 200 : 10
        if (kept.length > most) for (const old of kept.slice(0, kept.length - most)) delete asked[old]
        backend.want(page, width, small)
    }
    // Filling in. `now` is what the field holds from here on, put in at once
    // so that a second click reads it right
    function fill(page, id, what, now) {
        const list = (fields[page] || []).map(f => f.id === id ? Object.assign({}, f, now) : f)
        const all = Object.assign({}, fields)
        all[page] = list
        fields = all
        backend.fill(page, id, JSON.stringify(what))
    }
    function nextField(page, id, forward) { backend.tab(page, id, forward) }
    // What is half typed goes in before anything is done with the file.
    // True if there was something
    function commitField() { return view.editor.commit() }

    // Unsaved changes are asked about before the file is left
    function open(file) {
        if (commitField() || unsaved) save_.ask(() => backend.open(file))
        else backend.open(file)
    }
    function unlock(password) { backend.unlock(password) }
    function choose() { dialog.active = false; dialog.active = true }
    function turn() { if (open_) { view.editor.close(); backend.turn() } }
    function select(page, x1, y1, x2, y2) { span = [page, x1, y1, x2, y2]; backend.select(page, x1, y1, x2, y2) }
    function clearSelection() { selection = []; selectionPage = -1; selected = ""; span = [] }

    function startMarking() {
        if (!open_) return
        view.editor.close()
        marking = !marking
        tool = marking ? "highlight" : ""
    }
    // A pen is picked up, or put down. Words already selected are marked at once
    function pick(which) {
        view.editor.close()
        const words = span.length && selected !== "" && (which === "highlight" || which === "underline" || which === "strike")
        tool = !words && tool === which ? "" : which
        if (words) markText(span[0], span[1], span[2], span[3], span[4])
    }
    function colour(value) {
        const all = Object.assign({}, paints)
        all[tool] = value
        paints = all
    }
    function markText(page, x1, y1, x2, y2) { backend.mark(page, tool, x1, y1, x2, y2, paint); span = [] }
    function draw(page, points) { backend.draw(page, JSON.stringify(points), paint) }
    function newNote(page, x, y) { note_.ask(page, x, y) }
    function editNote(page, mark) { note_.edit(page, mark) }
    function addNote(page, x, y, words) { backend.note(page, x, y, words, paints.note) }
    function reword(page, number, words) { backend.reword(page, number, words) }
    function erase(page, number) { backend.erase(page, number) }
    function undo() {
        const sent = commitField()
        view.editor.drop()
        if (sent || unsaved) backend.undo()
    }
    function save() {
        if (!commitField() && !unsaved) return
        if (reading.askWhere) save_.ask()
        else write(true)
    }
    function write(over) { backend.save(over) }
    function copy() {
        if (selected === "") return
        clip.text = selected
        clip.selectAll()
        clip.copy()
    }
    function printFile(printer, copies, pages, both) { backend.printFile(printer, copies, pages, both) }
    function askPrint() { if (!open_) return; view.editor.close(); backend.askPrinters(); print_.visible = true; print_.forceActiveFocus() }
    function zoomBy(factor) {
        if (!open_) return
        const now = view.scale_ * 72 / 96
        zoom = Math.max(0.25, Math.min(5, now * factor))
        fit = "free"
    }

    function forgetHits() { hits = ({}); hitPage = -1; hitIndex = -1; searchDone = true }
    function find(words) {
        forgetHits()
        term = words
        searchDone = words.trim() === ""
        backend.find(words)
    }
    function showHit(page, index) {
        hitPage = page
        hitIndex = index
        view.show(page, hits[page][index][1])
    }
    // To the next place found, or the one before
    function step(by) {
        const places = []
        for (const p of Object.keys(hits).map(Number).sort((a, b) => a - b))
            for (let i = 0; i < hits[p].length; i++) places.push([p, i])
        if (!places.length) return
        const at = places.findIndex(p => p[0] === hitPage && p[1] === hitIndex)
        const next = places[at < 0 ? 0 : (at + by + places.length) % places.length]
        showHit(next[0], next[1])
    }
    readonly property int hitNumber: {
        let before = 0
        for (const p of Object.keys(hits).map(Number)) if (p < hitPage) before += hits[p].length
        return hitPage < 0 ? 0 : before + hitIndex + 1
    }
    function startSearch() { if (!open_) return; searching = true; words.forceActiveFocus(); words.selectAll() }
    function endSearch() { searching = false; term = ""; forgetHits(); backend.find(""); view.forceActiveFocus() }

    // Where one is, noted once it has been still a moment
    Timer { id: still; interval: 700; onTriggered: backend.reading(window.page) }
    onPageChanged: if (open_) still.restart()
    onClosing: close => {
        if ((commitField() || unsaved) && !leaving) {
            close.accepted = false
            save_.ask(() => { window.leaving = true; window.close() })
        } else if (open_) {
            backend.reading(window.page)
        }
    }

    Shortcut { sequences: [StandardKey.Open]; onActivated: window.choose() }
    Shortcut { sequences: [StandardKey.Find]; onActivated: window.startSearch() }
    Shortcut { sequences: [StandardKey.Print]; onActivated: window.askPrint() }
    Shortcut { sequences: [StandardKey.Copy]; enabled: !words.activeFocus && !view.editor.activeFocus; onActivated: window.copy() }
    Shortcut { sequences: [StandardKey.ZoomIn, "Ctrl+="]; onActivated: window.zoomBy(1.2) }
    Shortcut { sequences: [StandardKey.ZoomOut]; onActivated: window.zoomBy(1 / 1.2) }
    Shortcut { sequence: "Ctrl+0"; onActivated: window.fit = "width" }
    Shortcut { sequences: [StandardKey.Close]; onActivated: window.close() }
    Shortcut { sequences: [StandardKey.Save]; enabled: !note_.visible; onActivated: window.save() }
    Shortcut { sequences: [StandardKey.Undo]; enabled: !note_.visible && !words.activeFocus && !view.editor.activeFocus; onActivated: window.undo() }

    TextEdit { id: clip; visible: false }
    Loader { id: dialog; active: false; source: "OpenDialog.qml"; onLoaded: item.open() }

    // The bar across the top
    Rectangle {
        id: bar
        width: parent.width
        height: 48
        color: window.card
        z: 2
        Row {
            id: left
            x: 8
            anchors.verticalCenter: parent.verticalCenter
            spacing: 4
            Tool { icon: "side"; name: "Show the side"; lit: window.sideShown && window.open_; enabled: window.open_; onClicked: window.sideShown = !window.sideShown }
            Tool { icon: "open"; name: "Open"; onClicked: window.choose() }
        }
        Txt {
            anchors { left: left.right; leftMargin: 10; right: tools.left; rightMargin: 10; verticalCenter: parent.verticalCenter }
            text: (window.unsaved ? "• " : "") + (window.reading.name || "Documents")
            font.weight: Font.DemiBold
        }
        Row {
            id: tools
            anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter }
            spacing: 4
            visible: window.open_
            Rectangle {
                width: 44; height: 28; radius: 8
                anchors.verticalCenter: parent.verticalCenter
                color: window.tonal
                TextInput {
                    id: number
                    anchors.fill: parent
                    horizontalAlignment: TextInput.AlignHCenter
                    verticalAlignment: TextInput.AlignVCenter
                    color: window.ink
                    font.family: "Inter"; font.pixelSize: 13
                    inputMethodHints: Qt.ImhDigitsOnly
                    validator: IntValidator { bottom: 1; top: Math.max(1, window.pages.length) }
                    activeFocusOnTab: true
                    Accessible.name: "Page"
                    function follow() { if (!activeFocus) text = window.page + 1 }
                    Connections { target: window; function onPageChanged() { number.follow() } function onSerialChanged() { number.follow() } }
                    Component.onCompleted: follow()
                    onActiveFocusChanged: activeFocus ? selectAll() : follow()
                    onAccepted: { view.go(Number(text) - 1); view.forceActiveFocus() }
                }
            }
            Txt { anchors.verticalCenter: parent.verticalCenter; text: "of " + window.pages.length; color: window.muted; rightPadding: 8 }
            Tool { icon: "minus"; name: "Smaller"; onClicked: window.zoomBy(1 / 1.2) }
            Item {
                width: 74; height: 32
                activeFocusOnTab: true
                Accessible.role: Accessible.Button
                Accessible.name: "Fit the page or its width"
                function swap() { window.fit = window.fit === "width" ? "page" : "width" }
                Keys.onReturnPressed: swap()
                Rectangle { anchors.fill: parent; radius: 16; color: over.containsMouse ? window.tonal : "transparent"; border.width: parent.activeFocus ? 2 : 0; border.color: window.ink }
                Txt { anchors.centerIn: parent; font.pixelSize: 12; text: window.fit === "width" ? "Fit width" : window.fit === "page" ? "Fit page" : Math.round(view.scale_ * 72 / 96 * 100) + "%" }
                MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: parent.swap() }
            }
            Tool { icon: "plus"; name: "Larger"; onClicked: window.zoomBy(1.2) }
            Tool { icon: "rotate"; name: "Turn"; onClicked: window.turn() }
            Tool { icon: "mark"; name: "Mark up"; lit: window.marking; onClicked: window.startMarking() }
            Tool { icon: "search"; name: "Search"; lit: window.searching; onClicked: window.searching ? window.endSearch() : window.startSearch() }
            Tool { icon: "print"; name: "Print"; onClicked: window.askPrint() }
        }
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: window.line }
    }

    MarkBar {
        id: pens
        anchors { top: bar.bottom; left: parent.left; right: parent.right }
        height: visible ? 44 : 0
        visible: window.marking && window.open_
        z: 1
    }

    Rectangle {
        id: sidebar
        anchors { top: pens.bottom; bottom: parent.bottom; left: parent.left }
        width: window.open_ && window.sideShown ? 168 : 0
        visible: width > 0
        clip: true
        color: window.card
        Loader { anchors.fill: parent; active: window.open_ && window.sideShown; sourceComponent: Side { view: view_ref.target } }
        Rectangle { anchors.right: parent.right; width: 1; height: parent.height; color: window.line }
    }
    // Lets the side reach the pages, whose name it shares
    QtObject { id: view_ref; property var target: view }

    Pages {
        id: view
        anchors { top: pens.bottom; bottom: parent.bottom; left: sidebar.right; right: parent.right }
        visible: window.open_
        focus: true
        Keys.onPressed: event => {
            if (event.key === Qt.Key_Escape && window.tool !== "") { window.tool = ""; event.accepted = true; return }
            if (window.reading.form && window.tool === "" && (event.key === Qt.Key_Tab || event.key === Qt.Key_Backtab)) {
                window.nextField(view.current, -1, event.key === Qt.Key_Tab)
                event.accepted = true
                return
            }
            const by = { [Qt.Key_Down]: 60, [Qt.Key_Up]: -60, [Qt.Key_PageDown]: height * 0.9, [Qt.Key_PageUp]: -height * 0.9, [Qt.Key_Space]: height * 0.9 }[event.key]
            if (by !== undefined) scrollTo(contentY + by)
            else if (event.key === Qt.Key_Home) go(0)
            else if (event.key === Qt.Key_End) scrollTo(contentHeight)
            else if (event.key === Qt.Key_Right) go(current + 1)
            else if (event.key === Qt.Key_Left) go(current - 1)
            else return
            event.accepted = true
        }
    }

    Start { anchors { top: bar.bottom; bottom: parent.bottom; left: parent.left; right: parent.right } visible: window.reading.pages !== undefined && !window.open_ }

    // Search, over the top right of the pages
    Rectangle {
        visible: window.searching && window.open_
        anchors { top: pens.bottom; right: parent.right; margins: 12 }
        width: 344
        height: 44
        radius: 12
        color: window.card
        border.color: window.line
        Rectangle {
            x: 8; y: 7; width: 170; height: 30; radius: 8
            color: window.tonal
            TextInput {
                id: words
                anchors { fill: parent; leftMargin: 10; rightMargin: 10 }
                verticalAlignment: TextInput.AlignVCenter
                color: window.ink
                font.family: "Inter"; font.pixelSize: 13
                clip: true
                Accessible.name: "Search"
                onTextEdited: typing.restart()
                Keys.onReturnPressed: event => {
                    if (typing.running || text !== window.term) { typing.stop(); window.find(text) }
                    else window.step(event.modifiers & Qt.ShiftModifier ? -1 : 1)
                }
                Keys.onEscapePressed: window.endSearch()
            }
            Timer { id: typing; interval: 300; onTriggered: window.find(words.text) }
        }
        Txt {
            x: 186; width: 62; anchors.verticalCenter: parent.verticalCenter
            horizontalAlignment: Text.AlignHCenter
            font.pixelSize: 12
            color: window.muted
            text: window.term.trim() === "" ? "" : window.hitCount ? window.hitNumber + " of " + window.hitCount : window.searchDone ? "None" : "…"
        }
        Row {
            anchors { right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter }
            Tool { width: 28; icon: "up"; name: "Before"; enabled: window.hitCount > 0; onClicked: window.step(-1) }
            Tool { width: 28; icon: "down"; name: "Next"; enabled: window.hitCount > 0; onClicked: window.step(1) }
            Tool { width: 28; icon: "close"; name: "Close search"; onClicked: window.endSearch() }
        }
    }

    // What went wrong, or what was done
    Rectangle {
        id: note
        property string said: ""
        function show(words) { said = words; visible = true; away.restart() }
        visible: false
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 16 }
        width: words_.width + 32
        height: 36
        radius: 18
        color: window.night ? "#3A4150" : "#14151A"
        Txt { id: words_; anchors.centerIn: parent; width: Math.min(implicitWidth, window.width - 80); text: note.said; color: "#FFFFFF" }
        Timer { id: away; interval: 6000; onTriggered: note.visible = false }
    }

    PrintPanel { id: print_; anchors.fill: parent; visible: false; z: 5; onVisibleChanged: if (!visible) view.forceActiveFocus() }
    NotePanel { id: note_; anchors.fill: parent; visible: false; z: 5; onVisibleChanged: if (!visible) view.forceActiveFocus() }
    SavePanel { id: save_; anchors.fill: parent; visible: false; z: 6; onVisibleChanged: if (!visible) view.forceActiveFocus() }

    DropArea {
        anchors.fill: parent
        onDropped: drop => { if (drop.hasUrls) window.open(drop.urls[0].toString()) }
    }
}
