#!/usr/bin/env bash
# Builds Anemo for iPhones and iPads, into target/ios/. Needs macOS with Xcode
# and its iOS platform, and the Rust targets aarch64-apple-ios and, for the
# simulator, aarch64-apple-ios-sim.
#
#   scripts/build-ios.sh                # anemo-release.ipa, for devices
#   scripts/build-ios.sh --debug        # anemo-debug.ipa
#   scripts/build-ios.sh --simulator    # simulator/Anemo.app, a debug build
#   scripts/build-ios.sh --simulator --demo   # the same, able to show demo data
#
# iOS installs only what is signed for the device. The .ipa is not: what puts
# it on a device has to sign it with an Apple ID of yours.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/app.sh

# The oldest iOS the app runs on. Apple takes nothing below 15 in its store.
minimum=12.0

if [[ $(uname -s) != Darwin ]]; then
    echo "Building $name for iOS requires macOS." >&2
    exit 1
fi

target="${CARGO_TARGET_DIR:-target}"
profile=release triple=aarch64-apple-ios platform=iPhoneOS features=()
for option in "$@"; do
    case "$option" in
        --debug) profile=ios-dev ;;
        --simulator) profile=ios-dev triple=aarch64-apple-ios-sim platform=iPhoneSimulator ;;
        --demo) features=(--features demo) ;;
        *) echo "Usage: $0 [--debug | --simulator [--demo]]" >&2; exit 1 ;;
    esac
done
sdk=$(tr '[:upper:]' '[:lower:]' <<< "$platform")
src=apps/$app/ios

# The bundle is made anew, so that nothing stays of an earlier one.
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
bundle="$tmp/Payload/$name.app"
mkdir -p "$bundle"

# In the simulator, the keychain asks the program itself which app it is.
link=()
if [[ $platform == iPhoneSimulator ]]; then
    cat > "$tmp/simulated.plist" <<END
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>application-identifier</key>
    <string>$id</string>
</dict>
</plist>
END
    link=(-- -C "link-arg=-Wl,-sectcreate,__TEXT,__entitlements,$tmp/simulated.plist")
fi
# The Bash of macOS is 3.2, where an empty array counts as unset.
IPHONEOS_DEPLOYMENT_TARGET=$minimum cargo rustc --locked -p "$app-ios" --bin "$app-ios" \
    --profile "$profile" --target "$triple" --target-dir "$target" \
    ${features[@]+"${features[@]}"} ${link[@]+"${link[@]}"}
program="$target/$triple/$profile/$app-ios"
if [[ $platform == iPhoneOS ]]; then
    scripts/check-ios-symbols.py "$program" "$minimum"
fi
install -m 755 "$program" "$bundle/$app"

xcrun actool "$src/Assets.xcassets" --compile "$bundle" --app-icon AppIcon \
    --platform "$sdk" --minimum-deployment-target "$minimum" \
    --target-device iphone --target-device ipad \
    --output-partial-info-plist "$tmp/icon.plist" --output-format human-readable-text
xcrun ibtool "$src/LaunchScreen.storyboard" --compile "$bundle/LaunchScreen.storyboardc" \
    --minimum-deployment-target "$minimum" --target-device iphone --target-device ipad \
    --output-format human-readable-text

package=$(cargo pkgid --locked -p "$app-ios")
version=${package##*#}
sed "s/@VERSION@/${version##*@}/g; s/@PLATFORM@/$platform/g; s/@MINIMUM@/$minimum/g" \
    "$src/Info.plist" > "$bundle/Info.plist"
/usr/libexec/PlistBuddy -c "Merge $tmp/icon.plist" "$bundle/Info.plist"
plutil -convert binary1 "$bundle/Info.plist"

mkdir -p "$target/ios"
if [[ $platform == iPhoneSimulator ]]; then
    codesign --force --sign - "$bundle"
    built="$target/ios/simulator"
    rm -rf "$built"
    mv "$tmp/Payload" "$built"
    built="$built/$name.app"
else
    built="$target/ios/$app-${profile/ios-dev/debug}.ipa"
    rm -f "$built"
    (cd "$tmp" && zip -qry app.ipa Payload)
    mv "$tmp/app.ipa" "$built"
fi
echo "Built $built"
