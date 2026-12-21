#!/usr/bin/env bash
# Packs the native app and the CLI for Linux: a .deb (cargo-deb, metadata in
# native/Cargo.toml) and an AppImage. Expects release builds of both:
#   cargo build --release --locked --manifest-path cli/Cargo.toml
#   cargo build --release --locked --manifest-path native/Cargo.toml
# Usage: scripts/package-linux.sh [out-dir]   (default: dist)
# APPIMAGETOOL may point to an appimagetool binary; otherwise it is downloaded.
set -euo pipefail
cd "$(dirname "$0")/.."
OUT=$(mkdir -p "${1:-dist}" && cd "${1:-dist}" && pwd)
VERSION=$(sed -n 's/^version = "\(.*\)"$/\1/p' native/Cargo.toml | head -n1)
APP=native/target/release/appmenu
CLI=cli/target/release/appmenu-cli
for f in "$APP" "$CLI"; do
  [ -x "$f" ] || { echo "missing release build: $f" >&2; exit 1; }
done

# .deb
cargo deb --manifest-path native/Cargo.toml --no-build --no-strip \
  --output "$OUT/Appmenu_${VERSION}_amd64.deb"

# AppImage
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
DIR="$WORK/Appmenu.AppDir"
install -Dm755 "$APP" "$DIR/usr/bin/appmenu"
install -Dm755 "$CLI" "$DIR/usr/bin/appmenu-cli"
install -Dm644 packaging/linux/appmenu.desktop "$DIR/usr/share/applications/appmenu.desktop"
install -Dm644 native/assets/appmenu.svg "$DIR/usr/share/icons/hicolor/scalable/apps/appmenu.svg"
for s in 128 256; do
  install -Dm644 "native/assets/appmenu-$s.png" "$DIR/usr/share/icons/hicolor/${s}x${s}/apps/appmenu.png"
done
cp packaging/linux/appmenu.desktop "$DIR/appmenu.desktop"
cp native/assets/appmenu-256.png "$DIR/appmenu.png"
ln -s appmenu.png "$DIR/.DirIcon"
ln -s usr/bin/appmenu "$DIR/AppRun"

TOOL=${APPIMAGETOOL:-}
if [ -z "$TOOL" ]; then
  TOOL="$WORK/appimagetool"
  # A fixed release with a known checksum, not the moving "continuous" build.
  curl -fsSL -o "$TOOL" \
    https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage
  echo "ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0  $TOOL" | sha256sum -c --quiet
  chmod +x "$TOOL"
fi
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$TOOL" --no-appstream "$DIR" \
  "$OUT/Appmenu_${VERSION}_amd64.AppImage"
ls -la "$OUT"
