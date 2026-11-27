# Packages

Upload **`Plugged_<version>_x64.msix`** (version `<version>.0`). Drag it onto the Packages page.

- It is **unsigned on purpose**. The Store signs MSIX packages itself.
- Partner Center reads the identity, version (`<version>.0`, e.g. `0.3.0.0`), architecture (`x64`) and capabilities from the file. Check that it shows **Windows 10 Desktop, min 10.0.17763.0**, and the identity you reserved (see [README.md](README.md)).
- Device family availability: **Windows 10/11 Desktop** only. Untick Xbox, Team and Holographic.
- The page will warn about the `runFullTrust` restricted capability. Every Win32 desktop app gets this warning. Give the reason in the certification notes (see [06-certification-notes.md](06-certification-notes.md)). It is the package's only capability.

## Getting the package

The GitHub **Release** workflow builds the MSIX on every tag and keeps it as the run's `plugged-msstore` artifact. It isn't attached to the GitHub release, because users can't install an unsigned MSIX.

1. Release as usual (bump the version, update CHANGELOG, tag `vX.Y.Z`).
2. Open the tag's **Release** workflow run on GitHub and download the `plugged-msstore` artifact. Unzip it.
3. Upload the `.msix` under Packages.

A manual run of the workflow (Actions › Release › Run workflow) builds it too, as `<version>-dev` → `<version>.0`. Upload packages from tags only, so the Store version matches a GitHub release.

Every submission needs a higher version than the last. The manifest's version comes from the tag (`0.3.0` becomes `0.3.0.0`), so any new release qualifies.

To build one by hand (Windows, with the Windows SDK and Pillow installed):

```powershell
python tools/build_release.py
python tools/package_msix.py 0.3.0
# → dist\Plugged_0.3.0_x64.msix  (and dist\msix\, the unpacked layout)
```

To try that build before uploading (Developer Mode on, every other Plugged window closed):

```powershell
Add-AppxPackage -Register dist\msix\AppxManifest.xml
Start-Process "shell:AppsFolder\$((Get-AppxPackage *Plugged*).PackageFamilyName)!Plugged"
# remove it again:
Get-AppxPackage *Plugged* | Remove-AppxPackage
```

## For later releases

Partner Center → Plugged → **Update** the submission → Packages → remove the old `.msix` and upload the new one → update **What's new** in the listing → Submit. Write each update's notes in a new `07-update-<version>.md` (then 08 …).
