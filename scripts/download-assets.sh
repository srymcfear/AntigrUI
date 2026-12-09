#!/usr/bin/env bash
set -euo pipefail

RELEASE_BASE_URL="${AGY_ASSETS_RELEASE_URL:-https://github.com/srymcfear/AntigraUI/releases/download/assets-v1}"
RELEASE_BASE_URL="${RELEASE_BASE_URL%/}"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
ASSETS_DIR="$REPO_ROOT/themes/assets"
mkdir -p "$ASSETS_DIR"

sha256_file() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{print tolower($1)}'
    else
        shasum -a 256 "$1" | awk '{print tolower($1)}'
    fi
}

download_asset() {
    local name="$1"
    local expected="$2"
    local dest="$ASSETS_DIR/$name"

    if [ -f "$dest" ]; then
        local cur
        cur="$(sha256_file "$dest")"
        if [ "$cur" = "$expected" ]; then
            echo "[assets] Already present & verified: $name"
            return 0
        fi
    fi

    local url="$RELEASE_BASE_URL/$name"
    local tmp="$dest.download"
    echo "[assets] Downloading $name from $url ..."
    curl -fL --retry 3 -o "$tmp" "$url"

    local got
    got="$(sha256_file "$tmp")"
    if [ "$got" != "$expected" ]; then
        rm -f "$tmp"
        echo "[assets] Error: SHA-256 mismatch for $name (expected $expected, got $got)" >&2
        exit 1
    fi
    mv -f "$tmp" "$dest"
    echo "[assets] Verified & saved: $dest"
}

download_asset "wallpapergeminichan.mp4" "0a5b55397dbec9e6f961ad8c9104e7eb5fe088ea3f54ccf86d1826df1f91abcb"
download_asset "furina-bg.mp4" "4e82b4461f87fa01fbb972dfbe0097a33f351a71088a5fb1f778c0139a87a539"

echo "[assets] All release video assets are ready."
