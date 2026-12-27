import QtQuick

// One check's page: where the path breaks, what that means, and what to press
Item {
    id: page
    property var found: ({})
    property string which       // "sound", "internet" or "updates"
    property bool busy: false
    signal asked(string what)
    signal wanted(string where)

    Txt { visible: !page.found.checked; anchors.centerIn: parent; text: "Checking…"; color: window.muted }

    Item {
        anchors.fill: parent
        visible: !!page.found.checked
        Txt { width: parent.width; text: page.found.title || ""; font.pixelSize: 22; font.weight: Font.DemiBold }
        Way { y: 62; width: parent.width; stops: page.found.stops || [] }
        Rectangle {
            id: card
            y: 206; width: parent.width; height: said.height + 38; radius: 14; color: window.card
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
                    width: parent.width; spacing: 10; topPadding: 8
                    Button {
                        visible: !!page.found.action; label: page.found.action || ""; main: true; enabled: !page.busy
                        onChosen: page.found.goto ? page.wanted(page.found.goto) : page.asked("fix:" + page.which)
                    }
                    Button { visible: !!page.found.test; label: "Play a test sound"; enabled: !page.busy; onChosen: page.asked("test") }
                    Button { label: "Check again"; main: !page.found.action && !page.found.fine; enabled: !page.busy; onChosen: page.asked("check:" + page.which) }
                    Button { visible: !!page.found.undo; label: "Undo"; enabled: !page.busy; onChosen: page.asked("undo:" + page.which) }
                    Button { visible: page.which === "updates" && !page.found.fine; label: "Go back to before it"; enabled: !page.busy; onChosen: page.asked("restore") }
                }
            }
        }
        // How the last press went
        Txt { y: card.y + card.height + 18; width: parent.width; text: page.busy ? "One moment…" : page.found.note || ""; color: window.muted }
    }
}
