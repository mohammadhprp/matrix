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
ditto -c -k --keepParent "$work/Matrix.app" "$work/Matrix.zip"
unzip -tq "$work/Matrix.zip"

key=${MATRIX_UPDATE_KEY:-"$HOME/.local/share/matrix-release/signing"}
if [[ -f "$key" || -n "${MATRIX_UPDATE_KEY:-}" ]]; then
  ssh-keygen -Y sign -f "$key" -n matrix-update "$work/Matrix.zip"
  ssh-keygen -Y verify -f assets/update-signers -I matrix -n matrix-update \
    -s "$work/Matrix.zip.sig" < "$work/Matrix.zip"
else
  echo "No Matrix signing key found; skipping detached ZIP signature." >&2
fi

mkdir "$work/image"
ditto "$work/Matrix.app" "$work/image/Matrix.app"
ln -s /Applications "$work/image/Applications"
hdiutil create -volname Matrix -fs HFS+ -format UDZO -srcfolder "$work/image" "$work/Matrix.dmg"
hdiutil verify "$work/Matrix.dmg"
(
  cd "$work"
  for file in Matrix.dmg Matrix.zip; do
    shasum -a 256 "$file" > "$file.sha256"
    shasum -a 256 -c "$file.sha256"
  done
)
rm -rf dist/Matrix.app
rm -f dist/Matrix.zip.sig
mv "$work/Matrix.app" "$work"/Matrix.dmg* "$work"/Matrix.zip* dist/
