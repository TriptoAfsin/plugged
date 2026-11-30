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
│ [glyph] Plugged  All 12 · USB 5 · PCIe 2 · Storage 2 · Bluetooth 2 · Display 1 · Issues 4 │
│                                   [find…]  ⟳ Scan  [▦|☰]  ☾  – □ × │
├────────────────────────────────────────────────────┬───────────────────────┤
│ KPI strip: Devices · Full speed · Slow links ·     │ Detail panel 286      │
│            Dropouts · No driver                    │  icon, name, bus      │
├────────────────────────────────────────────────────┤  notes (warn / bad)   │
│ Cards (masonry, 3 columns at 1080)                 │  facts grid           │
│   or Table                                         │  Search online ▾      │
│   or Board: Lane map (default) · Placement · Drawing (optional)
│   or Tree (F56)                                    │  Copy ID · History    │
│   or Issues list (Issues tab)                      │  Eject (drives)       │
├────────────────────────────────────────────────────┴───────────────────────┤
│ status bar 24: ● Live · 12 devices · 8 ports · last scan 14:06 · RAM 18 MB │
└────────────────────────────────────────────────────────────────────────────┘
```

- Tabs are quiet text with a mono count; the active tab is `raised` + `elev`. **Issues** is always the last tab.
- The detail panel can be hidden (Ctrl+I). Below 900 px wide it becomes an overlay.
- Card columns: 3 at ≥ 980 px of list width, 2 at ≥ 640, else 1.

## Components

Every interactive component has **default, hover, pressed, focus-visible, disabled** and, where it applies, **selected**.

- **KPI tile:** `raised` + `elev`, 10 px radius. Label (uppercase, `faint`, with a 12 px icon in the tile's status colour), value (20 px mono), a short note (`faint`, truncates), and a 3 px progress line. Clicking an issue tile opens the Issues tab; clicking Devices or Full speed opens All.
- **Port card:** header (bus icon, port name, status pill), lane bar (one segment per lane or per 5 Gbps step; filled segments in the status colour, rest `lane_off`), a mono spec line, then device lines (icon, name, speed right-aligned). A selected device line has `sel_bg` and a 1px accent ring. Cards never stretch to match neighbours.
- **Status pill:** mono 10.5 px, 999 px radius, `*_bg` fill with the status colour as text. Neutral pills use `line`-tinted fill and `muted` text.
- **Table:** sticky header, 30 px rows with a hairline between, columns Device (icon + name, flexible), Bus (short label: "USB 2.0", "PCIe", "NVMe", "BT LE Audio", "DP 1.4"), Running at, Capable of, Port, Status. Every cell is one line with an ellipsis and a tooltip with the full value. Sort by clicking a column head. Selected row `sel_bg`.
- **Issues list:** one row per issue: 14 px status icon, the sentence, kind on the right (Dropout, Speed, Driver, Health). Clicking selects the device. No cards, no colour fills.
- **Detail panel:** `panel` background. Icon tile, name, full bus label; notes as small tinted boxes (`warn_bg`/`bad_bg` with icon); a two-column facts grid (labels `faint`, values mono where they're numbers or IDs, `overflow-wrap: anywhere` only here); actions.
- **Filter dropdown** (beside the find box): a "Filter" button with a count badge when filters are on. It opens a menu with checkboxes in two groups: Connection (USB, USB-C, PCIe, NVMe, SATA, Bluetooth, Display, Memory; any of them) and State (Slow, Problems; narrowing), each with a short description, then "Clear filters". Filters that are on also show as small removable pills next to the button. Esc or a click outside closes the menu.
- **Search online:** split button. The main part opens the chosen engine; the chevron opens a small menu (Google, DuckDuckGo, Bing, Hardware ID) and remembers the pick. Under it, in `faint`: "Searches for "<query>". Ctrl+Shift+G". Also in every device's right-click menu.
- **Scan button:** ghost button with the refresh icon and the word "Scan". While scanning the icon turns once (respecting reduced motion) and the button is disabled; the status bar then says "Scanned · N changes".
- **Tray popover:** 360 px wide, `float`, 14 px radius. Header (glyph, Plugged, device count, Open window), Issues (up to 3, then "N more"), Recently connected (5 rows with a 28 px icon tile, name, meta line, speed and time), footer with counts per bus and Settings. The tray icon gets a small `bad` dot when there are issues.
- **Menus and right-click:** `raised` + `float`, 12 px radius; rows with 16 px icon, label, shortcut in `faint`. Device menu: Search online ›, Copy name, Copy hardware ID, Rename…, Eject (drives), Open in Device Manager, Raw properties.
- **Board view** (Ctrl+3, the third view button): a header (board icon, board name, CPU / RAM / chipset line) and a switch, Lane map · Placement · Drawing, remembered in settings.
  - *Lane map:* a CPU lanes card and a Chipset link card (segments in `lane_cpu` / `lane_chip`, `lane_off` when free; "x19 asked of an x4 link" in `warn` when the chipset's devices could use more than its link). Below, the CPU block and the chipset block, each with its icon, and one row per device: connector, lanes in mono ("x16 · 5.0", "x2 of 4"), then a row with slot, device icon (18 px), name and speed. Quieter outlined rows add memory and the USB and SATA devices behind each side.
  - *Placement:* a slim lane strip, then three columns, Back panel / Front panel / On the board, one row per device (3 px lane-colour bar, 18 px icon, name, port, speed). A placement is a guess until the user sets it in the detail panel's Back / Front / Board switch; the choice is saved per port.
  - *Drawing:* a typical ATX layout: back-panel tiles with 20 px device icons, the CPU socket, DIMMs (filled ones `muted`), the firmware's PCIe and M.2 slots with the device in each, SATA, the chipset with its devices, and the firmware's connectors. A note says positions are typical, not the user's exact board.
  - Issues everywhere in the Board view: a row, slot or tile running below its best gets `warn_bg`, a `warn` ring, a warn icon and its speed in `warn`. Its tooltip says why and what to do (the issue's advice, which names the chipset's shared link when that's the reason); a click selects it.
- **About card:** the info button in the title bar opens a 400 px card on `scrim`: glyph, name, version, one line on what Plugged does, Source / Licence / Privacy / Safety facts, a primary "GitHub repository" button and "Report an issue" / "Releases". Esc, the close button or a click outside closes it.
- **Settings** (Ctrl+, / ⌘,; the gear in the title bar and the tray): a 560 × 400 sheet on `scrim`, `panel` background, 14 px radius, `float`. A 140 px `well` rail on the left lists the sections, Appearance, Devices, Updates, Notifications, Log and data, Fleet, the selected one `sel_bg`; the right shows that section only. Rows are a label on the left and its control on the right: segmented switches (`well` track, `raised` + `elev` for the chosen part) for Theme (System / Dark / Light), Density (Dense / Compact / Standard) and grouping; 13 px checkboxes for on/off; accent swatches as 14 px dots with a ring on the chosen one. Changes apply at once; a faint line at the bottom says so. Esc, the close button or a click outside closes it.
- **Command palette** (Ctrl+K / ⌘K): a 520 px box centred near the top (60 px down) on `scrim`, `panel`, 14 px radius. The input row (search icon, text, Esc hint) over results grouped as Devices, Actions, Settings, each group with an uppercase `faint` label. A device row shows its name and its status pill; an action row its label and shortcut in `faint` mono; the highlighted row `sel_bg`. Up/Down move, Enter runs, Esc closes; typing narrows every group at once (words match the start of words). At most 8 rows per group.
- **Tree view** (the fourth view button, Ctrl+4): the table's columns (Device, Running at, Capable of, Status) with the Device column as an outline: controller (bold) › port › hub › device, 16 px indent per level, a chevron to fold, a 1 px `line` guide on the left of each level's children. Every row keeps the table's 30 px height and hairline. A row running below its best has `warn_bg` and its speed in `warn` wherever it sits in the chain; clicking a row selects the device. Folding is remembered per controller.
- **Theme button:** sun in dark, moon in light. Long-press or right-click offers Follow system.

## Motion

- Hover and press: 80 ms colour fades only.
- Detail panel and popovers: 120 ms fade + 4 px slide.
- A device that just connected flashes its row once with `sel_bg` (300 ms). A removed device fades out over 200 ms.
- Settings › Appearance › Animations off disables all of it. `prefers-reduced-motion` turns it off by default.

## Copy

- Verdicts: "Running at 5 of 10 Gbps. USB-C rear 1 is free and does 10 Gbps."
- Dropouts: "Dropped out 3 times today, last at 14:02. Back after 2 s."
- Missing driver: "No driver installed. Search the hardware ID to find one."
- Never blame the user, never say "simply". Name the part that limits the speed.
