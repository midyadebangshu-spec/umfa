// KDE's own Bluetooth, in a file of its own: where its module is missing, only the
// device card goes without, not the rest of Quick Settings
import QtQuick
import org.kde.bluezqt as BluezQt

QtObject {
    readonly property var manager: BluezQt.Manager
}
