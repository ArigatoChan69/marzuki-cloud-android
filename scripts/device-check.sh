#!/usr/bin/env bash
# Optional. Install with scripts/device-check.sh --install on an authorized test phone.
set -euo pipefail
cd "$(dirname "$0")/.."
adb get-state | grep -q '^device$'
adb shell getprop ro.product.cpu.abilist | grep -q arm64-v8a
if [[ "${1:-}" == --install ]]; then
  adb install -r dist/MarzukiCloud-v0.1.0-alpha.1-arm64-v8a.apk
fi
adb shell pm path win.marzuki.cloud
mkdir -p dist/device
adb shell am start -W -n win.marzuki.cloud/.Main > dist/device/start.txt
adb shell dumpsys meminfo win.marzuki.cloud > dist/device/memory.txt
adb shell dumpsys gfxinfo win.marzuki.cloud framestats > dist/device/frames.txt
if [[ "${1:-}" == --capture ]]; then
  # Only the visible screen is captured. Review it for personal details first.
  adb exec-out screencap -p > "dist/device/$(date +%Y%m%d-%H%M%S).png"
fi
