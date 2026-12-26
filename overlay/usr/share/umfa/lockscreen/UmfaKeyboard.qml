import QtQuick
import org.kde.plasma.workspace.components as PW

Item {
    readonly property bool several: switcher.hasMultipleKeyboardLayouts
    readonly property string name: switcher.layoutNames.longName
    function next() { switcher.keyboardLayout.switchToNextLayout() }

    PW.KeyboardLayoutSwitcher { id: switcher; acceptedButtons: Qt.NoButton }
}
