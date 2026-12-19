# Read-only host inspection helper for NEXUS development.
$ErrorActionPreference = 'Continue'
Write-Host "=== subst ==="
subst
Write-Host "=== Virtualization ==="
Get-CimInstance Win32_ComputerSystem | Select-Object HypervisorPresent | Format-List
Write-Host "WinHvPlatform.dll: $(Test-Path 'C:\Windows\System32\WinHvPlatform.dll')"
Get-CimInstance Win32_OptionalFeature -Filter "Name='HypervisorPlatform' OR Name='VirtualMachinePlatform'" -ErrorAction SilentlyContinue | Select-Object Name, InstallState | Format-Table -AutoSize
Write-Host "=== Toolchains ==="
foreach ($c in @('git','rustc','cargo','node','npm.cmd','python','qemu-system-aarch64','qemu-system-x86_64','adb','emulator','java')) {
    $f = Get-Command $c -ErrorAction SilentlyContinue
    if ($f) { Write-Host "FOUND   $c -> $($f.Source)" } else { Write-Host "MISSING $c" }
}
