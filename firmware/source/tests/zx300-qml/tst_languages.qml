import QtQuick 2.3
import QtTest 1.0
import "../../targets/nw-zx300/ui/i18n/Tr.js" as Tr
import "../../targets/nw-zx300/ui/i18n/PatchmanText.js" as Settings
import "../../targets/nw-zx300/ui/net/NetText.js" as Net
import "../../targets/nw-zx300/ui/net/AyaDesk.js" as Desk
import "../../targets/nw-zx300/ui/dsee/DseeText.js" as Dsee
import "../../targets/nw-zx300/ui/wifi/WifiText.js" as Wifi
import "../../targets/nw-zx300/ui/nfc/NfcText.js" as Nfc
import "../../targets/nw-zx300/ui/usbdac/UsbDacText.js" as Dac
import "../../targets/nw-zx300/ui/info/InfoText.js" as Info
import "../../targets/nw-zx300/ui/cassette/CassetteText.js" as Cassette
import "../../targets/nw-zx300/ui/search/Keyboards.js" as Keys

TestCase {
    name: "Languages"
    function cleanup() { Tr.force("") }

    function test_sony() {
        compare(Tr.detect("000042", "键盘"), "zh_CN")
        compare(Tr.detect("开启", "990007"), "zh_CN")
        compare(Tr.detect("開啟", "鍵盤"), "zh_TW")
        compare(Tr.detect("開啟", ""), "zh_TW")
        compare(Tr.detect("オン", "990007"), "ja")
        compare(Tr.detect("", "キーボード"), "ja")
        compare(Tr.detect("On", "Keyboard"), "en")
        compare(Tr.detect("Ein", "Tastatur"), "en")
        compare(Tr.detect("000042", "990007"), "en")
        compare(Tr.detect("", ""), "en")
    }

    function test_fallback() {
        Tr.force("zh_CN")
        compare(Tr.pick({"New": ["新", "新しい"]}, "New"), "New")
        compare(Tr.pick({}, "Missing %1", 42), "Missing 42")
        compare(Tr.pick({}, "%1 + %2", "%2", "$1"), "%2 + $1")
        compare(Net.tm("Signed in as Aya."), "已使用 Aya 登录。")
        compare(Net.youtubeLanguage(), "zh-CN")
        Tr.force("de")
        compare(Net.youtubeLanguage(), "en")
        compare(Desk.t("Refresh"), "Refresh")
        compare(Desk.t("%1 apps", 4), "4 apps")
    }

    function slots(s) { return (s.match(/%[1-9][0-9]*/g) || []).sort().join(",") }
    function test_all_tables() {
        var tables = [Settings.T, Net.T, Desk.T, Dsee.T, Wifi.T, Nfc.T, Dac.T, Info.T, Cassette.T, Keys.T]
        var languages = ["zh_TW", "ja", "zh_CN", "en"]
        for (var l = 0; l < languages.length; ++l) {
            Tr.force(languages[l])
            for (var i = 0; i < tables.length; ++i) {
                var table = tables[i]
                verify(Object.keys(table).length > 0)
                for (var key in table) {
                    var row = table[key]
                    compare(row.length, 3, key)
                    var expected = l === 3 ? key : row[l]
                    verify(typeof expected === "string" && !!expected, key)
                    compare(slots(expected), slots(key), key)
                    compare(Tr.pick(table, key), expected, key)
                }
            }
        }
    }
}
