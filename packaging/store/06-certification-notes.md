# Submission options → Notes for certification

Paste this into **Notes for certification**. Reviewers read it before testing. It answers the usual questions about full trust, device access and administrator rights before they come up.

```
Plugged is a desktop hardware inspector. It lists the devices connected to the PC (USB, PCIe, NVMe and SATA storage, Bluetooth, displays, audio, network and memory) next to the link speed each one actually uses, and explains slow links, missing drivers and drive dropouts. It needs no account or sign-in and ships no content.

Read-only: Plugged never installs, updates or disables drivers, never changes device, power, USB or PCIe settings, never resets a port or device, never writes to a disk and never asks for administrator rights. Values that would need administrator rights are shown as "Needs administrator rights" instead.

runFullTrust: Plugged is a Win32 desktop app written in Rust, not UWP. It draws its window with Direct3D 11 (GPUI). It needs full trust because it reads the device tree with Win32 APIs that aren't available inside the AppContainer sandbox: the Configuration Manager API (CfgMgr32: device list, properties, and plug and unplug notifications), read-only USB hub queries (DeviceIoControl on hub interfaces, for each port's connection speed), and the SMBIOS table (GetSystemFirmwareTable, for memory modules). It installs no drivers, services or scheduled tasks. The package declares one startup task (windows.startupTask), off by default: it starts Plugged in the tray at sign-in only after the user turns on Settings > Startup > Start when I sign in. Settings > Live stats (also off by default) shows a small window of Plugged's own over the taskbar with network, CPU, memory, disk, GPU and Bluetooth battery readings from read-only Windows APIs; it doesn't modify the taskbar or Explorer. CPU temperature is shown only if the user already runs Argus, HWiNFO or Core Temp, which Plugged asks for it; it installs no driver of its own.

How to test:
1. Launch Plugged from Start. The window lists the PC's devices, grouped by connection, with the counters (devices, full speed, slow links, dropouts, no driver) at the top.
2. Plug in a USB drive, mouse or other device. It appears on its own, without a refresh; unplug it and it goes away. Press F5 to scan for hardware changes.
3. Click a device to see its detail panel (port, running and capable speed, IDs, driver). Click Search online: the default browser opens a search for the device's model and hardware ID.
4. Press Ctrl+F and type part of a device name to filter the list. Switch between the cards and table views in the title bar.
5. Open a terminal and run: plugged list. The command prints the same device list.

Network: Plugged makes no network requests unless the user asks for them. It does not check for updates (the Store handles them). It goes online when the user clicks Search online, which opens the search in their browser, and if the user adds Ping to the live stats (off by default): it then sends an ordinary ping to the server they chose every 2 to 60 seconds while the live stats are visible, and for a Valve game reads Valve's public server list. An address the user types is checked and confirmed first. No analytics or telemetry, no data collection.

Privacy policy: https://github.com/TriptoAfsin/plugged/blob/main/PRIVACY.md
Source code (AGPL-3.0): https://github.com/TriptoAfsin/plugged
```

## Other options on this page

| Setting | Choose |
|---|---|
| Publishing hold options | **Publish this submission as soon as it passes certification** (or "Don't publish until I select Publish now" if you want to time it with a GitHub release) |
| Restricted capabilities justification | See below |

## Restricted capabilities → "Why do you need the runFullTrust capability?"

The box has a character limit. Paste this one (under 150 characters):

```
Win32 hardware inspector (Rust, Direct3D). Reads the device tree via CfgMgr32 and USB hub queries. Read-only, no admin, no drivers or services.
```

More options, all under 150:

```
Win32 app, not UWP. Lists connected devices and their link speeds using CfgMgr32, SMBIOS and USB hub APIs. Changes nothing, needs no admin.
```
```
Desktop device inspector. Needs Win32 device APIs (CfgMgr32, USB hub, SMBIOS) to read link speeds. Read-only; installs no drivers or services.
```

Longer, if the box allows it (about 400):

```
Plugged is a Win32 desktop application written in Rust, packaged as MSIX, not a UWP app. It needs full trust to read the device tree and its change notifications through the Configuration Manager API (CfgMgr32), each USB port's connection speed through read-only USB hub queries, and memory modules from the SMBIOS table. It only reads: no administrator rights, drivers or services.
```

Full version, for the Notes for certification box or to reply to a reviewer's question:

```
Plugged is a Win32 desktop application written in Rust, packaged as MSIX. runFullTrust is required because it is a standard desktop executable, not a UWP app, and its core function uses Win32 device APIs that are not available inside the AppContainer sandbox:

1. Device list: the Configuration Manager API (CfgMgr32) lists present devices and reads their properties (name, bus, IDs, driver, problem code, PCIe link speed and width), and CM_Register_Notification reports devices being plugged in and removed.
2. USB speeds: read-only queries (DeviceIoControl with USB hub information IOCTLs) on USB hub interfaces return each port's connection speed.
3. Memory: GetSystemFirmwareTable reads the SMBIOS table for each memory module's size, type, speed, slot and part number.
4. Bluetooth: paired devices, their connection state and battery level come from the same CfgMgr32 device properties.
5. Drawing: the window is drawn with Direct3D 11 through the GPUI framework.
6. Device Manager: a button opens Windows' own Device Manager, so the user makes any change there themselves.

Plugged never changes a device, driver or setting, never writes to a disk and never asks for administrator rights. It installs no drivers, services or scheduled tasks. The package declares one startup task (windows.startupTask), off by default: it starts Plugged in the tray at sign-in only after the user turns on Settings > Startup > Start when I sign in. Settings > Live stats (also off by default) shows a small window of Plugged's own over the taskbar with network, CPU, memory, disk, GPU and Bluetooth battery readings from read-only Windows APIs; it doesn't modify the taskbar or Explorer. CPU temperature is shown only if the user already runs Argus, HWiNFO or Core Temp, which Plugged asks for it; it installs no driver of its own. It makes no network requests unless the user starts a search or adds the optional ping, collects no data and needs no account.

The source code is public: https://github.com/TriptoAfsin/plugged
```
