.pragma library
.import "Tr.js" as Tr
// Settings, search and player messages. See Tr.js for column order.

var T = {
    // Search (ui/search)
    "Search": ["搜尋", "検索", "搜索"],
    "Type a search…": ["輸入要搜尋的文字…", "検索する文字を入力…", "输入搜索内容…"],
    "Searching…": ["正在搜尋…", "検索しています…", "正在搜索…"],
    "Searching… %1 / %2": ["正在搜尋… %1 / %2", "検索しています… %1 / %2", "正在搜索… %1 / %2"],
    "No matches": ["沒有符合的項目", "該当する項目はありません", "没有匹配的项目"],
    "Dictionary unavailable": ["無法使用字典", "辞書を利用できません", "词典不可用"],
    "Cancel": ["取消", "キャンセル", "取消"],
    "OK": ["確定", "OK", "确定"],

    // Look up lyrics (ui/lyrics/LyricsLookup.qml)
    "Look up lyrics": ["搜尋歌詞", "歌詞を検索", "搜索歌词"],
    "Looking up lyrics…": ["正在搜尋歌詞…", "歌詞を検索しています…", "正在搜索歌词…"],
    "No song is playing.": ["沒有正在播放的歌曲。", "再生中の曲がありません。", "当前没有播放歌曲。"],
    "Timed lyrics saved (%1 lines). Display Lyrics shows them.": ["已儲存同步歌詞（%1 行）。可在「顯示歌詞」中查看。", "同期歌詞を保存しました（%1行）。「歌詞表示」で表示できます。", "已保存同步歌词（%1 行）。可在“显示歌词”中查看。"],
    "YouTube Music has this song's lyrics only without timing. Nothing was saved.": ["YouTube Music 只有此歌曲未同步的歌詞，沒有儲存。", "YouTube Music にはこの曲の同期していない歌詞しかありません。保存していません。", "YouTube Music 仅提供此歌曲的非同步歌词，未保存。"],
    "YouTube Music has no lyrics for this song.": ["YouTube Music 沒有此歌曲的歌詞。", "YouTube Music にこの曲の歌詞はありません。", "YouTube Music 没有此歌曲的歌词。"],
    "This song was not found on YouTube Music.": ["在 YouTube Music 上找不到此歌曲。", "YouTube Music でこの曲が見つかりませんでした。", "在 YouTube Music 上找不到此歌曲。"],
    "This song already has a lyrics file. It was kept as it is.": ["此歌曲已有歌詞檔案，已保留原檔。", "この曲にはすでに歌詞ファイルがあります。そのまま残しました。", "此歌曲已有歌词文件，已保留原文件。"],
    "This song's file was not found in the music library.": ["在音樂庫中找不到此歌曲的檔案。", "ミュージックライブラリにこの曲のファイルが見つかりません。", "在音乐库中找不到此歌曲的文件。"],
    "Connect to Wi-Fi to look up lyrics.": ["請連線至 Wi-Fi 以搜尋歌詞。", "歌詞を検索するには Wi-Fi に接続してください。", "请连接 Wi-Fi 以搜索歌词。"],
    "The lyrics file could not be saved.": ["無法儲存歌詞檔案。", "歌詞ファイルを保存できませんでした。", "无法保存歌词文件。"],
    "YouTube Music did not answer. Try again later.": ["YouTube Music 沒有回應，請稍後再試。", "YouTube Music から応答がありません。後でもう一度お試しください。", "YouTube Music 没有响应，请稍后重试。"],
    "No answer. Try again.": ["沒有回應，請再試一次。", "応答がありません。もう一度お試しください。", "没有响应，请重试。"],

    // Bluetooth receiver (ui/btrx)
    "No track information": ["沒有歌曲資訊", "曲の情報がありません", "没有歌曲信息"],
    "This app can't seek": ["此應用程式無法調整播放位置", "このアプリは再生位置を変更できません", "此应用无法调整播放位置"],
    "Phone volume": ["手機音量", "スマートフォンの音量", "手机音量"],

    // Audio Path (AudioPath.qml, menus and title)
    "Audio Path": ["音訊路徑", "オーディオパス", "音频路径"],
    "Unknown": ["未知", "不明", "未知"],
    "ON": ["開啟", "オン", "开启"],
    "OFF": ["關閉", "オフ", "关闭"],
    "Wired headphones": ["有線耳機", "有線ヘッドホン", "有线耳机"],
    "USB audio": ["USB 音訊", "USBオーディオ", "USB 音频"],
    "Line out": ["線路輸出", "ライン出力", "线路输出"],
    "None (PEQ off)": ["無 (PEQ 關閉)", "なし (PEQ オフ)", "无（PEQ 已关闭）"],
    "ON (configured)": ["開啟 (已設定)", "オン (設定済み)", "开启（已设置）"],
    "%1 dB (profile)": ["%1 dB (設定檔)", "%1 dB (プロファイル)", "%1 dB（配置文件）"],
    "Not specified (profile)": ["未指定 (設定檔)", "指定なし (プロファイル)", "未指定（配置文件）"],
    "SONY FORMAT INFO": ["SONY 格式資訊", "SONY フォーマット情報", "SONY 格式信息"],
    "DIRECT SOURCE": ["DIRECT SOURCE", "ダイレクトソース", "DIRECT SOURCE"],
    "PARAMETRIC EQ": ["參數均衡器", "パラメトリックEQ", "参数均衡器"],
    "SELECTED PROFILE": ["選取的設定檔", "選択中のプロファイル", "所选配置文件"],
    "PROFILE PREAMP": ["設定檔前級增益", "プロファイルのプリアンプ", "配置文件前级增益"],
    "OUTPUT CONNECTION": ["輸出連接", "出力先", "输出连接"],
    "Format text is reported by Sony. Output stream format is not verified. PEQ status shows configuration, not proof of live processing.":
        ["格式資訊由 Sony 提供，輸出串流的格式未經驗證。PEQ 狀態只顯示設定，不代表正在即時處理。",
         "フォーマット表示は Sony によるもので、出力ストリームの形式は確認していません。PEQ の状態は設定内容で、実際に処理中であることを示すものではありません。",
         "格式信息由 Sony 提供，输出流格式未经验证。PEQ 状态仅反映设置，无法确认实时处理情况。"],

    // Parametric EQ (ui/PeqPanel.qml, Settings row, PEQ helper messages)
    "Parametric EQ": ["參數均衡器", "パラメトリックEQ", "参数均衡器"],
    "On / Off and .txt profiles": ["開啟／關閉及 .txt 設定檔", "オン／オフと .txt プロファイル", "开关和 .txt 配置文件"],
    "No profile selected": ["未選取設定檔", "プロファイルが選択されていません", "未选择配置文件"],
    "Load profile (.txt)": ["載入設定檔 (.txt)", "プロファイルを読み込む (.txt)", "加载配置文件 (.txt)"],
    "Refresh": ["重新整理", "更新", "刷新"],
    "No .txt profiles in PEQ": ["PEQ 資料夾中沒有 .txt 設定檔", "PEQ フォルダーに .txt プロファイルがありません", "PEQ 文件夹中没有 .txt 配置文件"],
    "Tap a profile to load and enable it.": ["點選設定檔即可載入並啟用。", "プロファイルをタップすると読み込んで有効にします。", "点按配置文件即可加载并启用。"],
    "Choose a .txt profile below.": ["請在下方選擇 .txt 設定檔。", "下の .txt プロファイルを選んでください。", "请在下方选择 .txt 配置文件。"],
    "Applying...": ["正在套用...", "適用しています...", "正在应用..."],
    "Cannot write PEQ request. Refresh and try again.": ["無法寫入 PEQ 要求。請重新整理後再試一次。", "PEQ の要求を書き込めません。更新してからもう一度お試しください。", "无法写入 PEQ 请求。请刷新后重试。"],
    "PEQ backend unavailable. Check the PEQ log.": ["無法使用 PEQ 處理程式。請查看 PEQ 記錄。", "PEQ の処理を利用できません。PEQ のログを確認してください。", "PEQ 处理程序不可用。请查看 PEQ 日志。"],
    "No response. Refresh to check the current setting.": ["沒有回應。請重新整理以確認目前的設定。", "応答がありません。更新して現在の設定を確認してください。", "没有响应。请刷新以确认当前设置。"],
    "More than 128 profiles; reduce the PEQ folder": ["設定檔超過 128 個，請減少 PEQ 資料夾中的檔案", "プロファイルが 128 個を超えています。PEQ フォルダーのファイルを減らしてください", "配置文件超过 128 个，请减少 PEQ 文件夹中的文件"],
    "Invalid profile filename": ["設定檔名稱無效", "プロファイルのファイル名が無効です", "配置文件名无效"],
    "Profile is not a regular file": ["設定檔不是一般檔案", "プロファイルが通常のファイルではありません", "配置文件不是普通文件"],
    "Invalid PEQ request": ["PEQ 要求無效", "PEQ の要求が無効です", "PEQ 请求无效"],
    "Invalid request ID": ["要求 ID 無效", "要求 ID が無効です", "请求 ID 无效"],

    // Sorting Options (ui/SortingOptions.qml, Settings row)
    "Sorting Options": ["排序選項", "並べ替え", "排序选项"],
    "Album order inside an artist": ["演出者內的專輯順序", "アーティスト内のアルバムの順番", "艺术家名下的专辑顺序"],
    "Albums inside an artist": ["演出者內的專輯", "アーティスト内のアルバム", "艺术家名下的专辑"],
    "Newest first": ["最新的優先", "新しい順", "从新到旧"],
    "Oldest first": ["最舊的優先", "古い順", "从旧到新"],
    "Albums without a year stay at the end of year order.": ["沒有年份的專輯在依年份排序時會排在最後。", "年のないアルバムは年順の最後に表示されます。", "按年份排序时，没有年份的专辑排在最后。"],
    "Saved. Open an artist to use this order.": ["已儲存。開啟演出者即可使用此順序。", "保存しました。アーティストを開くとこの順番で表示されます。", "已保存。打开艺术家页面即可使用此顺序。"],
    "Could not save. Please try again.": ["無法儲存。請再試一次。", "保存できませんでした。もう一度お試しください。", "无法保存。请重试。"],
    "Setting timed out. Please try again.": ["設定逾時。請再試一次。", "設定がタイムアウトしました。もう一度お試しください。", "设置超时。请重试。"],

    // Buttons Locked by HOLD (ui/settings/HoldKeys.qml, Device Settings row)
    "Buttons Locked by HOLD": ["HOLD 鎖定的按鈕", "HOLDでロックするボタン", "HOLD 锁定的按键"],
    "While HOLD is on, lock": ["HOLD 開啟時鎖定", "HOLD中にロックする", "开启 HOLD 时锁定"],
    "All": ["全部", "すべて", "全部"],
    "Volumes": ["音量鍵", "音量ボタン", "音量键"],
    "Play Controls": ["播放控制鍵", "再生操作ボタン", "播放控制键"],
    "Touch Screen Only": ["僅觸控螢幕", "タッチパネルのみ", "仅触摸屏"],
    "Every button (Sony's HOLD)": ["所有按鈕 (Sony 原本的 HOLD)", "すべてのボタン (ソニーのHOLD)", "全部按键（Sony 默认）"],
    "Play controls still work": ["仍可使用播放控制鍵", "再生操作ボタンは使えます", "仍可使用播放控制键"],
    "Volume still works": ["仍可調整音量", "音量は変えられます", "仍可调节音量"],
    "Every button still works": ["所有按鈕仍可使用", "すべてのボタンが使えます", "仍可使用全部按键"],
    "Touch Screen Only locks just the touch screen: also turn on the touch screen setting above, or HOLD locks nothing.":
        ["「僅觸控螢幕」只鎖定觸控螢幕：請一併開啟上方的觸控螢幕設定，否則 HOLD 不會鎖定任何東西。",
         "「タッチパネルのみ」はタッチパネルだけをロックします。上のタッチパネルの設定もオンにしてください。オフのままだと HOLD は何もロックしません。",
         "选择“仅触摸屏”时，请同时打开上方的触摸屏设置。否则 HOLD 不会锁定任何按键或屏幕。"],
    "Except with All, holding the power button opens the power menu. The touch screen follows the setting above.":
        ["除了「全部」以外，長按電源鍵會開啟電源選單。觸控螢幕依照上方的設定。",
         "「すべて」以外では、電源ボタンの長押しで電源メニューが開きます。タッチパネルは上の設定に従います。",
         "除“全部”外，长按电源键可打开电源菜单。触摸屏遵循上方设置。"],

    // Cassette Screen (Settings row and CassettePreferences.qml)
    "Cassette Screen": ["卡帶畫面", "カセット画面", "磁带画面"],
    "Show cassette while HOLD is on": ["HOLD 開啟時顯示卡帶", "HOLD 中にカセットを表示", "开启 HOLD 时显示磁带"],
    "Loading...": ["正在載入...", "読み込んでいます...", "正在加载..."],
    "Could not save cassette setting. Try again.": ["無法儲存卡帶設定。請再試一次。", "カセットの設定を保存できませんでした。もう一度お試しください。", "无法保存磁带设置。请重试。"],
    "Cassette setting timed out. Choose On or Off to retry.": ["卡帶設定逾時。請再次選擇開啟或關閉。", "カセットの設定がタイムアウトしました。オンかオフを選び直してください。", "磁带设置超时。请重新选择开启或关闭。"],
    "Remaining · ": ["剩餘 · ", "残り · ", "剩余 · "],

    // Unit information
    "Installed patch": ["已安裝的修補程式", "インストール済みのパッチ", "已安装的补丁"],

    // Go to (GoToNavigator_v11.qml, GoToLogic_v11.js, menu)
    "Go to": ["前往", "移動", "前往"],
    "Album": ["專輯", "アルバム", "专辑"],
    "Album Artist": ["專輯演出者", "アルバムアーティスト", "专辑艺术家"],
    "Opening library...": ["正在開啟程式庫...", "ライブラリーを開いています...", "正在打开音乐库..."],
    "Playing track information is unavailable.": ["無法取得正在播放的歌曲資訊。", "再生中の曲の情報を取得できません。", "无法获取当前歌曲信息。"],
    "The playing track changed. Open Go to again.": ["正在播放的歌曲已變更。請再次開啟「前往」。", "再生中の曲が変わりました。もう一度「移動」を開いてください。", "当前歌曲已更改。请重新打开“前往”。"],
    "Library metadata does not match the playing track.": ["程式庫資料與正在播放的歌曲不符。", "ライブラリーの情報が再生中の曲と一致しません。", "音乐库数据与当前歌曲不符。"],
    "Library list is too large for this trial.": ["程式庫清單過大，無法使用此功能。", "ライブラリーのリストが大きすぎるため利用できません。", "音乐库列表过大，无法使用此功能。"],
    "Opening the library timed out. Please try again.": ["開啟程式庫逾時。請再試一次。", "ライブラリーを開く操作がタイムアウトしました。もう一度お試しください。", "打开音乐库超时。请重试。"],
    "Artist library icon is ambiguous.": ["無法辨識演出者的程式庫圖示。", "アーティストのライブラリーアイコンを特定できません。", "无法识别音乐库中的艺术家图标。"],
    "Enable the Artist icon in the music library first.": ["請先在音樂程式庫中啟用演出者圖示。", "先に音楽ライブラリーでアーティストのアイコンを表示してください。", "请先在音乐库中启用艺术家图标。"],
    "Cannot open the Artist list.": ["無法開啟演出者清單。", "アーティストのリストを開けません。", "无法打开艺术家列表。"],
    "Cannot open the Album Artist.": ["無法開啟專輯演出者。", "アルバムアーティストを開けません。", "无法打开专辑艺术家。"],
    "Cannot open the album.": ["無法開啟專輯。", "アルバムを開けません。", "无法打开专辑。"],
    "Native library navigation is unavailable.": ["無法使用程式庫瀏覽功能。", "ライブラリーの移動機能を利用できません。", "音乐库浏览功能不可用。"],
    "Native row index is unavailable.": ["無法取得清單中的位置。", "リスト内の位置を取得できません。", "无法获取列表中的位置。"],
    "More than one native row matches this record.": ["有多個項目符合此資料。", "この情報に一致する項目が複数あります。", "有多个项目符合条件。"],
    "Album Artist not found. Check Playback Settings > Artist list display.": ["找不到專輯演出者。請檢查「播放設定 > 演出者清單顯示」。", "アルバムアーティストが見つかりません。「再生設定 > アーティストリストの表示切り替え」を確認してください。", "找不到专辑艺术家。请检查“播放设置 > 艺术家列表显示”。"],
    "The matching native library record was not found.": ["找不到對應的程式庫資料。", "一致するライブラリーの情報が見つかりません。", "找不到对应的音乐库数据。"]
}

function t(english) { return Tr.pick.apply(null, [T].concat(Array.prototype.slice.call(arguments))) }

// Audio Path values: fixed text, or "N dB (profile)"
function value(v) {
    var s = String(v)
    var m = /^(-?[0-9.]+) dB \(profile\)$/.exec(s)
    return m ? t("%1 dB (profile)", m[1]) : t(s)
}
