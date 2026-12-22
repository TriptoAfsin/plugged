#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Runs the AppImage in a bare Ubuntu container (no GPU, no Vulkan driver) and
# checks its window shows something, as the AppImage catalog's test does.
# Usage, as root in the container: e2e_appimage.sh Plugged.AppImage shots-dir
set -euo pipefail
appimage=$(realpath "$1")
shots=$(realpath "$2")

apt-get -o Acquire::Retries=3 update -qq
DEBIAN_FRONTEND=noninteractive apt-get -o Acquire::Retries=3 install -y -qq --no-install-recommends \
  xvfb icewm imagemagick x11-utils xdotool desktop-file-utils procps fonts-dejavu-core \
  libfontconfig1 libfreetype6 libx11-6 libx11-xcb1 libxcb1 > /dev/null
if ls /usr/share/vulkan/icd.d/* > /dev/null 2>&1; then
  echo "this container should have no Vulkan driver"
  exit 1
fi
cd "$(mktemp -d)"
"$appimage" --appimage-extract > /dev/null
desktop-file-validate squashfs-root/*.desktop

# check <name> <display> <screen> <window manager: yes/no> <resize: WxH or no>
check() {
  local name=$1 display=:$2 screen=$3 wm=$4 resize=$5 window="" colours=0
  export DISPLAY=$display XDG_CONFIG_HOME=$PWD/$name
  mkdir -p "$XDG_CONFIG_HOME"
  Xvfb "$display" -screen 0 "$screen" > /dev/null 2>&1 &
  for _ in $(seq 50); do xwininfo -root > /dev/null 2>&1 && break; sleep 0.2; done
  if [ "$wm" = yes ]; then icewm > /dev/null 2>&1 & sleep 2; fi
  ./squashfs-root/AppRun > "$name.log" 2>&1 &
  local app=$!
  # The interface has hundreds of colours (smoothed text); a black window has
  # one. The middle of the window, so a taskbar on top doesn't count.
  for _ in $(seq 15); do
    sleep 1
    kill -0 "$app" 2> /dev/null || break
    window=$(xwininfo -tree -root | awk '/"Plugged": \(/ { print $1; exit }')
    [ -n "$window" ] || continue
    if [ "$resize" != no ]; then
      xdotool windowmove "$window" 0 0 windowsize "$window" "${resize%x*}" "${resize#*x}"
      sleep 1
    fi
    import -window "$window" "$shots/$name.png" 2> /dev/null || continue
    colours=$(convert "$shots/$name.png" -gravity center -crop 80%x70%+0+0 +repage -format %k info:)
    [ "$colours" -gt 100 ] && break
  done
  if [ "$colours" -gt 100 ] && kill -0 "$app" 2> /dev/null; then
    echo "ok: $name ($colours colours)"
  else
    echo "FAILED: $name: the window is missing or blank ($colours colours)"
    cat "$name.log"
    return 1
  fi
}

check bare 21 1280x800x24 no no & a=$!
check window-manager 22 1280x800x24 yes no & b=$!
check catalog 23 800x600x24 yes 796x570 & c=$!
failed=0
for job in "$a" "$b" "$c"; do wait "$job" || failed=1; done
exit "$failed"
