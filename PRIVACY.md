# Privacy Policy

**Plugged** · Effective 2 January 2027 · Applies to every version: the Windows installer and portable zip, the Microsoft Store app, the macOS app and Homebrew cask, the Linux packages (deb, rpm, AppImage, Flatpak) and the `plugged` command.

Plugged is a hardware inspector that runs entirely on your computer. It is made by Tripto Afsin ("we") and published as open source at https://github.com/TriptoAfsin/plugged. This policy explains what Plugged does with information about you and your computer. The short version: **we don't collect anything.**

## 1. What we collect

Nothing. Plugged has no accounts, no sign-in, no telemetry, no analytics, no crash reporting and no advertising. We have no server that receives data from Plugged, so we hold no personal data about you.

## 2. What Plugged reads on your computer

To show what's plugged in, Plugged reads, **without changing anything**:

- the device list and device properties the operating system reports (names, makers, vendor and product IDs, driver names and versions, problem codes);
- USB, PCIe, SATA, NVMe, Bluetooth and display link speeds and capabilities;
- the firmware's hardware tables (SMBIOS/DMI): the motherboard model, the processor model, memory modules and expansion slots;
- battery levels that devices report, and whether paired Bluetooth devices are connected.

The OS also exposes serial numbers, drive labels and similar identifiers. Plugged never puts them in searches, and leaves them out of exported reports unless you ask for them ("Include serial numbers" in the Export menu, or `plugged report --json --ids`).

All of this stays in memory on your computer while Plugged runs. It is never uploaded.

## 3. What Plugged stores

One small settings file on your computer, `settings.json`, holding:

- where the window was and its size;
- the Board view you last used;
- where you said devices are plugged in (back panel, front panel or on the board), keyed by port;
- names you gave devices;
- your live stats choices (Windows), with the ping server and any address of your own you gave it;
- the Fleet folder you chose, if any, and whether this computer puts its report there;
- the update check: whether it's on, when it last got an answer, the latest version and its notes, and a version you chose to skip.

| Platform | Location |
|---|---|
| Windows | `%APPDATA%\Plugged` (the Microsoft Store version keeps it in its own package folder, removed when you uninstall). The portable zip keeps it in a `data` folder beside `plugged.exe`; copies from Scoop or the install script use `%APPDATA%\Plugged` |
| macOS | `~/Library/Application Support/io.github.TriptoAfsin.Plugged` |
| Linux | `$XDG_CONFIG_HOME/plugged` (usually `~/.config/plugged`; inside the sandbox for Flatpak) |

If you turn on **Start when I sign in** (off by default), Plugged adds one startup entry to your user account, and removes it when you turn it off.

Beside it, `events.json` holds the Log tab's events and drive dropouts from the last 30 days: when a device connected, disconnected, was ejected, dropped out or changed speed, with its name, port, speed and the system's ID for it (no drive labels; on some built-in cards that ID contains a serial number). A device's details show its own events from it. It stays on this computer. Log › Clear history empties it, and Settings › Log and data › Keep a history of devices turns it off.

**Fleet (off unless you turn it on).** If you choose a Fleet folder and tick "Put this computer's report here", Plugged writes this computer's report (its name, devices, speeds and issues; no serial numbers or drive labels) into that folder whenever something is plugged in or out, so that other computers you run can read it. The folder is yours: Plugged sends nothing over the network itself, and whoever can open the folder can read the reports.

Delete the files and Plugged forgets. Reports and the `plugged report` command write only to the file or terminal you choose.

## 4. When Plugged goes online

Plugged makes these network connections of its own: the update check, the ping in live stats if you add it, and one download if you add the temperature sensor, all below. Otherwise it only hands a web address to your browser when you click one of these:

- **Search online**: opens a search for the selected device's model and hardware ID on the engine you choose (Google, DuckDuckGo, Bing or devicehunt.com). The query never contains serial numbers, drive labels or user names.
- **About → GitHub repository, Report an issue, Releases, Privacy, Terms, Download**: opens the project's pages on GitHub.

Once your browser opens those sites, their own privacy policies apply, not this one.

