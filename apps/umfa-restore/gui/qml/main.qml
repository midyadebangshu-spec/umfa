import QtQuick
import QtQuick.Window
import org.umfa.restore

// The restore points, and going back to one
Window {
    id: window
    width: 900
    height: 640
    minimumWidth: 720
    minimumHeight: 480
    visible: true
    title: "Restore"
    color: paper

    Backend { id: backend; Component.onCompleted: start() }
    Timer { interval: 100; repeat: true; running: true; onTriggered: backend.poll() }

    property var reading: ({})
    Connections { target: backend; function onStateChanged() { window.reading = JSON.parse(backend.state) } }

    readonly property var points: reading.points || []
    readonly property bool ready: reading.available !== undefined
    readonly property bool pending: reading.pending === true
    readonly property var look: reading.look || ({})
    readonly property bool night: look.dark !== false
    readonly property color paper: night ? "#0E1014" : "#F3F4F7"
    readonly property color card: night ? "#171A22" : "#FFFFFF"
    readonly property color edge: night ? "#12FFFFFF" : "#0F14151A"
    readonly property color line: night ? "#242935" : "#E9EBEF"
    readonly property color tonal: night ? "#242A36" : "#ECEEF2"
    readonly property color ink: night ? "#F1F3F6" : "#14151A"
    readonly property color muted: night ? "#9BA3AF" : "#5F6673"
    readonly property color accent: look.accent || "#FFCC00"
    readonly property real motion: look.motion === false ? 0 : 1

    // What is being asked about: a point, "undo", or nothing
    property var asking: null

    function when(date) {
        const at = new Date(String(date).replace(" ", "T"))
        const days = Math.round((new Date().setHours(0, 0, 0, 0) - new Date(at).setHours(0, 0, 0, 0)) / 86400000)
        const day = days === 0 ? "Today" : days === 1 ? "Yesterday" : Qt.formatDate(at, at.getFullYear() === new Date().getFullYear() ? "d MMMM" : "d MMMM yyyy")
        return day + ", " + Qt.formatTime(at, "HH:mm")
    }

    Txt { x: 24; y: 18; text: "Restore"; font.pixelSize: 22; font.weight: Font.DemiBold }
    Txt {
        x: 24; y: 52
        text: "Take your system back to how it was. The files in your Home folder stay as they are."
        color: window.muted
    }
    Button {
        anchors { right: parent.right; rightMargin: 24 }
        y: 20
        text: "Save a point now"
        visible: window.ready && window.reading.available && !window.pending
        enabled: !backend.busy && window.asking === null
        onClicked: backend.save()
    }

    // Done, and waiting for the restart
    Rectangle {
        id: restartBar
        x: 24; y: 84
        width: parent.width - 48
        height: window.pending ? 52 : 0
        visible: window.pending
        radius: 14
        color: window.card
        border.color: window.edge
        Txt { x: 16; anchors.verticalCenter: parent.verticalCenter; text: "Done. Restart the computer to finish."; font.weight: Font.DemiBold }
        Button {
            anchors { right: parent.right; rightMargin: 11; verticalCenter: parent.verticalCenter }
            text: "Restart"
            main: true
            onClicked: backend.restart()
        }
    }

    Rectangle {
        id: sheet
        anchors { fill: parent; leftMargin: 24; rightMargin: 24; topMargin: window.pending ? 148 : 84; bottomMargin: undoRow.visible ? 56 : 24 }
        radius: 14
        color: window.card
        border.color: window.edge
        visible: window.points.length > 0

        ListView {
            id: list
            anchors { fill: parent; margins: 6 }
            clip: true
            model: window.points
            boundsBehavior: Flickable.StopAtBounds
            activeFocusOnTab: true
            focus: true
            highlightMoveDuration: 190 * window.motion
            highlight: Rectangle { radius: 10; color: window.tonal }
            Keys.onReturnPressed: if (!window.pending && currentIndex >= 0) window.asking = window.points[currentIndex]
            delegate: Item {
                id: row
                required property var modelData
                required property int index
                width: list.width
                height: 52
                HoverHandler { onHoveredChanged: if (hovered) list.currentIndex = row.index }
                TapHandler { onTapped: list.currentIndex = row.index }
                Txt {
                    x: 14; y: row.modelData.detail ? 8 : 17
                    width: parent.width - 290
                    text: row.modelData.title
                    font.weight: Font.DemiBold
                }
                Txt {
                    x: 14; y: 28
                    width: parent.width - 290
                    text: row.modelData.detail
                    color: window.muted
                    font.pixelSize: 12
                }
                Txt {
                    anchors { right: parent.right; rightMargin: 120; verticalCenter: parent.verticalCenter }
                    text: window.when(row.modelData.date)
                    color: window.muted
                    font.pixelSize: 12
                }
                Button {
                    anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
                    text: "Restore"
                    visible: !window.pending && (list.currentIndex === row.index || activeFocus)
                    enabled: !backend.busy
                    onClicked: window.asking = row.modelData
                }
            }
        }
    }

    // Nothing to show, and why
    Column {
        anchors.centerIn: parent
        width: 460
        spacing: 8
        visible: window.points.length === 0 && !window.pending
        Txt {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            font.pixelSize: 15
            font.weight: Font.DemiBold
            text: !window.ready ? "Looking…" : !window.reading.available ? "Restore isn't available here"
                : window.reading.problem ? "The restore points could not be read" : "No restore points yet"
        }
        Txt {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.WordWrap
            color: window.muted
            visible: window.ready
            text: !window.reading.available ? "It works on Umfa installed the standard way, on a Btrfs disk. It does not work when trying Umfa from a USB stick."
                : window.reading.problem || "One is made before every update and install. You can also save one now."
        }
    }

    Row {
        id: undoRow
        x: 24
        anchors { bottom: parent.bottom; bottomMargin: 14 }
        spacing: 12
        visible: window.reading.canUndo === true && !window.pending
        Txt { anchors.verticalCenter: parent.verticalCenter; text: "This system was restored earlier."; color: window.muted }
        Button { text: "Undo that restore"; enabled: !backend.busy; onClicked: window.asking = "undo" }
    }

    // What could not be done
    Rectangle {
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 40 }
        width: Math.min(parent.width - 48, said.implicitWidth + 32)
        height: 40
        radius: 20
        color: window.ink
        visible: backend.message !== ""
        Txt { id: said; anchors.centerIn: parent; width: parent.width - 32; horizontalAlignment: Text.AlignHCenter; text: backend.message; color: window.paper }
    }

    // Ask before going back
    Rectangle {
        anchors.fill: parent
        visible: window.asking !== null
        color: "#99000000"
        onVisibleChanged: if (visible) cancel.forceActiveFocus(); else list.forceActiveFocus()
        Keys.onEscapePressed: window.asking = null
        MouseArea { anchors.fill: parent; hoverEnabled: true }
        Rectangle {
            anchors.centerIn: parent
            width: 460
            height: words.height + 40
            radius: 16
            color: window.card
            border.color: window.edge
            Column {
                id: words
                x: 24; y: 20
                width: parent.width - 48
                spacing: 12
                Txt {
                    width: parent.width
                    wrapMode: Text.WordWrap
                    font.pixelSize: 17
                    font.weight: Font.DemiBold
                    text: window.asking === null ? "" : window.asking === "undo" ? "Undo the last restore?"
                        : "Go back to " + window.when(window.asking.date) + "?"
                }
                Txt {
                    width: parent.width
                    wrapMode: Text.WordWrap
                    color: window.muted
                    text: window.asking === "undo"
                        ? "The system and apps return to how they were just before you restored. The files in your Home folder stay as they are."
                        : "The system and its apps go back to that moment. Anything installed or changed since then is undone. The files in your Home folder stay as they are."
                }
                Txt {
                    width: parent.width
                    wrapMode: Text.WordWrap
                    color: window.muted
                    text: "You will need your password, and then a restart."
                }
                Row {
                    anchors.right: parent.right
                    spacing: 10
                    Button { id: cancel; text: "Cancel"; onClicked: window.asking = null; KeyNavigation.tab: confirm }
                    Button {
                        id: confirm
                        text: window.asking === "undo" ? "Undo restore" : "Restore"
                        main: true
                        KeyNavigation.tab: cancel
                        onClicked: {
                            if (window.asking === "undo") backend.undo()
                            else backend.restore(window.asking.number)
                            window.asking = null
                        }
                    }
                }
            }
        }
    }

    // Pictures the window for checking: --shot=<file>, with --ask to show the question
    Timer {
        function value(name) {
            const found = Qt.application.arguments.find(a => String(a).startsWith(name))
            return found ? String(found).slice(name.length) : ""
        }
        interval: 1500
        running: value("--shot=") !== ""
        property bool asked: false
        repeat: true
        onTriggered: {
            if (!asked && Qt.application.arguments.indexOf("--ask") >= 0) { window.asking = window.points[1]; asked = true; return }
            running = false
            window.contentItem.grabToImage(r => { r.saveToFile(value("--shot=")); Qt.quit() })
        }
    }
}
