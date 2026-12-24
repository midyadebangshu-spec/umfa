// Puts the home widget on every desktop, once for each user. They can move or remove it.
var all = desktops();
for (var i = 0; i < all.length; i++) {
    var desktop = all[i];
    if (desktop.screen < 0 || desktop.widgets("org.umfa.home").length > 0) continue;
    var screen = screenGeometry(desktop.screen);
    desktop.addWidget("org.umfa.home", Math.round((screen.width - 560) / 2), Math.round(screen.height * 0.2), 560, 96);
}
