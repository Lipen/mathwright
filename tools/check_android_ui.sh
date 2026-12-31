#!/usr/bin/env bash
# Build Android artifacts, install the demo/test APKs and run instrumented demo tests.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root/android"
./gradlew :mathwright:assembleRelease :mathwright:testDebugUnitTest :mathwright-compose:assembleRelease --no-daemon --console=plain
cd "$root/demos/android"
./gradlew :app:assembleDebug :app:assembleDebugAndroidTest --no-daemon --console=plain
adb install -r app/build/outputs/apk/debug/app-debug.apk
adb install -r -t app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk
log="$(mktemp)"
trap 'rm -f "$log"' EXIT
set +e
adb shell am instrument -w org.mathwright.demo.test/androidx.test.runner.AndroidJUnitRunner > "$log" 2>&1
status=$?
set -e
cat "$log"
if [ "$status" -ne 0 ]; then
    exit "$status"
fi
python3 - "$log" <<'PY'
import re
import sys

text = open(sys.argv[1], encoding="utf-8", errors="replace").read()
if "FAILURES!!!" in text or "INSTRUMENTATION_FAILED" in text or "INSTRUMENTATION_CODE: -1" in text:
    print("Android instrumented tests failed", file=sys.stderr)
    sys.exit(1)
match = re.search(r"OK \((\d+) tests\)", text)
if match is None:
    print("Android instrumented tests produced no OK summary", file=sys.stderr)
    sys.exit(1)
count = int(match.group(1))
if count < 7:
    print(f"Expected at least 7 Android demo tests, got {count}", file=sys.stderr)
    sys.exit(1)
print(f"Android demo tests passed ({count} tests)")
PY
cd "$root"
python3 tools/check_android_aar.py
python3 tools/check_android_compose_aar.py
python3 tools/check_android_surface.py
