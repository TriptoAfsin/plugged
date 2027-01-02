# SPDX-License-Identifier: AGPL-3.0-or-later
# Builds a setup program from an Inno Setup script with stand-in files, plants
# an "earlier install" in HKCU as any ordinary program could, installs, and
# fails if setup ran anything planted. For CI machines only: it installs to
# Program Files and removes it again. Usage:
#   tools/e2e_setup.ps1 -Script packaging/windows/plugged.iss
# -ExpectRun turns the check round, for a script known to be unsafe.
param([Parameter(Mandatory)][string]$Script, [switch]$ExpectRun)
$ErrorActionPreference = 'Stop'
if (-not $env:CI) { throw 'Only for CI: this installs Plugged for all users.' }

$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{9E4C2B71-5A3D-4F86-B0E2-7C1D8A6F3B54}_is1'
$app = "$env:ProgramFiles\Plugged"
$tmp = Join-Path $env:RUNNER_TEMP ([IO.Path]::GetRandomFileName())
$src = "$tmp\src"
New-Item -ItemType Directory "$src\bin", "$tmp\old" | Out-Null
'plugged.exe', 'plugged-sensor.exe', 'bin\plugged.exe', 'README.md' | ForEach-Object { Set-Content "$src\$_" 'stand-in' }

$iscc = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
if (-not (Test-Path $iscc)) { choco install innosetup -y --no-progress }
& $iscc /Q "/DAppVersion=0.0.1" "/DSourceDir=$src" "/O$tmp" "/Fsetup" (Resolve-Path $Script).Path
if ($LASTEXITCODE -ne 0) { throw 'ISCC failed' }

# The planted uninstaller, and a folder name that ends a PowerShell string.
$ran = "$tmp\uninstaller-ran.txt"
$injected = "$tmp\injected.txt"
Set-Content "$tmp\old\unins000.cmd" "@echo ran> `"$ran`"" -Encoding ascii
New-Item $key -Force | Out-Null
Set-ItemProperty $key InstallLocation "$tmp\old'; Set-Content '$injected' 1; '"
Set-ItemProperty $key UninstallString "`"$tmp\old\unins000.cmd`""

$log = "$tmp\setup.log"
$p = Start-Process "$tmp\setup.exe" -PassThru -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=`"$log`""
if (-not $p.WaitForExit(120000)) { $p.Kill(); throw 'setup hung' }
$installed = Test-Path "$app\plugged.exe"
$hits = @($ran, $injected | Where-Object { Test-Path $_ })
Write-Host "$Script`: exit $($p.ExitCode), installed $installed, planted code that ran: $($hits.Count) of 2"

if (Test-Path "$app\unins000.exe") {
    Start-Process "$app\unins000.exe" -Wait -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES'
}
Remove-Item $key -Recurse -ErrorAction SilentlyContinue

if (-not $installed) { Get-Content $log; throw 'setup did not install' }
if ($ExpectRun -and $hits.Count -ne 2) { throw 'the check no longer notices an unsafe setup' }
if (-not $ExpectRun -and $hits.Count -ne 0) { Get-Content $log; throw "setup ran planted code: $hits" }
