#!/usr/bin/env bash
# Builds Zahualli Web Studio for macOS (run on a Mac with Rust installed):
#   dist/macos/Zahualli Web Studio.app   (universal: Apple silicon + Intel)
#   dist/macos/ZahualliWebStudio-<version>.dmg
# Usage, from the app folder:  bash packaging/build-macos.sh
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin

DIST=dist/macos
APP="$DIST/Zahualli Web Studio.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create -output "$APP/Contents/MacOS/zahualli" \
  target/aarch64-apple-darwin/release/zahualli \
  target/x86_64-apple-darwin/release/zahualli

# Icon: 512 px PNG -> .icns
ICONSET="$DIST/icon.iconset"
mkdir -p "$ICONSET"
"$APP/Contents/MacOS/zahualli" --export-icon "$DIST/icon.png"
for s in 16 32 64 128 256 512; do
  sips -z $s $s "$DIST/icon.png" --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"
rm -rf "$ICONSET"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Zahualli Web Studio</string>
  <key>CFBundleDisplayName</key><string>Zahualli Web Studio</string>
  <key>CFBundleIdentifier</key><string>com.zahualli.webstudio</string>
  <key>CFBundleVersion</key><string>${VERSION}</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleExecutable</key><string>zahualli</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>10.15</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>CFBundleDocumentTypes</key>
  <array>
    <dict>
      <key>CFBundleTypeName</key><string>Web document</string>
      <key>CFBundleTypeRole</key><string>Editor</string>
      <key>CFBundleTypeExtensions</key>
      <array><string>html</string><string>htm</string><string>css</string><string>js</string><string>php</string></array>
    </dict>
  </array>
</dict>
</plist>
PLIST

# Ad-hoc signature so it opens locally (use your Developer ID to distribute)
codesign --force --deep --sign - "$APP" || true

hdiutil create -volname "Zahualli Web Studio" -srcfolder "$APP" -ov -format UDZO "$DIST/ZahualliWebStudio-${VERSION}.dmg"
echo "Done: $DIST"
