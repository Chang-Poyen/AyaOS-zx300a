import QtQuick 2.3

Rectangle {
    id: page
    anchors.fill: parent
    color: "#111315"
    property int count: 0
    signal returnToSony()
    // The launcher supplies these bindings on the root item's parent.
    function t(en, zhCN, zhTW, ja) {
        return parent && typeof parent.ayaText === "function" ? parent.ayaText(en, zhCN, zhTW, ja) : en
    }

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
            objectName: "tallyHint"
            y: 340; text: page.t("Tap to add 1", "点一下加 1", "點一下加 1", "タップで 1 増やす")
            color: "#ffd200"; font.pixelSize: 25
        }
        MouseArea {
            id: plus
            anchors.fill: parent
            onClicked: if (page.count < 9999) page.count++
        }
    }
    Repeater {
        model: [page.t("Reset", "归零", "歸零", "リセット"),
                page.t("Back to library", "返回音乐库", "返回音樂庫", "ライブラリーへ")]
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
