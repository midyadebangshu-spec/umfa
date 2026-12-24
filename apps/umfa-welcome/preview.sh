#!/usr/bin/env bash
# Show the welcome screen on this PC in a window, with a fake backend. Reopens it each time you save.
# Needs once: sudo apt install qml-qt6 qml6-module-qtquick qml6-module-qtquick-controls \
#   qml6-module-qtquick-templates qml6-module-qtquick-window qml6-module-qtqml-workerscript
set -euo pipefail
APP="$(cd "$(dirname "$0")" && pwd)"
QML="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"
[[ -x "$QML" ]] || { echo "Qt's QML viewer is missing; see the top of $0" >&2; exit 1; }
TMP="$(mktemp -d)"
PID=""
trap 'kill $PID 2>/dev/null || true; rm -rf "$TMP"' EXIT

mkdir -p "$TMP/org/umfa/welcome"
cp "$APP/preview/Backend.qml" "$TMP/org/umfa/welcome/"
printf 'module org.umfa.welcome\nBackend 1.0 Backend.qml\n' > "$TMP/org/umfa/welcome/qmldir"

show() {
  # A maximised window instead of full screen (so it can be closed), and the logo from this repository
  sed -e 's/visibility: Window.FullScreen/visibility: Window.Maximized/' \
      -e "s#file:///usr/share/plymouth/themes/umfa/logo.png#file://$APP/../../overlay/usr/share/plymouth/themes/umfa/logo.png#" \
      "$APP/gui/qml/main.qml" > "$TMP/main.qml"
  "$QML" -I "$TMP" "$TMP/main.qml" &
  PID=$!
}

stamp() { stat -c %Y "$APP/gui/qml/main.qml" "$APP/preview/Backend.qml"; }
show
last="$(stamp)"
echo "Showing the screen. Save main.qml to reload; close the window to stop."
while kill -0 "$PID" 2>/dev/null; do
  sleep 1
  if [[ "$(stamp)" != "$last" ]]; then
    last="$(stamp)"
    kill "$PID" 2>/dev/null || true
    wait "$PID" 2>/dev/null || true
    cp "$APP/preview/Backend.qml" "$TMP/org/umfa/welcome/"
    show
  fi
done
