import QtQuick

// Sample results, so the screen can be seen without building it.
QtObject {
    property bool dark: true
    // preview.sh fills these in, so that the glass can be judged over the wallpaper
    property bool glass: false
    property string wallpaper: ""
    property string glassPane: ""
    property string backdrop: ""
    property string level: "Full"
    property string results: "[]"
    property bool indexing: false
    property bool keepOpen: true
    property string message: ""

    readonly property var samples: [
        ["App", "Files", "File Manager", "system-file-manager"],
        ["App", "Firefox", "Web Browser", "firefox"],
        ["App", "Thunderbird", "Mail Client", "thunderbird"],
        ["Setting", "Wi-Fi & Internet", "Settings", "network-wireless"],
        ["Setting", "Display & Monitor", "Settings", "preferences-desktop-display"],
        ["Setting", "Sound", "Settings", "preferences-desktop-sound"],
        ["File", "Family photo.jpg", "Home/Pictures", "image-x-generic"],
        ["File", "Project report.pdf", "Home/Documents", "application-pdf"],
        ["Folder", "Downloads", "Home", "folder"]
    ]
    readonly property var lately: [0, 1, 2, 5, 3]

    function start() { search("") }
    function poll() {}
    function search(query) {
        const q = query.trim().toLowerCase()
        const row = (s, copy) => ({ kind: s[0], name: s[1], detail: s[2], icon: s[3], copy: copy || "" })
        if (!q) { results = JSON.stringify(lately.map(i => row(samples[i]))); return }
        const rows = samples.filter(s => s[1].toLowerCase().includes(q)).map(s => row(s))
        // Only sums of two numbers here; the real box asks Calculator
        const sum = q.match(/^(\d+)\s*([-+*x\/])\s*(\d+)$/)
        if (sum) {
            const a = Number(sum[1]), b = Number(sum[3])
            const value = { "+": a + b, "-": a - b, "*": a * b, "x": a * b, "/": a / b }[sum[2]]
            rows.unshift(row(["Answer", value.toLocaleString(Qt.locale("en_US"), "f", value % 1 ? 4 : 0), a + " " + ({ "*": "×", "x": "×", "/": "÷", "-": "−" }[sum[2]] || sum[2]) + " " + b, ""], String(value)))
        }
        rows.push(row(["Web", "Search the web for “" + query.trim() + "”", "Opens DuckDuckGo in your browser", "internet-web-browser"]))
        results = JSON.stringify(rows)
    }
    function activate(index) {
        console.log("open " + JSON.parse(results)[index].name)
        return false
    }
}
