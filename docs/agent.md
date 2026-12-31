# 把 SDK 交給 Agent

先拿一個能用的範例，說清楚想改的行為，再請 Agent 交回一個**可直接複製到卡上的 App 資料夾**。你不用提供整份 AyaOS 系統。

## 準備兩樣東西

1. **開發包。** 以下範本使用啟動器 1.1 的四語 API。請按[四語 SDK 取得步驟](languages.md)打包 `out/sdk/AyaOS-SDK-Guide.zip`，確認裡面有 `docs/languages.md`。下載區的 1529 SDK 缺少這些功能。若使用聊天型 Agent，直接附上 ZIP。若使用 Codex 等能編輯本機檔案的 Agent，請解壓到全新目錄，選有 `README.md`、`tools/`、`sdk/`、`examples/` 的那一層作為工作區。
2. **你要改的東西。** 新 App 只需要需求。改舊 App 時，附上你有權修改的原始碼、圖示或必要資源。只有 `app` 執行檔時，先向作者找原始碼。別上傳整張 SD 卡、韌體備份、登入資料、Cookies 或驗證碼。

## 直接貼給 Agent

先用「每次練習做幾組」試一次。想換題目，改第一段的目標和最後一段的驗收動作即可。

```text
請使用含 docs/languages.md 的 AyaOS SDK。先解壓附上的 ZIP，若已在 SDK 根目錄則直接讀 docs/develop.md 和 docs/native.md。若缺少 docs/languages.md，請先指出版本不符。以 examples/tally 為起點，在新資料夾 examples/practice 做一個「練習計數」App。每點一下加 1，每 5 次顯示完成幾組，提供歸零及返回音樂庫。離開後不需保存，不存取網路。

目標是 NW-ZX300A，AyaOS 通用啟動器 1.1。請讀 docs/languages.md，在 app.json 加入 names，使用 parent.ayaText 讓按鈕和提示支援簡中、繁中、英文與日文，未知語言用英文。使用 Qt 5.3.2、Qt Quick 2.3，內容區 480 × 598。保留原範例。請寫單檔 main.qml、app.json 和兩張 220 × 88 的 Sony 風格 PNG 圖示，每張最多 8192 位元組。不要把名稱畫進圖示。

請在 SDK 根目錄執行 python3 tools/build-app.py qml examples/practice out/NextmanApps。如果已存在同名輸出，另選新的空輸出目錄。只在電腦建置，不連播放器、不刷機、不寫 SD 卡。

請測試初始值 0、點 5 次顯示完成 1 組、再點 5 次顯示 2 組、歸零後組數也歸零、退出時發出 returnToSony。請交付原始碼、只含 NextmanApps/practice/ 的安裝 ZIP、建置命令和測試紀錄。分清楚哪些是本機測試、哪些曾在真機測過。缺依賴時請列出缺項及尚未完成的工作。
```

如果你想改用 SDL2，請單獨複製下面這段。兩份範本選一份即可。

```text
請使用含 docs/languages.md 的 AyaOS SDK。先解壓附上的 ZIP，從 SDK 根目錄讀 docs/native.md 和 docs/languages.md。若缺少後者，請先指出版本不符。為 NW-ZX300A 的 AyaOS 通用啟動器 1.1 製作「練習計數」，點一下加 1，每 5 次顯示完成幾組，可歸零和退出，不需網路或存檔。

請以 examples/tempo 和 sdk/aya.hpp 為起點，保留原始範例，在 examples/practice 實作。使用 app.json 的 names、aya::tr 和 aya::label 製作簡中、繁中、英文與日文介面，驗證英文回退並為舊啟動器保留英文按鍵。用 SDL2 軟體表面輸出 480 × 598 BMP，透過 aya::run 處理點按和退出。使用 runtime 為 native 的 app.json 和兩張合法圖示。不要開 SDL 視窗、接管顯示裝置或修改機內服務。

請執行 python3 tools/build-app.py sdl2 examples/practice out/NextmanApps，確認輸出為靜態 ARMv7 Linux EABI5 的 app。另建置電腦版，驗證第一幀、點按和正常退出。請檢查點 5 次為 1 組，10 次為 2 組，歸零後次數和組數一起清零，退出時回傳 0。只在電腦建置，保留原檔及既有輸出，不連播放器或修改系統。

請交回原始碼、只含 NextmanApps/practice/ 的安裝 ZIP、建置命令與測試紀錄。分別標明電腦和真機結果，沒有執行的項目請明確註明。
```

## 選哪個範例給它

| 想做的東西 | 請 Agent 先讀 | 打包類型 |
| --- | --- | --- |
| 計數器、選單、小工具 | `examples/tally/main.qml` | `qml` |
| 自己畫按鈕、處理數字 | `examples/calc/main.cpp` 與 `examples/draw.hpp` | `cpp` |
| 現有 SDL2 軟體繪圖程式 | `examples/tempo/main.cpp` | `sdl2` |
| 想用 Rust 管理狀態和像素 | `examples/palette/main.rs` | `rust` |
| 已經有相容的 ARM 執行檔 | [入口與通訊規格](native.md) | `native` |

若需求是串流播放、背景下載或控制實體按鍵，先請 Agent 列出會依賴哪些機內服務。啟動器提供前景畫面、文字、點按與退出。像網易雲那樣需要配套服務的功能，未必能只靠換 SD 檔案完成。

## 收件時檢查四件事

- **層級對嗎？** 解壓後應看到 `NextmanApps/practice/app.json` 及同層的 `main.qml` 或 `app`。別把整個 SDK 複製進卡。
- **能再改嗎？** 另存一份原始碼、版本和建置命令。交回來的 ARM 執行檔無法取代專案原始碼。
- **測過什麼？** 請看實際命令和結果。順利打包只說明通過格式檢查，畫面和退出仍要測。沒有播放器的 Agent 無法替你確認實機表現。
- **權限符合預期嗎？** 計數器不需要帳號、背景常駐、讀私人檔案或改系統。若程式多做了這些事，先請 Agent 說明。確認來源可信，再依[安裝步驟](install.md)選「只開啟這次」。

## 下一輪怎麼提修改

講清楚操作、看到的結果、預期的結果和不能變動的部分。例如「第 5 次顯示 1 組沒問題，按歸零後還留著 1 組。請讓兩個數字一起歸零，保留 `practice` 這個識別碼、圖示及原退出方式，版本改成 1.1，補上對應的測試。」

保留識別碼有助於原來的首頁快捷方式找到新版。若要新舊兩版並存，改用另一個資料夾名稱和顯示名稱。
