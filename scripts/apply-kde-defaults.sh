#!/usr/bin/env bash
# Writes Umfa's system-wide KDE and Dolphin defaults into /etc/xdg using kwriteconfig6.
# kwriteconfig6 merges into existing files, so what is there is kept.
# Users can still override everything in their own ~/.config.
#
# Set ROOT=/some/dir to write under that prefix (used for testing).
set -euo pipefail

ROOT="${ROOT:-}"
KW="${KWRITECONFIG:-kwriteconfig6}"
command -v "$KW" >/dev/null || { echo "$KW not found (package libkf6config-bin)" >&2; exit 1; }

XDG="$ROOT/etc/xdg"
mkdir -p "$XDG"

# set <file> <group> <key> <type> <value>
set_() { "$KW" --file "$XDG/$1" --group "$2" --key "$3" --type "$4" "$5"; }

# ---- Global KDE behaviour: familiar to Windows users -----------------------
# Double-click to open (Plasma's default is single-click).
set_ kdeglobals KDE SingleClick bool false
# The pointer (bibata-cursor-theme); overlay/etc/sddm.conf.d gives the login screen the same
set_ kcminputrc Mouse cursorTheme string Bibata-Modern-Classic

# ---- Search: Alt+Space opens Umfa's box; KRunner keeps Alt+F2 ---------------
# VERIFY on the real image that both shortcuts took.
shortcut_() { "$KW" --file "$XDG/kglobalshortcutsrc" --group services --group "$1" --key _launch "$2"; }
shortcut_ org.umfa.search.desktop $'Alt+Space\tSearch'
# The keyboard's Calculator key
shortcut_ org.umfa.calculator.desktop Calculator
shortcut_ org.kde.krunner.desktop "Alt+F2"
shortcut_ org.umfa.monitor.desktop $'Ctrl+Esc\tCtrl+Shift+Esc'   # the second as in Windows
# Print Screen saves the picture and shows it flying to the corner (umfa-shot),
# in place of opening Spectacle's window
shortcut_ org.umfa.shot.desktop Print
shortcut_ org.kde.spectacle.desktop none
# Win+Shift+S, as in Windows: drag a part of the screen
"$KW" --file "$XDG/kglobalshortcutsrc" --group services --group org.umfa.shot.desktop --key region "Meta+Shift+S"
# KRunner opens in the middle of the screen, not stuck to the top
set_ krunnerrc General FreeFloating bool true

# ---- Dolphin (file manager) -------------------------------------------------
# Key names are from Dolphin 25.12.3's own .kcfg files. Its toolbar is in
# overlay/usr/share/kxmlgui5/dolphin/dolphinui.rc.
set_ dolphinrc General BrowseThroughArchives bool true   # open zip/tar like folders
set_ dolphinrc General RememberOpenedTabs bool false     # always start clean
set_ dolphinrc General ShowStatusBar string FullWidth    # a bar with the room left
set_ dolphinrc General ShowZoomSlider bool false         # Ctrl and the wheel still resize
set_ dolphinrc General ShowToolTips bool true            # file info on hover
set_ dolphinrc General GlobalViewProps bool true         # one view style everywhere
# Rows are the icon and 4 px: 36 px
set_ dolphinrc DetailsMode IconSize int 32
set_ dolphinrc DetailsMode PreviewSize int 32
set_ dolphinrc DetailsMode ExpandableFolders bool false  # no arrows beside folders

# ---- Umfa look (dark on first boot) ----------------------------------------
set_ kdeglobals KDE LookAndFeelPackage string org.umfa.dark
set_ kdeglobals General ColorScheme string UmfaDark
set_ kdeglobals General font string "Inter,10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1"
# The title bar: glass, the name in the middle, then green, yellow and red buttons
# (maximise, minimise, close). No side borders; windows still resize at their edges,
# which needs BorderSizeAuto off
set_ kdeglobals WM activeFont string "Inter,10,-1,5,600,0,0,0,0,0,0,0,0,0,0,1"
set_ kwinrc org.kde.kdecoration2 library string org.kde.kwin.aurorae
set_ kwinrc org.kde.kdecoration2 theme string __aurorae__svg__UmfaDark
set_ kwinrc org.kde.kdecoration2 ButtonsOnLeft string ""
set_ kwinrc org.kde.kdecoration2 ButtonsOnRight string AIX
set_ kwinrc org.kde.kdecoration2 BorderSize string None
set_ kwinrc org.kde.kdecoration2 BorderSizeAuto bool false
set_ kdeglobals Icons Theme string Umfa
set_ plasmarc Theme name string umfa   # glass panel
set_ ksplashrc KSplash Theme string org.umfa.dark
set_ ksplashrc KSplash Engine string KSplashQML
"$KW" --file "$XDG/kscreenlockerrc" --group Greeter --group Wallpaper --group org.kde.image \
  --group General --key Image "file:///usr/share/wallpapers/Umfa/"

echo "KDE/Dolphin defaults written under $XDG"
