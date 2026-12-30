.pragma library
// Sony changes its Qt translator independently of the process locale.
// Use the same contexts as DSEE and Text Input. Do not cache a startup
// result: the translator can be installed after the QML engine starts.
var forced = ""     // tests only
function force(code) { forced = code }

function detect(on, keyboard) {
    if (keyboard === "键盘") return "zh_CN"
    if (keyboard === "鍵盤") return "zh_TW"
    if (on === "オン" || keyboard === "キーボード") return "ja"
    if (on === "开启" || on === "打开" || on === "开") return "zh_CN"
    if (on === "開啟" || on === "打開" || on === "開") return "zh_TW"
    return "en"
}

function probe(context, id) {
    try {
        if (typeof qsTranslate === "function") return qsTranslate(context, id)
    } catch (e) {}
    return ""
}

function lang() {
    if (forced) return forced === "zh_CN" || forced === "zh_TW" || forced === "ja" ? forced : "en"
    return detect(probe("DseeHx", "000042"), probe("IMESetting", "990007"))
}

// Stable tags shared by SD apps and the network player.
function languageTag() {
    var code = lang()
    return code === "zh_CN" ? "zh-CN" : code === "zh_TW" ? "zh-TW" : code
}

function fill(text, args, from) {
    // Substitute in one pass. An app name or an SSID may itself contain "%2".
    return text.replace(/%([1-9][0-9]*)/g, function (token, n) {
        var i = from + Number(n) - 1
        return i < args.length ? String(args[i]) : token
    })
}

// English keys; rows are [Traditional Chinese, Japanese, Simplified Chinese].
// An unknown language or an incomplete row always falls back to the key.
function pick(table, english) {
    var row = table[english]
    var l = lang()
    var col = l === "zh_TW" ? 0 : l === "ja" ? 1 : l === "zh_CN" ? 2 : -1
    var text = row && col >= 0 && typeof row[col] === "string" && row[col] ? row[col] : english
    return arguments.length > 2 ? fill(text, arguments, 2) : text
}
