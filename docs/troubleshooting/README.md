# Troubleshooting

| Symptom | What to check |
|---|---|
| App will not install | ARM64 Android 10+, free space, download checksum, signing conflict with an existing variant |
| Google setup or authorization failure | Match the installed certificate and package in the Cloud project. Enable Drive API, confirm the test user, check Play services and allow propagation. |
| Reconnect required | Open Settings, choose the account, reconnect and approve Google consent. Check whether the project is in testing. |
| Cannot select Downloads or WhatsApp | Select a permitted subfolder. Use the manual picker for individual documents. |
| Empty day | Files are grouped by their source date. Look under earlier months, check category rules and inspect Activity. New-only mode ignores baseline files. |
| Waiting for Wi-Fi | Connect Wi-Fi or explicitly allow mobile transfers by disabling Wi-Fi only. Check VPN transport, battery rules, quiet hours and charging. |
| Delayed background backup | Check Android app battery settings, background data and notification permission. In Realme UI look under Apps, App management, Marzuki Cloud and Battery usage or App battery management. Allow background activity if desired. Labels vary. Relaunch after a force-stop. |
| Removed permission | Re-select the source or file. The provider must grant persistent read access and expose a size and seekable stream. |
| Changed file | Wait for the producing app to close it, then select it again. Compare copies before intentionally uploading a duplicate. |
| Storage full | Free Google account storage or phone space as appropriate. Retry failed work from Activity. |
| A shared link still asks for sign-in | The recipient needs access to the item, including any AI connector. Confirm the intended item and sharing policy before enabling broader access. |
| Missing thumbnails | The original may no longer exist locally, the provider may not support previews, or access may have expired. Use Open in Drive. |

Android can defer periodic work in Doze, while offline and after force-stop. Sync now requests work subject to current policy. It does not override exclusions, consent, pause or transfer constraints.
