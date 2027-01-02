# Store listing (English, United States)

Copy each block into the matching field. The character limits are Partner Center's. Everything here describes what the app does today; keep it that way as features land (no ratings, download counts or speed figures that haven't been measured).

---

## Product name

```
Plugged
```

This must stay the reserved name. The package's DisplayName is the same.

---

## Description (max 10,000)

```
Plugged shows what's plugged into your computer, how each device is connected, and whether it runs at full speed. It is a small native Windows program written in Rust, with no browser engine inside.

Device Manager lists your hardware, but it never tells you that your 10 Gbps SSD is stuck at 5 Gbps because of the port it's in, that your NVMe drive sits in a PCIe 3.0 slot, or that your external drive keeps dropping out. Plugged puts every device next to the link it actually uses, and says in one plain sentence what's wrong and what to try.

WHAT IT SHOWS
• Every device, grouped by connection or by kind: memory, USB, PCIe, NVMe and SATA storage, Bluetooth, displays, audio and network. Software and virtual devices are hidden
• Running at, against capable of, for every link: USB speed, PCIe generation and lane width, memory MT/s and clock
• Memory: each RAM module with its size, DDR type, slot, channel, maker and part number, plus slots used and peak bandwidth
• Port cards with a bar for each link, or a table with every device in a row
• A Board view: which devices get PCIe lanes from the CPU and which share the chipset's link, the board's PCIe and M.2 slots, and whether each device is on the back panel, the front panel or the board itself
• A detail panel for each device: port, speeds, vendor and product IDs, driver, polling rate for mice and keyboards, battery for devices that report it

ISSUES, IN PLAIN WORDS
• A row of counters at the top: devices, links at full speed, slow links, dropouts and driver problems. Click one to see what's behind it
• Slow links and narrow PCIe slots, with what to try
• Missing drivers and Windows problem codes, naming the part of the device that has the problem
• Drive dropouts: drives that disconnect and come back on their own, counted with times

FIND AND FOLLOW UP
• Find box (Ctrl+F) and filter chips: USB, USB-C, PCIe, NVMe, SATA, Bluetooth, Display, Memory, Slow and Problems
• Search online for a device by its model and hardware ID, on Google, DuckDuckGo, Bing or a hardware-ID site. Your drive labels and serial numbers are never part of the search
• Copy a device's ID, or open Device Manager to make a change yourself
• Scan for hardware changes (F5), and live updates whenever something is plugged in or removed
• Live stats in the taskbar, if you turn them on: network, CPU, memory, disk, an NVIDIA card, Bluetooth batteries, free space and ping, from 20 presets or your own mix. They hide behind full-screen games
• SSD temperature there too, and CPU temperature if you run Argus, HWiNFO or Core Temp
• The plugged command in your terminal: plugged list, ports, issues, and a report as Markdown, JSON or CSV

SAFE BY DESIGN
Plugged only reads. It never installs, updates or disables drivers, never changes power, USB or PCIe settings, never resets ports or devices, never writes to a disk, and never asks for administrator rights.

PRIVATE BY DESIGN
No account, no ads, no analytics, no telemetry. Plugged goes online only when you click Search online, which opens the search in your browser, and for the ping in live stats if you add it, to the server you choose. The Store version doesn't check for updates itself, because the Store installs them. Serial numbers and drive labels never leave your computer, and reports leave them out.

Dark and light themes that follow Windows. Free and open source under the GNU AGPL 3.0: github.com/TriptoAfsin/plugged
```

---

## Short description (shown on some surfaces, max 1,000)

```
See what's plugged into your computer, how it's connected, and whether it runs at full speed. USB, PCIe, NVMe, SATA, Bluetooth, displays and memory, each next to the link it really uses, with slow links, narrow PCIe slots, missing drivers and drive dropouts explained in plain words. Read-only, no account, no telemetry.
```

---

## What's new in this version (max 1,500)

```
First release on the Microsoft Store.

• The Store installs updates
• The plugged command works in any terminal
```

---

## Product features (up to 20, max 200 each)

```
Every device on your computer, grouped by connection or by kind
Running speed next to what each device can do: USB, PCIe generation and lanes, memory MT/s
Each RAM module with size, DDR type, slot, channel, maker and part number
Slow links, narrow PCIe slots, missing drivers and drive dropouts, explained in one sentence
Counters for devices, full-speed links, slow links, dropouts and driver problems
Port cards with a bar for each link, or a table view
Board view: CPU and chipset lanes, slots, and back panel, front panel or on the board
Find box and filter chips: USB, USB-C, PCIe, NVMe, SATA, Bluetooth, Display, Memory, Slow, Problems
Search online by model and hardware ID, never by your drive labels or serials
Live updates when something is plugged in or removed, and Scan (F5)
The plugged command: list, ports, issues, and Markdown, JSON or CSV reports
Optional live stats in the taskbar: network, CPU, memory, NVIDIA graphics, Bluetooth batteries and ping, with 20 presets
Read-only: never changes drivers, devices or settings, never asks for administrator rights
Dark and light themes that follow Windows
No account, no ads, no telemetry
Free and open source (AGPL 3.0)
```

---

## Screenshots (Desktop, upload in this order)

Upload from `screenshots/` (made from the real captures in `docs/screenshots` on 2026-11-27). Each one's caption (max 200) goes in the box under it.

| File | Caption |
|---|---|
| `01-cards.png` | `Every device next to the link it really uses, with a bar for each link` |
| `02-issues.png` | `Slow links, narrow PCIe slots, missing drivers and drive dropouts, with what to try` |
| `03-table.png` | `The table view: running speed beside rated speed for every device` |
| `04-board.png` | `Board view: which devices get lanes from the CPU and which share the chipset's link` |
| `05-placement.png` | `Where each device is plugged in: back panel, front panel or on the board` |
| `06-light.png` | `Dark and light themes that follow Windows` |

`tools/store_images.py --screenshots` writes them at 2560×1440 PNG. The Store accepts 1366×768 up to 3840×2160, and up to 10 screenshots. A shot of the memory modules would be a good addition.

---

## Store logos (optional)

From `logos/`:

| Slot | File |
|---|---|
| 9:16 poster art (720×1080 or 1440×2160) | `poster-art-1440x2160.png` (or `poster-art-720x1080.png`) |
| 1:1 box art (1080×1080 or 2160×2160) | `box-art-2160x2160.png` |
| 1:1 app tile icon (300×300) | `app-icon-300x300.png` |
| 1:1 (150×150) | `app-tile-150x150.png` |
| 1:1 (71×71) | `app-tile-71x71.png` |

If you skip these, the Store uses the logos inside the package.

---

## Search terms (up to 7, max 30 characters each)

```
usb speed
hardware info
device manager
pcie lanes
nvme
usb-c
ram info
```

---

## Additional information

| Field | Value |
|---|---|
| Copyright and trademark info | `© 2026 Tripto Afsin and contributors. Released under the GNU AGPL 3.0 or later.` |
| Additional license terms | `https://github.com/TriptoAfsin/plugged/blob/main/TERMS.md` (it points to the AGPL in LICENSE) |
| Developed by | `Tripto Afsin` |
| Applicable licence | **Use your own licence terms** and give the TERMS URL above. Plugged is AGPL, and the AGPL must apply to the copies people install. |
