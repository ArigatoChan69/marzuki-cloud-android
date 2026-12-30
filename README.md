<p align="center">
  <img src="assets/branding/hero.webp" width="100%" alt="Marzuki Cloud. Your files. Organized automatically.">
</p>

<h1 align="center">Marzuki Cloud</h1>
<p align="center">Back up selected Android folders to Google Drive. Share a day’s work with one link.</p>

<p align="center">
  <a href="https://github.com/ArigatoChan69/marzuki-cloud-android/releases/tag/v0.1.0-alpha.1"><img alt="GitHub prerelease" src="https://img.shields.io/github/v/release/ArigatoChan69/marzuki-cloud-android?include_prereleases&amp;label=release&amp;labelColor=20282E&amp;color=91F5FC"></a>
  <a href="docs/installation/README.md"><img alt="Android 10 or later, ARM64" src="https://img.shields.io/badge/Android-10%2B%20%C2%B7%20ARM64-91F5FC?labelColor=20282E"></a>
  <a href="https://github.com/ArigatoChan69/marzuki-cloud-android/actions/workflows/rust-ci.yml"><img alt="Rust checks on main" src="https://img.shields.io/github/actions/workflow/status/ArigatoChan69/marzuki-cloud-android/rust-ci.yml?branch=main&amp;label=Rust&amp;labelColor=20282E&amp;color=91F5FC"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/github/license/ArigatoChan69/marzuki-cloud-android?labelColor=20282E&amp;color=91F5FC"></a>
</p>

<p align="center">
  <a href="https://github.com/ArigatoChan69/marzuki-cloud-android/releases/download/v0.1.0-alpha.1/MarzukiCloud-v0.1.0-alpha.1-arm64-v8a.apk"><strong>Download the Android alpha · 4.52 MiB</strong></a><br>
  <a href="https://github.com/ArigatoChan69/marzuki-cloud-android/releases/download/v0.1.0-alpha.1/SHA256SUMS.txt">SHA-256</a> · <a href="https://github.com/ArigatoChan69/marzuki-cloud-android/releases/tag/v0.1.0-alpha.1">Release notes</a> · <a href="docs/installation/README.md">Install safely</a>
</p>

> [!IMPORTANT]
> **Google sign-in is limited.** The distributed app needs Google OAuth registration and an eligible account. Public access and live uploads remain unverified. [Check access first](docs/configuration/README.md) and keep your originals.

<p align="center">
  <a href="docs/BEGINNER_GUIDE.md">Start here</a> · <a href="#inside-the-app">Screens</a> · <a href="#folder-structure">Folders</a> · <a href="docs/configuration/README.md">Connect Drive</a> · <a href="docs/development/BUILD.md">Build</a> · <a href="docs/troubleshooting/README.md">Get help</a>
</p>

## One folder for each day

At the end of a site visit, your photos might be in Camera, the roof plan in Downloads and your notes in Documents. Marzuki Cloud brings the copies together under the date they belong to. You can open that day in Drive without searching for each filename.

This is **one-way backup**. You choose the sources. Your phone keeps the originals. Deleting a local file leaves an already uploaded copy in Drive.

## Inside the app

Android 14 emulator · x86-64 debug APK built from the alpha source. The account, quota, links and completed history are synthetic. The setup screen shows the emulator’s debug fingerprint. These screens do not establish Google sign-in or upload success.

<p align="center">
  <a href="assets/screenshots/02-home.webp"><img width="31%" src="assets/screenshots/thumbs/02-home.webp" alt="Home · See storage and today’s file count."></a>
  <a href="assets/screenshots/03-day.webp"><img width="31%" src="assets/screenshots/thumbs/03-day.webp" alt="Daily folder · Open the six categories for one date."></a>
  <a href="assets/screenshots/06-sharing.webp"><img width="31%" src="assets/screenshots/thumbs/06-sharing.webp" alt="Folder link · Review the address and sharing options."></a>
