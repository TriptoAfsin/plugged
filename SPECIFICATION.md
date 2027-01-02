# Plugged specification

What Plugged does, how it gets its data on each system, and what "done" means for each feature. Design rules live in [DESIGN.md](DESIGN.md); rules for people and agents working on the code live in [AGENTS.md](AGENTS.md).

Status: draft 1, 2026-11-27. The feature list below is the one picked on the feature checklist. Four ideas are deferred (see [Not now](#not-now)).

## 1. What Plugged is

A small, fast desktop app that shows **what is connected to this computer, how it is connected, and whether it runs at the speed it can**. It combines:

- the inventory of Windows Device Manager (every device, grouped), and
- the plain-English verdicts of WhatCable ("this port limits the drive to 5 of 10 Gbps").

Plugged is a **viewer**. It reads. It never changes the system (section 3).

### Who it's for

- People who plug in an SSD and wonder why copies are slow.
- People whose drive or headset keeps disconnecting.
- Builders checking that the GPU and NVMe drives got all their PCIe lanes.
- Support people who need a quick, shareable report of a machine's hardware.

### Platforms

| System | Minimum | Order |
|---|---|---|
| Windows | 10 22H2, 11 (x64; Arm runs x64) | First |
| macOS | 13 Ventura (Apple silicon and Intel) | Second |
| Linux | glibc 2.35 (Ubuntu 22.04), X11 and Wayland | Third |

## 2. Stack

- **Rust** (2024 edition, stable toolchain), **GPUI** for the UI, as in Kitab.
- Cargo workspace:

| Crate | Job |
|---|---|
| `plugged-core` | The device model (`Device`, `Port`, `Link`, `Issue`, `Event`), issue rules, filter syntax, report export. No OS code, fully unit-tested. |
| `plugged-probe` | One trait, `Probe`, with `probe-windows`, `probe-macos`, `probe-linux` modules behind `cfg(target_os)`. Reads devices and watches for changes. Read-only. |
| `plugged-ids` | Bundled `usb.ids` and `pci.ids` (vendor and product names), compressed, looked up offline. |
| `plugged-theme` | Colour tokens, density, accent maths, the icon set. The only place colours are written. |
| `plugged` | The GPUI app: main window, tray popover, settings. |
| `plugged-cli` | The `plugged` command. Uses `plugged-core` and `plugged-probe`, no GPUI. |
| `plugged-sensor` | Windows, optional (F68): the CPU temperature service and its set-up. |

- No web view, no Electron, no background service, no kernel driver, unless the user adds the temperature sensor (F68).
- Probing runs on a background thread; the UI thread only renders.

### Performance budgets

| Measure | Budget |
|---|---|
| Cold start to first full window | < 400 ms |
| Full scan (Scan button) | < 1 s on a machine with 100 devices |
| Idle CPU, window open, nothing changing | 0 % (event-driven, no polling loops) |
| Idle memory | < 40 MB with the window open, < 15 MB tray-only |
| Live throughput / power metering, when shown | at most one sample per second, stopped when hidden |
| Installed size | < 25 MB |

## 3. Safety: Plugged never harms the computer

This is a hard rule. It overrides every feature below.

Plugged **only reads**. It must never:

- install, update, roll back, disable, enable or uninstall a driver or device;
- write to firmware, the registry, EFI variables, sysfs or IOKit properties;
- change power, USB selective suspend, PCIe ASPM or any other OS setting;
- reset, power-cycle or re-enumerate a port, hub or device;
- write to a disk, or send a disk any command except read-only identify, health (SMART / NVMe log page) and performance queries;
- ask for administrator rights at start. If a read needs them (some SMART reads), Plugged shows "Needs administrator rights" for that value and moves on. It does not elevate itself or ask in a loop.

**The one exception** is the temperature sensor (F68, Windows, never in the Microsoft Store version): a separate program that the user adds on purpose, and that installs a driver and a service to read the CPU temperature. Plugged itself stays without rights and without a driver.

**The one action:** **Safe eject** for removable drives. It calls the OS's own eject (Windows `CM_Request_Device_Eject`, macOS DiskArbitration unmount + eject, Linux UDisks2 `PowerOff` after `Unmount`). That is the same thing the system tray, Finder and file managers do. If the OS refuses (files open), Plugged shows the OS's reason and does nothing else.

Where Device Manager would offer a risky action, Plugged offers **Open in Device Manager** (or System Information / `lsusb`) so the user does it there, on purpose.

**Scan for hardware changes** re-reads every bus. It does **not** trigger a bus re-enumeration (`CM_Reenumerate_DevNode`), because that can reset devices. It only re-queries what the OS already knows.

Every pull request is checked against this section (AGENTS.md).

## 4. What is listed

Every physical device the OS knows about, wired or wireless, including input and output devices:

| Kind | Examples | Extra details shown |
|---|---|---|
| System | The motherboard (a Mac's model), the CPU and the firmware (BIOS, or a Mac's system firmware) | Motherboard: maker, model, revision, chipset, chipset link, slots. CPU: name, socket, cores and threads (performance + efficiency on hybrid chips), base and max clock, L1/L2/L3 cache. Firmware: version, date, maker |
| Memory | RAM modules (DIMM, SO-DIMM) | Size, type (DDR4/DDR5), slot and channel, maker and part number, running vs rated speed (MT/s), memory clock, slots used, peak bandwidth |
| Storage | NVMe, SATA SSD/HDD, USB drives and enclosures, SD readers | Capacity, interface, link speed, UASP vs BOT, health, dropouts |
| Display | Monitors, GPU outputs, docks with video | Name (EDID), resolution, refresh, bit depth, connection (HDMI, DP, USB-C alt mode), HDR |
| Graphics and PCIe | GPUs, network cards, capture cards, controllers | Link generation and width, running vs capable, CPU or chipset lanes |
| Input | Mice, keyboards, trackpads, pens, game controllers, wireless receivers | Polling rate (from the USB endpoint interval), connection, battery (Bluetooth), "via receiver" for 2.4 GHz dongles |
| Audio | Speakers, headsets, earbuds, microphones, audio interfaces | Connection, codec (Bluetooth, where the OS exposes it), sample rate, battery |
| Video capture | Webcams, capture cards | Connection, link speed |
| Network | Ethernet, Wi-Fi, Bluetooth radios | Link speed, standard |
| Phones and other | Phones, printers, hubs, docks, unknown devices | Mode (MTP, charging only), driver state |

- **Hidden by default:** software devices, audio processing objects, virtual adapters, root enumerators and other non-hardware entries ("Hide virtual devices", on by default, one switch to show them).
- **Grouping:** by **connection** (USB, PCIe, Storage, Bluetooth, Display, Audio: the title-bar tabs) or by **kind** (the table above). A setting and a menu item switch it.

## 5. Features

Each feature has an ID used in issues and commits. Phase: **M1** first Windows release, **M2** follow-up, **M3** macOS and Linux parity. Platform cells: ✓ supported, ◐ partial (says why in the UI), — not available on that system.

### 5.1 Core (agreed)

| ID | Feature | Done when | Win | mac | Linux | Phase |
|---|---|---|---|---|---|---|
| F01 | Inventory by connection | All devices in section 4 appear under the right bus, with name, icon, vendor and model. Unknown devices still appear, marked. | ✓ | ✓ | ✓ | M1 |
| F02 | Running at vs capable of | USB: negotiated vs supported speed (1.5 M, 12 M, 480 M, 5/10/20 G, USB4 40/80 G). PCIe: current vs max generation and width. SATA: negotiated vs max. Shown on cards, in the table and in the detail panel. | ✓ | ✓ | ✓ | M1 |
| F03 | Cards and table views | Cards (one per port or slot, masonry) and table views, switchable from the title bar and with Ctrl+1 / Ctrl+2. Selection and filter carry across. USB ports sit under a heading for their place, or, with "Group ports by place" off, in one list with full names. | ✓ | ✓ | ✓ | M1 |
| F04 | KPI strip and Issues list | Five tiles (Devices, Full speed, Slow links, Dropouts, No driver). Issue tiles open the **Issues** tab: a plain list, one line each, newest first, with what to try. Right-click copies the message alone (for a search engine) or with the advice and hardware ID (for an AI), without the user's own device names or serials. | ✓ | ✓ | ✓ | M1 |
| F05 | Drive dropout detection | A storage device that is removed and returns with the same identity within 60 s, without the user ejecting it, counts as a dropout. Count per day, time of last, gap length. Issue raised at 1+ per day. | ✓ | ✓ | ✓ | M1 |
| F06 | Tray popover | Tray icon (menu bar on macOS) with a dot when there are issues. Popover: issues, recently connected, counts per bus, Open window. | ✓ | ✓ | ◐ (needs a StatusNotifier host) | M1 |
| F07 | Search online | For the selected device: Google (default), DuckDuckGo, Bing, or a hardware-ID site. Searches the product model and IDs, never the user's volume label or serial. Ctrl+Shift+G. Opens the default browser. | ✓ | ✓ | ✓ | M1 |
| F08 | Dark, light, follow system | Both themes, default follows the OS and changes live. | ✓ | ✓ | ✓ | M1 |
| F09 | Device-specific icons | Every kind in section 4 has its own icon; buses, statuses and actions too (DESIGN.md). | ✓ | ✓ | ✓ | M1 |
| F10 | Scan for hardware changes | Title-bar button and F5. Re-reads all buses (read-only, see section 3), then says "Scanned · 2 changes" or "no changes" in the status bar. The list also updates live on plug events. | ✓ | ✓ | ✓ | M1 |
| F11 | Group by connection or kind | Section 4. | ✓ | ✓ | ✓ | M1 |
| F12 | Memory and memory speed | Every RAM module with size, type, slot, channel, maker and part number; running vs rated speed in MT/s and the memory clock; slots used; peak bandwidth from channels × speed. A module below its rated speed is a Speed issue. Windows reads SMBIOS type 16/17 (GetSystemFirmwareTable), macOS IOKit / `system_profiler SPMemoryDataType` data, Linux `/sys/firmware/dmi/entries/17-*` (may need permission). Rated speed is the firmware's (JEDEC) figure: XMP/EXPO ratings aren't visible to the OS, so a kit running at its profile counts as full speed. | ✓ | ◐ | ◐ | M1 |
| F13 | Motherboard, CPU and firmware | A System group with the motherboard (maker, model, revision, chipset, chipset link, slot count; a Mac's model and identifier), the CPU (name, socket, cores and threads, performance/efficiency split, base and max clock, L1/L2/L3 cache) and the firmware (BIOS version and date; a Mac's system firmware version). The firmware's search button looks for the board's BIOS page. Apple silicon has no published clock: says "Not reported by macOS". Section 6 has the sources. | ✓ | ✓ | ✓ | M2 |

### 5.2 Speed and links

| ID | Feature | Done when | Win | mac | Linux | Phase |
|---|---|---|---|---|---|---|
| F20 | Bottleneck explainer | For a slow link, names the limit: port, hub, cable (where known), device or slot. One sentence. | ✓ | ✓ | ✓ | M1 |
| F21 | Best free port | When a faster free port exists on the same machine, names it in the issue's advice ("Rear USB · port 3 is free and does 10 Gbps"). Uses port capabilities, never guesses. | ✓ | ◐ | ✓ | M2 |
| F22 | PCIe lane map | Slots and devices grouped by root port: CPU or chipset, generation, width, shared lanes where the topology shows them. | ✓ | ◐ | ✓ | M2 |
| F23 | USB power budget | mA drawn (from the configuration descriptor) vs available per port and hub; issue when a bus-powered hub is over budget. The hub issue is Linux only: on Windows and macOS, reading it would need a request to the device. | ◐ | ✓ | ◐ | M2 |
| F24 | USB-C charging details | Charger profiles (V/A/W), negotiated contract, cable e-marker (speed, current) where the OS exposes USB-PD. | ◐ (UCSI is mostly kernel-only; shows what's exposed) | ✓ | ✓ (`/sys/class/typec`, `usb_power_delivery`) | M3 |
| F25 | Display link check | Whether the monitor gets its best mode (resolution, refresh, bit depth) over this link; names adapter or cable limits where known. | ✓ | ✓ | ◐ | M2 |
| F26 | Live throughput | Read/write MB/s per drive while the detail panel or card is visible; stops when hidden. | ✓ | ✓ | ✓ | M2 |

### 5.3 Reliability

| ID | Feature | Done when | Win | mac | Linux | Phase |
|---|---|---|---|---|---|---|
| F30 | Event log | Every connect, disconnect, dropout, speed change and scan, with time. Kept 30 days in a local file. Log tab. | ✓ | ✓ | ✓ | M1 |
| F31 | Notifications | OS notifications on connect, disconnect, slow link, dropout. Each type can be turned off; quiet hours. Off for connect/disconnect by default. | ✓ | ✓ | ✓ | M1 |
| F32 | Drive health (SMART) | NVMe health log and ATA SMART: temperature, % used, spare, media errors, power-on hours, overall verdict. Read-only queries only. "Needs administrator rights" when the OS requires it. | ✓ | ◐ (NVMe via IOKit; external drives often hide SMART) | ◐ (may need permission) | M2 |
| F33 | Safe eject | Section 3. In the detail panel, the right-click menu and the tray menu; the panel then says "Safe to unplug". | ✓ | ✓ | ✓ | M1 |

### 5.4 Identity

| ID | Feature | Done when | Win | mac | Linux | Phase |
|---|---|---|---|---|---|---|
| F40 | Offline ID database | `usb.ids` and `pci.ids` bundled and updated each release. Names for vendor and product when the OS has none. | ✓ | ✓ | ✓ | M1 |
| F41 | Driver details | Driver name, file, version, date, provider; "No driver" issue with a search link. Read-only. | ✓ | ◐ (kext/dext name) | ✓ (kernel module) | M1 |
| F42 | Name devices and ports | Rename any device or port ("Dock", "Desk keyboard"). Stored by stable identity (VID/PID + serial or port path). Never written to the OS. | ✓ | ✓ | ✓ | M2 |
| F43 | Device history | Connects, disconnects, ejects, dropouts and speed changes per device, in its detail panel. 30 days, on this computer only; on by default, off or cleared in Settings. | ✓ | ✓ | ✓ | M2 |

### 5.5 Power users

| ID | Feature | Done when | Win | mac | Linux | Phase |
|---|---|---|---|---|---|---|
| F50 | CLI: `plugged` | `plugged` (summary), `plugged list [--json]`, `plugged issues`, `plugged report [--md/--json/--csv]`. `plugged watch [--json]` prints a line per change. `plugged tui` is an interactive screen for servers and SSH: devices, issues, ports, details and the find box's filters; it only looks (no Safe eject). Same data as the app. Exit code 1 when there are issues (for scripts). | ✓ | ✓ | ✓ | M2 |
| F51 | Export report | Copy as Markdown; save JSON or CSV. Serials and volume labels left out unless "Include serial numbers" is ticked (JSON only; `--ids` in the command). It starts unticked every time. The Fleet folder never gets them from the app. | ✓ | ✓ | ✓ | M1 |
| F52 | Command palette | Ctrl+K (Cmd+K): every action, every device, every setting. | ✓ | ✓ | ✓ | M2 |
| F53 | Filter syntax | In the find box: free text, plus `bus:usb`, `kind:input`, `speed:<5gbps`, `status:issue`, `port:"rear 3"`, `vendor:0bda`. Documented in the box's help. | ✓ | ✓ | ✓ | M2 |
| F54 | Hide virtual devices | Section 4. | ✓ | ✓ | ✓ | M1 |
| F55 | Raw properties | "Raw" section in the detail panel: every property the OS reports, copyable. Read-only. | ✓ | ✓ | ✓ | M2 |
| F56 | Topology tree view | Third view: controller › port › hub › device, with the same columns as the table. Ctrl+3. | ✓ | ✓ | ✓ | M2 |
| F57 | Open in system tool | Opens Device Manager at the device (Windows), System Information (macOS), or shows `lsusb -t`/`lspci -vv` output (Linux). | ✓ | ✓ | ✓ | M1 |

### 5.6 App

| ID | Feature | Done when | Win | mac | Linux | Phase |
|---|---|---|---|---|---|---|
| F60 | Auto-update | Checks at most once a day: `plugged.t21.dev/latest.json`, GitHub's API and the latest-release redirect, newest answer wins (as Kitab does). Installs updates by itself, on by default: the Windows installer, the Windows portable zip, macOS and the AppImage download the new release from GitHub, check it against `SHA256SUMS.txt` and install it when Plugged quits (or Restart now); "Install updates automatically" turns that off and leaves an Install button. Scoop and Homebrew copies never replace themselves and offer their update command; the .deb, .rpm and tarball open the release page. The check can be turned off. Store and Flatpak don't check. | ✓ | ✓ | ◐ (package managers update themselves) | M1 |
| F61 | Start at login, tray only | Off by default. When on, starts hidden in the tray. A shortcut in the Startup folder (Windows), a LaunchAgent (macOS) or an autostart file (Linux): never the registry. The Store copy turns on the startup task in its package, through Windows' `StartupTask` API; what the user sets in Windows' Settings › Apps › Startup wins. Flatpak uses the system's own setting. | ✓ | ✓ | ✓ | M1 |
| F62 | Density | Dense, Compact (default), Standard. | ✓ | ✓ | ✓ | M1 |
| F63 | Accent colour | Presets plus any hex, adjusted for contrast (as Kitab). | ✓ | ✓ | ✓ | M2 |
| F64 | Portable build | Windows `.zip` that runs without installing and keeps settings next to the exe. | ✓ | — | ✓ (`.tar.gz`, AppImage) | M1 |
| F65 | Translations | All UI text from Fluent catalogs; English first; a check that no string is hard-coded. | ✓ | ✓ | ✓ | M2 |
| F66 | Live stats in the taskbar | Off by default. Network, CPU, memory, disk, an NVIDIA card's load, temperature and memory, Bluetooth devices with their battery, free space, issues, a device just connected and a ping (F67), from 20 presets or chosen one by one, in a small window over the taskbar, left of the notification area; never inside Explorer's own windows. At most one reading a second; none while a full-screen app, a hidden taskbar or the lock screen covers it, and a system event (not polling) brings it back. Drawn with GDI, without graphics memory. While it's on, closing the window keeps Plugged in the tray and a second start opens that window. CPU temperature from Plugged's own sensor (F68), else from HWiNFO if the user runs it: reading it takes a kernel driver (§2). Drive temperature from Windows, for SSDs inside the computer. "Only the live stats" runs the strip without the window, tray icon or history. | ✓ | — | — | M3 |
| F68 | Temperature sensor | Off until the user adds it in Settings › Live stats, with administrator rights asked by Windows. Adds the PawnIO driver (Microsoft-signed, a fixed version checked by SHA-256, downloaded from its author) if it isn't there, and a service that reads the package temperature of Intel and AMD (17h–1Ah) processors when asked, at most five times a second, and ends after a minute and a half without. Users signed in can start it and ask "read now", nothing else. Removed in Settings, with Plugged's uninstaller, or under Installed apps; the driver has its own entry there. Not in the Microsoft Store version. | ✓ (x64) | — | — | M3 |
| F67 | Connection check | Off until the user adds Ping to the live stats. One ICMP echo at a time to a server from a fixed list, a place from Valve's public list, the router, or the user's own address, every 2 to 60 s, only while the strip can be seen; once a minute after five without an answer. An own address must be a plain name or address, not this computer or a reserved range (also after the name is looked up), is asked at most every 5 s, and only after the user confirms it. | ✓ | — | — | M3 |

### Not now

Deferred from the checklist; revisit after M3: USB error counters, What woke my PC, Suspicious ID flags, Snapshot and compare.

## 6. Where the data comes from

Status: Windows has everything below; Linux and macOS read USB, PCIe, storage, displays, memory, the CPU and the firmware, and watch for changes; both also list Bluetooth devices. Problem codes and free ports are Windows-only for now.

All calls are read-only queries. No helper process, no driver (the optional sensor, F68, is apart).

### Windows

| Data | Source |
|---|---|
| Device tree, names, classes, drivers, problem codes | CfgMgr32 (`CM_Get_DevNode_Property`, `CM_Get_Child`/`Sibling`), SetupAPI. Not WMI (slow). |
| Live changes | `CM_Register_Notification` (device interface and instance arrival/removal). |
| USB speed and port capability | Hub IOCTLs on `GUID_DEVINTERFACE_USB_HUB`: `IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX(_V2)` (speed, SuperSpeed/Plus flags), `IOCTL_USB_GET_PORT_CONNECTOR_PROPERTIES` (user-visible, companion ports, Type-C), descriptors for power and endpoint interval (polling rate). |
| PCIe link | `DEVPKEY_PciDevice_CurrentLinkSpeed/Width`, `MaxLinkSpeed/Width`, root port parent chain. |
| Storage | `IOCTL_STORAGE_QUERY_PROPERTY` (adapter, device, bus type), NVMe health via `StorageDeviceProtocolSpecificProperty` (read-only log page), ATA SMART via `IOCTL_ATA_PASS_THROUGH` with read-only SMART READ DATA only. Throughput: `IOCTL_DISK_PERFORMANCE` or PDH counters. |
| Eject | `CM_Request_Device_Eject` with veto reason shown. |
| Displays | `QueryDisplayConfig`, `DisplayConfigGetDeviceInfo` (target name, connector type), EDID from the registry (read). |
| Bluetooth | Device properties (battery: `DEVPKEY_Bluetooth_*` battery level where reported), radio info from `BluetoothFindFirstRadio`. |
| Audio | MMDevice API endpoints mapped to their device nodes (format, sample rate). |
| Motherboard, CPU and BIOS | SMBIOS types 0, 2, 4 and 7 (`GetSystemFirmwareTable`, already read for memory); cores, threads and the hybrid split from `GetLogicalProcessorInformationEx` (`RelationProcessorCore`). |
| Live stats (F66) | `GetSystemTimes`, `GlobalMemoryStatusEx`, `GetIfTable2` once a minute to find the connected hardware adapters and `GetIfEntry2` for their byte counters, a PDH counter for disk activity, `GetDiskFreeSpaceExW`, CfgMgr32 properties for Bluetooth, and the `nvmlDeviceGet…` functions of the NVIDIA driver's own `nvml.dll` (System32 only). Drive temperature: `IOCTL_STORAGE_QUERY_PROPERTY` with `StorageDeviceTemperatureProperty`, on a handle without access rights. CPU temperature: the sensor's shared memory (F68), else the memory HWiNFO shares, opened with `FILE_MAP_READ`. |
| Connection check (F67) | `IcmpSendEcho` and `Icmp6SendEcho2`; Valve's list with Windows' own `curl.exe`. Neither needs rights or opens a port. |

### macOS

CPU temperature, when scanned, from the HID temperature sensors on Apple silicon (`IOHIDServiceClientCopyEvent`) and AppleSMC's read commands on Intel; both are undocumented, and nothing is shown when they give nothing. CPU from `sysctl` (`machdep.cpu.brand_string`, `hw.physicalcpu`, `hw.perflevel*`, cache sizes; clocks on Intel only), model and firmware version from `system_profiler SPHardwareDataType` (with the memory report, once per run), Bluetooth devices and battery from `system_profiler SPBluetoothDataType`. IOKit registry walks (`IOUSBHostDevice` speed and port, `IOPCIDevice` link status, `IONVMeController`, `IOAHCIBlockStorageDevice`), `IOServiceAddMatchingNotification` for changes, `AppleHPM`/`IOPortTransportState` for USB-C and PD, DiskArbitration for eject, CoreGraphics/IOKit for displays, IOBluetooth for battery. No `system_profiler` shell-outs on the hot path.

### Linux

CPU temperature, when scanned, from `/sys/class/hwmon` (`k10temp`, `zenpower`, `coretemp`, `cpu_thermal`). sysfs (`/sys/bus/usb/devices/*/speed`, `bMaxPower`, `/sys/bus/pci/devices/*/current_link_speed`, `max_link_speed`, `*_link_width`, `/sys/class/typec`, `/sys/class/usb_power_delivery`, `/sys/class/drm` for displays, `/sys/class/power_supply` for battery), udev monitor for changes, NVMe/ATA health via read-only ioctls where permitted, UDisks2 over D-Bus for eject, BlueZ over D-Bus for Bluetooth (`GetManagedObjects`, only when BlueZ is already running, and its change signals). CPU from `/proc/cpuinfo` and `/sys/devices/system/cpu` (topology, cache, cpufreq), board and BIOS from `/sys/class/dmi/id/board_*` and `bios_*`, both readable without root; the SMBIOS table adds the socket when run as root.

## 7. Behaviour

- **Live:** the model updates on OS change events; the UI re-renders only the changed rows.
- **Scan (F5):** re-queries everything (section 3), diffs against the current model, reports the count of changes.
- **Selection:** clicking a device selects it and opens the detail panel. Esc clears. Arrow keys move through the list or cards.
- **Text never wraps** in rows, cells and card lines: one line, ellipsis, full text in a tooltip (DESIGN.md).
- **Privacy:** no telemetry, no accounts. Network use: the daily update check, searches the user starts, and the connection check if the user adds it (F67). Serials, volume labels and user names never leave the machine unless the user exports them on purpose.
- **Data on disk:** settings, names (F42) and the 30-day event log (F30, F43) in the OS's app-data folder (next to the exe in portable mode). Clear history in Settings.

## 8. Release and packaging

Modelled on Kitab's `.github/workflows/release.yml` and `build.yml`:

- **Build** (`build.yml`) on `v*` tags or by hand: source checks, fmt, clippy `-D warnings`, tests on Windows, macOS and Ubuntu 22.04, `cargo deny`.
- **Release** (`release.yml`) on `v*` tags: draft release with notes from `CHANGELOG.md`, parallel builds, checksums (`SHA256SUMS.txt`), publish, Homebrew cask and Scoop bucket update.
- **Downloads:**

| System | Files |
|---|---|
| Windows x64 | `Plugged_<v>_x64_setup.exe` (Inno Setup, all users, Program Files; setup elevates once, the app never does; points out earlier AppData installs, never runs their uninstaller), `Plugged_<v>_x64_portable.zip` |
| macOS | `Plugged_<v>_aarch64.dmg`, `Plugged_<v>_x86_64.dmg`; Homebrew cask `triptoafsin/tap/plugged` |
| Linux x86_64, aarch64 | `.AppImage`, `.deb`, `.rpm`, `.tar.gz` (+ `.flatpak` x86_64) |
| Linux, command only | `Plugged_<v>_<arch>_cli.tar.gz` (x86_64, aarch64): `plugged` as one static file (musl), for servers |
| Microsoft Store | `Plugged_<v>_x64.msix` and `Plugged_<v>_arm64.msix`, unsigned, workflow artifacts uploaded to Partner Center by hand (the Store signs it), as Kitab does |

How each is built: `packaging/README.md`.

- Windows builds link the C runtime statically (no VC++ redistributable).
- Unsigned at first; the release notes explain SmartScreen and Gatekeeper, as Kitab's do. Windows signing through the SignPath Foundation is being applied for: [CODE_SIGNING.md](CODE_SIGNING.md).

## 9. Open questions

1. Licence: AGPL-3.0 like Kitab, or MIT/Apache-2.0 like WhatCable? Decide before the first public commit.
2. GitHub organisation: `t21dev/plugged` or a personal account?
3. Reuse Kitab's patched GPUI (`tools/patch_gpui.py`) or start on upstream `gpui` from crates.io?
4. Bluetooth codec on Windows is not exposed through a public API. Show it only on macOS/Linux, or leave it out everywhere for consistency?
