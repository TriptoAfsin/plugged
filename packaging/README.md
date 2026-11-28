# Packaging

How each download is made. `.github/workflows/release.yml` runs all of it on a `v*` tag; run it by hand (Actions › Release › Run workflow) to get the downloads as workflow artifacts without publishing.

| Download | Made by | From |
|---|---|---|
| Windows installer `Plugged_<v>_x64_setup.exe` | Inno Setup 6 | `windows/plugged.iss` (all users, Program Files; moves earlier AppData installs over; optional `plugged` command on the system PATH) |
| Windows portable `Plugged_<v>_x64_portable.zip` | `tools/package.py` | `plugged.exe` + `bin/plugged.exe` (the console command) |
| Microsoft Store `Plugged_<v>_x64.msix` (workflow artifact `plugged-msstore`, not a release download) | `tools/package_msix.py` (makepri, makeappx) | `windows/msix/AppxManifest.xml`; tiles drawn from `assets/brand/png/plugged-1024.png`; unsigned, the Store signs it |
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

## Microsoft Store

`tools/package_msix.py` (adapted from Kitab Reader's) lays out `dist/msix/` from the release build, draws the tile and Store icons, writes `resources.pri` with makepri and packs `dist/Plugged_<v>_<arch>.msix` with makeappx (both from the Windows SDK; the icons need Pillow). The manifest's version is the release's with a fourth `.0`, which the Store keeps for itself. The package is unsigned: Partner Center signs it after certification, so it's kept as the Release run's `plugged-msstore` artifact and uploaded by hand. A failure there never holds up the GitHub downloads (`continue-on-error`).

- The Identity `Name`, `Publisher` and `PublisherDisplayName` in `windows/msix/AppxManifest.xml` must match what Partner Center reserved for the product (Product management › Product identity).
- `runFullTrust` is the only capability. Plugged reads devices through CfgMgr32, USB hub "get information" IOCTLs and SMBIOS, all without administrator rights, and never elevates (AGENTS.md §1). Don't add capabilities.
- The `plugged.exe` app execution alias runs `bin\plugged.exe`, so terminals get the `plugged` command from the Store version too.
- The Store version must not check GitHub for updates (F60): the Store installs them.
- The Partner Center submission (listing text, age rating, certification notes, logos) is in [`store/`](store/README.md); `python tools/store_images.py` makes its logos and screenshots.

```powershell
python tools/build_release.py
python tools/package_msix.py 0.3.0                # dist\Plugged_0.3.0_x64.msix
Add-AppxPackage -Register dist\msix\AppxManifest.xml   # try it unsigned (Developer Mode on)
```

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
