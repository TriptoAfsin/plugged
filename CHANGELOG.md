# Changelog

All notable changes to Plugged. Dates are UTC.

## [Unreleased]

## [1.2.0] - 2027-01-02

### Added
- **Group ports by place, or not** (F03): a button beside Filter switches the cards between headings such as "Rear USB", new in 1.0.0, and the single list with full port names from before. Also in Settings › Appearance and Ctrl+K. Headings stay the default.
- **Live stats: 20 presets** (F66), each shown as it will look in the taskbar: Classic, Quiet, Meters, Columns, history graphs, temperatures, batteries and more. Change one from there, or right-click the live stats to switch.
- **Live stats: make it yours** (F66): the order, label and colour of each value, shown as text, a meter, a column, a bar, a graph or its history; font, size, spacing and alignment; MB/s or Mbit/s, percent or GB; the left or right side of the taskbar; an update every 1 to 30 seconds.
- **CPU temperature in the taskbar** (F66, F68). Add Plugged's own sensor in Settings › Live stats: a small service and the PawnIO driver, signed by Microsoft and downloaded from its author if you don't have it. It's off until you add it, Windows asks for administrator rights once, and you can remove it again. Without it, Plugged shows the temperature from HWiNFO if that is running. The Microsoft Store version never adds a driver, so there it takes HWiNFO.
- **Drive temperature in the taskbar** (F66): the hottest SSD inside the computer, with no driver or extra rights.
- **CPU temperature on Linux and macOS**, in the processor's details as of the last scan, with no driver or extra rights. On macOS it's new and was made without a Mac to test on: if it's missing or looks wrong, please open an issue.
- **More to show in the taskbar** (F66): connected Bluetooth devices with their battery, graphics memory, disk activity, free space, the number of issues Plugged found, and a device you just connected. Point at the live stats for details.
- **Ping in the taskbar** (F67): your router, Cloudflare, Google and other public servers, Counter-Strike 2, Dota 2 and Deadlock (nearest first), Fortnite, Overwatch 2, Valorant (by region, as an estimate, or the nearest entry point), cloud regions, or an address of your own, which Plugged checks and asks you about before it's used. Off until you add it.
- **Plugged in Ukrainian** (F65), with its plural forms. Thanks to @VoronUA1 (PR #33).
- **Only the live stats** (F66): at sign-in, or after you close the window, the taskbar part runs by itself in less than half the memory. Open Plugged from it at any time.

### Changed
- Reading the network speed for live stats takes about a twelfth of the processor time it did.

### Issues and pull requests

Merged: #33, Ukrainian translation, by @VoronUA1, with the texts that are new since.

Still open, not in this release:

- #30: a dock's network adapter and audio missing on Windows, fixed in 1.0.1 and open until that's confirmed

## [1.1.0] - 2027-01-02

### Added
- **Live stats in the Windows taskbar** (F66): upload, download, CPU, memory, and an NVIDIA card's load and temperature, beside the clock. Off until you turn it on in Settings › Live stats, where you choose the values, one or two rows, colours, text size and how often they update. It hides behind full-screen games and reads nothing while hidden. A double click opens Task Manager; a right click opens its settings. CPU temperature isn't offered: on Windows, reading it takes a driver.
- **Start when I sign in, for the Microsoft Store version** (F61): the switch in Settings › Startup works there too. It was only in the other downloads.

### Changed
- While live stats are on, closing the window keeps Plugged in the tray, and starting Plugged again opens that window. Quit from the tray menu. With live stats off, closing the window quits, as before.

## [1.0.1] - 2027-01-01

### Fixed
- **Graphics cards at rest on fewer PCIe lanes shown as slow**: some drop from x16 to x8 as well as to an older PCIe generation when there's little to do, and go back up in a game. That's a note now, which says how to check. A card that isn't at rest, or in a slot known to have fewer lanes (Linux and macOS), is still reported. Thanks to StreetDogArg on Reddit.
- **Windows: a dock's network adapter and audio were missing** when the dock reports them as one device with its USB hub, as the Surface Thunderbolt 4 Dock does. Each is listed on its own now (issue #30). Thanks to @justanormaluserguy.
- **Windows: a USB device that failed to start** (Code 43) on a hub's port was hidden and not counted as a problem (issue #30).
- **Speakers and docks from Microsoft shown as microphones**, because "Microsoft" contains "mic". On Linux and macOS, Elan fingerprint readers were listed as network adapters for the same reason ("lan"). Thanks to @juno-kyojin (PR #31).

### Issues and pull requests

In this release:

- #30: a dock's network adapter and audio, and failed USB devices, missing on Windows, reported by @justanormaluserguy
- #31: Microsoft speakers no longer shown as microphones, by @juno-kyojin

## [1.0.0] - 2026-12-30

### Added
- **Scrollbars**: the device list, table, tree, board, details panel, Settings and the command palette show one when there's more below. Drag it, or click the track to jump there.
- **Port names you can find**: "Rear USB · port 3" instead of an ID, grouped by where they are (F03).
- **A faster free port**: when a device is slow because of its port, the advice names a free one that's faster (F21).
- **"Safe to unplug"** fills the details panel after Safe eject, and the tray menu lists the drives you can eject (F33).
- **Device history** in the details panel: when it was connected, ejected or dropped out in the last 30 days. Kept only on this computer; turn it off in Settings › Log and data (F43).
- **Right-click menu** on devices, and **Copy details** (Ctrl+C), without serial numbers.
- **Keyboard**: Tab reaches every control, with a visible ring. `?` lists the shortcuts.
- **Sort the table** by clicking a column.
- **Start when I sign in**, hidden in the tray. Off by default (F61). If you uninstall Plugged while it's on, the Windows uninstaller tells you how to remove the startup shortcut; the install scripts and Scoop remove it for you.
- **Quiet hours** for notifications, **density** (Dense, Compact, Standard, F62) and an **Animations** switch that follows your system's reduced-motion setting.
- **Hub power warning** on Linux, when the devices on a hub without its own power supply may ask for more than it gets (F23).

### Changed
- While Plugged starts, and while Leftovers and Fleet load, the logo fills with colour instead of a line of text. With animations off you still get the text.
- An issue opens its advice in place, with Show on the board and Copy details.
- A device that has just connected flashes once, and one that's gone fades out.

### Fixed
- **100 Mbps network adapters**, like "Realtek PCIe FE Family Controller", got a warning about a slow link and a bad cable even when running at their full speed. Thanks to @juno-kyojin (PR #27).
- Windows: the install script no longer deletes a folder given with `-Dir` unless it's empty or holds only Plugged. Thanks to @HoneyBearTech (PR #28).

### Security
- Updated `zbus`, which Plugged uses to talk to other programs on Linux (RUSTSEC-2026-0740).

### Issues and pull requests

In this release:

- #26: interface work for 1.0.0
- #27: 100 Mbps adapters no longer count as slow, by @juno-kyojin
- #28: the install script only deletes an empty folder or Plugged's own, by @HoneyBearTech
- #29: the 1.0.0 release, and startup shortcuts left behind after uninstalling

On the way to 1.0:

- **0.9.10**: a terminal version (#19, asked for by @mbartsch), private security reports (#18, @HoneyBearTech), Vietnamese (#20, @hoangdiep99), the find box crash (#21, @HoneyBearTech), gigabit adapters shown as 10 or 5 Gbps (#22, @juno-kyojin), USB drives behind a hub on Linux (#23, @juno-kyojin), owners' names in Bluetooth searches (#24, @HoneyBearTech), Safe eject and other drives' partitions on Linux (#25, @HoneyBearTech)
- **0.9.9**: Bluetooth devices on Linux (#16, @saxill)
- **0.9.8**: languages and Brazilian Portuguese (#12 and #13, @alanhoff)
- **0.9.7**: false slow-link warnings (#8, @Fasteddie315; #11, @lucamarza; #15, @erico-ngadianto), window buttons on GNOME (#9, @mbennette68), portable settings (#10, @dtoxic47)
- **0.9.5**: 2.5 Gbps adapters and gaming mice (#6, @soakillixlego-sys)
- **0.9.4**: copying an issue (#3 and #4, @marcd35), memory speed reported in MHz (#5, @marcd35)
- **0.9.1**: the crash on Scan on macOS (#2, @wmorgue)
- **0.8.3**: bigger text with UI scale (#1, @noph34r)

Still open: Windows Defender's false alarm (#7, @Busbar2297), which needs signed downloads, and Remote view (#17, @alanhoff), planned for after 1.0.0.

Thank you to everyone who reported a problem, asked for a feature or sent a fix.

## [0.9.10] - 2026-12-29

### Added
- **Vietnamese** (`vi`) translation for the desktop app (F65). Thanks to @hoangdiep99 (PR #20).
- **`plugged tui`**: devices, issues and ports in an interactive screen in the terminal, for servers and SSH. It has the same filters and advice as the app, updates by itself when something is plugged in or out, and only looks (F50, #19).
- **`plugged watch`**: one line each time a device is connected or disconnected, a drive drops out, or a link changes speed; `--json` for scripts (F50).
- **A ready-made `plugged` command for Linux servers** (x86_64 and aarch64): one file that needs no desktop, GPU or library. `install.sh --cli` now downloads it instead of building from source.

### Changed
- Privacy Policy: security problems are now reported privately on GitHub ([SECURITY.md](SECURITY.md)), not by opening an issue first.
- Added a [code signing policy](CODE_SIGNING.md). The Windows downloads aren't signed yet; we're applying to the SignPath Foundation.

### Fixed
- **Intel I210 and some Broadcom gigabit network adapters** were said to do 10 or 5 Gbps, because the end of the model number was read as part of the speed ("I210 Gigabit"). They got a note about a slow link even when running at their full 1 Gbps.
- **Plugged could crash while you edited the find box.** Deleting the last word (Ctrl+Backspace or Alt+Backspace) closed the app when the space before it was a full-width space, as typed with Chinese and Japanese input, or a no-break space from pasted text.
- Linux: **a USB drive plugged into a hub or dock** was mixed up with the hub. It had no **Safe eject**, its dropouts never got to the Issues tab, and it was listed by its USB name instead of its model.
- Windows: "Search online" for a Bluetooth device no longer includes the owner's name ("Sam's AirPods Pro" searches for "AirPods Pro"), as on Linux and macOS.
- On every system, searches now also leave out the owner in names like "James' AirPods", in capitals ("SAM'S AIRPODS") and where there are two ("Sam's Mom's AirPods"). Only English forms are recognised.
- On Linux, Safe eject of a memory card or NVMe drive could also unmount a partition of another one with a similar name (mmcblk1 / mmcblk10).
- On Linux and macOS, Safe eject checks that it's still the same drive before it does anything. If you swapped drives at the wrong moment, the new one could be ejected instead.
- When Safe eject failed, Plugged didn't report the drive's next dropout.

### Security
- **Windows setup** no longer runs the uninstaller of an earlier copy in AppData. Setup has administrator rights, and other programs could change what it ran. If an earlier copy is still there, setup tells you how to remove it.
- **Updates on Linux (AppImage)** are downloaded to a private folder in your cache folder, no longer to the shared `/tmp`, where another user of the computer could swap the file. Thanks to @HoneyBearTech for reporting this and the setup problem privately.
- **Updates are checked again right before they're installed** (Windows setup and AppImage), not only after the download.
- Updated `serde_json` (RUSTSEC-2026-0649, -0650, -0659), which reads the reports in a Fleet folder, and `url` (RUSTSEC-2026-0592).

## [0.9.9] - 2026-12-28

### Added
- **Bluetooth devices on Linux**: every paired device, connected or not, with its kind and battery where BlueZ reports it, under the Bluetooth radio, as on Windows and macOS. Read from BlueZ over D-Bus; Plugged never scans, pairs or connects. Thanks to @saxill (PR #16).
- **Include serial numbers** in the Export menu, and `--ids` for `plugged report --json`: adds the system's device IDs and raw properties to that one JSON report (F51).

### Fixed
- **JSON reports contained serial numbers.** Reports saved from the Export menu, printed by `plugged report --json` or put in a Fleet folder included the system's device IDs, which can hold serial numbers and Bluetooth addresses. They're now left out unless you ask for them. Reports saved by earlier versions still have them: check before sharing one. In the Fleet folder, each computer's report is replaced the next time an updated Plugged writes it. If you have a script that reads `instance_ids`, `raw` or `eject`, add `--ids`.
- Windows: a device without a name was shown by its full system ID, which can end in a serial number, or by its Bluetooth address in Leftovers. The name also goes into reports and web searches. It's now the model part of the ID, such as `USB\VID_1234&PID_5678`, or "Bluetooth".

### Security
- Updated `zbus`, which Plugged uses to talk to other programs on Linux (RUSTSEC-2026-0724).

## [0.9.8] - 2026-12-28

### Added
- **Language** in Settings › Appearance (F65). Plugged follows your system's display language unless you choose one from the list. English is the first built-in catalog and the fallback.
- **Twelve languages** besides English: العربية, বাংলা, Deutsch, Español, Français, हिन्दी, Italiano, 日本語, Português (Brasil), اردو, 简体中文 and 繁體中文, the same as Kitab. Thanks to @alanhoff for the localisation and the Brazilian Portuguese (PRs #12 and #13). The others are first translations: if something reads wrong, please open an issue.

### Changed
- Long field names in device details stay on one line and appear in full on hover.
- Long texts in the device details and Settings are cut with "…" only when they really don't fit.
- The tree groups ports by bus and USB controller instead of guessing from English port names.

## [0.9.7] - 2026-12-28

### Changed
- **The portable zip keeps its settings beside `plugged.exe`** (F64, issue #10), in a `data` folder, so they travel with it. The first time it opens it copies the settings and log you already have; the old ones in `%APPDATA%\Plugged` stay. Copies from the installer, Scoop, the Store and the install script keep using their usual folder.
- **Fewer false slow-link warnings** (issues #8, #11 and #15). These are now notes that say why, not warnings:
  - a laptop's built-in graphics card or drive on the link its maker gave it;
  - a PCIe 4.0 or 5.0 drive in a PCIe 3.0 slot with all its lanes;
  - a network card on fewer lanes than it supports that still carry its full network speed.

### Fixed
- **No minimise, maximise and close buttons on GNOME** (Ubuntu, Fedora) with Wayland (issue #9). The window can now be resized by its edges there too.
- **macOS: SATA drives shown with their controller's PCIe link**, and warned about as slow (issue #15).
- **Radeon graphics cards (RX 5000 and newer) always shown at full speed**: the link shown was the one inside the card. Linux now shows the link to the slot; Windows doesn't report it, and Plugged says so.
- The advice for a device on all its lanes at an older PCIe generation said it had fewer lanes (issue #15).

## [0.9.6] - 2026-12-27

### Fixed
- **Graphics cards with 8 PCIe lanes shown as slow** (issue #8): an RTX 5060 Ti at its full x8 was said to be capable of x16 and got a slow-link warning, because the card reports its chip's 16 lanes, not the 8 its board connects. Fixed for the RTX 3050, 4060, 4060 Ti, 5050, 5060 and 5060 Ti, and the laptop RTX 3050, 4060 and 5070. Fewer than 8 lanes is still reported.

## [0.9.5] - 2026-12-27

### Fixed
- **2.5 Gbps network adapters** with "2.5GbE" in their name were said to do 5 Gbps, and got a note about a slow link even when running at their full 2.5 Gbps.
- Windows: gaming mice that also have keyboard interfaces for macro buttons (Razer DeathAdder Essential) were listed as keyboards.

## [0.9.4] - 2026-12-27

### Changed
- **Copying an issue** (issue #3) now has two choices: **Copy message** copies just the sentence, for a search engine; **Copy message and advice** adds what to try and the hardware ID, for an AI chat.

### Fixed
- **Memory wrongly shown as running below its rated speed** on boards whose firmware reports the memory clock in MHz instead of the transfer rate (DDR4-2133 showed as running at 1067 MT/s). Plugged now shows the real speed, and the note about the base speed and memory profiles appears where it applies. Memory that really runs slower is still reported.
- A long issue's tooltip could cover its right-click menu.

## [0.9.3] - 2026-12-26

### Added
- **Copy an issue**: right-click a line in the Issues tab and choose **Copy message** to copy what's wrong, what to try and the hardware ID, ready to paste into a search engine or an AI. It uses the device's model, not a name you gave it, and never a serial number.

## [0.9.2] - 2026-12-22

### Fixed
- **Linux: black window without a graphics driver** (virtual machines, systems with no GPU, the AppImage's bundled software Vulkan). The X server refused every frame Plugged drew, so its window stayed black. It now shows normally. Systems with a real Vulkan driver are unchanged.
- Linux: on X11 without a window manager, the window could stay empty until some other event arrived.

## [0.9.1] - 2026-12-05

### Fixed
- **macOS: Scan crashed the app** after the first scan (issue #2). Reading a display's supported refresh rates released macOS's display-mode objects one time too many, so the next scan touched freed memory. The rates are now read without taking ownership of the modes.

## [0.9.0] - 2026-12-03

### Added
- **Motherboard, CPU and BIOS** (F13) in a new **System** group (and a System filter): the motherboard's maker, model, revision, chipset, chipset link and slot count (on a Mac, the model, such as MacBook Pro (Mac15,3)); the processor's name, socket, cores and threads (with the performance/efficiency split on hybrid chips), base and max clock, and L1, L2 and L3 cache; and the BIOS version and date (a Mac's system firmware version), whose search button looks for your board's BIOS page. The Board view's header shows the BIOS version too. Windows and Linux read the firmware's SMBIOS tables and the OS's own core count; Linux needs no root for any of it; macOS reads Intel and Apple silicon Macs (Apple doesn't publish an M-series clock speed, so it says so).
- **Bluetooth devices on macOS**: every paired device, connected or not, with its kind, battery (each earbud and the case for AirPods) and firmware, under the Bluetooth radio, as on Windows.

### Fixed
- **Onboard audio on recent motherboards** (Realtek ALC4080/4082 wired to an internal USB port, on MSI, ASUS, Gigabyte and ASRock boards) showed as a plain "USB Audio" device on a back-panel port, and was missing from the Audio tab. It now has Windows' own name ("Realtek USB2.0 Audio"), says Onboard audio, sits on the board, and is listed under Audio › Built-in audio, with its internal USB link in the details.
- **Find box**: when it's empty, the cursor now sits at the start, before the placeholder text, not after it.

## [0.8.3] - 2026-12-02

### Added
- **UI scale**: Settings › Appearance › UI scale: 90, 100, 110, 125, 140 or 150 %. Text, rows, icons and spacing grow or shrink together, on top of the system's display scaling, and the setting is remembered.

## [0.8.2] - 2026-12-02

### Added
- **Updates install by themselves** (F60): when the daily check finds a newer version, Plugged downloads it from GitHub in the background, checks it against the release's SHA-256 checksums and installs it when you quit. Meanwhile the title bar's pill says Restart to update. Works for the Windows installer (Windows asks for administrator permission), the Windows portable zip, macOS and the Linux AppImage. On by default; Settings › Updates › Install updates automatically turns it off and leaves an Install button. A version you skipped waits until you press Check now. Scoop and Homebrew copies still offer their update command, and the Microsoft Store and Flatpak still bring their own updates.

## [0.8.1] - 2026-12-01

### Added
- **Free ports filter** (Filter › Instead of devices › Free ports) shows what has nothing plugged in instead of devices: USB ports, PCIe and M.2 slots the firmware lists as empty, and SATA ports on controller chips with a known port count (ASMedia, JMicron, Marvell). Connection filters and the USB, PCIe and Storage tabs narrow it. The Free ports card lists those too, with an icon and a tooltip per line.

### Changed
- Graphics built into the CPU (AMD Radeon Graphics, Intel UHD, Iris and Arc) no longer show as a card in a PCIe x16 slot. Their link is labelled "Built into the CPU", they don't count towards the CPU's lanes, and a note explains why.
- Issues, Log, Leftovers and Fleet sit on the All tab only, since they cover the whole computer.
- A Wi-Fi card on fewer PCIe lanes than it supports (x1 of x2) is no longer called slow when the link is PCIe 3.0 or newer: one lane carries about 7.9 Gbps, more than Wi-Fi delivers in practice. A note says so. Wired network cards and older links still count.

## [0.8.0] - 2026-11-30

### Added
- Displays show their refresh rate, and the highest rate they offer at the current resolution. One set below its best (a 144 Hz monitor left at 60 Hz, which Windows often does) is flagged, with where to change it. Windows and macOS read it directly; Linux reads it from `xrandr` when X or XWayland is running. Variable-rate displays (ProMotion) have no fixed rate to compare.
- Speed notes: things that look slow but are normal, or that Plugged can't judge, show as an info icon by the speed, in the row's tooltip and in the details panel. They aren't issues, so they never light the tray or send a notification.
  - Wi-Fi and network adapters that drop to an older PCIe generation when idle (as graphics cards do) are no longer called slow; a note explains they speed up under load. Fewer lanes than the device can use still counts.
  - DDR3, DDR4 or DDR5 memory running at its base speed (1333, 2133 or 4800 MT/s) gets a note to check whether the kit is rated faster and turn on XMP or EXPO. When the part number gives the rated speed (Corsair, G.Skill, Team), the note says it.
- **MCP server**: `plugged mcp` serves Plugged to AI apps (Claude Desktop, Claude Code, Cursor, VS Code and others) over the Model Context Protocol. It's off until you turn it on in Settings › AI agents, which shows whether it's running and for which app, with Turn on, Turn off and Restart, and how to connect an app. Tools: summary, list_devices (with the filter syntax), device, issues, ports and, on Windows, leftovers. All read-only, none uses the network, and OS device IDs (which can hold serial numbers) stay out unless asked for. Set up with `claude mcp add plugged -- plugged mcp`.
- **The `plugged` command for scripts and agents**:
  - `--json` on every command, with stable fields;
  - `plugged device <ID|NAME>` shows everything about one device;
  - `plugged list` takes filters (`plugged list bus:usb is:slow`) and shows each device's handle;
  - `plugged leftovers` covers Windows' remembered devices, pairings and drivers.
  - Help: `plugged help <command>`, `plugged <command> --help`, and topics on filters, the JSON fields and privacy. `plugged agents` prints a guide for AI agents, also in [docs/agents.md](docs/agents.md).
  - Unknown options and devices now exit with code 2 and say what to try.
  - `plugged skill` prints an agent skill (SKILL.md) for the command. Settings › AI agents can copy it or add it to Claude Code (`~/.claude/skills/plugged/SKILL.md`).
- **Back and Forward** through the tabs and views you've visited: Alt+← and Alt+→ (⌘[ and ⌘] on macOS), and the mouse's side buttons.
- **Tray menu**: right-click the tray icon for a native menu with the devices count, up to five issues, recently connected devices, Open, Scan, Settings and Quit. It opens above the taskbar's overflow area. A left click opens the window. It replaces the popover. Coloured dots mark issues (red, amber), recently connected devices (blue for Bluetooth) and a running MCP server (green), with the apps using it, **Restart MCP server** and **Turn off / Turn on MCP server**; Settings › AI agents shows the same.
- **Accent colours** in Settings › Appearance: Blue, Violet, Emerald, Orange, Pink and Graphite. Each has a dark and a light version that stay readable. Status colours keep their meaning.
- **Settings**: About and Updates moved into Settings, at the bottom of its rail. The sheet fades and lifts in, its highlight slides between sections, and Esc fades it out.

### Changed
- **Title bar**: holds the connection tabs only (All, Memory, USB…).
- **Find row**: Issues, Log, Leftovers and Fleet are now buttons after Filter. They show in the same area and close with ×, Esc or the connection tab, which stays lit. On a narrow window they fold into a ⋯ menu.
- **Window size**: a first start fills most of the screen (up to 1480 × 940), and the window can't get narrower than 980 × 620.
- **KPI tiles** wrap to three or two per row instead of cutting their text.
- **Motion**:
  - The details panel slides in and out (Ctrl+D or Details), and the Details button looks pressed while it shows.
  - Choosing a device, a tab or a view settles its content in.
  - **Scan**, Leftovers' **Refresh** and **Check now** show a turning icon while they work; Settings fades and sinks away as it closes.
- **Menus** (More, Filter, Export, search engine, the views' ⋯) have a lighter surface and an edge, so they stand out from the window.
- **Problems** filter: shows only real problems; Info items (like a 5 GbE card on a 1 Gbps router) get an info icon instead.

### Fixed
- **Device Manager** buttons now open it: starting `mmc` directly failed for administrators.
- **Leftovers**:
  - no count on its button, because the number only existed after opening it, and its appearing pushed the tabs sideways;
  - the details panel hides there.
- **Battery** text ("last known") no longer cuts off in the details panel.

## [0.7.2] - 2026-11-30

### Added
- Windows: the **Leftovers** tab lists paired Bluetooth devices that aren't connected (dead controllers, old earbuds, a phone you no longer have), oldest first, with what each is and when it last connected. Windows counts a pairing as present until it's removed, so these never showed among the hidden devices. **Bluetooth settings** opens the page where you remove them; Plugged doesn't unpair anything itself.

### Fixed
- Searching on the Issues, Log, Leftovers and Fleet tabs no longer shows "Nothing matches" when no connected device matches the search.
- The Scan button stays beside the buttons on the right on every tab, instead of floating in the middle of the title bar on Issues, Log, Leftovers and Fleet.

## [0.7.1] - 2026-11-30

### Added
- Linux: the tray icon and its popover, as on Windows and macOS. It's a StatusNotifierItem (pure Rust over D-Bus, no GTK), shown by KDE Plasma, Xfce, Cinnamon, MATE, LXQt, Budgie and GNOME with the AppIndicator extension.

## [0.7.0] - 2026-11-30

### Added
- **Tray icon** (F06), Windows and macOS: Plugged's icon in the notification area or menu bar, with a red dot while there are problems. Clicking it opens a popover with the issues, recently connected devices and counts per connection; a click on any of them opens the window there. Linux follows later (it needs a StatusNotifier host).
- **Command palette** (Ctrl+K, ⌘K; F52): every device, action and setting from the keyboard. Type part of a name and Enter: select a device, eject a drive, switch view or tab, export a report, open a settings section. Words match the start of words.
- **Tree view** (Ctrl+4, the fourth view button; F56): controller or hub › port › device as an outline with the table's columns; a slow link is highlighted where it sits in the chain, and controllers fold.
- **Settings** (Ctrl+, or ⌘,, the sliders button in the title bar, or the app menu): theme (System, Dark, Light), the detail panel, showing virtual and software devices, the update check, notifications, the log and its folder, and Fleet.
- Notifications (F31): a drive dropping out, or a new problem (a slow or erroring link, a drive's health warning, a missing driver), shows a system notification while Plugged's window isn't the one in front. On Windows they appear for the installed app (the portable zip and Scoop copies have no registered app ID, so Windows may not show them).
- Drive health (F32): each drive's own health report in the detail panel (Healthy, Warning, Failing), with temperature, wear and hours of use where the system shows them. A failing drive, a health warning, 90 % of rated life used or a drive at 70 °C or more is an issue. Windows shows the status to everyone and the counters to administrators only; Linux shows temperatures (the status needs `sudo smartctl`); macOS shows the SMART status. Plugged never starts a drive self-test.
- macOS: wired duplex (from the interface's media) and Wi-Fi channel, band, standard, rate and signal (from System Information's report), as on Windows and Linux.
- Linux: the AppImage carries Mesa's software Vulkan driver and uses it only on systems with no Vulkan driver at all (no GPU, virtual machines), so the window opens there too.

### Fixed
- Linux: a USB device's top speed comes from its own capability descriptor (BOS) when Plugged can read it (running with sudo, or a udev rule), so a 10 Gbps drive on a 5 Gbps port is flagged; otherwise it's estimated from the USB version as before, and the status bar says so.
- Linux: with no Vulkan driver, Plugged said nothing and quit; it now says what to install and that the `plugged` command works without it.

## [0.6.0] - 2026-11-30

### Added
- Build from source: a README section with each distribution's packages, `tools/install_from_source.sh` (the app, or `--cli` for the command alone with no GUI libraries or GPU), and headless use.
- One-line installers: `curl -fsSL https://plugged.t21.dev/install.sh | sh` (Linux and macOS; `--version`, `--prefix`, `--from-source`, `--cli`, `--uninstall`) and `irm https://plugged.t21.dev/install.ps1 | iex` (Windows, the portable build for your account). Both check the download against the release's SHA-256 checksums.
- **Fleet** tab (F44): many computers in one view without a server. Pick a folder they all reach (a network share, NFS, Syncthing); each computer puts its report there (the tab's checkbox, or `plugged report --json --to <folder>` from cron or Task Scheduler), and the tab lists them worst first, with each one's issues and how old its report is.
- `plugged report --json` now says which computer wrote it, when, and with which Plugged version.
- Network links (F27): each wired and Wi-Fi adapter's negotiated speed, duplex, error counters, and Wi-Fi signal, channel, band and standard, in the detail panel. Windows reads all of it; Linux too (Wi-Fi rate and channel need `iw`); macOS reads speed and errors so far. New issues: a wired link below 1 Gbps (a damaged or two-pair cable, a slow or fixed-speed port), half duplex, errors piling up, a weak Wi-Fi signal; a multi-gig adapter on a 1 Gbps router is a note, not a warning.
- Windows: when Direct3D can't start on the graphics card (an old GPU, a broken driver, some virtual machines and remote sessions), Plugged tries the other adapters, then Windows' software renderer, instead of not opening.

### Changed
- Idle CPU is about 0 %: it was 1.7 % with the window open and 3.2 % minimised, because the UI framework redrew on every display refresh. Measurements in docs/perf.md.
- Windows: a little less GPU memory (two swap-chain buffers instead of three) and a faster start (installed fonts aren't all re-checked at launch).
- Linux: the device name lists are read once per run, not on every plug-in.

## [0.5.0] - 2026-11-30

### Added
- Log tab (F30): every connect, disconnect, drive dropout, speed change and scan, with its time, newest first and grouped by day. Kept for 30 days in `events.json` beside the settings; **Clear history** empties it. Click an event to select its device.
- **Safe eject** (F33) for USB and other removable drives, from the detail panel. It uses the system's own eject (Windows' Safely Remove Hardware request, macOS's `diskutil eject`, udisks on Linux), so the system finishes writing first and refuses if an app is using the drive, and Plugged says which. A drive you eject isn't counted as a dropout.
- Windows: a **Leftovers** tab lists devices Windows remembers that aren't connected (Device Manager's hidden devices) and the driver packages in its driver store, each marked **Safe to remove**, **Remove with care** (a network adapter's fixed IP, a drive letter, a COM port) or **Leave alone**, with who uses each package. Plugged never removes anything itself: each row has **Copy command** (`pnputil /remove-device …` or `pnputil /delete-driver …`) to run in Terminal (Admin), and Device Manager is a click away.
- Rename a device (F42): click its name in the detail panel, type, Enter. The name shows everywhere in Plugged and is kept on this computer only; the model name stays in the panel and is what Search online looks up. An empty name goes back to the model's.
- **Export** in the status bar saves a Markdown, JSON or CSV report wherever you choose (F51), as `plugged report` does.
- The detail panel shows **Raw properties** (everything the system reported, folded away, with Copy all; F55), the power a USB device asks for (F23), whether a drive is removable, and the driver's provider.
- macOS: a menu bar (About, Quit, View), and ⌘Q quits.
- macOS: System Information opens from the detail panel. On Windows, **Properties** opens the selected device's own Properties from Device Manager instead of Device Manager's main window.

### Changed
- Plugged remembers dark or light, and the search engine. Switching to whatever the system shows goes back to following the system.
- Issue rows show what to try beside the title.
- The find box understands fields (F53): `bus:usb`, `kind:storage`, `is:slow`, `is:problem`, `is:removable`, `is:off`, `speed:<5g` or `speed:>=10g`, and `-` in front to leave them out (`-bus:bluetooth`). Its tooltip lists them.
- The find box takes a paste (Ctrl+V, ⌘V), deletes a word with Ctrl+Backspace (⌥⌫), and Ctrl+A (⌘A) clears it.
- Up and Down move between devices.
- The table's column headings stay put while its rows scroll.
- **Details** (Ctrl+D, ⌘D on macOS) hides or shows the detail panel, so the list can use the whole window; picking a device shows it again. Remembered.
- Copy ID says **Copied**, and its tooltip says what it copies (hardware ID, a memory module's part number, or the device ID).
- The search engine menu floats over the panel and closes when you click elsewhere.
- The Cards / Table / Board switch hides on the Issues and Log tabs, where it did nothing.
- The status bar says what Live and Manual mean, and shows what the system didn't report (for example memory details that need root on Linux).
- Shortcuts use ⌘ on macOS (⌘F, ⌘1–3, ⇧⌘G…), and tooltips show them that way.
- Codes and IDs use Menlo on macOS and DejaVu Sans Mono on Linux (Consolas stays on Windows).
- Closing the window quits Plugged on every system.
- Laptops and tablets (from the firmware's chassis type) get only the Board view's lane map: no board drawing or back/front placement, which assume a desktop. macOS has no Board view.
- Tooltips and hints no longer mention Windows on macOS and Linux.
- Connection tabs that don't fit in the title bar go into a **More** menu; All, Issues and Log always show.

### Fixed
- macOS: plugging in a display, a Thunderbolt or other PCIe device now updates Plugged straight away, not only USB devices and drives.
- Linux: the AppImage carries the keyboard (libxkbcommon, libxkbcommon-x11, libxcb-xkb) and Wayland client libraries, so it starts on systems that don't have them.
- In the Board view, the tabs and the KPI tiles did nothing; they now open their list.
- A card's summary tooltip could cover the tooltip of the device row under the pointer; it now shows over the card's heading only.
- Linux: SATA drives were compared with the controller's top speed, so an older SATA II drive on a SATA III port was called slow. The controller's limit now shows on its port card instead.
- Linux: loop devices, device-mapper volumes and virtual network interfaces (containers, VPNs) no longer cause a re-scan each time they come and go.
- **Full speed** showed 0/0 · 100 % when no device reported a link speed.
- The Issues tab was blank when the find box or filters hid every issue.
- **Dropouts today** no longer resets when Plugged restarts: dropouts are saved with the event log (F05).

## [0.4.0] - 2026-11-30

### Added
- Update check (F60): once a day Plugged asks its website and GitHub for the latest version. A new one shows an **Update** button in the title bar, and About offers **Download** (opens the release page), **What's new** (the changelog on GitHub) and **Skip**. Scoop and Homebrew copies offer a button that copies `scoop update plugged` / `brew upgrade --cask plugged` instead of Download. Turn it off in About › Check for updates once a day, or press Check now. Nothing is sent about you or your devices, and Plugged never downloads or installs anything itself. The Microsoft Store and Flatpak versions don't check: their stores update them, and the Store version's About has **Open Microsoft Store**.
- Scoop on Windows: `scoop bucket add triptoafsin https://github.com/TriptoAfsin/scoop-bucket`, then `scoop install triptoafsin/plugged`. Installs for your account with no administrator prompt, with a Start menu shortcut and the `plugged` command.

### Changed
- Search online shows each engine's own icon (Google, DuckDuckGo, Bing, DeviceHunt), on the button and in the engine menu.
- The About card is shorter.

### Fixed
- Linux: the desktop entry passes older `desktop-file-validate` versions too (as the AppImage catalog uses), and lists the Settings category beside HardwareSettings.
- With many tabs, the title bar's buttons and window controls stayed off screen; the tabs now give way.
- Two settings changed at almost the same time (moving the window while setting where a device is plugged in) could undo one another.
- Homebrew: the cask now follows every release (it had stayed at 0.2.1), and each new cask is installed and checked on Apple silicon and Intel Macs before it's published.
- macOS: the Homebrew cask and the manual instructions remove only the quarantine flag (`xattr -dr com.apple.quarantine`) instead of every extended attribute. Upgrades quit a running Plugged first, and the build verifies the app's signature.

## [0.3.2] - 2026-11-28

### Changed
- The Windows installer now installs to Program Files for all users (it asks for administrator rights once, to install; Plugged itself still never runs elevated). An earlier copy in `%LOCALAPPDATA%\Programs\Plugged` is closed and removed automatically, its Start menu entry and PATH entry move over, and your settings are kept. The `plugged` command goes on the system PATH.

### Added
- A full [Privacy Policy](PRIVACY.md) and [Terms of Use](TERMS.md), linked from the README and the About card.

## [0.3.1] - 2026-11-27

### Changed
- The filter chips are now a Filter dropdown with checkboxes, grouped by connection and state; filters that are on show as removable pills.

## [0.3.0] - 2026-11-27

### Added
- Board view (Ctrl+3): which devices get PCIe lanes from the CPU and which share the chipset's link, the board's PCIe and M.2 slots, and where each device is plugged in (back panel, front panel, on the board), with an optional drawing of the board. Slow slots are marked and their tooltips explain why.
- Tell Plugged where a device is plugged in (Back / Front / Board) from the detail panel; it's remembered per port.
- About card with the version, licence and buttons for the GitHub repository, issues and releases.
- The JSON report includes the board, CPU, slots and chipset link.
- Device reading on Linux: USB (speed, port, polling rate, power), PCIe link speed and width with the slot's own limit, NVMe and SATA drives with their link speed, displays (names from EDID), memory (total, or every module with root), and live updates from the kernel. Names come from the system's pci.ids and usb.ids.
- Device reading on macOS: USB, PCIe, storage (NVMe, SATA, USB drives, the built-in SSD), displays with their mode and refresh rate, memory modules, and live updates from IOKit.
- A social preview image for the GitHub repository (`docs/social-preview.png`).
- Filter chips beside the find box: USB, USB-C, PCIe, NVMe, SATA, Bluetooth, Display and Memory (any of them), plus Slow and Problems (narrowing).
- Battery gauges for devices that report a level, in the cards and the side panel; paired devices that are off show their last known level.
- Any text cut short with "…" shows in full in a tooltip.
- A Microsoft Store package (MSIX), built by the release workflow for submission in Partner Center. The Store version gets the `plugged` command in terminals too, and leaves updates to the Store.
- A privacy policy (`PRIVACY.md`).

## [0.2.1] - 2026-11-27

### Fixed
- Dragging the title bar now moves the window on Windows. 0.2.0 marked the whole bar as draggable, but the app's keyboard-focus handling swallowed the press, so the drag never started.

## [0.2.0] - 2026-11-27

### Added
- Find box above the cards and table (Ctrl+F): filters by name, kind, bus, port, maker, part number, IDs and issue text; Esc clears it.
- Port cards and KPI tiles highlight on hover and explain themselves in a tooltip; clicking a card or a KPI tile shows its device (the one with the problem first) in the side panel.
- Plugged remembers where its window was, and how big, and opens there next time.
- Downloads for macOS (Apple silicon and Intel, plus a Homebrew cask) and Linux (.deb, .rpm, AppImage, Flatpak, .tar.gz). Device reading on macOS and Linux is still to come; those builds show a notice.
- On macOS and Linux, the app binary also answers `plugged list` and the other commands.
- Licensed under the GNU AGPL v3.0 or later.

### Fixed
- The window can be dragged from anywhere on the title bar, not only a narrow strip; double-click maximises.

## [0.1.0] - 2026-11-27

The first build, for Windows 10 and 11 (x64).

### Added
- Every device on the computer, grouped into physical devices and by connection: memory, USB, PCIe, storage, Bluetooth, displays, audio and network. Software and virtual devices are hidden.
- Running speed next to what each device can do: USB (1.5 Mbps to 10 Gbps), PCIe generation and lane width, memory MT/s and clock.
- Memory: each RAM module with size, DDR type, slot, channel, maker and part number; slots used and peak bandwidth.
- A KPI strip (devices, links at full speed, slow links, dropouts, driver problems) and an Issues tab with what to try.
- Slow links and narrow PCIe slots, missing drivers and Windows problem codes (naming the part of the device that has the problem), and drive dropouts.
- Port cards and a table view, a detail panel per device, polling rate for mice and keyboards, battery and connection state for Bluetooth devices.
- Search online for the selected device by model and hardware ID (Google, DuckDuckGo, Bing or a hardware-ID site), Copy ID, and Open Device Manager.
- Scan for hardware changes (F5) and live updates when something is plugged in or removed.
- Dark and light themes that follow Windows, with a toggle.
- The `plugged` command: `plugged list`, `ports`, `issues` and `report --md/--json/--csv`.

### Safety
- Plugged only reads. It never changes drivers, devices or settings, and never asks for administrator rights.

### Known issues
- Memory use is about 75 MB and idle CPU about 1 %, above the targets in the spec (40 MB, 0 %).
- Some devices show a generic name ("USB Audio") until the offline vendor and product list arrives.
- USB ports are named by number ("USB · port 3"); naming ports is planned.
- No tray icon, find box, Safe eject or saved settings yet.
- The download isn't code-signed, so SmartScreen warns on first run.
