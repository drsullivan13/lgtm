#!/bin/sh
# Builds the optimized app and bundles it, unsigned for a device, in target/release-app/<sim|device>/LGTM.app.
#   ios/bundle.sh <sim|device> [bundle id] [build number]
# FEATURES=timing makes a build for time-launch.py.
# Whoever signs it has to add LGTM.entitlements, and use a profile with Sign in with Apple.
# Needs what run-sim.sh needs, and the aarch64-apple-ios Rust target for a device.
set -eu
cd "$(dirname "$0")"
KIND="$1"
ID="${2:-com.drsullivan13.lgtm}"
BUILD="${3:-3}"
export DEVELOPER_DIR="${DEVELOPER_DIR:-/Applications/Xcode.app/Contents/Developer}"
export PATH="$HOME/.cargo/bin:$PATH"
export IPHONEOS_DEPLOYMENT_TARGET=15.0
# Keeps this machine's home folder out of the panic messages in the app.
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
case "$KIND" in
  sim) TARGET=aarch64-apple-ios-sim SDK=iphonesimulator PLATFORM=iPhoneSimulator ;;
  device) TARGET=aarch64-apple-ios SDK=iphoneos PLATFORM=iPhoneOS ;;
  *) echo "usage: $0 <sim|device> [bundle id] [build number]" >&2; exit 2 ;;
esac

cargo build --release --bin lgtm --target "$TARGET" ${FEATURES:+--features "$FEATURES"}

OUT="$PWD/target/release-app/$KIND"
ICONS="$PWD/target/release-app/Icons.xcassets"
mkdir -p "$OUT" "$ICONS/AppIcon.appiconset"
cp ../app/icons/icon-1024.png "$ICONS/AppIcon.appiconset/icon-1024.png"
echo '{"info":{"author":"xcode","version":1}}' > "$ICONS/Contents.json"
echo '{"images":[{"filename":"icon-1024.png","idiom":"universal","platform":"ios","size":"1024x1024"}],"info":{"author":"xcode","version":1}}' \
  > "$ICONS/AppIcon.appiconset/Contents.json"

# The launch screen is the sun's yellow, as the top of the home screen is, so opening the app never flashes white.
mkdir -p "$ICONS/Launch.colorset"
echo '{"colors":[{"color":{"color-space":"srgb","components":{"alpha":"1.000","blue":"0x3F","green":"0xD2","red":"0xFF"}},"idiom":"universal"}],"info":{"author":"xcode","version":1}}' \
  > "$ICONS/Launch.colorset/Contents.json"

# App Store Connect checks which Xcode and SDK made the app. Xcode writes these keys, so a build without it must too.
PLIST="$OUT/Info.plist"
cp Info.plist "$PLIST"
put() { plutil -replace "$1" -string "$2" "$PLIST"; }
sdk() { xcrun --sdk "$SDK" "$1"; }
XCODE_PLIST="$DEVELOPER_DIR/../Info.plist"
put CFBundleIdentifier "$ID"
put CFBundleVersion "$BUILD"
put DTPlatformName "$SDK"
put DTPlatformVersion "$(sdk --show-sdk-platform-version)"
put DTPlatformBuild "$(sdk --show-sdk-build-version)"
put DTSDKName "$SDK$(sdk --show-sdk-version)"
put DTSDKBuild "$(sdk --show-sdk-build-version)"
put DTXcode "$(plutil -extract DTXcode raw "$XCODE_PLIST")"
put DTXcodeBuild "$(xcodebuild -version | sed -n 's/^Build version //p')"
put DTCompiler com.apple.compilers.llvm.clang.1_0
put BuildMachineOSBuild "$(sw_vers -buildVersion)"
plutil -replace CFBundleSupportedPlatforms -json "[\"$PLATFORM\"]" "$PLIST"

# Rune's own bundling script, from the revision that Cargo.toml pins.
RUNE=$(cargo metadata --format-version 1 | python3 -I -c 'import json,sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"]=="rune").rsplit("/crates/",1)[0])')
"$RUNE/scripts/ios-app" --manifest-path "$PWD/Cargo.toml" --package lgtm --binary "$PWD/target/$TARGET/release/lgtm" \
  --target "$KIND" --name LGTM --deployment-target 15.0 --info-plist "$PLIST" --privacy-manifest "$PWD/PrivacyInfo.xcprivacy" \
  --icon "$ICONS" --out "$OUT"
