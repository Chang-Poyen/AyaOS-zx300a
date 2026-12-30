import QtQuick 2.3

Rectangle {
    id: bridge
    anchors.fill: parent
    objectName: "ayaNative"
    color: "#0d1722"
    readonly property string room: "file:///tmp/aya-apps/run/"
    readonly property bool exitAppToSony: true
    signal returnToSony()
    property int token: 0
    property int seq: 0
    property int counter: -1
    property int received: -1
    property int beat: 0
    property bool active: false
    property bool finished: false
    property var request: null
    property var reader: null
    property string failure: ""
    property string message: "正在讀取畫面…"
    readonly property bool ready: active && received === seq && frame.status === Image.Ready

    function writeFile(name, data) {
        try {
            var x = new XMLHttpRequest()
            x.open("PUT", room + name)
            x.send(data + "\n")
            return true
        } catch (err) { return false }
    }
    function stop() {
        if (finished) return
        finished = true
        deadline.stop()
        if (active) writeFile("command", "STOP " + token)
        active = false
        if (request) {
            var x = request
            request = null
            try { x.abort() } catch (err) {}
        }
    }
    function fail(code) {
        if (finished) return
        stop()
        failure = code
        var descriptions = {
            OFFLINE: "找不到啟動器。請確認 服務 已啟動，並且介面可讀寫暫存目錄。",
            IMAGE: "卡上的 程式 檔案缺失，或與啟動器的版本不同。",
            DENIED: "記憶卡禁止執行程式，或目前帳號沒有執行權限。",
            EXEC: "系統無法執行這個 ARM 程式。",
            CHILD: "程式 已意外結束。",
            FRAME: "無法讀取 應用畫面。",
            TIMEOUT: "等待 程式 回應逾時，已停止這次連線。"
        }
        message = descriptions[code] || descriptions.OFFLINE
    }
    function pulse() {
        if (!writeFile("pulse", token + " " + (++beat))) fail("OFFLINE")
    }
    function accept(body) {
        if (finished) return
        var fields = body.trim().split(/\s+/)
        if (Number(fields[1]) !== token) return
        if (fields[0] === "EXIT" && fields[2] === "0") {
            active = false
            stop()
            returnToSony()
        } else if (fields[0] === "ERROR") {
            fail(fields[2])
        } else if (fields[0] === "FRAME" && fields.length === 4 &&
                   Number(fields[2]) === seq && received < seq) {
            received = seq
            frame.source = room + "frame.bmp?v=" + token + "-" + seq
            if (finished) return
            counter = Number(fields[3])
            deadline.stop()
        }
    }
    function poll() {
        if (request || finished) return
        var x = reader || new XMLHttpRequest()
        reader = x
        request = x
        x.onreadystatechange = function() {
            if (finished || request !== x || x.readyState !== XMLHttpRequest.DONE) return
            request = null
            var body = ""
            try { body = x.responseText || "" } catch (err) {}
            if (body) accept(body)
        }
        try {
            x.open("GET", room + "info")
            x.send()
        } catch (err) { fail("OFFLINE") }
    }
    function tap(x, y) {
        if (!ready || width < 1 || height < 1) return
        ++seq
        deadline.restart()
        var point = Math.floor(x * 480 / width) + " " + Math.floor(y * 598 / height)
        if (!writeFile("command", "TAP " + token + " " + seq + " " + point)) fail("OFFLINE")
    }
    Timer { id: deadline; interval: 8000; onTriggered: bridge.fail("TIMEOUT") }
    Timer { interval: 100; running: bridge.visible && !bridge.finished; repeat: true; onTriggered: bridge.poll() }
    Timer { interval: 2000; running: bridge.active; repeat: true; onTriggered: bridge.pulse() }
    Component.onCompleted: { active = true; pulse(); deadline.start() }
    onVisibleChanged: if (!visible && active) stop()
    Component.onDestruction: stop()

    Image {
        id: frame
        objectName: "ayaFrame"
        anchors.fill: parent
        cache: false
        visible: !bridge.failure && status === Image.Ready
        onStatusChanged: if (status === Image.Error) bridge.fail("FRAME")
        MouseArea {
            anchors.fill: parent
            enabled: bridge.ready
            onClicked: bridge.tap(mouse.x, mouse.y)
        }
    }
    Column {
        anchors.centerIn: parent
        width: parent.width - 72
        spacing: 28
        visible: !frame.visible
        Text {
            width: parent.width; horizontalAlignment: Text.AlignHCenter
            text: "AyaOS"; color: "#77e3c8"; font.pixelSize: 24
        }
        Text {
            width: parent.width; horizontalAlignment: Text.AlignHCenter
            text: bridge.message; wrapMode: Text.Wrap; color: "#f1f5fa"; font.pixelSize: 23
        }
        Rectangle {
            objectName: "ayaReturn"
            anchors.horizontalCenter: parent.horizontalCenter
            width: 265; height: 66; radius: 12; color: "#77e3c8"
            Text { anchors.centerIn: parent; color: "#0d1722"; text: "返回 Walkman"; font.pixelSize: 23 }
            MouseArea { anchors.fill: parent; onClicked: { bridge.stop(); bridge.returnToSony() } }
        }
    }
}
