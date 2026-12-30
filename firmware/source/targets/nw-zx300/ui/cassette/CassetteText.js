.pragma library
.import "../i18n/Tr.js" as Tr
// Cassette Screen text (Tr.js)

var T = {
    "Cassette Screen": ["卡帶畫面", "カセット画面", "磁带画面"],
    "Show cassette while HOLD is on": ["HOLD 開啟時顯示卡帶", "HOLD 中にカセットを表示", "开启 HOLD 时显示磁带"],
    "Loading...": ["正在載入...", "読み込んでいます...", "正在加载..."],
    "On": ["開啟", "オン", "开启"],
    "Off": ["關閉", "オフ", "关闭"],
    "Cannot read cassette setting. Choose On or Off to save it.": ["無法讀取卡帶設定。請選擇開啟或關閉以儲存。", "カセットの設定を読み込めません。オンかオフを選んで保存してください。", "无法读取磁带设置。请选择开启或关闭以保存。"],
    "Could not save cassette setting. Try again.": ["無法儲存卡帶設定。請再試一次。", "カセットの設定を保存できませんでした。もう一度お試しください。", "无法保存磁带设置。请重试。"],
    "Cassette setting timed out. Choose On or Off to retry.": ["卡帶設定逾時。請再次選擇開啟或關閉。", "カセットの設定がタイムアウトしました。オンかオフを選び直してください。", "磁带设置超时。请重新选择开启或关闭。"],
    "Could not save the tapes. Try again.": ["無法儲存卡帶選擇。請再試一次。", "テープの設定を保存できませんでした。もう一度お試しください。", "无法保存磁带选择。请重试。"],
    "Tape for each format": ["各格式的卡帶", "フォーマットごとのテープ", "各音频格式的磁带"],
    "The tape follows the song's format, as in Wampy. MP3, AAC and other compressed songs go by bit rate; Hi-Res is above 44.1 kHz and 16 bit.":
        ["卡帶依歌曲的格式而定，與 Wampy 相同。MP3、AAC 等壓縮格式依位元率區分；高於 44.1 kHz、16 bit 的為 Hi-Res。",
         "テープは曲のフォーマットで決まります（Wampy と同じ）。MP3、AAC などの圧縮フォーマットはビットレートで分かれ、44.1 kHz・16 bit を超えるものは Hi-Res です。",
         "与 Wampy 一样，磁带根据歌曲格式选择。MP3、AAC 等压缩格式按比特率区分。高于 44.1 kHz、16 bit 的音频归为 Hi-Res。"],
    "Reset to Wampy's choices": ["恢復 Wampy 的預設", "Wampy の設定に戻す", "恢复 Wampy 默认设置"],
    "Tape": ["卡帶", "テープ", "磁带"],
    "Reels": ["捲盤", "リール", "卷盘"],
    "Standard": ["標準", "標準", "标准"],
    "%1 tape": ["%1 卡帶", "%1 テープ", "%1 磁带"],
    "%1 tape, %2 reels": ["%1 卡帶、%2 捲盤", "%1 テープ、%2 リール", "%1 磁带、%2 卷盘"]
}

function t(s) { return Tr.pick.apply(null, [T].concat(Array.prototype.slice.call(arguments))) }
