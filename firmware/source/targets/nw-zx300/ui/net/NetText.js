.pragma library
.import "../i18n/Tr.js" as Tr
// Network player text: English, Traditional Chinese, Japanese, Simplified Chinese

var T = {
    // Home tiles, pages
    "YouTube Music": ["YouTube Music", "YouTube Music", "YouTube Music"],
    "DLNA": ["DLNA", "DLNA", "DLNA"],
    "Card emulator": ["卡片模擬器", "カードエミュレーター", "卡片模拟器"],   // card emulator Home tile
    "Home": ["首頁", "ホーム", "首页"],
    "Search": ["搜尋", "検索", "搜索"],
    "New search": ["新的搜尋", "新しい検索", "新搜索"],
    "Search YouTube Music": ["搜尋 YouTube Music", "YouTube Music を検索", "搜索 YouTube Music"],
    // search results title
    "Search Result": ["搜尋結果", "検索結果", "搜索结果"],
    "Clear search history": ["清除搜尋記錄", "検索履歴を消去", "清除搜索记录"],
    "Recently played": ["最近播放", "最近再生した曲", "最近播放"],
    "Favorites": ["我的最愛", "お気に入り", "我的收藏"],
    "Songs": ["歌曲", "曲", "歌曲"],
    "Albums": ["專輯", "アルバム", "专辑"],
    "Playlists": ["播放清單", "プレイリスト", "播放列表"],
    "Artists": ["演出者", "アーティスト", "艺术家"],
    "Other": ["其他", "その他", "其他"],
    // after an artist's Albums and Singles & EPs
    "Show all": ["顯示全部", "すべて表示", "显示全部"],
    "Loading…": ["正在載入…", "読み込み中…", "正在加载…"],
    "YouTube Music did not answer.": ["YouTube Music 沒有回應。", "YouTube Music から応答がありません。", "YouTube Music 没有响应。"],
    // No Wi-Fi notice (NetNoWifi.qml)
    "This feature requires an Internet connection over Wi-Fi.": ["此功能需要透過 Wi-Fi 連線至網際網路。", "この機能を使うには、Wi-Fi でインターネットに接続してください。", "此功能需要通过 Wi-Fi 连接到互联网。"],
    "Wi-Fi settings": ["Wi-Fi 設定", "Wi-Fi設定", "Wi-Fi 设置"],
    "Connect to Wi-Fi to use YouTube Music.": ["連接 Wi-Fi 後即可使用 YouTube Music。", "YouTube Music を使うには Wi-Fi に接続してください。", "连接 Wi-Fi 后即可使用 YouTube Music。"],
    "Nothing here.": ["這裡沒有內容。", "ここには何もありません。", "这里没有内容。"],
    "Try again": ["重試", "再試行", "重试"],
    "The network did not answer.": ["網路沒有回應。", "ネットワークから応答がありません。", "网络没有响应。"],
    // Row options
    "Remove from search history": ["從搜尋記錄中移除", "検索履歴から削除", "从搜索记录中移除"],
    "Play next": ["接著播放", "次に再生", "下一首播放"],
    "Add to queue": ["加入播放佇列", "キューに追加", "添加到播放队列"],
    "Add to favorites": ["加入我的最愛", "お気に入りに追加", "添加到收藏"],
    "Remove from favorites": ["從我的最愛中移除", "お気に入りから削除", "从收藏中移除"],
    "In favorites": ["已在我的最愛", "お気に入り登録済み", "已收藏"],
    // Now Playing, Up next
    "Up next": ["接下來播放", "次の曲", "接下来播放"],
    "Remove from Up next": ["從接下來播放中移除", "次の曲から削除", "从接下来播放中移除"],
    "Autoplay": ["自動播放", "自動再生", "自动播放"],
    // Sony's setting rows don't wrap, so each language breaks the line
    "Similar songs play when\nthe queue ends": ["播放佇列結束後\n播放類似的歌曲", "キューの最後まで再生すると\n似た曲を再生します", "播放队列结束后\n播放相似歌曲"],
    "Nothing queued.": ["播放佇列中沒有歌曲。", "キューに曲がありません。", "播放队列中没有歌曲。"],
    // Lyrics (LyricsView.qml)
    "Lyrics": ["歌詞", "歌詞", "歌词"],
    "No lyrics for this song.": ["這首歌曲沒有歌詞。", "この曲の歌詞はありません。", "这首歌没有歌词。"],
    // Up next queue cache switch (cache.rs)
    "No favorites yet.": ["我的最愛中還沒有項目。", "お気に入りはまだありません。", "还没有收藏。"],
    // Player options (Sony's Options button on Now Playing)
    "Options": ["選項", "オプション", "选项"],
    // Change Playback Screen choices (where Sony's translation lacks them)
    "Change Playback Screen": ["變更播放畫面", "再生画面表示切り替え", "切换播放画面"],
    "Standard": ["標準", "基本", "标准"],
    "Spectrum Analyzer": ["頻譜分析器", "スペクトラムアナライザー", "频谱分析仪"],
    "Digital Peak Meter": ["數位峰值表", "デジタルピークメーター", "数字峰值表"],
    "Settings": ["設定", "設定", "设置"],
    "Power off or restart?": ["要關機或重新啟動嗎？", "電源オフ、または\n再起動しますか？", "要关机还是重启？"],
    "Restart": ["重新啟動", "再起動", "重启"],
    "Power off": ["關機", "電源オフ", "关机"],
    "Restarting…": ["正在重新啟動…", "再起動しています…", "正在重启…"],
    "Sound settings": ["音效設定", "サウンド設定", "音效设置"],
    "Sony sound processing": ["Sony 音效處理", "ソニーの音質処理", "Sony 音效处理"],
    // Sign in
    "YouTube Sign-in": ["YouTube 登入", "YouTube へのログイン", "登录 YouTube"],
    "Sign in": ["登入", "ログイン", "登录"],
    "Signed in": ["已登入", "ログイン済み", "已登录"],
    "Sign out": ["登出", "ログアウト", "退出登录"],
    "From your phone or computer": ["使用手機或電腦", "スマートフォンまたはパソコンから", "使用手机或电脑"],
    "Signed in to YouTube": ["已登入 YouTube", "YouTube にログイン済み", "已登录 YouTube"],
    "YouTube updated its player: refresh": ["YouTube 已更新播放器：請重新整理", "YouTube のプレーヤーが更新されました：更新してください", "YouTube 播放器已更新，请刷新"],
    "Signed in as %1.": ["已以 %1 的身分登入。", "%1 としてログインしています。", "已使用 %1 登录。"],
    "Signed in.": ["已登入。", "ログインしています。", "已登录。"],
    "YouTube updated its player: open the page below again to refresh it.": ["YouTube 已更新播放器：請再次開啟下方的網頁以重新整理。", "YouTube のプレーヤーが更新されました。下のページをもう一度開いて更新してください。", "YouTube 播放器已更新。请重新打开下方网页以刷新。"],
    "Sign in to YouTube so the Walkman can play when YouTube asks it to prove it is not a bot.": ["請登入 YouTube，這樣當 YouTube 要求證明不是機器人時，Walkman 仍可播放。", "YouTube にログインしておくと、YouTube からボットでないことの確認を求められても Walkman で再生できます。", "请登录 YouTube，以便在 YouTube 要求进行人机验证时，Walkman 仍能播放。"],
    "On a phone or computer on the same Wi-Fi, open": ["在連接同一個 Wi-Fi 的手機或電腦上開啟", "同じ Wi-Fi に接続したスマートフォンまたはパソコンで次のページを開き", "在连接同一 Wi-Fi 的手机或电脑上打开"],
    "and enter this code": ["並輸入這組代碼", "このコードを入力してください", "并输入此代码"],
    "Connect to Wi-Fi to sign in.": ["連接 Wi-Fi 後即可登入。", "ログインするには Wi-Fi に接続してください。", "连接 Wi-Fi 后即可登录。"],
    "Opening…": ["正在開啟…", "開いています…", "正在打开…"],
    "Keep this screen open until the page says it is done.": ["請保持此畫面開啟，直到網頁顯示完成為止。", "ページに完了と表示されるまで、この画面を開いたままにしてください。", "请保持此画面开启，直到网页显示完成。"],
    "Open the page again": ["再次開啟網頁", "ページをもう一度開く", "重新打开网页"],
    // Account (when signed in)
    "YouTube account": ["YouTube 帳號", "YouTube アカウント", "YouTube 账号"],
    "To sign in with another account, sign out first.": ["要改用其他帳號登入，請先登出。", "別のアカウントでログインするには、先にログアウトしてください。", "如需切换账号，请先退出登录。"],
    "Open the sign-in page": ["開啟登入網頁", "ログインページを開く", "打开登录网页"],
    "YouTube refused this sign-in (it may have expired). Sign in again on the page below.": ["YouTube 拒絕了這個登入（可能已過期）。請在下方的網頁重新登入。", "YouTube がこのログインを拒否しました（期限切れの可能性があります）。下のページでもう一度ログインしてください。", "YouTube 拒绝了此次登录（登录信息可能已过期）。请在下方网页重新登录。"],
    "YouTube refused the sign-in: sign in again": ["YouTube 拒絕了登入：請重新登入", "YouTube がログインを拒否しました：もう一度ログインしてください", "YouTube 拒绝了此次登录，请重新登录"],
    // Sign-in page progress (netplayd pair.rs)
    "Waiting for your phone or computer…": ["正在等待手機或電腦…", "スマートフォンまたはパソコンを待っています…", "正在等待手机或电脑…"],
    "The sign-in page closed after 15 minutes.": ["登入網頁已在 15 分鐘後關閉。", "ログインページは 15 分後に閉じられました。", "登录网页已在 15 分钟后关闭。"],
    "Sign-in stopped after 5 wrong codes. Open it again to get a new code.": ["代碼輸入錯誤 5 次，已停止登入。請重新開啟以取得新代碼。", "コードを 5 回間違えたため、ログインを中止しました。もう一度開いて新しいコードを取得してください。", "连续输错 5 次代码，登录已停止。请重新打开以获取新代码。"],
    "Your browser is getting YouTube's player…": ["瀏覽器正在取得 YouTube 的播放器…", "ブラウザーが YouTube のプレーヤーを取得しています…", "浏览器正在获取 YouTube 播放器…"],
    "Your browser is preparing YouTube's player…": ["瀏覽器正在準備 YouTube 的播放器…", "ブラウザーが YouTube のプレーヤーを準備しています…", "浏览器正在准备 YouTube 播放器…"],
    "Checking your sign-in with YouTube…": ["正在向 YouTube 確認登入…", "YouTube でログインを確認しています…", "正在向 YouTube 确认登录…"],
    "The sign-in could not be saved.": ["無法儲存登入資料。", "ログイン情報を保存できませんでした。", "无法保存登录信息。"],
    "Signed in as %1. Your browser is preparing YouTube's player…": ["已以 %1 的身分登入。瀏覽器正在準備 YouTube 的播放器…", "%1 としてログインしました。ブラウザーが YouTube のプレーヤーを準備しています…", "已使用 %1 登录。浏览器正在准备 YouTube 播放器…"],
    "YouTube did not accept those cookies. Waiting for your phone or computer…": ["YouTube 不接受這些 Cookie。正在等待手機或電腦…", "YouTube がこの Cookie を受け付けませんでした。スマートフォンまたはパソコンを待っています…", "YouTube 未接受这些 Cookie。正在等待手机或电脑…"],
    "YouTube could not be reached. Waiting for your phone or computer…": ["無法連線到 YouTube。正在等待手機或電腦…", "YouTube に接続できませんでした。スマートフォンまたはパソコンを待っています…", "无法连接到 YouTube。正在等待手机或电脑…"],
    "Checking the prepared player on the Walkman…": ["正在 Walkman 上檢查準備好的播放器…", "Walkman で準備されたプレーヤーを確認しています…", "正在 Walkman 上检查准备好的播放器…"],
    "The player is ready, but the Walkman is not signed in yet.": ["播放器已就緒，但 Walkman 尚未登入。", "プレーヤーの準備はできましたが、Walkman はまだログインしていません。", "播放器已就绪，但 Walkman 尚未登录。"],
    "Ready. YouTube Music plays signed in.": ["完成。YouTube Music 將以登入狀態播放。", "完了しました。YouTube Music はログインした状態で再生されます。", "完成。YouTube Music 将在登录状态下播放。"],
    "Ready. YouTube Music plays signed in as %1.": ["完成。YouTube Music 將以 %1 的身分播放。", "完了しました。YouTube Music は %1 としてログインした状態で再生されます。", "完成。YouTube Music 将使用 %1 播放。"],
    "The Walkman's check of the prepared player did not match.": ["Walkman 對準備好的播放器的檢查結果不一致。", "準備されたプレーヤーの Walkman での確認結果が一致しませんでした。", "Walkman 对播放器的检查结果不一致。"],
    "Connect the Walkman to Wi-Fi first.": ["請先將 Walkman 連接到 Wi-Fi。", "先に Walkman を Wi-Fi に接続してください。", "请先将 Walkman 连接到 Wi-Fi。"],
    "The sign-in page could not be opened.": ["無法開啟登入網頁。", "ログインページを開けませんでした。", "无法打开登录网页。"],
    // Playback (netplayd player.rs, output.rs, jsc.rs, yt.rs)
    "The headphone output is busy.": ["耳機輸出正在使用中。", "ヘッドホン出力が使用中です。", "耳机输出正被占用。"],
    // network lost for a song (netplayd player.rs NETWORK_LOST)
    "The network connection was lost. Playback stopped.": ["網路連線已中斷，已停止播放。", "ネットワーク接続が切断されたため、再生を停止しました。", "网络连接已断开，播放已停止。"],
    "The Walkman is short of memory right now; try this song again in a moment.": ["Walkman 目前記憶體不足，請稍後再試一次這首歌。", "Walkman のメモリーが不足しています。しばらくしてからもう一度この曲を再生してください。", "Walkman 当前内存不足，请稍后再试这首歌。"],
    "YouTube is asking this Walkman to sign in to prove it is not a bot. Playback stopped; sign in from YouTube Music ▸ Sign in, or try again later.": ["YouTube 要求這台 Walkman 登入以證明不是機器人。已停止播放；請從「YouTube Music ▸ 登入」登入，或稍後再試。", "YouTube がボットでないことを確認するため、この Walkman にログインを求めています。再生を停止しました。「YouTube Music ▸ ログイン」からログインするか、しばらくしてからお試しください。", "YouTube 要求此 Walkman 登录以完成人机验证。播放已停止。请在“YouTube Music ▸ 登录”中登录，或稍后重试。"],
    "YouTube refused this Walkman's sign-in (it may have expired). Playback stopped; sign in again from YouTube Music ▸ Sign in.": ["YouTube 拒絕了這台 Walkman 的登入（可能已過期）。已停止播放；請從「YouTube Music ▸ 登入」重新登入。", "YouTube がこの Walkman のログインを拒否しました（期限切れの可能性があります）。再生を停止しました。「YouTube Music ▸ ログイン」からもう一度ログインしてください。", "YouTube 拒绝了此 Walkman 的登录（登录信息可能已过期）。播放已停止。请在“YouTube Music ▸ 登录”中重新登录。"],
    "YouTube updated its player. Open YouTube Music ▸ Sign in on the Walkman, then the page it shows on your phone or computer, to refresh it.": ["YouTube 已更新播放器。請在 Walkman 上開啟「YouTube Music ▸ 登入」，再於手機或電腦上開啟顯示的網頁以重新整理。", "YouTube のプレーヤーが更新されました。Walkman で「YouTube Music ▸ ログイン」を開き、表示されたページをスマートフォンまたはパソコンで開いて更新してください。", "YouTube 播放器已更新。请在 Walkman 上打开“YouTube Music ▸ 登录”，再用手机或电脑打开显示的网页以刷新。"],
    // DLNA receiver
    "DLNA receiver": ["DLNA 接收器", "DLNA レシーバー", "DLNA 接收器"],
    "Off": ["關閉", "オフ", "关闭"],
    "Visible as “%1”": ["顯示為「%1」", "「%1」として表示中", "显示为“%1”"],
    "Waiting for Wi-Fi": ["正在等待 Wi-Fi", "Wi-Fi を待っています", "正在等待 Wi-Fi"],
    "The network player is not running.": ["網路播放器未執行。", "ネットワークプレーヤーが動作していません。", "网络播放器未运行。"],
    "Turn the receiver on to play from a phone or computer over Wi-Fi.": ["開啟接收器後，即可透過 Wi-Fi 從手機或電腦播放。", "レシーバーをオンにすると、Wi-Fi 経由でスマートフォンやパソコンから再生できます。", "开启接收器后，即可通过 Wi-Fi 从手机或电脑播放。"],
    "Connect to Wi-Fi in Settings ▸ Wi-Fi.": ["請在「設定 ▸ Wi-Fi」中連接 Wi-Fi。", "「設定 ▸ Wi-Fi」で Wi-Fi に接続してください。", "请在“设置 ▸ Wi-Fi”中连接 Wi-Fi。"],
    "In a DLNA or UPnP app on your phone or computer, choose “%1” as the player. FLAC, ALAC, WAV, MP3, AAC and Ogg Vorbis play; above 48 kHz is converted to 44.1 or 48 kHz.": ["在手機或電腦的 DLNA 或 UPnP 應用程式中，選擇「%1」作為播放器。可播放 FLAC、ALAC、WAV、MP3、AAC 及 Ogg Vorbis；高於 48 kHz 的音訊會轉換為 44.1 或 48 kHz。", "スマートフォンまたはパソコンの DLNA/UPnP アプリで、プレーヤーとして「%1」を選んでください。FLAC、ALAC、WAV、MP3、AAC、Ogg Vorbis を再生できます。48 kHz を超えるものは 44.1 kHz または 48 kHz に変換されます。", "在手机或电脑的 DLNA 或 UPnP 应用中选择“%1”作为播放器。支持 FLAC、ALAC、WAV、MP3、AAC 和 Ogg Vorbis。高于 48 kHz 的音频将转换为 44.1 或 48 kHz。"],
    "Now playing": ["正在播放", "再生中", "正在播放"],
    // Unplayable format (NetHome checkUnplayable and netplayd's message)
    "This song can't be played: %1 audio is not supported.": ["無法播放這首歌曲：不支援 %1 音訊。", "この曲は再生できません：%1 の音声には対応していません。", "无法播放此歌曲。暂不支持 %1 音频。"],
    "This song can't be played: its format is not supported.": ["無法播放這首歌曲：不支援此音訊格式。", "この曲は再生できません：この形式には対応していません。", "无法播放此歌曲。暂不支持此音频格式。"],
    "This song can't be played: it is DRM-protected.": ["無法播放這首歌曲：此歌曲受 DRM 保護。", "この曲は再生できません：DRM で保護されています。", "无法播放此歌曲。该歌曲受 DRM 保护。"],
    "Can't play DRM-protected audio": ["無法播放受 DRM 保護的音訊", "DRM で保護された音声は再生できません", "无法播放受 DRM 保护的音频"],
    "Can't play %1 audio": ["無法播放 %1 音訊", "%1 の音声は再生できません", "无法播放 %1 音频"],
    // Downloads for offline listening
    "Downloads": ["下載項目", "ダウンロード", "下载内容"],
    "Download": ["下載", "ダウンロード", "下载"],
    "Download album": ["下載專輯", "アルバムをダウンロード", "下载专辑"],
    "Download playlist": ["下載播放清單", "プレイリストをダウンロード", "下载播放列表"],
    "Remove download": ["移除下載項目", "ダウンロードを削除", "移除下载内容"],
    "Cancel download": ["取消下載", "ダウンロードをキャンセル", "取消下载"],
    "Downloaded": ["已下載", "ダウンロード済み", "已下载"],
    "Downloading…": ["正在下載…", "ダウンロード中…", "正在下载…"],
    "Waiting to download": ["等待下載", "ダウンロード待ち", "等待下载"],
    "No downloads yet": ["尚未下載任何歌曲", "ダウンロードした曲はありません", "尚未下载歌曲"],
    "Hold a song or an album, then choose Download.": ["按住歌曲或專輯，再選擇「下載」。", "曲やアルバムを長押しして「ダウンロード」を選びます。", "长按歌曲或专辑，再选择“下载”。"],
    "1 song · %1 MB": ["1 首歌曲 · %1 MB", "1 曲 · %1 MB", "1 首歌曲 · %1 MB"],
    "%1 songs · %2 MB": ["%1 首歌曲 · %2 MB", "%1 曲 · %2 MB", "%1 首歌曲 · %2 MB"],
    "%1 of %2 songs": ["%1/%2 首歌曲", "%1/%2 曲", "%1/%2 首歌曲"],
    "1 song, to listen without the Internet": ["1 首歌曲，不需網路即可聆聽", "1 曲、インターネットなしで聴けます", "1 首歌曲，可离线播放"],
    "%1 songs, to listen without the Internet": ["%1 首歌曲，不需網路即可聆聽", "%1 曲、インターネットなしで聴けます", "%1 首歌曲，可离线播放"],
    "1 song waiting": ["1 首歌曲等待中", "1 曲が待機中", "1 首歌曲等待中"],
    "%1 songs waiting": ["%1 首歌曲等待中", "%1 曲が待機中", "%1 首歌曲等待中"],
    "%1 waiting": ["%1 首等待中", "%1 曲待機中", "%1 首等待中"],
    "Waiting for the Internet": ["等待網際網路連線", "インターネット接続を待っています", "等待网络连接"],
    "Waiting while a song loads": ["歌曲載入時暫停", "曲の読み込み中は待機します", "歌曲加载时暂停"],
    "Waiting for YouTube's sign-in": ["等待 YouTube 登入", "YouTube のサインインを待っています", "等待 YouTube 登录"],
    "YouTube asked to wait: going on later": ["YouTube 要求稍候：稍後繼續", "YouTube の要求で待機中：後で再開します", "YouTube 要求稍候，将在稍后继续"],
    "Waiting for free memory": ["等待可用記憶體", "空きメモリを待っています", "等待可用内存"],
    "Not enough free storage": ["儲存空間不足", "ストレージの空きが足りません", "存储空间不足"],
    "The storage is in use by a computer": ["儲存空間正由電腦使用中", "ストレージはコンピューターで使用中です", "电脑正在使用存储空间"],
    "Some songs could not be downloaded": ["部分歌曲無法下載", "一部の曲をダウンロードできませんでした", "部分歌曲无法下载"],
    // Up next Autoplay while offline
    "Off without the Internet": ["沒有網路時關閉", "インターネット未接続のためオフ", "离线时关闭"]
}

