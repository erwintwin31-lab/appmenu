#!/usr/bin/env bash
# Writes the Arch Linux PKGBUILD (appmenu-bin) for a packed .deb.
# Usage: scripts/make-pkgbuild.sh <deb> <source> > PKGBUILD
#   <source>: where makepkg gets the .deb, a release download URL, or the
#             file name of a .deb next to the PKGBUILD (for local tests)
set -euo pipefail
DEB=$(realpath "$1")
cd "$(dirname "$0")/.."
SOURCE=$2
VERSION=$(sed -n 's/^version = "\(.*\)"$/\1/p' native/Cargo.toml | head -n1)
case "$(basename "$DEB")" in
  "Appmenu_${VERSION}_amd64.deb") ;;
  *) echo "expected Appmenu_${VERSION}_amd64.deb, got $DEB" >&2; exit 1 ;;
esac
SHA=$(sha256sum "$DEB" | cut -d' ' -f1)
sed -e "s|@VERSION@|${VERSION}|" -e "s|@SOURCE@|${SOURCE}|" -e "s|@SHA256@|${SHA}|" \
  packaging/arch/PKGBUILD.in
