// Puts glass under the panel's icons, a water drop fixed on the app in use, another
// that follows the pointer, and dots for each open app's windows. It takes no
// room in the panel: it finds the panel's background and draws over it, below the icons. If anything
// here fails, the theme's own panel background simply stays.
import QtQuick
import QtQuick.Layouts
import QtQuick.Window
import org.kde.kirigami as Kirigami
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support
import org.kde.plasma.plasmoid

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
        // Plasma's task manager would give each app its own width and round its icon
        // down. The deck is designed with 40 px icons 46 px apart (as preview-home.sh
        // shows it), and no setting gets there, so both are set on each app here.
        function fit(item) {
            if (item.adjustMargin !== undefined) {   // only a task's icon box has it
                const mark = markOpen(item.parent)
                if (item.parent.Layout.maximumWidth !== 46) item.parent.Layout.maximumWidth = 46
                for (let i = 0; i < item.children.length; i++) {
                    const icon = item.children[i]
                    if (icon.roundToIconSize === undefined) continue
                    if (mark) mark.icon = icon
                    if (!icon.roundToIconSize) continue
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
        function markOpen(task) {
            let mark = null, framed = false
            for (let i = 0; i < task.children.length; i++) {
                const child = task.children[i]
                if (child.objectName === "umfaOpen") mark = child
                else if (String(child.imagePath) === "widgets/tasks") { child.opacity = 0; framed = true }
            }
            return mark || (framed ? openMark.createObject(task, { task: task }) : null)
        }
        // The mark of the app in use, and so the icon the fixed drop stays on
        property Item inUse: null
        readonly property Item homeIcon: inUse ? inUse.icon : null
        function note(mark) {
            if (mark.kind === "focus") inUse = mark
            else if (inUse === mark) inUse = null
        }
        Component {
            id: openMark
            AppDots {
                id: mark
                property Item task
                property Item icon: null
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
                    : light ? Qt.darker(Kirigami.Theme.highlightColor, 1.3) : Kirigami.Theme.highlightColor
                opacity: kind === "normal" ? 0.7 : 1
                onKindChanged: slot.note(mark)
                Component.onCompleted: slot.note(mark)
            }
        }
        // The fixed drop, on the app in use; none when every window is put away
        Loader {
            parent: slot.shown
            anchors.fill: parent
            z: 1
            active: slot.shown !== null
            sourceComponent: WaterDrop {
                home: slot.homeIcon
                taken: pointing.item ? pointing.item.current : null
                behind: glass.item
                light: Kirigami.Theme.backgroundColor.hslLightness >= 0.5
                duration: Kirigami.Units.longDuration * 1.2
            }
        }
        // The drop under the pointer
        Loader {
            id: pointing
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
                behind: glass.item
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
            sourceComponent: DeckGlass {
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
