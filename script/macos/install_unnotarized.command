#!/bin/bash

set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
DMG_PATHS=("$SCRIPT_DIR"/*.dmg)

if (( ${#DMG_PATHS[@]} != 1 )); then
  echo "Expected exactly one WarpOss DMG next to this installer." >&2
  exit 1
fi

DMG_PATH="${DMG_PATHS[0]}"
CHECKSUM_PATH="$DMG_PATH.sha256"
APP_NAME="WarpOss.app"
DESTINATION="/Applications/$APP_NAME"
MOUNT_DIR="$(mktemp -d "${TMPDIR:-/tmp}/warposs-install.XXXXXX")"

cleanup() {
  hdiutil detach "$MOUNT_DIR" -quiet >/dev/null 2>&1 || true
  rmdir "$MOUNT_DIR" 2>/dev/null || true
}
trap cleanup EXIT

if [[ ! -f "$CHECKSUM_PATH" ]]; then
  echo "The DMG checksum file is missing." >&2
  exit 1
fi
(cd "$SCRIPT_DIR" && shasum -a 256 -c "$(basename "$CHECKSUM_PATH")")

# A browser marks downloaded files as quarantined. Removing that attribute for
# this explicitly launched installer keeps Gatekeeper enabled while allowing
# the ad-hoc signed app to run after installation.
xattr -dr com.apple.quarantine "$DMG_PATH" 2>/dev/null || true
hdiutil attach "$DMG_PATH" -readonly -nobrowse -noautoopen -mountpoint "$MOUNT_DIR" >/dev/null

APP_SOURCE="$MOUNT_DIR/$APP_NAME"
if [[ ! -d "$APP_SOURCE" ]]; then
  echo "The DMG does not contain $APP_NAME." >&2
  exit 1
fi

xattr -dr com.apple.quarantine "$APP_SOURCE" 2>/dev/null || true
codesign --verify --deep --strict "$APP_SOURCE"

if [[ -w /Applications ]]; then
  rm -rf "$DESTINATION"
  ditto "$APP_SOURCE" "$DESTINATION"
  xattr -dr com.apple.quarantine "$DESTINATION" 2>/dev/null || true
else
  sudo rm -rf "$DESTINATION"
  sudo ditto "$APP_SOURCE" "$DESTINATION"
  sudo xattr -dr com.apple.quarantine "$DESTINATION" 2>/dev/null || true
fi

codesign --verify --deep --strict "$DESTINATION"
echo "Installed $APP_NAME in /Applications with its quarantine attribute removed."
open "$DESTINATION"
