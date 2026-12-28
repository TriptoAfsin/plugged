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

The patches and their off switches are described in tools/patch_gpui.py.

## Remote view (F45)

On Windows x64, `cargo build --release --workspace --locked` with Rust 1.101 produced 14.4 MB of executables before F45 (app and console command combined). Linking Iroh into both took that to 36.5 MB. Optimising for size with thin LTO gave 27.2 MB. With `opt-level = "z"` and fat LTO, the app and command totalled 21.3 MB. Remote view starts its worker and opens sockets only when someone starts or joins a session.

With sharing off, compared with `461f12c` on the same machine:

- Windows x64: PowerShell `Measure-Command` around `plugged summary --json` took 1.08 s before and 1.12 s after (median of three warm runs). That includes process startup, a full probe and JSON output. This machine had 212 device rows with `list --all`, 26 visible, not the 100-device workload in the scan budget.
- Linux x64: the first frame with populated cards took about 830 ms before and 800 ms after. Measured from launch to a 60 fps screen capture of a 1080 × 680 window, with a fresh settings and shader cache for each build. Both exceeded 400 ms under Xvfb with Mesa software rendering. This isn't a hardware-GPU measurement.
