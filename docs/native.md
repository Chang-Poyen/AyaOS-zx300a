# 原生開發與格式規格

C++ 與 Rust 是寫程式的語言，SDL2 在這裡負責軟體繪圖。三種範例都走相同的 `native` 入口。啟動器把點按座標交給 App，App 更新一張 BMP，Sony 介面負責顯示和返回。

啟動器 1.1 可透過 `aya::language()` 與 `aya::tr` 讀取系統語言、選取翻譯。若要顯示中文和日文，可使用播放器字型。詳見[四語與文字繪製](languages.md)。

## 先跑原始範例

從 SDK 的根目錄執行。打包工具使用 Python 3，測試環境為 3.11。SDK 附有原始碼、標頭和 ARM SDL2 靜態庫，編譯器需另備。只需準備你要使用的語言。

| 類型 | 電腦環境 | 來源與用途 |
| --- | --- | --- |
| `cpp` | Zig 0.13.0，能從 PATH 找到 `zig` 或設定 `ZIG` 為執行檔路徑 | `examples/calc/main.cpp`，自繪按鈕與按鍵判斷 |
| `sdl2` | 同上，另用隨附的 `sdl-arm/` | `examples/tempo/main.cpp`，以 SDL2 表面畫圓盤 |
| `rust` | Rust 1.92.0，含 `rust-lld` 及 `armv7-unknown-linux-musleabihf` 標準庫 | `examples/palette/main.rs`，用 Rust 填色與處理點按 |
| `native` | 已有符合下方協定的 ARM 執行檔 | 直接封裝現成的 `app`，適合 Cargo 或多檔專案 |

以 rustup 管理 Rust 時，可用 `rustup target add armv7-unknown-linux-musleabihf` 加入對應目標。C++ 以 C++17、無例外與無 RTTI 建置。Rust 範例使用 edition 2021，工具直接執行 rustc。

```sh
python3 tools/build-app.py cpp examples/calc out/NextmanApps
python3 tools/build-app.py sdl2 examples/tempo out/NextmanApps
python3 tools/build-app.py rust examples/palette out/NextmanApps
```

每行會產生一個不同的子目錄，顯示入口檔 SHA-256 和輸出位置。只要其中一種就執行對應那一行。檢查 `out/NextmanApps/calc/app` 等檔案，確認是靜態連結、32 位元小端 ARM Linux EABI5。目標為 Cortex-A7。執行檔最多 32 MiB，不能依賴動態載入器。Mac 的 Mach-O、Windows EXE、Android APK 和單獨的 JS 檔都不能當作這個入口。

## C++，寫一個能切換顏色的畫面

在 `examples` 下建立 `flip` 資料夾，加入以下兩個檔。範例使用 SDK 內建的繪圖輔助函式和 `aya::run`。按上半部切換顏色，按下方 EXIT 結束。

**examples/flip/app.json**

```json
{"name":"雙色切換","version":"1.0","runtime":"native","engine":"C++"}
```

**examples/flip/main.cpp**

```cpp
#include "../draw.hpp"

static bool light = false;
static bool draw(const char *path) {
    rect(0, 0, 480, 500, light ? 0x9ce1cb : 0x224448);
    rect(0, 500, 480, 98, 0x151819);
    text(240, 535, "EXIT", 4, 0xffffff);
    return save(path);
}
static bool tap(int, int y) {
    if (y >= 500) return false;
    light = !light;
    return true;
}
int main(int argc, char **argv) {
    return aya::run(argc, argv, draw, tap);
}
```

```sh
python3 tools/build-app.py cpp examples/flip out/NextmanApps
```

`draw` 的布林回傳值代表檔案是否成功寫出。`tap` 的回傳值代表是否繼續執行。兩者的 `false` 意義不同，正常退出要從 `tap` 回傳 `false`。

## SDL2，保留繪圖，換掉視窗迴圈

參考 `examples/tempo/main.cpp`。它先定義 `WITH_SDL`，再引入 `../draw.hpp`。`SDL_CreateRGBSurface` 建立 480 × 598 軟體表面，`SDL_FillRect` 畫圖，`SDL_SaveBMP` 寫入 SDK 指定的路徑。把原本按滑鼠時做的事搬到 `tap(x, y)`，把重畫搬到 `draw(path)`。離開 `aya::run` 後釋放表面。

直接移植使用 `SDL_CreateWindow`、顯示卡交換緩衝區或獨佔輸入裝置的主迴圈，啟動器收不到畫面。目前沒有提供持續動畫、拖曳、多點觸控、實體鍵轉送或 SDL 音訊介面。每次點按更新一次的工具最適合先移植。

## Rust，讓閉包保存狀態

建立 `examples/fliprust`，沿用上面的 app.json，把名稱改成「雙色切換 Rust」，引擎改成 `Rust`。以下是完整的 `main.rs`。保留資料夾深度，才能正確找到 `sdk/aya.rs`。

```rust
#[path = "../../sdk/aya.rs"]
mod aya;

fn main() -> std::io::Result<()> {
    let mut light = false;
    aya::run(|screen, tap| {
        if let Some((_, y)) = tap {
            if y >= 500 { return false; }
            light = !light;
        }
        screen.fill(0, 0, 480, 500, if light { 0x9ce1cb } else { 0x224448 });
        screen.fill(0, 500, 480, 98, 0x151819);
        for i in 0..32 {
            screen.fill(222 + i, 531 + i, 5, 5, 0xffffff);
            screen.fill(253 - i, 531 + i, 5, 5, 0xffffff);
        }
        true
    })
}
```

