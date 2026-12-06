# The full path of a Windows SDK tool (makeappx.exe, makepri.exe,
# signtool.exe), from the newest SDK installed:
#
#   $makeappx = & packaging/windows/sdk-tool.ps1 makeappx.exe
param([Parameter(Mandatory = $true)][string]$Name)
$ErrorActionPreference = 'Stop'
$found = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\$Name" -ErrorAction SilentlyContinue |
    Sort-Object { [version]$_.Directory.Parent.Name } |
    Select-Object -Last 1
if (-not $found) { throw "$Name not found: install the Windows 10/11 SDK" }
$found.FullName
