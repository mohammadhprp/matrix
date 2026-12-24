#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release --target-dir target
version=$(awk -F '"' '/^version = /{print $2; exit}' Cargo.toml)
mkdir -p dist
work=$(mktemp -d dist/build.XXXXXXXX)
trap 'rm -rf "$work"' EXIT
contents="$work/matrix.app/Contents"
icons="$work/matrix.iconset"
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
iconutil -c icns "$icons" -o "$contents/Resources/matrix.icns"
cat > "$contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>matrix</string>
  <key>CFBundleDisplayName</key><string>matrix</string>
  <key>CFBundleIdentifier</key><string>com.github.mohammadhprp.matrix</string>
  <key>CFBundleExecutable</key><string>matrix</string>
  <key>CFBundleIconFile</key><string>matrix.icns</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>NSAppleEventsUsageDescription</key><string>Open SSH sessions you choose in Terminal.</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
plutil -lint "$contents/Info.plist"
codesign --force --sign - "$work/matrix.app"
codesign --verify --strict "$work/matrix.app"
ditto -c -k --keepParent "$work/matrix.app" "$work/matrix.zip"
unzip -tq "$work/matrix.zip"

key=${MATRIX_UPDATE_KEY:-"$HOME/.local/share/matrix-release/signing"}
if [[ -f "$key" || -n "${MATRIX_UPDATE_KEY:-}" ]]; then
  ssh-keygen -Y sign -f "$key" -n matrix-update "$work/matrix.zip"
  ssh-keygen -Y verify -f assets/update-signers -I matrix -n matrix-update \
    -s "$work/matrix.zip.sig" < "$work/matrix.zip"
else
  echo "No matrix signing key found; skipping detached ZIP signature." >&2
fi

mkdir "$work/image"
ditto "$work/matrix.app" "$work/image/matrix.app"
ln -s /Applications "$work/image/Applications"
hdiutil create -volname matrix -fs HFS+ -format UDZO -srcfolder "$work/image" "$work/matrix.dmg"
hdiutil verify "$work/matrix.dmg"
(
  cd "$work"
  for file in matrix.dmg matrix.zip; do
    shasum -a 256 "$file" > "$file.sha256"
    shasum -a 256 -c "$file.sha256"
  done
)
rm -rf dist/matrix.app
rm -f dist/matrix.{dmg,dmg.sha256,zip,zip.sha256,zip.sig}
mv "$work/matrix.app" "$work"/matrix.dmg* "$work"/matrix.zip* dist/
