# Check the installer on a clean machine (CI): install it quietly, start the
# installed washi.exe with smoke.ps1, then uninstall and check that nothing
# is left behind.
#
#   packaging/windows/test-msi.ps1 -Msi <Washi.msi> -File <file.md> -Shot <screenshot.png>
param(
    [Parameter(Mandatory = $true)][string]$Msi,
    [Parameter(Mandatory = $true)][string]$File,
    [Parameter(Mandatory = $true)][string]$Shot
)
$ErrorActionPreference = 'Stop'
$msiPath = (Resolve-Path $Msi).Path
$exe = Join-Path $env:ProgramFiles 'Washi\washi.exe'
$progId = 'HKLM:\Software\Classes\Washi.Markdown'

function Invoke-Msiexec([string[]]$Arguments, [string]$Log) {
    $p = Start-Process msiexec.exe -ArgumentList ($Arguments + @('/qn', '/norestart', '/l*v', $Log)) -Wait -PassThru
    if ($p.ExitCode -ne 0) {
        Get-Content $Log -Tail 40
        throw "msiexec $($Arguments -join ' ') failed ($($p.ExitCode))"
    }
}

Invoke-Msiexec @('/i', $msiPath) 'msi-install.log'
foreach ($path in @($exe, (Join-Path $env:ProgramFiles 'Washi\LICENSE.txt'),
                    (Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs\Washi.lnk'), $progId)) {
    if (-not (Test-Path $path)) { throw "not installed: $path" }
}
Write-Host "installed: $exe"

$global:LASTEXITCODE = 0
& "$PSScriptRoot\smoke.ps1" -Exe $exe -File $File -Shot $Shot
if ($LASTEXITCODE) { throw "the installed washi.exe failed to start" }
Get-Process washi -ErrorAction SilentlyContinue | Stop-Process -Force

Invoke-Msiexec @('/x', $msiPath) 'msi-uninstall.log'
foreach ($path in @($exe, $progId)) {
    if (Test-Path $path) { throw "left after uninstall: $path" }
}
Write-Host "uninstalled cleanly"
