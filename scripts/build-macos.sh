#!/bin/bash
set -euo pipefail

cd "$(dirname "$0")/.."
output_dir="${RUSTCRAFT_DIST_DIR:-dist}"
app_name=Minecraft
app="$output_dir/$app_name.app"
archive="$output_dir/$app_name-macOS.zip"
if [[ -e "$app" || -e "$archive" ]]; then
  echo "Output already exists. Set RUSTCRAFT_DIST_DIR to a fresh directory." >&2
  exit 1
fi
build_dir="$(mktemp -d)"
trap 'rm -rf "$build_dir"' EXIT

# Cargo and the packaging tools use the SDK selected by xcode-select.
export MACOSX_DEPLOYMENT_TARGET=12.0
target_dir="${CARGO_TARGET_DIR:-target}"

case "${1:-native}" in
  native)
    cargo build --release --locked --offline
    executable="$target_dir/release/rustcraft"
    ;;
  universal)
    for arch in aarch64 x86_64; do
      cargo build --release --locked --offline --target "$arch-apple-darwin"
    done
    lipo -create \
      "$target_dir/aarch64-apple-darwin/release/rustcraft" \
      "$target_dir/x86_64-apple-darwin/release/rustcraft" \
      -output "$build_dir/rustcraft"
    executable="$build_dir/rustcraft"
    ;;
  *)
    echo 'Usage: scripts/build-macos.sh [native|universal]' >&2
    exit 2
    ;;
esac

staged_app="$build_dir/$app_name.app"
contents="$staged_app/Contents"
mkdir -p "$contents/MacOS" "$contents/Resources" "$output_dir"
cp "$executable" "$contents/MacOS/rustcraft"
cp assets/OFL.txt assets/horizon/Monocraft-OFL.txt \
  assets/horizon/LICENSE-pixelarticons.txt assets/horizon/SOURCES.md "$contents/Resources/"
cat > "$contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>$app_name</string>
  <key>CFBundleDisplayName</key><string>$app_name</string>
  <key>CFBundleIdentifier</key><string>local.rustcraft.game</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleExecutable</key><string>rustcraft</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>CFBundleVersion</key><string>3</string>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.games</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

iconset="$build_dir/AppIcon.iconset"
mkdir -p "$iconset"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" assets/rust-icon.png --out "$iconset/icon_${size}x${size}.png" >/dev/null
  sips -z "$((size * 2))" "$((size * 2))" assets/rust-icon.png --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$contents/Resources/AppIcon.icns"
plutil -lint "$contents/Info.plist"
codesign --sign - "$staged_app"
codesign --verify --strict "$staged_app"
mv "$staged_app" "$app"
# Ship the signed bundle without local Finder metadata or access lists.
ditto -c -k --norsrc --noextattr --noqtn --noacl --keepParent "$app" "$archive"
printf 'App: %s\n' "$app"
