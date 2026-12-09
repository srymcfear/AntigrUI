param(
    [switch]$NoStartup,
    [switch]$WatchThemes,
    [switch]$ForceRebuild
)

$ErrorActionPreference = 'Stop'

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$RepoRoot = Split-Path -Parent $ScriptDir
$CliExe = Join-Path $RepoRoot 'target\release\agy-theme.exe'
$DaemonExe = Join-Path $RepoRoot 'target\release\agy-theme-daemon.exe'

# Stop any running agy-theme-daemon (including from older folders) so port 47821 and binary files are unlocked
Get-Process -Name 'agy-theme-daemon' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

$NeedsBuild = $ForceRebuild -or (-not (Test-Path $CliExe)) -or (-not (Test-Path $DaemonExe))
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

if ($NeedsBuild) {
    $CargoCmd = Get-Command cargo -ErrorAction SilentlyContinue
    if (-not $CargoCmd) {
        if (-not (Test-Path $CliExe) -or -not (Test-Path $DaemonExe)) {
            Write-Error "Release binaries missing and 'cargo' not found in PATH. Install Rust or build first."
        }
        Write-Host "[install-win] Note: 'cargo' not found; using prebuilt release binaries."
    } else {
        Write-Host "[install-win] Building Rust release binaries (cargo build --release)..."
        Push-Location $RepoRoot
        try {
            & $CargoCmd.Source build --release
            if ($LASTEXITCODE -ne 0) {
                Write-Error "cargo build --release failed with exit code $LASTEXITCODE."
            }
        } finally {
            Pop-Location
        }
    }
}

$ArgsList = @('--root', $RepoRoot, 'install')
if ($NoStartup) { $ArgsList += '--no-startup' }
if ($WatchThemes) { $ArgsList += '--watch-themes' }

& $CliExe @ArgsList
exit $LASTEXITCODE
