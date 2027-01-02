#!/usr/bin/env bash
# Starts the app that `scripts/build-ios.sh --simulator` built in a simulated
# iPhone, and saves a picture of it. Fails if the app ends by itself.
#
#   scripts/run-ios-simulator.sh PICTURE.png
#   CAELUM_DEMO=room scripts/run-ios-simulator.sh PICTURE.png
#
# What a build with --demo shows: "chats" the list of chats, "room" one of them.
# IOS_DEVICE names the simulator, as in "iPhone SE (3rd generation)"; otherwise
# it is the one that runs, or the first iPhone there is.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/app.sh

picture="${1:?Usage: $0 PICTURE.png}"
bundle="${CARGO_TARGET_DIR:-target}/ios/simulator/$name.app"

device=$(xcrun simctl list devices available --json | python3 -c '
import json, sys
wanted = sys.argv[1]
phones = [
    device
    for runtime, devices in json.load(sys.stdin)["devices"].items()
    if ".iOS-" in runtime
    for device in devices
    if (device["name"] == wanted if wanted else device["name"].startswith("iPhone"))
]
if not phones:
    sys.exit("There is no such simulator: see xcrun simctl list devices")
phones.sort(key=lambda device: device["state"] != "Booted")
print(phones[0]["udid"])
' "${IOS_DEVICE:-}")
xcrun simctl bootstatus "$device" -b
xcrun simctl install "$device" "$bundle"
xcrun simctl terminate "$device" "$id" 2>/dev/null || true

log=$(mktemp)
# Ends the app too, should the picture fail.
trap 'rm -f "$log"; xcrun simctl terminate "$device" "$id" 2>/dev/null || true' EXIT
SIMCTL_CHILD_CAELUM_DEMO="${CAELUM_DEMO:-}" \
    xcrun simctl launch --console "$device" "$id" > "$log" 2>&1 &
launched=$!
running=yes
for _ in {1..20}; do
    sleep 1
    kill -0 "$launched" 2>/dev/null || { running=no; break; }
done
if [[ $running == yes ]]; then
    xcrun simctl io "$device" screenshot "$picture"
    xcrun simctl terminate "$device" "$id"
fi
wait "$launched" || true
cat "$log"
if [[ $running == no ]]; then
    echo "$name ended by itself." >&2
    exit 1
fi
echo "Saved $picture"
