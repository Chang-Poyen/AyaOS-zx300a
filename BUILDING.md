# 重建 AyaOS

重建最新韌體請使用 [`v2026.12.30.1832`](https://github.com/Chang-Poyen/AyaOS-zx300a/tree/v2026.12.30.1832)。若要重建下載頁上的 SDK、範例或舊版韌體，請使用 [`v2026.12.30.1529`](https://github.com/Chang-Poyen/AyaOS-zx300a/tree/v2026.12.30.1529)。1832 的 SDK 和範例原始碼已加入四語支援。

從倉庫根目錄執行。`firmware/` 已整合 [Nextman zx300-port 的 166b067e](https://github.com/kevin0216/Patchman/tree/166b067e857cb4331c563d6e458a94d98e1ba016) 和本版 AyaOS 修改。不要再套一次上游補丁。根目錄也是 SDK 的工作目錄。

## SDK 與範例

建置環境為 Python 3.11、Zig 0.13.0 和 Rust 1.92.0，含 `armv7-unknown-linux-musleabihf` 標準庫。詳見[原生開發](docs/native.md)。只有 SDK 時只需 Python，執行 `python3 tools/package-apps.py out/sdk --sdk-only`。

```sh
python3 tools/package-apps.py out/apps
```

請使用新的輸出目錄。工具會將 `GUIDE.md` 作為 SDK 裡的 `README.md`，打包[四個原始碼範例](examples)，另行交叉編譯三個原生 App。範例 ZIP 內的 `NextmanApps/` 可以直接合併至記憶卡根目錄。手動開發與測試請參閱 [SDK 入口](START-HERE.md)。

## 通用啟動器 1.1

[語言 API](docs/languages.md) 使用 `SdAppsPanel.qml`、`AyaNative.qml` 和 ARM 服務 `aya-apps`。修改服務後，使用 Rust 1.92、ARM musl 目標和 LLVM 重建。接著依下方說明更新韌體校驗清單。一般 App 開發只需 SDK。

```sh
export CARGO_TARGET_DIR="$PWD/out/aya-cargo"
bash firmware/aya-apps/tools/service.sh
cp "$CARGO_TARGET_DIR/armv7-unknown-linux-musleabihf/release/aya-apps" firmware/source/targets/nw-zx300/bin/aya-apps
```

macOS 上可使用 Qt 5 Quick Test、clang++、SDL2 及 Rust 執行 `python3 firmware/aya-apps/tests/test-sd-apps.py`。若 `qmltestrunner` 不在 PATH，可設定 `QMLTESTRUNNER`。測試以暫存目錄代替 SD 卡，在電腦上啟動四個 App，檢查語言、點按與退出。

## ZX300 SD-HX 韌體

使用 Python 3.11、cryptography 45.0.4 和 Pillow 13.0.0。建置工具會驗證並整合此版本附帶的 ARM 成品。若自行修改程式，請先重建修改過的元件，再更新校驗清單。本流程只重建發布包。

下列三個外部輸入不隨倉庫提供。請在倉庫外準備檔案，將 `INPUT` 設為所在目錄的絕對路徑。A55 套件只作為上游建置輸入，切勿刷入 ZX300。

| 檔案 | SHA-256 |
| --- | --- |
| [Patchman_NW-A55.zip](https://github.com/farukuruc/Patchman/releases/tag/v1.5.1) | `67349be8b7df84bdcef73e49006bf586d11f5a4eb366bd4dcf6b78ff6f219938` |
| [Wampy](https://github.com/unknown321/wampy) 的 `wampy.2026-06-16.v1.14.6.exe` | `bd832fb71f48b89929f88cb7bb01d61f95562fb08bb7e0de032af247a6cec2c6` |
| 自行備份的 `HgrmMediaPlayerApp_n` | `f515f75e48e84460c18707e5408c6c09c26a77a13deccdee23e220dc81f49124` |

```sh
set -eu
: "${INPUT:?Set INPUT to your external input directory}"
python3 -I -B firmware/source/tools/cassette-art.py \
  "$INPUT/wampy.2026-06-16.v1.14.6.exe" out/cassette
python3 -I -B firmware/source/tools/pin-zx300.py \
  "$INPUT/Patchman_NW-A55.zip" --cassette-art out/cassette --check
python3 -I -B firmware/source/tools/build-zx300.py \
  "$INPUT/Patchman_NW-A55.zip" out/firmware --cassette-art out/cassette \
  --zx300-player "$INPUT/HgrmMediaPlayerApp_n"
```

`cassette-art.py` 只讀取安裝程式中的磁帶資源。磁帶圖的編碼會影響校驗結果。本版採用的十張圖有八張直接符合上游校驗值，`tape-chf.png` 與 `tape-metal_master.png` 使用本版重建值。請以本版的 `--check` 結果為準。

## 驗證四語介面

[Tr.js](firmware/source/targets/nw-zx300/ui/i18n/Tr.js) 讀取 Sony 已載入的 Qt 翻譯。翻譯表用英文作為鍵，值依序為繁體中文、日文、簡體中文。新增文字時請保留 `%1` 等代入欄位。Sony 的翻譯服務可以晚於頁面載入，顯示文字的 QML 綁定要讀取 `viewstyle.empty_string` 才能隨語言切換。詳見[移植筆記](firmware/source/docs/ZX300-PORT.md)。

在安裝 Qt 5 Quick Test 和 Rust 的電腦上，可直接執行以下測試。網路服務的離線測試會使用本機回環連線。

```sh
qmltestrunner -input firmware/source/tests/zx300-qml/tst_languages.qml
cargo test --locked --manifest-path firmware/netplay-zx300/Cargo.toml -- --skip live_
```

若修改 `netplayd`，需先用 [build-static.sh](firmware/netplay-zx300/build-static.sh) 重建 ARM 版，把產物更新至 `firmware/source/targets/nw-zx300/bin/netplayd`。變更韌體內容後，在上方的 `pin-zx300.py` 指令把 `--check` 暫時改為 `--no-build` 以更新清單，再用 `--check` 核對。僅驗證或重建未修改的原始碼時，保留 `--check` 即可。

## 核對下載檔

本版 [SHA256SUMS](SHA256SUMS) 對應 1832 韌體、1529 SDK 與 1529 範例。若只下載韌體，可執行 `shasum -a 256 AyaOS_NW-ZX300.zip`，與第一行比對。把三個 ZIP 和校驗檔放在同一資料夾，在該處執行 `shasum -a 256 -c SHA256SUMS`。Windows 可使用 PowerShell 的 `Get-FileHash -Algorithm SHA256 *.zip` 比對。

1832 韌體在 Mac 重建後逐位元組一致，已核對安裝與移除腳本、201 個內含元件和兩個 UPG。整包安裝和移除仍待實機測試。請參閱[刷入與還原說明](docs/flash.md)。
