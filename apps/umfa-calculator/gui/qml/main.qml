import QtQuick
import QtQuick.Window
import org.umfa.calculator

// A calculator that keeps its paper tape: finished sums stay above the one being
// typed, and any answer on it can be used again
Window {
    id: window
    width: 420
    height: 680
    minimumWidth: 400
    minimumHeight: 620
    visible: true
    title: "Calculator"
    color: paper

    Backend { id: backend; Component.onCompleted: start() }

    readonly property bool night: backend.dark
    readonly property color paper: night ? "#0E1014" : "#F4F5F7"
    readonly property color key: night ? "#1B1F28" : "#FFFFFF"
    readonly property color keyUp: night ? "#252A35" : "#ECEEF2"
    readonly property color sign: night ? "#2C3240" : "#E2E5EA"
    readonly property color line: night ? "#262B35" : "#E0E3E8"
    readonly property color ink: night ? "#F1F3F6" : "#14151A"
    readonly property color muted: night ? "#9BA3AF" : "#5F6673"
    readonly property real motion: backend.calm ? 0 : 1

    readonly property var modes: [["basic", "Basic"], ["advanced", "Advanced"], ["finance", "Finance"], ["programming", "Programming"], ["converter", "Converter"]]
    property string mode: "basic"
    readonly property var tape: JSON.parse(backend.tape || "[]")

    // Keys go to whichever calculator is showing
    function press(name) {
        if (mode === "programming") backend.codePress(name)
        else backend.press(name)
    }
    function choose(name) {
        mode = name
        keys.forceActiveFocus()
    }

    TextEdit { id: clipboard; visible: false }
    function copy() {
        clipboard.text = mode === "programming" ? JSON.parse(backend.code).answer : backend.answer
        clipboard.selectAll()
        clipboard.copy()
    }
    function paste() {
        clipboard.text = ""
        clipboard.paste()
        if (mode !== "programming") backend.paste(clipboard.text)
    }

    Item {
        id: keys
        anchors.fill: parent
        focus: true
        Keys.onPressed: event => {
            // Finance and the converter are typed into their own boxes
            if (window.mode === "finance" || window.mode === "converter") return
            const code = window.mode === "programming"
            const signs = code ? { "-": "−", "*": "×", "/": "÷", "&": "AND", "|": "OR", "^": "XOR", "~": "NOT", "<": "<<", ">": ">>", "%": "mod", "+": "+", "(": "( )", ")": ")" }
                : { "-": "−", "*": "×", "/": "÷", ",": ".", "p": "π" }
            if (event.matches(StandardKey.Copy)) window.copy()
            else if (event.matches(StandardKey.Paste)) window.paste()
            else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter || event.text === "=") window.press("=")
            else if (event.key === Qt.Key_Backspace) window.press("back")
            else if (event.key === Qt.Key_Escape || event.key === Qt.Key_Delete) window.press("clear")
            else if (signs.hasOwnProperty(event.text)) window.press(signs[event.text])
            else if (code && /^[0-9a-fA-F]$/.test(event.text)) window.press(event.text.toUpperCase())
            else if (!code && /^[0-9.+^%!()]$/.test(event.text)) window.press(event.text)
            else return
            event.accepted = true
        }

        ModeSwitch {
            id: tabs
            anchors { top: parent.top; topMargin: 12; left: parent.left; right: parent.right; leftMargin: 12; rightMargin: 12 }
            options: window.modes
            current: window.mode
            onChosen: name => window.choose(name)
        }

        Item {
            anchors { top: tabs.bottom; topMargin: 12; left: parent.left; right: parent.right; bottom: parent.bottom }
            SumPage { anchors.fill: parent; visible: window.mode === "basic" || window.mode === "advanced"; advanced: window.mode === "advanced" }
            MoneyPage { id: money; anchors.fill: parent; visible: window.mode === "finance" }
            CodePage { anchors.fill: parent; visible: window.mode === "programming" }
            ConvertPage { id: converter; anchors.fill: parent; visible: window.mode === "converter" }
        }
    }

    // Pictures the window for checking: --shot=<file> [--mode=<name>] [--type="1 2 + 3"] [--fill="1000 12 1"] [--kind=<number>]
    Timer {
        readonly property var asked: Qt.application.arguments
        function value(name) {
            const found = asked.find(a => String(a).startsWith(name))
            return found ? String(found).slice(name.length) : ""
        }
        interval: 1200
        running: value("--shot=") !== ""
        onTriggered: window.contentItem.grabToImage(result => { result.saveToFile(value("--shot=")); Qt.quit() })
        Component.onCompleted: Qt.callLater(() => {
            if (value("--mode=")) window.mode = value("--mode=")
            if (value("--type=")) for (const key of value("--type=").split(" ")) window.press(key)
            if (value("--fill=")) value("--fill=").split(" ").forEach((text, box) => money.set(box, text))
            if (value("--kind=")) converter.kind = Number(value("--kind="))
            if (value("--amount=")) converter.typed = value("--amount=")
        })
    }
    Rectangle { anchors.fill: parent; color: window.paper; z: -1 }
}
