#!/usr/bin/env bash
# Starts the packed Linux app the way a user gets it and checks that it works:
#   1. the .deb installs; `appmenu --check` and `appmenu-cli --version` run
#   2. the AppImage runs `--check` with its bundled appmenu-cli
#   3. the installed app opens its window under Xvfb; a screenshot is saved
#      to <out-dir>/screenshot-linux.png
# Needs root rights for apt (sudo in CI), xvfb, xdotool and ImageMagick.
# Usage: scripts/smoke-linux.sh [dist-dir] [out-dir]   (default: dist, dist)
set -euo pipefail
cd "$(dirname "$0")/.."
DIST=${1:-dist}
OUT=$(mkdir -p "${2:-$DIST}" && cd "${2:-$DIST}" && pwd)
DIST=$(cd "$DIST" && pwd)
DEB=$(ls "$DIST"/*.deb | head -n1)
IMG=$(ls "$DIST"/*.AppImage | head -n1)
SUDO=$([ "$(id -u)" = 0 ] && echo || echo sudo)

echo "== .deb: $DEB"
$SUDO apt-get install -y "$DEB"
appmenu --version
appmenu-cli --version
report=$(appmenu --check) || { echo "$report"; exit 1; }
echo "$report"
grep -qx "ok    appmenu-cli  /usr/bin/appmenu-cli" <<<"$report" \
  || { echo "appmenu does not use the appmenu-cli from its package" >&2; exit 1; }

echo "== AppImage: $IMG"
chmod +x "$IMG"
# Extract-and-run needs no FUSE, so this works in containers as well.
report=$(APPIMAGE_EXTRACT_AND_RUN=1 "$IMG" --check) || { echo "$report"; exit 1; }
echo "$report"
# The .deb put another appmenu-cli on PATH; the AppImage must use its own.
cli=$(sed -n 's/^ok    appmenu-cli  //p' <<<"$report")
case "$cli" in
  /usr/bin/appmenu-cli | "") echo "the AppImage does not use its bundled appmenu-cli" >&2; exit 1 ;;
esac

echo "== window"
HOME_DIR=$(mktemp -d)
LOG="$HOME_DIR/appmenu.log"
export SMOKE_HOME="$HOME_DIR" SMOKE_LOG="$LOG" SMOKE_SHOT="$OUT/screenshot-linux.png"
xvfb-run -a -s "-screen 0 1280x900x24" bash -c '
  HOME="$SMOKE_HOME" LANG=en_US.UTF-8 appmenu >"$SMOKE_LOG" 2>&1 &
  pid=$!
  # The window appears within seconds; give slow runners some room.
  win=$(timeout 60 xdotool search --sync --name "^Appmenu$" | head -n1) || true
  if [ -z "$win" ] || ! kill -0 "$pid" 2>/dev/null; then
    echo "no Appmenu window" >&2; cat "$SMOKE_LOG" >&2; exit 1
  fi
  sleep 6 # store data and the first animation
  kill -0 "$pid" || { echo "Appmenu stopped after opening" >&2; cat "$SMOKE_LOG" >&2; exit 1; }
  import -window root "$SMOKE_SHOT"
  kill "$pid"
'
echo "screenshot: $SMOKE_SHOT"
