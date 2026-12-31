# SD App 跟隨系統語言

在 Walkman「設定 → 語言」選擇語言即可。**AyaOS 2026.12.30.1832、通用啟動器 1.1** 起，App 可直接使用啟動器提供的語言。語言來自 Sony 的介面翻譯，離線也可用。切換鍵盤、地區或 Wi-Fi 不會變更它。

| Sony 介面 | SDK 代碼 | 四語計算機的退出鍵 |
| --- | --- | --- |
| English | `en` | Exit |
| 简体中文 | `zh-CN` | 退出 |
| 繁體中文 | `zh-TW` | `離開` |
| 日本語 | `ja` | `終了` |
| 其他或無法辨識 | `en` | Exit |

舊版 1529 使用啟動器 1.0。僅複製新版 App 到舊系統時，原生範例沿用英文按鍵或圖示，QML 計數器顯示英文，清單名稱沿用 `name`。要自動切換四語需先裝支援 1.1 的系統。之後新增 App 只需要更新記憶卡上的檔案。

## 取得四語 SDK 和範例

**先確認版本。** 下載區的 `AyaOS-SDK-Guide.zip` 和 `AyaOS-Examples.zip` 來自 1529。要使用本章的 API，請用 [1832 原始碼](https://github.com/Chang-Poyen/AyaOS-zx300a/tree/v2026.12.30.1832)。從 GitHub 的 **Code → Download ZIP** 下載並解壓，在有 `tools/package-apps.py` 的目錄開啟終端機。

- **請 Agent 開發**或只想打包 SDK，請用 Python 3.11 執行 `python3 tools/package-apps.py out/sdk --sdk-only`。交給 Agent 的檔案是 `out/sdk/AyaOS-SDK-Guide.zip`。解壓後應有 `docs/languages.md`。這一步不用 ARM 編譯器。
- **自己寫 App** 時，也可直接在原始碼根目錄開發。請保留 `tools/`、`sdk/` 和 `examples/` 的相對位置。
- **要試三個四語範例**，請按[原生開發](native.md)準備 Zig 和 Rust 工具鏈，再執行 `python3 tools/package-apps.py out/apps`。解壓 `out/apps/AyaOS-Examples.zip`，依照[安裝步驟](install.md)複製選定的 App。兩個打包命令都需要新的輸出目錄。

在播放器上切換語言後，重新開啟新版計算機。英文顯示 `Exit`，日文顯示 `終了`。若只有清單換了語言，請核對卡上的 App 版本。系統無法替作者補上缺少的翻譯。

## 讓名稱出現在 SD 清單和首頁捷徑

`app.json` 保留原有的 `name`，另加選填的 `names`。加入翻譯時請提供英文 `en`。未填的語言顯示英文。沒有翻譯表時沿用原本的名稱。每個名稱最長 24 個 UTF-16 單位，整份描述檔最多 4096 位元組。

```json
{
  "name": "計算機",
  "names": {
    "en": "Calculator",
    "zh-CN": "计算器",
    "zh-TW": "計算機",
    "ja": "電卓"
  },
  "version": "1.1",
  "runtime": "native",
  "engine": "C++"
}
```

App 識別碼沿用資料夾名稱。切換語言不會換資料夾或重設信任。若修改 App 本身或描述檔，重新整理清單後可能要再次確認信任。既有捷徑會保留建立時的名稱資料，更新翻譯後可移除並重建捷徑。

## QML

在 `main.qml` 的根元件讀取 `parent.ayaLanguage`。用綁定讓畫面隨 Sony 的語言通知更新。`parent.ayaText` 與兩個原生 SDK 的參數順序都是英文、簡中、繁中、日文。缺漏或空字串回退到英文。以下也可放在沒有啟動器的電腦預覽。

```qml
import QtQuick 2.3
Rectangle {
    id: page
    anchors.fill: parent
    readonly property string language: parent && parent.ayaLanguage ? parent.ayaLanguage : "en"
    function t(en, zhCN, zhTW, ja) {
        return parent && typeof parent.ayaText === "function" ? parent.ayaText(en, zhCN, zhTW, ja) : en
    }
    Text {
        anchors.centerIn: parent
        text: page.t("Reset", "归零", "歸零", "リセット")
    }
}
```

子元件的 `parent` 指向它自己的父元件，請像上例透過 `page` 讀取。完整範例見 [QML 計數器](../examples/tally/main.qml)。

## C++ 與 SDL2

`aya::language()` 取得啟動時的語言代碼。`aya::tr` 選出 UTF-8 文字。在 `draw` 或 `render` 畫完底圖後呼叫 `aya::label`，播放器用系統字型疊上置中單行文字。下例使用 [draw.hpp](../examples/draw.hpp) 提供的英文點陣字作為舊版備用顯示。

```cpp
const char* tag = aya::language();
const char* exitLabel = aya::tr("Exit", "退出", "離開", "終了");
if (!aya::label(248, 501, 208, 71, 24, 0x101b21, exitLabel))
    text(352, 527, "EXIT", 3, 0x101b21);
```

參考 [C++ 計算機](../examples/calc/main.cpp) 和 [SDL2 節拍測速](../examples/tempo/main.cpp)。原本的 `text()` 只支援範例內的點陣字，請用 `aya::label` 顯示中日文。

## Rust

在 `aya::run` 的畫面回呼裡使用 `screen.label`。它的布林回傳值表示這行文字能否顯示，`false` 時可自己畫圖示。範例見 [Rust 螢幕測色](../examples/palette/main.rs)。

```rust
let tag = aya::language();
let exit = aya::tr("Exit", "退出", "離開", "終了");
let shown = screen.label((362, 548, 116, 40), 21, 0xffffff, exit);
```

## 原生程式的文字和生命週期

- 啟動器傳入環境變數 `AYA_LANG`。原生程式在啟動時取得語言，系統切換語言後請退出再開啟。程式不需要讀播放器設定檔。
- `aya::labels_supported()` 檢查 `AYA_LABELS=1`。舊面板不支援時，SDK 仍送出原本的單行 `FRAME`。不使用文字功能的既有 App 可照常執行。
- 文字的位置依 480 × 598 內容區計算，參數依序是左上角 x、y、寬、高、字級和 RGB 顏色。矩形須在畫面內，字級 10 至 64 px。每幀最多 16 行，每行 1 至 192 個 UTF-8 位元組。請勿放換行、控制字元或排版標籤。每幀都要重新提交要顯示的文字。
- 手寫協定時，只有 `AYA_LABELS=1` 才能在 `info` 首行 `FRAME S N N` 後面追加 `L x y w h px rrggbb 文字`，例如 `L 248 501 208 71 24 101b21 離開`。顏色為六位十六進位數字，每行都用換行結尾，整份 `info` 一次原子更名發布。文字由面板顯示，BMP 只含底圖。

## 在電腦驗證

先照[原生開發](native.md)編譯電腦版，再執行下列命令。工具會列出畫面文字並檢查點按、退出。省略 `--language` 可測舊版行為。

```sh
python3 tools/check-frame.py host/calc --language zh-CN
python3 tools/check-frame.py host/tempo --language ja
python3 tools/check-frame.py host/palette --language zh-TW
python3 tools/check-frame.py host/calc --language fr
```

最後一個例子應顯示英文。上機時請再核對字型、按鈕邊界、啟動捷徑和退出後的 Sony 畫面。
