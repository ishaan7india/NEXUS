# Fetches official Alpine Linux ARM64 netboot kernel/initramfs from dl-cdn.alpinelinux.org
# and verifies the download using the official SHA-256 checksum file.
# NOTE: Run only after confirming disk space and network access.

param(
    [string]$Version = "3.21.3",
    [string]$Branch = "v3.21",
    [string]$DestDir = "N:\NEXUS\images\alpine-arm64",
    [double]$MinFreeGb = 2.0
)

$ErrorActionPreference = "Stop"

# Verify free space on destination drive first.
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
$archiveName = "alpine-netboot-$Version-aarch64.tar.gz"
$shaName = "$archiveName.sha256"
$archivePath = Join-Path $DestDir $archiveName
$shaPath = Join-Path $DestDir $shaName

Write-Host "Downloading official Alpine Linux checksum: $baseUrl/$shaName"
Invoke-WebRequest -Uri "$baseUrl/$shaName" -OutFile $shaPath -UseBasicParsing

Write-Host "Downloading official Alpine Linux archive:  $baseUrl/$archiveName"
Invoke-WebRequest -Uri "$baseUrl/$archiveName" -OutFile $archivePath -UseBasicParsing

$expected = ((Get-Content $shaPath -Raw).Trim().Split(" ", [StringSplitOptions]::RemoveEmptyEntries)[0]).ToLowerInvariant()
$actual = (Get-FileHash -Path $archivePath -Algorithm SHA256).Hash.ToLowerInvariant()

if ($expected -ne $actual) {
    Remove-Item -Force $archivePath
    throw "SHA-256 verification FAILED! Expected $expected, got $actual. Deleted unverified archive."
}

Write-Host "SHA-256 verified OK: $actual"
Write-Host "Extracting kernel and initramfs into $DestDir ..."
tar -xzf $archivePath -C $DestDir

Write-Host "`nExtracted Alpine ARM64 files:"
Get-ChildItem -Path $DestDir -Recurse -Filter "*virt*" | Select-Object FullName, Length | Format-Table -AutoSize

Write-Host "Next steps:"
Write-Host "  nexus vm create --name `"NEXUS ARM64`" --arch arm64 --ram-mb 512 --vcpus 2 --kernel `"$DestDir\boot\vmlinuz-virt`" --initrd `"$DestDir\boot\initramfs-virt`" --cmdline `"console=ttyAMA0 earlycon=pl011,0x9000000 ip=dhcp modules=loop,squashfs,sd-mod,usb-storage`""
Write-Host "  nexus vm start <vm-id>"