</p>

<p align="center"><a href="assets/screenshots/02-home.webp">Home</a> · <a href="assets/screenshots/03-day.webp">Daily folder</a> · <a href="assets/screenshots/06-sharing.webp">Folder link</a></p>

<p align="center"><a href="assets/screenshots/README.md"><strong>Explore all nine screens at full resolution</strong></a></p>

## Watch the walkthrough

<p align="center">
  <a href="https://github.com/ArigatoChan69/marzuki-cloud-android/releases/download/v0.1.0-alpha.1/marzuki-cloud-demo.mp4"><img src="assets/previews/marzuki-cloud-preview.webp" alt="Silent emulator recording of Marzuki Cloud navigating a day of sample files" width="230"></a>
</p>

Open Camera and Documents, select a file, review Activity, copy a sample link and return from Settings. This is a real screen recording using local test records. It contains no live transfer.

<p align="center"><a href="https://github.com/ArigatoChan69/marzuki-cloud-android/releases/download/v0.1.0-alpha.1/marzuki-cloud-demo.mp4"><strong>Download the 34-second MP4</strong></a> · <a href="assets/previews/marzuki-cloud-thumbnail.webp">Still frame</a> · <a href="docs/development/MEDIA.md">Capture method</a></p>

## Features

| Task | What the app does |
| --- | --- |
| Start with a full camera roll | Skip the files present at the first scan, or opt in to include them. |
| Sort a mixed folder | Classify by source, name and type, or assign a category to a source. |
| Avoid repeated uploads | Compare SHA-256 content hashes against completed local history. |
| Manage a slow connection | Queue files, use resumable Drive requests and respect Wi-Fi, charging and battery rules. |
| Find a past job | Browse dates, search local history, mark favorites and copy links. |
| Share with a colleague | Copy a restricted link first. Changing Drive access is a separate, explicit action. |

## How it works

Android lets the app inspect selected folders. Rust checks changed entries, records work in SQLite, hashes eligible files and sends them one at a time. It verifies Drive metadata and the checksum before marking a transfer complete. Android may defer background work.

```mermaid
flowchart TD
  A[Android device] --> B[File detection]
  B --> C[File classification]
  C --> D[Upload queue]
  D --> E[Duplicate detection]
  E -->|Already backed up| S[Skip duplicate]
  E -->|New content| F[Google Drive]
  F --> G[Daily folder]
  G --> H[Copy link]
```

## Folder structure

![My Drive, Marzuki Cloud, 2026, December, 29 December, then Camera, Screenshots, Documents, Videos, WhatsApp and Downloads](assets/diagrams/folders.svg)

**Example.** You take 50 new photos at a solar installation on 29 December 2026. With Camera selected, automatic upload enabled and all 50 files eligible and distinct, they go into `My Drive/Marzuki Cloud/2026/December/29 December/Camera/`. Copy the **29 December** link to include that day’s other categories too.

The app creates all six category folders together. It uses the capture date when available, then the provider's modification time. Missing or implausibly future timestamps fall back to the local scan date. Older photos can therefore appear under an earlier day.

## Installation

