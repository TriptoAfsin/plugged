<p align="center">
  <img src="assets/brand/png/plugged-256.png" width="128" height="128" alt="Plugged app icon">
</p>

<h1 align="center">Plugged</h1>

<p align="center">
  <a href="https://github.com/TriptoAfsin/plugged/releases/latest"><img src="https://badgen.net/github/tag/TriptoAfsin/plugged?label=release" alt="Latest release"></a>
  <a href="https://github.com/TriptoAfsin/plugged/releases"><img src="https://badgen.net/github/assets-dl/TriptoAfsin/plugged?label=latest%20release%20downloads" alt="Downloads of the latest release"></a>
  <a href="LICENSE"><img src="https://badgen.net/badge/licence/AGPL-3.0/blue" alt="Licence: AGPL-3.0"></a>
  <img src="https://badgen.net/badge/platforms/Windows%20%7C%20macOS%20%7C%20Linux/blue" alt="Windows, macOS and Linux">
  <img src="https://badgen.net/badge/built%20with/Rust%20%2B%20GPUI/orange" alt="Built with Rust and GPUI">
</p>

<p align="center"><b>See what's plugged into your computer, how it's connected, and whether it runs at full speed.</b><br>
A small, fast, native hardware inspector for Windows, macOS and Linux, written in Rust with GPUI.</p>

<p align="center">
  <a href="https://apps.microsoft.com/detail/9P38FWN441Z7"><img src="https://get.microsoft.com/images/en-us%20dark.svg" width="200" alt="Download Plugged from the Microsoft Store"></a>
</p>

<p align="center">
  <img src="docs/screenshots/main-dark-cards.png" width="900" alt="Plugged main window in the dark theme: KPI tiles, filter chips, port cards with lane bars, and the detail panel for a sound card with a Windows problem code">
</p>

> [!NOTE]
> **Early days.** Device reading works on Windows, macOS and Linux; Windows has the most detail so far. The screenshots are of the real app on a Windows desktop. The plan is in [SPECIFICATION.md](SPECIFICATION.md) and the look in [DESIGN.md](DESIGN.md).

## Why

Device Manager lists your hardware but never tells you that your 10 Gbps SSD is stuck at 5 Gbps because of the port it's in, that your NVMe drive sits in a PCIe 3.0 slot, or that your external drive keeps dropping out. Plugged puts every device next to the link it's actually using, and says in one plain sentence what's wrong and what to try.

## What it shows