```sh
python3 tools/build-app.py rust examples/fliprust out/NextmanApps
```

首幀收到 `None`，之後是 `Some((x, y))`。傳回 `true` 才會發佈這一幀，傳回 `false` 會結束。`Surface::fill` 的顏色格式為 `0xRRGGBB`。本例下方整條深色區域均可退出。

## 在電腦先測，再放上卡

電腦用自己的編譯器產生測試程式，放進卡片的版本則使用前面的交叉編譯命令。下例可在 Mac 上執行，需有 C++ 編譯器及 rustc。SDL2 範例另需電腦版 SDL2 和 sdl2-config。

```sh
mkdir -p host
c++ -std=c++17 examples/calc/main.cpp -o host/calc
python3 tools/check-frame.py host/calc
rustc --edition 2021 examples/palette/main.rs -o host/palette
python3 tools/check-frame.py host/palette
c++ -std=c++17 examples/tempo/main.cpp $(sdl2-config --cflags --libs) -o host/tempo
python3 tools/check-frame.py host/tempo
```

檢查工具會在暫存工作目錄中**執行指定的電腦程式**，請只測可信的本機建置。它會驗證首幀、輸入 `(185, 255)` 後畫面是否變化、收到 STOP 後能否正常退出。若你設計的 App 在這個位置沒有按鈕，請改測試座標或驗收條件。通過這個測試仍需上機核對 Sony 返回行為。

## App 封裝規格

| 項目 | 啟動器的約定 |
| --- | --- |
| 目錄 | `NextmanApps/<id>/`。id 需符合 `^[a-z][a-z0-9_-]{0,47}$`，保留 `slot-` 開頭。使用實體檔案和目錄，避免符號連結 |
| 描述檔 | `app.json`，UTF-8，最多 4096 位元組。`name`、`version`、`runtime` 必填，`engine` 選填。1.1 起可選填 [`names`](languages.md) |
| 欄位長度 | 名稱 24、版本 16、引擎 18 個 UTF-16 單位。使用非空字串，避免控制字元及角括號。版本例如 `"1.0"`，要有引號 |
| QML | `runtime` 為 `qml`，入口 `main.qml`，最多 65,536 個 UTF-16 單位，檔案同時不得超過 196,608 位元組 |
| 原生 | `runtime` 為 `native`，入口固定為 `app`。`cpp`、`sdl2` 和 `rust` 是工具參數 |
| 圖示 | `icon.png` 和 `icon_pressed.png`，220 × 88，每張上限 8192 位元組。詳見[圖示設計](develop.md) |
| 額外資源 | 打包工具只帶入入口、描述檔與兩張選用圖示。額外資料請另放入輸出資料夾，在原生程式中從 `AYA_APP_DIR` 讀取 |
| 清單 | 有效 App 最多顯示 128 個。舊式數字檔排在前面，資料夾依識別碼排列。首頁快捷方式可另行拖曳排序 |

自製的多檔專案，可將交叉編譯完成的 `app` 和 `app.json` 放進 `staging/myapp`，再執行 `python3 tools/build-app.py native staging/myapp out/NextmanApps`。工具檢查 ELF 格式，無法自動替一般 Linux 程式加上畫面和輸入協定。

**舊式單檔 QML** 仍可原樣保留在 `NextmanApps/01.qml` 至 `99.qml`。第一行必須是下方的註解並有換行，請保持精簡，整行控制在 256 位元組內。`01.qml` 的內部識別碼為 `slot-01`。新專案建議用資料夾，避免與舊編號相撞。

```qml
// NextmanApp {"name":"隨手計數","version":"1.0"}
```

## 自行接入畫面協定

使用 SDK 時，下面的檔案交換由 `aya::run` 處理。自行移植其他程式語言或追查畫面卡住的原因時可參考本節。

啟動器以播放器帳號執行卡上的 `app --session S`。`S` 是當次識別碼。程式工作目錄為 `/tmp/aya-apps/run`，環境變數 `AYA_APP_DIR` 指向卡上的 App 資料夾，`AYA_APP_ID` 是識別碼。1.1 起，`AYA_LANG` 是啟動時的語言。`AYA_LABELS=1` 表示面板可顯示文字。請勿把工作目錄當成長期存檔位置。

| 方向 | 檔案 | 內容與次序 |
| --- | --- | --- |
| App → 面板 | `frame.bmp`、`info` | 首張畫面序號 N 為 0。先寫完未壓縮的 480 × 598 BMP 並更名為 frame.bmp，再以相同方式更新 info |
| App → 面板 | `info` | 首行 `FRAME S N N`。第 4 欄為數值計數，SDK 直接沿用序號。1.1 面板可接收[選用的文字行](languages.md) |
| 面板 → App | `command` | 單行 `TAP S N X Y`。左上為 (0, 0)，首個點按序號為 1。只處理本次 session 的下一個序號 |
| 面板 → App | `command` | 單行 `STOP S`。立即釋放資源，正常結束並回傳 0 |

每條文字指令末尾要有換行。App 即使沒有改變任何像素，也要為每次點按發佈對應序號，否則後續點按會等候。面板等待首幀或點按回應約 8 秒。它每 2 秒向服務更新一次存活訊號，服務在約 15 秒未見更新時終止工作，收到 STOP 後的退出寬限約為 420 毫秒。App 不必自行寫存活訊號。

以 session 73 為例，先發佈 `FRAME 73 0 0`，收到 `TAP 73 1 185 255` 後畫出下一幀，發佈 `FRAME 73 1 1`。收到 `STOP 73` 就退出。這也是 `tools/check-frame.py` 的測試順序。
