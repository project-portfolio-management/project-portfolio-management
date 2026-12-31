#!/bin/sh
# MD-4 / MA-8.7: run Android UI tests and MA-4 semantics checks across phone and tablet sizes
# in both portrait and landscape orientations. Pass --connected to also run Google's Accessibility
# Test Framework (AccessibilityChecksTest) against a connected phone or tablet emulator/device.
set -eu

SCRIPT_DIR="$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)"
APP_DIR="$(CDPATH='' cd -- "$SCRIPT_DIR/.." && pwd)"
cd "$APP_DIR"

./gradlew :app:testDebugUnitTest \
  --tests "io.github.projectportfoliomanagement.mobile.app.AppUiTest" \
  --tests "io.github.projectportfoliomanagement.mobile.app.PhoneAndTabletMatrixTest"

if [ "${1:-}" = "--connected" ]; then
  ./gradlew :app:connectedDebugAndroidTest
fi
