import QtQuick
import QtQuick.Window
import org.umfa.photos

// Photos: a folder of them, and one of them large
Window {
    id: app
    width: 900
    height: 640
    minimumWidth: 720
    minimumHeight: 500
    visible: true
    title: (viewing && photo ? photo.name : folderName) + " — Photos"
    color: paper

    Backend { id: backend; Component.onCompleted: start() }
    Timer { interval: 25; repeat: true; running: true; onTriggered: backend.poll() }

    readonly property var look: backend.look ? JSON.parse(backend.look) : ({})
    readonly property bool dark: look.dark !== false
    readonly property color paper: dark ? "#0E1014" : "#FFFFFF"
    readonly property color card: dark ? "#171A22" : "#F5F6F8"
    readonly property color tonal: dark ? "#242A36" : "#ECEEF2"
    readonly property color line: dark ? "#242935" : "#E2E4E9"
    readonly property color ink: dark ? "#F1F3F6" : "#14151A"
    readonly property color muted: dark ? "#9BA3AF" : "#5F6673"
    readonly property color accent: look.accent || "#FFCC00"
    readonly property real motion: look.motion === false ? 0 : 1
    readonly property url glassSource: backend.glassSource

    property var photos: []
    property var places: []
    property string folderName: "Pictures"
    property int current: 0
    property bool viewing: false
    property bool details: false
    property bool slideshow: false
    property bool editing: false
    // Waiting for a drag over the words to be copied
    property bool picking: false
    // An edit is being written
    property bool saving: false
    readonly property bool looking: viewing && !editing
    property var facts: null
    // The phones to choose from, while asking which
    property var phones: []
    readonly property var photo: photos[current] || null

    Connections {
        target: backend
        function onListed(list, start) {
            const now = JSON.parse(list)
            const before = app.photo ? app.photo.url : ""
            app.places = now.places
            app.folderName = now.title
            app.photos = now.photos
            app.facts = null
            // What was being edited may be somewhere else in the new list
            app.editing = false
            if (start >= 0) {
                app.current = start
                app.viewing = true
            } else {
                // Stays on the same photo, or the one that took its place
                const same = now.photos.findIndex(p => p.url === before)
                app.current = same >= 0 ? same : Math.max(0, Math.min(app.current, now.photos.length - 1))
                if (!now.photos.length) app.showFolder()
            }
            app.ask()
        }
        function onDetailed(details) {
            const now = JSON.parse(details)
            if (now && now.index === app.current) app.facts = now
        }
        function onPhones(list) { app.phones = JSON.parse(list) }
        function onPrinters(list) { print_.prepare(JSON.parse(list)) }
        function onSaved(done) { app.saving = false }
        function onWords(found) {
            if (!found) return
            clip.text = found
            clip.selectAll()
            clip.copy()
            clip.text = ""
        }
        function onToldChanged() { toast.show(JSON.parse(backend.told).said) }
    }
    onCurrentChanged: { facts = null; phones = []; picking = false; ask() }
    onDetailsChanged: ask()
    onViewingChanged: { phones = []; picking = false; ask() }
    // What the side panel says is asked for only while it is open
    function ask() { if (viewing && details && photo) backend.details(current) }

    function open(what) {
        current = 0
        viewing = false
        slideshow = false
        backend.open(what)
    }
    function show_(index) {
        current = index
        viewing = true
    }
    function showFolder() {
        slideshow = false
        viewing = false
        details = false
    }
    function step(by) {
        if (viewing && photos.length) current = (current + by + photos.length) % photos.length
    }
    function bin() { if (viewing && photo) backend.bin(current) }
    function favourite() { if (photo) backend.favourite(current) }
    function removeLocation() { backend.removeLocation(current) }
    function wallpaper() { backend.wallpaper(current) }
    function sendToPhone(device) { phones = []; if (photo) backend.sendToPhone(current, device) }
    function print_photo() { if (photo) { print_.visible = true; print_.forceActiveFocus(); backend.askPrinters() } }
    function printPhoto(printer, copies) { backend.printPhoto(current, printer, copies) }
    function showBin() { backend.showBin() }
    // `part` is [left, top, width, height] of the photo as it is shown, each from 0 to 1
    function readWords(part, turn) {
        picking = false
        toast.show("Reading the words…")
        backend.readWords(current, JSON.stringify({ turn: turn, crop: part }))
    }
    // The only way to the clipboard from here
    TextEdit { id: clip; visible: false }
    function chooseFolder() { dialog.active = false; dialog.active = true }
    function startEdit() {
        if (!looking || !photo || !photo.editable) return
        slideshow = false
        editing = true
    }
    function save(edit) {
        saving = true
        backend.saveCopy(current, edit)
    }
    onEditingChanged: if (!editing) screens.forceActiveFocus()
    // Half a file would be left behind
    onClosing: close => close.accepted = !saving

    function startSlideshow() {
        if (!photos.length) return
        viewing = true
        details = false
        slideshow = true
    }

    onSlideshowChanged: visibility = slideshow ? Window.FullScreen : Window.Windowed
    Timer { interval: 4000; repeat: true; running: app.slideshow; onTriggered: app.step(1) }

    Item {
        id: screens
        anchors.fill: parent
        Folder {
            id: folder
            anchors.fill: parent
            visible: !app.viewing
            focus: !app.viewing
        }
        Viewer {
            id: viewer
            anchors.fill: parent
            visible: app.looking
            focus: app.looking
        }
        Loader {
            id: editor
            anchors.fill: parent
            active: app.editing
            focus: app.editing
            source: "Editor.qml"
            onLoaded: item.forceActiveFocus()
        }
    }

    readonly property bool busy: print_.visible
    Shortcut { sequence: "Left"; enabled: app.looking && !app.busy; onActivated: app.step(-1) }
    Shortcut { sequence: "Right"; enabled: app.looking && !app.busy; onActivated: app.step(1) }
    Shortcut { sequence: "Delete"; enabled: app.looking && !app.busy && !app.slideshow; onActivated: app.bin() }
    Shortcut { sequence: "I"; enabled: app.looking && !app.busy && !app.slideshow; onActivated: app.details = !app.details }
    Shortcut { sequence: "E"; enabled: app.looking && !app.busy && !app.slideshow; onActivated: app.startEdit() }
    Shortcut { sequence: "F"; enabled: app.looking && !app.busy && !app.slideshow; onActivated: app.favourite() }
    Shortcut { sequence: "R"; enabled: app.looking && !app.busy && !app.slideshow; onActivated: viewer.turnIt() }
    Shortcut { sequences: ["Ctrl++", "Ctrl+="]; enabled: app.looking && !app.busy; onActivated: viewer.zoomBy(1.25) }
    Shortcut { sequence: "Ctrl+-"; enabled: app.looking && !app.busy; onActivated: viewer.zoomBy(0.8) }
    Shortcut { sequence: "Ctrl+0"; enabled: app.looking && !app.busy; onActivated: viewer.fit() }
    Shortcut { sequence: "F5"; enabled: !app.busy && !app.editing; onActivated: app.slideshow ? app.slideshow = false : app.startSlideshow() }
    Shortcut { sequence: "Ctrl+O"; enabled: !app.busy && !app.editing; onActivated: app.chooseFolder() }
    Shortcut { sequences: ["Ctrl+W", "Ctrl+Q"]; onActivated: app.close() }
    Shortcut {
        sequence: "Escape"
        enabled: !app.busy
        onActivated: {
            if (app.picking) app.picking = false
            else if (app.editing) editor.item.leave()
            else if (app.slideshow) app.slideshow = false
            else if (app.details && app.viewing) app.details = false
            else if (app.viewing) app.showFolder()
        }
    }

    PrintPanel { id: print_; anchors.fill: parent; visible: false; z: 5; onVisibleChanged: if (!visible) screens.forceActiveFocus() }

    Loader { id: dialog; active: false; source: "FolderPick.qml" }

    Rectangle {
        id: toast
        z: 6
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: app.looking ? 90 : 18 }
        width: words.width + 32
        height: 36
        radius: 18
        color: app.dark ? "#3A4150" : "#14151A"
        opacity: showing.running ? 1 : 0
        visible: opacity > 0
        Behavior on opacity { NumberAnimation { duration: 160 * app.motion } }
        function show(said) { words.text = said; if (said) showing.restart() }
        Timer { id: showing; interval: 3500 }
        Txt { id: words; anchors.centerIn: parent; width: Math.min(implicitWidth, app.width - 80); color: "#FFFFFF" }
    }
}
