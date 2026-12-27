// Stand-in for the Rust backend: made-up data, and nothing on the PC changes.
import QtQml

QtObject {
    property bool dark: true
    property string choice: "Full"
    property string level: "Full"
    property string engine: "DuckDuckGo"
    property bool autoUpdates: true
    property string message: ""
    property bool busy: false
    property bool windowsDrive: true

    function start() {}
    function chooseTheme(value) { dark = value }
    function chooseLevel(value) { choice = value; level = value === "Automatic" ? "Lite" : value }
    function chooseEngine(name) { engine = name }
    function chooseAutoUpdates(on) { autoUpdates = on }
    function openPlace(what) { console.log("open", what) }
    function finish() { console.log("first run finished") }
    function poll() {}
}
