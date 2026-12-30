# Your first backup

Think of Google Drive as a cupboard on the internet. Marzuki Cloud puts copies in drawers labelled by date and file type. You choose which drawers on your phone it can look inside.

**This is an early test version.** Connecting to Google needs a registered app and an allowed Google account. Public sign-in has not been verified. Keep a separate copy of anything important.

## What do I need?

- **Android** is the software that runs your phone. You need Android 10 or newer, a 64-bit ARM system and Google Play services.
- An **APK** is a file that installs an Android app. The ZIP files on GitHub contain instructions for building it. Choose the file ending in `.apk` to install.
- **Google Drive** is storage in your Google account. Uploading sends a copy there. Downloading brings a copy back to your device.
- **Automatic sync** here means one-way backup. Android periodically lets the app check the folders you picked for new or changed files. A change in Drive does not update your phone.
- A **folder link** is an address. Sending it to someone tells them where to look. They still need permission to open the folder.

## Try it with one harmless file

1. Follow the [installation steps](installation/README.md). Check [who can connect](configuration/README.md) before spending time on setup.
2. Make a folder called Field test. Use a blank page or a picture of an object without personal details. Avoid photographs that contain location data.
3. Choose that folder. Select **New files only** and finish setup. Wait for the first scan to finish. Save a new file there.
4. On Wi-Fi, tap **Sync now**. Check **Activity**. Then open Google Drive separately. Find the file under its original date and open it to check the contents.
5. Tap **Copy Today’s Folder Link** if the file belongs to today. Paste into a private note first. Check who has access in Drive before sending it.

## Where does my information go?

The originals stay on your phone or with the file provider you selected. Google stores uploaded copies in your account. The app keeps a local list of what it has seen and sent. Marzuki does not run a server that receives your files. Read the [privacy guide](../PRIVACY.md).

Android asks for permission because the app needs to read your selection, including subfolders. Google asks separately before the app can manage its own Drive items. You can decline notifications. See [each permission](installation/PERMISSIONS.md).

## What if something goes wrong?

**No internet?** Pending work stays in a queue, like a waiting list. Reconnect, check Wi-Fi and battery rules, then check Activity. Retry if needed. Android can delay work.

**Drive full?** Uploads can stop. Make room in your Google account or add storage. Retry the affected files. Confirm the copies before removing anything.

**Deleted a local photo?** A completed Drive copy remains. If the upload had not finished, restore the original from your phone's trash if possible. The app cannot back up a file it can no longer read. Removing a copy in Drive may also leave a stale entry in the app's history.

## Curious about the code?

**Open source** means you can read the instructions that make the app work, change them and share your version under the [license](LICENSE_EXPLAINED.md). **Rust** is the programming language used to sort files, track uploads and talk to Drive. You can use the APK without learning Rust or entering terminal commands.
