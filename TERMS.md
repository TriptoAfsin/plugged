# Terms of Use

**Plugged** · Effective 27 November 2026

These terms cover your use of Plugged, the hardware inspector published at https://github.com/TriptoAfsin/plugged by Tripto Afsin ("we"), in every form it is distributed: the Windows installer and portable zip, the Microsoft Store app, the macOS app and Homebrew cask, the Linux packages and the `plugged` command. By installing or using Plugged you agree to them.

## 1. Licence

Plugged is free and open-source software, licensed under the **GNU Affero General Public License, version 3 or later** ([LICENSE](LICENSE)). The licence lets you use, study, share and change Plugged, including commercially, as long as you follow its conditions (for example, sharing the source of versions you distribute or offer over a network). Third-party components keep their own licences, listed in [NOTICE](NOTICE).

These terms add nothing that restricts the rights the AGPL gives you. If anything here seems to conflict with the AGPL, the AGPL wins.

## 2. Price

Plugged is free. There are no purchases, subscriptions, ads or accounts.

## 3. What Plugged does, and doesn't do

Plugged **reads** information about your hardware and shows it. By design it does not install, update, disable or remove drivers, change firmware, registry, power, USB or PCIe settings, reset devices, or write to disks. One part is different, and only there if you add it: the temperature sensor for Windows installs a small service and, if needed, the PawnIO driver by namazso, under its own licence. The only state-changing action planned is Safe eject, which will ask the operating system to eject a drive the same way the system's own eject button does.

What Plugged shows (speeds, lane counts, where a device is plugged in, issues and advice) comes from what the operating system and firmware report, plus Plugged's own rules and guesses. It can be incomplete or wrong: firmware often misreports port locations, and some values aren't reported at all. Use it as a guide, and check your hardware's manual before you open your computer or buy parts.

## 4. No warranty

Plugged is provided **"as is", without warranty of any kind**, express or implied, including merchantability, fitness for a particular purpose and non-infringement, to the extent the law allows. See sections 15 and 16 of the [AGPL](LICENSE).

## 5. Limitation of liability

To the extent the law allows, we are not liable for any damages arising from using or being unable to use Plugged, including lost data, hardware damage, or decisions made from what it shows, even if we were told such damage was possible. Some places don't allow these limits, so they may not all apply to you.

## 6. Searches and links

"Search online" and the links in the About card open third-party websites (search engines, devicehunt.com, GitHub) in your browser. Those sites have their own terms and privacy policies; we don't control them.

## 7. Names and trademarks

Device, maker and product names Plugged shows (for example NVIDIA, AMD, Intel, Samsung, MSI) belong to their owners and are shown only to identify your hardware. Plugged is not affiliated with or endorsed by them, by Microsoft, or by WhatCable, which inspired it. "Plugged" and its icon identify this project; forks are welcome under the AGPL but should use a different name and icon so people can tell them apart.

## 8. Stores

If you got Plugged from the Microsoft Store, Homebrew, Flathub or another store, that store's own terms also apply to the download and to how it delivers updates. For the Microsoft Store copy, these terms and the AGPL are the licence terms for the app.

## 9. Privacy

Plugged collects no personal data. See the [Privacy Policy](PRIVACY.md).

## 10. Changes

We may update these terms. The new version will be published here with a new effective date and listed in the [changelog](CHANGELOG.md). Using a version released after the change means you accept the terms that came with it; the AGPL rights you received with any copy stay yours.

## 11. Contact

Open an issue at https://github.com/TriptoAfsin/plugged/issues.
