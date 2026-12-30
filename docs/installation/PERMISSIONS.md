# Permissions

**Required for upload** — internet, Google consent and access to your chosen file. Automatic backup also needs a persistent grant to the selected folder. Android grants network and scheduling permissions at installation. Notifications are optional.

| Mechanism | Purpose |
|---|---|
| INTERNET and ACCESS_NETWORK_STATE | Drive HTTPS, Google authorization and transfer gating |
| Android document and tree pickers | Read only the chosen files or selected subtrees, with persisted grants for later work |
| MediaStore | Observe change signals where allowed and obtain metadata for selected media when accessible |
| POST_NOTIFICATIONS | Optional upload and account status notifications on Android 13+ |
| RECEIVE_BOOT_COMPLETED, WAKE_LOCK and FOREGROUND_SERVICE | Merged by WorkManager for Android scheduling infrastructure |
| Google drive.file | App-managed items in Google Drive |

No all-files access, broad media-library read, contacts, Gmail or location permission is requested. The app does not request an exemption from battery optimization. The system may refuse storage roots, Downloads root, Android/data and Android/obb. Choose a permitted subfolder or use Upload Files. WhatsApp access depends on your device and the provider.

Removing a source stops scanning it and cancels its pending work. A persisted system grant may remain for local previews, other accounts or manual files. Clear app data to remove all local grants, queue entries and history. Disconnecting Drive does not delete remote data.

[Android documents and files](https://developer.android.com/training/data-storage/shared/documents-files) · [Shared media](https://developer.android.com/training/data-storage/shared/media)
