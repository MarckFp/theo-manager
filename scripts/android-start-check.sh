#!/usr/bin/env bash
# Installs the APK on the running emulator, starts the app, waits, and checks it is still running.
# Writes the whole log to $2 and prints the app's part of it (crashes first).
#
#   scripts/android-start-check.sh app.apk logcat.txt
set -uo pipefail

apk="${1:?usage: android-start-check.sh <apk> <log file>}"
log="${2:?usage: android-start-check.sh <apk> <log file>}"
package=app.theomanager

adb wait-for-device
adb install -r "$apk"
adb logcat -c
adb shell am start -W -n "$package/dev.dioxus.main.MainActivity"
sleep 30
pid=$(adb shell pidof "$package" | tr -d '\r')
adb logcat -d -v threadtime > "$log"
# A screenshot of what the app shows, next to the log.
adb exec-out screencap -p > "$(dirname "$log")/screen.png" || true

echo "::group::Crashes"
adb logcat -d -b crash -v threadtime || true
grep -nE "FATAL|AndroidRuntime|libc  *:|DEBUG  *:|panicked|UnsatisfiedLink|dlopen|NoSuchMethod|ClassNotFound" "$log" | head -200 || true
echo "::endgroup::"
echo "::group::App log"
grep -nE "theomanager|RustStdoutStderr|dioxus|wry|tao|Tauri|WebView|chromium" "$log" | head -400 || true
echo "::endgroup::"

if [[ -z "$pid" ]]; then
  echo "::error::The app is not running 30 seconds after it was started: it closed. See the Crashes group above."
  exit 1
fi
echo "The app is running (pid $pid)."
