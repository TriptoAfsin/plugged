# Packaging

How each download is made. `.github/workflows/release.yml` runs all of it on a `v*` tag; run it by hand (Actions › Release › Run workflow) to get the downloads as workflow artifacts without publishing.

| Download | Made by | From |
|---|---|---|
| Windows installer `Plugged_<v>_x64_setup.exe` | Inno Setup 6 | `windows/plugged.iss` (all users, Program Files; moves earlier AppData installs over; optional `plugged` command on the system PATH) |
| Windows portable `Plugged_<v>_x64_portable.zip` | `tools/package.py` | `plugged.exe` + `bin/plugged.exe` (the console command) |
| Microsoft Store `Plugged_<v>_x64.msix` (workflow artifact `plugged-msstore`, not a release download) | `tools/package_msix.py` (makepri, makeappx) | `windows/msix/AppxManifest.xml`; tiles drawn from `assets/brand/png/plugged-1024.png`; unsigned, the Store signs it |
| macOS `Plugged_<v>_<arch>.dmg` (aarch64, x86_64) | `tools/package.py` | `macos/Info.plist`, `macos/Plugged.icns`; ad-hoc signed, not notarised |
| Homebrew cask | the tap's Update workflow | `homebrew/plugged.rb`, written to `Casks/plugged.rb` in `TriptoAfsin/homebrew-tap` with the version and checksums |
| Scoop manifest | the bucket's Update workflow | `scoop/plugged.json` (the portable zip), written to `bucket/plugged.json` in `TriptoAfsin/scoop-bucket` with the version, URL and checksum |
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

## Homebrew and Scoop

The cask lives in [`TriptoAfsin/homebrew-tap`](https://github.com/TriptoAfsin/homebrew-tap) and the Scoop manifest in [`TriptoAfsin/scoop-bucket`](https://github.com/TriptoAfsin/scoop-bucket). Each repo has an Update workflow that runs hourly:

1. read the latest release's `SHA256SUMS.txt` and the template here on `main` (`homebrew/plugged.rb`, `scoop/plugged.json`), and fill in the version, URLs and checksums;
2. if that differs from what the repo has, install it on real runners (Homebrew on Apple silicon and Intel; Scoop on Windows) and check that the `plugged` command reports the new version, the app starts and it uninstalls cleanly. Homebrew also checks that no `com.apple.quarantine` flag is left and the ad-hoc signature still verifies; Scoop checks the Start menu shortcut;
3. commit only if every check passed.

So template changes reach users without a release, and a broken cask or manifest never ships. Edit the templates here, never the copies in the tap or bucket. No secrets are needed. Optionally, a secret `PACKAGES_TOKEN` (a fine-grained token with Actions: read and write on both repos) lets release.yml's `package-managers` job start both runs as soon as a release is published, instead of within the hour.

Users install with:

```sh
brew install --cask triptoafsin/tap/plugged
scoop bucket add triptoafsin https://github.com/TriptoAfsin/scoop-bucket; scoop install triptoafsin/plugged
```

On macOS, only `com.apple.quarantine` is removed (`xattr -dr`), never every attribute: the app stays ad-hoc signed and `tools/package.py` verifies that signature at build time.

## Building locally

```sh
python tools/build_release.py          # release build (static C runtime on Windows)
python tools/package.py 0.2.0          # the downloads for this system, in dist/
```

Linux needs `dpkg-deb` for the `.deb`, `rpmbuild` for the `.rpm` and `appimagetool` for the AppImage; each is skipped with a note when missing.
