#!/usr/bin/env bash
# Packs the native app and the CLI for Windows: an NSIS setup (per user, no
# admin rights) and the portable exe. Runs in Git Bash on Windows, or on Linux
# with makensis for a dry run. Expects release builds of both:
#   cargo build --release --locked --manifest-path cli/Cargo.toml
#   cargo build --release --locked --manifest-path native/Cargo.toml
# Usage: scripts/package-windows.sh [out-dir]   (default: dist)
set -euo pipefail
cd "$(dirname "$0")/.."
OUT=$(mkdir -p "${1:-dist}" && cd "${1:-dist}" && pwd)
VERSION=$(sed -n 's/^version = "\(.*\)"$/\1/p' native/Cargo.toml | head -n1)
APP=native/target/release/appmenu.exe
CLI=cli/target/release/appmenu-cli.exe
for f in "$APP" "$CLI"; do
  [ -f "$f" ] || { echo "missing release build: $f" >&2; exit 1; }
done

STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT
cp "$APP" "$CLI" native/assets/appmenu.ico "$STAGE/"

NSIS=$(command -v makensis || true)
for p in "/c/Program Files (x86)/NSIS/makensis.exe" "/c/Program Files/NSIS/makensis.exe"; do
  if [ -z "$NSIS" ] && [ -x "$p" ]; then NSIS=$p; fi
done
[ -n "$NSIS" ] || { echo "makensis not found (install NSIS)" >&2; exit 1; }

win() { if command -v cygpath >/dev/null; then cygpath -w "$1"; else printf '%s' "$1"; fi; }
"$NSIS" -V2 -DVERSION="$VERSION" -DSRC="$(win "$STAGE")" \
  -DOUT="$(win "$OUT/Appmenu_${VERSION}_x64-setup.exe")" packaging/windows/appmenu.nsi
cp "$APP" "$OUT/Appmenu_${VERSION}_portable.exe"
ls -la "$OUT"
