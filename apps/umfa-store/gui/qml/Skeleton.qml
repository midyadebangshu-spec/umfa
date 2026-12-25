import QtQuick

// The shape of Discover while the lists are read
Item {
    id: bones
    component Bone: Rectangle {
        radius: 14
        color: window.soft
        SequentialAnimation on opacity {
            running: bones.visible && window.motion > 0
            loops: Animation.Infinite
            NumberAnimation { to: 0.45; duration: 650 }
            NumberAnimation { to: 1; duration: 650 }
        }
    }
    Column {
        x: window.margin
        y: 24
        width: window.inner
        spacing: 28
        Bone { width: parent.width; height: 416; radius: 20 }
        Bone { width: 180; height: 20; radius: 8 }
        Grid {
            columns: 2
            columnSpacing: 12
            rowSpacing: 12
            Repeater {
                model: 6
                Bone { width: (window.inner - 12) / 2; height: 68 }
            }
        }
    }
}
