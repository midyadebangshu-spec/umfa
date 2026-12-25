import QtQuick
import QtQuick.Templates as T

// One of a list that drops down
T.ComboBox {
    id: control
    // The one chosen. A new list puts the box back to its first line, so it is set again after
    property int at: 0
    onAtChanged: currentIndex = at
    onModelChanged: currentIndex = at
    Component.onCompleted: currentIndex = at
    signal chosen(int index)
    onActivated: index => chosen(index)
    implicitHeight: 32
    implicitWidth: 180
    focusPolicy: Qt.StrongFocus

    background: Rectangle {
        radius: 10
        color: window.sign
        border.width: control.visualFocus ? 2 : 0
        border.color: window.ink
    }
    contentItem: Txt { leftPadding: 12; rightPadding: 28; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight; text: control.displayText; font.pixelSize: 13; font.weight: Font.DemiBold }
    indicator: Txt { x: control.width - width - 11; anchors.verticalCenter: parent.verticalCenter; text: "▾"; color: window.muted; font.pixelSize: 12 }
    delegate: T.ItemDelegate {
        id: choice
        required property int index
        required property string modelData
        width: control.width - 8
        height: 32
        highlighted: control.highlightedIndex === index
        background: Rectangle { radius: 6; color: choice.highlighted || choice.hovered ? window.sign : "transparent" }
        contentItem: Txt { leftPadding: 8; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight; text: choice.modelData; font.pixelSize: 13; font.weight: control.currentIndex === choice.index ? Font.DemiBold : Font.Normal }
    }
    popup: T.Popup {
        y: control.height + 4
        width: control.width
        implicitHeight: Math.min(contentItem.implicitHeight + 8, 296)
        margins: 8
        padding: 4
        background: Rectangle { radius: 12; color: window.night ? "#1C2029" : "#FFFFFF"; border.width: 1; border.color: window.line }
        contentItem: ListView {
            implicitHeight: contentHeight
            clip: true
            model: control.delegateModel
            currentIndex: control.highlightedIndex
            boundsBehavior: Flickable.StopAtBounds
        }
    }
}
