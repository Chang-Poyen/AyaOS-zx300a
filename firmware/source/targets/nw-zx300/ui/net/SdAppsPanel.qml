import QtQuick 2.3
import "AyaDesk.js" as Desk

Rectangle {
    id: panel
    objectName: "sdAppsPanel"
    color: "#000000"
    property var net: null
    property var dialogs: null
    signal closed()

    readonly property string room: "file:///tmp/aya-apps/"
    readonly property color gold: "#ffd200"
    property var desk: null
    property var apps: []
    property var selected: null
    property var live: null
    property string mode: "list"
    property string warning: ""
    property string direct: ""
    property string hash: ""
    property bool pinned: false
    property int skipped: 0
    property int ticket: 0
    property string operation: ""
    property var reader: null
    property var writer: null
    property var reply: null
    property bool waiting: false
    property int lastTicket: 0
    function send(obj) {
        var token = Math.floor(Math.random()*900000000)+1
        if (token === lastTicket) ++token
        obj.ticket = lastTicket = ticket = token
        operation = obj.op
        mode = "busy"
        var w = new XMLHttpRequest()
        writer = w
        try {
            w.open("PUT", room+"request")
            w.send(JSON.stringify(obj)+"\n")
            timeout.restart()
            poll.restart()
        } catch (err) { fail("OFFLINE") }
    }
    function check() {
        if (waiting || !ticket) return
        var x = reader || new XMLHttpRequest()
        reader = x
        var token = ticket
        waiting = true
        x.onreadystatechange = function () {
            if (token !== panel.ticket || !panel.waiting || x.readyState !== XMLHttpRequest.DONE) return
            panel.waiting = false
            var r
            try { r = JSON.parse(x.responseText) } catch (e) {}
            if (!r || r.ticket !== token) { poll.restart(); return }
            timeout.stop()
            panel.reply = r
            step.restart()
        }
        try {
            x.open("GET", room+"reply")
            x.send()
        } catch (err) { fail("OFFLINE") }
    }
    Timer { id: poll; interval: 65; onTriggered: panel.check() }
    Timer { id: step; interval: 1; onTriggered: panel.receive() }
    Timer { id: timeout; interval: 10000; onTriggered: panel.fail("OFFLINE") }
    function cancel() {
        poll.stop(); step.stop(); timeout.stop()
        var stop = operation === "open" && ticket && selected && selected.runtime === "native"
        var token = ticket
        ticket = 0
        reply = null
        if (waiting && reader) {
            waiting = false
            var x = reader
            reader = null
            try { x.abort() } catch (err) {}
        }
        if (stop) stopSession(token)
    }
    function stopSession(token) {
        try {
            var w = new XMLHttpRequest()
            w.open("PUT",room+"run/command")
            w.send("STOP "+token+"\n")
        } catch (err) {}
    }
    function receive() {
        var r = reply
        if (!ticket || !r || ticket !== r.ticket) return
        ticket = 0
        reply = null
        if (r.error) { fail(r.error); return }
        if (operation === "scan") {
            apps = r.apps
            skipped = r.skipped
            mode = "list"
            if (direct) {
                for (var i=0; i<apps.length; ++i) {
                    if (apps[i].id === direct) { choose(i); return }
                }
                fail("MISSING")
            }
        } else if (operation === "inspect") {
            selected = r.app
            hash = r.hash
            pinned = !!Desk.pinOf(selected.id)
            mode = "confirm"
            if (r.trusted) confirm(false)
        } else if (operation === "open") launch(r)
        else if (operation === "forget") { leaveApp(); warning = "下次開啟時會再次詢問" }
    }
    function choose(i) {
        if (mode !== "list" || !apps[i]) return
        selected = apps[i]
        warning = ""
        send({op:"inspect",id:selected.id})
    }
    function manage(i) {
        if (mode !== "list" || !apps[i]) return
        selected = apps[i]
        pinned = !!Desk.pinOf(selected.id)
        warning = ""
        mode = "actions"
    }
    function togglePin() {
        if (!selected || (mode !== "actions" && mode !== "confirm" && mode !== "error")) return
        var adding = !pinned
        var msg = Desk.change(selected, adding)
        if (msg) { warning = msg; return }
        pinned = adding
        if (mode !== "confirm") leaveApp()
        warning = adding ? "已加入首頁，長按圖示可移動" : "已從首頁移除"
    }
    function confirm(remember) {
        if (mode !== "confirm" || !selected || !hash) return
        send({op:"open", id:selected.id, hash:hash, remember:!!remember})
    }
    Component { id: nativeComponent; AyaNative {} }
    function launch(r) {
        var obj = null
        try {
            obj = r.native ? nativeComponent.createObject(content,{token:r.ticket})
                : Qt.createQmlObject(r.code, content, "Aya_" + selected.id + ".qml")
            if (!obj || obj.parent !== content || typeof obj.width !== "number") throw "root"
            live = obj
            if (obj.returnToSony && obj.returnToSony.connect) {
                obj.returnToSony.connect(function () {
                    if (panel.live !== obj || panel.mode !== "app") return
                    panel.leaveApp()
                    panel.closed()
                })
            }
            mode = "app"
        } catch (err) {
            if (obj) obj.destroy()
            live = null
            if (r.native) stopSession(r.ticket)
            fail("QML")
        }
    }
    function fail(code) {
        cancel()
        var desc = {
            MISSING:"找不到這個 App，請確認記憶卡已插入。",
            CARD:"無法讀取 microSD，請檢查 NextmanApps 資料夾。",
            RECHECK:"確認已逾時，請重新選取。",
            CHANGED:"App 已變更，請重新確認版本。",
            DENIED:"記憶卡暫時無法執行程式。",
            EXEC:"這個程式無法在本機執行。",
            SAVE:"無法儲存信任設定，可選擇只開啟一次。",
            QML:"無法載入介面，請檢查 Qt 版本及根元件。",
            ABI:"需要 ARMv7 Linux 格式的程式。",
            DYNAMIC:"請使用靜態連結版本。",
            OFFLINE:"啟動服務沒有回應，請確認已重新啟動播放器。"
        }
        warning = desc[code] || "檔案無法讀取，請檢查 App。 ("+code+")"
        if (!selected && direct) {
            var pin = Desk.pinOf(direct)
            if (pin) selected = {id:direct, name:pin.label}
        }
        pinned = !!(selected && Desk.pinOf(selected.id))
        mode = "error"
    }
    function leaveApp() {
        cancel()
        if (live) { live.visible = false; live.destroy(); live = null }
        selected = null
        hash = ""; warning = ""; direct = ""
        mode = "list"
    }
    function reset() { leaveApp(); apps = []; skipped = 0 }
    function shown(appId) {
        reset()
        desk = Desk.current
        direct = appId || ""
        send({op:"scan"})
    }
    function back() {
        if (mode !== "list") {
            var home = !!direct || !!(live && live.exitAppToSony === true)
            leaveApp()
            return home
        }
        reset()
        return true
    }
    onVisibleChanged: if (!visible) reset()
    Component.onDestruction: cancel()

    MouseArea { anchors.fill: parent }
    Rectangle {
        id: header
        width: parent.width; height: 76
        color: "#1c1c1c"
        Text {
            x: 22; width: parent.width-170
            anchors.verticalCenter: parent.verticalCenter
            text: panel.mode === "app" && panel.selected ? panel.selected.name : "SD 應用"
            textFormat: Text.PlainText; elide: Text.ElideRight; color: "white"; font.pixelSize: 29
        }
        Rectangle {
            objectName: "sdHeaderButton"
            anchors.right: parent.right
            width: 140; height: parent.height
            color: headerTap.pressed ? "#373737" : "transparent"
            Text {
                anchors.centerIn: parent; color: panel.gold; font.pixelSize: 21
                text: panel.mode === "list" ? "重新整理" : "返回清單"
            }
            MouseArea {
                id: headerTap
                anchors.fill: parent
                onClicked: if (panel.mode === "list") panel.shown(); else panel.leaveApp()
            }
        }
    }
    Item {
        anchors { top: header.bottom; bottom: parent.bottom; left: parent.left; right: parent.right }
        visible: panel.mode === "list"
        Text {
            x: 20; y: 14; color: "#b8b8b8"; font.pixelSize: 20
            text: "microSD    /    " + panel.apps.length + " 個應用"
        }
        GridView {
            id: library
            objectName: "sdList"
            anchors { top: parent.top; topMargin: 56; left: parent.left; right: parent.right; bottom: hint.top; bottomMargin: 12 }
            cellWidth: 240; cellHeight: 100
            model: panel.apps
            clip: true; boundsBehavior: Flickable.StopAtBounds
            delegate: Item {
                width: 240; height: 100
                objectName: "appTile_"+modelData.id
                Rectangle {
                    anchors { fill: mask; margins: 3 }
                    color: panel.desk ? panel.desk.backColor : "#ffffff"
                }
                Image {
                    id: mask
                    x: index%2===0 ? 12 : 8; width: 220; height: 88
                    source: hit.pressed ? modelData.pressed : modelData.icon
                }
                Text {
                    x: mask.x + 64; width: 156; height: 88
                    text: modelData.name; textFormat: Text.PlainText; elide: Text.ElideRight
                    wrapMode: Text.Wrap; maximumLineCount: 2; verticalAlignment: Text.AlignVCenter
                    lineHeightMode: Text.FixedHeight; lineHeight: 33; font.pixelSize: 26; font.weight: Font.Light; color: "white"
                }
                MouseArea {
                    id: hit
                    anchors.fill: mask
                    onClicked: panel.choose(index)
                    onPressAndHold: panel.manage(index)
                }
            }
        }
        Text {
            anchors.centerIn: parent
            visible: !panel.apps.length; font.pixelSize: 22; color: "#bababa"
            text: "把 App 資料夾放入 microSD 的\nNextmanApps，再按「重新整理」。"
            horizontalAlignment: Text.AlignHCenter
        }
        Text {
            id: hint
            anchors { bottom: parent.bottom; left: parent.left; right: parent.right; bottomMargin: 15 }
            horizontalAlignment: Text.AlignHCenter; color: panel.warning ? panel.gold : "#bbbbbb"
            font.pixelSize: 19; wrapMode: Text.Wrap
            text: panel.warning || (panel.skipped ? "略過 "+panel.skipped+" 個項目   ·   " : "")+"長按圖示管理首頁快捷方式"
        }
    }
    Column {
        width: parent.width-60; x: 30; y: 104
        visible: panel.mode !== "app" && panel.mode !== "list"
        spacing: 15
        Text {
            width: parent.width; font.pixelSize: 30; color: "#ffffff"; elide: Text.ElideRight
            textFormat: Text.PlainText
            text: panel.selected ? panel.selected.name : panel.mode === "busy" ? "正在讀取記憶卡…" : "SD 應用"
        }
        Text {
            width: parent.width; font.pixelSize: 20; color: "#bcbcbc"; textFormat: Text.PlainText; elide: Text.ElideRight
            visible: !!panel.selected && !!panel.selected.version
            text: visible ? panel.selected.engine+"    /    v"+panel.selected.version+"    /    "+panel.selected.id : ""
        }
        Text {
            width: parent.width; wrapMode: Text.Wrap; font.pixelSize: 22; color: "#ededed"
            text: panel.mode === "confirm" ? "此程式能讀寫播放器的資料。請只開啟來源可信的 App。"
                : panel.mode === "busy" && panel.selected ? "正在開啟…" : ""
            visible: !!text
        }
        Text {
            width: parent.width; color: "#bbbbbb"; font.pixelSize: 18
            visible: panel.mode === "confirm"
            text: "SHA-256    "+panel.hash.slice(0,16)+"…"
        }
        Text {
            width: parent.width; wrapMode: Text.Wrap; color: panel.gold; font.pixelSize: 20
            text: panel.warning; visible: !!text
        }
        Repeater {
            model: panel.mode === "confirm" ? ["remember","once","pin"] :
                   panel.mode === "actions" ? ["start","pin","forget"] :
                   panel.mode === "error" ? (panel.pinned ? ["refresh","pin"] : ["refresh"]) : []
            delegate: Rectangle {
                width: parent.width; height: 70; radius: 4
                objectName: "aya_"+modelData
                color: tap.pressed ? "#454545" : "#252525"
                Text {
                    anchors.centerIn: parent; font.pixelSize: 23; color: index===0 ? panel.gold : "#ffffff"
                    text: modelData==="remember" ? "信任此版本並開啟" : modelData==="once" ? "只開啟這次" :
                        modelData==="pin" ? (panel.pinned ? "移除首頁快捷方式" : "建立首頁快捷方式") :
                        modelData==="start" ? "開啟應用" : modelData==="refresh" ? "重新整理" : "清除信任設定"
                }
                MouseArea {
                    id: tap
                    anchors.fill: parent
                    onClicked: {
                        if (modelData==="pin") panel.togglePin()
                        else if (modelData==="refresh") panel.shown()
                        else if (modelData==="forget") panel.send({op:"forget",id:panel.selected.id})
                        else if (modelData==="start") panel.send({op:"inspect",id:panel.selected.id})
                        else panel.confirm(modelData==="remember")
                    }
                }
            }
        }
    }
    Item {
        id: content
        objectName: "sdContent"
        anchors { top: header.bottom; bottom: parent.bottom; left: parent.left; right: parent.right }
        clip: true
        visible: panel.mode === "app"
    }
}
