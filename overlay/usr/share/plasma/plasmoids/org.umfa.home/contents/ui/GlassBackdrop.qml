// Finds the wallpaper and lays the glass over it. KWin cannot draw glass under a
// desktop widget, which is part of the desktop window, so the widget does it itself,
// as Plasma does for its own widget backgrounds.
import QtQuick
import org.kde.kirigami as Kirigami

Item {
    id: host
    readonly property bool active: glass.active
    readonly property bool bright: glass.bright
    property alias light: glass.light
    property alias wake: glass.wake
    property alias glow: glass.glow
    property alias glintAt: glass.glintAt

    // The desktop containment is one of the widget's ancestors; it owns the wallpaper
    property Item desktop: null
    readonly property Item wallpaper: desktop ? desktop.wallpaper : null
    function findDesktop() {
        let item = host.parent
        while (item && item.wallpaper === undefined) item = item.parent
        desktop = item
    }
    Timer {
        property int tries: 0
        interval: 500
        repeat: true
        running: host.desktop === null && tries < 20
        onTriggered: { tries += 1; host.findDesktop() }
    }

    LiquidGlass {
        id: glass
        anchors.fill: parent
        source: host.wallpaper
        // Follows the widget when it is moved
        area: host.wallpaper
            ? Qt.rect(host.Kirigami.ScenePosition.x - host.wallpaper.Kirigami.ScenePosition.x,
                      host.Kirigami.ScenePosition.y - host.wallpaper.Kirigami.ScenePosition.y, host.width, host.height)
            : Qt.rect(0, 0, 0, 0)
    }
}
