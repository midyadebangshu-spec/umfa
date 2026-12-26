// The wallpaper the desktop shows, for the glass. Only Plasma can run this.
// Read as org.umfa.quick reads it: the command is fixed, and what it reads is
// only ever quoted.
import QtQuick
import org.kde.plasma.plasma5support as P5Support

Item {
    id: finder
    visible: false
    property url path

    readonly property string read: "f=$(sed -n '/\\[Wallpaper\\]\\[org\\.kde\\.image\\]\\[General\\]/,/^\\[/ s/^Image=//p' \"${XDG_CONFIG_HOME:-$HOME/.config}/plasma-org.kde.plasma.desktop-appletsrc\" | head -n 1); "
        + "f=${f#file://}; [ -n \"$f\" ] || f=/usr/share/wallpapers/Umfa/; "
        + "[ -d \"$f\" ] && f=$(ls -1d \"${f%/}\"/contents/images/* | head -n 1); printf %s \"$f\""
    P5Support.DataSource {
        id: shell
        engine: "executable"
        onNewData: (source, data) => {
            disconnectSource(source)
            const found = data.stdout.trim()
            if (found.startsWith("/")) finder.path = "file://" + found
        }
    }
    // Looked at again now and then: the user may change the wallpaper
    Timer { interval: 10000; repeat: true; running: true; triggeredOnStart: true; onTriggered: shell.connectSource(finder.read) }
}
