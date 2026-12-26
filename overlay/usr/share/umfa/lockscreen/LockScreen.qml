// Umfa's lock screen, put in place of Plasma's own when the image is built
// (scripts/customize-chroot.sh). kscreenlocker provides authenticator, wallpaper,
// kscreenlocker_userName and kscreenlocker_userImage. If this file fails to load,
// kscreenlocker shows a plain built-in screen instead.
//
// If it ever fails to unlock: Ctrl+Alt+F3, log in, run "loginctl unlock-sessions".
import QtQuick
import "../../../../../sddm/themes/umfa" as Umfa

Item {
    id: root

    // Looked for by kscreenlocker
    property bool locked: false
    property bool viewVisible: false
    property bool suspendToRamSupported: false
    property bool suspendToDiskSupported: false
    signal suspendToRam()
    signal suspendToDisk()

    // Does nothing if it is already under way
    function ready() {
        if (!pause.running) authenticator.startAuthenticating()
    }
    onViewVisibleChanged: if (viewVisible) ready()

    SystemPalette { id: colours }

    // Plasma's own parts, each apart, so that a missing one only loses its button
    Loader { id: sessions; source: "UmfaSessions.qml" }
    Loader { id: caps; source: "UmfaCapsLock.qml" }
    Loader { id: keys; source: "UmfaKeyboard.qml" }

    Umfa.UmfaScreen {
        id: screen
        anchors.fill: parent
        lockMode: true
        light: colours.window.hslLightness > 0.5
        behind: typeof wallpaper !== "undefined" ? wallpaper : null
        capsLock: caps.item !== null && caps.item.locked
        waiting: pause.running
        actions: {
            const list = []
            if (sessions.item && sessions.item.canSwitchUser) list.push({ id: "switch", text: "Switch user" })
            if (keys.item && keys.item.several) list.push({ id: "keyboard", text: "Keyboard: " + keys.item.name })
            if (root.suspendToRamSupported) list.push({ id: "sleep", text: "Sleep" })
            return list
        }
        onSubmit: (name, password) => {
            root.ready()
            authenticator.respond(password)
        }
        onUnlock: Qt.quit()
        onAction: id => {
            if (id === "switch") sessions.item.switchUser()
            else if (id === "keyboard") keys.item.next()
            else if (id === "sleep") root.suspendToRam()
        }
        onStirred: root.ready()
    }

    // A wrong password: wait a little, then ask again
    Timer {
        id: pause
        interval: 3000
        onTriggered: {
            screen.message = ""
            root.ready()
            screen.focusPage()
        }
    }

    Connections {
        target: authenticator
        function onFailed(kind) {
            if (kind != 0) return   // a fingerprint or card reader, not the password
            pause.restart()
            screen.fail("That password didn't work")
            screen.clear()
        }
        function onSucceeded() {
            if (authenticator.hadPrompt) Qt.quit()
            else screen.passwordless = true
        }
        function onInfoMessageChanged() { if (authenticator.infoMessage) screen.message = authenticator.infoMessage }
        function onErrorMessageChanged() { if (authenticator.errorMessage) screen.message = authenticator.errorMessage }
        function onPromptChanged() { if (authenticator.prompt) screen.message = authenticator.prompt }
        function onPromptForSecretChanged() { screen.focusPage() }
    }

    Component.onCompleted: {
        const picture = typeof kscreenlocker_userImage === "undefined" ? "" : String(kscreenlocker_userImage)
        screen.begin({
            name: kscreenlocker_userName,
            realName: kscreenlocker_userName,
            icon: picture === "" ? "" : "file://" + picture.split("/").map(encodeURIComponent).join("/"),
            needsPassword: true
        })
        ready()
    }
}
