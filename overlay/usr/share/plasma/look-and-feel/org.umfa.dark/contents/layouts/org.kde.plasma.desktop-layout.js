var panel = new Panel;
panel.location = "bottom";
panel.height = 48;
panel.floating = true;
panel.opacity = "translucent";   // stays glass when a window touches it
panel.alignment = "center";
panel.lengthMode = "fit";
panel.addWidget("org.umfa.deckglass");   // takes no room; draws the glass under the icons
var tasks = panel.addWidget("org.kde.plasma.icontasks");
tasks.currentConfigGroup = ["General"];
tasks.writeConfig("launchers", ["applications:org.kde.dolphin.desktop", "applications:firefox.desktop", "applications:org.onlyoffice.desktopeditors.desktop", "applications:org.kde.discover.desktop", "applications:systemsettings.desktop"]);
tasks.writeConfig("iconSpacing", 0);  // smallest gap between icons
// A little air between the apps and the tray
var gap = panel.addWidget("org.kde.plasma.panelspacer");
gap.currentConfigGroup = ["General"];
gap.writeConfig("expanding", false);
gap.writeConfig("length", 8);

panel.addWidget("org.kde.plasma.systemtray");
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
