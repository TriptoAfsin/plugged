#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Renders the README mockup screenshots and the app icon PNGs with headless
# Chrome (or Edge). Run from the repo root: bash tools/screenshots.sh
set -euo pipefail

BROWSER="${BROWSER:-}"
for c in "/c/Program Files/Google/Chrome/Application/chrome.exe" \
         "/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe" \
         "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" \
         google-chrome chromium; do
  [ -z "$BROWSER" ] && { [ -x "$c" ] || command -v "$c" >/dev/null 2>&1; } && BROWSER="$c"
done
[ -n "$BROWSER" ] || { echo "No Chrome or Edge found; set BROWSER"; exit 1; }

ROOT="$(pwd)"
native() { # a repo path as the browser wants it (Windows paths under Git Bash)
  if command -v cygpath >/dev/null 2>&1; then cygpath -m "$ROOT/$1"; else echo "$ROOT/$1"; fi
}
url() { # file URL for a repo path; the ?query is kept out of cygpath, which rewrites '?'
  local path="${1%%\?*}" query=""
  [ "$path" != "$1" ] && query="?${1#*\?}"
  case "$(native x)" in /*) echo "file://$(native "$path")$query" ;; *) echo "file:///$(native "$path")$query" ;; esac
}
shot() { # out width height page
  "$BROWSER" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=2 \
    --default-background-color=00000000 --window-size="$2,$3" --screenshot="$(native "$1")" "$(url "$4")" >/dev/null 2>&1
  echo "wrote $1"
}

mkdir -p docs/screenshots assets/brand/png
shot docs/screenshots/main-dark-cards.png   1080 680 "docs/mockups/window.html?theme=dark&view=cards"
shot docs/screenshots/main-light-cards.png  1080 680 "docs/mockups/window.html?theme=light&view=cards"
shot docs/screenshots/main-dark-table.png   1080 680 "docs/mockups/window.html?theme=dark&view=table&sel=nvme"
shot docs/screenshots/main-light-table.png  1080 680 "docs/mockups/window.html?theme=light&view=table&sel=nvme"
shot docs/screenshots/main-dark-issues.png  1080 680 "docs/mockups/window.html?theme=dark&view=issues"
shot docs/screenshots/tray-dark.png          396 476 "docs/mockups/tray.html?theme=dark"
shot docs/screenshots/tray-light.png         396 476 "docs/mockups/tray.html?theme=light"

# GitHub social preview (upload in Settings > General > Social preview).
"$BROWSER" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1   --window-size=1280,640 --screenshot="$(native docs/social-preview.png)" "$(url docs/mockups/social.html)" >/dev/null 2>&1
echo "wrote docs/social-preview.png"

# App icon PNGs: the SVG rendered at 1x into a square window.
for s in 1024 512 256 128 64 48 32 16; do
  "$BROWSER" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1 \
    --default-background-color=00000000 --window-size="$s,$s" \
    --screenshot="$(native "assets/brand/png/plugged-$s.png")" "$(url assets/brand/icon-frame.html)?s=$s" >/dev/null 2>&1
  echo "wrote assets/brand/png/plugged-$s.png"
done
