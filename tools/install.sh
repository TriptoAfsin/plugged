#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Plugged installer for Linux and macOS:
#
#   curl -fsSL https://plugged.t21.dev/install.sh | sh
#   curl -fsSL https://plugged.t21.dev/install.sh | sh -s -- --help
#
# Options:
#   --version X.Y.Z   a release other than the latest
#   --prefix DIR      where to install (default ~/.local; macOS puts the app in
#                     ~/Applications and the command in DIR/bin)
#   --from-source     build that release from source instead (needs Rust and,
#                     for the app on Linux, the libraries in README.md)
#   --cli             only the `plugged` command: no GUI libraries or GPU
#                     needed (servers, headless boxes). Ready-made for Linux;
#                     built from source on macOS and with --from-source
#   --uninstall       remove what this script installed
#
# It downloads from GitHub releases, checks the file against the release's
# SHA-256 checksums, and needs no root unless --prefix does. Nothing else is
# sent anywhere.
set -eu

REPO=TriptoAfsin/plugged
ID=io.github.TriptoAfsin.Plugged
PREFIX="$HOME/.local"
VERSION=""
SOURCE=0
CLI=0
UNINSTALL=0

say() { printf '%s\n' "$*"; }
die() { printf 'plugged installer: %s\n' "$*" >&2; exit 1; }

while [ $# -gt 0 ]; do
    case "$1" in
        --version) VERSION="${2:-}"; [ -n "$VERSION" ] || die "--version needs a number"; shift 2 ;;
        --version=*) VERSION="${1#*=}"; shift ;;
        --prefix) PREFIX="${2:-}"; [ -n "$PREFIX" ] || die "--prefix needs a folder"; shift 2 ;;
        --prefix=*) PREFIX="${1#*=}"; shift ;;
        --from-source) SOURCE=1; shift ;;
        --cli) CLI=1; shift ;;
        --uninstall | --remove) UNINSTALL=1; shift ;;
        -h | --help)
            say "Plugged installer. Options: --version X.Y.Z, --prefix DIR, --from-source, --cli, --uninstall"
            say "Details: https://github.com/$REPO#build-from-source"
            exit 0 ;;
        *) die "unknown option $1 (try --help)" ;;
    esac
done
VERSION="${VERSION#v}"

OS=$(uname -s)
case "$(uname -m)" in
    x86_64 | amd64) ARCH=x86_64 ;;
    aarch64 | arm64) ARCH=aarch64 ;;
    *) ARCH=other ;;
esac

if [ "$UNINSTALL" = 1 ]; then
    rm -f "$PREFIX/bin/plugged" "$PREFIX/share/applications/$ID.desktop" \
        "$PREFIX/share/metainfo/$ID.metainfo.xml"
    rm -f "$PREFIX"/share/icons/hicolor/*/apps/"$ID".* 2>/dev/null || true
    # Settings > Startup > Start when I sign in.
    if [ "$OS" = Darwin ]; then
        rm -rf "$HOME/Applications/Plugged.app"
        rm -f "$HOME/Library/LaunchAgents/$ID.plist"
    else
        rm -f "${XDG_CONFIG_HOME:-$HOME/.config}/autostart/$ID.desktop"
    fi
    say "Plugged removed. Your settings stay; delete them by hand if you like:"
    if [ "$OS" = Darwin ]; then
        say "  ~/Library/Application Support/$ID"
    else
        say "  ${XDG_CONFIG_HOME:-$HOME/.config}/plugged"
    fi
    exit 0
fi

need() { command -v "$1" >/dev/null 2>&1 || die "needs $1"; }
need curl
need tar

# The release to install: the latest unless --version says otherwise.
if [ -z "$VERSION" ]; then
    # Where GitHub's latest-release page points (no API, so no rate limit).
    url=$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest") ||
        die "couldn't reach GitHub"
    VERSION="${url##*/v}"
    case "$VERSION" in [0-9]*) ;; *) die "couldn't find the latest release" ;; esac
fi
TAG="v$VERSION"
BASE="https://github.com/$REPO/releases/download/$TAG"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT INT TERM

if [ "$SOURCE" = 0 ] && [ "$ARCH" = other ]; then
    say "There's no ready-made Plugged for $(uname -m); building it from source instead."
    SOURCE=1
fi

# The command alone is ready-made for Linux only, from the release after 0.9.9.
if [ "$CLI" = 1 ] && [ "$SOURCE" = 0 ]; then
    cli="Plugged_${VERSION}_${ARCH}_cli"
    if [ "$OS" != Linux ]; then
        SOURCE=1
    elif ! curl -fsSLI -o /dev/null "$BASE/$cli.tar.gz" 2>/dev/null; then
        say "Plugged $VERSION has no ready-made command for Linux $ARCH; building it from source instead."
        SOURCE=1
    fi
fi

