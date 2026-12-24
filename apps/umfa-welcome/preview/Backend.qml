// Stand-in for the Rust backend: made-up data, and buttons only print what they would do.
import QtQml

QtObject {
    property var languages: ["English (United States)", "বাংলা", "हिन्दी"]
    property var networks: []
    property int network: -1
    property string message: ""
    property bool busy: false

    function start() { networks = ["Wired network (connected)", "Wi-Fi: Home", "Wi-Fi: Cafe"]; network = 0 }
    function needsPassword(index) { return index > 0 }
    function chooseNetwork(index, password) { network = index; console.log("join network", index) }
    function chooseLanguage(index) { console.log("set language", index) }
    function install() { message = "Starting the installer…" }
    function tryLive() { console.log("open the desktop"); Qt.quit() }
    function poll() {}
}
