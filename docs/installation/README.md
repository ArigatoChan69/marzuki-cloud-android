# Install Marzuki Cloud on Android

**Alpha testing only.** Read the [Google sign-in requirements](../configuration/README.md) first. You can open the welcome and setup screens before Google access is available.

## 1. Choose the download

Open [the official prerelease](https://github.com/ArigatoChan69/marzuki-cloud-android/releases/tag/v0.1.0-alpha.1). Expand **Assets**. Select [MarzukiCloud-v0.1.0-alpha.1-arm64-v8a.apk](https://github.com/ArigatoChan69/marzuki-cloud-android/releases/download/v0.1.0-alpha.1/MarzukiCloud-v0.1.0-alpha.1-arm64-v8a.apk). The two source archives are for developers.

The APK needs **Android 10 or later**, **arm64-v8a** and Google Play services. Check Settings → About phone for the Android version. Check the phone maker's specifications for 64-bit ARM Android support. A 64-bit chip can run a 32-bit operating system. There is no public 32-bit ARM or Intel build.

## 2. Check your download

Confirm that the page owner is **ArigatoChan69** and the project name is **marzuki-cloud-android**. The APK is 4,744,390 bytes. Compare its SHA-256 checksum with [SHA256SUMS.txt](https://github.com/ArigatoChan69/marzuki-cloud-android/releases/download/v0.1.0-alpha.1/SHA256SUMS.txt). A checksum is a long number calculated from a file. Every character must match.

If your file manager offers SHA-256 under file details, use that. Otherwise copy the file to your computer and open a terminal in Downloads. Run the command for your system.

```powershell
Get-FileHash .\MarzukiCloud-v0.1.0-alpha.1-arm64-v8a.apk -Algorithm SHA256
```

```sh
# Linux
sha256sum MarzukiCloud-v0.1.0-alpha.1-arm64-v8a.apk
# macOS
shasum -a 256 MarzukiCloud-v0.1.0-alpha.1-arm64-v8a.apk
```

A checksum detects a changed file. It cannot prove ownership if the page and file were both replaced. For a stronger check compare the [signing certificate](../../SECURITY.md) with a previously trusted copy. Stop if anything differs.

## 3. Install

1. Open **Files → Downloads** on your phone. Tap the APK.
2. Android may warn you because it came from outside Google Play. Only if you trust the download, allow **Install unknown apps** for the app opening this file. Do not disable Play Protect or bypass a security block.
3. Tap **Install** and then **Open**. Turn off **Allow from this source** again in Settings → Apps → Special app access → Install unknown apps. Labels vary by phone.
4. Open **Marzuki Cloud** from the app list. Follow [Connect Google Drive](../configuration/README.md).

## 4. Choose what to back up

Tap **Choose a Folder**. Pick a small test folder and grant read access. It includes subfolders. Select **New files only** to skip the first scan's contents, or include existing files after checking the selection. Tap **Continue**, review limits, then **Enable Automatic Backup**. To choose individual files instead, tap **Use manual uploads**.

Later, use **Settings → Source folders** and **Automatic upload**. Check **Upload preferences → Periodic background checks**. Keep Wi-Fi on for the default settings. Tap **Sync now** and inspect Activity. Once a file dated today is backed up, tap **Copy Today’s Folder Link**. Check the recipient's access in Drive.

[Required and optional permissions](PERMISSIONS.md) · [Common problems](../troubleshooting/README.md)

## 5. Update safely

Finish pending transfers. Download the newer APK from this project's [Releases](https://github.com/ArigatoChan69/marzuki-cloud-android/releases), check its signature and checksum, then tap **Update**. Android requires a compatible signing identity. Stop if it asks you to uninstall to resolve a conflict. Clearing app data or uninstalling removes settings, local history, file access grants and pending transfers. It leaves existing Drive copies alone.
