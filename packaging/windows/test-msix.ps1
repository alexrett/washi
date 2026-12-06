# Check the Store package on a clean machine (CI). The Store signs the
# package it publishes, so this signs a copy with a throwaway certificate,
# trusts that certificate, installs the copy for this user, starts it
# through its washi.exe alias, checks that it keeps running, that a second
# launch hands its file over and where its data goes, then uninstalls it and
# checks that nothing is left behind.
#
#   packaging/windows/test-msix.ps1 -Msix <Washi.msix> -File <file.md> -Shot <screenshot.png>
#
# Run it in Windows PowerShell (powershell.exe, whose Appx module installs
# packages; PowerShell 7's may not load), as an administrator, on a machine
# you can throw away: it adds a certificate to the machine's Trusted People
# store (removed again at the end) and, in GitHub Actions, deletes Washi's
# data folder from AppData.
param(
    [Parameter(Mandatory = $true)][string]$Msix,
    [Parameter(Mandatory = $true)][string]$File,
    [Parameter(Mandatory = $true)][string]$Shot
)
$ErrorActionPreference = 'Stop'
$msixPath = (Resolve-Path $Msix).Path
$filePath = (Resolve-Path $File).Path
$temp = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [IO.Path]::GetTempPath() }
$signtool = & "$PSScriptRoot\sdk-tool.ps1" signtool.exe

# The identity, from the package's own manifest.
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [IO.Compression.ZipFile]::OpenRead($msixPath)
try {
    $reader = [IO.StreamReader]::new($zip.GetEntry('AppxManifest.xml').Open())
    [xml]$manifest = $reader.ReadToEnd()
    $reader.Dispose()
} finally {
    $zip.Dispose()
}
$name = $manifest.Package.Identity.Name
$publisher = $manifest.Package.Identity.Publisher
Write-Host "package: $name $($manifest.Package.Identity.Version), $publisher"
if ($manifest.Package.Identity.Version -notmatch '^\d+\.\d+\.\d+\.0$') { throw "the Store wants a version ending in .0" }

# The real AppData folders (not $env:APPDATA, which a test may have changed).
$roaming = [Environment]::GetFolderPath('ApplicationData')
$local = [Environment]::GetFolderPath('LocalApplicationData')
$realData = Join-Path $roaming 'dev.malikov.washi'
if ($env:GITHUB_ACTIONS) {
    # Left by the MSI's test: the package would see it through AppData.
    if (Test-Path $realData) { Remove-Item $realData -Recurse -Force }
    # Installing signed packages from outside the Store (on by default since
    # Windows 10 2004; set in case the runner's image turned it off).
    $unlock = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock'
    if (-not (Test-Path $unlock)) { New-Item $unlock | Out-Null }
    Set-ItemProperty -Path $unlock -Name AllowAllTrustedApps -Value 1 -Type DWord
}

$signed = Join-Path $temp 'washi-msix-test.msix'
$cer = Join-Path $temp 'washi-msix-test.cer'
Copy-Item $msixPath $signed -Force
$cert = New-SelfSignedCertificate -Type Custom -Subject $publisher -KeyUsage DigitalSignature `
    -FriendlyName 'Washi MSIX test' -CertStoreLocation Cert:\CurrentUser\My `
    -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}')
