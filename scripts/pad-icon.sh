#!/usr/bin/env bash
# Wrap another app's PNG logo in a margin, so it sits at the same size as Umfa's own
# shapes. The logo itself is not changed. Usage: pad-icon.sh LOGO.png SIZE OUT.svg
# SIZE is how much of a 128 square the logo gets.
set -euo pipefail
at=$(( (128 - $2) / 2 ))
printf '<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 128 128" width="128" height="128"><image x="%s" y="%s" width="%s" height="%s" xlink:href="data:image/png;base64,%s"/></svg>\n' \
  "$at" "$at" "$2" "$2" "$(base64 -w0 "$1")" > "$3"
