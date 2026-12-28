var panel = new Panel;
panel.location = "bottom";
panel.height = 56;
panel.floating = false;   // on the screen's bottom edge; org.umfa.deckglass keeps it a capsule
panel.opacity = "translucent";   // stays glass when a window touches it
panel.alignment = "center";
panel.lengthMode = "fit";
panel.hiding = "autohide";   // slides away; Settings, Appearance turns this off
panel.addWidget("org.umfa.deckglass");   // takes no room; draws the glass under the icons
var tasks = panel.addWidget("org.kde.plasma.icontasks");
tasks.currentConfigGroup = ["General"];
tasks.writeConfig("launchers", ["applications:org.kde.dolphin.desktop", "applications:firefox.desktop", "applications:org.onlyoffice.desktopeditors.desktop", "applications:org.umfa.store.desktop", "applications:org.umfa.settings.desktop"]);
tasks.writeConfig("iconSpacing", 0);  // smallest gap between icons
panel.addWidget("org.umfa.apps");   // every installed app, behind nine dots
// A little air between the apps and the tray
var gap = panel.addWidget("org.kde.plasma.panelspacer");
gap.currentConfigGroup = ["General"];
gap.writeConfig("expanding", false);
gap.writeConfig("length", 8);

// The deck shows only the battery, Wi-Fi and Bluetooth, and org.umfa.quick draws those:
// the tray cannot show a Wi-Fi icon only while connected. Everything the tray has stays
// under its arrow.
var tray = panel.addWidget("org.kde.plasma.systemtray");
tray.currentConfigGroup = ["General"];
tray.writeConfig("hiddenItems", ["org.kde.plasma.battery", "org.kde.plasma.bluetooth", "org.kde.plasma.networkmanagement",
    "org.kde.plasma.volume", "org.kde.plasma.brightness", "org.kde.plasma.notifications", "org.kde.plasma.clipboard",
    "org.kde.plasma.devicenotifier", "org.kde.plasma.cameraindicator", "org.kde.plasma.keyboardindicator",
    "org.kde.plasma.keyboardlayout", "org.kde.plasma.manage-inputmethod", "org.kde.plasma.printmanager",
    "org.kde.plasma.weather", "org.kde.plasma.vault", "org.kde.kdeconnect", "org.kde.kscreen"]);
panel.addWidget("org.umfa.quick");   // Wi-Fi, sound, brightness and the rest
// Time over date: "00:55" and "25 Dec 2026"
var clock = panel.addWidget("org.kde.plasma.digitalclock");
clock.currentConfigGroup = ["Appearance"];
clock.writeConfig("use24hFormat", 2);
clock.writeConfig("showDate", true);
clock.writeConfig("dateDisplayFormat", 2);   // below the time
clock.writeConfig("dateFormat", "custom");
clock.writeConfig("customDateFormat", "d MMM yyyy");

var all = desktops();
for (var i = 0; i < all.length; i++) {
    all[i].wallpaperPlugin = "org.kde.image";
    all[i].currentConfigGroup = ["Wallpaper", "org.kde.image", "General"];
    all[i].writeConfig("Image", "file:///usr/share/wallpapers/Umfa/");
}
