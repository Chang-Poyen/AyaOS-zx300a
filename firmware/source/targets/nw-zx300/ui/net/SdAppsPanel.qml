import QtQuick 2.3
import "AyaDesk.js" as Desk
import "../i18n/Tr.js" as Tr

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
    property string warning: ""  // English key, translated at display time
    property string warningCode: ""
    readonly property string warningText: warning ? t(warning, warningCode) : ""
    function t(key, arg) { return Desk.t(key, arg) + (typeof viewstyle !== "undefined" && viewstyle ? viewstyle.empty_string : "") }
    function appName(app) { return Desk.appName(app.id, app.name, app.names) + (typeof viewstyle !== "undefined" && viewstyle ? viewstyle.empty_string : "") }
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
        else if (operation === "forget") { leaveApp(); warning = "You’ll be asked again next time." }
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
        warning = adding ? "Added to Home. Hold the icon to move it." : "Removed from Home."
    }
    function confirm(remember) {
        if (mode !== "confirm" || !selected || !hash) return
        send({op:"open", id:selected.id, hash:hash, remember:!!remember,
              language:content.ayaLanguage, labels:true})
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
            MISSING: "App not found. Check that the card is inserted.",
            CARD: "Cannot read the card. Check the NextmanApps folder.",
            RECHECK: "Confirmation expired. Select the app again.",
            CHANGED: "App changed. Confirm the version again.",
            DENIED: "Apps cannot run from this card right now.",
            EXEC: "This app cannot run on this Walkman.",
            SAVE: "Could not save trust settings. Try Open once.",
            QML: "Cannot load the UI. Check the Qt version and root component.",
            ABI: "An ARMv7 Linux app is required.",
            DYNAMIC: "Use a statically linked build.",
            OFFLINE: "Launcher not responding. Restart the Walkman and try again."
        }
        warningCode = String(code)
        warning = desc[code] || "Cannot read the app files. (%1)"
        if (!selected && direct) {
            var pin = Desk.pinOf(direct)
            if (pin) selected = {id:direct, name:pin.label, names:pin.names}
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
            objectName: "sdTitle"
            text: panel.mode === "app" && panel.selected ? panel.appName(panel.selected) : panel.t("SD Apps")
            textFormat: Text.PlainText; elide: Text.ElideRight; color: "white"; font.pixelSize: 29
        }
        Rectangle {
            objectName: "sdHeaderButton"
            anchors.right: parent.right
            width: 140; height: parent.height
            color: headerTap.pressed ? "#373737" : "transparent"
            Text {
                anchors.centerIn: parent; color: panel.gold; font.pixelSize: 21
                text: panel.t(panel.mode === "list" ? "Refresh" : "Back to list")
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
            objectName: "sdCount"
            text: "microSD    /    " + panel.t(panel.apps.length === 1 ? "1 app" : "%1 apps", panel.apps.length)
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
                    text: panel.appName(modelData); textFormat: Text.PlainText; elide: Text.ElideRight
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
            width: parent.width - 48; wrapMode: Text.Wrap
            text: panel.t("Copy app folders to NextmanApps on the microSD card, then tap Refresh.")
            horizontalAlignment: Text.AlignHCenter
        }
        Text {
            id: hint
            anchors { bottom: parent.bottom; left: parent.left; right: parent.right; bottomMargin: 15 }
            horizontalAlignment: Text.AlignHCenter; color: panel.warning ? panel.gold : "#bbbbbb"
            font.pixelSize: 19; wrapMode: Text.Wrap
            text: panel.warningText || (panel.skipped ? panel.t("Skipped %1", panel.skipped) + "   ·   " : "")
                + panel.t("Hold an icon to manage Home shortcuts.")
        }
    }
    Column {
        width: parent.width-60; x: 30; y: 104
        visible: panel.mode !== "app" && panel.mode !== "list"
        spacing: 15
        Text {
            width: parent.width; font.pixelSize: 30; color: "#ffffff"; elide: Text.ElideRight
            textFormat: Text.PlainText
            text: panel.selected ? panel.appName(panel.selected) : panel.t(panel.mode === "busy" ? "Reading the card…" : "SD Apps")
        }
        Text {
            width: parent.width; font.pixelSize: 20; color: "#bcbcbc"; textFormat: Text.PlainText; elide: Text.ElideRight
            visible: !!panel.selected && !!panel.selected.version
            text: visible ? panel.selected.engine+"    /    v"+panel.selected.version+"    /    "+panel.selected.id : ""
        }
        Text {
            width: parent.width; wrapMode: Text.Wrap; font.pixelSize: 22; color: "#ededed"
            text: panel.mode === "confirm" ? panel.t("This app can read and write data on your Walkman. Only open apps you trust.")
                : panel.mode === "busy" && panel.selected ? panel.t("Opening…") : ""
            visible: !!text
        }
        Text {
            width: parent.width; color: "#bbbbbb"; font.pixelSize: 18
            visible: panel.mode === "confirm"
            text: "SHA-256    "+panel.hash.slice(0,16)+"…"
        }
        Text {
            width: parent.width; wrapMode: Text.Wrap; color: panel.gold; font.pixelSize: 20
            objectName: "sdWarning"
            textFormat: Text.PlainText; text: panel.warningText; visible: !!text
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
                    text: panel.t(modelData==="remember" ? "Trust this version and open" : modelData==="once" ? "Open once" :
                        modelData==="pin" ? (panel.pinned ? "Remove Home shortcut" : "Add Home shortcut") :
                        modelData==="start" ? "Open app" : modelData==="refresh" ? "Refresh" : "Forget trust decision")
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
        // Parent API for single-file QML apps. Native apps get the same tag at open.
        readonly property string ayaLanguage: Tr.languageTag() + (typeof viewstyle !== "undefined" && viewstyle ? viewstyle.empty_string : "")
        function ayaText(en, zhCN, zhTW, ja) {
            var text = ayaLanguage === "zh-CN" ? zhCN : ayaLanguage === "zh-TW" ? zhTW : ayaLanguage === "ja" ? ja : en
            return text || en
        }
        anchors { top: header.bottom; bottom: parent.bottom; left: parent.left; right: parent.right }
        clip: true
        visible: panel.mode === "app"
    }
}
