// The Quick Settings widget: the link to Plasma. What you see is QuickView.qml;
// what it shows and changes goes through the `umfa-quick` program.
import QtQuick
import QtQuick.Layouts
import QtQuick.Window
import org.kde.kirigami as Kirigami
import org.kde.notificationmanager as Notifications
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support
import org.kde.plasma.plasmoid
import "../../../org.umfa.deckglass/contents/ui" as Deck

PlasmoidItem {
    id: root
    toolTipMainText: "Quick Settings"
    toolTipSubText: ""
    preferredRepresentation: compactRepresentation

    // A right click on the deck's button
    Plasmoid.contextualActions: [
        PlasmaCore.Action {
            text: "Get help"
            icon.name: "umfa-help"
            onTriggered: shell.connectSource("umfa-quick open help")
        }
    ]

    // A hiding deck stays while the panel above it is open
    Plasmoid.status: popup.visible ? PlasmaCore.Types.NeedsAttentionStatus : PlasmaCore.Types.ActiveStatus
    // The panel button, to know how tall the panel is
    property Item button: null
    // A shortcut "expands" the widget: open our own popup instead
    onExpandedChanged: if (expanded) { expanded = false; popup.visible = true }

    property var status: ({})
    // What the last phone button led to
    property string said: ""

    function quoted(word) { return "'" + String(word).replace(/'/g, "'\\''") + "'" }
    // The popup closes, so that the file chooser is not under it
    function chooseFiles(id) {
        popup.visible = false
        picker.active = false
        picker.setSource("FilePick.qml", { device: id })
        picker.active = true
    }
    Loader { id: picker; active: false }
    Connections {
        target: picker.item
        function onPicked(device, files) { shell.connectSource("umfa-quick phone send " + device + " " + files.map(root.quoted).join(" ")) }
    }

    // Only what the deck itself shows: looked at all the time, so kept small
    property var glance: ({})

    // The commands are fixed words, whole numbers and device ids. File names, when
    // sending, are quoted
    P5Support.DataSource {
        id: shell
        engine: "executable"
        onNewData: (source, data) => {
            disconnectSource(source)
            if (source === "umfa-quick glance") {
                try { root.glance = JSON.parse(data.stdout) } catch (e) {}
            } else if (source === "umfa-quick status") {
                // Something was changed while this was being read: it is out of date
                if (root.again) {
                    root.again = false
                    root.read()
                    return
                }
                try { root.status = JSON.parse(data.stdout) } catch (e) {}
            } else if (source === "umfa-quick pair state") {
                bluetooth.progress(data.stdout)
            } else if (source.startsWith("umfa-quick pair ")) {
                bluetooth.ran(source.slice("umfa-quick pair ".length), data["exit code"] === 0)
            } else if (source.startsWith("umfa-quick set ")) {
                root.read()
            } else if (source.startsWith("umfa-quick phone ")) {
                const what = source.split(" ")[2]
                // A search is asked again and again: it says nothing, and must not wipe what was said
                if (what !== "search") root.said = data["exit code"] !== 0 ? data.stderr.trim()
                    : what === "ring" ? "Ringing." : what === "send" ? "Sending." : ""
                root.read()
            }
        }
    }
    // A reading already under way is not started twice, so note that another is owed
    property bool again: false
    function read() {
        if (shell.connectedSources.indexOf("umfa-quick status") >= 0) again = true
        else shell.connectSource("umfa-quick status")
    }
    Timer { interval: 3000; repeat: true; running: popup.visible; triggeredOnStart: true; onTriggered: root.read() }
    Timer { interval: 5000; repeat: true; running: true; triggeredOnStart: true; onTriggered: shell.connectSource("umfa-quick glance") }

    // The wallpaper the desktop shows, for the glass. The command is fixed; what it reads is only ever quoted.
    property url wallpaper
    readonly property string readWallpaper: "f=$(sed -n '/\\[Wallpaper\\]\\[org\\.kde\\.image\\]\\[General\\]/,/^\\[/ s/^Image=//p' \"${XDG_CONFIG_HOME:-$HOME/.config}/plasma-org.kde.plasma.desktop-appletsrc\" | head -n 1); "
        + "f=${f#file://}; [ -n \"$f\" ] || f=/usr/share/wallpapers/Umfa/; "
        + "[ -d \"$f\" ] && f=$(ls -1d \"${f%/}\"/contents/images/* | head -n 1); printf %s \"$f\""
    P5Support.DataSource {
        id: config
        engine: "executable"
        onNewData: (source, data) => {
            disconnectSource(source)
            const path = data.stdout.trim()
            if (path.startsWith("/")) root.wallpaper = "file://" + path
        }
    }
    Component.onCompleted: config.connectSource(readWallpaper)

    // Plasma's own record of "do not disturb", as its notifications use it
    Notifications.Settings { id: notices }
    property date now: new Date()
    readonly property bool quiet: {
        const until = notices.notificationsInhibitedUntil
        return !isNaN(until.getTime()) && until > now
    }
    function hush(on) {
        if (on) {
            const until = new Date()
            until.setFullYear(until.getFullYear() + 1)
            notices.notificationsInhibitedUntil = until
        } else {
            notices.notificationsInhibitedUntil = undefined
            notices.revokeApplicationInhibitions()
        }
        notices.save()
        now = new Date()
    }

    // Bluetooth: a card in the corner when a device connects, and to add one
    Loader { id: link; source: "BluetoothLink.qml" }
    BluetoothWatch {
        id: bluetooth
        manager: link.item ? link.item.manager : null
        hushed: root.quiet
        onRun: command => shell.connectSource(command)
        onShownChanged: if (shown) config.connectSource(root.readWallpaper)
    }
    PlasmaCore.Dialog {
        id: cardWindow
        title: "umfa-bluetooth"   // the KWin script umfa-notify leaves this one where it is
        visible: bluetooth.shown || stage.out > 0.01
        type: PlasmaCore.Dialog.Notification
        location: PlasmaCore.Types.Floating
        backgroundHints: PlasmaCore.Dialog.NoBackground
        hideOnWindowDeactivate: false
        // A card that comes by itself must not take the keyboard from what is being typed
        flags: bluetooth.adding ? Qt.WindowStaysOnTopHint : Qt.WindowStaysOnTopHint | Qt.WindowDoesNotAcceptFocus
        readonly property var screenArea: Plasmoid.containment.screenGeometry
        // In the corner, or beside Quick Settings while that stands there
        x: popup.visible ? popup.x + popup.room - width + stage.gap : screenArea.x + screenArea.width - width
        y: screenArea.y + screenArea.height - height
        onVisibleChanged: if (visible && bluetooth.adding) requestActivate()

        mainItem: BluetoothStage {
            id: stage
            width: implicitWidth
            height: implicitHeight
            watch: bluetooth
            dark: Kirigami.Theme.backgroundColor.hslLightness < 0.5
            motion: Kirigami.Units.longDuration > 0 ? 1 : 0
            wallpaper: root.wallpaper
            screenSize: Qt.size(cardWindow.screenArea.width, cardWindow.screenArea.height)
            origin: Qt.point(cardWindow.x - cardWindow.screenArea.x, cardWindow.y - cardWindow.screenArea.y)
            onSettings: {
                bluetooth.close()
                shell.connectSource("umfa-quick open bluetooth")
            }
        }
    }

    compactRepresentation: MouseArea {
        id: press
        Layout.minimumWidth: marks.width + 18
        Layout.preferredWidth: marks.width + 18
        Accessible.name: "Quick Settings"
        Accessible.role: Accessible.Button
        hoverEnabled: true
        // Pressing the button already closes an open popup: do not open it again
        property bool wasOpen: false
        onPressed: wasOpen = popup.visible
        onClicked: popup.visible = !wasOpen
        Component.onCompleted: root.button = press
        DeckStatus {
            id: marks
            anchors.centerIn: parent
            glance: root.glance
            ink: Kirigami.Theme.textColor
        }
    }
    fullRepresentation: Item {}

    // Plasma would put a widget's popup over the widget, near the middle of the
    // screen. This one stands in the corner, on the same glass as the deck.
    PlasmaCore.Dialog {
        id: popup
        visible: false
        type: PlasmaCore.Dialog.PopupMenu
        location: PlasmaCore.Types.Floating
        backgroundHints: PlasmaCore.Dialog.NoBackground
        hideOnWindowDeactivate: true
        readonly property var screenArea: Plasmoid.containment.screenGeometry
        readonly property real panel: root.button && root.button.Window.window ? root.button.Window.window.height : 48
        readonly property bool below: Plasmoid.location !== PlasmaCore.Types.TopEdge
        // Room in the window round the glass, for its shadow: less towards the screen's edges
        readonly property int room: 32
        readonly property int gap: 12
        x: screenArea.x + screenArea.width - width
        y: below ? screenArea.y + screenArea.height - height - panel : screenArea.y + panel
        onVisibleChanged: if (visible) {
            root.said = ""
            root.now = new Date()
            view.reset()
            config.connectSource(root.readWallpaper)
            requestActivate()
        }

        mainItem: Item {
            width: view.implicitWidth + popup.room + popup.gap
            height: view.implicitHeight + (popup.below ? popup.room + popup.gap : popup.gap + popup.room)
            readonly property bool dark: Kirigami.Theme.backgroundColor.hslLightness < 0.5

            // The see-through border of the window is still outside the panel
            MouseArea { anchors.fill: parent; onClicked: popup.visible = false }
            Deck.DeckGlass {
                id: glass
                anchors.fill: view
                corner: 28
                frost: 12
                light: !parent.dark
                wallpaper: root.wallpaper
                screenSize: Qt.size(popup.screenArea.width, popup.screenArea.height)
                origin: Qt.point(popup.x - popup.screenArea.x + view.x, popup.y - popup.screenArea.y + view.y)
            }
            // Where the glass cannot be drawn, a plain pane
            Rectangle {
                anchors.fill: view
                visible: !glass.active
                radius: 28
                color: parent.dark ? "#F0121419" : "#F2F4F5F8"
                border.width: 1
                border.color: view.rim
            }
            MouseArea { anchors.fill: view }
            QuickView {
                id: view
                x: popup.room
                y: popup.below ? popup.room : popup.gap
                width: implicitWidth
                height: implicitHeight
                focus: true
                Keys.onEscapePressed: popup.visible = false
                status: root.status
                shown: popup.visible
                said: root.said
                onPhone: (what, id) => shell.connectSource("umfa-quick phone " + what + (id ? " " + id : ""))
                onSend: id => root.chooseFiles(id)
                quiet: root.quiet
                dark: parent.dark
                motion: Kirigami.Units.longDuration > 0 ? 1 : 0
                onChange: (key, value) => {
                    if (key === "quiet") root.hush(value === "on")
                    else shell.connectSource("umfa-quick set " + key + " " + value)
                }
                onOpen: what => {
                    popup.visible = false
                    // The arrow on Bluetooth looks for a new device; KDE's page is a
                    // button on that card
                    if (what === "bluetooth" && bluetooth.manager) {
                        config.connectSource(root.readWallpaper)
                        bluetooth.add()
                    } else shell.connectSource("umfa-quick open " + what)
                }
            }
        }
    }
}
