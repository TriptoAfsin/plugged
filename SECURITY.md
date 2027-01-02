# Security policy

## Reporting a vulnerability

Please don't describe a security problem in a public issue, discussion or pull request.

[Report it privately on GitHub](https://github.com/TriptoAfsin/plugged/security/advisories/new) instead. Only you and the maintainer can see the report, and a fix can be worked on there before anything is public.

It helps to include:

- the Plugged version or commit, your operating system, and where you got Plugged (Releases page, Microsoft Store, Homebrew, Scoop and so on)
- the steps to reproduce it
- what someone could do with it
- a suggested fix, if you have one

Please open a separate report for each unrelated problem. Remove serial numbers and other personal details from logs, screenshots and exported reports first.

## Supported versions

Security fixes go into the [latest release](https://github.com/TriptoAfsin/plugged/releases/latest). Older versions don't get separate fixes, so please check that the problem is still there in the latest one.

## What counts

Examples of what to report privately:

- a way to make Plugged change a device, driver, disk or system setting: apart from Safe eject, it should only read
- a way to use the optional temperature sensor (`plugged-sensor`, a Windows service) for anything but reading the CPU temperature, or to gain rights through it or its set-up
- a way to get the updater to install something other than Plugged's own release
- a device, file or network reply that makes Plugged run code or gain extra rights
- serial numbers, volume labels or user names ending up in searches, logs or exports when they shouldn't

A warning from Windows Defender, SmartScreen or macOS about an unsigned download isn't a vulnerability. The [README](README.md#why-arent-the-downloads-signed) explains why it happens and how to check the file. Ordinary bugs belong in [issues](https://github.com/TriptoAfsin/plugged/issues).
