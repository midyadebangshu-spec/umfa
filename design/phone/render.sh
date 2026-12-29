#!/usr/bin/env bash
# Pictures of the phone app design: design/phone/{dark,light}.png. Needs Chrome.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
profile="$(mktemp -d)"
trap 'rm -rf "$profile"' EXIT
for theme in dark light; do
  google-chrome --headless=new --disable-gpu --hide-scrollbars --user-data-dir="$profile" \
    --allow-file-access-from-files --virtual-time-budget=8000 --force-device-scale-factor=1.5 \
    --window-size=1330,1980 --screenshot="$HERE/$theme.png" "file://$HERE/app.html?theme=$theme" 2>/dev/null
  python3 -I -c 'import sys; from PIL import Image; im = Image.open(sys.argv[1]); im.crop((0, 0, 1995, 2802)).save(sys.argv[1])' "$HERE/$theme.png"
  echo "$HERE/$theme.png"
done
