import QtQuick
import QtQuick.Window
import org.umfa.settings

// Settings, after branding/screens/settings-dark.png
Window {
    id: window
    width: 940
    height: 640
    minimumWidth: 800
    minimumHeight: 540
    visible: true
    title: "Settings"
    color: paper

    Backend { id: backend; Component.onCompleted: start() }
    Timer { interval: 60; repeat: true; running: backend.busy; onTriggered: backend.poll() }
    // What was changed elsewhere, such as the volume keys or Quick Settings
    Timer { interval: 4000; repeat: true; running: window.active && !backend.busy; onTriggered: backend.refresh() }
    onActiveChanged: if (active && !backend.busy && system.seq !== undefined) backend.refresh()

    readonly property bool night: backend.dark
    readonly property color paper: night ? "#0E1014" : "#F3F4F7"
    readonly property color card: night ? "#171A22" : "#FFFFFF"      // raised pieces
    readonly property color edge: night ? "#12FFFFFF" : "#0F14151A"
    readonly property color line: night ? "#242935" : "#E9EBEF"
    readonly property color tonal: night ? "#242A36" : "#ECEEF2"
    readonly property color ink: night ? "#F1F3F6" : "#14151A"
    readonly property color muted: night ? "#9BA3AF" : "#5F6673"
    readonly property color accent: system.accent || "#FFCC00"
    // 0 when the person has turned animations off
    readonly property real motion: system.animations === false ? 0 : 1

    // The computer as last read, with what has been asked for since laid over it.
    // Empty until the first reading; a part that is null is not on this computer
    property var system: ({})
    Connections {
        target: backend
        function onStateChanged() { window.system = JSON.parse(backend.state) }
    }

    // The picture of the wallpaper in use, for the sidebar's glass and the little desktops
    readonly property string wallpaperPicture: {
        const all = system.wallpapers || []
        return (all.find(w => w.path === system.wallpaper) || all[0] || {}).picture || ""
    }

    function change(key, value) {
        // Shown at once; the next reading says what really happened
        const next = JSON.parse(JSON.stringify(system))
        if (key === "wifi" && next.wifi) next.wifi.on = value === "on"
        else if (key === "bluetooth" && next.bluetooth) next.bluetooth.on = value === "on"
        else if (key === "mute" && next.volume) next.volume.muted = value === "on"
        else if (key === "volume" && next.volume) { next.volume.percent = Number(value); next.volume.muted = false }
        else if (key === "power" && next.power) next.power.now = value
        else if (key === "night" || key === "animations" || key === "recent") next[key] = value === "on"
        else if (key === "brightness" || key === "lock" || key === "scale" || key === "pointer") next[key] = Number(value)
        else if (key === "theme" || key === "accent" || key === "wallpaper" || key === "dns") next[key] = value
        else if (key.startsWith("addresses:") && next.addresses) next.addresses.forEach(n => { if ("addresses:" + n.id === key) n.on = value === "on" })
        system = next
        backend.change(key, String(value))
    }
    function flip(key, on) { change(key, on ? "on" : "off") }
    function openPage(what) { backend.openPage(what) }
    function phone(what, id, files) { backend.phone(what, id || "", files || "") }
    function chooseFiles(id) { picker.active = false; picker.setSource("FilePick.qml", { device: id }); picker.active = true }
    Loader { id: picker; active: false }
    // "ok" or why not, once a password change has been tried
    readonly property string answer: backend.answer
    function changeDiskPassword(current, newPassword, again) { backend.changeDiskPassword(current, newPassword, again) }

    readonly property var sections: [
        ["appearance", "Appearance", "Make Umfa look the way you like."],
        ["display", "Display", "Brightness, night light and your screens."],
        ["network", "Network", "Wi-Fi and Bluetooth."],
        ["phone", "Phone", "Pair your phone over Wi-Fi, then ring it or send it files."],
        ["sound", "Sound", "How loud, and through what."],
        ["privacy", "Privacy", "Umfa collects nothing about you. Here is what that means."],
        ["apps", "Apps", "What opens what, and where to get more."],
        ["accounts", "Accounts", "Who uses this computer."],
        ["power", "Power", "Battery, speed and sleep."],
        ["about", "About", "This computer and what it runs."]
    ]
    // What can be searched for: the words, and the page they are on
    readonly property var index: [
        ["Theme: light, dark or automatic", "appearance"], ["Wallpaper and background picture", "appearance"],
        ["Accent colour", "appearance"], ["Animations", "appearance"], ["Hide the deck", "appearance"],
        ["Brightness", "display"], ["Night light", "display"], ["Resolution, scaling and screens", "display"],
        ["Bigger text, icons and buttons", "display"], ["Pointer size", "display"], ["Magnifier and zoom", "display"],
        ["Wi-Fi network", "network"], ["Bluetooth devices", "network"],
        ["Pair a phone", "phone"], ["Ring your phone", "phone"], ["Send files to your phone", "phone"],
        ["Volume and mute", "sound"], ["Speakers, headphones and microphone", "sound"],
        ["Telemetry and data collection", "privacy"], ["Recent files and history", "privacy"], ["Lock screen", "privacy"],
        ["Private Wi-Fi address (MAC)", "privacy"], ["Private DNS, encrypted lookups", "privacy"],
        ["Firewall", "privacy"], ["App permissions: files and camera", "privacy"], ["Encrypted folders (vaults)", "privacy"],
        ["Disk encryption and its password", "privacy"],
        ["Default apps: browser, mail, files", "apps"], ["Install apps", "apps"],
        ["Users and passwords", "accounts"],
        ["Power mode and performance", "power"], ["Battery", "power"], ["Sleep and lid", "power"],
        ["Version, processor, memory and storage", "about"]
    ]
    property string section: "appearance"
    property string words: ""
    readonly property var found: {
        const wanted = words.trim().toLowerCase().split(/\s+/).filter(w => w !== "")
        return wanted.length ? index.filter(e => wanted.every(w => e[0].toLowerCase().includes(w))) : []
    }
    function go(name) {
        section = name
        words = ""
        side.field.text = ""
    }

    Sidebar { id: side; anchors { top: parent.top; bottom: parent.bottom; left: parent.left } }
    Shortcut { sequences: [StandardKey.Find]; onActivated: side.field.forceActiveFocus() }

    Item {
        id: stage
        anchors { left: side.right; right: parent.right; top: parent.top; bottom: parent.bottom }

        readonly property bool searching: window.words.trim() !== ""
        AppearancePage { current: !stage.searching && window.section === "appearance" }
        DisplayPage { current: !stage.searching && window.section === "display" }
        NetworkPage { current: !stage.searching && window.section === "network" }
        PhonePage { current: !stage.searching && window.section === "phone" }
        SoundPage { current: !stage.searching && window.section === "sound" }
        PrivacyPage { current: !stage.searching && window.section === "privacy" }
        AppsPage { current: !stage.searching && window.section === "apps" }
        AccountsPage { current: !stage.searching && window.section === "accounts" }
        PowerPage { current: !stage.searching && window.section === "power" }
        AboutPage { current: !stage.searching && window.section === "about" }

        Page {
            current: stage.searching
            name: ""
            heading: "Search"
            blurb: window.found.length ? "Choose one to go there." : "Nothing by that name. Try another word, or see all of KDE's settings."
            Card {
                visible: window.found.length > 0
                Repeater {
                    model: window.found
                    Setting {
                        required property var modelData
                        icon: modelData[1]
                        title: modelData[0]
                        detail: window.sections.find(s => s[0] === modelData[1])[1]
                        Pill { text: "Show"; onClicked: window.go(modelData[1]) }
                    }
                }
            }
            Pill { visible: window.found.length === 0; text: "Open all settings"; onClicked: window.openPage("all") }
        }
    }

    // What could not be done
    Rectangle {
        id: toast
        anchors { horizontalCenter: stage.horizontalCenter; bottom: parent.bottom; bottomMargin: 24 }
        width: said.implicitWidth + 32
        height: 40
        radius: 20
        color: window.ink
        opacity: hide.running ? 1 : 0
        visible: opacity > 0
        Behavior on opacity { NumberAnimation { duration: 200 * window.motion } }
        Txt { id: said; anchors.centerIn: parent; text: backend.message; color: window.paper; font.pixelSize: 13 }
        Timer { id: hide; interval: 4000 }
        Connections { target: backend; function onMessageChanged() { if (backend.message !== "") hide.restart(); else hide.stop() } }
    }

    // Pictures the window for checking: --page=<name> --shot=<file>
    Timer {
        readonly property var asked: Qt.application.arguments
        function value(name) {
            const found = asked.find(a => String(a).startsWith(name))
            return found ? String(found).slice(name.length) : ""
        }
        interval: 800
        // Not before the computer has been read
        running: value("--shot=") !== "" && window.system.seq !== undefined
        onTriggered: window.contentItem.grabToImage(result => { result.saveToFile(value("--shot=")); Qt.quit() })
        Component.onCompleted: {
            if (value("--page=")) window.section = value("--page=")
            if (value("--search=")) window.words = value("--search=")
        }
    }
    // The window's colour is not part of the picture, so it is drawn too
    Rectangle { anchors.fill: parent; color: window.paper; z: -1 }
}
