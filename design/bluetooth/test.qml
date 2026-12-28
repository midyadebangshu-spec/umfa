// Checks which card comes up and when: design/bluetooth/preview.sh test
import QtQuick
import "../../overlay/usr/share/plasma/plasmoids/org.umfa.quick/contents/ui"

Item {
    id: test
    property int failures: 0
    property var ran: []
    function check(what, ok) { if (!ok) { failures++; console.log("FAIL " + what) } else console.log("ok   " + what) }

    Stand { id: stand; initialized: false }
    BluetoothWatch { id: watch; manager: stand; onRun: command => test.ran.push(command) }

    Component.onCompleted: {
        const old = stand.add(stand.make("00:00:00:00:00:01", "Old Headphones", "audio-headphones", { paired: true, connected: true }))
        stand.initFinished()
        check("what was already connected brings no card", !watch.shown)

        const phones = stand.add(stand.make("00:00:00:00:00:02", "Aria Headphones", "audio-headphones", { paired: true, battery: { percentage: 80 } }))
        stand.set(phones, { connected: true })
        check("a connection brings the card", watch.shown && watch.mode === "connected" && !watch.adding)
        check("with its kind and battery", watch.kind === "headphones" && watch.battery === 80)
        stand.set(phones, { connected: false })
        check("and it goes when the device does", !watch.shown)
        stand.set(phones, { connected: true })
        check("a link that drops and returns is not news", !watch.shown)

        watch.hushed = true
        stand.add(stand.make("00:00:00:00:00:03", "Mouse", "input-mouse", { connected: true }))
        check("do not disturb is obeyed", !watch.shown)
        watch.hushed = false
        stand.add(stand.make("00:00:00:00:00:04", "A Phone", "phone", { connected: true }))
        check("a phone brings no card", !watch.shown)

        const kinds = [["Aria Buds", "audio-headset", "earbuds"], ["boAt Airdopes 141", "audio-headset", "earbuds"],
                       ["boAt Rockerz 255", "audio-headset", "neckband"], ["JBL Go", "audio-card", "speaker"],
                       ["WH-1000XM5", "audio-headset", "headphones"], ["K380", "input-keyboard", "keyboard"],
                       ["MX Master", "input-mouse", "mouse"], ["Thing", "", "other"]]
        check("kinds by picture and name", kinds.every(k => watch.kindOf({ name: k[0], icon: k[1] }) === k[2]))

        watch.add()
        check("adding looks for devices", watch.shown && watch.mode === "searching" && stand.usableAdapter.discovering)
        stand.add(stand.make("00:00:00:00:00:05", "00-00-00-00-00-05", "", { rssi: -20 }))
        stand.add(stand.make("00:00:00:00:00:06", "Gone", "audio-headset", { rssi: -32768 }))
        check("not the nameless, the absent or the paired", watch.mode === "searching")
        const buds = stand.add(stand.make("00:00:00:00:00:07", "Aria Buds", "audio-headset", { rssi: -60 }))
        check("a new device is offered", watch.mode === "found" && watch.name === "Aria Buds" && watch.kind === "earbuds")
        const band = stand.add(stand.make("00:00:00:00:00:08", "Aria Neckband", "audio-headset", { rssi: -30 }))
        check("and stays while a nearer one appears", watch.name === "Aria Buds" && watch.more === 1)
        watch.another()
        check("Not this one moves on", watch.name === "Aria Neckband")
        watch.another()
        check("and comes round", watch.name === "Aria Buds")
        stand.remove(buds)
        check("a device that leaves is dropped", watch.mode === "found" && watch.name === "Aria Neckband")

        watch.act()
        check("Pair pairs, and stops looking", watch.mode === "pairing" && !stand.usableAdapter.discovering)
        band.onPair({ error: 2 })
        check("a refusal says so", watch.mode === "failed")
        watch.act()
        check("Try again pairs again", watch.mode === "pairing")
        band.onPair({ error: 0 })
        check("paired means trusted", watch.mode === "paired" && band.trusted)
        band.connected = true
        band.onConnect({ error: 0 })
        check("then connected", watch.mode === "connected")
        watch.act()
        check("Done puts it away", !watch.shown)

        const second = stand.add(stand.make("00:00:00:00:00:09", "Speaker", "audio-card"))
        watch.add()
        watch.pair()
        watch.close()
        check("closing gives up the pairing", second.cancelled)
        second.onPair({ error: 0 })
        check("and a late answer changes nothing", !watch.shown && !second.trusted)
        stand.remove(second)

        const keys = stand.add(stand.make("AA:BB:CC:DD:EE:FF", "Slim Keyboard", "input-keyboard", { rssi: -10 }))
        ran = []
        watch.add()
        watch.pair()
        check("a keyboard is paired by umfa-quick", watch.mode === "code" && ran[0] === "umfa-quick pair AA:BB:CC:DD:EE:FF")
        watch.progress('{"address":"AA:BB:CC:DD:EE:FF","code":"048120","typed":2}')
        check("its code is shown", watch.code === "048120" && watch.typed === 2)
        watch.progress('{"address":"11:22:33:44:55:66","code":"999999","typed":6}')
        watch.progress('not json')
        watch.progress('{}')
        check("and nothing else is taken for it", watch.code === "048120")
        watch.ran("AA:BB:CC:DD:EE:FF", true)
        check("paired when the command succeeds", watch.mode === "paired" && keys.trusted)
        watch.close()
        keys.paired = true
        band.paired = true

        stand.bluetoothOperational = false
        watch.add()
        check("with Bluetooth off it says so", watch.mode === "off")
        ran = []
        watch.act()
        check("and offers to turn it on", ran[0] === "umfa-quick set bluetooth on")
        stand.bluetoothOperational = true
        check("then looks", watch.mode === "searching")
        watch.close()
        check("nothing is left looking", !stand.usableAdapter.discovering)

        Qt.exit(failures ? 1 : 0)
    }
}