- **Memory**: each RAM stick with its size, DDR type, slot and channel, part number, and the speed it runs at against what it's rated for (MT/s and memory clock), plus slots used and peak bandwidth. Memory left at its DDR generation's base speed gets a note about XMP and EXPO.
- **Every device, grouped by connection or by kind**: USB, PCIe, NVMe and SATA storage, Bluetooth, displays, audio. Mice, keyboards, controllers, monitors, speakers, headsets, webcams and printers included. Virtual and software devices are hidden unless you ask for them.
- **Running at vs capable of** for every link: USB 1.1 to USB4, PCIe generation and lane width, SATA, display refresh rates (a monitor left at 60 Hz that can do 144 is flagged), Bluetooth codec and battery where the system reports them. Links that slow down on purpose when idle (graphics cards, Wi-Fi) get a note, not a warning.
- **A KPI strip** at the top: devices, how many run at full speed, slow links, dropouts, missing drivers. Click one to see the issues behind it.
- **Drive dropouts**: drives that disconnect and come back on their own, counted with times.
- **Bottlenecks explained**: which part limits the speed (port, hub, slot or device), in one sentence.
- **Free ports**: the USB ports, PCIe and M.2 slots and SATA ports with nothing plugged in, as a card and as a filter (Filter › Free ports).
- **Search online** for any device, by model and hardware ID (never your drive labels or serials), on Google, DuckDuckGo, Bing or a hardware-ID site.
- **Scan for hardware changes** (F5), plus live updates whenever something is plugged in or removed.
- **Board view**: which devices get PCIe lanes from the CPU and which share the chipset's link, the board's PCIe and M.2 slots, and whether each device is on the back panel, the front panel or the board itself, with an optional drawing of the board.
- **Network links**: each wired and Wi-Fi adapter's negotiated speed, duplex and error counters, and Wi-Fi channel, band, standard and signal. A gigabit adapter stuck at 100 Mbps, a half-duplex link or errors piling up become issues with what to check (the cable, the switch port).
- **Drive health**: what each drive says about itself (Healthy, Warning, Failing), with temperature, wear and hours of use where the system shows them.
- **Log**: every connect, disconnect, dropout, speed change and scan for the last 30 days.
- **Leftovers** (Windows): devices Windows remembers that aren't connected, paired Bluetooth devices that aren't connected, and old driver packages, each marked safe, careful or leave alone, with the command to remove it yourself.
- **Fleet**: many computers in one view through a shared folder, worst first. No server, no account.
- **Safe eject** for drives, **notifications** for dropouts and new problems, **rename** devices, **export** a Markdown, JSON or CSV report, and a find box that understands `bus:usb is:slow speed:<5g`.
- **The `plugged` command**: the same data in a terminal, for scripts, cron and headless machines, with an interactive screen (`plugged tui`).
- **Tray icon** with a dot while there are problems. Click it to open the window; right-click for a menu with the issues, recently connected devices, Safe eject, Scan, Settings and the MCP server's status.
- **Live stats in the taskbar** (Windows, off until you turn it on): network, CPU, memory, disk, an NVIDIA card, Bluetooth batteries, free space and ping beside the clock, from 20 presets or your own mix. CPU temperature too, with Plugged's own sensor if you add it, or from HWiNFO. It can run without the rest of Plugged, hides behind full-screen games and reads nothing while hidden.
- **For AI agents**: `plugged mcp`, a read-only MCP server you turn on in Settings › AI agents, and a skill file for agents that use a shell.
- **Command palette** (Ctrl+K), a **tree view** of controller › port › device, **Back and Forward** (Alt+← and Alt+→, or the mouse's side buttons), six **accent colours**, and **Settings** (Ctrl+,). Press `?` for every shortcut.

<table>
  <tr>
    <td><img src="docs/screenshots/main-light-cards.png" alt="Main window, light theme, cards view"></td>
    <td><img src="docs/screenshots/main-dark-table.png" alt="Main window, dark theme, table view: running speed against rated speed for every device"></td>
  </tr>
  <tr>
    <td align="center">Cards, light</td>
    <td align="center">Table, dark</td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/main-light-table.png" alt="Main window, light theme, table view"></td>
    <td><img src="docs/screenshots/main-dark-issues.png" alt="Main window, dark theme, Issues tab listing a problem code and four NVMe drives and a Wi-Fi card on narrow PCIe links"></td>
  </tr>
  <tr>
    <td align="center">Table, light</td>
    <td align="center">Issues, dark</td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/board-dark-lanes.png" alt="Board view, dark theme, lane map: the CPU's lanes to the graphics card and two NVMe drives, and six devices sharing the chipset's PCIe 4.0 x4 link"></td>
    <td><img src="docs/screenshots/board-dark-placement.png" alt="Board view, dark theme, placement: devices on the back panel, the front panel and on the board"></td>
  </tr>
  <tr>
    <td align="center">Board: lane map</td>
    <td align="center">Board: placement</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/board-light-drawing.png" alt="Board view, light theme, drawing of the board with the back panel, CPU, memory, PCIe and M.2 slots, SATA and the chipset"></td>
  </tr>
  <tr>
    <td colspan="2" align="center">Board: drawing, light</td>
  </tr>
</table>

<p align="center">
  <img src="docs/screenshots/tray-menu.png" width="420" alt="Tray menu, opened with a right-click on Plugged's tray icon: the device count, four issues with coloured dots, recently connected earbuds, Turn on MCP server, Open Plugged, Scan for hardware changes, Settings and Quit">
</p>
<p align="center"><i>Tray menu (right-click the tray icon)</i></p>

<p align="center">
  <img src="docs/screenshots/live-stats.png" width="900" alt="Live stats in the Windows taskbar: the Classic preset with its details above it, and eight more of the 20 presets: Colour Values, Meters, Columns, Colour Columns, Quiet, Just Bars, Network, and Classic + Bluetooth">
</p>
<p align="center"><i>Live stats in the taskbar (Windows): nine of the 20 presets</i></p>

## Safe by design

Plugged **only reads**. It never installs, updates or disables drivers, never changes power, USB or PCIe settings, never resets ports or devices, and never writes to a disk. Drive health is read with read-only queries. The one action it can take is **Safe eject**, through your operating system's own eject, the same as the system tray. Anything riskier opens Device Manager (or its macOS and Linux equivalents) so you do it there on purpose. One optional part is different: to show the **CPU temperature on Windows**, you can add Plugged's sensor, a small service with the PawnIO driver (signed by Microsoft). It asks first, needs administrator rights once, only reads that temperature, and isn't in the Microsoft Store version. Details: [SPECIFICATION.md §3](SPECIFICATION.md#3-safety-plugged-never-harms-the-computer).

## Features

| | |
|---|---|
| **Done** (Windows, macOS, Linux) | Inventory, motherboard, CPU and BIOS details, running vs capable speeds, display refresh rate check, speed notes, cards, table and Board views (PCIe lane map), KPI strip and Issues, drive dropouts, bottleneck explainer, Free ports, Search online, Scan and live updates, event log, Safe eject, network link speed, duplex, errors and Wi-Fi, drive health, notifications, Leftovers (Windows), Fleet, device names, raw properties, USB power draw, filter syntax, Markdown/JSON/CSV export, the `plugged` command, dark and light themes, update check, installers for every system plus Homebrew, Scoop, Flatpak and a portable build, tray icon and menu, Settings, accent colours, command palette, tree view, Back and Forward, MCP server and agent skill, best free port, device history, start at sign-in, density |
| **In progress** | Exact USB top speeds on macOS |
| **Next** | Display resolution and bit depth over the link, live throughput, USB-C charging and cable details where the system exposes them |

The full list, with what "done" means for each feature and per-system support, is in [SPECIFICATION.md §5](SPECIFICATION.md#5-features).

## Fast and light

Event-driven, no polling, no web view, no background service (unless you add the temperature sensor). Measured on Windows (details in [docs/perf.md](docs/perf.md)): about 0 % CPU when idle, window open or minimised, and 75 to 120 MB of memory with the window open, most of it the graphics driver.

## Install

> [!IMPORTANT]
> **Plugged is not malware.** Windows Defender, SmartScreen, macOS or another antivirus may warn about or block the download. For files from our [Releases page](https://github.com/TriptoAfsin/plugged/releases), that is a false positive: they aren't code-signed yet, and security tools often distrust new, unsigned apps.
>
> Plugged is open source, and its downloads are built from this repository's code by GitHub Actions. To be sure you have the real file, compare its SHA-256 with `SHA256SUMS.txt` in the same release. [Why aren't the downloads signed?](#why-arent-the-downloads-signed)

Downloads are on the [releases page](https://github.com/TriptoAfsin/plugged/releases/latest). On Windows you can also get it from the [Microsoft Store](https://apps.microsoft.com/detail/9P38FWN441Z7): the Store build is signed and updates itself.

| System | Download |
|---|---|
| Windows 10/11 | `Plugged_<v>_x64_setup.exe` (installs to Program Files for all users; asks for administrator rights once, to install; it tells you if an earlier copy is still in AppData) or the portable `.zip` (no install, no admin) |
| macOS 13+ | `Plugged_<v>_aarch64.dmg` (Apple silicon) or `Plugged_<v>_x86_64.dmg` (Intel) |
| Linux | `.deb` (Debian, Ubuntu), `.rpm` (Fedora, openSUSE), `.AppImage`, `.flatpak` or `.tar.gz` (x86_64; aarch64 except the Flatpak) |

Or with a package manager:

```bash
# macOS (Homebrew)
brew install --cask triptoafsin/tap/plugged
```

```powershell
# Windows (Scoop): installs for your account, no administrator prompt
scoop bucket add triptoafsin https://github.com/TriptoAfsin/scoop-bucket
scoop install triptoafsin/plugged
```

Both put the `plugged` command on your PATH and pick up new releases within the hour (`brew upgrade`, `scoop update plugged`). The Homebrew cask removes macOS's quarantine flag after installing (see below), so Plugged opens straight away.

Plugged reads devices on **Windows**, **macOS** and **Linux**. A few things are Windows-only for now: Windows problem codes and free USB ports. On Linux, memory modules need root (`sudo plugged list`); otherwise Plugged shows the total.

**One-line install.** These fetch the right download for your system from GitHub releases, check it against the release's SHA-256 checksums and install it for your account:

```bash
# Linux and macOS: the app, and the plugged command in ~/.local/bin
curl -fsSL https://plugged.t21.dev/install.sh | sh
# Options: a version, a place, build from source, the command only, or remove
curl -fsSL https://plugged.t21.dev/install.sh | sh -s -- --version 0.5.0 --prefix ~/.local
curl -fsSL https://plugged.t21.dev/install.sh | sh -s -- --from-source
curl -fsSL https://plugged.t21.dev/install.sh | sh -s -- --cli
curl -fsSL https://plugged.t21.dev/install.sh | sh -s -- --uninstall
```

```powershell
# Windows: the portable build, for your account, no administrator prompt
irm https://plugged.t21.dev/install.ps1 | iex
# With options
& ([scriptblock]::Create((irm https://plugged.t21.dev/install.ps1))) -Version 0.5.0
& ([scriptblock]::Create((irm https://plugged.t21.dev/install.ps1))) -Uninstall
```

The scripts are [tools/install.sh](tools/install.sh) and [tools/install.ps1](tools/install.ps1); read them first if you like.

**Unsigned builds.** The downloads aren't code-signed yet. Every release lists the SHA-256 checksum of each file.

On Windows, SmartScreen may say "Windows protected your PC": choose More info, then Run anyway.

On macOS, the first launch may say Plugged "is damaged and can't be opened" or "cannot be verified". It isn't damaged: macOS says this about any app that isn't signed and notarised. After dragging Plugged to Applications, either:

- run this once in Terminal, then open Plugged as usual (it removes only the quarantine flag macOS puts on downloads):

  ```bash
  xattr -dr com.apple.quarantine /Applications/Plugged.app
  ```

- or, on macOS 15 (Sequoia) and later: try to open Plugged once, then go to System Settings › Privacy & Security, scroll to Security and click Open Anyway.
- or, on macOS 14 and earlier: right-click Plugged in Applications and choose Open, then Open again.

**Flatpak.** Install the bundle with `flatpak install --user Plugged_*_x86_64.flatpak`; Flatpak fetches the Freedesktop runtime from [Flathub](https://flathub.org/setup).

**AppImage.** `chmod +x Plugged_*.AppImage` and run it. The `.tar.gz` installs for your user with `./install.sh` (and `./install.sh --remove` takes it away).

## Build from source

For tinkerers, homelabs, other Linux distributions and CPUs the downloads don't cover (RISC-V, 32-bit ARM, PowerPC), or older systems. Plugged is plain Rust: one `cargo build`.

### The short way

```bash
git clone https://github.com/TriptoAfsin/plugged
cd plugged
tools/install_from_source.sh          # the app and the plugged command, into ~/.local
tools/install_from_source.sh --cli    # only the plugged command
tools/install_from_source.sh --remove # take it away
PREFIX=/usr/local sudo -E tools/install_from_source.sh   # for everyone
```

The script checks for the libraries below, builds a release, and installs the command, the menu entry, the icons and the AppStream file. It needs root only if `PREFIX` does. The one-line installer does the same with `--from-source` or `--cli`.

### What you need

1. **Rust** (stable, 1.95 or newer) from [rustup.rs](https://rustup.rs). `rust-toolchain.toml` picks the right version for you.
2. **A C compiler and `pkg-config`** (some dependencies have C parts).
3. **Linux only, for the window:** the development files for keyboard handling, X11/Wayland, fonts and sound, and a **Vulkan** driver to run it (Mesa's `radv` or `anv`, `lavapipe` for software rendering, or NVIDIA's own driver). The command alone (`--cli`) needs none of these, and no GPU.

| System | Packages |
|---|---|
| Debian, Ubuntu, Mint, Pop!_OS | `sudo apt install build-essential pkg-config libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libvulkan-dev libx11-xcb-dev libxcb1-dev libxcb-xkb-dev libfontconfig1-dev libfreetype-dev libasound2-dev libzstd-dev mesa-vulkan-drivers` |
| Fedora, RHEL, Rocky, Alma | `sudo dnf install gcc pkgconf-pkg-config libxkbcommon-devel libxkbcommon-x11-devel wayland-devel vulkan-loader-devel libxcb-devel fontconfig-devel freetype-devel alsa-lib-devel libzstd-devel mesa-vulkan-drivers` |
| Arch, Manjaro, EndeavourOS | `sudo pacman -S --needed base-devel pkgconf libxkbcommon libxkbcommon-x11 wayland vulkan-icd-loader libxcb fontconfig freetype2 alsa-lib zstd` (and your GPU's `vulkan-*` driver) |
| openSUSE | `sudo zypper install gcc pkg-config libxkbcommon-devel libxkbcommon-x11-devel wayland-devel vulkan-devel libxcb-devel fontconfig-devel freetype2-devel alsa-devel libzstd-devel` |
| Alpine, or any box without a desktop | `apk add build-base` (or your system's compiler), then `tools/install_from_source.sh --cli` |
| macOS 13+ | `xcode-select --install` |
| Windows 10/11 | [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with "Desktop development with C++" |

### By hand

```bash
cargo build --release --locked -p plugged       # the app (on macOS and Linux also the command)
cargo build --release --locked -p plugged-cli   # the command alone: no GUI, no GPU
./target/release/plugged                        # open the window
./target/release/plugged-cli summary            # or: list, ports, issues, report --json
```

On Windows the app is `target\release\plugged.exe` and the console command `target\release\plugged-cli.exe`. `python tools/package.py <version>` makes the same installers, zips, disk images and Linux packages as the releases, on the system it runs on.

### On a headless box or a server

```bash
curl -fsSL https://plugged.t21.dev/install.sh | sh -s -- --cli
plugged tui                     # devices, issues and ports in an interactive screen; ? lists the keys
```

On Linux (x86_64 and aarch64) that downloads one file that needs no desktop, GPU or library, so it also works on Alpine and over SSH. The ready-made file, `plugged tui` and `plugged watch` come with the version after 0.9.9; until then `--cli` builds from source, which needs Rust.

The command reads the same data as the app and suits scripts, cron and monitoring:

```bash
plugged summary                 # devices, links at full speed, issues
plugged issues                  # exit code 1 when there are any
plugged watch                   # a line whenever a device comes, goes or changes speed
plugged report --json > "$(hostname).json"
sudo plugged list               # Linux: memory module details need root
plugged list bus:usb is:slow    # filters: plugged help filter
plugged device "Samsung T7" --json   # one device in full
plugged ports                   # ports and slots, and what's in them
plugged leftovers               # Windows: remembered devices, pairings and drivers
plugged help                    # every command; plugged help <command> for one
```

Every command takes `--json`, with stable fields (`plugged help json`).

### For AI agents (MCP)

`plugged mcp` is a read-only Model Context Protocol server, so an AI app can ask what's connected, what's slow and why. It's off until you turn it on in Plugged's Settings › AI agents. Then:

```bash
claude mcp add plugged -- plugged mcp
```

or in a client's config: `{ "mcpServers": { "plugged": { "command": "plugged", "args": ["mcp"] } } }`. Agents that use a shell can read `plugged agents` (also [docs/agents.md](docs/agents.md)) to learn the command, or load it as a skill: `plugged skill > ~/.claude/skills/plugged/SKILL.md` (also [docs/skill/SKILL.md](docs/skill/SKILL.md)). OS device IDs, which can hold serial numbers, stay out of agent output unless asked for with `--ids`.

### Many computers in one view (Fleet)

Plugged has no server. Point every computer at one folder they all reach (an SMB share, an NFS mount, a Syncthing folder) and each writes its report there:

```bash
# Linux and macOS, hourly from cron
0 * * * * plugged report --json --to /mnt/homelab/plugged
```

```powershell
# Windows, hourly with Task Scheduler
schtasks /create /tn "Plugged report" /sc hourly /tr "plugged report --json --to \\nas\homelab\plugged"
```

Then open the **Fleet** tab on any computer with the app, choose the same folder, and every machine is listed worst first: its problems and warnings (slow links, half-duplex or erroring network links, missing drivers, dropouts) and how old its report is. A computer running the app can also tick "Put this computer's report here" instead of a scheduled task.

If something doesn't build or run on your system, [open an issue](https://github.com/TriptoAfsin/plugged/issues/new) with the distribution, its version, `uname -m` and the error.

## Privacy

No telemetry, no accounts, nothing uploaded. Plugged goes online for the daily update check (turn it off in Settings › Updates; it sends nothing about you or your devices), for the ping in live stats if you add it, to download the temperature sensor's driver if you add that, and when you click Search online or a link, and searches never include serial numbers, drive labels or user names. Details in the [Privacy Policy](PRIVACY.md); terms of use in [TERMS.md](TERMS.md).

## For contributors

- [SPECIFICATION.md](SPECIFICATION.md): what Plugged does and where the data comes from on each system.
- [DESIGN.md](DESIGN.md): colours, type, density, icons and components.
- [AGENTS.md](AGENTS.md): rules for people and coding agents, starting with "never harm the computer".
- Mockups: `docs/mockups/`. Regenerate the screenshots and icon PNGs with `bash tools/screenshots.sh` (needs Chrome or Edge).

### Translating the app

The app comes in English, العربية, বাংলা, Deutsch, Español, Français, हिन्दी, Italiano, 日本語, Português (Brasil), اردو, Українська, Tiếng Việt, 简体中文 and 繁體中文. Choose one in **Settings › Appearance › Language**, or **System** to follow your computer; changes take effect immediately. The Brazilian Portuguese translation and the localisation itself are by [Alan Hoffmeister](https://github.com/alanhoff); the other languages are first translations, so corrections from native speakers are welcome. **System** follows the preferred UI languages on [Windows](https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-getuserpreferreduilanguages) and [macOS](https://developer.apple.com/documentation/corefoundation/cflocalecopypreferredlanguages%28%29). On Linux it uses the [GNU message locale](https://www.gnu.org/software/gettext/manual/html_node/The-LANGUAGE-variable.html): `LANGUAGE` in order, otherwise `LC_ALL`, `LC_MESSAGES` or `LANG`. The C and POSIX locales use English. If nothing matches, Plugged uses English. The command, MCP, filter keys and machine-readable field names don't change.

To add a language, translate [en.ftl](crates/plugged-core/locales/en.ftl) into a sibling file named for its language tag, then add it to `CATALOGS` in [i18n.rs](crates/plugged-core/src/i18n.rs). Use the language's own name for `language-name`. Keep message IDs, named variables, commands and filter examples intact; `python tools/check_locales.py` finds what's missing or doesn't match. Issue titles start with `{ $device }` so copying one can replace a personal name with the model.

Use `tr("id")` for plain labels and `msg!("id", count = n)` for messages with arguments. Run `cargo test -p plugged-core i18n` to check the catalogs and UI call sites on all platforms.

## Why aren't the downloads signed?

Code signing costs money every year: Apple charges $99 a year, and Windows certificates usually cost more. Plugged is free, so the downloads on GitHub aren't signed yet. If you'd rather be careful:

- **Windows:** get it from the [Microsoft Store](https://apps.microsoft.com/detail/9P38FWN441Z7). Microsoft signs the Store build and keeps it up to date.
- **Any download:** check it against the SHA-256 checksums published with each release, or build it from source.

Signed downloads on every platform are the plan. [Supporting the project](#support) helps pay for the certificates.

## Code signing policy

We're applying to the [SignPath Foundation](https://signpath.org) for free signing of the Windows downloads; they aren't signed yet. The [code signing policy](CODE_SIGNING.md) says what will be signed, who approves it and how to report a problem.

## Support

This project is free and open source. If it saves you time, you can support [Team 21](https://t21.dev) on [Patreon](https://www.patreon.com/triptex), monthly or with a [one-time payment](https://www.patreon.com/triptex/posts/support-plugged-179593328). It pays for code signing, app store fees and servers. In Bangladesh? You can support in taka on [SupportKori](https://www.supportkori.com/triptex).

## Licence

Plugged is free software under the [GNU Affero General Public License v3.0 or later](LICENSE). Third-party notices are in [NOTICE](NOTICE). See also the [Terms of Use](TERMS.md) and the [Privacy Policy](PRIVACY.md).

Inspired by [WhatCable](https://www.whatcable.uk/) for macOS and by Windows Device Manager. Not affiliated with either.
