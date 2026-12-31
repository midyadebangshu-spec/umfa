// Puts glass under the panel's icons, a water drop that follows the pointer, and dots
// for each open app's windows, yellow for the one in use. It takes no
// room in the panel: it finds the panel's background and draws over it, below the icons. If anything
// here fails, the theme's own panel background simply stays.
import QtQuick
import QtQuick.Layouts
import QtQuick.Window
import org.kde.kirigami as Kirigami
import org.kde.kwindowsystem
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support
import org.kde.plasma.plasmoid
import org.kde.taskmanager as TaskManager

PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    Layout.minimumWidth: 0
    Layout.preferredWidth: 0
    Layout.maximumWidth: 0

    // Directly inside the widget, not in a "representation": Plasma does not make those
    // for a widget with no width, and then nothing here would ever run
    Item {
        id: slot

        // Plasma keeps two see-through backgrounds, one floating and one docked
        property var backgrounds: []
        readonly property Item shown: backgrounds.find(item => item.visible) || backgrounds[0] || null

        function search(item, found) {
            const prefix = String(item.prefix)
            if (item.imagePath === "widgets/panel-background" && !prefix.includes("thick") && !prefix.includes("floating"))
                found.push(item)
            for (let i = 0; i < item.children.length; i++) search(item.children[i], found)
        }
        function find() {
            if (!Window.window) return
            const found = []
            search(Window.window.contentItem, found)
            // The deck sits on the screen's edge, where Plasma leaves off the side of its
            // background that touches it. All four stay (15: top, bottom, left, right), so
            // that it is a capsule like the glass, and the blur behind it follows
            for (const item of found) item.enabledBorders = 15
            backgrounds = found
        }
        Timer {
            property int tries: 0
            interval: 500
            repeat: true
            running: slot.backgrounds.length === 0 && tries < 20
            onTriggered: { tries += 1; slot.find() }
        }

        // The icons on the panel now: the tasks' and the tray's (Kirigami icons)
        function collect(item, found) {
            if (!item.visible) return
            if (item.isMask !== undefined && item.fallback !== undefined && item.width >= 16 && item.width <= 64) {
                found.push(item)
                return
            }
            for (let i = 0; i < item.children.length; i++) collect(item.children[i], found)
        }
        // Where the notification bell is, and the top of the deck, in screen pixels:
        // the KWin script umfa-notify puts Plasma's cards by these
        function bell(item) {
            const source = item.isMask !== undefined && item.fallback !== undefined ? String(item.source) : ""
            // The bell, or the "do not disturb" sign in its place, whichever is shown
            if (source.startsWith("notification") && item.parent && item.parent.visible) return item
            for (let i = 0; i < item.children.length; i++) {
                const found = bell(item.children[i])
                if (found) return found
            }
            return null
        }
        function noteBell() {
            const win = slot.Window.window
            if (!win || Plasmoid.location !== PlasmaCore.Types.BottomEdge) return
            const screen = Plasmoid.containment.screenGeometry
            const icon = bell(win.contentItem)
            // Worked out from the edge, as the glass is: the deck is centred on it
            const x = icon ? Math.round(screen.x + (screen.width - win.width) / 2 + icon.mapToItem(null, 0, 0).x) : -1
            const top = Math.round(screen.y + screen.height - win.height)
            if (Plasmoid.configuration.bellX !== x) Plasmoid.configuration.bellX = x
            if (Plasmoid.configuration.deckTop !== top) Plasmoid.configuration.deckTop = top
        }
        Timer { interval: 300; repeat: true; running: slot.shown !== null; triggeredOnStart: true; onTriggered: slot.noteBell() }

        // Plasma's task manager would give each app its own width and round its icon
        // down. The deck is designed with 40 px icons 46 px apart (as preview-home.sh
        // shows it), and no setting gets there, so both are set on each app here.
        function fit(item) {
            // The Trash widget's icon
            if (item.roundToIconSize !== undefined && String(item.source).startsWith("user-trash")) {
                if (trashBump.target !== item) dressTrash(item)
                return
            }
            if (item.adjustMargin !== undefined) {   // only a task's icon box has it
                markOpen(item.parent, item)
                if (item.parent.Layout.maximumWidth !== 46) item.parent.Layout.maximumWidth = 46
                for (let i = 0; i < item.children.length; i++) {
                    const icon = item.children[i]
                    if (icon.roundToIconSize === undefined || !icon.roundToIconSize) continue
                    icon.roundToIconSize = false
                    icon.anchors.margins = Qt.binding(() => (Math.min(item.width, item.height) - 40) / 2)
                }
                return
            }
            for (let i = 0; i < item.children.length; i++) fit(item.children[i])
        }
        // Apps come and go, so looked at again and again
        Timer { interval: 500; repeat: true; running: slot.shown !== null; triggeredOnStart: true; onTriggered: slot.fit(slot.shown.parent) }

        // Plasma draws a frame behind an open app, yellow for the one in use, and a
        // badge on a group of windows. Both come from "widgets/tasks" and both are
        // hidden, every time, as the badge comes and goes. Dots under the icon say
        // instead how many windows are open
        function markOpen(task, box) {
            let mark = null, framed = false
            for (let i = 0; i < task.children.length; i++) {
                const child = task.children[i]
                if (child.objectName === "umfaOpen") mark = child
                else if (String(child.imagePath) === "widgets/tasks") { child.opacity = 0; framed = true }
            }
            if (!mark && framed) {
                openMark.createObject(task, { task: task })
                taskMotion.createObject(task, { task: task, box: box })
            }
        }
        // ---- the Trash. Plasma's widget does the work; here its icon is drawn at the size
        // of the others, in colour, and hops when something lands in it
        property int trashCount: -1     // not known: Plasma's own picture stays
        function dressTrash(icon) {
            icon.roundToIconSize = false
            icon.anchors.margins = Qt.binding(() => icon.parent ? (Math.min(icon.parent.width, icon.parent.height) - 40) / 2 : 0)
            icon.source = Qt.binding(() => slot.trashCount > 0 ? "user-trash-full" : "user-trash")
            trashBump.target = icon
        }
        Bump { id: trashBump; still: slot.still }
        Loader {
            id: trashWatch
            onLoaded: slot.trashCount = Qt.binding(() => item.count)
        }
        onTrashCountChanged: trashBump.now(trashCount)
        P5Support.DataSource {
            engine: "executable"
            // Where the Trash is, made if nothing has ever been thrown away
            connectedSources: ["umask 077; d=\"${XDG_DATA_HOME:-$HOME/.local/share}/Trash/files\"; mkdir -p \"$d\" && printf %s \"$d\""]
            onNewData: (source, data) => {
                disconnectSource(source)
                const path = data.stdout.trim()
                if (path.startsWith("/"))
                    trashWatch.setSource("TrashWatch.qml", { folder: slot.fileUrl(path) })
            }
        }
        function fileUrl(path) { return "file://" + path.split("/").map(encodeURIComponent).join("/") }

        // ---- a screenshot. Print Screen saves it (umfa-shot); here the screen flashes and
        // the picture flies to the corner, where a click opens it
        property string shotPath: ""
        function shot(path) {
            shotPath = path
            shotCard.close()
            flyWindow.visible = true
            shotFly.start(fileUrl(path))
        }
        Loader { id: shotWatch }
        Connections {
            target: shotWatch.item
            function onTaken(path) { slot.shot(path) }
        }
        P5Support.DataSource {
            engine: "executable"
            connectedSources: ["d=\"$(xdg-user-dir PICTURES 2>/dev/null)\"; [ -n \"$d\" ] || d=\"$HOME/Pictures\"; d=\"$d/Screenshots\"; mkdir -p \"$d\" && printf %s \"$d\""]
            onNewData: (source, data) => {
                disconnectSource(source)
                const path = data.stdout.trim()
                if (path.startsWith("/")) shotWatch.setSource("ShotWatch.qml", { folder: slot.fileUrl(path) })
            }
        }
        P5Support.DataSource {
            id: opener
            engine: "executable"
            onNewData: source => disconnectSource(source)
        }
        // The flight, over the whole screen; clicks go through it
        PlasmaCore.Dialog {
            id: flyWindow
            title: "umfa-shot"
            visible: false
            type: PlasmaCore.Dialog.Tooltip
            location: PlasmaCore.Types.Floating
            backgroundHints: PlasmaCore.Dialog.NoBackground
            hideOnWindowDeactivate: false
            flags: Qt.WindowStaysOnTopHint | Qt.WindowDoesNotAcceptFocus | Qt.WindowTransparentForInput
            readonly property var screenArea: Plasmoid.containment.screenGeometry
            x: screenArea.x
            y: screenArea.y
            mainItem: ShotFly {
                id: shotFly
                width: flyWindow.screenArea.width
                height: flyWindow.screenArea.height
                still: slot.still
                onLanded: {
                    shotCard.show(picture)
                    flown.restart()
                }
            }
        }
        // Gone only once the card is up, so that nothing blinks
        Timer { id: flown; interval: 80; onTriggered: flyWindow.visible = false }
        PlasmaCore.Dialog {
            id: cardWindow
            title: "umfa-shot"
            visible: shotCard.shown || shotCard.away < 1
            type: PlasmaCore.Dialog.Tooltip
            location: PlasmaCore.Types.Floating
            backgroundHints: PlasmaCore.Dialog.NoBackground
            hideOnWindowDeactivate: false
            flags: Qt.WindowStaysOnTopHint | Qt.WindowDoesNotAcceptFocus
            readonly property var screenArea: Plasmoid.containment.screenGeometry
            x: screenArea.x + screenArea.width - width
            y: screenArea.y + screenArea.height - height
            mainItem: ShotCard {
                id: shotCard
                width: implicitWidth
                height: implicitHeight
                pictureWidth: shotFly.cardWidth
                pictureHeight: shotFly.cardHeight
                still: slot.still
                // setsid: the window stays open after this returns
                onEdit: opener.connectSource("setsid -f spectacle -E '" + slot.shotPath.replace(/'/g, "'\\''") + "'")
            }
        }

        // ---- what moves on the deck. All of it rests when animations are switched off
        readonly property bool still: Kirigami.Units.longDuration <= 1
        Component {
            id: taskMotion
            TaskMotion { still: slot.still }
        }
        // New icons rise into place. The deck grows as one is added, so it is looked at
        // then, a few times over; otherwise once a second, to know when one has left
        Arrivals { id: arrivals; still: slot.still }
        function lookForNew() {
            if (!slot.shown) return
            const found = []
            slot.collect(slot.shown.parent, found)
            arrivals.look(found)
        }
        Connections {
            target: slot.Window.window
            function onWidthChanged() { burst.left = 12; burst.restart() }
        }
        Timer {
            id: burst
            property int left: 0
            interval: 30
            repeat: true
            onTriggered: {
                slot.lookForNew()
                left -= 1
                if (left <= 0) stop()
            }
        }
        Timer { interval: 1000; repeat: true; running: slot.shown !== null; triggeredOnStart: true; onTriggered: slot.lookForNew() }
        // The charger, on a computer with a battery
        ChargeLine {
            id: charge
            parent: slot.shown
            anchors.fill: parent
            z: 2
            still: slot.still
        }
        P5Support.DataSource {
            id: battery
            engine: "executable"
            property bool none: false
            onNewData: (source, data) => {
                disconnectSource(source)
                const said = data.stdout.trim()
                if (said === "") none = true
                else charge.read(said)
            }
        }
        readonly property string readBattery: "for d in /sys/class/power_supply/*; do "
            + "[ \"$(cat $d/type 2>/dev/null)\" = Battery ] && [ \"$(cat $d/scope 2>/dev/null)\" != Device ] "
            + "&& { echo \"$(cat $d/status) $(cat $d/capacity)\"; break; }; done; true"
        Timer { interval: 3000; repeat: true; running: !battery.none; triggeredOnStart: true; onTriggered: battery.connectSource(slot.readBattery) }
        Component {
            id: openMark
            AppDots {
                id: mark
                property Item task
                // Nothing for an app that is not open
                readonly property var about: task ? task.model : null
                readonly property string kind: !about || !about.IsWindow ? "" : about.IsActive ? "focus" : about.IsDemandingAttention ? "attention" : "normal"
                objectName: "umfaOpen"
                // A group of windows counts its members
                windows: kind === "" ? 0 : about.IsGroupParent ? about.ChildCount : 1
                anchors.horizontalCenter: parent.horizontalCenter
                anchors.bottom: parent.bottom
                anchors.bottomMargin: 2
                // Yellow for the app in use, and for one asking to be looked at; a
                // deeper yellow on the light deck, where the bright one washes out
                readonly property bool light: Kirigami.Theme.backgroundColor.hslLightness >= 0.5
                tint: kind === "normal" ? Kirigami.Theme.textColor
                    : light ? Qt.darker(Kirigami.Theme.focusColor, 1.3) : Kirigami.Theme.focusColor
                opacity: kind === "normal" ? 0.7 : 1
            }
        }
        // Is a window behind the deck? The glass bends a copy of the wallpaper, which is
        // wrong then: it steps aside, and Plasma's own blur, under it, shows the window.
        // Found as Plasma's panel finds the windows it has to move away from
        readonly property bool covered: under.count > 0 && !KWindowSystem.showingDesktop
        TaskManager.VirtualDesktopInfo { id: desktops }
        TaskManager.ActivityInfo { id: activities }
        TaskManager.TasksModel {
            id: under
            filterByVirtualDesktop: true
            filterByActivity: true
            filterByRegion: TaskManager.RegionFilterMode.Intersect
            filterHidden: true
            filterMinimized: true
            groupMode: TaskManager.TasksModel.GroupDisabled
            virtualDesktop: desktops.currentDesktop
            activity: activities.currentActivity
            screenGeometry: Plasmoid.containment.screenGeometry
            // The deck's window, from the edge it sits on, as the glass works out its own place
            regionGeometry: {
                const win = slot.Window.window, screen = Plasmoid.containment.screenGeometry
                if (!win) return Qt.rect(0, 0, 0, 0)
                const x = Plasmoid.location === PlasmaCore.Types.LeftEdge ? screen.x
                    : Plasmoid.location === PlasmaCore.Types.RightEdge ? screen.x + screen.width - win.width : screen.x + (screen.width - win.width) / 2
                const y = Plasmoid.location === PlasmaCore.Types.TopEdge ? screen.y
                    : Plasmoid.location === PlasmaCore.Types.BottomEdge ? screen.y + screen.height - win.height : screen.y + (screen.height - win.height) / 2
                return Qt.rect(x, y, win.width, win.height)
            }
        }

        // The drop under the pointer
        Loader {
            parent: slot.shown
            anchors.fill: parent
            z: 1
            active: slot.shown !== null
            sourceComponent: WaterDrop {
                watch: slot.Window.window ? slot.Window.window.contentItem : null
                findIcons: () => {
                    const found = []
                    if (slot.shown) slot.collect(slot.shown.parent, found)
                    return found
                }
                behind: slot.covered ? null : glass.item   // a plain patch of light over a window
                light: Kirigami.Theme.backgroundColor.hslLightness >= 0.5
                duration: Kirigami.Units.longDuration * 1.2
            }
        }

        // The wallpaper the desktop shows. The command is fixed; what it reads is only ever quoted.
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
                if (path.startsWith("/")) slot.wallpaper = "file://" + path
            }
        }
        Timer { interval: 5000; repeat: true; running: true; triggeredOnStart: true; onTriggered: config.connectSource(slot.readWallpaper) }

        Loader {
            id: glass
            parent: slot.shown
            anchors.fill: parent
            active: slot.shown !== null
            opacity: slot.covered ? 0 : 1
            visible: opacity > 0
            Behavior on opacity { NumberAnimation { duration: Kirigami.Units.longDuration } }
            sourceComponent: DeckGlass {
                // The panel's window ends at the deck, and a shadow cut off there showed as a box
                shade: 0
                wallpaper: slot.wallpaper
                screenSize: Qt.size(Plasmoid.containment.screenGeometry.width, Plasmoid.containment.screenGeometry.height)
                // A panel window cannot ask where it is on Wayland: work it out from the edge it sits on
                origin: {
                    const win = slot.Window.window, screen = screenSize
                    const at = Qt.point(Kirigami.ScenePosition.x, Kirigami.ScenePosition.y)
                    if (!win) return at
                    const left = Plasmoid.location === PlasmaCore.Types.LeftEdge ? 0
                        : Plasmoid.location === PlasmaCore.Types.RightEdge ? screen.width - win.width : (screen.width - win.width) / 2
                    const top = Plasmoid.location === PlasmaCore.Types.TopEdge ? 0
                        : Plasmoid.location === PlasmaCore.Types.BottomEdge ? screen.height - win.height : (screen.height - win.height) / 2
                    return Qt.point(left + at.x, top + at.y)
                }
                // As the panel's own lettering does
                light: Kirigami.Theme.backgroundColor.hslLightness >= 0.5
            }
        }
    }
}
