# Update 1.0.1

If 1.0.0 isn't in the Store yet, submit this one instead (then also paste [What's new in 1.0.0](09-update-1.0.0.md#whats-new-in-this-version) under this version's list).

## Packages

Remove the older `.msix` files and upload both (version `1.0.1.0`):

- `Plugged_1.0.1_x64.msix` (Release run's `plugged-msstore` artifact)
- `Plugged_1.0.1_arm64.msix` (`plugged-msstore-arm64` artifact)

## What's new in this version

```
• Fixed: the network adapter and audio of some docks, such as the Surface Thunderbolt 4 Dock, were missing
• Fixed: a USB device that failed to start (Code 43) was hidden and not counted as a problem
• Fixed: speakers and docks from Microsoft were shown as microphones
• Fixed: graphics cards that use fewer PCIe lanes at rest were shown as slow. You now get a note that says how to check
```

## Notes for certification

Paste [06-certification-notes.md](06-certification-notes.md). If 0.9.9 or later was never submitted, start with the line in [07-update-0.9.9.md](07-update-0.9.9.md#notes-for-certification) about the native Arm64 package.
