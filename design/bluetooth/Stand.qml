// A pretend BluezQt.Manager, for the preview and the checks. Nothing real is touched
import QtQuick

QtObject {
    id: stand
    property bool initialized: true
    property bool bluetoothOperational: true
    property var devices: []
    property QtObject usableAdapter: QtObject {
        property bool discovering: false
        function startDiscovery() { discovering = true }
        function stopDiscovery() { discovering = false }
    }
    signal initFinished()
    signal deviceAdded(var device)
    signal deviceRemoved(var device)
    signal deviceChanged(var device)

    // A device as BluezQt shows one. pair() and connectToDevice() wait for done()
    function make(address, name, icon, more) {
        const d = Object.assign({ address: address, name: name, icon: icon, paired: false, connected: false,
                                  trusted: false, rssi: -50, battery: null, cancelled: false }, more || {})
        const pending = key => ({ finished: { connect: f => d[key] = f } })
        d.pair = () => pending("onPair")
        d.connectToDevice = () => pending("onConnect")
        d.cancelPairing = () => d.cancelled = true
        return d
    }
    function add(d) { devices = devices.concat([d]); deviceAdded(d); return d }
    function remove(d) { devices = devices.filter(one => one !== d); deviceRemoved(d) }
    function set(d, what) { Object.assign(d, what); deviceChanged(d) }
}