if [ "$SOURCE" = 1 ]; then
    command -v cargo >/dev/null 2>&1 || die "Rust isn't installed: get it from https://rustup.rs, then run this again"
    say "Downloading the source of Plugged $VERSION..."
    curl -fsSL "https://github.com/$REPO/archive/refs/tags/$TAG.tar.gz" -o "$TMP/src.tar.gz"
    tar -xzf "$TMP/src.tar.gz" -C "$TMP"
    src=$(find "$TMP" -maxdepth 1 -type d -name 'plugged-*' | head -n 1)
    [ -n "$src" ] || die "the source archive looks wrong"
    # Releases before 0.6.0 don't carry the build script: use main's.
    if [ ! -f "$src/tools/install_from_source.sh" ]; then
        curl -fsSL "https://raw.githubusercontent.com/$REPO/main/tools/install_from_source.sh"             -o "$src/tools/install_from_source.sh"
    fi
    if [ "$CLI" = 1 ]; then
        PREFIX="$PREFIX" sh "$src/tools/install_from_source.sh" --cli
    else
        PREFIX="$PREFIX" sh "$src/tools/install_from_source.sh"
    fi
    exit 0
fi

# Check a downloaded file against the release's SHA256SUMS.txt.
# (POSIX sh has no local variables: these names are verify's own.)
verify() {
    v_file="$1"
    v_name=$(basename "$v_file")
    curl -fsSL "$BASE/SHA256SUMS.txt" -o "$TMP/SHA256SUMS.txt" || die "couldn't download the checksums"
    want=$(awk -v f="$v_name" '$2 == f || $2 == "*" f { print $1 }' "$TMP/SHA256SUMS.txt")
    [ -n "$want" ] || die "$v_name isn't in the release's checksums"
    if command -v sha256sum >/dev/null 2>&1; then
        got=$(sha256sum "$v_file" | awk '{print $1}')
    else
        got=$(shasum -a 256 "$v_file" | awk '{print $1}')
    fi
    [ "$got" = "$want" ] || die "$v_name doesn't match its checksum; nothing was installed"
}

case "$OS" in
    Linux)
        if [ "$CLI" = 1 ]; then
            say "Downloading the plugged command $VERSION for Linux $ARCH..."
            curl -fSL --progress-bar "$BASE/$cli.tar.gz" -o "$TMP/$cli.tar.gz"
            verify "$TMP/$cli.tar.gz"
            tar -xzf "$TMP/$cli.tar.gz" -C "$TMP"
            mkdir -p "$PREFIX/bin"
            install -m755 "$TMP/$cli/plugged" "$PREFIX/bin/plugged"
            say "The plugged command $VERSION is installed: $PREFIX/bin/plugged. Try: plugged tui"
            case ":$PATH:" in
                *":$PREFIX/bin:"*) ;;
                *) say "Add $PREFIX/bin to your PATH to use it from anywhere." ;;
            esac
            exit 0
        fi
        name="Plugged_${VERSION}_${ARCH}"
        say "Downloading Plugged $VERSION for Linux $ARCH..."
        curl -fSL --progress-bar "$BASE/$name.tar.gz" -o "$TMP/$name.tar.gz"
        verify "$TMP/$name.tar.gz"
        tar -xzf "$TMP/$name.tar.gz" -C "$TMP"
        d="$TMP/$name"
        install -Dm755 "$d/plugged" "$PREFIX/bin/plugged"
        mkdir -p "$PREFIX/share/applications"
        sed "s|^Exec=plugged|Exec=$PREFIX/bin/plugged|" "$d/share/applications/$ID.desktop" \
            >"$PREFIX/share/applications/$ID.desktop"
        mkdir -p "$PREFIX/share"
        cp -R "$d/share/icons" "$PREFIX/share/"
        command -v update-desktop-database >/dev/null 2>&1 &&
            update-desktop-database "$PREFIX/share/applications" 2>/dev/null || true
        command -v gtk-update-icon-cache >/dev/null 2>&1 &&
            gtk-update-icon-cache -q "$PREFIX/share/icons/hicolor" 2>/dev/null || true
        say "Plugged $VERSION is installed: $PREFIX/bin/plugged, and Plugged in your applications menu."
        if ! "$PREFIX/bin/plugged" --version >/dev/null 2>&1; then
            say "It can't start yet: a library is missing. Install your distribution's libxkbcommon-x11"
            say "and Vulkan driver packages (see README.md), or use: --cli for the command only."
        fi
        ;;
    Darwin)
        need hdiutil
        name="Plugged_${VERSION}_${ARCH}.dmg"
        say "Downloading Plugged $VERSION for macOS ($ARCH)..."
        curl -fSL --progress-bar "$BASE/$name" -o "$TMP/$name"
        verify "$TMP/$name"
        mnt="$TMP/mnt"
        mkdir -p "$mnt"
        hdiutil attach -nobrowse -readonly -quiet -mountpoint "$mnt" "$TMP/$name"
        mkdir -p "$HOME/Applications"
        rm -rf "$HOME/Applications/Plugged.app"
        cp -R "$mnt/Plugged.app" "$HOME/Applications/"
        hdiutil detach -quiet "$mnt" || true
        # The app is ad-hoc signed, not notarised: take off the download's
        # quarantine flag only (the same as the Homebrew cask does).
        xattr -dr com.apple.quarantine "$HOME/Applications/Plugged.app" 2>/dev/null || true
        mkdir -p "$PREFIX/bin"
        ln -sf "$HOME/Applications/Plugged.app/Contents/MacOS/plugged" "$PREFIX/bin/plugged"
        say "Plugged $VERSION is in ~/Applications, and the plugged command in $PREFIX/bin."
        ;;
    *)
        die "no ready-made Plugged for $OS; try --from-source"
        ;;
esac

case ":$PATH:" in
    *":$PREFIX/bin:"*) ;;
    *) say "Add $PREFIX/bin to your PATH to use the plugged command in a terminal." ;;
esac
