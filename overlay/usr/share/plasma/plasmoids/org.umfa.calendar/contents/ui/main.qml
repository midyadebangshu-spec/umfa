// The calendar widget: the link to Plasma. What you see is CalendarView.qml.
// The wallpaper reader is the clock's.
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasmoid
import "../../../org.umfa.clock/contents/ui" as Clock

PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    preferredRepresentation: fullRepresentation

    property date now: new Date()
    // Only the day matters; looked at often enough to catch a sleeping PC waking
    Timer {
        interval: 5000; repeat: true; running: true
        onTriggered: {
            const d = new Date()
            if (d.toDateString() !== root.now.toDateString()) root.now = d
        }
    }
    Clock.WallpaperPath { id: paper }

    fullRepresentation: CalendarView {
        Layout.minimumWidth: 220
        Layout.minimumHeight: 132
        Layout.preferredWidth: implicitWidth
        Layout.preferredHeight: implicitHeight
        now: root.now
        dark: Kirigami.Theme.backgroundColor.hslLightness < 0.5
        wallpaper: paper.path
        screenSize: Qt.size(Plasmoid.containment.screenGeometry.width, Plasmoid.containment.screenGeometry.height)
        // The desktop fills the screen, so a place on it is a place on the screen
        origin: Qt.point(Kirigami.ScenePosition.x, Kirigami.ScenePosition.y)
    }
}
