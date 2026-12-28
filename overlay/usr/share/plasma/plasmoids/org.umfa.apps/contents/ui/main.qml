// The apps menu on the panel: the link to Plasma. What you see is AppsView.qml;
// the list comes from the `umfa-apps` program.
import QtQuick
import QtQuick.Layouts
import QtQuick.Window
import org.kde.kirigami as Kirigami
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support
import org.kde.plasma.plasmoid
import "../../../org.umfa.deckglass/contents/ui" as Deck

PlasmoidItem {
    id: root
    toolTipMainText: "Apps"
    toolTipSubText: ""
    // The panel button is all the widget is to Plasma, so that Plasma has no popup of its
    // own to open. With a "compact" button and a "full" popup, the Windows key showed
    // Plasma's empty popup on top of our box
    preferredRepresentation: fullRepresentation
    compactRepresentation: null
    activationTogglesExpanded: false

    // The panel button, to know where the box belongs
    property Item button: null
    // A hiding deck comes up for the box and stays while it is open
    Plasmoid.status: popup.visible ? PlasmaCore.Types.NeedsAttentionStatus : PlasmaCore.Types.ActiveStatus
    // The Windows key: open or close our own box
    Connections {
        target: Plasmoid
        function onActivated() { popup.visible = !popup.visible }
    }

    property var apps: []
    property url wallpaper
    property string listed: ""

    // A file name can hold anything: quoted so that the shell reads it as one word
    function quoted(text) { return "'" + String(text).replace(/'/g, "'\\''") + "'" }

    P5Support.DataSource {
        id: shell
        engine: "executable"
        onNewData: (source, data) => {
            disconnectSource(source)
            // Unchanged lists are left alone, so the icons are not drawn again
            if (source !== "umfa-apps list" || data.stdout === root.listed) return
            try {
                const read = JSON.parse(data.stdout)
                root.apps = read.apps
                root.wallpaper = read.wallpaper
                root.listed = data.stdout
            } catch (e) {}
        }
    }
    // Read once at the start so the box opens full, and again each time it opens
    Component.onCompleted: shell.connectSource("umfa-apps list")

    fullRepresentation: MouseArea {
        id: press
        Layout.minimumWidth: 44
        Layout.preferredWidth: 44
        Accessible.name: "Apps"
        Accessible.role: Accessible.Button
        hoverEnabled: true
        // Pressing the button already closes an open box: do not open it again
        property bool wasOpen: false
        onPressed: wasOpen = popup.visible
        onClicked: popup.visible = !wasOpen
        Component.onCompleted: root.button = press
        // An icon like the others, so the panel's water drop finds it
        Kirigami.Icon {
            anchors.centerIn: parent
            width: Math.min(40, parent.height)
            height: width
            source: Qt.resolvedUrl("../icons/dots.svg")
            isMask: true
            color: Kirigami.Theme.textColor
        }
    }

    // Stands just above its button, on the same glass as the deck
    PlasmaCore.Dialog {
        id: popup
        visible: false
        type: PlasmaCore.Dialog.PopupMenu
        location: PlasmaCore.Types.Floating
        backgroundHints: PlasmaCore.Dialog.NoBackground
        hideOnWindowDeactivate: true
        readonly property var screenArea: Plasmoid.containment.screenGeometry
        readonly property var panelWindow: root.button ? root.button.Window.window : null
        readonly property real panel: panelWindow ? panelWindow.height : 48
        readonly property bool below: Plasmoid.location !== PlasmaCore.Types.TopEdge
        // Room in the window round the glass, for its shadow
        readonly property int room: 32
        readonly property int gap: 10
        // A panel window cannot ask where it is on Wayland: it is centred, so work it out
        function middle() {
            if (!root.button || !panelWindow) return screenArea.width / 2
            return (screenArea.width - panelWindow.width) / 2 + root.button.Kirigami.ScenePosition.x + root.button.width / 2
        }
        property real centre: screenArea.width / 2
        x: screenArea.x + Math.round(Math.max(0, Math.min(screenArea.width - width, centre - width / 2)))
        y: below ? screenArea.y + screenArea.height - height - panel : screenArea.y + panel
        onVisibleChanged: if (visible) {
            centre = middle()
            shell.connectSource("umfa-apps list")
            view.reset()
            requestActivate()
        }

        mainItem: Item {
            width: view.width + 2 * popup.room
            height: view.height + popup.room + popup.gap
            readonly property bool dark: Kirigami.Theme.backgroundColor.hslLightness < 0.5

            // The see-through border of the window is still outside the box
            MouseArea { anchors.fill: parent; onClicked: popup.visible = false }
            Deck.DeckGlass {
                id: glass
                anchors.fill: view
                corner: 14
                frost: 14
                thicken: 0.24
                light: !parent.dark
                wallpaper: root.wallpaper
                screenSize: Qt.size(popup.screenArea.width, popup.screenArea.height)
                origin: Qt.point(popup.x - popup.screenArea.x + view.x, popup.y - popup.screenArea.y + view.y)
            }
            // Where the glass cannot be drawn, a plain pane
            Rectangle {
                anchors.fill: view
                visible: !glass.active
                radius: 14
                color: parent.dark ? "#F0121419" : "#F2F4F5F8"
                border.width: 1
                border.color: parent.dark ? "#33FFFFFF" : "#22000000"
            }
            MouseArea { anchors.fill: view }
            AppsView {
                id: view
                x: popup.room
                y: popup.below ? popup.room : popup.gap
                width: implicitWidth
                height: Math.min(implicitHeight, popup.screenArea.height - popup.panel - popup.room - popup.gap)
                focus: true
                apps: root.apps
                dark: parent.dark
                motion: Kirigami.Units.longDuration > 0
                picture: Component {
                    Kirigami.Icon {
                        property string name
                        source: name
                        fallback: "application-x-executable"
                    }
                }
                onOpen: app => {
                    popup.visible = false
                    shell.connectSource("umfa-apps open " + root.quoted(app.file))
                }
                onHelp: app => {
                    popup.visible = false
                    shell.connectSource("umfa-apps help " + root.quoted(app.file))
                }
                // It asks before anything is removed
                onUninstall: app => {
                    popup.visible = false
                    shell.connectSource("umfa-uninstall " + root.quoted(app.file))
                }
                onDismissed: popup.visible = false
            }
        }
    }
}