// t("English", args...): own text
function t(s) { return Tr.pick.apply(null, [T].concat(Array.prototype.slice.call(arguments))) }

// tm(text): netplayd's text translated, anything else stays as sent
function tm(text) {
    if (!text) return ""
    if (T[text]) return t(text)
    for (var key in T) {
        if (key.indexOf("%1") < 0) continue
        var parts = key.split(/%[0-9]/)
        var pattern = "^" + parts.map(function (p) { return p.replace(/[.*+?^${}()|[\]\\]/g, "\\$&") }).join("(.+?)") + "$"
        var m = new RegExp(pattern).exec(text)
        if (m) return t.apply(null, [key].concat(m.slice(1)))
    }
    return text
}

// sony(context, id, "English"): Sony's translation on one line
function sony(context, id, english) {
    var s = ""
    try { if (typeof qsTranslate === "function") s = qsTranslate(context, id) } catch (e) { }
    if (!s || s === id) return t(english)
    // Sony breaks some into two lines
    return s.replace(/([A-Za-z])\n(?=[A-Za-z])/g, "$1 ").replace(/\n/g, "")
}

// YouTube's hl for Sony's language (netplayd's "lang" command)
function youtubeLanguage() {
    var l = Tr.lang()
    return l === "zh_CN" ? "zh-CN" : l === "zh_TW" ? "zh-TW" : l === "ja" ? "ja" : "en"
}
