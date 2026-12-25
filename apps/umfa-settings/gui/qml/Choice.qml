import QtQuick
import QtQuick.Controls.impl
import QtQuick.Templates as T

// One of a short list, in a list that drops down
T.ComboBox {
    id: control
    // [value, words]
    property var options: []
    property var current
    signal chosen(var value)
    model: options.map(o => o[1])
    currentIndex: Math.max(0, options.findIndex(o => o[0] === current))
    onActivated: index => chosen(options[index][0])
    implicitWidth: 120
    implicitHeight: 28
    focusPolicy: Qt.StrongFocus

    background: Rectangle {
        radius: 8
        color: window.tonal
        border.width: control.visualFocus ? 2 : 0
        border.color: window.ink
    }
    contentItem: Txt { leftPadding: 12; verticalAlignment: Text.AlignVCenter; text: control.displayText; font.weight: Font.DemiBold; font.pixelSize: 12 }
    indicator: IconImage {
        x: control.width - width - 10
        anchors.verticalCenter: parent.verticalCenter
        width: 16
        height: 16
        sourceSize: Qt.size(16, 16)
        source: "icons/down.svg"
        color: window.muted
    }
    delegate: T.ItemDelegate {
        id: choice
        required property int index
        required property string modelData
        width: control.width - 8
        height: 28
        highlighted: control.highlightedIndex === index
        background: Rectangle { radius: 6; color: choice.highlighted || choice.hovered ? window.tonal : "transparent" }
        contentItem: Txt { leftPadding: 10; verticalAlignment: Text.AlignVCenter; text: choice.modelData; font.pixelSize: 12; font.weight: control.currentIndex === choice.index ? Font.DemiBold : Font.Normal }
    }
    popup: T.Popup {
        y: control.height + 4
        width: control.width
        implicitHeight: contentItem.implicitHeight + 8
        margins: 8
        padding: 4
        background: Rectangle { radius: 10; color: window.night ? "#1C2029" : "#FFFFFF"; border.width: 1; border.color: window.line }
        contentItem: ListView {
            implicitHeight: contentHeight
            clip: true
            model: control.delegateModel
            currentIndex: control.highlightedIndex
        }
    }
}
