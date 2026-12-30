.pragma library
.import "../i18n/Tr.js" as Tr
// Settings > Wi-Fi text (Tr.js), with Sony's wording where it has it

var T = {
    // Settings list and page
    "Wi-Fi": ["Wi-Fi", "Wi-Fi", "Wi-Fi"],
    "Not available": ["無法使用", "利用できません", "不可用"],
    "Turning on…": ["正在開啟…", "オンにしています…", "正在开启…"],
    "Off": ["關閉", "オフ", "关闭"],
    "Connecting to %1…": ["正在連接到 %1…", "%1 に接続中…", "正在连接至 %1…"],
    "Connecting…": ["正在連接…", "接続中…", "正在连接…"],
    "Not connected": ["未連接", "未接続", "未连接"],
    "Connected": ["已連接", "接続済み", "已连接"],
    "Connected  %1": ["已連接  %1", "接続済み  %1", "已连接  %1"],
    "Saved": ["已儲存", "保存済み", "已保存"],
    "Open": ["開放", "オープン", "开放"],
    "Secured": ["已加密", "セキュリティ保護あり", "已加密"],
    // Network security and why one can't be joined
    "Enterprise": ["企業級", "エンタープライズ", "企业级"],
    "%1 (not supported)": ["%1（不支援）", "%1（非対応）", "%1（不支持）"],
    "Not supported": ["不支援", "非対応", "不支持"],
    "OK": ["確定", "OK", "确定"],
    "WEP networks are not supported.": ["不支援 WEP 網路。", "WEP のネットワークには対応していません。", "不支持 WEP 网络。"],
    "WPA3-only networks are not supported by this Walkman's Wi-Fi; set the router to WPA2/WPA3 mixed mode.":
        ["這台 Walkman 的 Wi-Fi 不支援僅限 WPA3 的網路；請將路由器設為 WPA2/WPA3 混合模式。",
         "この Walkman の Wi-Fi は WPA3 のみのネットワークに対応していません。ルーターを WPA2/WPA3 混在モードに設定してください。",
         "此 Walkman 不支持仅使用 WPA3 的网络。请将路由器设为 WPA2/WPA3 混合模式。"],
    "Enhanced Open (OWE) networks are not supported by this Walkman's Wi-Fi.":
        ["這台 Walkman 的 Wi-Fi 不支援 Enhanced Open（OWE）網路。",
         "この Walkman の Wi-Fi は Enhanced Open（OWE）のネットワークに対応していません。",
         "此 Walkman 不支持增强型开放式（OWE）网络。"],
    "Enterprise (802.1X) networks, which need a user name, are not supported.":
        ["不支援需要使用者名稱的企業級（802.1X）網路。",
         "ユーザー名が必要なエンタープライズ（802.1X）ネットワークには対応していません。",
         "不支持需要用户名的企业级（802.1X）网络。"],
    "This network's security is not supported by this Walkman's Wi-Fi.":
        ["這台 Walkman 的 Wi-Fi 不支援此網路的安全性類型。",
         "この Walkman の Wi-Fi は、このネットワークのセキュリティ方式に対応していません。",
         "此 Walkman 不支持该网络的安全类型。"],
    "A Wi-Fi password is 8 to 63 characters.": ["Wi-Fi 密碼為 8 到 63 個字元。", "Wi-Fi のパスワードは 8～63 文字です。", "Wi-Fi 密码长度应为 8 到 63 个字符。"],
    "Search networks": ["搜尋網路", "ネットワークを検索", "搜索网络"],
    "Searching…": ["正在搜尋…", "検索中…", "正在搜索…"],
    "Networks": ["網路", "ネットワーク", "网络"],
    "Wi-Fi is not available.": ["無法使用 Wi-Fi。", "Wi-Fi を利用できません。", "Wi-Fi 不可用。"],
    "Turn on Wi-Fi to see the networks around you.": ["開啟 Wi-Fi 即可查看附近的網路。", "Wi-Fi をオンにすると、周辺のネットワークが表示されます。", "开启 Wi-Fi 即可查看附近的网络。"],
    "No networks found.": ["找不到網路。", "ネットワークが見つかりません。", "找不到网络。"],
    "Hold a saved network to forget it.": ["長按已儲存的網路即可刪除。", "保存済みのネットワークを長押しすると削除できます。", "长按已保存的网络即可删除。"],
    "Forget %1?": ["要刪除 %1 嗎？", "%1 を削除しますか？", "要删除 %1 吗？"],
    "Cancel": ["取消", "キャンセル", "取消"],
    "Forget": ["刪除", "削除", "删除"],
    // wifid (wifi.json "message")
    "Wi-Fi could not start (driver).": ["無法啟動 Wi-Fi（驅動程式）。", "Wi-Fi を開始できませんでした（ドライバー）。", "无法启动 Wi-Fi（驱动程序）。"],
    "Wi-Fi could not start (radio power).": ["無法啟動 Wi-Fi（無線電源）。", "Wi-Fi を開始できませんでした（無線の電源）。", "无法启动 Wi-Fi（无线电源）。"],
    "Wi-Fi could not start (interface).": ["無法啟動 Wi-Fi（介面）。", "Wi-Fi を開始できませんでした（インターフェース）。", "无法启动 Wi-Fi（接口）。"],
    "Wi-Fi could not start (saved networks).": ["無法啟動 Wi-Fi（已儲存的網路）。", "Wi-Fi を開始できませんでした（保存済みネットワーク）。", "无法启动 Wi-Fi（已保存的网络）。"],
    "Wi-Fi could not start (wpa_supplicant).": ["無法啟動 Wi-Fi（wpa_supplicant）。", "Wi-Fi を開始できませんでした（wpa_supplicant）。", "无法启动 Wi-Fi（wpa_supplicant）。"],
    "Connected, but the network gave no address.": ["已連接，但網路未提供位址。", "接続しましたが、ネットワークからアドレスが割り当てられませんでした。", "已连接，但网络未分配地址。"],
    "Could not connect. Check the password.": ["無法連接。請檢查密碼。", "接続できませんでした。パスワードを確認してください。", "无法连接。请检查密码。"],
    "Could not connect to the network.": ["無法連接到網路。", "ネットワークに接続できませんでした。", "无法连接到网络。"],
    "That network is not saved.": ["此網路未儲存。", "このネットワークは保存されていません。", "此网络尚未保存。"],
    "That network name cannot be used.": ["無法使用此網路名稱。", "このネットワーク名は使用できません。", "无法使用此网络名称。"],
    "Too many saved networks.": ["已儲存的網路過多。", "保存済みのネットワークが多すぎます。", "已保存的网络过多。"],
    "Could not save the network.": ["無法儲存網路。", "ネットワークを保存できませんでした。", "无法保存网络。"]
}