**Update check, on unless you turn it off.** Ten seconds after Plugged opens if the last answer is more than a day old, and then once a day while it stays open, Plugged asks three places at once for the latest release's number and notes: Plugged's website (`plugged.t21.dev/latest.json`), GitHub's public API (`api.github.com/repos/TriptoAfsin/plugged/releases/latest`) and GitHub's latest-release page (`github.com/TriptoAfsin/plugged/releases/latest`, only to see which version it points to). Asking all three means one of them being down, busy or behind doesn't matter. The requests carry nothing about you or your devices; Cloudflare (which hosts the website) and GitHub see your IP address, as with any web request. Turn it off in About › Check for updates once a day; Check now still works when you press it. **Updates install by themselves, unless you turn it off.** Where Plugged can install itself (the Windows installer, the Windows portable zip, macOS and the Linux AppImage), a check that finds a newer version downloads it from the release on GitHub (`github.com/TriptoAfsin/plugged/releases`), checks it against the release's SHA-256 checksums, and installs it when Plugged quits or you press Restart now. The installed Windows version asks for administrator permission at that point; Plugged itself never runs elevated. Turn it off in Settings › Updates › Install updates automatically; Install still works when you press it. The Scoop and Homebrew versions never replace themselves (the package manager would lose track of them): they offer their update command (`scoop update plugged`, `brew upgrade --cask plugged`) to copy. The .deb, .rpm and tarball open the release page in your browser. **The Microsoft Store and Flatpak versions don't check at all**: the Store or Flatpak brings their updates.

**Ping in the live stats (Windows), off until you add it.** If you add Ping to the live stats in the taskbar, Plugged sends a small ICMP echo request (an ordinary ping) to the server you choose and to your own router, every 2 to 60 seconds as you set, and only while the live stats can be seen. The servers are public ones (Cloudflare, Google, Quad9, OpenDNS, AdGuard), Epic Games', Blizzard's and Valve's, Amazon's data centres (also used for Valorant), or an address you type and confirm. For Counter-Strike 2, Dota 2 and Deadlock, Plugged first reads Valve's public list of servers (`api.steampowered.com`), and when you open that list in Settings it pings each place once to sort them. The requests carry nothing about you or your devices; the server you ping, and Valve, see your IP address, as with any connection. Remove Ping from the live stats to stop it. The Microsoft Store version has it too.

**Temperature sensor (Windows), only if you add it.** If the PawnIO driver isn't on your computer yet, adding the sensor downloads its installer once from its author's releases on GitHub (`github.com/namazso/PawnIO.Setup`); GitHub sees your IP address. The Microsoft Store version never does this. Temperatures, whether from the sensor, Argus, HWiNFO or Core Temp, stay on your computer.

## 5. Stores and package managers

When you get Plugged from the Microsoft Store, Homebrew, Flathub or GitHub Releases, that service may collect information about the download under its own privacy policy (for example, Microsoft provides publishers with aggregate, anonymous install and crash statistics). We don't receive anything that identifies you.

## 6. Permissions

Plugged never asks for administrator or root rights. On Windows, the Microsoft Store version declares `runFullTrust`, which every classic desktop app needs in order to read the device list; it uses it only for the read-only queries above. If a value needs elevated rights to read, Plugged shows "Needs administrator rights" instead.

## 7. Children

Plugged collects no personal data from anyone, including children under 13 (or the age set by your local law).

## 8. Your rights

Because we hold no personal data about you, there is nothing for us to access, correct, export or delete. Data protection laws such as the GDPR and the CCPA still give you rights, and you can ask us about them at any time using the contact below.

## 9. Security

Plugged has no network service, makes no connection other than the update check, downloading an update it found the ping you add yourself and the sensor's driver if you add it, and stores only the settings file above. Its source code is public, so anyone can check what it does. To report a security problem, [send it privately on GitHub](https://github.com/TriptoAfsin/plugged/security/advisories/new); [SECURITY.md](SECURITY.md) says what to include.

## 10. Changes

If this policy changes, the new version will be published here with a new effective date, and the change will be listed in the [changelog](CHANGELOG.md). Earlier versions remain in the repository's history.

## 11. Contact

Open an issue at https://github.com/TriptoAfsin/plugged/issues.
