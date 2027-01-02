# Plugged design

How Plugged looks and behaves. New UI must follow it. If the code and this file disagree, fix one of them on purpose, in the same change.

Source of truth in code (once it exists): `crates/plugged-theme` (tokens, density, icons). Reference mockups: the "Hardware inspector — names & design directions" canvas, rows **Round 2** (main window, tray, icon set) and **Round 3** (app icon #6, Topology).

## Principles

- **Answer first.** The KPI strip says in one glance how many devices there are, how many run at full speed, and what's wrong. Details come after.
- **Compact.** Lots of hardware, small window. Rows are 28–30 px, cards are tight, nothing is decorative. The default window is 1080 × 680 and works down to 760 × 480.
- **Chrome is quiet.** Greyscale chrome. Colour means something: accent for selection and focus, green for full speed, amber for slow, red for dropouts and missing drivers.
- **One line per fact.** Text never wraps in a row, cell, card line or tab. It truncates with an ellipsis and shows the full value in a tooltip on hover (and in the detail panel).
- **No gaps, no jumps.** Cards pack in a masonry layout (columns), so a short card never leaves a hole beside a tall one. Live updates change values in place; rows don't reorder under the pointer.
- **Fast is a feature.** Nothing decorative may cost a frame. Every animation can be turned off.
- **Plain copy.** Short sentences in sentence case. Say what's wrong and what to try. No invented numbers, ever.

## Colour

All colours are tokens in `plugged-theme`. Components never contain a literal colour. Two themes ship, **Dark** and **Light**, plus **Follow system** (default).

| Token | Dark | Light | Use |
|---|---|---|---|
| `bg` | `#131418` | `#FFFFFF` | Window, title bar, list area |
| `panel` | `#101114` | `#F7F8FA` | Detail panel, settings rail |
| `raised` | `#1C1D22` | `#FFFFFF` | Cards, KPI tiles, active tab, buttons, menus |
| `well` | `#0D0E11` | `#F0F1F4` | Find box, segmented controls |
| `line` | `#25262C` | `#E7E8EC` | Every hairline |
| `text` | `#E9EAEE` | `#17181C` | Primary text |
| `muted` | `#A3A6AE` | `#50535C` | Secondary text, idle icons |
| `faint` | `#868993` | `#686B74` | Meta, column heads, counts. Never the only copy of something important |
| `accent` | `#7AA2F7` | `#2456C9` | Selection, focus ring, links, toggled icons |
| `sel_bg` | `rgba(122,162,247,.14)` | `rgba(36,86,201,.08)` | Selected row/device fill |
| `ok` / `ok_bg` | `#4CC38A` / `rgba(76,195,138,.13)` | `#1A7F4E` / `#E5F4EC` | Full speed, healthy |
| `warn` / `warn_bg` | `#E6B450` / `rgba(230,180,80,.13)` | `#8F5B00` / `#FFF2D9` | Slow link, slow slot |
| `bad` / `bad_bg` | `#F07A7A` / `rgba(240,122,122,.13)` | `#C12F2F` / `#FDE9E9` | Dropout, no driver, error |
| `lane_off` | `#2A2B31` | `#E6E8EC` | Unused lanes in lane bars |
| `lane_cpu` | `#7AA2F7` | `#2456C9` | Lanes and traces that come from the CPU (Board view) |
| `lane_chip` | `#B49CF2` | `#6B4FC8` | Lanes and traces that come from the chipset (Board view) |
| `scrim` | `rgba(0,0,0,.55)` | `rgba(20,20,40,.25)` | Behind the About card |
| `brand` | `#8B7CF6` | `#8B7CF6` | App icon only; never in the UI chrome |

**Menus** (dropdowns): `menu` (dark `#25262D`, light `#FFFFFF`) with a 1 px `menu_edge` (dark `rgba(255,255,255,.14)`, light `rgba(20,20,40,.18)`) and `float`, so a menu stands off the surface it opens over.

**Accent** (Settings › Appearance): Blue (above, the default), Violet `#A78BFA` / `#6D3FD6`, Emerald `#34D399` / `#0B7A55`, Orange `#FB923C` / `#B8420C`, Pink `#F472B6` / `#BE185D`, Graphite `#C0C4CC` / `#3F444D` (dark / light). It sets `accent`, `sel_bg`, `sel_ring` and the hover ring at Blue's strengths. Status colours and `lane_cpu` never change with it.

Contrast: `text` ≥ 7:1 on `bg`; `muted` and `faint` ≥ 4.5:1 on `bg` and `panel`; status colours ≥ 4.5:1 as text on their `_bg`. Status is never colour alone: every status also has an icon or a word.

### Depth

| Token | Dark | Light |
|---|---|---|
| `elev` | `inset 0 1px 0 rgba(255,255,255,.06), 0 0 0 1px rgba(0,0,0,.55), 0 2px 6px rgba(0,0,0,.3)` | `0 0 0 1px rgba(20,20,40,.08), 0 1px 2px rgba(20,20,40,.07), 0 2px 6px rgba(20,20,40,.04)` |
| `well_shadow` | `inset 0 1px 2px rgba(0,0,0,.5), inset 0 0 0 1px rgba(255,255,255,.05)` | `inset 0 1px 2px rgba(20,20,40,.06), inset 0 0 0 1px rgba(20,20,40,.08)` |
| `float` | `inset 0 1px 0 rgba(255,255,255,.08), 0 0 0 1px rgba(0,0,0,.6), 0 8px 20px rgba(0,0,0,.4), 0 24px 48px rgba(0,0,0,.35)` | `0 0 0 1px rgba(20,20,40,.08), 0 4px 12px rgba(20,20,40,.08), 0 20px 40px rgba(20,20,40,.10)` |

"Flat surfaces" (setting) replaces every shadow with its 1px ring only.

## Typography

- UI: **Inter** (OFL), shipped and subset. Fallback: Segoe UI / SF Pro / system sans.
- Numbers, speeds, IDs: **JetBrains Mono** (OFL), subset. All speeds, counts, IDs and times use it, with tabular figures.

| Role | Size / weight |
|---|---|
| UI body, rows | 12.5 px / 400 (Dense 12, Standard 13.5) |
| Device name in detail panel | 13.5 px / 600 |
| Column heads, section labels | 10.5 px / 500, uppercase, +0.06em, `faint` |
| KPI value | 20 px / 500 mono, −0.02em |
| Speeds, IDs | 11–11.5 px mono |
| Dialog title | 15 px / 600 |

## Density

| | Dense | Compact (default) | Standard |
|---|---|---|---|
| Row / table row | 26 | 30 | 36 |
| Card device line | 24 | 28 | 32 |
| Title bar | 38 | 42 | 48 |
| Control height | 24 | 26 | 30 |
| Icon size | 14 | 15 | 16 |
| Radius: controls / cards / popovers | 6 / 10 / 12 | 7 / 11 / 14 | 8 / 12 / 16 |

Set in Settings › Appearance. On macOS the title bar stays 42 px, so the traffic lights sit right.

## UI scale

Settings › Appearance › UI scale: 90, **100** (default), 110, 125, 140 or 150 %. One factor multiplies everything in the window, text, rows, icons, spacing, radii and shadows, on top of the OS display scaling (a 150 % display at 125 % draws at 1.875×). It is applied once, in the renderer (`Window::set_ui_zoom`, the Zoom patch in `tools/patch_gpui.py`), so components keep the px sizes on this page and never scale themselves. At 100 % nothing changes. Raising it grows a window that would end up smaller than the minimum size in zoomed units, as far as the screen allows. The tray menu is native and follows the OS.

## Icons

- One set: line icons on a 24 px grid, 1.6 px stroke (1.8 at ≤ 16 px), round caps and joins, tinted with `currentColor` from tokens. SVG in `assets/icons/`.
- **Devices:** ssd, nvme, hdd, sd-card, mic, webcam, earbuds, headphones, speaker, gpu, cpu, keyboard, mouse, gamepad, pen, monitor, printer, phone, battery, sound, capture, receiver (2.4 GHz dongle), unknown.
- **Buses and ports:** usb, usbc, hub, pcie, sata, thunderbolt, bluetooth, ethernet, wifi, hdmi, displayport.
- **Board:** cpu, chipset, board, m2, header, front-panel, back-panel. CPU and chipset always carry their lane colour. NVMe drives use `nvme`, not `ssd`.
- **Status and actions:** info (About), warn, dropout, search, globe, copy, history, eject, bolt, filter, cards, table, tree, refresh (Scan), sun, moon, settings, plug.
- Device icon is picked from the device class and kind, never from the vendor. Unknown kinds get `unknown`, never a blank.
- No emoji in UI text. No second icon set.

### App icon

`assets/brand/plugged.svg`: #6 **Topology**. A plug feeding three devices, `#121318` on `brand` violet `#8B7CF6`, in Kitab's frame (896 px rounded square, 216 px radius, 25 % white 4 px inner highlight). `assets/brand/plugged-glyph.svg` is the glyph alone in `currentColor` for the tray, the macOS template image and the title bar (title bar tints it with `accent`).

## Layout

### Main window

```
┌ title bar 42 ──────────────────────────────────────────────────────────────┐
│ [glyph] Plugged  All 37 · Memory 2 · USB 17 · PCIe 2 · Storage 8 · More ▾ │
│                              [▦|☰|▤|⊢]  ⟳ Scan  (Update)  ⚙  ☀  – □ × │
├────────────────────────────────────────────────────┬───────────────────────┤
│ KPI strip: Devices · Full speed · Slow links ·     │ Detail panel 286      │
│            Dropouts · No driver                    │  icon, name, bus      │
├────────────────────────────────────────────────────┤  issues (warn / bad)  │
│ [find…] [Filter ▾] │ Issues 6 · Log 5 · Leftovers · Fleet 0 ⋯  ⓘ Details │  notes (info)   │
│ Cards (masonry, 3 columns at 1080)                 │  facts grid           │
│   or Table                                         │  Search online ▾      │
│   or Board: Lane map (default) · Placement · Drawing (optional)
│   or Tree (F56)                                    │  Copy ID · History    │
│   or Issues list (Issues tab)                      │  Eject (drives)       │
├────────────────────────────────────────────────────┴───────────────────────┤
│ status bar 24: ● Live · 12 devices · 8 ports · last scan 14:06 · RAM 18 MB │
└────────────────────────────────────────────────────────────────────────────┘
```

- **Title bar:** connection tabs only (All, then each bus with devices), quiet text with a mono count; the active tab is `raised` + `elev`. Tabs that don't fit go in **More ▾**. While a view is open, the connection tab it opened from stays lit.
- **Find row:** find box, Filter, a hairline, then the **views**: Issues, Log, Leftovers (Windows), Fleet. A view replaces the device list in place; the open one is `raised` + `elev` with a ×. Back to the devices: ×, Esc, the lit connection tab, or Back. Leftovers shows no count (it isn't known until read). As the row narrows: the Ctrl+F hint goes, then the Details label, then views move into a **⋯** menu (`raised` while the open view is in it). Filter never shrinks.
- **Group ports** switch: a 28 px icon button (`back-panel`) after Filter, over the cards only; `sel_bg` with an `accent` icon while ports are under headings, `raised` with a `faint` one while they're a single list.
- **Details** toggle (Ctrl+D): `raised` + `elev` while the panel shows. The panel hides on Leftovers and Fleet.
- **Back / Forward** (Alt+← / Alt+→, ⌘[ / ⌘] on macOS, mouse side buttons) step through the tabs and views visited.
- **KPI strip:** five across while each tile gets 175 px, else three per row, then two.
- **Window:** a first start takes 85 % of the screen up to 1480 × 940; never smaller than 980 × 620.
- Card columns: 3 at ≥ 980 px of list width, 2 at ≥ 640, else 1.

## Components

Every interactive component has **default, hover, pressed, focus-visible, disabled** and, where it applies, **selected**.

- **KPI tile:** `raised` + `elev`, 10 px radius. Label (uppercase, `faint`, with a 12 px icon in the tile's status colour), value (20 px mono), a short note (`faint`, truncates), and a 3 px progress line. Clicking an issue tile opens the Issues tab; clicking Devices or Full speed opens All.
- **Port card:** header (bus icon, port name, status pill), lane bar (one segment per lane or per 5 Gbps step; filled segments in the status colour, rest `lane_off`), a mono spec line, then device lines (icon, name, speed right-aligned). A selected device line has `sel_bg` and a 1px accent ring. Cards never stretch to match neighbours.
- **Port names:** where it is, then its number: "Rear USB · port 3", "USB hub 2 · port 1", "USB-C port 1". Never a raw ID. Two places never share a name: they're numbered. Cards, and the table sorted by Port, put two or more ports of one place under a heading with its name ("Rear USB"), and the ports are then "Port 3". Ports with a slow or failing device stay on top, without a heading, under their whole name.
- **Status pill:** mono 10.5 px, 999 px radius, `*_bg` fill with the status colour as text. Neutral pills use `line`-tinted fill and `muted` text.
- **Table:** sticky header, 30 px rows with a hairline between, columns Device (icon + name, flexible), Bus (short label: "USB 2.0", "PCIe", "NVMe", "BT LE Audio", "DP 1.4"), Running at, Capable of, Port, Status. Every cell is one line with an ellipsis and a tooltip with the full value. Sort by clicking a column head: once up, again down, a third time back to the usual order; the column in use shows an arrow. Selected row `sel_bg`.
- **Issues list:** one row per issue: 14 px status icon, the sentence, kind on the right (Dropout, Speed, Driver, Health). Clicking selects the device and opens its advice under the sentence, with Show on the board and Copy details; right-click opens a menu with Copy message (the title) and Copy message and advice (plus the hardware ID), both with the model instead of the user's own name for it. Row tooltips stay off while it's open. No cards, no colour fills.
- **Detail panel:** `panel` background. Icon tile, name, full bus label; issues as small tinted boxes (`warn_bg`/`bad_bg` with icon), then speed notes (something that looks slow but is normal, or that Plugged can't judge) in the same box on `well` with an `info` icon and `muted` text; a device row with a note shows a `faint` `info` icon before its speed; a two-column facts grid (labels `faint`, values mono where they're numbers or IDs, `overflow-wrap: anywhere` only here); actions.
- **Filter dropdown** (beside the find box): a "Filter" button with a count badge when filters are on. It opens a menu with checkboxes in two groups: Connection (USB, USB-C, PCIe, NVMe, SATA, Bluetooth, Display, Memory; any of them) and State (Slow, Problems; narrowing), each with a short description, then "Clear filters". Filters that are on also show as small removable pills next to the button. Esc or a click outside closes the menu.
- **Search online:** split button. The main part opens the chosen engine; the chevron opens a small menu (Google, DuckDuckGo, Bing, Hardware ID) and remembers the pick. Under it, in `faint`: "Searches for "<query>". Ctrl+Shift+G". Also in every device's right-click menu.
- **Scan button:** ghost button with the refresh icon and the word "Scan". While scanning the icon turns once (respecting reduced motion) and the button is disabled; the status bar then says "Scanned · N changes".
- **Tray menu:** a native menu (it draws above the system's tray overflow), on right click (macOS: click). Lines: "Plugged · 37 devices" (greyed), Issues · N with up to five issue titles (each opens that device) and "All N issues…", Recently connected (three, with times), then the MCP server: "MCP server · running" with a green dot (opens Settings › AI agents), "Used by <app>", Restart MCP server, Turn off MCP server; or "Turn on MCP server" when it's off; then Open Plugged, Scan for hardware changes, Settings…, and Quit Plugged. The menu is rebuilt each time it opens. Issue lines have a red (bad) or amber (warn) dot; recently connected devices a blue (Bluetooth) or green dot. Dots are drawn as small icons in mid tones (`Dot` in theme.rs), since native menus follow the system theme. Lines stay under 56 characters. A left click opens the window. The icon gets a small `bad` dot while there are problems or warnings.
- **Menus and right-click:** `raised` + `float`, 12 px radius; rows with 16 px icon, label, shortcut in `faint`. Device menu: Show details, Show on the board; Copy details, Copy ID, Search online; Safe eject (drives), Properties. Actions a device or system lacks are left out.
- **Board view** (Ctrl+3, the third view button): a header (board icon, board name, CPU / RAM / chipset line) and a switch, Lane map · Placement · Drawing, remembered in settings.
  - *Lane map:* a CPU lanes card and a Chipset link card (segments in `lane_cpu` / `lane_chip`, `lane_off` when free; "x19 asked of an x4 link" in `warn` when the chipset's devices could use more than its link). Below, the CPU block and the chipset block, each with its icon, and one row per device: connector, lanes in mono ("x16 · 5.0", "x2 of 4"), then a row with slot, device icon (18 px), name and speed. Quieter outlined rows add memory and the USB and SATA devices behind each side.
  - *Placement:* a slim lane strip, then three columns, Back panel / Front panel / On the board, one row per device (3 px lane-colour bar, 18 px icon, name, port, speed). A placement is a guess until the user sets it in the detail panel's Back / Front / Board switch; the choice is saved per port.
  - *Drawing:* a typical ATX layout: back-panel tiles with 20 px device icons, the CPU socket, DIMMs (filled ones `muted`), the firmware's PCIe and M.2 slots with the device in each, SATA, the chipset with its devices, and the firmware's connectors. A note says positions are typical, not the user's exact board.
  - Issues everywhere in the Board view: a row, slot or tile running below its best gets `warn_bg`, a `warn` ring, a warn icon and its speed in `warn`. Its tooltip says why and what to do (the issue's advice, which names the chipset's shared link when that's the reason); a click selects it.
- **About card:** the info button in the title bar opens a 400 px card on `scrim`: glyph, name, version, one line on what Plugged does, Source / Licence / Privacy / Safety facts, a primary "GitHub repository" button and "Report an issue" / "Releases". Esc, the close button or a click outside closes it.
- **Settings** (Ctrl+, / ⌘,; the gear in the title bar and the tray): a 640 × 460 sheet on `scrim`, `bg`, 14 px radius, `float`. A 176 px `panel` rail lists Appearance, Startup, Live stats (Windows), Devices, Notifications, Log and data, Fleet, AI agents; below a hairline at its foot, **Updates** (with the new version as an `accent` badge when there is one) and **About Plugged**. Each row has a 13 px icon (`accent` when chosen); the chosen row's `sel_bg` highlight slides between rows. The right shows that section only. The Update pill opens Updates; there's no separate About card. Rows are a label on the left and its control on the right: segmented switches (`well` track, `raised` + `elev` for the chosen part) for Theme (System / Dark / Light), UI scale (90 / 100 / 110 / 125 / 140 / 150 %, under Accent), Density (Dense / Compact / Standard) and grouping; 13 px checkboxes for on/off; accent swatches as 14 px dots with a ring on the chosen one. Changes apply at once; a faint line at the bottom says so. Esc, the close button or a click outside closes it.
- **Live stats strip** (Windows, Settings › Live stats): over the taskbar, 12 px left of the notification area, centred in its height. Cascadia Mono, 9, **11** (default) or 12 pt (or the system font); columns of two rows (or one), 12 px apart (7 or 20 when Tight or Wide), each as wide as its widest value, so nothing moves as numbers change. No background of its own. Labels have a colour each, values are `#FFFFFF` on a dark taskbar and `#17181C` on a light one; colours can go to the values instead, or off, which makes the labels `muted`, and the user can give an item another of these colours. The taskbar's own light or dark setting decides, not Plugged's theme. In order, dark / light: upload `#F7CD45` / `#7A5600`, download `#C5EF4D` / `#3F6B00`, CPU `#B3CAFD` / `#2456C9`, memory `#D4ADFB` / `#6B3FC8`, GPU `#FFCEDE` / `#A82A5C`, GPU temperature and memory `#FEDBCC` / `#9A4A12`, network and a new device `#7AA2F7` / `#2456C9`, CPU temperature and Bluetooth `#A0C0FF` / `#1F5FA8`, disk, drive temperature and free space `#9BE3D0` / `#0F6B5C`, ping `#8FE3A0` / `#1D6B35`, issues `#E5A445` / `#8A5200`. These name the item; only issues, and a battery at 20 % or less (`#E5A445` / `#A84300`), mean something. A value that can't be read is "–". An item is text, a meter under it, an upright bar beside or over its label, a line, or history bars. Resting the pointer on the strip opens a card with the details above it; a right click opens a system menu.
- **Settings › Live stats:** presets as cards, two across, each with a picture drawn by the strip's own code on `#16141C` or `#E9EAEF`, whichever the taskbar is; six, then "Show all presets". **Customise** lists the chosen values (32 px rows, drag to move, click to open one's choices) with chips under it to add the others, then Ping, Look, Values, and Place and clicks. The ping server menu is the language menu's pattern, grouped; an own address has its own confirm box with a `warn` edge before anything is sent.
- **Command palette** (Ctrl+K / ⌘K): a 520 px box centred near the top (60 px down) on `scrim`, `panel`, 14 px radius. The input row (search icon, text, Esc hint) over results grouped as Devices, Actions, Settings, each group with an uppercase `faint` label. A device row shows its name and its status pill; an action row its label and shortcut in `faint` mono; the highlighted row `sel_bg`. Up/Down move, Enter runs, Esc closes; typing narrows every group at once (words match the start of words). At most 8 rows per group.
- **Tree view** (the fourth view button, Ctrl+4): the table's columns (Device, Running at, Capable of, Status) with the Device column as an outline: controller (bold) › port › hub › device, 16 px indent per level, a chevron to fold, a 1 px `line` guide on the left of each level's children. Every row keeps the table's 30 px height and hairline. A row running below its best has `warn_bg` and its speed in `warn` wherever it sits in the chain; clicking a row selects the device. Folding is remembered per controller.
- **Safe to unplug:** after Safe eject works, the detail panel holds only a check on `ok_bg`, "Safe to unplug", the drive's name and Done. It goes when the drive is pulled out, or on Done, Esc or picking another device.
- **History** (detail panel): up to six of the device's latest events, one line each: time, icon, what happened. The full line is in the tooltip.
- **Shortcuts sheet** (`?`, or Shortcuts in the status bar): every shortcut, one per row, on `scrim`.
- **Theme button:** sun in dark, moon in light. Long-press or right-click offers Follow system.

## Terminal

`plugged tui` follows the app's words and order, with what a terminal has:

- **Colours are the terminal's own** (its green, yellow, red and cyan), so its theme decides, and `NO_COLOR` turns them off. Green is `ok`, yellow `warn`, red `bad`, cyan `accent`; dim text is `faint`. No RGB values.
- **Status always has a word** (Full speed, Slow, Check, Problem, No driver, Off). The selected row is reversed, never only coloured.
- **Rows never wrap:** cells are cut with an ellipsis. On a narrow terminal the bus column goes first, then the others from the left; the name always stays. The details wrap.
- **From 100 columns** the details sit beside the list; below that, Enter opens them over it.
- **States:** reading, nothing found, nothing matches the filter, scanning, not live (F5 to scan again) and a window that's too small each say so.
- It draws only on a key, a resize or a new snapshot.

## Scrollbars

Every area that can scroll goes through `Main::scrolls` or `Bar` (`scrollbar.rs`), so it always shows a bar when it holds more than fits, and none when everything does. The thumb is 4 px wide, 7 px while pointed at or dragged, at least 28 px long, in `thumb` and `thumb_hot` (3:1 against the surface). It lies over the content's right padding and takes no width. Dragging moves the content; pressing the track jumps there. It never fades out: a bar that hides doesn't tell you there's more.

## Keyboard

Tab and Shift+Tab go through every control, from the tiles down and the title bar last (Shift+Tab goes straight to it); Enter and Space press it. The ring is 2 px of `accent` and shows only after Tab: a click never draws one, and gives the keys back to the list. Esc closes the topmost thing first: menu, sheet, find text, view.

## Motion

- Hover and press: 80 ms colour fades only.
- Easing: ease-out quint, so things settle rather than bounce.
- Settings: the scrim fades in (160 ms) and the sheet fades and lifts 8 px (200 ms); closing fades both out and sinks the sheet 6 px (160 ms). The rail highlight slides (220 ms); a section's content fades and lifts 4 px (160 ms).
- Detail panel: showing it, its content slides 24 px and fades in (200 ms); hiding, the reverse (160 ms). The frame never animates its width, so the list lays out once. A new selection fades and lifts its content 6 px (160 ms).
- A new tab, view or view mode fades and lifts the list 4 px (140 ms); a rescan of the same one doesn't.
- Popovers and menus: 120 ms fade + 4 px slide.
- Busy: while a scan, the Leftovers read or an update check runs, its button shows the refresh icon turning once every 0.9 s, and its label says so (Scanning, Reading, Checking).
- Nothing to show yet (the first scan, Leftovers, Fleet): the logo, 56 px, fills with the accent colour from its plug down to its three devices in 0.9 s, holds and fades, every 1.4 s. It fades in after 150 ms, so a quick read doesn't flash it. With animations off, the still logo with its words ("Reading devices…").
- Closing Settings: it fades and sinks 6 px over 160 ms before it goes.
- A device that just connected flashes its row once with `sel_bg` (300 ms). A removed device fades out over 200 ms.
- Never animated: the command palette, moving the selection with the arrow keys, sorting, live numbers.
- Settings › Appearance › Animations: System (the default, follows the computer's reduced-motion setting), On, Off. Off disables all of it.

## Copy

- Verdicts: "Running at 5 of 10 Gbps. USB-C rear 1 is free and does 10 Gbps."
- Dropouts: "Dropped out 3 times today, last at 14:02. Back after 2 s."
- Missing driver: "No driver installed. Search the hardware ID to find one."
- Never blame the user, never say "simply". Name the part that limits the speed.