1. Check for Android 10+, ARM64 and Google Play services. Download the [APK](https://github.com/ArigatoChan69/marzuki-cloud-android/releases/download/v0.1.0-alpha.1/MarzukiCloud-v0.1.0-alpha.1-arm64-v8a.apk) and [verify it](docs/installation/README.md#2-check-your-download).
2. Open it in Files. If needed, allow installation from this source temporarily. Keep Play Protect enabled.
3. Open Marzuki Cloud. Start with a disposable folder and confirm the result in Drive.

[Full installation and update guide](docs/installation/README.md) · [What is an APK?](docs/BEGINNER_GUIDE.md)

## Connect Google Drive

Tap **Connect Google Drive**, choose your account and review the requested access. Select **Choose a Folder**, review existing files and tap **Enable Automatic Backup**. Once a file dated today is backed up, use **Copy Today’s Folder Link**.

- [Using the distributed APK](docs/configuration/README.md) covers test access and reconnecting.
- [Building your own APK](docs/configuration/developer.md) covers the Drive API, consent screen, package name and signing certificate.

## Privacy and security

The transfer client talks directly to Google Drive over HTTPS. No developer upload server, analytics SDK or ads are built in. Files can retain location metadata. The app keeps local filenames, history and links. Copying a link preserves the current permissions, including inherited access.

[Privacy](PRIVACY.md) · [Permissions](docs/installation/PERMISSIONS.md) · [Report privately](SECURITY.md)

## Performance

The signed ARM64 APK is **4,744,390 bytes**. The engine streams file data in 1 MiB chunks. The thumbnail cache limit is 12 MiB, or 4 MiB in reduced memory mode. These are design limits for individual components. [Measurements and device test protocol](docs/PERFORMANCE.md)

## Technology

| Layer | Implementation |
| --- | --- |
| Rust | File rules, SQLite state, streaming SHA-256, Drive v3 requests, screen models and glass parameters |
| Android | Java, JNI, native views, AndroidX WorkManager, document picker, MediaStore and Android Keystore |
| Google | Play services authorization and the Drive `drive.file` scope |
| Graphics | Android HWUI, AGSL on supported Android 13+ devices and a fallback surface |

## Architecture

![Android supplies file access and device state through JNI. Rust manages the queue and connects to Google Drive using TLS.](assets/diagrams/architecture.svg)

[Transfer lifecycle](docs/architecture/README.md) · [Design notes](docs/DESIGN.md) · [Verification record](docs/TEST_REPORT.md)

## Build from source

On x86-64 Linux, follow [the toolchain setup](docs/development/BUILD.md) for Rust, JDK 21, Android SDK 35 and NDK r27d. From the project directory run the following commands.

```sh
rustup target add aarch64-linux-android
scripts/check.sh
scripts/build.sh debug
```

Find the debug APK in `dist/`. Register its own certificate for Google authorization. Debug builds cannot update an installation signed with the alpha key.

## Roadmap

The next priorities are Google consent, interrupted uploads on ARM64 hardware and battery measurements. [Track progress and proposed ideas](ROADMAP.md).

## Contributing

A reproducible bug report, a clearer setup step or a test for a tricky filename can help. Read [Contributing](CONTRIBUTING.md), [community standards](CODE_OF_CONDUCT.md) and [Support](SUPPORT.md).

## Frequently asked questions

<details>
<summary>Why does a link ask the recipient to sign in?</summary>

A link identifies a folder. Drive decides who can see it. Give the intended recipient access in Drive. Review all six categories before sharing a day.

</details>

<details>
<summary>Will backup work without Wi-Fi?</summary>

Wi-Fi only is enabled by default. You can change it in Settings. With no connection, the queue remains on the phone. Check Activity and retry if necessary.

</details>

<details>
<summary>Can I use this as my only backup?</summary>

Keep a second copy. Live Google authorization, recovery after interruptions and background behavior on physical phones still need testing.

</details>

[More answers for beginners](docs/BEGINNER_GUIDE.md) · [Troubleshooting](docs/troubleshooting/README.md)

## License

[MIT](LICENSE) © 2026 Marzuki. [Simple explanation](docs/LICENSE_EXPLAINED.md) · [Third-party terms](THIRD_PARTY_LICENSES.md)

## Author and acknowledgements

Built by **Marzuki**. Thanks to the contributors behind Rust, SQLite, AndroidX, Manrope and Lucide. Google Drive is a service provided by Google.

<p align="center">
  <img src="assets/branding/logo.png" width="66" alt="Marzuki Cloud icon"><br>
  <strong>Made with Rust in Malaysia</strong><br>
  In Rust We Believe.
</p>
