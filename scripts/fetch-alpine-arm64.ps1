# Fetches the official Alpine Linux ARM64 virtual-optimized ISO from dl-cdn.alpinelinux.org,
# verifies its official SHA-256 checksum, and extracts boot/vmlinuz-virt, boot/initramfs-virt,
# and boot/modloop-virt for QEMU ARM64 `virt` direct kernel boot.
#
# NOTE: Do NOT execute without confirming available disk space and user approval.

param(
    [string]$Version = "3.25.1",
    [string]$Branch = "v3.25",
    [string]$DestDir = "N:\NEXUS\images\alpine-arm64",
    [double]$MinFreeGb = 2.0
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

# Verify free space on destination drive first (note: N: maps via subst to C:\NEXUS).
$root = [System.IO.Path]::GetPathRoot($DestDir)
$driveLetter = $root.TrimEnd('\', ':')
$psDrive = Get-PSDrive -Name $driveLetter -ErrorAction Stop
$freeGb = [math]::Round($psDrive.Free / 1GB, 2)
Write-Host "Free space on ${driveLetter}: $freeGb GB"
if ($freeGb -lt $MinFreeGb) {
    throw "Insufficient free space on ${driveLetter}: ($freeGb GB < $MinFreeGb GB required)."
}

New-Item -ItemType Directory -Force -Path $DestDir | Out-Null

$baseUrl = "https://dl-cdn.alpinelinux.org/alpine/$Branch/releases/aarch64"
$isoName = "alpine-virt-$Version-aarch64.iso"
$shaName = "$isoName.sha256"
$isoPath = Join-Path $DestDir $isoName
$shaPath = Join-Path $DestDir $shaName

if (Test-Path $isoPath) {
    Write-Host "Refusing to overwrite existing image: $isoPath"
    Write-Host "Delete or move it manually if you want to re-download."
    exit 1
}

Write-Host "Downloading official Alpine Linux checksum: $baseUrl/$shaName"
curl.exe -fSL --retry 3 -o $shaPath "$baseUrl/$shaName"
if ($LASTEXITCODE -ne 0) { throw "Failed to download checksum file (exit $LASTEXITCODE)." }

Write-Host "Downloading official Alpine Linux virt ISO (~102 MB): $baseUrl/$isoName"
curl.exe -fSL --retry 3 -o $isoPath "$baseUrl/$isoName"
if ($LASTEXITCODE -ne 0) {
    if (Test-Path $isoPath) { Remove-Item -Force $isoPath }
    throw "Failed to download Alpine ISO (exit $LASTEXITCODE)."
}

$expected = ((Get-Content $shaPath -Raw).Trim().Split(" ", [StringSplitOptions]::RemoveEmptyEntries)[0]).ToLowerInvariant()
$actual = (Get-FileHash -Path $isoPath -Algorithm SHA256).Hash.ToLowerInvariant()

if ($expected -ne $actual) {
    Remove-Item -Force $isoPath
    throw "SHA-256 verification FAILED! Expected $expected, got $actual. Deleted unverified ISO."
}

Write-Host "SHA-256 verified OK: $actual"
Write-Host "Extracting boot artifacts (vmlinuz-virt, initramfs-virt, modloop-virt) using Windows tar..."
$bootDir = Join-Path $DestDir "boot"
New-Item -ItemType Directory -Force -Path $bootDir | Out-Null
tar -xf $isoPath -C $DestDir boot/vmlinuz-virt boot/initramfs-virt boot/modloop-virt
if ($LASTEXITCODE -ne 0) {
    throw "tar extraction failed (exit code $LASTEXITCODE). The verified ISO remains at $isoPath."
}

Write-Host "`nVerified Alpine Linux $Version (aarch64) files:"
Get-ChildItem -Path $bootDir | Select-Object Name, Length | Format-Table -AutoSize

Write-Host "Next steps:"
Write-Host "  nexus vm create --name `"NEXUS ARM64`" --arch arm64 --ram-mb 512 --vcpus 2 --kernel `"$bootDir\vmlinuz-virt`" --initrd `"$bootDir\initramfs-virt`" --cmdline `"console=ttyAMA0 earlycon=pl011,0x9000000 ip=dhcp modules=loop,squashfs,sd-mod,virtio_blk,virtio_net modloop=https://dl-cdn.alpinelinux.org/alpine/$Branch/releases/aarch64/netboot/modloop-virt`""
Write-Host "  nexus vm start <vm-id>"
Write-Host "  (Alternatively, mount/attach $isoPath for fully offline modloop & apks.)"
