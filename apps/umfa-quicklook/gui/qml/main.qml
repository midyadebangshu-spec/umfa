import QtQuick
import QtQuick.Window
import org.umfa.quicklook

// A look at one file, without opening it. Space or Escape closes, Left and
// Right go through the folder, Enter opens the file in its app
Window {
    id: window
    width: 900
    height: 640
    minimumWidth: 480
    minimumHeight: 360
    visible: true
    title: file.name || "Quick Look"
    color: paper

    Backend { id: backend; Component.onCompleted: start() }
    Timer { interval: 50; repeat: true; running: true; onTriggered: backend.poll() }

    property var file: ({})
    // Pictures of the PDF's pages, by page number
    property var pictures: ({})
    Connections {
        target: backend
        function onStateChanged() {
            const next = JSON.parse(backend.state)
            window.pictures = ({})
            window.file = next
            // Start at the top, also when the next file is of the same kind
            pages.contentY = pages.originY - pages.topMargin
            rows.contentY = rows.originY - rows.topMargin
        }
        function onDrawn(page, picture) {
            const all = Object.assign({}, window.pictures)
            all[page] = picture
            window.pictures = all
        }
    }

    readonly property var look: file.look || ({})
    readonly property bool night: look.dark !== false
    readonly property color paper: night ? "#0E1014" : "#F3F4F7"
    readonly property color card: night ? "#171A22" : "#FFFFFF"
    readonly property color edge: night ? "#12FFFFFF" : "#0F14151A"
    readonly property color tonal: night ? "#242A36" : "#E4E7EC"
    readonly property color ink: night ? "#F1F3F6" : "#14151A"
    readonly property color muted: night ? "#9BA3AF" : "#5F6673"
    readonly property color accent: look.accent || "#FFCC00"

    readonly property string kind: file.problem ? "problem" : (file.kind || "")
    readonly property bool playable: kind === "audio" || kind === "video"

    function sizeText(bytes) {
        const units = ["bytes", "KB", "MB", "GB", "TB"]
        let n = bytes, i = 0
        while (n >= 1000 && i < units.length - 1) { n /= 1000; i++ }
        return (i === 0 || n >= 100 ? Math.round(n) : n.toFixed(1)) + " " + (bytes === 1 ? "byte" : units[i])
    }
    function things(n) { return n === 1 ? "1 item" : n + " items" }
    readonly property string details: {
        if (file.name === undefined) return ""
        const parts = [file.kindName]
        if (file.kind === "folder") parts.push(things(file.count))
        else parts.push(sizeText(file.size))
        if (file.pages > 0) parts.push(file.pages === 1 ? "1 page" : file.pages + " pages")
        if (picture.item && picture.item.status === Image.Ready && file.extension !== "svg")
            parts.push(picture.item.pixels.width + " × " + picture.item.pixels.height)
        if (file.modified > 0) parts.push(new Date(file.modified).toLocaleDateString(Qt.locale(), "d MMM yyyy"))
        return parts.join("  ·  ")
    }

    function open() { if (file.name) { backend.open(); Qt.quit() } }
    function scrollBy(amount) {
        const list = kind === "pdf" ? pages : kind === "folder" ? rows : kind === "text" ? paperScroll : null
        if (list) list.contentY = Math.max(list.originY - list.topMargin,
            Math.min(list.originY + list.contentHeight - list.height + list.bottomMargin, list.contentY + amount))
    }

    Item {
        anchors.fill: parent
        focus: true
        Keys.onPressed: event => {
            event.accepted = true
            switch (event.key) {
            case Qt.Key_Space:
            case Qt.Key_Escape: Qt.quit(); break
            case Qt.Key_Left: backend.step(-1); break
            case Qt.Key_Right: backend.step(1); break
            case Qt.Key_Up: window.scrollBy(-60); break
            case Qt.Key_Down: window.scrollBy(60); break
            case Qt.Key_PageUp: window.scrollBy(-(body.height - 40)); break
            case Qt.Key_PageDown: window.scrollBy(body.height - 40); break
            case Qt.Key_Return:
            case Qt.Key_Enter: window.open(); break
            case Qt.Key_K: if (window.playable && media.item) media.item.toggle(); break
            default: event.accepted = false
            }
        }
    }

    // The file's name and what it is
    Item {
        id: head
        width: parent.width
        height: 60
        Txt {
            x: 20; y: 10
            width: controls.x - 36
            text: window.file.name || ""
            elide: Text.ElideMiddle
            font.pixelSize: 15
            font.weight: Font.DemiBold
        }
        Txt {
            x: 20; y: 34
            width: controls.x - 36
            text: window.details
            color: window.muted
            font.pixelSize: 12
            elide: Text.ElideRight
        }
        Row {
            id: controls
            anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter }
            spacing: 8

            component Arrow: Rectangle {
                property alias mark: glyph.text
                property bool usable: true
                signal pressed()
                width: 32; height: 32; radius: 16
                color: area.containsMouse && usable ? window.tonal : "transparent"
                opacity: usable ? 1 : 0.35
                Txt { id: glyph; anchors.centerIn: parent; anchors.verticalCenterOffset: -2; font.pixelSize: 20 }
                MouseArea { id: area; anchors.fill: parent; hoverEnabled: true; onClicked: if (parent.usable) parent.pressed() }
            }
            Arrow { mark: "‹"; usable: (window.file.at || 1) > 1; onPressed: backend.step(-1); Accessible.name: "Previous file" }
            Txt {
                anchors.verticalCenter: parent.verticalCenter
                text: window.file.of > 0 ? window.file.at + " of " + window.file.of : ""
                color: window.muted
                font.pixelSize: 12
            }
            Arrow { mark: "›"; usable: (window.file.at || 1) < (window.file.of || 1); onPressed: backend.step(1); Accessible.name: "Next file" }
            Rectangle {
                width: 84; height: 32; radius: 16
                color: window.accent
                scale: press.pressed ? 0.97 : 1
                Txt { anchors.centerIn: parent; text: "Open"; color: "#14151A"; font.pixelSize: 12; font.weight: Font.DemiBold }
                MouseArea { id: press; anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: window.open() }
            }
        }
    }

    Rectangle {
        id: body
        anchors { fill: parent; topMargin: head.height; leftMargin: 12; rightMargin: 12; bottomMargin: 12 }
        radius: 12
        // Behind a PDF's white pages the panel is shaded, or their edges are lost
        color: window.kind === "pdf" && !window.night ? window.tonal : window.card
        border.width: 1
        border.color: window.edge
        clip: true

        // Pictures: shown at their own size when they fit, shrunk when not
        Loader {
            id: picture
            anchors { fill: parent; margins: 12 }
            sourceComponent: window.kind === "image" ? still : window.kind === "animation" ? moving : null
        }
        Component {
            id: still
            Item {
                readonly property int status: shown.status
                readonly property size pixels: Qt.size(shown.implicitWidth, shown.implicitHeight)
                Image {
                    id: shown
                    // A drawing (SVG) may be enlarged to fill; a photograph never
                    readonly property real fit: implicitWidth > 0 ? Math.min(window.file.extension === "svg" ? 100 : 1,
                        parent.width / implicitWidth, parent.height / implicitHeight) : 0
                    anchors.centerIn: parent
                    width: implicitWidth * fit
                    height: implicitHeight * fit
                    source: window.file.address
                    asynchronous: true
                    autoTransform: true
                    cache: false
                    mipmap: true
                }
            }
        }
        Component {
            id: moving
            Item {
                readonly property int status: shown.status
                readonly property size pixels: Qt.size(shown.implicitWidth, shown.implicitHeight)
                AnimatedImage {
                    id: shown
                    readonly property real fit: implicitWidth > 0 ? Math.min(1, parent.width / implicitWidth, parent.height / implicitHeight) : 0
                    anchors.centerIn: parent
                    width: implicitWidth * fit
                    height: implicitHeight * fit
                    source: window.file.address
                    asynchronous: true
                }
            }
        }
        Txt {
            anchors.centerIn: parent
            visible: picture.item !== null && picture.item.status === Image.Error
            text: "This picture can't be shown"
            color: window.muted
        }

        Flickable {
            id: paperScroll
            anchors { fill: parent; margins: 1 }
            visible: window.kind === "text"
            contentHeight: words.height + 32
            boundsBehavior: Flickable.StopAtBounds
            clip: true
            readonly property bool code: ["", "txt", "md", "rtf", "csv"].indexOf(window.file.extension || "") < 0
            onVisibleChanged: contentY = 0
            Txt {
                id: words
                x: 20; y: 16
                width: parent.width - 40
                text: window.kind === "text" ? window.file.text + (window.file.cut ? "\n\n… the rest is not shown" : "") : ""
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                elide: Text.ElideNone
                lineHeight: 1.35
                font.family: paperScroll.code ? "monospace" : "Inter"
                onTextChanged: paperScroll.contentY = 0
            }
        }

        ListView {
            id: pages
            anchors { fill: parent; margins: 1 }
            visible: window.kind === "pdf"
            model: window.kind === "pdf" ? window.file.pages : 0
            spacing: 12
            topMargin: 12
            bottomMargin: 12
            boundsBehavior: Flickable.StopAtBounds
            clip: true
            cacheBuffer: 200
            delegate: Item {
                id: sheet
                required property int index
                width: pages.width
                height: page.height
                // Asked for again when another PDF takes this one's place
                property int serial: window.file.serial || 0
                function ask() { if (window.pictures[index] === undefined) backend.render(index) }
                Component.onCompleted: ask()
                onSerialChanged: ask()
                Rectangle {
                    id: page
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: Math.min(pages.width - 32, 700)
                    height: width * (window.file.ratio || 1.414)
                    color: "#FFFFFF"
                    Image {
                        anchors.fill: parent
                        source: window.pictures[sheet.index] || ""
                        fillMode: Image.PreserveAspectFit
                        asynchronous: true
                        cache: false
                    }
                    Txt {
                        anchors.centerIn: parent
                        visible: window.pictures[sheet.index] === undefined
                        text: "Page " + (sheet.index + 1)
                        color: "#5F6673"
                    }
                }
            }
        }

        ListView {
            id: rows
            anchors { fill: parent; margins: 1 }
            visible: window.kind === "folder"
            model: window.kind === "folder" ? window.file.entries : []
            topMargin: 6
            bottomMargin: 6
            boundsBehavior: Flickable.StopAtBounds
            clip: true
            delegate: Item {
                required property var modelData
                width: rows.width
                height: 33
                // A folder has a tab, a file a turned corner
                Item {
                    x: 16; y: 8
                    width: 18; height: 16
                    Rectangle { visible: modelData.folder; width: 8; height: 5; radius: 2; color: window.muted }
                    Rectangle {
                        x: modelData.folder ? 0 : 2; y: modelData.folder ? 3 : 0
                        width: modelData.folder ? 18 : 13; height: modelData.folder ? 13 : 16
                        radius: 3
                        color: modelData.folder ? window.muted : "transparent"
                        border.width: modelData.folder ? 0 : 1.5
                        border.color: window.muted
                    }
                }
                Txt { x: 44; width: parent.width - 140; anchors.verticalCenter: parent.verticalCenter; text: modelData.name; elide: Text.ElideMiddle }
                Txt {
                    anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter }
                    text: modelData.folder ? "" : window.sizeText(modelData.size)
                    color: window.muted
                    font.pixelSize: 12
                }
            }
            footer: Txt {
                x: 44
                height: visible ? 33 : 0
                visible: window.file.cut === true
                verticalAlignment: Text.AlignVCenter
                text: "… and " + (window.file.count - rows.count) + " more"
                color: window.muted
            }
        }
        Txt {
            anchors.centerIn: parent
            visible: window.kind === "folder" && window.file.count === 0
            text: "This folder is empty"
            color: window.muted
        }

        Loader {
            id: media
            anchors.fill: parent
            // No player bar under "This can't be played"
            visible: item === null || !item.failed
            // Made afresh for each file, so that the one before stops
            readonly property string wanted: window.playable ? window.file.address : ""
            onWantedChanged: {
                source = ""
                if (wanted !== "")
                    setSource("Media.qml", { source: wanted, video: window.kind === "video", ink: window.ink,
                        muted: window.muted, accent: window.accent, tonal: window.tonal })
            }
        }

        // Nothing to draw: say what the file is
        Column {
            anchors.centerIn: parent
            width: parent.width - 48
            spacing: 8
            visible: window.kind === "other" || window.kind === "problem"
                || (window.playable && (media.status === Loader.Error || (media.item !== null && media.item.failed)))
            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter
                width: 72; height: 88; radius: 10
                color: window.tonal
                Txt {
                    anchors.centerIn: parent
                    width: parent.width - 8
                    horizontalAlignment: Text.AlignHCenter
                    text: (window.file.extension || "").toUpperCase().slice(0, 5)
                    font.weight: Font.DemiBold
                    color: window.muted
                }
            }
            Txt {
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                text: window.file.problem ? window.file.problem
                    : window.playable ? "This can't be played here. Press Open" : "No preview for this kind of file"
                color: window.muted
                wrapMode: Text.Wrap
                elide: Text.ElideNone
            }
        }
    }

    // Pictures the window for checking: --shot=<file>
    Timer {
        function value(name) {
            const found = Qt.application.arguments.find(a => String(a).startsWith(name))
            return found ? String(found).slice(name.length) : ""
        }
        interval: 2000
        running: value("--shot=") !== ""
        onTriggered: window.contentItem.grabToImage(r => { r.saveToFile(value("--shot=")); Qt.quit() })
    }
}
