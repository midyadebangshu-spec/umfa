import QtQuick

// Sample files, so the window can be seen without building it: --sample=<name>
QtObject {
    property bool dark: true
    property string state: "reading"
    property string files: "[]"
    property string heading: ""
    property string stays: ""
    property bool any: false

    readonly property var samples: ({
        "ready": { state: "ready", heading: "3 files", any: true,
            stays: "Tracked changes, and anything typed in the document, stay",
            files: [{ name: "IMG_20261224_183012.jpg", says: "Camera or phone, Date and time, Location, Small preview picture", bad: false },
                    { name: "Offer letter.docx", says: "Author, title and dates, Program and company", bad: false },
                    { name: "Scan.pdf", says: "This kind of file is not supported yet", bad: true }] },
        "done": { state: "done", heading: "2 files", any: true, stays: "",
            files: [{ name: "IMG_20261224_183012.jpg", says: "Saved as IMG_20261224_183012 (clean).jpg", bad: false },
                    { name: "Holi.mp4", says: "Saved as Holi (clean).mp4", bad: false }] },
        "empty": { state: "ready", heading: "drawing.png", any: false, stays: "",
            files: [{ name: "drawing.png", says: "Nothing hidden to remove", bad: false }] }
    })

    function start() {
        const asked = Qt.application.arguments.map(String)
        if (asked.includes("--light")) dark = false
        const found = asked.find(a => a.startsWith("--sample="))
        const sample = samples[found ? found.slice(9) : "ready"] || samples.ready
        for (const key in sample) this[key] = key === "files" ? JSON.stringify(sample[key]) : sample[key]
    }
    function remove(replace) {
        console.log("remove, replace " + replace)
        const sample = samples.done
        files = JSON.stringify(sample.files)
        state = "done"
    }
    function poll() {}
}
