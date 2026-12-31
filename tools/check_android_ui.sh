#!/usr/bin/env bash
# Build Android artifacts, install test APKs and run guarded instrumented suites.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
log="$(mktemp)"
trap 'rm -f "$log"' EXIT

run_instrumented() {
    local component="$1"
    local min_tests="$2"
    local label="$3"
    : > "$log"
    set +e
    adb shell am instrument -w "$component" > "$log" 2>&1
    local status=$?
    set -e
    cat "$log"
    if [ "$status" -ne 0 ]; then
        exit "$status"
    fi
    python3 - "$log" "$min_tests" "$label" <<'PY'
import re
import sys

text = open(sys.argv[1], encoding="utf-8", errors="replace").read()
minimum = int(sys.argv[2])
label = sys.argv[3]
if (
    "FAILURES!!!" in text
    or "INSTRUMENTATION_FAILED" in text
    or "INSTRUMENTATION_ABORTED" in text
    or "INSTRUMENTATION_CODE: -1" in text
):
    print(f"{label} failed", file=sys.stderr)
    sys.exit(1)
match = re.search(r"OK \((\d+) tests\)", text)
if match is None:
    print(f"{label} produced no OK summary", file=sys.stderr)
    sys.exit(1)
count = int(match.group(1))
if count < minimum:
    print(f"Expected at least {minimum} {label} tests, got {count}", file=sys.stderr)
    sys.exit(1)
print(f"{label} passed ({count} tests)")
PY
}

cd "$root/android"
./gradlew :mathwright:assembleRelease :mathwright:testDebugUnitTest :mathwright:assembleDebugAndroidTest :mathwright-compose:assembleRelease --no-daemon --console=plain
adb install -r -t "$root/android/mathwright/build/outputs/apk/androidTest/debug/"*.apk
run_instrumented \
    org.mathwright.android.test/androidx.test.runner.AndroidJUnitRunner \
    8 \
    "Android host smoke tests"

cd "$root/demos/android"
./gradlew :app:assembleDebug :app:assembleDebugAndroidTest --no-daemon --console=plain
adb install -r app/build/outputs/apk/debug/app-debug.apk
adb install -r -t app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk
run_instrumented \
    org.mathwright.demo.test/androidx.test.runner.AndroidJUnitRunner \
    7 \
    "Android demo tests"

cd "$root"
python3 tools/check_android_aar.py
python3 tools/check_android_compose_aar.py
python3 tools/check_android_surface.py
