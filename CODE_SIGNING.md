# Code signing policy

**Status, 29 December 2026: Plugged's Windows downloads aren't signed yet.** We're applying to the [SignPath Foundation](https://signpath.org), which signs open source projects for free. This page describes how signing will work if Plugged is accepted, and will be updated when that changes.

Once Plugged is accepted: Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).

## What will be signed

- `plugged.exe`, in the installer and in the portable zip
- `plugged-sensor.exe`, the optional temperature sensor, in both
- the Windows installer, `Plugged_<version>_x64_setup.exe`

Windows will show **SignPath Foundation** as the publisher of these files. Only files built from this repository's source by its [release workflow](.github/workflows/release.yml) on GitHub Actions will be signed, never a build from someone's own computer.

The Microsoft Store version is signed by Microsoft. The macOS and Linux downloads aren't covered by this policy. Every file on the [releases page](https://github.com/TriptoAfsin/plugged/releases) can be checked against `SHA256SUMS.txt` in the same release.

## Team roles

| Role | Who | What they do |
|---|---|---|
| Author (committer) | [@TriptoAfsin](https://github.com/TriptoAfsin) | Can change the source code directly |
| Reviewer | [@TriptoAfsin](https://github.com/TriptoAfsin) | Reviews every pull request from anyone else before it's merged |
| Approver | [@TriptoAfsin](https://github.com/TriptoAfsin) | Approves each release by hand before it's signed |

Everyone with one of these roles must use multi-factor authentication on GitHub and SignPath.

## Privacy

Plugged has no telemetry and no accounts. It goes online by itself only to check for updates and download them, and both can be turned off. The [Privacy Policy](PRIVACY.md) lists every connection.

## Uninstalling

- **Installer:** Windows Settings › Apps › Installed apps › Plugged › Uninstall.
- **Portable zip:** quit Plugged and delete its folder. If you added the temperature sensor, remove it first in Settings › Live stats, or later under Installed apps.
- **Scoop:** `scoop uninstall plugged`
- **Install script:** run it again with `-Uninstall`, as shown in the [README](README.md#install).

## Reporting a problem

If a signed file looks wrong or you think it's harmful, [report it privately](https://github.com/TriptoAfsin/plugged/security/advisories/new). [SECURITY.md](SECURITY.md) says what to include. You can also report misuse of the certificate to SignPath at support@signpath.io.
