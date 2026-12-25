import QtQuick

Page {
    name: "about"
    readonly property var about: window.system.about || ({})
    Surface {
        width: parent.width
        height: 170
        Column {
            anchors.centerIn: parent
            spacing: 4
            Image { anchors.horizontalCenter: parent.horizontalCenter; width: 62; height: 68; sourceSize: Qt.size(124, 136); source: window.night ? "icons/mark.svg" : "icons/mark-ink.svg" }
            Item { width: 1; height: 5 }
            Txt { anchors.horizontalCenter: parent.horizontalCenter; text: about.system || "Umfa"; font.pixelSize: 19; font.weight: Font.DemiBold }
            Txt { anchors.horizontalCenter: parent.horizontalCenter; text: about.computer || ""; color: window.muted; font.pixelSize: 12 }
        }
    }
    Card {
        Repeater {
            model: [["cpu", "Processor", about.processor], ["memory", "Memory", about.memory], ["disk", "Storage", about.disk], ["terminal", "Linux kernel", about.kernel]]
            Setting {
                required property var modelData
                icon: modelData[0]
                title: modelData[1]
                visible: !!modelData[2]
                Txt { text: modelData[2] || ""; color: window.muted; width: Math.min(implicitWidth, 340) }
            }
        }
        Setting {
            icon: "gear"
            title: "All settings"
            detail: "Everything else, in KDE's System Settings"
            Pill { text: "Open"; onClicked: window.openPage("all") }
        }
    }
}
