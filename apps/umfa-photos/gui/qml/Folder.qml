import QtQuick
import QtQuick.Controls.impl

// Every photo of a folder, by the day it was taken
FocusScope {
    id: folder
    property string term: ""
    // Where each photo shown is in the whole list
    readonly property var shown: {
        const want = term.trim().toLowerCase()
        const found = []
        app.photos.forEach((p, i) => { if (want === "" || p.name.toLowerCase().includes(want)) found.push(i) })
        return found
    }
    readonly property int columns: Math.max(1, Math.floor((grid.width + 6) / 134))
    // A day's name, then its photos, a row at a time
    readonly property var rows: {
        const out = []
        let day = "", row = null
        for (const i of shown) {
            const d = app.photos[i].day, key = d.join("-")
            if (key !== day) {
                day = key
                row = null
                const date = new Date(d[0], d[1] - 1, d[2])
                out.push({ head: Qt.formatDate(date, d[0] === new Date().getFullYear() ? "dddd d MMMM" : "dddd d MMMM yyyy") })
            }
            if (!row || row.items.length >= columns) {
                row = { head: "", items: [] }
                out.push(row)
            }
            row.items.push(i)
        }
        return out
    }

    function reveal() {
        const at = rows.findIndex(r => r.items && r.items.indexOf(app.current) >= 0)
        if (at >= 0) grid.positionViewAtIndex(at, ListView.Contain)
    }
    onVisibleChanged: if (visible) Qt.callLater(reveal)
    Connections {
        target: app
        function onFolderNameChanged() { folder.term = ""; search.text = ""; grid.positionViewAtBeginning() }
    }

    function move(by) {
        if (!shown.length) return
        const at = shown.indexOf(app.current)
        app.current = shown[at < 0 ? 0 : Math.max(0, Math.min(shown.length - 1, at + by))]
        reveal()
    }
    Keys.onLeftPressed: move(-1)
    Keys.onRightPressed: move(1)
    Keys.onUpPressed: move(-columns)
    Keys.onDownPressed: move(columns)
    Keys.onReturnPressed: if (shown.indexOf(app.current) >= 0) app.show_(app.current)

    Rectangle {
        id: side
        width: 188; height: parent.height
        color: app.card
        ListView {
            x: 10; y: 14; width: 168; height: parent.height - 28
            spacing: 2
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: app.places.concat([{ id: "", label: "", icon: "" }, { id: "open", label: "Open folder…", icon: "folder" }, { id: "bin", label: "Bin", icon: "bin" }])
            delegate: Item {
                required property var modelData
                width: 168; height: modelData.label ? 34 : 13
                readonly property bool here: modelData.here === true
                activeFocusOnTab: modelData.label !== ""
                Accessible.role: Accessible.Button
                Accessible.name: modelData.label
                function go() {
                    if (modelData.id === "open") app.chooseFolder()
                    else if (modelData.id === "bin") app.showBin()
                    else app.open(modelData.id)
                    folder.forceActiveFocus()
                }
                Keys.onReturnPressed: go()
                Keys.onSpacePressed: go()
                Rectangle { visible: !parent.modelData.label; anchors.centerIn: parent; width: parent.width - 16; height: 1; color: app.line }
                Rectangle {
                    visible: parent.modelData.label !== ""
                    anchors.fill: parent; radius: 10
                    color: parent.here || press.containsMouse ? app.tonal : "transparent"
                    border.width: parent.activeFocus ? 2 : 0
                    border.color: app.ink
                }
                IconImage {
                    visible: parent.modelData.label !== ""
                    x: 10; anchors.verticalCenter: parent.verticalCenter
                    width: 16; height: 16; sourceSize: Qt.size(16, 16)
                    source: parent.modelData.icon ? "icons/" + parent.modelData.icon + ".svg" : ""
                    color: parent.here ? app.ink : app.muted
                }
                Txt { x: 36; width: parent.width - 44; anchors.verticalCenter: parent.verticalCenter; text: parent.modelData.label; font.weight: parent.here ? Font.DemiBold : Font.Normal }
                MouseArea { id: press; anchors.fill: parent; enabled: parent.modelData.label !== ""; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: parent.go() }
            }
        }
    }

    Item {
        x: side.width + 22; width: parent.width - side.width - 44; height: parent.height
        Txt { id: heading; y: 16; width: Math.min(implicitWidth, parent.width - 380); text: app.folderName; font.pixelSize: 22; font.weight: Font.DemiBold }
        Txt {
            x: heading.width + 10; anchors.baseline: heading.baseline
            text: app.photos.length === 1 ? "1 photo" : app.photos.length + " photos"
            color: app.muted; font.pixelSize: 12
        }
        Row {
            anchors.right: parent.right; y: 15; spacing: 8
            Rectangle {
                width: 168; height: 32; radius: 16; color: app.tonal
                IconImage { x: 12; anchors.verticalCenter: parent.verticalCenter; width: 14; height: 14; sourceSize: Qt.size(14, 14); source: "icons/search.svg"; color: app.muted }
                TextInput {
                    id: search
                    anchors { fill: parent; leftMargin: 34; rightMargin: 12 }
                    verticalAlignment: TextInput.AlignVCenter
                    color: app.ink
                    font.family: "Inter"; font.pixelSize: 12
                    clip: true
                    activeFocusOnTab: true
                    Accessible.name: "Search by name"
                    onTextChanged: folder.term = text
                    Keys.onEscapePressed: { text = ""; folder.forceActiveFocus() }
                    Keys.onReturnPressed: if (folder.shown.length) app.show_(folder.shown[0])
                    Txt { anchors.verticalCenter: parent.verticalCenter; text: "Search by name"; color: app.muted; font.pixelSize: 12; visible: search.text === "" }
                }
            }
            Button { text: "Slideshow"; enabled: app.photos.length > 0; onClicked: app.startSlideshow() }
        }

        ListView {
            id: grid
            y: 60; width: parent.width; height: parent.height - y
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: folder.rows
            delegate: Item {
                id: line
                required property var modelData
                width: grid.width
                height: modelData.head ? 32 : 100
                Txt { visible: line.modelData.head !== ""; anchors.bottom: parent.bottom; anchors.bottomMargin: 8; text: line.modelData.head; font.weight: Font.DemiBold }
                Row {
                    y: 3; spacing: 6
                    Repeater {
                        model: line.modelData.items || []
                        delegate: Item {
                            required property int modelData
                            readonly property var photo: app.photos[modelData] || null
                            width: 128; height: 94
                            Accessible.role: Accessible.Button
                            Accessible.name: photo ? photo.name : ""
                            // The one last looked at
                            Rectangle { visible: parent.modelData === app.current; anchors.fill: parent; anchors.margins: -3; radius: 13; color: "transparent"; border.width: 2; border.color: app.ink }
                            Thumb { anchors.fill: parent; corner: 10; source: parent.photo ? parent.photo.url : "" }
                            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: app.show_(parent.modelData) }
                        }
                    }
                }
            }
        }

        // Nothing to show
        Column {
            visible: folder.shown.length === 0
            anchors.centerIn: parent
            spacing: 10
            Txt {
                anchors.horizontalCenter: parent.horizontalCenter
                text: folder.term !== "" ? "No photo has that name." : app.folderName === "Favourites" ? "No favourites yet" : "No photos here"
                font.pixelSize: 15; font.weight: Font.DemiBold
            }
            Txt {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: folder.term === ""
                text: app.folderName === "Favourites" ? "Press the heart on a photo to keep it here." : "Open another folder to look there."
                color: app.muted
            }
            Button { anchors.horizontalCenter: parent.horizontalCenter; visible: folder.term === "" && app.folderName !== "Favourites"; text: "Open folder"; main: true; onClicked: app.chooseFolder() }
        }
    }
}
