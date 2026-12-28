# Privacy Policy

**Plugged** · Effective 27 November 2026 · Applies to every version: the Windows installer and portable zip, the Microsoft Store app, the macOS app and Homebrew cask, the Linux packages (deb, rpm, AppImage, Flatpak) and the `plugged` command.

Plugged is a hardware inspector that runs entirely on your computer. It is made by Tripto Afsin ("we") and published as open source at https://github.com/TriptoAfsin/plugged. This policy explains what Plugged does with information about you and your computer. The short version: **we don't collect anything.**

## 1. What we collect

Nothing. Plugged has no accounts, no sign-in, no telemetry, no analytics, no crash reporting and no advertising. We have no server that receives data from Plugged, so we hold no personal data about you.

## 2. What Plugged reads on your computer

To show what's plugged in, Plugged reads, **without changing anything**:

- the device list and device properties the operating system reports (names, makers, vendor and product IDs, driver names and versions, problem codes);
- USB, PCIe, SATA, NVMe, Bluetooth and display link speeds and capabilities;
- the firmware's hardware tables (SMBIOS/DMI): the motherboard model, the processor model, memory modules and expansion slots;
- battery levels that devices report, and whether paired Bluetooth devices are connected.

OS device IDs and raw properties may contain serial numbers, drive labels and similar identifiers. They can appear in JSON reports and Remote view. Check reports before sharing them.

## 3. What Plugged stores

One small settings file on your computer, `settings.json`, holding:

- where the window was and its size;
- the Board view you last used;
- where you said devices are plugged in (back panel, front panel or on the board), keyed by port;
- names you gave devices;
- the Fleet folder you chose, if any, and whether this computer puts its report there;
- the update check: whether it's on, when it last got an answer, the latest version and its notes, and a version you chose to skip.

| Platform | Location |
|---|---|
| Windows | `%APPDATA%\Plugged` (the Microsoft Store version keeps it in its own package folder, removed when you uninstall). The portable zip keeps it in a `data` folder beside `plugged.exe`; copies from Scoop or the install script use `%APPDATA%\Plugged` |
| macOS | `~/Library/Application Support/io.github.TriptoAfsin.Plugged` |
| Linux | `$XDG_CONFIG_HOME/plugged` (usually `~/.config/plugged`; inside the sandbox for Flatpak) |

Beside it, `events.json` holds the Log tab's events and drive dropouts from the last 30 days: when a device connected, disconnected, dropped out or changed speed, with its name, port and speed (no serial numbers or drive labels). Log › Clear history empties it.

**Fleet (off unless you turn it on).** If you choose a Fleet folder and tick "Put this computer's report here", Plugged writes this computer's report (its name, devices, speeds and issues; no serial numbers or drive labels) into that folder whenever something is plugged in or out, so that other computers you run can read it. The folder is yours: Plugged sends nothing over the network itself, and whoever can open the folder can read the reports.

Delete the files and Plugged forgets. Reports and the `plugged report` command write only to the file or terminal you choose.

## 4. When Plugged goes online

**Remote view, off unless you start it.** Starting a Host or Guest session creates a temporary Iroh endpoint. By default, Iroh publishes the endpoint ID and relay address so peers can find each other. To skip public discovery and public relays, both people must enter the same custom HTTPS relay. Either way, Iroh tries to connect directly. Peers may learn each other’s IP addresses before the passcode check. Relays can see connection metadata such as IP addresses, endpoint IDs, timing and traffic volume, but not the encrypted passcode or hardware data.

Anyone with the Host ID and passcode can join while the invitation is open. Only one Guest can join. The Host sends the current unfiltered hardware snapshot, including raw properties and OS IDs, and sends updates on changes and rescans. Plugged does not send the Host’s saved settings or event log. The Guest can copy and export what they see. Plugged does not save the remote session in local history, send it to Fleet or expose it through MCP. Stop sharing or disconnect to end the session. Plugged does not save the invitation or reconnect automatically. Copies or exports either person made can outlast the session.

**Links.** Plugged hands a web address to your browser when you click one of these:

- **Search online**: opens a search for the selected device's model and hardware ID on the engine you choose (Google, DuckDuckGo, Bing or devicehunt.com). The query never contains serial numbers, drive labels or user names.
- **About → GitHub repository, Report an issue, Releases, Privacy, Terms, Download**: opens the project's pages on GitHub.

Once your browser opens those sites, their own privacy policies apply, not this one.

**Update check, on unless you turn it off.** Ten seconds after Plugged opens if the last answer is more than a day old, and then once a day while it stays open, Plugged asks three places at once for the latest release's number and notes: Plugged's website (`plugged.t21.dev/latest.json`), GitHub's public API (`api.github.com/repos/TriptoAfsin/plugged/releases/latest`) and GitHub's latest-release page (`github.com/TriptoAfsin/plugged/releases/latest`, only to see which version it points to). Asking all three means one of them being down, busy or behind doesn't matter. The requests carry nothing about you or your devices; Cloudflare (which hosts the website) and GitHub see your IP address, as with any web request. Turn it off in About › Check for updates once a day; Check now still works when you press it. **Updates install by themselves, unless you turn it off.** Where Plugged can install itself (the Windows installer, the Windows portable zip, macOS and the Linux AppImage), a check that finds a newer version downloads it from the release on GitHub (`github.com/TriptoAfsin/plugged/releases`), checks it against the release's SHA-256 checksums, and installs it when Plugged quits or you press Restart now. The installed Windows version asks for administrator permission at that point; Plugged itself never runs elevated. Turn it off in Settings › Updates › Install updates automatically; Install still works when you press it. The Scoop and Homebrew versions never replace themselves (the package manager would lose track of them): they offer their update command (`scoop update plugged`, `brew upgrade --cask plugged`) to copy. The .deb, .rpm and tarball open the release page in your browser. **The Microsoft Store and Flatpak versions don't check at all**: the Store or Flatpak brings their updates.

## 5. Stores and package managers

When you get Plugged from the Microsoft Store, Homebrew, Flathub or GitHub Releases, that service may collect information about the download under its own privacy policy (for example, Microsoft provides publishers with aggregate, anonymous install and crash statistics). We don't receive anything that identifies you.

## 6. Permissions

Plugged never asks for administrator or root rights. On Windows, the Microsoft Store version declares `runFullTrust`, which every classic desktop app needs in order to read the device list; it uses it only for the read-only queries above. If a value needs elevated rights to read, Plugged shows "Needs administrator rights" instead.

## 7. Children

Plugged collects no personal data from anyone, including children under 13 (or the age set by your local law).

## 8. Your rights

Because we hold no personal data about you, there is nothing for us to access, correct, export or delete. Data protection laws such as the GDPR and the CCPA still give you rights, and you can ask us about them at any time using the contact below.

## 9. Security

Plugged accepts a remote Guest only while you are sharing. Five wrong passcodes cancel an invitation. The Guest can ask for a read-only scan but cannot run commands or control devices. To report a security problem, open an issue saying you have one (without the details) and we'll arrange a private way to receive them.

## 10. Changes

If this policy changes, the new version will be published here with a new effective date, and the change will be listed in the [changelog](CHANGELOG.md). Earlier versions remain in the repository's history.

## 11. Contact

Open an issue at https://github.com/TriptoAfsin/plugged/issues.