// t("English", args...): this page's own text
function t(s) { return Tr.pick.apply(null, [T].concat(Array.prototype.slice.call(arguments))) }

// wifid's "security" (native/wifi_conf.h, wifi_sec_class)
var NAMES = { open: "Open", wpa: "WPA", wpa2: "WPA2", wpa2wpa3: "WPA2/WPA3", wpa3: "WPA3",
              owe: "Enhanced Open", eap: "Enterprise", wep: "WEP" }
var REFUSALS = {
    wpa3: "WPA3-only networks are not supported by this Walkman's Wi-Fi; set the router to WPA2/WPA3 mixed mode.",
    owe: "Enhanced Open (OWE) networks are not supported by this Walkman's Wi-Fi.",
    eap: "Enterprise (802.1X) networks, which need a user name, are not supported.",
    wep: "WEP networks are not supported.",
    other: "This network's security is not supported by this Walkman's Wi-Fi."
}
// refusal(security, saved): why such a network can't be joined, or ""
function refusal(security, saved) {
    if (saved && security === "eap") return ""
    return REFUSALS[security] || ""
}
// securityLabel(security): the row's second line
function securityLabel(security) {
    var name = NAMES[security]
    if (!name) return t(security === "other" ? "Not supported" : "Secured")
    return refusal(security, false) ? t("%1 (not supported)", t(name)) : t(name)
}

// tm(message): a wifid message, translated if the table has it
function tm(message) {
    if (!message) return ""
    if (T[message]) return t(message)
    for (var key in T) {
        if (key.indexOf("%1") < 0) continue
        var parts = key.split(/%[0-9]/)
        var pattern = "^" + parts.map(function (p) { return p.replace(/[.*+?^${}()|[\]\\]/g, "\\$&") }).join("(.+?)") + "$"
        var m = new RegExp(pattern).exec(message)
        if (m) return t.apply(null, [key].concat(m.slice(1)))
    }
    return message
}
