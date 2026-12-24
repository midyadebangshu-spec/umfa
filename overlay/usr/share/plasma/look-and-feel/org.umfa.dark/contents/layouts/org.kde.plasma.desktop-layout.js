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
panel.addWidget("org.kde.plasma.systemtray");
panel.addWidget("org.kde.plasma.digitalclock");

var all = desktops();
for (var i = 0; i < all.length; i++) {
    all[i].wallpaperPlugin = "org.kde.image";
    all[i].currentConfigGroup = ["Wallpaper", "org.kde.image", "General"];
    all[i].writeConfig("Image", "file:///usr/share/wallpapers/Umfa/");
}
