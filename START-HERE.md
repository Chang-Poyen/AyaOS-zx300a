# AyaOS SDK 開發包

把這個目錄當作工作區。從 [Agent 開發範本](docs/agent.md) 或 [手寫第一個 App](docs/develop.md) 開始。要製作 C++、Rust 或 SDL2 App，請看[原生程式與格式](docs/native.md)。

要跟隨 Sony 介面語言，請看[四語開發與相容性](docs/languages.md)。自動切換需要 1832 韌體內建的啟動器 1.1，以及支援四語的 App。

**先確認手上的 SDK。** 如果解壓後沒有 `docs/languages.md`，請依照[四語 SDK 取得步驟](https://ayaos.poyen520.com/guide/zh-hant/#languages)從 1832 原始碼打包。1529 的 SDK ZIP 可用於單語 App。

SDK 附有四個範例的原始碼，請在 examples 下另建資料夾開發。可部署的目錄為 `NextmanApps/<id>/`。編譯器需另行準備。SDL2 的授權在 sdl-arm/LICENSE.txt。

只想試用已編譯的 App，請另取 `AyaOS-Examples.zip`。第一次刷機請另取 `AyaOS_NW-ZX300.zip`，詳見[刷機教學](docs/flash.md)。

[致謝與貢獻者](CONTRIBUTORS.md)
