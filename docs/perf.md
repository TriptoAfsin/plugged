# Performance

How Plugged's memory and CPU are measured, and what changed them. Budgets are in SPECIFICATION.md §2.

## Method

Release build (`cargo build --release -p plugged`), a fresh settings folder (`APPDATA` pointed at an empty folder), the default 1080×680 window. Sampled from outside with PowerShell's `Get-Process`: 15 s after start, then CPU over 30 s with the window visible and 30 s minimised. CPU is the share of one core.

Machine: Windows 11, AMD Radeon integrated graphics and an NVIDIA GeForce RTX 5070 (gpui uses the first adapter, here the NVIDIA card), 24 logical CPUs.

## 30 November 2026: gpui patches and app fixes

| | Idle CPU, visible | Idle CPU, minimised | Working set | Private | Threads |
|---|---|---|---|---|---|
| 0.5.0 | 1.69 % | 3.18 % | 83 MB | 122 MB | 90 |
| After (two runs) | 0.05–0.10 % | 0.10 % | 77 MB | 120 MB | 90 |
| After, forced software rendering (`PLUGGED_GPU=test-fallback`) | | | 76 MB | 84 MB | 35 |

- **Where the idle CPU went:** not Plugged. A temporary counter showed no `render()` call in 30 idle seconds. gpui's vsync thread woke every window on every display refresh. Frames on demand (tools/patch_gpui.py) lets it rest until something changes.
- **Where the memory is:** the Direct3D 11 device, the GPU driver (most of the 90 threads are the NVIDIA driver's; with WARP there are 35) and DirectWrite. Plugged's own data is a few MB. Two swap-chain buffers instead of three saved about 3 MB here, because the NVIDIA card keeps them in its own memory; on integrated graphics they are in system memory and the saving is larger (Kitab Reader measured 113 → 87 MB on NVIDIA and 198 → 149 MB on AMD for the same patch with path textures).
- **The 40 MB budget** isn't reachable with a GPU-drawn window on Windows: an empty gpui window's floor is about 85–115 MB private, depending on the GPU.
- App fixes in the same round: the filtered device list is rebuilt only when the devices, the find box or the filters change (it was every frame, with the find text parsed once per device); Linux reads `pci.ids` and `usb.ids` once per run instead of on every plug-in; the Leftovers tab drops its list when another tab shows.

## 2 December 2026: UI scale (Zoom patch)

At 100 % the Zoom patch does nothing extra: one float comparison per input event, and the scale factor and viewport are computed as before. At other scales the renderer draws the same scene with a larger scale factor (glyphs and icons are rasterised once per size, as for a high-DPI display). Nothing new runs while idle.

## 29 December 2026: `plugged tui` and `plugged watch`

Both sleep until a key, a resize or the system's own device notification; there's no timer. `plugged tui` on this machine (43 devices, Windows, ConPTY): 0 ms of CPU in 10 idle seconds, 15 MB of memory. In an Ubuntu 24.04 container: 10 ms or less in 12 s, 3.6 MB (a prototype with the same loop).

Ratatui makes the Windows command 2.0 → 2.5 MB (`plugged-cli.exe`). The static Linux command is 4.3 MB. On macOS and Linux the app holds the command too, so it grows by about as much.

## 2 January 2027: live stats in the taskbar (F66)

Release build, started with `--tray`, all six values, one reading a second, on the machine above with a game running. CPU is the share of one core, both programs measured over the same seconds.

| | CPU, strip shown (30 s) | CPU, behind a full-screen game (15 s) | Working set | Private |
|---|---|---|---|---|
| Plugged 1.1.0 | 0.31 % | 0 ms | 84 MB | 171 MB |
| TrafficMonitor (six values, one a CPU temperature, every 1.5 s) | 2.71 % | 2.3–2.6 % | 51 MB | 152 MB |

The strip has its own thread and GDI drawing, so the gpui window stays asleep. Most of Plugged's memory is that window (see above), not the strip: the same strip alone, as a prototype, took 22 MB private. With live stats off there's no thread, window or reading.

### 1.2.0: presets, more values, only the live stats

Same machine, a game running. The strip drew off the edge of the screen, so the game stayed in front; the work is the same. Process cycles over 12 s (TrafficMonitor: 96 s), as a share of one core.

| | CPU | Working set | Private |
|---|---|---|---|
| 1.1.0, in the tray, six values | 0.31–0.35 % | 84–91 MB | 170–172 MB |
| 1.2.0, in the tray, same values | 0.21–0.34 % | 85–92 MB | 171–173 MB |
| 1.2.0, only the live stats, same values | 0.15 % | 37 MB | 24 MB |
| 1.2.0, only the live stats, Classic (with CPU temperature) | 0.15 % + 0.04 % Argus's helper | 37 + 12 MB | 24 + 3 MB |
| 1.2.0, only the live stats, all 16 values | 0.34 % + 0.04 % Argus's helper | 48 + 12 MB | 30 + 3 MB |
| TrafficMonitor | 3.0 % | 50 MB | 152 MB |

Hidden behind a full-screen game, only the live stats takes no measurable CPU, 13 MB of working set and 3 MB private. Argus's helper is closed then.

What one value costs, each second unless it says otherwise (`costs` in `windows/background.rs`), as a share of one core:

| Value | CPU |
|---|---|
| CPU | 0.0004 % |
| Memory | 0.0001 % |
| Network (was 0.117 %: it listed every adapter each time) | 0.0093 % |
| NVIDIA load | 0.0223 % |
| NVIDIA temperature, memory | 0.0001 % each |
| Disk activity | 0.0051 % |
| CPU and drive temperature, without the helper | 0.0062 % |
| Bluetooth, once a minute | 0.0022 % |
| Free space (once a minute), ping (every 5 s) | too little to measure |

The rest of the strip's CPU is drawing it. Nothing was left out for its cost.

The patches and their off switches are described in tools/patch_gpui.py.
