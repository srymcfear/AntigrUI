param(
    [string]$ReleaseBaseUrl = $env:AGY_ASSETS_RELEASE_URL
)

$ErrorActionPreference = 'Stop'

if (-not $ReleaseBaseUrl) {
    $ReleaseBaseUrl = 'https://github.com/srymcfear/AntigraUI/releases/download/assets-v1'
}
$ReleaseBaseUrl = $ReleaseBaseUrl.TrimEnd('/')

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$RepoRoot = Split-Path -Parent $ScriptDir
$AssetsDir = Join-Path $RepoRoot 'themes\assets'
New-Item -ItemType Directory -Force -Path $AssetsDir | Out-Null

$Assets = @(
    @{ Name = 'wallpapergeminichan.mp4'; Sha256 = '0a5b55397dbec9e6f961ad8c9104e7eb5fe088ea3f54ccf86d1826df1f91abcb' },
    @{ Name = 'furina-bg.mp4';           Sha256 = '4e82b4461f87fa01fbb972dfbe0097a33f351a71088a5fb1f778c0139a87a539' }
)

foreach ($Asset in $Assets) {
    $Dest = Join-Path $AssetsDir $Asset.Name
    if (Test-Path $Dest) {
        $CurHash = (Get-FileHash -Path $Dest -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($CurHash -eq $Asset.Sha256) {
            Write-Host "[assets] Already present & verified: $($Asset.Name)"
            continue
        }
    }

    $Url = "$ReleaseBaseUrl/$($Asset.Name)"
    $Tmp = "$Dest.download"
    Write-Host "[assets] Downloading $($Asset.Name) from $Url ..."
    Invoke-WebRequest -Uri $Url -OutFile $Tmp -UseBasicParsing

    $GotHash = (Get-FileHash -Path $Tmp -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($GotHash -ne $Asset.Sha256) {
        Remove-Item $Tmp -Force -ErrorAction SilentlyContinue
        throw "SHA-256 mismatch for $($Asset.Name): expected $($Asset.Sha256), got $GotHash"
    }
    Move-Item -Path $Tmp -Destination $Dest -Force
    Write-Host "[assets] Verified & saved: $Dest"
}

Write-Host "[assets] All release video assets are ready."
