#!/usr/bin/env bash
# Show the dialog on this PC with a sample backend. Reopens it each time you save.
# Usage: ./preview.sh [program|alternative|unneeded|nowine|broken|failed] [light] [--shot=<file>]
# Needs once: sudo apt install qml-qt6 qml6-module-qtquick qml6-module-qtquick-window \
#   qml6-module-qtqml-workerscript
set -euo pipefail
APP="$(cd "$(dirname "$0")" && pwd)"
QML="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"
[[ -x "$QML" ]] || { echo "Qt's QML viewer is missing; see the top of $0" >&2; exit 1; }
args=()
for a in "$@"; do
  case "$a" in
    light) args+=("--light") ;;
    --shot=*) args+=("$a") ;;
    *) args+=("--sample=$a") ;;
  esac
done
TMP="$(mktemp -d)"
PID=""
trap 'kill $PID 2>/dev/null || true; rm -rf "$TMP"' EXIT

DIR="$TMP/org/umfa/winhelper"
mkdir -p "$DIR"
printf 'module org.umfa.winhelper\nBackend 1.0 Backend.qml\n' > "$DIR/qmldir"

show() {
  cp "$APP/preview/Backend.qml" "$DIR/"
  "$QML" -I "$TMP" "$APP/gui/qml/main.qml" -- "${args[@]}" &
  PID=$!
}

stamp() { stat -c %Y "$APP/gui/qml/main.qml" "$APP/preview/Backend.qml"; }
show
last="$(stamp)"
echo "Showing the dialog. Save main.qml to reload; close the window to stop."
while kill -0 "$PID" 2>/dev/null; do
  sleep 1
  if [[ "$(stamp)" != "$last" ]]; then
    last="$(stamp)"
    kill "$PID" 2>/dev/null || true
    wait "$PID" 2>/dev/null || true
    show
  fi
done
