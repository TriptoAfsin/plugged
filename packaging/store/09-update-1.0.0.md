# Update 1.0.0

If 0.9.10 isn't in the Store yet, submit this one instead (then also paste [What's new in 0.9.10](08-update-0.9.10.md#whats-new-in-this-version) under this version's list).

## Packages

Remove the older `.msix` files and upload both (version `1.0.0.0`):

- `Plugged_1.0.0_x64.msix` (Release run's `plugged-msstore` artifact)
- `Plugged_1.0.0_arm64.msix` (`plugged-msstore-arm64` artifact)

## What's new in this version

```
• Ports have names you can find, such as "Rear USB · port 3", grouped by where they are
• When a device is slow because of its port, the advice names a free port that's faster
• After Safe eject, a clear "Safe to unplug"; you can also eject drives from the tray menu
• Device history: when each device was connected, ejected or dropped out in the last 30 days. It stays on this computer, and you can turn it off
• Right-click menu on devices, Copy details without serial numbers, and a table you can sort
• Scrollbars, full keyboard use, three densities, quiet hours for notifications, and an Animations switch
• Fixed: 100 Mbps network adapters got a warning about a slow link at their full speed
```

## Notes for certification

Paste [06-certification-notes.md](06-certification-notes.md). If 0.9.9 was never submitted, start with the line in [07-update-0.9.9.md](07-update-0.9.9.md#notes-for-certification) about the native Arm64 package.
