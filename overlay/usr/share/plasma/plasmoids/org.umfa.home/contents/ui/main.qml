// The home screen widget: web search. This file is the link to Plasma;
// what you see is HomeView.qml.
import QtQuick
import org.kde.kirigami as Kirigami
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasma5support as P5Support
import org.kde.plasma.plasmoid

PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    preferredRepresentation: fullRepresentation

    property string engine: "DuckDuckGo"
    property string address: "https://duckduckgo.com/?q="

    // The engine picked on the welcome screens. The command is fixed: nothing typed goes into it.
    readonly property string readChoice: "kreadconfig6 --file umfarc --group Search --key Engine; kreadconfig6 --file umfarc --group Search --key Url"
    P5Support.DataSource {
        id: config
        engine: "executable"
        onNewData: (source, data) => {
            disconnectSource(source)
            const lines = data.stdout.trim().split("\n")
            if (lines.length === 2 && lines[1].startsWith("https://")) {
                root.engine = lines[0]
                root.address = lines[1]
            }
        }
    }
    function reload() { config.connectSource(readChoice) }
    Component.onCompleted: reload()

    fullRepresentation: HomeView {
        implicitWidth: 560
        implicitHeight: 96
        motion: Kirigami.Units.longDuration * 1.2
        dark: Kirigami.Theme.backgroundColor.hslLightness < 0.5
        engine: root.engine
        backdrop: Component { GlassBackdrop {} }
        onFocused: root.reload()
        onSearch: words => Qt.openUrlExternally(root.address + encodeURIComponent(words))
    }
}
