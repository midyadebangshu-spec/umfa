import QtQuick
import QtQuick.Window
import org.umfa.store

// The Software Store, after branding/mockups/store-premium.html
Window {
    id: window
    width: 1160
    height: 760
    minimumWidth: 940
    minimumHeight: 600
    visible: true
    title: "Software Store"
    color: paper

    Backend { id: backend; Component.onCompleted: start() }
    Timer { interval: 100; repeat: true; running: backend.loading || backend.fetching || backend.sizing || backend.jobId !== "" || backend.checking || backend.busy; onTriggered: backend.poll() }

    readonly property bool night: backend.dark
    readonly property color paper: night ? "#0E1014" : "#FFFFFF"
    readonly property color soft: night ? "#181C23" : "#F4F5F7"
    readonly property color line: night ? "#262B35" : "#E4E6EA"
    readonly property color tonal: night ? "#232833" : "#ECEEF2"
    readonly property color ink: night ? "#F1F3F6" : "#14151A"
    readonly property color muted: night ? "#9BA3AF" : "#5F6673"
    // 0 when the person has turned animations off
    readonly property real motion: backend.calm ? 0 : 1

    readonly property var sections: [
        ["home", "Discover", "discover"], ["apps", "Apps", "apps"], ["games", "Games", "games"],
        ["create", "Create", "create"], ["work", "Work and study", "work"], ["utilities", "Utilities", "utilities"],
        ["", "", ""], ["installed", "Installed", "installed"], ["updates", "Updates", "updates"], ["add", "Add an app", "add"]
    ]
    readonly property var home: JSON.parse(backend.home || '{"featured":[],"popular":[],"theme":{"heading":"","blurb":""}}')
    readonly property var app: JSON.parse(backend.detail || "{}")
    readonly property var have: JSON.parse(backend.installedIds || "[]")
    readonly property var waiting: JSON.parse(backend.queued || "[]")
    readonly property var pending: JSON.parse(backend.updates || '{"checked":false,"apps":[],"parts":0,"problem":""}')
    readonly property var offer: backend.offer ? JSON.parse(backend.offer) : null
    readonly property var added: JSON.parse(backend.added || "[]")
    // The words the list on screen answers, and whether the Snap Store gave it
    property string words: ""
    property bool fromSnap: false

    // What an app's button says and does, wherever it is
    function percentOf(id) { return backend.jobId !== "" && backend.jobId === id ? backend.jobPercent : -1 }
    function pillText(id) {
        if (waiting.indexOf(id) >= 0) return "Waiting"
        return have.indexOf(id) >= 0 ? "Open" : "Install"
    }
    function act(id, from) {
        // While it is being worked on, its own page has Cancel
        if (backend.jobId === id || waiting.indexOf(id) >= 0) open(id, from)
        else if (have.indexOf(id) >= 0) backend.launch(id, "")
        else backend.install(id, "")
    }

    // An app's page offers each place it can come from. Until one is chosen:
    // where it is installed from, else the first
    property string chosen: ""
    readonly property var sources: app.sources || []
    readonly property var source: sources.find(s => s.name === chosen)
        || sources.find(s => s.installed) || sources[0] || ({ name: "", note: "", installed: false, version: "" })

    property string section: "home"     // the sidebar's choice
    property string page: "home"        // home, list, installed, updates, add or detail
    property string before: "home"      // where an app's page was opened from
    property string heading: ""

    readonly property var rows: listed
    readonly property int rowCount: listed.count
    ListModel { id: listed }
    function fill(json) {
        for (const row of JSON.parse(json || "[]")) listed.append(row)
    }
    function showList(title) {
        heading = title
        listed.clear()
        fill(backend.rows)
        page = "list"
        results.view.positionViewAtBeginning()
    }
    function go(name) {
        lightbox.close()
        section = name
        fromSnap = false
        field.text = ""
        searchSoon.stop()
        if (name === "home") { backend.showHome(); page = "home" }
        else if (name === "updates") { page = "updates"; backend.checkUpdates() }
        else if (name === "installed") { backend.showInstalled(); page = "installed" }
        else if (name === "add") { backend.showAdd(); page = "add" }
        else { backend.showSection(name); showList(sections.find(s => s[0] === name)[1]) }
    }

    // `from`: the icon that was clicked, which glides to its place on the page
    function open(id, from) {
        if (page !== "detail") before = page
        chosen = ""
        const start = from && motion > 0 ? from.mapToItem(main, 0, 0) : null
        const size = from ? from.width : 0
        backend.showApp(id)
        page = "detail"
        sheetPage.reset()
        if (!start) return
        flyer.source = app.icon || ""
        flyer.x = start.x; flyer.y = start.y; flyer.width = size; flyer.height = size
        flight.restart()
    }
    function back() {
        lightbox.close()
        page = before
        // Coming back to Discover, an app just installed makes way for another
        if (page === "home") backend.showHome()
        // What is installed may have changed while the page was open
        if (page === "installed") backend.showInstalled()
    }
    function enlarge(i) { lightbox.show(i) }
    function typed() { searchSoon.restart() }
    // The page of an app that is no longer there has nothing to show
    onAppChanged: if (page === "detail" && !app.id) back()

    Connections {
        target: backend
        function onSnapAnswersChanged() {
            if (window.page !== "list" || window.section !== "" || field.text.trim() !== backend.snapWords) return
            window.fromSnap = true
            window.showList("Snap Store: “" + backend.snapWords + "”")
        }
        // Once the lists are in, look for updates, for the sidebar's count
        function onLoadingChanged() { if (!backend.loading && !backend.problem) backend.checkUpdates() }
    }

    Shortcut { sequences: [StandardKey.Find]; onActivated: field.forceActiveFocus() }
    Shortcut {
        sequences: ["Escape", "Alt+Left"]
        onActivated: {
            if (lightbox.at >= 0) lightbox.close()
            else if (window.offer) backend.dropOffer()
            else if (window.page === "detail") window.back()
            else if (field.text) window.go("home")
        }
    }

    property alias field: sidebar.field
    // Searches once the typing pauses
    Timer {
        id: searchSoon
        interval: 150
        onTriggered: {
            const words = field.text.trim()
            if (!words) { window.go("home"); field.forceActiveFocus(); return }
            window.section = ""
            window.words = words
            window.fromSnap = false
            backend.find(words)
            window.showList("Results for “" + words + "”")
        }
    }

    Sidebar { id: sidebar; height: parent.height; current: window.section }

    readonly property int margin: 28
    readonly property int inner: main.width - 2 * margin

    Item {
        id: main
        anchors { left: sidebar.right; right: parent.right; top: parent.top; bottom: parent.bottom }

        Skeleton { anchors.fill: parent; visible: backend.loading }
        Txt {
            anchors.centerIn: parent
            width: Math.min(420, window.inner)
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.WordWrap
            color: window.muted
            visible: backend.problem !== ""
            text: backend.problem
        }
        readonly property bool ready: !backend.loading && backend.problem === ""

        DiscoverPage { current: main.ready && window.page === "home" }
        ListPage { id: results; current: main.ready && window.page === "list" }
        InstalledPage { current: main.ready && window.page === "installed" }
        UpdatesPage { current: main.ready && window.page === "updates" }
        AddPage { current: main.ready && window.page === "add" }
        DetailPage { id: sheetPage; current: window.page === "detail" }

        // The clicked icon, on its way to the app's page
        Image {
            id: flyer
            visible: flight.running
            fillMode: Image.PreserveAspectFit
            mipmap: true
        }
        ParallelAnimation {
            id: flight
            NumberAnimation { target: flyer; property: "x"; to: window.margin; duration: 380; easing.type: Easing.OutCubic }
            NumberAnimation { target: flyer; property: "y"; to: 24 + 17 + 24; duration: 380; easing.type: Easing.OutCubic }
            NumberAnimation { target: flyer; property: "width"; to: 112; duration: 380; easing.type: Easing.OutCubic }
            NumberAnimation { target: flyer; property: "height"; to: 112; duration: 380; easing.type: Easing.OutCubic }
        }
        Binding { target: sheetPage.icon; property: "opacity"; value: flight.running ? 0 : 1 }

        // What just happened
        Rectangle {
            anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 20 }
            width: Math.min(note.implicitWidth + 36, parent.width - 64)
            height: note.height + 18
            radius: 18
            color: window.ink
            visible: backend.message !== "" && fade.running
            Txt { id: note; anchors.centerIn: parent; width: parent.width - 36; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.WordWrap; maximumLineCount: 3; text: backend.message; color: window.paper }
        }
        Timer { id: fade; interval: 3500 }
        Connections { target: backend; function onMessageChanged() { if (backend.message) { fade.interval = backend.message.startsWith("Could not") ? 9000 : 3500; fade.restart() } } }
    }

    OfferCard { anchors.fill: parent }
    Lightbox { id: lightbox; anchors.fill: parent }
}
