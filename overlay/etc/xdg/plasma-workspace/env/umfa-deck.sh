# "Get help" on the deck's icons: Umfa's copies of the apps' menu entries are
# read before the originals (umfa-deck-menus.service makes them)
if [ -d /var/lib/umfa/deck/applications ]; then
    export XDG_DATA_DIRS="/var/lib/umfa/deck:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
fi
