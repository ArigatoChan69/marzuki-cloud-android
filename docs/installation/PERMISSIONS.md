# What the app asks for

**Required to upload** — a file you allow the app to read, internet access and Google consent. Automatic backup also needs continuing access to a folder. You can decline notifications.

## Decisions you make

| Request | When and why |
| --- | --- |
| Android file picker | Required for a manual upload. Only select the files you want to send. |
| Android folder picker | Required for automatic backup. Grants access to a chosen tree, including its subfolders. The app keeps the read grant so a later scan can use it. |
| Google Drive `drive.file` | Required to create and work with app-managed Drive items. Google shows its own consent screen. |
| `POST_NOTIFICATIONS` | Optional on Android 13+. Allows status messages about transfers and reconnecting. |

## Android permissions without a prompt

The following entries were checked in the signed alpha with `aapt dump permissions`. These are granted by Android when applicable.

| Manifest entry | Purpose |
| --- | --- |
| `INTERNET` | Contact Google over HTTPS. |
| `ACCESS_NETWORK_STATE` | Check connectivity and whether transfer rules allow work. |
| `WAKE_LOCK` | Allow Android's job infrastructure to keep the processor awake while work runs. |
| `RECEIVE_BOOT_COMPLETED` | Let WorkManager reschedule eligible work after a restart. |
| `FOREGROUND_SERVICE` | Support WorkManager's foreground-service infrastructure. A declaration alone does not mean a service runs continuously. |
| `win.marzuki.cloud.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION` | App-specific AndroidX protection for internal messages. It gives no access to personal data. |

MediaStore supplies change signals and metadata when available. The app requests no all-files access, broad media-library read access, contacts, Gmail or location permissions. An original photo can still contain GPS coordinates. Android can block storage roots, the Downloads root, Android/data and Android/obb. Choose a permitted subfolder or use **Upload Files**.

## Stop access

Removing a source stops scans and cancels its pending work. A system grant may remain for local previews, other accounts or manual files. Clearing app data removes local grants, queue entries and history. Finish important transfers first. Disconnecting Drive does not delete remote data. Review authorization in your [Google account](https://myaccount.google.com/connections).

[Android document picker](https://developer.android.com/training/data-storage/shared/documents-files) · [Shared media](https://developer.android.com/training/data-storage/shared/media) · [Privacy](../../PRIVACY.md)
