// Puts "Send to phone" on the deck, after the apps menu, once for each user. They can
// remove it.
var all = panels();
for (var i = 0; i < all.length; i++) {
    var panel = all[i];
    var apps = panel.widgets("org.umfa.apps");
    if (apps.length === 0 || panel.widgets("org.umfa.send").length > 0) continue;
    // The order as it is, taken before the new one is added
    var ids = panel.widgets().map(function (widget) { return String(widget.id); });
    panel.currentConfigGroup = ["General"];
    var order = String(panel.readConfig("AppletOrder", "")).split(";").filter(function (id) { return id !== ""; });
    if (order.indexOf(String(apps[0].id)) < 0) order = ids;
    var send = panel.addWidget("org.umfa.send");
    order = order.filter(function (id) { return id !== String(send.id); });
    order.splice(order.indexOf(String(apps[0].id)) + 1, 0, String(send.id));
    panel.writeConfig("AppletOrder", order.join(";"));
    panel.reloadConfig();
}
