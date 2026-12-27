#!/bin/sh
# Builds the app, then installs and opens it in one iPhone simulator.
#   ios/run-sim.sh <simulator id>       (list them with: xcrun simctl list devices available)
# Needs Rust with the aarch64-apple-ios-sim target, Blood 0.0.23 and Xcode.
set -eu
cd "$(dirname "$0")"
SIM="$1"
export DEVELOPER_DIR="${DEVELOPER_DIR:-/Applications/Xcode.app/Contents/Developer}"
export PATH="$HOME/.cargo/bin:$PATH"
NAME=LGTM
ID=com.drsullivan13.lgtm

cargo build --target aarch64-apple-ios-sim
BIN=target/aarch64-apple-ios-sim/debug/lgtm
ICON=../app/icons/icon-1024.png
# Rune's own bundling script, from the revision that Cargo.toml pins.
RUNE=$(cargo metadata --format-version 1 | python3 -I -c 'import json,sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"]=="rune").rsplit("/crates/",1)[0])')
"$RUNE/scripts/ios-app" --manifest-path "$PWD/Cargo.toml" --package lgtm --binary "$PWD/$BIN" --target sim \
  --name "$NAME" --display-name "$NAME" --bundle-id "$ID" --icon "$PWD/$ICON" --entitlements "$PWD/LGTM.entitlements" --out "$PWD/target/app"
xcrun simctl install "$SIM" "target/app/$NAME.app"
xcrun simctl launch --terminate-running-process "$SIM" "$ID"
