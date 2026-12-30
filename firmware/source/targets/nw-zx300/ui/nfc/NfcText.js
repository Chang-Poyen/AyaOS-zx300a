.pragma library
.import "../i18n/Tr.js" as Tr
.import "NfcTypes.js" as Ty
// Card emulator text (Tr.js), plus the card types' own (NfcTypes.js)

var T = {
    "Card emulator": ["卡片模擬器", "カードエミュレーター", "卡片模拟器"],
    "Off": ["關閉", "オフ", "关闭"],
    "Cards": ["卡片", "カード", "卡片"],
    "No cards": ["沒有卡片", "カードがありません", "没有卡片"],
    "Add a card from a computer": ["從電腦新增卡片", "パソコンからカードを追加", "从电脑添加卡片"],
    "Hold the reader to the N mark": ["將讀卡機靠近 N 標記", "リーダーを N マークに近づけてください", "请将读卡器靠近 N 标记"],
    "Emulating %1": ["正在模擬 %1", "%1 をエミュレート中", "正在模拟 %1"],
    "Emulating": ["正在模擬", "エミュレート中", "正在模拟"],
    // NfcSplash.qml says "Card read" too
    "NFC is off": ["NFC 已關閉", "NFC がオフです", "NFC 已关闭"],
    "Turn on NFC in Settings": ["在設定中開啟 NFC", "設定で NFC をオンにしてください", "在设置中开启 NFC"],
    // Read from a card (Add a card)
    "Read from a card": ["從卡片讀取", "カードから読み取る", "读取卡片"],
    "Card key": ["卡片金鑰", "カードキー", "卡片密钥"],
    "32 hex digits": ["32 位十六進位數字", "16進数32桁", "32 位十六进制数"],
    "A card key is 32 hex digits": ["卡片金鑰為 32 位十六進位數字", "カードキーは16進数32桁です", "卡片密钥应为 32 位十六进制数"],
    "Reading a card…": ["正在讀取卡片…", "カードを読み取り中…", "正在读取卡片…"],
    "Hold the card to the N mark": ["請將卡片靠近 N 標誌", "カードをNマークにかざしてください", "请将卡片靠近 N 标记"],
    "Hold a card to the N mark to fill this in": ["將卡片靠近 N 標誌即可自動填入", "カードをNマークにかざすと自動で入力されます", "将卡片靠近 N 标记即可自动填入"],
    "Turn on NFC to read a card": ["請先開啟 NFC 才能讀取卡片", "カードを読み取るにはNFCをオンにしてください", "请先开启 NFC 再读取卡片"],
    "Card read": ["已讀取卡片", "カードを読み取りました", "已读取卡片"],
    "No card was held to the N mark": ["沒有偵測到卡片", "カードが検出されませんでした", "未检测到卡片"],
    "Could not read the card": ["無法讀取卡片", "カードを読み取れませんでした", "无法读取卡片"],
    // NFC-off panel (NfcOffNotice.qml), Sony's own words for the switch
    "The card emulator needs NFC.": ["卡片模擬器需要使用 NFC。", "カードエミュレーターにはNFCが必要です。", "卡片模拟器需要使用 NFC。"],
    "Turn on NFC": ["開啟 NFC", "NFCをオンにする", "开启 NFC"],
    "Turning on NFC…": ["正在開啟 NFC…", "NFCをオンにしています…", "正在开启 NFC…"],
    "Turn on NFC in Settings, under Bluetooth": ["請在「設定」的 Bluetooth 項目下開啟 NFC", "設定の「Bluetooth」にあるNFCをオンにしてください", "请在“设置”的蓝牙选项下开启 NFC"],
    "FeliCa card": ["FeliCa 卡", "FeliCa カード", "FeliCa 卡"],
    "Card emulator unavailable": ["無法使用卡片模擬器", "カードエミュレーターを使用できません", "卡片模拟器不可用"],
    "Not a valid card file": ["不是有效的卡片檔案", "有効なカードファイルではありません", "卡片文件无效"],
    // pmnfc stopped the card as USB mass storage came on
    "Stopped for USB mass storage": ["已因 USB 大型儲存裝置停止", "USBマスストレージのため停止しました", "已因 USB 大容量存储模式停止"],
    "Could not start the card": ["無法啟動卡片", "カードを開始できませんでした", "无法启用卡片"],
    "Card not found": ["找不到卡片", "カードが見つかりません", "找不到卡片"],
    // page Options menu, Sony's word for it
    "Options": ["選項", "オプション", "选项"],
    "Emulate with screen off": ["螢幕關閉時繼續模擬", "画面オフ中もエミュレート", "熄屏后继续模拟"],
    // cards added on the Walkman (NfcAddCard.qml) and pmnfc's answers
    "Add a card": ["新增卡片", "カードを追加", "添加卡片"],
    "Card": ["卡片", "カード", "卡片"],
    "Card ID": ["卡片 ID", "カード ID", "卡片 ID"],
    "Name": ["名稱", "名前", "名称"],
    "Not set": ["未設定", "未設定", "未设置"],
    "Optional": ["選填", "任意", "选填"],
    "Save": ["儲存", "保存", "保存"],
    "Saving…": ["正在儲存…", "保存中…", "正在保存…"],
    "Generate an ID": ["產生一組 ID", "IDを生成する", "生成 ID"],
    "Generated · tap to change": ["已產生・點擊可更換", "生成済み・タップで変更", "已生成，轻触可更换"],
    "Type or read an ID": ["輸入或讀取 ID", "IDを入力または読み取る", "输入或读取 ID"],
    "Card added": ["已新增卡片", "カードを追加しました", "已添加卡片"],
    // card menu (press and hold) and the edit form
    "Edit": ["編輯", "編集", "编辑"],
    "Remove": ["移除", "削除", "移除"],
    "Cancel": ["取消", "キャンセル", "取消"],
    "Remove %1?": ["要移除「%1」嗎？", "「%1」を削除しますか？", "要移除“%1”吗？"],
    "Edit card": ["編輯卡片", "カードを編集", "编辑卡片"],
    "Card saved": ["已儲存卡片", "カードを保存しました", "已保存卡片"],
    "Card removed": ["已移除卡片", "カードを削除しました", "已移除卡片"],
    "Could not remove the card": ["無法移除卡片", "カードを削除できませんでした", "无法移除卡片"],
    "16 hex digits": ["16 位十六進位數字", "16 桁の 16 進数", "16 位十六进制数"],
    "Enter the card's ID": ["請輸入卡片 ID", "カード ID を入力してください", "请输入卡片 ID"],
    "Not a valid card": ["不是有效的卡片", "有効なカードではありません", "卡片无效"],
    "Not a valid card name": ["不是有效的卡片名稱", "有効なカード名ではありません", "卡片名称无效"],
    "A card with this name already exists": ["已有同名的卡片", "同じ名前のカードがあります", "已有同名卡片"],
    "Could not save the card": ["無法儲存卡片", "カードを保存できませんでした", "无法保存卡片"],
    "A card ID is 16 hex digits": ["卡片 ID 為 16 位十六進位數字", "カード ID は 16 桁の 16 進数です", "卡片 ID 应为 16 位十六进制数"]
}

// red for errors (Sony's viewstyle has no R1, its colours come from C++)
var errorColor = "#ff5a5a"

var all = null
function t(s) {
    if (!all) {
        all = {}
        for (var k in T) all[k] = T[k]
        for (var k2 in Ty.T) all[k2] = Ty.T[k2]
    }
    return Tr.pick.apply(null, [all].concat(Array.prototype.slice.call(arguments)))
}
