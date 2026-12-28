// Which Bluetooth device the card is for, and what is happening to it. Plain QtQuick:
// `manager` is KDE's BluezQt.Manager (BluetoothLink.qml), or a stand-in in a test.
//
// Two ways in: a device connects, and its card comes up by itself; or the user asks
// to add a device, which is the only time Umfa looks for new ones.
import QtQuick

Item {
    id: watch
    property var manager: null
    property bool hushed: false      // do not disturb: no card of its own accord
    property bool hovered: false     // the holder says so: a card pointed at stays

    // What the card shows
    property bool shown: false
    property bool adding: false
    property string mode: ""
    property var device: null
    property string name: ""
    property string kind: "other"
    property int battery: -1
    property string code: ""
    property int typed: 0
    property int more: 0

    // A keyboard's code only reaches whoever does the pairing, so `umfa-quick` does
    // that one. The holder runs the command and answers with ran() and progress()
    signal run(string command)
    // Another device has taken the card
    signal fresh()

    property bool settled: false     // what was connected before Umfa looked is not news
    property var known: ({})         // address -> connected
    property var last: ({})          // address -> when its card last came up
    property bool scanning: false

    onManagerChanged: if (manager && manager.initialized) settle()
    Connections {
        target: watch.manager
        ignoreUnknownSignals: true
        function onInitFinished() { watch.settle() }
        function onDeviceAdded(device) { watch.look(device) }
        function onDeviceChanged(device) { watch.look(device) }
        function onDeviceRemoved(device) { watch.gone(device) }
        function onBluetoothOperationalChanged() {
            if (!watch.shown || !watch.adding) return
            if (watch.manager.bluetoothOperational && watch.mode === "off") watch.search()
            else if (!watch.manager.bluetoothOperational) { watch.scanning = false; watch.mode = "off" }
        }
    }

    function devices() {
        const list = [], all = manager ? manager.devices : []
        for (let i = 0; i < all.length; i++) list.push(all[i])
        return list
    }
    function settle() {
        for (const d of devices()) known[d.address] = d.connected
        settled = true
    }

    // By the name BlueZ gives its picture, and for headphones by what they call themselves
    function kindOf(d) {
        const icon = d.icon || "", called = (d.name || "").toLowerCase()
        if (icon === "input-keyboard") return "keyboard"
        if (icon === "input-mouse") return "mouse"
        if (icon !== "audio-headset" && icon !== "audio-headphones" && icon !== "audio-card") return "other"
        if (/neck ?band|bullets|rockerz/.test(called)) return "neckband"
        if (/buds|pods|airdopes|tws/.test(called)) return "earbuds"
        return icon === "audio-card" ? "speaker" : "headphones"
    }
    // Phones have their own screen, and computers ask questions of their own
    function ours(d) { return ["phone", "computer", "modem", "network-wireless"].indexOf(d.icon || "") < 0 }

    function refresh() {
        if (!device) return
        name = device.name
        kind = kindOf(device)
        battery = device.battery ? device.battery.percentage : -1
    }
    function show(d) {
        device = d
        refresh()
        fresh()
    }

    function look(d) {
        const was = known[d.address] === true
        known[d.address] = d.connected
        const same = device !== null && d.address === device.address
        if (same) refresh()
        if (adding && shown) {
            if (same && d.connected && mode === "paired") mode = "connected"
            choose()
            return
        }
        if (d.connected && !was) arrived(d)
        else if (!d.connected && was && shown && same) close()
    }
    function arrived(d) {
        if (!settled || hushed || !ours(d)) return
        const now = Date.now()
        // A link that drops and returns does not bring the card back again and again
        if (last[d.address] && now - last[d.address] < 20000) return
        last[d.address] = now
        adding = false
        hovered = false      // a card that left under the pointer is not still pointed at
        show(d)
        mode = "connected"
        shown = true
    }
    function gone(d) {
        delete known[d.address]
        if (!shown || !device || d.address !== device.address) return
        device = null
        if (adding) search()
        else close()
    }

    // ---- adding a device

    function add() {
        adding = true
        hovered = false
        shown = true
        search()
    }
    function search() {
        device = null
        more = 0
        if (!manager || !manager.bluetoothOperational) { mode = "off"; return }
        mode = "searching"
        scan(true)
        limit.restart()
        choose()
    }
    function scan(on) {
        const adapter = manager ? manager.usableAdapter : null
        if (adapter && on) adapter.startDiscovery()
        else if (adapter && scanning) adapter.stopDiscovery()
        scanning = on && !!adapter
    }
    // New devices that are here now and have a name, nearest first
    function nearby() {
        return devices().filter(d => !d.paired && !d.connected && d.rssi > -32768 && ours(d)
                                     && d.name && !/^([0-9A-F]{2}[-:]){5}[0-9A-F]{2}$/i.test(d.name))
                        .sort((a, b) => b.rssi - a.rssi)
    }
    function choose() {
        if (!adding || !shown || (mode !== "searching" && mode !== "found")) return
        const list = nearby()
        // The one on show stays while it is there, however the signals compare
        const pick = list.find(d => device && d.address === device.address) || list[0]
        more = Math.max(0, list.length - 1)
        if (!pick) {
            device = null
            if (mode === "found") mode = "searching"
            return
        }
        if (!device || device.address !== pick.address) show(pick)
        mode = "found"
    }
    function another() {
        const list = nearby()
        if (list.length < 2) return
        const at = list.findIndex(d => device && d.address === device.address)
        show(list[(at + 1) % list.length])
    }

    function pair() {
        const d = device
        if (!d) { search(); return }
        scan(false)
        code = ""
        typed = 0
        if (kindOf(d) === "keyboard") {
            mode = "code"
            run("umfa-quick pair " + d.address)
        } else {
            mode = "pairing"
            const call = d.pair()
            call.finished.connect(done => watch.finished(d.address, done.error === 0))
        }
    }
    // Pairing is over. Nothing is done for one the user has given up on
    function finished(address, ok) {
        if (!shown || !device || device.address !== address || (mode !== "pairing" && mode !== "code")) return
        if (!ok) { mode = "failed"; return }
        const d = device
        d.trusted = true
        mode = "paired"
        const call = d.connectToDevice()
        call.finished.connect(done => {
            if (done.error !== 0 || !watch.shown || watch.device !== d) return
            watch.refresh()
            watch.mode = "connected"
        })
    }
    function ran(address, ok) { finished(address, ok) }
    // What `umfa-quick pair state` prints
    function progress(text) {
        let said
        try { said = JSON.parse(text) } catch (e) { return }
        if (mode !== "code" || !device || said.address !== device.address) return
        code = /^[0-9A-Za-z]{1,16}$/.test(said.code || "") ? said.code : ""
        typed = said.typed > 0 ? said.typed : 0
    }

    function cancel() {
        if ((mode === "pairing" || mode === "code") && device) device.cancelPairing()
    }
    // The card keeps what it shows while it leaves
    function close() {
        cancel()
        scan(false)
        limit.stop()
        shown = false
    }

    // The button at the bottom of the card
    function act() {
        if (mode === "found" || (mode === "failed" && device)) pair()
        else if (mode === "failed" || mode === "nothing") search()
        else if (mode === "off") run("umfa-quick set bluetooth on")
        else close()
    }

    // Looking is not left on: two minutes, then the radio is let be
    Timer {
        id: limit
        interval: 120000
        onTriggered: {
            watch.scan(false)
            if (watch.shown && watch.mode === "searching") watch.mode = "nothing"
        }
    }
    // A connected device's card goes by itself
    Timer {
        interval: 6000
        running: watch.shown && (watch.mode === "connected" || watch.mode === "paired") && !watch.hovered
        onTriggered: watch.close()
    }
    // Battery levels and signal strengths do not all announce themselves
    Timer {
        interval: 1000
        repeat: true
        running: watch.shown
        onTriggered: { watch.refresh(); watch.choose() }
    }
    Timer {
        interval: 400
        repeat: true
        running: watch.shown && watch.mode === "code"
        onTriggered: watch.run("umfa-quick pair state")
    }
}
