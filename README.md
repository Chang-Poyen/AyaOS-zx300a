<h1 align="center">
  <img src="assets/logo.png" width="80" height="80" alt="AyaOS Logo"><br>
  AyaOS
</h1>

<p align="center"><strong>Sony Walkman NW-ZX300 / NW-ZX300A</strong></p>

在 Sony 音樂庫首頁啟動 microSD 卡上的自製 App。長按圖示就能建立首頁捷徑，往後新增相容的 App 只需要複製到卡上、重新整理清單。

AyaOS 基於台灣開發者 [Kevinowo 的 Nextman](https://github.com/kevin0216/Patchman/tree/166b067e857cb4331c563d6e458a94d98e1ba016) 延伸開發，保留 Sony 音樂庫、DSEE HX、PEQ、Wi-Fi、YouTube Music 和 DLNA。這是社群專案，與 Sony 官方及上游專案各自獨立。

[線上使用與開發手冊](https://ayaos.poyen520.com/guide/zh-hant/) · [下載韌體 2026.12.30.1832](https://github.com/Chang-Poyen/AyaOS-zx300a/releases/tag/v2026.12.30.1832) · [刷機教學](docs/flash.md) · [安裝 App](docs/install.md) · [開發手冊](START-HERE.md) · [排錯與移除](docs/support.md)

> **刷機前請先核對底層韌體。** 本版適用於已安裝 **Walkman One for ZX300 01.10** 的 NW-ZX300／NW-ZX300A，使用一般播放器模式。只看到 `3.02` 無法確認相容性。先備份，再依[完整步驟](docs/flash.md)操作。整包安裝與移除仍待真機驗證。

## 介面語言

**AyaOS 2026.12.30.1832** 支援簡體中文、繁體中文、English 和日本語。

在 Walkman 的「設定 → 語言」切換語言即可。AyaOS 的首頁捷徑、SD 應用、設定與網路播放介面會跟著切換。遇到其他語言或缺少翻譯時，AyaOS 會顯示英文。歌曲、檔名與自訂 App 名稱保持原樣，選裝 App 內的介面由作者決定。

| Sony 語言 | 首頁入口 | 更新清單 |
| --- | --- | --- |
| 简体中文 | SD 应用 | 刷新 |
| 繁體中文 | SD 應用 | 重新整理 |
| English | SD Apps | Refresh |
| 日本語 | SD アプリ | 更新 |

[SD App 語言 API](docs/languages.md) 隨通用啟動器 1.1 提供。QML 透過 `parent.ayaLanguage` 讀取，C++、SDL2 和 Rust 以 `aya::language()` 取得。`main` 的計算機、節拍測速和螢幕測色均已接入。原生 App 在重新開啟時套用新語言。

## 下載

本次更新韌體。SDK 與範例下載包沿用 1529 版。要讓 App 隨系統切換語言，請先[取得四語 SDK](docs/languages.md)，再依照[建置說明](BUILDING.md)編譯。

| 檔案 | 版本 | 用途 |
| --- | --- | --- |
| [AyaOS_NW-ZX300.zip](https://github.com/Chang-Poyen/AyaOS-zx300a/releases/download/v2026.12.30.1832/AyaOS_NW-ZX300.zip) | 1832 | SD-HX 系統韌體，含 Windows、macOS 和 Linux 安裝及移除工具 |
| [AyaOS-Examples.zip](https://github.com/Chang-Poyen/AyaOS-zx300a/releases/download/v2026.12.30.1529/AyaOS-Examples.zip) | 1529 | 已編譯的計算機、節拍測速、螢幕測色，可直接複製到記憶卡 |
| [AyaOS-SDK-Guide.zip](https://github.com/Chang-Poyen/AyaOS-zx300a/releases/download/v2026.12.30.1529/AyaOS-SDK-Guide.zip) | 1529 | 繁體中文手冊、原始碼、建置工具、測試及 ARM SDL2 靜態庫 |

[SHA-256 校驗值](SHA256SUMS) · [所有版本](https://github.com/Chang-Poyen/AyaOS-zx300a/releases)

## 第一次安裝 App

1. 在電腦解壓範例包，把整個 `calc` 資料夾複製到 microSD 卡的 `NextmanApps/`，保留同層既有的 App。
2. 確認卡上的路徑是 `NextmanApps/calc/app.json`，同一層還有 `app` 和圖示檔。
3. 安全退出磁碟，關閉 USB 大容量儲存。在 Sony 音樂庫首頁開啟「SD 應用」，點「重新整理」。
4. 點「計算機」試用。只在信任來源時授權。長按圖示可建立或移除首頁快捷方式。

<p>
  <img src="docs/images/launcher.png" width="244" alt="SD 應用清單">
  <img src="docs/images/shortcut.png" width="244" alt="長按建立首頁快捷方式">
  <img src="docs/images/calc.png" width="244" alt="計算機範例">
</p>

*Mac Qt 介面預覽。網易雲與 Orbit 由使用者另行選裝，範例包只含上表列出的三個 App。*

## 開發與原始碼

| 目標 | 入口 |
| --- | --- |
| 交給 Agent 開發 | [需求範本與驗收清單](docs/agent.md) |
| 手寫第一個 App | [QML 計數器教學](docs/develop.md) · [計數器原始碼](examples/tally) |
| 移植原生程式 | [通訊格式與建置指令](docs/native.md) · [SDK](sdk) · [C++](examples/calc) · [SDL2](examples/tempo) · [Rust](examples/palette) |
| 修改系統 | [韌體原始碼](firmware) · [啟動服務](firmware/aya-apps/service) · [Sony 首頁整合](firmware/source/targets/nw-zx300/ui/net) · [打包與驗證](BUILDING.md) |

[完整使用手冊](GUIDE.md) · [致謝與貢獻者](CONTRIBUTORS.md)

## 來源與授權

請保留各元件的作者和授權聲明，見 [Nextman 授權](firmware/LICENSE)、[第三方聲明](firmware/THIRD-PARTY-NOTICES.md)、[ZX300 Remix](firmware/ZX300-Remix-LICENSE) 及 [SDL2](sdl-arm/LICENSE.txt)。

部分元件依 [PolyForm Noncommercial 1.0.0](https://polyformproject.org/licenses/noncommercial/1.0.0/) 授權，僅供非商用。Sony 更新工具等專有元件由原權利人持有。上游的第三方聲明第 8 節列出待釐清的再散布權限，包括 Patchman 原始檔案。

Required Notice: Copyright (c) 2026 superwilso (https://github.com/superwilso/Cinder)
