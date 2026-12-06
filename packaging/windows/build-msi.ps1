# Make the Windows installer from a built washi.exe:
#
#   packaging/windows/build-msi.ps1 -Exe <washi.exe> -Out <name>.msi
#
# Needs WiX 5 and its UI and Util extensions (the setup windows, and
# starting Washi from the Finish page):
#   dotnet tool install --global wix --version 5.0.2
#   wix extension add -g WixToolset.UI.wixext/5.0.2
#   wix extension add -g WixToolset.Util.wixext/5.0.2
# The MSI version is the numeric part of .github/version.sh (1.6.1-rc1 → 1.6.1):
# Windows Installer versions are numbers only.
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [Parameter(Mandatory = $true)][string]$Out
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot\..\..").Path
$full = (& bash "$root/.github/version.sh").Trim()
$version = ($full -split '-')[0]
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw "not a version: $full" }

wix build "$PSScriptRoot\washi.wxs" -arch x64 `
    -ext WixToolset.UI.wixext -ext WixToolset.Util.wixext `
    -d "Version=$version" -d "Exe=$((Resolve-Path $Exe).Path)" -d "Root=$root" `
    -o $Out
if ($LASTEXITCODE -ne 0) { throw "wix build failed ($LASTEXITCODE)" }
Get-Item $Out | Format-List Name, Length
