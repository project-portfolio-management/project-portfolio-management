#!/bin/sh
# MD-4 / MA-8.7: run iOS/iPadOS UI tests (MA-6) and accessibility audits (MA-4) on one phone
# simulator and one tablet simulator, in both portrait and landscape orientations.
# Override destinations via IOS_PHONE_DESTINATION and IOS_TABLET_DESTINATION.
set -eu

SCRIPT_DIR="$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)"
APP_DIR="$(CDPATH='' cd -- "$SCRIPT_DIR/.." && pwd)"
cd "$APP_DIR"

PHONE_DEST="${IOS_PHONE_DESTINATION:-platform=iOS Simulator,name=iPhone 18 Pro}"
TABLET_DEST="${IOS_TABLET_DESTINATION:-platform=iOS Simulator,name=iPad Pro 11-inch (M5)}"

for dest in "$PHONE_DEST" "$TABLET_DEST"; do
  for orientation in portrait landscape; do
    echo "=== PortfolioMobile UI tests: $dest ($orientation) ==="
    TEST_RUNNER_PPM_UI_ORIENTATION="$orientation" \
      xcodebuild \
      -project PortfolioMobile.xcodeproj \
      -scheme PortfolioMobile \
      -destination "$dest" \
      test
  done
done
