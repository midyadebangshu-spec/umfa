import QtQuick

// Sample results, so the screen can be seen without building it.
QtObject {
    property bool dark: true
    property string level: "Full"
    property string results: "[]"
    property bool indexing: false
    property bool keepOpen: true
    property string message: ""

    readonly property var samples: [
        ["Apps", "Files", "File Manager", "system-file-manager"],
        ["Apps", "Firefox", "Web Browser", "firefox"],
        ["Apps", "Thunderbird", "Mail Client", "thunderbird"],
        ["Settings", "Wi-Fi & Internet", "Settings", "network-wireless"],
        ["Settings", "Display & Monitor", "Settings", "preferences-desktop-display"],
        ["Settings", "Sound", "Settings", "preferences-desktop-sound"],
        ["Files", "Family photo.jpg", "Home/Pictures", "image-x-generic"],
        ["Files", "Project report.pdf", "Home/Documents", "application-pdf"],
        ["Files", "Downloads", "Home", "folder"]
    ]

    function start() {}
    function poll() {}
    function search(query) {
        const q = query.trim().toLowerCase()
        const rows = samples.filter(s => q && s[1].toLowerCase().includes(q))
            .map(s => ({ group: s[0], name: s[1], detail: s[2], icon: s[3] }))
        if (q) rows.push({ group: "Web", name: "Search the web for “" + query.trim() + "”", detail: "Opens DuckDuckGo in your browser", icon: "internet-web-browser" })
        results = JSON.stringify(rows)
    }
    function activate(row) {
        console.log("open " + JSON.parse(results)[row].name)
        return false
    }
}
