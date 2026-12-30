import QtQuick 2.3

Rectangle {
    id: page
    anchors.fill: parent
    color: "#111315"
    property int count: 0
    signal returnToSony()

    Rectangle {
        x: 20; y: 20; width: 440; height: 440; radius: 18
        color: plus.pressed ? "#373b40" : "#202428"
        Text {
            anchors.centerIn: parent
            text: page.count
            color: "white"; font.pixelSize: 100
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            y: 340; text: "點一下加 1"
            color: "#ffd200"; font.pixelSize: 25
        }
        MouseArea {
            id: plus
            anchors.fill: parent
            onClicked: if (page.count < 9999) page.count++
        }
    }
    Repeater {
        model: ["歸零", "返回音樂庫"]
        delegate: Rectangle {
            x: 20 + index * 226; y: 482
            width: 214; height: 92; radius: 8
            color: button.pressed ? "#555555" : "#31363a"
            Text {
                anchors.centerIn: parent
                text: modelData
                color: "white"; font.pixelSize: 24
            }
            MouseArea {
                id: button
                anchors.fill: parent
                onClicked: {
                    if (index === 0) page.count = 0
                    else page.returnToSony()
                }
            }
        }
    }
}
