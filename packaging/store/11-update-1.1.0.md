# Update 1.1.0

If 1.0.1 isn't in the Store yet, submit this one instead (then also paste [What's new in 1.0.1](10-update-1.0.1.md#whats-new-in-this-version) under this version's list).

## Packages

Remove the older `.msix` files and upload both (version `1.1.0.0`):

- `Plugged_1.1.0_x64.msix` (Release run's `plugged-msstore` artifact)
- `Plugged_1.1.0_arm64.msix` (`plugged-msstore-arm64` artifact)

## What's new in this version

```
• New: live stats in the taskbar. Upload, download, CPU, memory, and an NVIDIA card's load and temperature, beside the clock. Turn it on in Settings › Live stats
• Choose the values, one or two rows, colours, text size and how often they update. It hides behind full-screen games and reads nothing while hidden
• New: Start when I sign in, in Settings › Startup, now works in the Store version
• With live stats on, closing the window keeps Plugged in the tray
```

## Notes for certification

Paste [06-certification-notes.md](06-certification-notes.md), and add:

> New in 1.1.0: the package declares a startup task (windows.startupTask), off by default. It starts Plugged in the tray at sign-in only after the user turns on Settings › Startup › Start when I sign in. Settings › Live stats (off by default) shows a small window of Plugged's own over the taskbar with network, CPU, memory and GPU readings from documented, read-only Windows APIs; it does not modify the taskbar or Explorer.

If 0.9.9 or later was never submitted, start with the line in [07-update-0.9.9.md](07-update-0.9.9.md#notes-for-certification) about the native Arm64 package.
