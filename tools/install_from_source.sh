#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Build Plugged from this source tree and install it (Linux, macOS, BSD-ish
# Unix with a Rust toolchain). Nothing needs root unless PREFIX does.
#
#   tools/install_from_source.sh           the app and the `plugged` command
#   tools/install_from_source.sh --cli     the `plugged` command only: no GUI
#                                          libraries or GPU needed (servers,
#                                          headless homelab boxes)
#   tools/install_from_source.sh --remove  take it away again
#
#   PREFIX=/usr/local sudo -E tools/install_from_source.sh   system-wide
#
# Default PREFIX is ~/.local: the command goes to ~/.local/bin, the app's
# menu entry and icons to ~/.local/share.
set -eu

cd "$(dirname "$0")/.."
PREFIX="${PREFIX:-$HOME/.local}"
ID=io.github.TriptoAfsin.Plugged
mode=app

case "${1:-}" in
    "") ;;
    --cli) mode=cli ;;
    --remove) mode=remove ;;
    -h | --help)
        sed -n '4,17p' "$0" | sed 's/^# \{0,1\}//'
        exit 0
        ;;
    *)
        echo "Unknown option: $1 (try --help)" >&2
        exit 2
        ;;
esac

if [ "$mode" = remove ]; then
    rm -f "$PREFIX/bin/plugged" \
        "$PREFIX/share/applications/$ID.desktop" \
        "$PREFIX/share/metainfo/$ID.metainfo.xml"
    rm -f "$PREFIX"/share/icons/hicolor/*/apps/"$ID".*
    echo "Removed Plugged from $PREFIX"
    exit 0
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "Rust isn't installed. Install it from https://rustup.rs, open a new terminal, and run this again." >&2
    exit 1
fi

# The app's window needs these libraries' development files on Linux. The
# command (--cli) needs none of them.
if [ "$mode" = app ] && [ "$(uname -s)" = Linux ]; then
    missing=""
    for pc in xkbcommon xkbcommon-x11 xcb wayland-client fontconfig freetype2 alsa; do
        pkg-config --exists "$pc" 2>/dev/null || missing="$missing $pc"
    done
    if [ -n "$missing" ]; then
        echo "Missing development files for:$missing" >&2
        echo "See \"Build from source\" in README.md for your distribution's packages," >&2
        echo "or build only the command with: $0 --cli" >&2
        exit 1
    fi
fi

if [ "$mode" = cli ]; then
    cargo build --release --locked -p plugged-cli
    install -Dm755 target/release/plugged-cli "$PREFIX/bin/plugged"
    echo "Installed the plugged command to $PREFIX/bin/plugged"
else
    cargo build --release --locked -p plugged
    install -Dm755 target/release/plugged "$PREFIX/bin/plugged"
    if [ "$(uname -s)" = Linux ]; then
        # The menu entry runs this copy by its full path, so it works even
        # when PREFIX/bin isn't on the menu's PATH.
        mkdir -p "$PREFIX/share/applications"
        sed "s|^Exec=plugged|Exec=$PREFIX/bin/plugged|" \
            "packaging/linux/$ID.desktop" >"$PREFIX/share/applications/$ID.desktop"
        install -Dm644 "packaging/linux/$ID.metainfo.xml" "$PREFIX/share/metainfo/$ID.metainfo.xml"
        for f in packaging/linux/icons/hicolor/*/apps/*; do
            install -Dm644 "$f" "$PREFIX/share/${f#packaging/linux/}"
        done
        command -v update-desktop-database >/dev/null 2>&1 &&
            update-desktop-database "$PREFIX/share/applications" 2>/dev/null || true
        command -v gtk-update-icon-cache >/dev/null 2>&1 &&
            gtk-update-icon-cache -q "$PREFIX/share/icons/hicolor" 2>/dev/null || true
        echo "Installed Plugged to $PREFIX (menu entry: Plugged)"
    else
        echo "Installed Plugged to $PREFIX/bin/plugged (run it to open the window)."
        echo "For a Plugged.app in Applications: python3 tools/package.py <version>"
    fi
fi

case ":$PATH:" in
    *":$PREFIX/bin:"*) ;;
    *) echo "Note: $PREFIX/bin isn't on your PATH; add it to use the plugged command." ;;
esac
