// The Weather widget: the link to Plasma. What you see is WeatherView.qml; what
// it shows comes from the `umfa-weather` program. The wallpaper reader is the
// clock's.
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support
import org.kde.plasma.plasmoid
import "../../../org.umfa.clock/contents/ui" as Clock

PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    preferredRepresentation: fullRepresentation

    property var report: null
    property string cityText
    // A reading already under way is not started twice, so note that another is owed
    property bool again: false

    // The commands are fixed words and a city's number: nothing typed goes into them
    P5Support.DataSource {
        id: shell
        engine: "executable"
        onNewData: (source, data) => {
            disconnectSource(source)
            if (source === "umfa-weather show") {
                if (root.again) {
                    root.again = false
                    root.read()
                    return
                }
                try { root.report = JSON.parse(data.stdout) } catch (e) { root.report = { state: "offline" } }
            } else if (source === "umfa-weather cities") {
                root.cityText = data.stdout
            } else if (source.startsWith("umfa-weather set ")) {
                root.read()
            }
        }
    }
    function read() {
        if (shell.connectedSources.indexOf("umfa-weather show") >= 0) again = true
        else shell.connectSource("umfa-weather show")
    }
    // The program asks the internet at most once an hour; this only notices sooner
    Timer { interval: 300000; repeat: true; running: true; triggeredOnStart: true; onTriggered: root.read() }
    Clock.WallpaperPath { id: paper }

    fullRepresentation: WeatherView {
        Layout.minimumWidth: 220
        Layout.minimumHeight: 136
        Layout.preferredWidth: implicitWidth
        Layout.preferredHeight: implicitHeight
        report: root.report
        cityText: root.cityText
        onPickingChanged: {
            if (picking) shell.connectSource("umfa-weather cities")
            else root.cityText = ""
        }
        onChosen: id => shell.connectSource("umfa-weather set " + Math.floor(id))
        dark: Kirigami.Theme.backgroundColor.hslLightness < 0.5
        wallpaper: paper.path
        screenSize: Qt.size(Plasmoid.containment.screenGeometry.width, Plasmoid.containment.screenGeometry.height)
        // The desktop fills the screen, so a place on it is a place on the screen
        origin: Qt.point(Kirigami.ScenePosition.x, Kirigami.ScenePosition.y)
    }
}
