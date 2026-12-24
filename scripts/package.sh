#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release --target-dir target
version=$(awk -F '"' '/^version = /{print $2; exit}' Cargo.toml)
mkdir -p dist
work=$(mktemp -d dist/build.XXXXXXXX)
trap 'rm -rf "$work"' EXIT
contents="$work/Matrix.app/Contents"
icons="$work/Matrix.iconset"
mkdir -p "$contents/MacOS" "$contents/Resources" "$icons"
install -m 755 target/release/matrix "$contents/MacOS/matrix"
cp assets/fonts/OFL.txt "$contents/Resources/OpenMono-LICENSE.txt"
for size in 16 32 128 256 512; do
  for scale in 1 2; do
    suffix=""
    if [[ $scale == 2 ]]; then suffix="@2x"; fi
    pixels=$((size * scale))
    sips -z "$pixels" "$pixels" assets/app-icon.png --out "$icons/icon_${size}x${size}${suffix}.png" >/dev/null
  done
done
iconutil -c icns "$icons" -o "$contents/Resources/Matrix.icns"
cat > "$contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Matrix</string>
  <key>CFBundleIdentifier</key><string>com.github.mohammadhprp.matrix</string>
  <key>CFBundleExecutable</key><string>matrix</string>
  <key>CFBundleIconFile</key><string>Matrix.icns</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
plutil -lint "$contents/Info.plist"
codesign --force --sign - "$work/Matrix.app"
codesign --verify --strict "$work/Matrix.app"
rm -rf dist/Matrix.app
mv "$work/Matrix.app" dist/
