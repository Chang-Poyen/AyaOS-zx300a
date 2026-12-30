# AyaOS 2026.12.30.1832 · ZX300 SD-HX

適用於已使用 Walkman One for ZX300 01.10（播放器顯示 3.02）一般播放器模式的 NW-ZX300／NW-ZX300A。這是基於 Nextman 的獨立自建版。保留 Sony 音樂庫、DSEE HX、PEQ、Wi-Fi、YouTube Music、DLNA 及原有 Orbit 支援，未加入 DSEE Ultimate。

## 介面語言

在 Sony 的「設定 → 語言」選擇簡體中文、繁體中文、English 或日本語。SD 應用、首頁捷徑和 AyaOS 新增的設定會跟著切換。其他語言或讀不到設定時，AyaOS 顯示英文。啟動器 1.1 會把語言傳給 App。支援四語的 QML 介面可以即時更新，原生程式在下次開啟時套用。選裝 App 的翻譯由作者提供。切換語言不會重設捷徑、信任設定或登入狀態。

## 安裝前

- 先備份音樂、CFW、PEQ、記憶卡資料與現有安裝包，再核對機型和版本。安裝會更新播放器元件、音效服務和系統檔。若安裝了 Wampy，建議保持 AyaOS 磁帶畫面關閉，避免爭用 HOLD。
- 完整保存 Install 和 Remove 兩個資料夾。各自的 NW_WM_FW.UPG 同名，用途相反。請用同版套件，避免混用。此整合包尚未在實機執行完整安裝及移除。
- Windows 使用 Install 內的 FirmwareUpdateTool.exe 安裝。Mac 和 Linux 可在 ADB 已可用、USB 大容量儲存已關閉、播放器已重新掛載內部儲存的情況下，從本資料夾執行 `sh ayaos.sh install -n` 進行預檢。核對無誤且準備更新時，執行 `sh ayaos.sh install`。預檢不會開始更新。
- 更新期間保持供電與 USB 連線，直到播放器完成更新並重新啟動。首次安裝完成後可參閱[上游操作說明](https://github.com/kevin0216/Patchman/blob/166b067e857cb4331c563d6e458a94d98e1ba016/README-ZX300.md#install)，安全退出後拔線，解除 HOLD，完整關機再開機。接有線耳機播放本機 FLAC 或 PCM，讓 PEQ 完成首次播放檢查。可在播放器資訊查看 2026.12.30.1832。
- 移除整套 AyaOS 時使用本包的 Remove 或 `sh ayaos.sh uninstall`。請先備份。原生啟動設定將恢復到 Walkman One。移除不會清空 SD App、快捷方式偏好或所有機內資料。若要交給他人使用，請先在各服務登出。

## 網易雲的播放畫面

從 Sony 音樂庫滑入或點播放按鈕進入正在播放，收起播放頁會回到 Sony 音樂庫。音效設定仍沿用原手勢。YouTube Music 與 DLNA 保留各自的返回頁面。此修正無須更換 SD 卡的 01.qml。

## SD 應用

本包內建通用啟動器 1.1、首頁快捷方式和支援網易雲的網路播放服務。程式不會自動安裝到卡上。建立卡根目錄的 `NextmanApps`，將相容 App 的整個資料夾放入，例如 `NextmanApps/calc/app.json` 與同層 `app`。退出 USB 大容量儲存後開啟「SD 應用」→「重新整理」。長按圖示可以建立或移除首頁快捷方式。後續新增相容程式免刷機。

網易雲介面為選裝的 `NextmanApps/01.qml`，原版 Orbit 仍配對使用 `NextmanApps/03.qml` 與 `NextmanLab/orbit`。已有相同檔案可沿用。切勿整個覆蓋 NextmanApps。QML 在播放器行程中執行，原生程式使用播放器帳號，僅執行可信任的 App。程式執行時請勿換卡或切換 USB 儲存模式。

感謝台灣的 Kevinowo（[Nextman](https://github.com/kevin0216/Patchman/tree/166b067e857cb4331c563d6e458a94d98e1ba016)）、Patchman、MrWalkman、Wampy、Cinder、ZX300 Remix 及其他貢獻者。授權與來源見同包的 LICENSE、ZX300-Remix-LICENSE 及 THIRD-PARTY-NOTICES.md。
