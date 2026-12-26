import QtQuick

// Sample files, so the dialog can be seen without building it: --sample=<name>
QtObject {
    property bool dark: true
    property string state: ""
    property string fileName: ""
    property string detail: ""
    property string message: ""
    property string suggestionTitle: ""
    property string suggestionText: ""
    property string suggestionButton: ""
    readonly property string warning: "Not every Windows program works. One you run here can read and change your files, like any program of yours. Only run it if you trust where it came from."

    readonly property var samples: ({
        "program": { state: "ready", fileName: "PhotoFrameMaker.exe", detail: "Windows program · 48 MB · in Downloads" },
        "alternative": { state: "ready", fileName: "vlc-3.0.21-win64.exe", detail: "Windows program · 44 MB · in Downloads",
            suggestionTitle: "Use VLC instead", suggestionText: "This looks like VLC. A version made for Linux works better than this one.", suggestionButton: "Get VLC" },
        "unneeded": { state: "ready", fileName: "ccsetup630.exe", detail: "Windows program · 82 MB · in Downloads",
            suggestionTitle: "You do not need this", suggestionText: "This looks like a tool for looking after Windows. There is nothing for it to do on Umfa." },
        "nowine": { state: "nowine", fileName: "setup.msi", detail: "Windows installer · 12 MB · in Downloads",
            message: "Wine, which runs Windows programs, is not installed on this computer. Install it from Discover, then open this file again." },
        "broken": { state: "stopped", fileName: "game-setup.exe", detail: "Unknown file · 3 KB · in Downloads",
            message: "This does not look like a Windows program. It may be damaged, or only partly downloaded." },
        "failed": { state: "failed", fileName: "OldScanner.exe", detail: "Windows program · 6 MB · in Downloads",
            message: "It closed again straight away. It may not work with Wine." }
    })

    function start() {
        const asked = Qt.application.arguments.map(String)
        if (asked.includes("--light")) dark = false
        const found = asked.find(a => a.startsWith("--sample="))
        const sample = samples[found ? found.slice(9) : "alternative"] || samples.alternative
        for (const key in sample) this[key] = sample[key]
    }
    function run() {
        console.log("run " + fileName)
        state = "starting"
        message = "Starting with Wine. The first time can take a minute."
    }
    function takeSuggestion() { console.log("take " + suggestionButton); return false }
    function openDiscover() { console.log("open Discover"); return false }
    function poll() { return false }
}
