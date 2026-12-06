# Check the installer on a clean machine (CI): install it quietly, start the
# installed washi.exe with smoke.ps1, then uninstall and check that nothing
# is left behind. Then go through the setup windows as a double click opens
# them (Enter on Welcome, Ready to install and Finish) and check that Finish
# starts Washi; setup-*.png show each window.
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

function Assert-Installed {
    foreach ($path in @($exe, (Join-Path $env:ProgramFiles 'Washi\LICENSE.txt'),
                        (Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs\Washi.lnk'), $progId)) {
        if (-not (Test-Path $path)) { throw "not installed: $path" }
    }
    Write-Host "installed: $exe"
}

function Assert-Uninstalled {
    foreach ($path in @($exe, $progId)) {
        if (Test-Path $path) { throw "left after uninstall: $path" }
    }
    Write-Host "uninstalled cleanly"
}

function Save-Screen([string]$Path) {
    try {
        Add-Type -AssemblyName System.Windows.Forms, System.Drawing
        $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
        $img = New-Object System.Drawing.Bitmap $b.Width, $b.Height
        [System.Drawing.Graphics]::FromImage($img).CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
        $img.Save((Join-Path $PWD $Path))
    } catch { Write-Host "No screenshot: $_" }
}

# Wait until the setup's log says it shows `Dialog`.
function Wait-Dialog([string]$Log, [string]$Dialog, [int]$Seconds) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) {
        if ((Test-Path $Log) -and (Select-String -Path $Log -SimpleMatch "$Dialog. Dialog created" -Quiet -ErrorAction SilentlyContinue)) {
            return
        }
        Start-Sleep -Milliseconds 500
    }
    throw "setup never showed $Dialog"
}

Invoke-Msiexec @('/i', $msiPath) 'msi-install.log'
Assert-Installed

$global:LASTEXITCODE = 0
& "$PSScriptRoot\smoke.ps1" -Exe $exe -File $File -Shot $Shot
if ($LASTEXITCODE) { throw "the installed washi.exe failed to start" }
Get-Process washi -ErrorAction SilentlyContinue | Stop-Process -Force

Invoke-Msiexec @('/x', $msiPath) 'msi-uninstall.log'
Assert-Uninstalled

# The setup windows. Each one's default button takes Enter.
$log = Join-Path $PWD 'msi-ui.log'
$setup = Start-Process msiexec.exe -ArgumentList @('/i', "`"$msiPath`"", '/l*v!', "`"$log`"") -PassThru
$null = $setup.Handle  # keeps the exit code readable
$shell = New-Object -ComObject WScript.Shell
try {
    $steps = @(('WelcomeDlg', 'setup-1-welcome.png'), ('VerifyReadyDlg', 'setup-2-ready.png'), ('ExitDialog', 'setup-3-finish.png'))
    foreach ($step in $steps) {
        Wait-Dialog $log $step[0] 300
        Start-Sleep -Seconds 2
        if (-not $shell.AppActivate('Washi Setup')) { throw "no Washi Setup window for $($step[0])" }
        Start-Sleep -Milliseconds 500
        Save-Screen $step[1]
        $shell.SendKeys('{ENTER}')
    }
    if (-not $setup.WaitForExit(60000)) { throw "setup is still open after Finish" }
    if ($setup.ExitCode -ne 0) { throw "setup failed ($($setup.ExitCode))" }
    Assert-Installed
    $app = $null
    for ($i = 0; $i -lt 30 -and -not $app; $i++) {
        Start-Sleep -Seconds 1
        $app = Get-Process washi -ErrorAction SilentlyContinue | Select-Object -First 1
    }
    if (-not $app) { throw "Finish with Launch Washi ticked did not start Washi" }
    if ($app.Path -ne $exe) { throw "Finish started $($app.Path), not $exe" }
    Start-Sleep -Seconds 5
    Save-Screen 'setup-4-launched.png'
    Write-Host "Finish started $($app.Path)"
} finally {
    if (-not $setup.HasExited) {
        Save-Screen 'setup-stuck.png'
        Stop-Process -Id $setup.Id -Force
    }
    Get-Process washi -ErrorAction SilentlyContinue | Stop-Process -Force
}

Invoke-Msiexec @('/x', $msiPath) 'msi-uninstall-ui.log'
Assert-Uninstalled
