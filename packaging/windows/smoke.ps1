# Start a built washi.exe and check it stays up:
# smoke.ps1 <washi.exe> <file.md> <screenshot.png>
param([string]$Exe, [string]$File, [string]$Shot)
$ErrorActionPreference = 'Stop'
$env:RUST_BACKTRACE = '1'
$env:APPDATA = Join-Path $env:RUNNER_TEMP 'washi-appdata'
New-Item -ItemType Directory -Force $env:APPDATA | Out-Null

$p = Start-Process -FilePath $Exe -ArgumentList "`"$File`"" -PassThru
Start-Sleep -Seconds 20
try {
  Add-Type -AssemblyName System.Windows.Forms, System.Drawing
  $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $img = New-Object System.Drawing.Bitmap $b.Width, $b.Height
  [System.Drawing.Graphics]::FromImage($img).CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
  $img.Save($Shot)
} catch { Write-Host "No screenshot: $_" }
if ($p.HasExited) {
  Write-Host "washi exited during startup (status $($p.ExitCode))"
  exit 1
}
Write-Host "washi is running after 20 s"

# A second launch hands its file to the running one and exits.
$q = Start-Process -FilePath $Exe -ArgumentList "`"$File`"" -PassThru
if ($q.WaitForExit(15000)) {
  Write-Host "second launch exited ($($q.ExitCode))"
} else {
  Write-Host "second launch is still running: the handover failed"
  $q.Kill(); $p.Kill(); exit 1
}
$p.Kill()
