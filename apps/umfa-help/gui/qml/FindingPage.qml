import QtQuick
import QtQuick.Dialogs

// One check's page: where the path breaks, what that means, and what to press
Item {
    id: page
    property var found: ({})
    property string which       // the check's name, "sound", "printer"…
    property bool busy: false
    // What to say while a trial runs
    property string saying
    onBusyChanged: if (!busy) saying = ""
    signal asked(string what)
    signal wanted(string where)

    // A list is either picked from, or each of its lines switched on and off
    readonly property var items: found.items || []
    readonly property bool switches: items.length > 0 && items[0][2] !== null
    readonly property var shown: items.filter(item => item[1].toLowerCase().indexOf(filter.text.toLowerCase()) >= 0)

    Txt { visible: !page.found.checked; anchors.centerIn: parent; text: "Checking…"; color: window.muted }

    Flickable {
        anchors.fill: parent
        visible: !!page.found.checked
        contentHeight: column.height
        boundsBehavior: Flickable.StopAtBounds
        clip: true

        Column {
            id: column
            width: parent.width
            spacing: 18

            Txt { width: parent.width; text: page.found.title || ""; font.pixelSize: 22; font.weight: Font.DemiBold }
            Way { visible: stops.length > 0; width: parent.width; stops: page.found.stops || [] }
            Rectangle {
                width: parent.width; height: said.height + 38; radius: 14; color: window.card
                Column {
                    id: said
                    x: 20; y: 18; width: parent.width - 40; spacing: 8
                    Txt { width: parent.width; text: page.found.head || ""; font.weight: Font.DemiBold }
                    Txt { width: parent.width; visible: text !== ""; text: page.found.detail || ""; color: window.muted }
                    Repeater {
                        model: page.found.steps || []
                        delegate: Item {
                            id: step
                            required property string modelData
                            required property int index
                            width: said.width; height: Math.max(26, words.height)
                            Rectangle { width: 26; height: 26; radius: 13; color: window.tonal
                                        Txt { anchors.centerIn: parent; text: step.index + 1; font.pixelSize: 12; font.weight: Font.DemiBold } }
                            Txt { id: words; x: 38; y: (parent.height - height) / 2; width: parent.width - 38; text: step.modelData }
                        }
                    }
                    Flow {
                        // Nothing to press while an app is being chosen
                        visible: !(page.which === "apps" && !!page.found.absent)
                        width: parent.width; spacing: 10; topPadding: 8
                        Button {
                            visible: !!page.found.action; label: page.found.action || ""; main: !page.found.fine; enabled: !page.busy
                            onChosen: page.found.goto ? page.wanted(page.found.goto) : page.asked("fix:" + page.which)
                        }
                        Button {
                            visible: !!page.found.test; label: page.found.test || ""; main: !!page.found.fine; enabled: !page.busy
                            onChosen: { page.saying = page.found.testing; page.asked("test:" + page.which) }
                        }
                        Repeater {
                            model: page.found.more || []
                            delegate: Button {
                                required property string modelData
                                required property int index
                                label: modelData; enabled: !page.busy
                                onChosen: page.asked("more:" + page.which + ":" + index)
                            }
                        }
                        Button { visible: !!page.found.browse; label: "Choose a file"; main: !!page.found.absent; enabled: !page.busy; onChosen: chooser.open() }
                        Button { visible: page.which === "apps" && !page.found.absent; label: "Another app"; enabled: !page.busy; onChosen: page.asked("pick:apps:") }
                        Button {
                            visible: !page.found.absent || !(page.found.browse || page.which === "apps")
                            label: "Check again"; main: !page.found.action && !page.found.fine; enabled: !page.busy; onChosen: page.asked("check:" + page.which)
                        }
                        Button { visible: !!page.found.undo; label: "Undo"; enabled: !page.busy; onChosen: page.asked("undo:" + page.which) }
                        Button { visible: page.which === "updates" && !page.found.fine; label: "Go back to before it"; enabled: !page.busy; onChosen: page.asked("restore") }
                    }
                }
            }
            // How the last press went
            Txt { width: parent.width; visible: text !== ""; text: page.busy ? page.saying || "One moment…" : page.found.note || ""; color: window.muted }

            Rectangle {
                visible: page.items.length > 8 && !page.switches
                width: 260; height: 36; radius: 18; color: window.card
                border.width: filter.activeFocus ? 2 : 0
                border.color: window.ink
                TextInput {
                    id: filter
                    anchors.fill: parent; anchors.leftMargin: 16; anchors.rightMargin: 16
                    verticalAlignment: TextInput.AlignVCenter; color: window.ink; font.pixelSize: 13; clip: true
                    activeFocusOnTab: true
                }
                Txt { x: 16; anchors.verticalCenter: parent.verticalCenter; visible: filter.text === "" && !filter.activeFocus; text: "Find an app"; color: window.muted }
            }
            Txt { visible: page.switches; text: "Starts with the computer"; font.weight: Font.DemiBold }
            Rectangle {
                visible: page.shown.length > 0
                width: parent.width; height: page.shown.length * 40 + 8; radius: 14; color: window.card
                Column {
                    y: 4; width: parent.width
                    Repeater {
                        model: page.shown
                        delegate: Item {
                            id: line
                            required property var modelData
                            required property int index
                            width: parent.width; height: 40
                            function choose() { if (!page.busy) page.asked("pick:" + page.which + ":" + modelData[0]) }
                            activeFocusOnTab: true
                            Keys.onReturnPressed: choose()
                            Keys.onSpacePressed: choose()
                            Rectangle { anchors.fill: parent; anchors.leftMargin: 4; anchors.rightMargin: 4; radius: 10; color: window.tonal; visible: over.containsMouse || line.activeFocus }
                            Rectangle { visible: line.index > 0; x: 18; width: parent.width - 36; height: 1; color: window.line }
                            Txt { x: 18; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 100; text: line.modelData[1]; wrapMode: Text.NoWrap; elide: Text.ElideRight }
                            Rectangle {
                                visible: page.switches
                                anchors.right: parent.right; anchors.rightMargin: 16; anchors.verticalCenter: parent.verticalCenter
                                width: 38; height: 22; radius: 11; color: line.modelData[2] ? window.accent : window.line
                                Rectangle { x: line.modelData[2] ? 18 : 2; y: 2; width: 18; height: 18; radius: 9; color: "#FFFFFF"; Behavior on x { NumberAnimation { duration: 120 } } }
                            }
                            Txt { visible: !page.switches; anchors.right: parent.right; anchors.rightMargin: 18; anchors.verticalCenter: parent.verticalCenter; text: "›"; color: window.muted }
                            MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: line.choose() }
                        }
                    }
                }
            }
        }
    }

    FileDialog {
        id: chooser
        title: "Which file will not play?"
        onAccepted: page.asked("pick:" + page.which + ":" + decodeURIComponent(String(selectedFile).replace(/^file:\/\//, "")))
    }
}
