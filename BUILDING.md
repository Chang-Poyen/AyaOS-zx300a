# 重建 AyaOS 2026.12.30.1529

從倉庫根目錄執行。`firmware/` 已整合 [Nextman zx300-port 的 166b067e](https://github.com/kevin0216/Patchman/tree/166b067e857cb4331c563d6e458a94d98e1ba016) 和本版 AyaOS 修改。不要再套一次上游補丁。根目錄也是 SDK 的工作目錄。

## SDK 與範例

建置環境為 Python 3.11、Zig 0.13.0 和 Rust 1.92.0，含 `armv7-unknown-linux-musleabihf` 標準庫。詳見[原生開發](docs/native.md)。只有 SDK 時只需 Python，執行 `python3 tools/package-apps.py out/sdk --sdk-only`。

```sh
python3 tools/package-apps.py out/apps
```

請使用新的輸出目錄。工具會將 `GUIDE.md` 作為 SDK 裡的 `README.md`，打包[四個原始碼範例](examples)，另行交叉編譯三個原生 App。範例 ZIP 內的 `NextmanApps/` 可以直接合併至記憶卡根目錄。手動開發與測試請參閱 [SDK 入口](START-HERE.md)。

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

## 核對三個下載檔

同版的成品、SDK 與範例都可用 [SHA256SUMS](SHA256SUMS) 核對。把三個 ZIP 和校驗檔放在同一資料夾，在該處執行 `shasum -a 256 -c SHA256SUMS`。Windows 可使用 PowerShell 的 `Get-FileHash -Algorithm SHA256 *.zip` 比對。

本版已在 Mac 驗證重建的三份 ZIP 逐位元組一致。韌體已核對安裝與移除腳本、201 個內含元件和兩個 UPG。三個原生範例已在 NW-ZX300A 測試顯示、點按及退出。1529 整包安裝和移除仍待實機測試。請參閱[刷入與還原說明](docs/flash.md)。
