# Capture a reproducible Android tour

Use the [Emulator gallery workflow](../../.github/workflows/capture.yml) from the Actions tab on a reviewed branch. It builds the same Android and Rust application sources as the alpha for a disposable **x86-64 debug** emulator. The distributed package is ARM64. No signing secrets or Google credentials are needed for capture.

1. Start the workflow manually. It creates an Android 14 emulator, installs the APK and uses Android's screen capture tools. Never run the capture script on a personal device.
2. Review the welcome and Google setup screens. The displayed signing fingerprint belongs to the temporary debug build. No permission prompt or account chooser is simulated.
3. After stopping the app, the [harness](../../scripts/capture.py) installs a synthetic local database using the app's schema. It contains an invented account, quota, folders, file metadata, completed history and reserved `.invalid` addresses. There is no token or cloud session. Files without available previews use the app's document fallback.
4. The script locates controls using Android accessibility information, taps them and records a second pass with ADB. Review the recording from start to finish. Verify every screen and check for unrelated dialogs, account information, private filenames or controls that never appeared.
5. Download the temporary emulator-review artifact. Keep raw metrics and logs out of Git. Export approved frames as WebP, preserving aspect ratio. Keep the MP4 silent. Include a disclosure with any image or recording that uses test data. If the workflow stops, inspect the last screenshot and fix the failing step before describing a full tour.

This exercise checks navigation and rendering. Use the [device checklist](../TEST_REPORT.md) for live Drive consent, file transfers, permissions and real-world battery behavior.
