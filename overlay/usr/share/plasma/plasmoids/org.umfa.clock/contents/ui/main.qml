// The clock widget: the link to Plasma. What you see is ClockView.qml.
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasmoid

PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    preferredRepresentation: fullRepresentation

    property date now: new Date()
    // Looked at often and passed on when the second turns, so the seconds hand steps evenly
    Timer {
        interval: 200; repeat: true; running: true
        onTriggered: {
            const d = new Date()
            if (d.getSeconds() !== root.now.getSeconds() || d - root.now >= 1000) root.now = d
        }
    }
    WallpaperPath { id: paper }

    fullRepresentation: ClockView {
        Layout.minimumWidth: 120
        Layout.minimumHeight: 120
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
