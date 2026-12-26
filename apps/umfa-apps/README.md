# Apps menu

The nine dots on the panel: every installed app in a box above them, on the
deck's glass, with a search field. The screen is the Plasma widget
`overlay/usr/share/plasma/plasmoids/org.umfa.apps`; this program gives it the
list and starts the chosen app.

    umfa-apps list          the apps and the wallpaper, as JSON
    umfa-apps open <file>   start one of those apps

Apps are read and started as Search does it (`../umfa-search/core`). Settings
pages and hidden entries are left out.

    ./preview.sh [light]    this PC's apps; nothing is started

Keys: arrows, Tab, Page Up and Page Down move; Enter opens; Esc clears the field,
then closes. The Windows key should open the box (not tried in Plasma).