$package = $null
try {
    Export-Certificate -Cert $cert -FilePath $cer | Out-Null
    Import-Certificate -FilePath $cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null
    & $signtool sign /fd SHA256 /sha1 $cert.Thumbprint /s My $signed
    if ($LASTEXITCODE) { throw "signtool failed ($LASTEXITCODE)" }

    Add-AppxPackage -Path $signed
    $package = Get-AppxPackage -Name $name
    if (-not $package) { throw "not installed: $name" }
    $family = $package.PackageFamilyName
    $alias = Join-Path $local 'Microsoft\WindowsApps\washi.exe'
    for ($i = 0; $i -lt 10 -and -not (Test-Path $alias); $i++) { Start-Sleep -Seconds 1 }
    foreach ($path in @((Join-Path $package.InstallLocation 'washi.exe'), $alias)) {
        if (-not (Test-Path $path)) { throw "not installed: $path" }
    }
    Write-Host "installed: $($package.InstallLocation) ($family)"

    # Explorer's "Open with" for .md comes from the package (AppX... ProgIDs).
    $openWith = (Get-Item 'Registry::HKEY_CURRENT_USER\Software\Classes\.md\OpenWithProgids' -ErrorAction SilentlyContinue).Property
    if ($openWith -match '^AppX') {
        Write-Host ".md opens with: $($openWith -join ', ')"
    } else {
        Write-Host "::warning::no AppX ProgID under HKCU\Software\Classes\.md\OpenWithProgids ($($openWith -join ', '))"
    }

    # The packaged washi.exe processes (not the alias, nor an MSI's copy).
    $installedExe = Join-Path $package.InstallLocation 'washi.exe'
    function Get-PackagedWashi {
        @(Get-Process washi -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $installedExe })
    }

    $env:RUST_BACKTRACE = '1'
    Start-Process -FilePath $alias -ArgumentList "`"$filePath`"" | Out-Null
    Start-Sleep -Seconds 20
    try {
        Add-Type -AssemblyName System.Windows.Forms, System.Drawing
        $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
        $img = New-Object System.Drawing.Bitmap $b.Width, $b.Height
        [System.Drawing.Graphics]::FromImage($img).CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
        $img.Save($Shot)
    } catch { Write-Host "No screenshot: $_" }
    $running = Get-PackagedWashi
    if ($running.Count -ne 1) { throw "$($running.Count) packaged washi.exe running 20 s after the start (1 expected)" }
    Write-Host "washi is running after 20 s: $installedExe"

    # A second launch hands its file to the running one and exits.
    $second = Start-Process -FilePath $alias -ArgumentList "`"$filePath`"" -PassThru
    if (-not $second.WaitForExit(15000)) { throw "the second launch is still running: the handover failed" }
    Start-Sleep -Seconds 2
    $running = Get-PackagedWashi
    if ($running.Count -ne 1) { throw "$($running.Count) packaged washi.exe after a second launch (1 expected): the handover failed" }
    Write-Host "second launch handed over and exited ($($second.ExitCode))"

    # Settings and the session: Windows keeps what a package creates under
    # AppData in the package's own folder, removed on uninstall.
    $packageData = Join-Path $local "Packages\$family\LocalCache\Roaming\dev.malikov.washi"
    if (Test-Path (Join-Path $packageData 'session')) {
        Write-Host "data folder: $packageData"
    } elseif (Test-Path (Join-Path $realData 'session')) {
        Write-Host "::warning::the package wrote its data to $realData, not to its own folder"
    } else {
        throw "no session folder in $packageData or $realData"
    }
    if ($env:GITHUB_ACTIONS -and (Test-Path $realData)) {
        Write-Host "::warning::the package created $realData"
    }

    Get-PackagedWashi | Stop-Process -Force
    Start-Sleep -Seconds 2
    Remove-AppxPackage -Package $package.PackageFullName
    $package = $null
    if (Get-AppxPackage -Name $name) { throw "still installed after Remove-AppxPackage: $name" }
    if (Test-Path $alias) { throw "left after uninstall: $alias" }
    $packageFolder = Join-Path $local "Packages\$family"
    for ($i = 0; $i -lt 15 -and (Test-Path $packageFolder); $i++) { Start-Sleep -Seconds 1 }
    if (Test-Path $packageFolder) {
        Write-Host "::warning::left after uninstall: $packageFolder"
    } else {
        Write-Host "uninstalled cleanly"
    }
} finally {
    if ($package) {
        Get-Process washi -ErrorAction SilentlyContinue | Stop-Process -Force
        Remove-AppxPackage -Package $package.PackageFullName -ErrorAction SilentlyContinue
    }
    Get-ChildItem Cert:\LocalMachine\TrustedPeople | Where-Object Thumbprint -eq $cert.Thumbprint | Remove-Item
    Remove-Item "Cert:\CurrentUser\My\$($cert.Thumbprint)" -ErrorAction SilentlyContinue
    Remove-Item $signed, $cer -ErrorAction SilentlyContinue
}
