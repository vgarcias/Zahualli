#!/usr/bin/env bash
# Builds Zahualli Web Studio for Linux (run on Linux with Rust installed):
#   dist/linux/ZahualliWebStudio-<version>-linux-x86_64.tar.gz   (program + desktop entry + icon)
#   dist/linux/ZahualliWebStudio-<version>-x86_64.AppImage        (if appimagetool is installed)
# Build needs: sudo apt install build-essential libgtk-3-dev libxkbcommon-dev libwayland-dev
# Usage, from the app folder:  bash packaging/build-linux.sh
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
cargo build --release

DIST=dist/linux
APPDIR="$DIST/ZahualliWebStudio.AppDir"
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/icons/hicolor/512x512/apps"
cp target/release/zahualli "$APPDIR/usr/bin/zahualli"
"$APPDIR/usr/bin/zahualli" --export-icon "$APPDIR/usr/share/icons/hicolor/512x512/apps/zahualli.png" || true
cp "$APPDIR/usr/share/icons/hicolor/512x512/apps/zahualli.png" "$APPDIR/zahualli.png" || true

cat > "$APPDIR/usr/share/applications/zahualli.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Zahualli Web Studio
Comment=Design, code and preview websites
Exec=zahualli %F
Icon=zahualli
Categories=Development;WebDevelopment;IDE;
MimeType=text/html;text/css;application/javascript;application/x-php;
Terminal=false
DESKTOP
cp "$APPDIR/usr/share/applications/zahualli.desktop" "$APPDIR/zahualli.desktop"
cat > "$APPDIR/AppRun" <<'RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/zahualli" "$@"
RUN
chmod +x "$APPDIR/AppRun"

tar -C "$APPDIR" -czf "$DIST/ZahualliWebStudio-${VERSION}-linux-x86_64.tar.gz" usr
echo "Archive: $DIST/ZahualliWebStudio-${VERSION}-linux-x86_64.tar.gz"

if command -v appimagetool >/dev/null 2>&1; then
  ARCH=x86_64 appimagetool "$APPDIR" "$DIST/ZahualliWebStudio-${VERSION}-x86_64.AppImage"
  echo "AppImage: $DIST/ZahualliWebStudio-${VERSION}-x86_64.AppImage"
else
  echo "appimagetool not found: skipping the AppImage (the tar.gz is ready)."
fi
