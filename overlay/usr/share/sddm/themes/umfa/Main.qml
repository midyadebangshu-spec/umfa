// The login screen. SDDM provides sddm, userModel, sessionModel, keyboard and config.
import QtQuick

Item {
    id: root
    width: 1366
    height: 768

    property int session: Math.max(0, sessionModel.lastIndex)

    // The names of the desktops that can be logged in to
    Repeater {
        id: sessions
        model: sessionModel
        delegate: Item { property string title: model.name }
    }

    readonly property bool hasKeyboard: typeof keyboard !== "undefined" && keyboard !== null && keyboard.layouts.length > 0

    UmfaScreen {
        id: screen
        anchors.fill: parent
        users: userModel
        startIndex: userModel.lastIndex
        picture: config.background ? "file://" + config.background : ""
        capsLock: root.hasKeyboard && keyboard.capsLock
        actions: {
            const list = []
            if (sddm.canSuspend) list.push({ id: "sleep", text: "Sleep" })
            if (sddm.canReboot) list.push({ id: "restart", text: "Restart", confirm: "Click again to restart" })
            if (sddm.canPowerOff) list.push({ id: "off", text: "Shut down", confirm: "Click again to shut down" })
            if (root.hasKeyboard && keyboard.layouts.length > 1) {
                const layout = keyboard.layouts[keyboard.currentLayout]
                list.push({ id: "keyboard", text: "Keyboard: " + String(layout.shortName).toUpperCase() })
            }
            if (sessions.count > 1) {
                const chosen = sessions.itemAt(root.session)
                list.push({ id: "session", text: "Desktop: " + (chosen ? chosen.title : "") })
            }
            return list
        }
        onSubmit: (name, password) => sddm.login(name, password, root.session)
        onAction: id => {
            if (id === "sleep") sddm.suspend()
            else if (id === "restart") sddm.reboot()
            else if (id === "off") sddm.powerOff()
            else if (id === "keyboard") keyboard.currentLayout = (keyboard.currentLayout + 1) % keyboard.layouts.length
            else if (id === "session") root.session = (root.session + 1) % sessions.count
        }
    }

    Connections {
        target: sddm
        function onLoginFailed() { screen.fail("That password didn't work") }
    }
}
