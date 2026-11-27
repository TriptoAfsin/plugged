# Plugged – Microsoft Store submission kit

Everything needed to fill in the Partner Center submission for **Plugged**, modelled on Kitab Reader's kit. Each file covers one section of the submission page, in the order Partner Center shows them.

| Partner Center section | File |
|---|---|
| Pricing and availability | [01-pricing-and-availability.md](01-pricing-and-availability.md) |
| Properties | [02-properties.md](02-properties.md) |
| Age ratings | [03-age-ratings.md](03-age-ratings.md) |
| Packages | [04-packages.md](04-packages.md) → `Plugged_<version>_x64.msix` from the Release workflow |
| Store listings (English) | [05-store-listing.md](05-store-listing.md) + `screenshots/` + `logos/` |
| Submission options | [06-certification-notes.md](06-certification-notes.md) |

For each later update, add `07-update-<version>.md` (then 08, 09 …) with the package, What's new, the certification note's first line and the changelog for that version, as Kitab's kit does.

## Folder contents

```
logos/          poster-art, box-art, app-icon, app-tile    optional Store logos
screenshots/    (not made yet) 2560×1440 framed captures   upload under Store listings → Screenshots (Desktop)
```

Both come from `python tools/store_images.py` (logos) and `python tools/store_images.py --screenshots` (screenshots). The packages aren't kept here: take them from the Release workflow's `plugged-msstore` artifact.

## Before the first submission

- [x] **Reserve the name.** Reserved as **Plugged** on 2026-11-27; submit by 2027-02-27 or the reservation lapses. Partner Center → Apps and games → New product → MSIX or PWA app → reserve **Plugged**. If it's taken, reserve another (for example "Plugged – Hardware Inspector") and use it for `DisplayName` in the manifest and the product name below.
- [x] **Check the package identity** (matches the manifest as of 2026-11-27) (Product management → Product identity) against `packaging/windows/msix/AppxManifest.xml`:
      `Identity Name` (the manifest guesses `TriptoAfsin.Plugged`), `Publisher` (`CN=83EC5113-24EF-4718-9965-289BB530FA30`, the TriptoAfsin account's, the same as Kitab Reader's) and `PublisherDisplayName` (`TriptoAfsin`). Change the manifest if any differ, and fill in the table below.
- [x] **Real screenshots** (captured 2026-11-27; framed in `screenshots/`). `docs/screenshots` are mockups with sample data (their status bar says "Mockup · sample data"). The Store requires screenshots of the real app. Capture the real window (cards, Issues, table, light theme), put the captures in `docs/screenshots` or point `SCREENS` in `tools/store_images.py` at them, and run `python tools/store_images.py --screenshots`.
- [x] **Push `PRIVACY.md` to `main`**: the listing's privacy policy URL points there.
- [ ] **Test the package once on this PC** (Developer Mode on, every other Plugged window closed):
      `Add-AppxPackage -Register dist\msix\AppxManifest.xml`. Check that devices, memory modules and live updates appear as in the installed build, and that `plugged list` works in a new terminal.
- [ ] **Update check (F60), when it lands:** the Store version must not check GitHub for updates (the Store brings them). Kitab detects the package with `GetCurrentPackageFullName` (`kitab_os::packaged()`); do the same, and keep the listing's privacy text true.

## Package identity (from Partner Center)

| Field | Value |
|---|---|
| Package/Identity/Name | `TriptoAfsin.Plugged` |
| Package/Identity/Publisher | `CN=83EC5113-24EF-4718-9965-289BB530FA30` |
| PublisherDisplayName | `TriptoAfsin` |
| Package Family Name | `TriptoAfsin.Plugged_py9gkaefmesmp` |
| Store ID | `9P38FWN441Z7` |
| Store link | https://apps.microsoft.com/detail/9P38FWN441Z7 (live once the first submission is certified) |
