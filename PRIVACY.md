# Privacy

Plugged runs on your computer and keeps what it finds there. This page says exactly what it does with your data.

- **Your device list stays on your computer.** Plugged reads the devices Windows, macOS or Linux reports and never uploads them.
- **No telemetry.** Plugged does not collect usage data, analytics or crash reports, and has no accounts.
- **Search online, only when you click it.** It opens a search in your browser (Google, DuckDuckGo, Bing or a hardware-ID site, your choice) for the device's model and hardware ID. Serial numbers, drive labels and user names are never part of the search.
- **Updates.** Plugged doesn't check for updates yet. When it does (planned: at most once a day, and it can be turned off), the request will carry nothing about you or your devices. **The Microsoft Store and Flatpak versions won't check at all**: the Store or Flatpak brings their updates.
- **Reports and the `plugged` command** write only where you tell them to. Reports leave out serial numbers and drive labels.
- **What Plugged stores:** where its window was and how big, the Board view you last used, and where you said devices are plugged in (front, back or on the board), in a small `settings.json` on this computer. Delete it and Plugged forgets.

| Platform | Settings folder |
|---|---|
| Windows | `%APPDATA%\Plugged` (the Microsoft Store version keeps it in its own package folder, removed when you uninstall) |
| macOS | `~/Library/Application Support/io.github.TriptoAfsin.Plugged` |
| Linux | `$XDG_CONFIG_HOME/plugged` (usually `~/.config/plugged`) |

Questions: open an issue at https://github.com/TriptoAfsin/plugged/issues.
