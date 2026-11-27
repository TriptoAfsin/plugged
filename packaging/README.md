# Packaging

How each download is made. `.github/workflows/release.yml` runs all of it on a `v*` tag; run it by hand (Actions › Release › Run workflow) to get the downloads as workflow artifacts without publishing.

| Download | Made by | From |
|---|---|---|
| Windows installer `Plugged_<v>_x64_setup.exe` | Inno Setup 6 | `windows/plugged.iss` (per-user, no admin prompt; optional `plugged` command on PATH) |
| Windows portable `Plugged_<v>_x64_portable.zip` | `tools/package.py` | `plugged.exe` + `bin/plugged.exe` (the console command) |
| macOS `Plugged_<v>_<arch>.dmg` (aarch64, x86_64) | `tools/package.py` | `macos/Info.plist`, `macos/Plugged.icns`; ad-hoc signed, not notarised |
| Homebrew cask | release.yml `homebrew` job | `homebrew/plugged.rb`, written to `Casks/plugged.rb` in the tap with the version and checksums |
| Linux `.tar.gz`, `.deb`, `.rpm`, `.AppImage` (x86_64, aarch64) | `tools/package.py` | `linux/*.desktop`, `linux/*.metainfo.xml`, `linux/icons/hicolor/` |
| Flatpak `Plugged_<v>_x86_64.flatpak` | flatpak-builder, offline | `flatpak/io.github.TriptoAfsin.Plugged.yml`; `flatpak/generate-sources.sh` lists every crate |

The app ID everywhere is `io.github.TriptoAfsin.Plugged` (Wayland app_id, Flatpak, AppStream, macOS bundle, Windows AppUserModelID).

## Icons

All platform icons come from `assets/brand/`: `bash tools/screenshots.sh` renders the PNGs, then `python tools/make_brand.py` writes `windows/plugged.ico`, `macos/Plugged.icns` and `linux/icons/hicolor/`. Edit the scripts, not the files.

## Command line

- Windows: the windowed `plugged.exe` can't print to a terminal, so the console `plugged-cli.exe` ships as `bin\plugged.exe`. The installer's "Add the plugged command to the terminal" task puts `{app}\bin` on the user PATH, and the uninstaller removes exactly that entry.
- macOS and Linux: the app binary runs the commands itself when its first argument is one (`plugged list`). The Linux packages install it as `/usr/bin/plugged`; the Homebrew cask links `plugged` onto PATH; with the Flatpak it's `flatpak run io.github.TriptoAfsin.Plugged list`.

## Homebrew tap

The cask lives in a tap repository, `TriptoAfsin/homebrew-tap` by default (set the repository variable `HOMEBREW_TAP` to use another). The `homebrew` job needs a secret `HOMEBREW_TAP_TOKEN` that can push to the tap (a fine-grained token with Contents: read and write on that one repository). Without it, the job warns and skips. Users then install with:

```sh
brew install --cask triptoafsin/tap/plugged
```

## Building locally

```sh
python tools/build_release.py          # release build (static C runtime on Windows)
python tools/package.py 0.2.0          # the downloads for this system, in dist/
```

Linux needs `dpkg-deb` for the `.deb`, `rpmbuild` for the `.rpm` and `appimagetool` for the AppImage; each is skipped with a note when missing.
