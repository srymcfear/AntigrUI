param(
    [switch]$NoStartup,
    [switch]$WatchThemes,
    [switch]$ForceRebuild,
    [switch]$ForceDownload
)

$ErrorActionPreference = 'Stop'

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$RepoRoot = Split-Path -Parent $ScriptDir
$ReleaseDir = Join-Path $RepoRoot 'target\release'
$CliExe = Join-Path $ReleaseDir 'agy-theme.exe'
$DaemonExe = Join-Path $ReleaseDir 'agy-theme-daemon.exe'
$ReleaseBaseUrl = if ($env:AGY_RELEASE_URL) { $env:AGY_RELEASE_URL.TrimEnd('/') } else { 'https://github.com/srymcfear/AntigrUI/releases/latest/download' }

# Stop any running agy-theme-daemon (including from older folders) so port 47821 and binary files are unlocked
Get-Process -Name 'agy-theme-daemon' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

function Download-PrebuiltBinaries {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    New-Item -ItemType Directory -Force -Path $ReleaseDir | Out-Null
    foreach ($Name in @('agy-theme.exe', 'agy-theme-daemon.exe')) {
        $Url = "$ReleaseBaseUrl/$Name"
        $Dest = Join-Path $ReleaseDir $Name
        $Tmp = "$Dest.download"
        Write-Host "[install-win] Downloading prebuilt $Name from $Url ..."
        try {
            Invoke-WebRequest -Uri $Url -OutFile $Tmp -UseBasicParsing -ErrorAction Stop
            if (-not (Test-Path $Tmp) -or ((Get-Item $Tmp).Length -lt 65536)) {
                throw "Downloaded file '$Name' is unexpectedly small or empty."
            }
            Move-Item -Force -Path $Tmp -Destination $Dest
        } catch {
            Remove-Item -Force -ErrorAction SilentlyContinue $Tmp
            Write-Host "[install-win] Download failed for ${Name}: $($_.Exception.Message)"
            return $false
        }
    }
    return ((Test-Path $CliExe) -and (Test-Path $DaemonExe))
}

$BinariesExist = (Test-Path $CliExe) -and (Test-Path $DaemonExe)
if ($ForceDownload) {
    if (-not (Download-PrebuiltBinaries)) {
        Write-Error "Failed to download prebuilt binaries from $ReleaseBaseUrl."
    }
    $BinariesExist = $true
}

$NeedsBuild = $ForceRebuild -or (-not $BinariesExist)
if (-not $NeedsBuild) {
    $BinTime = (Get-Item $CliExe).LastWriteTimeUtc
    $DaemonTime = (Get-Item $DaemonExe).LastWriteTimeUtc
    if ($DaemonTime -lt $BinTime) { $BinTime = $DaemonTime }
    $SrcDir = Join-Path $RepoRoot 'src'
    $CargoToml = Join-Path $RepoRoot 'Cargo.toml'
    if ((Test-Path $CargoToml) -and ((Get-Item $CargoToml).LastWriteTimeUtc -gt $BinTime)) {
        $NeedsBuild = $true
    } elseif (Test-Path $SrcDir) {
        $Newer = Get-ChildItem -Path $SrcDir -Recurse -File -Filter '*.rs' | Where-Object { $_.LastWriteTimeUtc -gt $BinTime } | Select-Object -First 1
        if ($Newer) { $NeedsBuild = $true }
    }
}

if ($NeedsBuild -and -not $ForceDownload) {
    $BuiltOk = $false
    $CargoCmd = Get-Command cargo -ErrorAction SilentlyContinue
    if ($ForceRebuild -or ($CargoCmd -and $BinariesExist)) {
        if ($CargoCmd) {
            Write-Host "[install-win] Building Rust release binaries (cargo build --release)..."
            Push-Location $RepoRoot
            try {
                & $CargoCmd.Source build --release
                if ($LASTEXITCODE -eq 0) {
                    $BuiltOk = $true
                } else {
                    Write-Host "[install-win] Local cargo build failed (exit $LASTEXITCODE); trying prebuilt GitHub Release binaries..."
                }
            } finally {
                Pop-Location
            }
        }
    }

    if (-not $BuiltOk) {
        if (Download-PrebuiltBinaries) {
            Write-Host "[install-win] Downloaded prebuilt Windows binaries successfully."
            $BuiltOk = $true
        } elseif ($CargoCmd) {
            Write-Host "[install-win] Prebuilt download unavailable; building locally with cargo build --release..."
            Push-Location $RepoRoot
            try {
                & $CargoCmd.Source build --release
                if ($LASTEXITCODE -eq 0) {
                    $BuiltOk = $true
                }
            } finally {
                Pop-Location
            }
        }
    }

    if (-not $BuiltOk -and (-not (Test-Path $CliExe) -or -not (Test-Path $DaemonExe))) {
        Write-Error "Could not download prebuilt binaries from $ReleaseBaseUrl and local Rust build failed/unavailable. Install Rust + Visual Studio C++ Build Tools or place agy-theme.exe & agy-theme-daemon.exe into target\release\."
    }
}

$ArgsList = @('--root', $RepoRoot, 'install')
if ($NoStartup) { $ArgsList += '--no-startup' }
if ($WatchThemes) { $ArgsList += '--watch-themes' }

& $CliExe @ArgsList
exit $LASTEXITCODE
