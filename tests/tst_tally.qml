import QtQuick 2.3
import QtTest 1.0

Item {
    id: frame
    width: 480; height: 598
    property int exits: 0
    TestCase {
        name: "Tally"
        when: windowShown
        function test_run() {
            var c = Qt.createComponent(Qt.resolvedUrl("../examples/tally/main.qml"))
            compare(c.status, Component.Ready, c.errorString())
            var app = c.createObject(frame)
            verify(app !== null)
            app.returnToSony.connect(function () { frame.exits++ })
            compare(app.width, 480); compare(app.height, 598)
            compare(app.count, 0)
            mouseClick(app, 186, 197)
            mouseClick(app, 440, 440)
            compare(app.count, 2)
            app.count = 9999
            mouseClick(app, 230, 200)
            compare(app.count, 9999)
            mouseClick(app, 120, 527)
            compare(app.count, 0)
            mouseClick(app, 405, 527)
            compare(frame.exits, 1)
            app.destroy()
        }
    }
}
