# 刷入 AyaOS 與首次啟動

這一章適用於已安裝 **Walkman One for ZX300 01.10** 的 NW-ZX300 和 NW-ZX300A。[AyaOS 2026.12.30.1832](https://github.com/Chang-Poyen/AyaOS-zx300a/releases/tag/v2026.12.30.1832) 內建通用啟動器 1.1 和首頁快捷方式。**整包安裝與移除仍待真機驗證，請先備份。**

**從 1529 更新前**，請先在「播放器資訊」核對版本。兩版都有兩欄清單。只想[安裝一般 App](install.md) 時可沿用 1529。要使用四語介面和 SD App 語言功能，請下載 1832 韌體。兩個版本的檔名相同，請分開解壓並保存各自的移除工具。

核對下載的 `AyaOS_NW-ZX300.zip` 時，請比對 [1832 發布頁](https://github.com/Chang-Poyen/AyaOS-zx300a/releases/tag/v2026.12.30.1832) 的 SHA-256。macOS 可用 `shasum -a 256 AyaOS_NW-ZX300.zip`，Linux 可用 `sha256sum AyaOS_NW-ZX300.zip`，Windows PowerShell 可用 `Get-FileHash .\AyaOS_NW-ZX300.zip -Algorithm SHA256`。結果不符時請停止安裝，重新下載。

## 1　確認機型、版本和備份

- **核對底層韌體。** 請確認裝的是 ZX300 專用的 Walkman One 01.10。播放器顯示的 `3.02` 只能作為參考。仍使用 Sony 原廠韌體、其他機型或無法確認底層版本時，先停在這一步。
- **使用一般播放器模式。** 若曾開啟 NPAudio，在內部儲存的 `CFW/settings.txt` 改為 `NP=0`，安全退出後重新開機。使用預設一般模式可略過。
- **先備份再動手。** 把內部儲存的音樂、`CFW`、`PEQ`、`ARTIST-PHOTOS` 和記憶卡重要資料複製到電腦。充足電再開始，ADB 安裝工具會拒絕低於 30% 的電量。建議內部儲存預留 100 MB 以上。
- **完整解壓** `AyaOS_NW-ZX300.zip` 到一個新資料夾，保留所有檔案。更新途中請保持電腦供電，避免休眠、拔線或強制關機。

> **Install 安裝，Remove 移除。** 兩邊的 `NW_WM_FW.UPG` 同名、用途相反。下方工具會選取正確檔案。請勿手動互換、改名或放到 SD 卡。

## 2　選擇安裝方式

| 電腦 | USB 大容量儲存 | 使用的工具 |
| --- | --- | --- |
| Windows | **開啟**，電腦能看到 WALKMAN | `Install/FirmwareUpdateTool.exe` |
| macOS 或 Linux | **關閉**，保留 USB 線 | `ayaos.sh` 和 `adb` |

依電腦選一條路徑。完成後直接進入第 3 步。

## Windows 安裝

1. 接上播放器，開啟 USB 大容量儲存，等待檔案總管出現 WALKMAN 磁碟。
2. 在解壓後的 `AyaOS_NW-ZX300` 資料夾，開啟 **Install**，執行 `FirmwareUpdateTool.exe`。請依畫面提示操作。
3. Walkman One 可能讓更新工具顯示 NW-WM1A 或 NW-WM1Z。只有在已確認手中實機是 ZX300 系列、底層版本相符時才繼續。
4. 等待更新工具顯示完成、播放器重新啟動。若出錯，保留錯誤訊息並看下方的「更新沒有完成」。

## macOS 或 Linux 安裝

**準備 ADB。** 電腦需有 Android SDK Platform-Tools。若 Mac 已安裝 Homebrew，可以執行下列指令。已經能使用 `adb` 的讀者可略過。

```sh
brew install --cask android-platform-tools
```

1. 先以 USB 大容量儲存模式接上，在 **WALKMAN 內部儲存**打開 `CFW/settings.txt`。找到 `ADB=`，改為 `ADB=1`。若沒有這一行，在檔尾獨立新增一行 `ADB=1`。使用純文字，保留其他設定，不要重複加入。
2. 在電腦安全退出 WALKMAN 和 microSD，拔線後將播放器完全關機再開機，讓設定生效。
3. 再接 USB。如果電腦又掛載磁碟，先安全退出兩個磁碟，再於播放器關閉 USB 大容量儲存。**保持 USB 線連接**，等播放器重新讀到內部儲存。
4. 在解壓後**能看見 `ayaos.sh` 和 `Install`** 的目錄開啟終端機。Mac 也可先輸入 `cd `，留一個空格，把資料夾拖入終端機後按 Return。先檢查連線，再預檢。

```sh
adb devices
sh ayaos.sh install -n
```

播放器旁應顯示 `device`。請核對 `Package: AyaOS 2026.12.30.1832`。`installed` 顯示播放器目前的版本，更新前可能仍為 1529。確認機型與電量正確，最後出現 `Checks passed, nothing changed`。此時還沒有刷入。主機預檢通過後，機內更新程式仍會核對播放器版本和可用空間。

**確定要安裝時**，在同一目錄執行下列指令。工具詢問時輸入 `y` 再按 Return。若要取消，在確認提示直接按 Return。

```sh
sh ayaos.sh install
```

播放器會自行重啟進入更新流程。請等終端機印出本次的 `SUCCESS:` 及斷開 USB 的提示。如果沒有結果，請先檢查更新紀錄。

## 3　第一次拔線啟動

1. 確認更新完成。若電腦重新掛載了磁碟，先安全退出。拔掉 USB，解除 **HOLD**，完全關機，再在未接線時開機。
2. 等 Sony 音樂庫出現，接上有線耳機，先播放一首本機 PCM 或 FLAC，再進行下一次重新啟動。這能讓 PEQ 完成初次播放檢查。
3. 查看「播放器資訊」。完整刷入後應顯示 **AyaOS 2026.12.30.1832**。從音樂庫首頁開啟「SD 應用」，試按「重新整理」。卡上沒有 App 時可以是空清單。
4. 在 Sony「設定 → 語言」切換語言後，確認「SD 應用」的入口文字。舊範例仍可使用。要確認 App 也收到語言，請按[四語說明](languages.md)測試。
5. 依照[安裝 SD 應用](install.md)複製計算機，測試啟動、退出及建立首頁快捷方式。平常新增 App 不必再刷機。
6. 若之後不使用 ADB，可將 `CFW/settings.txt` 的設定改回 `ADB=2`，安全退出並重新開機。

![播放器資訊應顯示 AyaOS 2026.12.30.1832，Mac Qt 預覽](images/credits.png)

若先前只在 1122 上更新啟動器和網易雲返回功能，版本號可能仍是 1122。可用兩欄清單和長按選單確認啟動器是否可用。

## 更新沒有完成

| 現象 | 接下來怎麼做 |
| --- | --- |
| `adb devices` 沒看到播放器 | 確認 `ADB=1` 已儲存並重啟，使用能傳輸資料的 USB 線，關閉大容量儲存再試 |
| `internal storage is not available` | 在電腦退出磁碟，於 Walkman 關閉大容量儲存，等播放器重新掛載後再預檢 |
| 找不到套件、檔案損毀 | 重新完整解壓到空目錄，檢查 `Install`、`Remove`、`ayaos.sh` 和 `SHA256SUMS.txt` 是否在同一層 |
| 版本不符或空間不足 | 核對 Walkman One 版本、一般播放器模式和錯誤中指明的分割區。只清理已備份的個人檔案，勿刪系統檔 |
| 重啟後工具沒有顯示結果 | 等更新流程結束，檢查內部儲存 `Patchman-install.log` 最後一次更新的紀錄。保留錯誤內容，避免直接重刷 |
| 仍進入原本的 Sony 介面 | 檢查開機時 HOLD 是否鎖定，解除後再完整重啟。若仍無 AyaOS，檢查安裝紀錄 |

## 移除 AyaOS

只要移除 App 或捷徑，請看[SD 應用的移除方法](install.md)。若決定移除整套 AyaOS，先備份、登出個人帳號，使用安裝時同一版的完整 ZIP。

- **Windows** 開啟 USB 大容量儲存，執行 `Remove/FirmwareUpdateTool.exe`。
- **macOS 或 Linux** 依上面的 ADB 步驟連接，在同一個解壓目錄依次預檢並移除。

```sh
sh ayaos.sh uninstall -n
```

核對無誤後再執行移除，依提示確認。

```sh
sh ayaos.sh uninstall
```

完成後安全退出、拔線並完整重啟。移除會恢復 Walkman One 的播放器啟動設定，卡上的 App 和部分偏好資料仍會保留。若需檢查結果，查看 `Patchman-remove.log`。

1832 已通過離線模擬安裝與移除測試。整包刷入及移除仍待真機驗證。
