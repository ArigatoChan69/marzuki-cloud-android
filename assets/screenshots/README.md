# Android gallery

Select any screen for the full 900 × 1950 image. Both Android 14 runs used the same source revision for the application.

- **Welcome and Google setup** come from the [published ARM64 APK](https://github.com/ArigatoChan69/marzuki-cloud-android/actions/runs/52648696783) running under ARM translation. The setup screen displays its public signing certificate fingerprint.
- **The other seven screens and the video** come from an [x86-64 debug APK](https://github.com/ArigatoChan69/marzuki-cloud-android/actions/runs/52648184217) on a separate emulator. This lets the capture script load sample history without Google credentials.

**Demo data.** The app reads synthetic account details, usage, history and example.invalid links from a test database. Document icons appear because the original photos are absent. Activity shows seeded history. No live Google account, token, transfer or public sharing grant was used. See the [registration guide](../../docs/configuration/developer.md) for the distributed APK.

<p align="center">
  <a href="01-welcome.webp"><img width="31%" src="thumbs/01-welcome.webp" alt="Welcome · Review what the app will upload."></a>
  <a href="02-home.webp"><img width="31%" src="thumbs/02-home.webp" alt="Home · See storage and today’s file count."></a>
  <a href="03-day.webp"><img width="31%" src="thumbs/03-day.webp" alt="Daily folder · Open the six categories for one date."></a>
</p>

- **[Welcome](01-welcome.webp)** — Review what the app will upload.
- **[Home](02-home.webp)** — See storage and today’s file count.
- **[Daily folder](03-day.webp)** — Open the six categories for one date.

<p align="center">
  <a href="04-files.webp"><img width="31%" src="thumbs/04-files.webp" alt="Camera · Browse the file grid and preview fallbacks."></a>
  <a href="09-documents.webp"><img width="31%" src="thumbs/09-documents.webp" alt="Documents · Find the sample roof plan and survey notes."></a>
  <a href="05-activity.webp"><img width="31%" src="thumbs/05-activity.webp" alt="Activity · Inspect synthetic upload history."></a>
</p>

- **[Camera](04-files.webp)** — Browse the file grid and preview fallbacks.
- **[Documents](09-documents.webp)** — Find the sample roof plan and survey notes.
- **[Activity](05-activity.webp)** — Inspect synthetic upload history.

<p align="center">
  <a href="06-sharing.webp"><img width="31%" src="thumbs/06-sharing.webp" alt="Folder link · Review the address and sharing options."></a>
  <a href="07-settings.webp"><img width="31%" src="thumbs/07-settings.webp" alt="Settings · Choose folders, Wi-Fi and upload preferences."></a>
  <a href="08-connect.webp"><img width="31%" src="thumbs/08-connect.webp" alt="Google setup · Check the published APK’s fingerprint."></a>
</p>

- **[Folder link](06-sharing.webp)** — Review the address and sharing options.
- **[Settings](07-settings.webp)** — Choose folders, Wi-Fi and upload preferences.
- **[Google setup](08-connect.webp)** — Check the published APK’s fingerprint.

[Silent screen recording](https://github.com/ArigatoChan69/marzuki-cloud-android/releases/download/v0.1.0-alpha.1/marzuki-cloud-demo.mp4) · [How the tour was captured](../../docs/development/MEDIA.md) · [Back to the project](../../README.md)
