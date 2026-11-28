<p align="center">
  <img src="assets/brand/png/plugged-256.png" width="128" height="128" alt="Plugged app icon">
</p>

<h1 align="center">Plugged</h1>

<p align="center">
  <a href="https://github.com/TriptoAfsin/plugged/releases/latest"><img src="https://img.shields.io/github/v/release/TriptoAfsin/plugged?label=release" alt="Latest release"></a>
  <a href="https://github.com/TriptoAfsin/plugged/releases"><img src="https://img.shields.io/github/downloads/TriptoAfsin/plugged/total" alt="Downloads"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/TriptoAfsin/plugged" alt="Licence: AGPL-3.0"></a>
  <img src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-informational" alt="Windows, macOS and Linux">
  <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20GPUI-orange" alt="Built with Rust and GPUI">
</p>

<p align="center"><b>See what's plugged into your computer, how it's connected, and whether it runs at full speed.</b><br>
A small, fast, native hardware inspector for Windows, macOS and Linux, written in Rust with GPUI.</p>

<p align="center">
  <img src="docs/screenshots/main-dark-cards.png" width="900" alt="Plugged main window in the dark theme: KPI tiles, filter chips, port cards with lane bars, and the detail panel for a sound card with a Windows problem code">
</p>

> [!NOTE]
> **Early days.** Device reading works on Windows, macOS and Linux; Windows has the most detail so far. The screenshots are of the real app on a Windows desktop; the tray popover below is still a mockup. The plan is in [SPECIFICATION.md](SPECIFICATION.md) and the look in [DESIGN.md](DESIGN.md).

## Why

Device Manager lists your hardware but never tells you that your 10 Gbps SSD is stuck at 5 Gbps because of the port it's in, that your NVMe drive sits in a PCIe 3.0 slot, or that your external drive keeps dropping out. Plugged puts every device next to the link it's actually using, and says in one plain sentence what's wrong and what to try.

## What it shows

- **Memory**: each RAM stick with its size, DDR type, slot and channel, part number, and the speed it runs at against what it's rated for (MT/s and memory clock), plus slots used and peak bandwidth.
- **Every device, grouped by connection or by kind**: USB, PCIe, NVMe and SATA storage, Bluetooth, displays, audio. Mice, keyboards, controllers, monitors, speakers, headsets, webcams and printers included. Virtual and software devices are hidden unless you ask for them.
- **Running at vs capable of** for every link: USB 1.1 to USB4, PCIe generation and lane width, SATA, display modes, Bluetooth codec and battery where the system reports them.
- **A KPI strip** at the top: devices, how many run at full speed, slow links, dropouts, missing drivers. Click one to see the issues behind it.
- **Drive dropouts**: drives that disconnect and come back on their own, counted with times.
- **Bottlenecks explained**: which part limits the speed (port, hub, slot or device) and which free port would do better.
- **Search online** for any device, by model and hardware ID (never your drive labels or serials), on Google, DuckDuckGo, Bing or a hardware-ID site.
- **Scan for hardware changes** (F5), plus live updates whenever something is plugged in or removed.
- **Board view**: which devices get PCIe lanes from the CPU and which share the chipset's link, the board's PCIe and M.2 slots, and whether each device is on the back panel, the front panel or the board itself, with an optional drawing of the board.
- **Tray popover** with issues and recently connected devices (planned).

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

<p align="center"><i>Planned tray popover (mockup):</i></p>

<p align="center">
  <img src="docs/screenshots/tray-dark.png" width="360" alt="Tray popover, dark theme">
  <img src="docs/screenshots/tray-light.png" width="360" alt="Tray popover, light theme">
</p>

## Safe by design

Plugged **only reads**. It never installs, updates or disables drivers, never changes power, USB or PCIe settings, never resets ports or devices, and never writes to a disk. Drive health is read with read-only queries. The one action it can take is **Safe eject**, through your operating system's own eject, the same as the system tray. Anything riskier opens Device Manager (or its macOS and Linux equivalents) so you do it there on purpose. Details: [SPECIFICATION.md §3](SPECIFICATION.md#3-safety-plugged-never-harms-the-computer).

## Planned features

| | |
|---|---|
| **First release (Windows)** | Inventory, running vs capable speeds, cards and table views, KPI strip and Issues, drive dropouts, bottleneck explainer, tray popover, Search online, Scan, event log, notifications, Safe eject, offline vendor and product names, driver details, Markdown/JSON/CSV report, dark and light themes, portable build, auto-update |
| **Next** | Best free port, PCIe lane map, USB power budget, display link check, live throughput, drive health (SMART), device and port names, device history, `plugged` CLI, command palette, filter syntax (`bus:usb speed:<5gbps`), topology tree view, raw properties, accent colour, translations |
| **Then** | macOS and Linux at the same level, USB-C charging and cable details where the system exposes them |

The full list, with what "done" means for each feature and per-system support, is in [SPECIFICATION.md §5](SPECIFICATION.md#5-features).

## Fast and light

Event-driven, no polling, no web view, no background service. Targets: under 400 ms to open, 0 % CPU when idle, under 40 MB of memory with the window open.

## Install

Downloads are on the [releases page](https://github.com/TriptoAfsin/plugged/releases/latest). A Microsoft Store version is on its way: it will be signed and update itself.

| System | Download |
|---|---|
| Windows 10/11 | `Plugged_<v>_x64_setup.exe` (installs to Program Files for all users; asks for administrator rights once, to install; an earlier copy in AppData is moved over automatically) or the portable `.zip` (no install, no admin) |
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

Plugged reads devices on **Windows**, **macOS** and **Linux**. A few things are Windows-only for now: Bluetooth devices (macOS and Linux list the radio, not what's paired), Windows problem codes, and free-port listing. On Linux, memory modules need root (`sudo plugged list`); otherwise Plugged shows the total.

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

## Privacy

No telemetry, no accounts, nothing uploaded. Plugged only goes online when you click Search online or a link in the About card, and searches never include serial numbers, drive labels or user names. Details in the [Privacy Policy](PRIVACY.md); terms of use in [TERMS.md](TERMS.md).

## For contributors

- [SPECIFICATION.md](SPECIFICATION.md): what Plugged does and where the data comes from on each system.
- [DESIGN.md](DESIGN.md): colours, type, density, icons and components.
- [AGENTS.md](AGENTS.md): rules for people and coding agents, starting with "never harm the computer".
- Mockups: `docs/mockups/`. Regenerate the screenshots and icon PNGs with `bash tools/screenshots.sh` (needs Chrome or Edge).

## Licence

Plugged is free software under the [GNU Affero General Public License v3.0 or later](LICENSE). Third-party notices are in [NOTICE](NOTICE). See also the [Terms of Use](TERMS.md) and the [Privacy Policy](PRIVACY.md).

Inspired by [WhatCable](https://www.whatcable.uk/) for macOS and by Windows Device Manager. Not affiliated with either.
