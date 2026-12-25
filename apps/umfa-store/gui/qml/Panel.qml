import QtQuick

// A soft card, told apart by its shade rather than a border
Rectangle {
    width: parent ? parent.width : 0
    height: 76
    radius: 16
    color: window.soft
}
