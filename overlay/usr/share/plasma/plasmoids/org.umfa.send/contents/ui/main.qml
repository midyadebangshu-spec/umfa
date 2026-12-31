// A phone on the deck while a paired one is in reach: drop files on it to send them,
// press it for the phone's page. With no phone it takes no room.
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support
import org.kde.plasma.plasmoid
import "Words.js" as Words

PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    preferredRepresentation: fullRepresentation

    property var phones: []
    readonly property bool shown: phones.length > 0
    property string sent: ""
    Layout.minimumWidth: shown ? 44 : 0
    Layout.preferredWidth: shown ? 44 : 0
    Layout.maximumWidth: shown ? 44 : 0
    Plasmoid.status: shown ? PlasmaCore.Types.ActiveStatus : PlasmaCore.Types.HiddenStatus
    toolTipMainText: shown ? "Send to " + phones[0].name : ""
    toolTipSubText: sent !== "" ? sent : "Drop files here"

    P5Support.DataSource {
        id: shell
        engine: "executable"
        onNewData: (source, data) => {
            disconnectSource(source)
            if (source === look.command) root.phones = Words.phones(data.stdout)
            else root.sent = data["exit code"] === 0 ? "Sent" : "It could not be sent"
        }
    }
    Timer {
        id: look
        readonly property string command: "kdeconnect-cli -a --id-name-only"
        interval: 8000
        repeat: true
        running: true
        triggeredOnStart: true
        onTriggered: shell.connectSource(command)
    }

    // Directly inside the widget: see org.umfa.deckglass
    MouseArea {
        anchors.fill: parent
        visible: root.shown
        Accessible.name: root.toolTipMainText
        Accessible.role: Accessible.Button
        onClicked: shell.connectSource("umfa-settings --page=phone")

        Kirigami.Icon {
            id: icon
            anchors.centerIn: parent
            width: 40
            height: 40
            source: "kdeconnect"
            scale: drop.containsDrag ? 1.18 : 1
            Behavior on scale { NumberAnimation { duration: Kirigami.Units.longDuration; easing.type: Easing.OutBack } }
        }
        DropArea {
            id: drop
            anchors.fill: parent
            onEntered: event => event.accepted = event.hasUrls
            onDropped: event => {
                root.sent = ""
                // The number keeps a second send of the same file from being taken for the first
                for (const url of event.urls)
                    shell.connectSource(Words.send(root.phones[0].id, url.toString()) + " # " + Date.now())
                event.accept()
            }
        }
    }
}
