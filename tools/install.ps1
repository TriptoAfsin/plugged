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

# -Dir as a full path, by PowerShell's own rules (a relative path starts from
# the current PowerShell folder), without a trailing \ unless it's a root.
function Resolve-PluggedDir([string]$path) {
    if ([string]::IsNullOrWhiteSpace($path)) { throw "-Dir is empty. Nothing was changed." }
    $provider = $null
    $drive = $null
    $full = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($path, [ref]$provider, [ref]$drive)
    if ($provider.Name -ne 'FileSystem') { throw "-Dir $path isn't a folder on a disk. Nothing was changed." }
    # Removes any . and .. left in the path.
    $full = [IO.Path]::GetFullPath($full)
    if ($full.Length -gt [IO.Path]::GetPathRoot($full).Length) { $full = $full.TrimEnd('\', '/') }
    return $full
}

# True for a symbolic link, junction or other reparse point.
function Test-PluggedLink($item) {
    return [bool]($item.Attributes -band [IO.FileAttributes]::ReparsePoint)
}

# The attributes of what is at $path, or nothing if nothing is there. A link's
# own attributes, even when its target is missing (Test-Path can say no then).
function Get-PluggedAttributes([string]$path) {
    try { return [IO.File]::GetAttributes($path) }
    catch [IO.FileNotFoundException], [IO.DirectoryNotFoundException] { return }
}

function Test-PluggedThere([string]$path) {
    return $null -ne (Get-PluggedAttributes $path)
}

# File names are compared letter for letter, ignoring case. -eq and -in would
# also ignore characters such as a soft hyphen.
function Test-PluggedName([string]$name, [string[]]$among) {
    foreach ($other in $among) {
        if ([string]::Equals($name, $other, [StringComparison]::OrdinalIgnoreCase)) { return $true }
    }
    return $false
}

# True if the file $file is somewhere inside the folder $dir.
function Test-PluggedInside([string]$file, [string]$dir) {
    return $file.StartsWith($dir + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)
}

# The first link anywhere under $folder, without following any.
function Find-PluggedLink([string]$folder) {
    foreach ($item in @(Get-ChildItem -LiteralPath $folder -Force -ErrorAction Stop)) {
        if (Test-PluggedLink $item) { return $item.FullName }
        if ($item.PSIsContainer) {
            $found = Find-PluggedLink $item.FullName
            if ($found) { return $found }
        }
    }
}

# True if $folder has a portable copy's two programs, both files.
function Test-PluggedCopy([string]$folder) {
    foreach ($file in 'plugged.exe', (Join-Path 'bin' 'plugged.exe')) {
        $attributes = Get-PluggedAttributes (Join-Path $folder $file)
        if ($null -eq $attributes -or ($attributes -band [IO.FileAttributes]::Directory)) { return $false }
    }
    return $true
}

# The settings folder in $dir, spelled as it is on disk, or nothing.
function Find-PluggedData([string]$dir) {
    if (-not (Test-PluggedThere $dir)) { return }
    foreach ($item in @(Get-ChildItem -LiteralPath $dir -Force -ErrorAction Stop)) {
        if ($item.PSIsContainer -and (Test-PluggedName $item.Name @('data'))) { return $item.FullName }
    }
}

# Why $path (from Resolve-PluggedDir) must not be replaced or removed, or
# nothing if it may be: it doesn't exist, is empty, or holds only a portable
# copy of Plugged. $current is the current PowerShell folder. Changes nothing.
function Test-PluggedDir([string]$path, [string]$current) {
    if (Test-PluggedName $path.TrimEnd('\', '/') @(([string][IO.Path]::GetPathRoot($path)).TrimEnd('\', '/'))) {
        return "it is the top folder of a drive"
    }
    $sep = [IO.Path]::DirectorySeparatorChar
    if (($current.TrimEnd('\', '/') + $sep).StartsWith($path + $sep, [StringComparison]::OrdinalIgnoreCase)) {
        return "PowerShell is currently in it (change to another folder first)"
    }
    $attributes = Get-PluggedAttributes $path
    if ($null -eq $attributes) { return }
    if ($attributes -band [IO.FileAttributes]::ReparsePoint) { return "it is a link or junction" }
    if (-not ($attributes -band [IO.FileAttributes]::Directory)) { return "it is a file, not a folder" }
    $items = @(Get-ChildItem -LiteralPath $path -Force -ErrorAction Stop)
    if ($items.Count -eq 0) { return }

    # desktop.ini and Thumbs.db are Windows' own; data.part is Plugged's
    # half-finished copy of the settings.
    $files = @('plugged.exe', 'plugged-sensor.exe', 'README.md', 'CHANGELOG.md', 'LICENSE.txt', 'NOTICE.txt', 'desktop.ini', 'Thumbs.db')
    $folders = @('bin', 'data', 'data.part')
    $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
    $exe = $null
    $binFolder = $null
    foreach ($item in $items) {
        $known = if ($item.PSIsContainer) { $folders } else { $files }
        if (-not (Test-PluggedName $item.Name $known)) { return "it holds something that isn't part of Plugged: $($item.Name)" }
        if (-not $seen.Add($item.Name)) { return "it holds two things named $($item.Name)" }
        if (Test-PluggedLink $item) { return "$($item.Name) in it is a link or junction" }
        if (Test-PluggedName $item.Name @('plugged.exe')) { $exe = $item }
        if (Test-PluggedName $item.Name @('bin')) { $binFolder = $item }
        if (Test-PluggedName $item.Name @('data')) {
            $link = Find-PluggedLink $item.FullName
            if ($link) { return "it holds a link or junction: $link" }
        }
        if (Test-PluggedName $item.Name @('data.part')) {
            foreach ($part in @(Get-ChildItem -LiteralPath $item.FullName -Force -ErrorAction Stop)) {
                if ((Test-PluggedLink $part) -or $part.PSIsContainer -or
                    -not (Test-PluggedName $part.Name @('settings.json', 'events.json'))) {
                    return "its data.part folder holds something that isn't part of Plugged: $($part.Name)"
                }
            }
        }
    }
    $notPlugged = "it isn't empty and isn't a portable copy of Plugged"
    if (-not $exe -or -not $binFolder) { return $notPlugged }
    $binItems = @(Get-ChildItem -LiteralPath $binFolder.FullName -Force -ErrorAction Stop)
    foreach ($item in $binItems) {
        if ($item.PSIsContainer -or -not (Test-PluggedName $item.Name @('plugged.exe'))) {
            return "its bin folder holds something that isn't part of Plugged: $($item.Name)"
        }
        if (Test-PluggedLink $item) { return "bin\plugged.exe in it is a link" }
    }
    if ($binItems.Count -eq 0) { return $notPlugged }
    if ($binItems.Count -gt 1) { return "its bin folder holds two things named plugged.exe" }
}

# Removes the shortcut $lnk ($what says which one) if it starts something inside $dir.
# Returns a sentence saying what happened, or nothing if there is none.
function Remove-PluggedShortcut([string]$lnk, [string]$dir, [string]$what) {
    try { if (-not (Test-PluggedThere $lnk)) { return } }
    catch { return " The $what shortcut couldn't be checked: $lnk." }
    $target = $null
    try { $target = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk).TargetPath } catch { }
    if (-not $target) { return " The $what shortcut couldn't be read, so it was left: $lnk." }
    if (-not (Test-PluggedInside $target $dir)) { return " The $what shortcut was left: it points outside $dir." }
    try { Remove-Item -LiteralPath $lnk -Force -ErrorAction Stop }
    catch { return " The $what shortcut couldn't be removed: $lnk." }
    return " The $what shortcut was removed."
}

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$repo = 'TriptoAfsin/plugged'
$lnk = Join-Path ([Environment]::GetFolderPath('Programs')) 'Plugged (portable).lnk'
# Settings > Startup > Start when I sign in.
$startupLnk = Join-Path ([Environment]::GetFolderPath('Startup')) 'Plugged.lnk'
$Dir = Resolve-PluggedDir $Dir
$bin = Join-Path $Dir 'bin'

function Set-UserPath([string]$add, [bool]$remove) {
    $cur = [Environment]::GetEnvironmentVariable('Path', 'User')
    $parts = @($cur -split ';' | Where-Object { $_ -and $_ -ne $add })
    if (-not $remove) { $parts += $add }
    [Environment]::SetEnvironmentVariable('Path', ($parts -join ';'), 'User')
}

if ($Uninstall) {
    $why = Test-PluggedDir $Dir $PWD.ProviderPath
    if ($why) { throw "Can't uninstall from $Dir`: $why. Nothing was changed." }
    Get-Process plugged -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -and (Test-PluggedInside $_.Path $Dir) } |
        Stop-Process -Force
    # Again: the folder may have changed since.
    $why = Test-PluggedDir $Dir $PWD.ProviderPath
    if ($why) { throw "Can't uninstall from $Dir`: $why. Nothing was changed." }
    $hadFolder = Test-PluggedThere $Dir
    $hadCopy = Test-PluggedCopy $Dir
    $hadData = [bool](Find-PluggedData $Dir)
    if ($hadFolder) {
        # A failure shows below: the folder is still there.
        try { Remove-Item -LiteralPath $Dir -Recurse -Force } catch { Write-Warning $_.Exception.Message }
    }
    $shortcut = "$(Remove-PluggedShortcut $lnk $Dir 'Start menu')$(Remove-PluggedShortcut $startupLnk $Dir 'startup')"
    $hadPath = @([Environment]::GetEnvironmentVariable('Path', 'User') -split ';') -contains $bin
    Set-UserPath $bin $true
    $pathNote = ""
    if ($hadPath) { $pathNote = " The PATH entry was removed." }
    if (Test-PluggedThere $Dir) {
        # Only a shortcut that couldn't be dealt with is worth a second run.
        $again = ""
        if ($shortcut -like "* shortcut couldn't*") { $again = " Then run the script again to remove the shortcut." }
        throw "Couldn't remove all of $Dir (a file may be in use). Close whatever is using it and delete the folder yourself.$again$pathNote$shortcut"
    }
    $stay = " Settings in $env:APPDATA\Plugged, if any, stay."
    if (-not $hadCopy) {
        $folderNote = ""
        if ($hadFolder) { $folderNote = " The empty folder was removed." }
        Write-Host "No copy of Plugged was found in $Dir.$folderNote$pathNote$shortcut$stay"
        return
    }
    $also = ""
    if ($hadData) { $also = " The data folder beside it, with its settings, was removed too." }
    Write-Host "Plugged (portable) removed from $Dir.$also$pathNote$shortcut$stay"
    return
}

if ($env:PROCESSOR_ARCHITECTURE -notin @('AMD64', 'ARM64')) {
    throw "Plugged needs 64-bit Windows."
}

$why = Test-PluggedDir $Dir $PWD.ProviderPath
if ($why) {
    throw "Can't install into $Dir`: $why. Nothing was changed. Choose an empty or new folder with -Dir, or move the other files out first."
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
[IO.Directory]::CreateDirectory($tmp) | Out-Null
# The new copy is unpacked next to $Dir, so putting it in place is a rename on
# the same drive.
$parent = [IO.Path]::GetDirectoryName($Dir)
$staging = Join-Path $parent (".plugged-new-" + [guid]::NewGuid())
$new = Join-Path $staging 'Plugged'
# Set once the old copy is being removed: $staging then has to stay if anything fails.
$keepStaging = $false
try {
    Write-Host "Downloading Plugged $Version..."
    Invoke-WebRequest "$base/$zip" -OutFile "$tmp\$zip" -UseBasicParsing
    Invoke-WebRequest "$base/SHA256SUMS.txt" -OutFile "$tmp\SHA256SUMS.txt" -UseBasicParsing
    $want = (Get-Content -LiteralPath "$tmp\SHA256SUMS.txt" | Where-Object { $_ -match "\s\*?$([regex]::Escape($zip))$" } |
        ForEach-Object { ($_ -split '\s+')[0] }) | Select-Object -First 1
    if (-not $want) { throw "$zip isn't in the release's checksums" }
    $got = (Get-FileHash -LiteralPath "$tmp\$zip" -Algorithm SHA256).Hash
    if ($got -ne $want.ToUpper()) { throw "$zip doesn't match its checksum; nothing was installed" }

    try {
        [IO.Directory]::CreateDirectory($parent) | Out-Null
        # Not Expand-Archive: it can read [ ] in a folder name as a pattern.
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        [IO.Compression.ZipFile]::ExtractToDirectory("$tmp\$zip", $staging)
    } catch {
        throw "Couldn't unpack the new copy next to $Dir ($($_.Exception.Message)). Nothing was changed."
    }
    if (-not (Test-PluggedCopy $new)) {
        throw "The download doesn't look like a portable copy of Plugged; nothing was changed."
    }

    # Again: the folder may have changed during the download.
    $why = Test-PluggedDir $Dir $PWD.ProviderPath
    if ($why) { throw "Can't install into $Dir`: $why. Nothing was changed." }
    Get-Process plugged -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -and (Test-PluggedInside $_.Path $Dir) } |
        Stop-Process -Force
    # A copy with its settings beside it: they go into the new one.
    $hasData = $false
    try {
        $data = Find-PluggedData $Dir
        if ($data) {
            Copy-Item -LiteralPath $data -Destination (Join-Path $new 'data') -Recurse
            $hasData = $true
        }
    } catch {
        throw "Couldn't copy your settings from $Dir ($($_.Exception.Message)). Nothing was changed."
    }
    $saved = ""
    if ($hasData) { $saved = " A copy of your settings is in $(Join-Path $new 'data'): put that data folder into $Dir after installing." }
    # Once more, right before removing: the folder may have changed again.
    $why = Test-PluggedDir $Dir $PWD.ProviderPath
    if ($why) {
        throw "Can't install into $Dir`: $why. Nothing was removed; a running Plugged may have been closed."
    }
    $hadOld = Test-PluggedThere $Dir
    if ($hadOld) {
        $keepStaging = $true
        $problem = "a file may be in use"
        try { Remove-Item -LiteralPath $Dir -Recurse -Force } catch { $problem = $_.Exception.Message }
        if (Test-PluggedThere $Dir) {
            throw "Couldn't remove all of the old copy in $Dir ($problem), so the new one wasn't installed. Close whatever is using the folder, delete it yourself, then run the script again.$saved You can delete $staging when you're done."
        }
    }
    try {
        # Fails if $Dir exists, where Move-Item would put the copy inside it.
        [IO.Directory]::Move($new, $Dir)
    } catch {
        $after = " Nothing was changed."
        if ($hadOld) { $after = " The old copy was removed; run the script again.$saved You can delete $staging when you're done." }
        throw "Couldn't put the new copy in $Dir ($($_.Exception.Message)).$after"
    }
    $keepStaging = $false

    $sh = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk)
    $sh.TargetPath = Join-Path $Dir 'plugged.exe'
    $sh.WorkingDirectory = $Dir
    $sh.Save()
    Set-UserPath $bin $false
    Write-Host "Plugged $Version is installed in $Dir, with a Start menu shortcut."
    Write-Host "Open a new terminal to use the plugged command."
} finally {
    if (-not $keepStaging -and (Test-PluggedThere $staging)) {
        Remove-Item -LiteralPath $staging -Recurse -Force -ErrorAction SilentlyContinue
    }
    Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
