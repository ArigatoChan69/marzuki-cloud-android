# Verification report · 0.1.0-alpha.1

This is a test release. No personal files or real Google tokens were used in automated testing. Host test data stays outside the production APK.

## Executed

| Check | Result and scope |
|---|---|
| Rust formatting and static checks | cargo fmt --check and cargo clippy --locked --all-targets -- -D warnings passed |
| Rust tests | 13 passed, debug and optimized Linux host runs |
| HTTP protocol integration | A loopback fake Drive service tested the ten-folder tree, generated IDs, ranges, an interrupted upload, resume, duplicate skip, network status handling and wrong-account rejection |
| SQLite and policy | Isolated account files, close and reopen, baseline and replay, revision detection, cancellation, retry eligibility, network, charging, saver and date rules |
| Content handling | Unicode names, document/video/image classification, incomplete file exclusions, 1,000-record replay, streamed 128 MiB input, remote checksum and parent mismatch rejection |
| Android host suite | One Robolectric API 34 native-graphics test passed with the Linux JNI library. It exercises a welcome-to-setup touch, screen rendering, selected SQLite fixtures, settings and a link query. 23 layout files were produced across runs at 390 × 845 and 320 × 620/640 dp. |
| Android lint | Zero errors. Six warnings cover dependency updates, the programmatic view constructor and touch feedback listener. The listener returns false to retain framework click delivery. |
| APK build | Debug and R8 release builds compiled with ARM64 Rust. apksigner, AAPT, zipalign and ELF checks were run. See [signature verification](../SECURITY.md). |

The host layout run emitted an Android resource diagnostic, “Invalid ID 0x00000000”, without a failing assertion. It has not been reproduced on Android hardware. The host test draws to a software canvas, so it exercises the fallback material. An earlier run identified a runtime shader crash on software canvases. The renderer now chooses a software-safe gradient at draw time. Visual review also corrected font weights and relative icon subpaths.

## Installed APKs

- [Signed ARM64 alpha](https://github.com/ArigatoChan69/marzuki-cloud-android/actions/runs/52648696783) — verified the release checksum and signer, installed the downloaded APK under ARM translation on Android 14, opened the welcome page and navigated to Google setup. Checked the displayed SHA-1 against the distributed certificate. [Launch and memory readings](PERFORMANCE.md).
- [Debug emulator](https://github.com/ArigatoChan69/marzuki-cloud-android/actions/runs/52648184217) — exercised the dashboard, date browser, Camera, Documents, long-press selection, completed history, link copy, Settings and return to Home. Used a seeded local database with a reserved example domain. [Screens and video](../assets/screenshots/README.md).

The app sources match the prerelease tag. Neither run authorized a Google account. Real Drive operations remain outside the tested path.

## Security and privacy review

A fresh publication history excludes local builds, host render captures, test databases, signing material and previous logs. Reviewed hidden files, source, lockfiles, build scripts, test inputs, original history and Android resources. Gitleaks 8.30.1 found only public certificate digests in excluded local signing reports. Rechecked the clean history, expanded APK and native/DEX strings after remapping local source paths. No credentials or private file links were identified. Scanners have limited coverage for binary formats and cannot guarantee absence of secrets.

Cargo audit identified a SQLite advisory in the earlier lockfile. The public build uses libsqlite3-sys 0.39.1. The repeat scan found no known RustSec vulnerabilities. The [chrono maintenance warning](https://rustsec.org/advisories/RUSTSEC-2026-0543) remains. Android dependencies are locked and monitored by Dependabot. These checks cover different risks and do not constitute an independent security assessment.

## Pending device work

The project owner must configure an Android OAuth client. No live consent, token renewal, revoke operation, scope check, quota, folder restoration, permission inheritance, real session recovery or OEM background behavior has been verified. Until that is done, treat the app as an unvalidated backup client.

## Known scope limits

- Rust provides application logic and screen descriptions. The Java layer performs Android view rendering, navigation, system integration and animation execution. Makepad was researched but no Makepad runtime proof was validated.
- Transfers are serial. There is no parallelism selector, foreground transfer service, per-app network usage meter or guarantee that very large files finish in one worker. Metadata enumeration is limited to selected trees but can be expensive. Size and modification times are provider-dependent. Unknown sizes and nonseekable streams are unsupported.
- Browsing is based on the local index of this installation. Reinstalling or clearing app data loses past queue and duplicate records. Existing remote content is not exhaustively synchronized. After a rename or deletion, inspect Drive before retrying or re-uploading.
- Thumbnails depend on the original provider. The phone's external viewer handles full-size media and documents. There is no dedicated in-app PDF renderer or full-screen image viewer. Category and active file pages are paginated. Folder collections and certain history queries may still be expensive. Search targets locally indexed filenames.
- Direct read-only public link grants and removal are supported. Specific-person sharing, inherited permissions and advanced permission changes should be managed in Drive. The access level is fetched on demand. Notification actions include Dashboard, Activity, pause or retry where applicable. Copy a daily link from Home. Daily summaries require an eligible worker after 8 pm local time.
- The glass treatment uses lightweight materials. Real-time image blur, shared-element transitions and complete support for every large-font and accessibility configuration are unverified or absent.

## Phone acceptance checklist

Use a disposable folder and two non-sensitive test accounts. Keep originals until the cloud copy has been verified independently.

1. Install the release via [Installation](installation/README.md). Check startup, cancellation on the Google prompt, reconnect, sign out and revoke. Confirm the displayed identity and actual quota. Try offline startup.
2. Begin with a folder containing old files. Choose new files only and confirm existing content is skipped. Add an image, screenshot, camera video, WhatsApp document, Unicode DWG and downloaded ZIP. Check every destination and all six siblings. Repeat with opt-in import and verify its estimate.
3. Upload two same-name files with different contents, a byte-identical copy under another name and a modified document. Verify hashes from a Windows download. Test Upload again separately. Check local and remote originals after hiding completed history.
4. Interrupt Wi-Fi during a video transfer. Restore connectivity, minimize, allow screen-off operation, reboot and resume. Test charging, quiet hours, Battery Saver, thermal constraints, authorization loss, provider access loss, cloud quota and local storage pressure. Confirm no other account receives queued files.
5. Test a midnight or month boundary with delayed uploads. Rename one managed category in Drive. Inspect new folder resolution and ensure unrelated folders remain unchanged. Check the daily copy action and links at every level.
6. Confirm a private link remains private. On a disposable file only, confirm the public-reader dialog names the correct item. Verify the resulting URL from a signed-out browser, revoke access and verify again. Test folder inheritance separately.
7. Inspect TalkBack, reduced motion, large fonts, narrow screens, status bars and gestures. Test rapid navigation, grid selection, PDF viewer access and notification actions. Inspect logs locally for crashes without publishing file metadata. Run the [performance protocol](PERFORMANCE.md).

The optional scripts/device-check.sh collects device metrics from an authorized ADB target. Passing --capture explicitly captures the visible screen for private inspection. Verify that no sensitive material is on screen first.
