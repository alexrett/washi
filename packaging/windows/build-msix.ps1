# Make the Microsoft Store package from a built washi.exe:
#
#   packaging/windows/build-msix.ps1 -Exe <washi.exe> -Out <name>.msix
#
# The package is not signed: the Store signs what it publishes, and an
# unsigned package is what Partner Center takes. To install one yourself,
# sign a copy (test-msix.ps1 shows how).
#
# Needs the Windows SDK (makepri.exe, makeappx.exe), which GitHub's Windows
# runners have. The manifest is msix/AppxManifest.xml with:
# - the identity from msix/identity.psd1;
# - the version from Cargo.toml, numbers only, with a fourth part 0
#   (1.7.0 or 1.7.0-rc1 -> 1.7.0.0);
# - the UI languages from crates/l10n/locales, English first.
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [Parameter(Mandatory = $true)][string]$Out
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot\..\..").Path
$msix = Join-Path $PSScriptRoot 'msix'
$exePath = (Resolve-Path $Exe).Path
$outPath = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Out)

$full = (& bash "$root/.github/version.sh").Trim()
$version = ($full -split '-')[0]
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw "not a version: $full" }
$version = "$version.0"

$identity = Import-PowerShellDataFile (Join-Path $msix 'identity.psd1')
$codes = Get-ChildItem (Join-Path $root 'crates\l10n\locales') -Filter *.json | ForEach-Object BaseName | Sort-Object
$languages = @('en-US') + @($codes | Where-Object { $_ -ne 'en' })

$makepri = & "$PSScriptRoot\sdk-tool.ps1" makepri.exe
$makeappx = & "$PSScriptRoot\sdk-tool.ps1" makeappx.exe

# The package's files, in a folder of their own.
$work = Join-Path ([IO.Path]::GetTempPath()) "washi-msix-$PID"
$stage = Join-Path $work 'package'
Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory $stage | Out-Null
Copy-Item $exePath (Join-Path $stage 'washi.exe')
Copy-Item (Join-Path $root 'LICENSE') (Join-Path $stage 'LICENSE.txt')
Copy-Item (Join-Path $msix 'Assets') (Join-Path $stage 'Assets') -Recurse

$values = @{
    Name                 = $identity.Name
    Publisher            = $identity.Publisher
    PublisherDisplayName = $identity.PublisherDisplayName
    DisplayName          = $identity.DisplayName
    Version              = $version
}
$manifest = Get-Content -Raw -Encoding utf8 (Join-Path $msix 'AppxManifest.xml')
foreach ($key in $values.Keys) {
    $manifest = $manifest.Replace("`$($key)", [Security.SecurityElement]::Escape($values[$key]))
}
$manifest = $manifest.Replace('$(Languages)', (($languages | ForEach-Object { "<Resource Language=`"$_`" />" }) -join "`r`n    "))
if ($manifest -match '\$\((\w+)\)') { throw "AppxManifest.xml: nothing fills in $($Matches[0])" }
$manifestPath = Join-Path $stage 'AppxManifest.xml'
[IO.File]::WriteAllText($manifestPath, $manifest, [Text.UTF8Encoding]::new($false))

# resources.pri: how Windows finds Assets\Square44x44Logo.targetsize-24.png
# and the rest behind the plain names in the manifest. The config keeps
# every resource in the one file (no <packaging>: that splits them into
# resource packages, for bundles).
$config = Join-Path $work 'priconfig.xml'
& $makepri createconfig /cf $config /dq ($languages -join '_') /pv 10.0.0 /o
if ($LASTEXITCODE) { throw "makepri createconfig failed ($LASTEXITCODE)" }
[xml]$xml = Get-Content -Raw $config
$packaging = $xml.resources.SelectSingleNode('packaging')
if ($packaging) { [void]$xml.resources.RemoveChild($packaging) }
$xml.Save($config)
& $makepri new /pr $stage /cf $config /mn $manifestPath /of (Join-Path $stage 'resources.pri') /o
if ($LASTEXITCODE) { throw "makepri new failed ($LASTEXITCODE)" }

& $makeappx pack /d $stage /p $outPath /h SHA256 /o
if ($LASTEXITCODE) { throw "makeappx pack failed ($LASTEXITCODE)" }
Remove-Item $work -Recurse -Force
Write-Host "$($identity.Name) $version, $($languages.Count) languages"
Get-Item $outPath | Format-List Name, Length
