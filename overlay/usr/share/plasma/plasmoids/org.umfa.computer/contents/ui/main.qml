// The This computer widget: the link to Plasma. What you see is ComputerView.qml.
// The wallpaper reader is the clock's.
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support
import org.kde.plasma.plasmoid
import "../../../org.umfa.clock/contents/ui" as Clock
import "readings.js" as Readings

PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    preferredRepresentation: fullRepresentation

    property var readings: null
    P5Support.DataSource {
        id: shell
        engine: "executable"
        onNewData: (source, data) => {
            disconnectSource(source)
            root.readings = Readings.parse(data.stdout)
        }
    }
    // Often enough that plugging in the charger shows soon
    Timer { interval: 10000; repeat: true; running: true; triggeredOnStart: true; onTriggered: shell.connectSource(Readings.command) }
    Clock.WallpaperPath { id: paper }

    fullRepresentation: ComputerView {
        Layout.minimumWidth: 120
        Layout.minimumHeight: 120
        Layout.preferredWidth: implicitWidth
        Layout.preferredHeight: implicitHeight
        readings: root.readings
        dark: Kirigami.Theme.backgroundColor.hslLightness < 0.5
        wallpaper: paper.path
        screenSize: Qt.size(Plasmoid.containment.screenGeometry.width, Plasmoid.containment.screenGeometry.height)
        // The desktop fills the screen, so a place on it is a place on the screen
        origin: Qt.point(Kirigami.ScenePosition.x, Kirigami.ScenePosition.y)
    }
}
