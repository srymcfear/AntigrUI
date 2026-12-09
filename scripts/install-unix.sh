#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
CLI_BIN="$REPO_ROOT/target/release/agy-theme"
DAEMON_BIN="$REPO_ROOT/target/release/agy-theme-daemon"

needs_build=0
if [ ! -x "$CLI_BIN" ] || [ ! -x "$DAEMON_BIN" ]; then
    needs_build=1
elif [ "$REPO_ROOT/Cargo.toml" -nt "$CLI_BIN" ] || [ "$REPO_ROOT/Cargo.toml" -nt "$DAEMON_BIN" ]; then
    needs_build=1
elif [ -d "$REPO_ROOT/src" ] && [ -n "$(find "$REPO_ROOT/src" -type f -name '*.rs' \( -newer "$CLI_BIN" -o -newer "$DAEMON_BIN" \) -print -quit 2>/dev/null)" ]; then
    needs_build=1
fi

if [ "$needs_build" -eq 1 ]; then
    if ! command -v cargo >/dev/null 2>&1; then
        if [ ! -x "$CLI_BIN" ] || [ ! -x "$DAEMON_BIN" ]; then
            echo "[install-unix] Error: Rust release binaries missing and 'cargo' not found in PATH." >&2
            exit 1
        fi
        echo "[install-unix] Note: 'cargo' not found; using prebuilt release binaries."
    else
        echo "[install-unix] Building Rust release binaries..."
        (cd "$REPO_ROOT" && cargo build --release)
    fi
fi

cmd="${1:-install}"
shift || true

case "$cmd" in
    --foreground|foreground|run)
        exec "$CLI_BIN" --root "$REPO_ROOT" daemon "$@"
        ;;
    stop)
        exec "$CLI_BIN" --root "$REPO_ROOT" stop
        ;;
    status)
        exec "$CLI_BIN" --root "$REPO_ROOT" status
        ;;
    uninstall)
        exec "$CLI_BIN" --root "$REPO_ROOT" uninstall
        ;;
    install)
        exec "$CLI_BIN" --root "$REPO_ROOT" install "$@"
        ;;
    *)
        echo "Usage: $0 [install|--foreground|stop|status|uninstall] [--no-startup] [--watch-themes]" >&2
        exit 2
        ;;
esac
