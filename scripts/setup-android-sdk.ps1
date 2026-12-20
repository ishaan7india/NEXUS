# Official Android SDK Command-Line Setup for NEXUS (Milestone 4)
#
# Installs ONLY from official Google / Eclipse Adoptium sources:
#   - JDK 17 (if missing): EclipseAdoptium.Temurin.17.JDK via winget
#   - Official Android SDK Command-line Tools (dl.google.com)
#   - platform-tools (adb), emulator, platforms;android-35
#   - ONE compatible x86_64 system image (WHPX hardware-accelerated)
#
# NOTE: Do NOT execute without user approval (requires ~2.5-3.5 GB download
#       and acceptance of Google's Android SDK License Agreement).

param(
    [string]$SdkDir = "$env:LOCALAPPDATA\Android\Sdk",
    [string]$ApiLevel = "35",
    [string]$ImageTag = "google_apis",
    [switch]$AcceptLicenses
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

if (-not $AcceptLicenses) {
    Write-Host "Review Google's Android SDK License Agreement before proceeding:"
    Write-Host "  https://developer.android.com/studio/terms"
    Write-Host "Re-run with -AcceptLicenses after explicit approval."
    exit 1
}

# 1. Verify free disk space (require >= 10 GB)
$root = [System.IO.Path]::GetPathRoot($SdkDir)
$drive = $root.TrimEnd('\', ':')
$freeGb = [math]::Round((Get-PSDrive -Name $drive).Free / 1GB, 2)
Write-Host "Free space on ${drive}: $freeGb GB"
if ($freeGb -lt 10.0) {
    throw "Insufficient free space on ${drive}: ($freeGb GB < 10 GB required)."
}

# 2. Verify Java (refresh PATH / locate newly installed Temurin JDK 17 in same session)
if (-not (Get-Command java -ErrorAction SilentlyContinue)) {
    Write-Host "Installing Eclipse Temurin JDK 17 via winget..."
    winget install --id EclipseAdoptium.Temurin.17.JDK --exact --accept-package-agreements --accept-source-agreements
    if ($LASTEXITCODE -ne 0) { throw "JDK 17 installation failed (exit $LASTEXITCODE)." }
    $machinePath = [System.Environment]::GetEnvironmentVariable("Path", "Machine")
    $userPath = [System.Environment]::GetEnvironmentVariable("Path", "User")
    $env:PATH = "$machinePath;$userPath"
    $jdk = Get-ChildItem "C:\Program Files\Eclipse Adoptium" -Directory -Filter "jdk-17*" -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($jdk) {
        $env:JAVA_HOME = $jdk.FullName
        $env:PATH = "$($jdk.FullName)\bin;$env:PATH"
        Write-Host "Using JAVA_HOME=$($env:JAVA_HOME)"
    }
}
if (-not (Get-Command java -ErrorAction SilentlyContinue)) {
    throw "Java executable still not found on PATH after JDK installation."
}

# 3. Download official Android command-line tools
$cmdlineLatest = Join-Path $SdkDir "cmdline-tools\latest"
if (-not (Test-Path (Join-Path $cmdlineLatest "bin\sdkmanager.bat"))) {
    New-Item -ItemType Directory -Force -Path (Join-Path $SdkDir "cmdline-tools") | Out-Null
    $zipPath = Join-Path $env:TEMP "commandlinetools-win-latest.zip"
    $url = "https://dl.google.com/android/repository/commandlinetools-win-13114758_latest.zip"
    Write-Host "Downloading official Android command-line tools: $url"
    curl.exe -fSL --retry 3 -o $zipPath $url
    if ($LASTEXITCODE -ne 0) { throw "Failed to download command-line tools." }

    $extractTmp = Join-Path $env:TEMP "nexus-android-cmdline"
    if (Test-Path $extractTmp) { Remove-Item -Recurse -Force $extractTmp }
    Expand-Archive -Path $zipPath -DestinationPath $extractTmp -Force
    Move-Item -Path (Join-Path $extractTmp "cmdline-tools") -Destination $cmdlineLatest -Force
    Remove-Item -Force $zipPath -ErrorAction SilentlyContinue
}

# 4. Install required SDK packages via official sdkmanager
$env:ANDROID_HOME = $SdkDir
$env:ANDROID_SDK_ROOT = $SdkDir
$sdkmanager = Join-Path $cmdlineLatest "bin\sdkmanager.bat"
$sysImg = "system-images;android-$ApiLevel;$ImageTag;x86_64"

Write-Host "Accepting Android SDK licenses via official sdkmanager..."
1..15 | ForEach-Object { "y" } | & $sdkmanager --licenses | Out-Host

Write-Host "Installing platform-tools, emulator, platforms;android-$ApiLevel, and $sysImg ..."
& $sdkmanager "platform-tools" "emulator" "platforms;android-$ApiLevel" "$sysImg"
if ($LASTEXITCODE -ne 0) { throw "sdkmanager installation failed (exit $LASTEXITCODE)." }

Write-Host "`nAndroid SDK installation complete at: $SdkDir"
Write-Host "Verify with: nexus android doctor"
