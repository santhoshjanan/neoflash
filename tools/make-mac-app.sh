#!/bin/sh
# Builds NeoFlash.app, so that a Mac opens NeoFlash as an app of its own. Finder opens a
# program file that is not in an app in Terminal, and shows no icon for it.
# Run on a Mac: tools/make-mac-app.sh. The app is written to target/release.
set -eu
cd "$(dirname "$0")/.."

cargo build --release --locked
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
least=$(vtool -show-build target/release/neoflash | awk '$1 == "minos" { print $2; exit }')
app=target/release/NeoFlash.app
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/neoflash "$app/Contents/MacOS/neoflash"
cp assets/icon.icns assets/Rachana-License.txt "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<END
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleDevelopmentRegion</key><string>en</string>
	<key>CFBundleExecutable</key><string>neoflash</string>
	<key>CFBundleIconFile</key><string>icon</string>
	<key>CFBundleIdentifier</key><string>io.github.santhoshjanan.neoflash</string>
	<key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
	<key>CFBundleName</key><string>NeoFlash</string>
	<key>CFBundlePackageType</key><string>APPL</string>
	<key>CFBundleShortVersionString</key><string>$version</string>
	<key>CFBundleVersion</key><string>$version</string>
	<key>LSApplicationCategoryType</key><string>public.app-category.productivity</string>
	<key>LSMinimumSystemVersion</key><string>$least</string>
	<key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
END
plutil -lint -s "$app/Contents/Info.plist"
# Signed for this computer only. Other Macs ask before they open it, as it has no Apple certificate.
codesign --force --sign - "$app"
codesign --verify --strict "$app"
echo "Built $app, version $version"
