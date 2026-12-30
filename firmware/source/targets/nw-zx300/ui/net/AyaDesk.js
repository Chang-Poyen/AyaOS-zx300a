.pragma library

// Both components are loaded by the player's QQmlEngine, including after
// leaving Home and returning to a freshly-created grid.
var current = null
function attach(grid) { current = grid }
function detach(grid) { if (current === grid) current = null }
function pinOf(id) {
    if (!current) return null
    var list = current.shortcuts
    for (var i = 0; i < list.length; ++i)
        if (list[i].key === "aya:" + id) return list[i]
    return null
}
function change(app, add) {
    if (!current || !current.loadedLayout) return "首頁尚未載入，請返回音樂庫再試一次。"
    var pins = current.shortcuts.slice(), order = current.slots.slice()
    var index = -1
    for (var i = 0; i < pins.length; ++i)
        if (pins[i].key === "aya:" + app.id) index = i
    if (add) {
        if (index >= 0) return ""
        if (pins.length >= 128) return "首頁快捷方式已滿。"
        pins.push({key: "aya:" + app.id, label: app.name, icon: app.icon, pressed: app.pressed, aya: true})
        order.push(current.total)
    } else {
        if (index < 0) return ""
        pins.splice(index, 1)
        var cut = order.splice(current.fixed.length + index, 1)[0]
        for (var j = 0; j < order.length; ++j) if (order[j] > cut) --order[j]
    }
    current.updatePins(pins, order)
    current.save()
    return ""
}
function validIcon(s) {
    return typeof s === "string" && s.length <= 10950 && /^data:image\/png;base64,iVBORw0KGgo[A-Za-z0-9+/=]+$/.test(s)
}
function decode(text) {
    var out = [], seen = {}
    try {
        var pins = JSON.parse(text).ayaPins
        if (!(pins instanceof Array)) return out
        for (var i = 0; i < pins.length && i < 128; ++i) {
            var p = pins[i]
            if (!p || typeof p.key !== "string" || !/^aya:[a-z][a-z0-9_-]{0,47}$/.test(p.key) || seen[p.key]
                || typeof p.label !== "string" || p.label.length > 24 || /[<>\x00-\x1f]/.test(p.label)
                || !validIcon(p.icon) || !validIcon(p.pressed)) continue
            seen[p.key] = true
            out.push({key:p.key, label:p.label, icon:p.icon, pressed:p.pressed, aya:true})
        }
    } catch (e) {}
    return out
}
