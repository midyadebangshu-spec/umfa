import QtQuick

// A piece of glass: a see-through body, light caught along its top and a fine rim
Rectangle {
    radius: height / 2
    color: view.soft
    border.width: 1
    border.color: view.rim

    Rectangle {
        anchors { fill: parent; margins: 1 }
        radius: Math.max(0, parent.radius - 1)
        gradient: Gradient {
            GradientStop { position: 0; color: view.sheen }
            GradientStop { position: 0.55; color: "#00FFFFFF" }
        }
    }
}
