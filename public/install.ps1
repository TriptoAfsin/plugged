# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Plugged installer for Windows (for your account, no administrator prompt):
#
#   irm https://plugged.t21.dev/install.ps1 | iex
#
# With options:
#
#   & ([scriptblock]::Create((irm https://plugged.t21.dev/install.ps1))) -Version 0.5.0
#   & ([scriptblock]::Create((irm https://plugged.t21.dev/install.ps1))) -Uninstall
#
#   -Version X.Y.Z   a release other than the latest
#   -Dir PATH        where to install (default %LOCALAPPDATA%\Programs\Plugged-portable)
#   -Uninstall       remove what this script installed
#
# It installs the portable build: downloads the .zip from GitHub releases,
# checks it against the release's SHA-256 checksums, unpacks it, adds a Start
# menu shortcut and puts the `plugged` command on your PATH. For automatic
# updates, prefer Scoop or the Microsoft Store. Settings are kept in
# %APPDATA%\Plugged, or in a `data` folder in -Dir when you choose one
# outside %LOCALAPPDATA%\Programs; updating keeps them either way.
param(
    [string]$Version = "",
    [string]$Dir = "$env:LOCALAPPDATA\Programs\Plugged-portable",
    [switch]$Uninstall
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$repo = 'TriptoAfsin/plugged'
$lnk = Join-Path ([Environment]::GetFolderPath('Programs')) 'Plugged (portable).lnk'
$bin = Join-Path $Dir 'bin'

function Set-UserPath([string]$add, [bool]$remove) {
    $cur = [Environment]::GetEnvironmentVariable('Path', 'User')
    $parts = @($cur -split ';' | Where-Object { $_ -and $_ -ne $add })
    if (-not $remove) { $parts += $add }
    [Environment]::SetEnvironmentVariable('Path', ($parts -join ';'), 'User')
}

if ($Uninstall) {
    Get-Process plugged -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -and $_.Path.StartsWith($Dir, 'OrdinalIgnoreCase') } |
        Stop-Process -Force
    Remove-Item $Dir -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item $lnk -Force -ErrorAction SilentlyContinue
    Set-UserPath $bin $true
    Write-Host "Plugged (portable) removed. Settings in $env:APPDATA\Plugged, if any, stay."
    return
}

if ($env:PROCESSOR_ARCHITECTURE -notin @('AMD64', 'ARM64')) {
    throw "Plugged needs 64-bit Windows."
}

if (-not $Version) {
    # Plugged's website first; then where GitHub's latest-release page points
    # (GitHub's API limits requests per address).
    try {
        $Version = (Invoke-RestMethod 'https://plugged.t21.dev/latest.json').version
    } catch {
        $r = [Net.WebRequest]::Create("https://github.com/$repo/releases/latest")
        $r.AllowAutoRedirect = $false
        $resp = $r.GetResponse()
        $Version = ($resp.Headers['Location'] -split '/')[-1]
        $resp.Close()
    }
    if ($Version -notmatch '^v?\d') { throw "Couldn't find the latest release" }
}
$Version = $Version.TrimStart('v')
$base = "https://github.com/$repo/releases/download/v$Version"
$zip = "Plugged_${Version}_x64_portable.zip"
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("plugged-" + [guid]::NewGuid())
New-Item -ItemType Directory $tmp | Out-Null
try {
    Write-Host "Downloading Plugged $Version..."
    Invoke-WebRequest "$base/$zip" -OutFile "$tmp\$zip" -UseBasicParsing
    Invoke-WebRequest "$base/SHA256SUMS.txt" -OutFile "$tmp\SHA256SUMS.txt" -UseBasicParsing
    $want = (Get-Content "$tmp\SHA256SUMS.txt" | Where-Object { $_ -match "\s\*?$([regex]::Escape($zip))$" } |
        ForEach-Object { ($_ -split '\s+')[0] }) | Select-Object -First 1
    if (-not $want) { throw "$zip isn't in the release's checksums" }
    $got = (Get-FileHash "$tmp\$zip" -Algorithm SHA256).Hash
    if ($got -ne $want.ToUpper()) { throw "$zip doesn't match its checksum; nothing was installed" }

    Get-Process plugged -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -and $_.Path.StartsWith($Dir, 'OrdinalIgnoreCase') } |
        Stop-Process -Force
    Expand-Archive "$tmp\$zip" -DestinationPath "$tmp\x" -Force
    # A copy with its settings beside it: they go into the new one.
    if (Test-Path "$Dir\data") { Copy-Item "$Dir\data" "$tmp\x\Plugged\data" -Recurse }
    Remove-Item $Dir -Recurse -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory (Split-Path $Dir) -Force | Out-Null
    Move-Item "$tmp\x\Plugged" $Dir

    $sh = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk)
    $sh.TargetPath = Join-Path $Dir 'plugged.exe'
    $sh.WorkingDirectory = $Dir
    $sh.Save()
    Set-UserPath $bin $false
    Write-Host "Plugged $Version is installed in $Dir, with a Start menu shortcut."
    Write-Host "Open a new terminal to use the plugged command."
} finally {
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
