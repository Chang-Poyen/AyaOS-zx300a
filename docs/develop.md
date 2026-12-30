# 古法編程，手寫第一個 App

想自己寫，就從一個畫面、兩個檔案開始。這個「隨手計數」只在記憶體裡記數，點一下加 1，按「歸零」清零，按「返回音樂庫」結束。整個練習可以離線完成。

## 先找到開發目錄

解壓 **AyaOS-SDK-Guide.zip**，在同時看到 `tools` 和 `examples` 的目錄打開終端機。以下命令都從這一層執行。若電腦會自動把 ZIP 解到同名資料夾，進入那一層即可。

```text
README.md
docs/                    手冊與介面預覽
examples/
  tally/                 這一課的完成版
  calc/  tempo/  palette/ 原生範例
  draw.hpp               C++ 範例共用繪圖工具
sdk/aya.hpp              C++ 畫面與輸入
sdk/aya.rs               Rust 畫面與輸入
sdl-arm/                 ARM SDL2 標頭、靜態庫及授權
tools/build-app.py       打包單一 App
tools/check-frame.py     檢查電腦版原生範例
tests/tst_tally.qml      計數器互動測試
```

想先跑完成版，直接跳到「打包與實測」，把 `examples/counter` 換成 `examples/tally` 即可。想跟著手寫，建立一個新資料夾，保留原範例當作對照。

```sh
mkdir -p examples/counter
```

要讓計數器隨 Sony 顯示語言切換，可先跟著下方完成單語版，再參照 [QML 四語用法](languages.md) 和 [tally 範例](../examples/tally/main.qml)。

## 第一步，取名字

建立 `examples/counter/app.json`。`counter` 是機器認的識別碼，`name` 是人看到的名稱。`runtime` 決定啟動方式，`engine` 只用於顯示。

```json
{"name":"隨手計數","version":"1.0","runtime":"qml","engine":"QML"}
```

## 第二步，寫畫面

將下方完整內容存成 `examples/counter/main.qml`，編碼用 UTF-8。播放器已提供上方的標題和返回鍵，剩下 480 × 598 像素交給 App。

```qml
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
```

`count` 變動時，綁定它的文字會自動更新。`page.returnToSony()` 只發出訊號，由啟動器負責收起畫面。直接結束承載 QML 的行程會影響 Sony 播放器，請用這個訊號退出。

這版在 Sony 的 Qt 5.3.2 行程內執行，使用 `import QtQuick 2.3`。請把畫面和邏輯寫在同一份 QML。啟動器以 `Qt.createQmlObject` 建立元件，沒有把卡上的 App 目錄加入匯入路徑。電腦預覽能載入旁邊的 QML 或圖片，並不保證播放器也找得到。需要讀檔時使用非同步操作，避免讓 Sony 介面停住。

## 第三步，打包與實測

只有 QML 時，手動將這兩個檔案放在同一個 App 資料夾也能安裝。使用工具可先檢查識別碼、描述檔、長度和圖示尺寸。以下以 Python 3.11 測試。

```sh
python3 tools/build-app.py qml examples/counter out/NextmanApps
```

打開 `out/NextmanApps/counter`，確認只有同層的 `app.json` 和 `main.qml`，有自訂圖示時還會多出 PNG。工具會拒絕覆蓋同名輸出。下一次可將最後的路徑改為 `out-v2/NextmanApps`。

若電腦裝有 Qt 5 的 qmltestrunner，先測手冊附的完成版。想測自己寫的版本，請複製測試檔到相同的 tests 目錄，把載入路徑從 `../examples/tally/main.qml` 改成 `../examples/counter/main.qml`。

```sh
qmltestrunner -input tests/tst_tally.qml
```

最後依[安裝說明](install.md)只複製 `counter`。確認點兩下顯示 2，歸零後顯示 0，退出後回到音樂庫，再次開啟從 0 開始。這一步會測到電腦上沒有的 Sony 返回行為。

## 第四步，畫一個像 Sony 的圖示

在 `app.json` 旁放 `icon.png` 和 `icon_pressed.png`，兩張都是 **220 × 88 PNG，每張最多 8192 位元組**。沒有圖示時，啟動器會用預設圖。只有一般圖示時，按下也沿用同一張。

```text
┌────────────┬─────────────────────────────┐
│ 左 64 px   │ 右 156 px                   │
│ 圖案置中   │ 留給系統繪製名稱            │  88 px
└────────────┴─────────────────────────────┘
                   220 px
```

用黑色不透明底板，將左邊的圖案挖空為透明，讓 Sony 的主題色透出來。按下版本可以改用深灰底。右邊保持平整，避免把文字畫進 PNG。可打開 `examples/calc/icon.png` 參照，也可閱讀 `tools/icons.py` 的繪圖方式。製作自訂圖時另存新檔，直接執行該腳本會重畫內建範例。

## 自己加一道練習

在根元件加入 `readonly property int groups: Math.floor(count / 5)`。再在上方空白處加一個 Text，將文字綁定到 `"完成 " + page.groups + " 組"`。讓組數從 `count` 推算，按歸零時就不用重設兩份資料。試著檢查第 4、5、10 次和歸零後的結果，依序應是 0、1、2、0 組。

需要逐像素畫圖或重用既有程式碼時，接著讀[原生開發與格式規格](native.md)。
