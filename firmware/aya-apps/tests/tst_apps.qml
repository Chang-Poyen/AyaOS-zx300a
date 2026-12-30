import QtQuick 2.3
import QtTest 1.0
import "net"
import "i18n/Tr.js" as Tr

Item {
    id: root
    width: 480; height: 674
    property QtObject viewstyle: QtObject { property string empty_string: "" }
    property int exits: 0
    SdAppsPanel {
        id: panel
        anchors.fill: parent
        onClosed: root.exits++
    }
    TestCase {
        name: "SdLanguages"
        when: windowShown
        function show(tag) {
            Tr.force(tag)
            root.viewstyle.empty_stringChanged()
        }
        function open(id) {
            panel.shown(id)
            tryCompare(panel, "mode", "confirm", 4000)
            compare(panel.selected.id, id)
            panel.confirm(false)
            tryCompare(panel, "mode", "app", 4000)
            if (id !== "tally") tryCompare(panel.live, "ready", true, 5000)
            wait(40)
            return panel.live
        }
        function click(app, x, y) {
            var n = app.seq
            mouseClick(app,x,y)
            tryCompare(app, "received", n+1, 3000)
            tryCompare(app, "ready", true, 2000)
        }
        function closeApp(app,x,y) {
            var n = root.exits
            mouseClick(app,x,y)
            tryCompare(root, "exits", n+1, 4000)
            compare(panel.live,null)
            wait(65)
        }
        function test_1_tally() {
            show("zh_CN")
            var app = open("tally")
            var hint = findChild(app, "tallyHint")
            compare(hint.text, "点一下加 1")
            mouseClick(app, 120, 116)
            show("zh_TW")
            compare(hint.text, "點一下加 1")
            show("ja")
            compare(hint.text, "タップで 1 増やす")
            compare(app.count, 1)
            show("de")
            compare(hint.text, "Tap to add 1")
            closeApp(app, 340, 520)
        }
        function test_2_apps_data() {
            return [
              {tag:"en", title:"Calculator", error:"Error", start:"Tap to start", again:"Tap again", keep:"Keep time", hint:"Tap a color. Tap again to return.", exit:"Exit"},
              {tag:"zh_CN", title:"计算器", error:"错误", start:"点按开始", again:"再点一次", keep:"跟着节拍点按", hint:"点按颜色，再点一次返回", exit:"退出"},
              {tag:"zh_TW", title:"計算機", error:"錯誤", start:"點按開始", again:"再點一次", keep:"跟著節拍點按", hint:"點選顏色，再點一次返回", exit:"離開"},
              {tag:"ja", title:"電卓", error:"エラー", start:"タップして開始", again:"もう一度タップ", keep:"拍に合わせて", hint:"色をタップ、もう一度で戻る", exit:"終了"},
              {tag:"de", title:"Calculator", error:"Error", start:"Tap to start", again:"Tap again", keep:"Keep time", hint:"Tap a color. Tap again to return.", exit:"Exit"}
            ]
        }
        function check(app,i,value) {
            compare(app.labels[i].value,value)
            var label=findChild(app,"ayaLabel_"+i)
            verify(!!label)
            compare(label.text,value)
            verify(!label.truncated,value)
        }
        function test_2_apps(d) {
            show(d.tag)
            var calc=open("calc")
            compare(findChild(panel,"sdTitle").text,d.title)
            check(calc,2,d.exit)
            compare(calc.captions("L 0 0 481 40 22 ffffff invalid").length,0)
            compare(calc.captions("L 0 0 100 40 22 ffffff <b>text</b>")[0].value,"<b>text</b>")
            click(calc,60,250)
            click(calc,180,164)
            click(calc,60,540)
            click(calc,420,350)
            check(calc,0,d.error)
            closeApp(calc,340,540)

            var tempo=open("tempo")
            check(tempo,1,d.start)
            check(tempo,3,d.exit)
            click(tempo,240,290)
            check(tempo,1,d.again)
            wait(175)
            click(tempo,240,290)
            check(tempo,1,d.keep)
            click(tempo,120,535)
            check(tempo,1,d.start)
            closeApp(tempo,350,535)

            var colors=open("palette")
            check(colors,0,d.hint)
            check(colors,1,d.exit)
            click(colors,33,54)
            compare(colors.labels.length,0)
            compare(findChild(colors,"ayaLabel_0"),null)
            click(colors,33,54)
            check(colors,0,d.hint)
            closeApp(colors,421,528)
        }
    }
}
