# Connect Google Drive

The person controlling the Google Cloud project must configure its Android OAuth client. The delivered builds do not require editing source, entering a password into the app or supplying a web client secret.

## Register the installed build

Package name for the distributed APK and default local builds is **win.marzuki.cloud**. Use the **certificate** SHA-1 below. This is extracted from the signed APKs with Android Build Tools.

| Build | Certificate SHA-1 |
| --- | --- |
| Published ARM64 alpha | `02:BD:CB:54:AF:44:BC:28:1C:52:B4:C4:69:8C:F9:3B:EA:0A:5C:FA` |

1. Open [Google Cloud Console](https://console.cloud.google.com/). Select a project you control or create one for Marzuki Cloud. Keep using that project for future builds.
2. In [API Library](https://console.cloud.google.com/apis/library/drive.googleapis.com), enable **Google Drive API** in that project.
3. Open [Google Auth Platform](https://console.cloud.google.com/auth/overview). Complete the branding and contact information. Set the app name to Marzuki Cloud. Use a monitored support and developer email.
4. Under **Audience**, choose External for an ordinary personal Google account. Choose Internal only for an eligible organization. In testing mode add your exact Google account under Test users. [Testing restrictions](https://support.google.com/cloud/answer/15549945) include a 100-user cap and seven-day authorization expiry for this Drive flow. Expect to reconnect. Review Google's publishing requirements before changing status.
5. Under Data access, choose only `https://www.googleapis.com/auth/drive.file`. This [per-file scope](https://developers.google.com/workspace/drive/api/guides/api-specific-auth) covers files created or opened with the app. No Gmail scope is needed.
6. Under [Clients](https://console.cloud.google.com/auth/clients), create an OAuth client of type **Android**. Enter the package above and the matching certificate SHA-1. Save. Use separate Android clients for other signing keys. No web client or service account is used.
7. Allow the configuration to propagate. Use **Connect Google Drive** on a phone with current Google Play services. Select your Google account and approve the requested access. The app retrieves the account through Drive's about endpoint. There is no separate app-login identity or backend, so Credential Manager ID tokens are unnecessary. [Google authorization guidance](https://developer.android.com/identity/authorization) · [Create credentials](https://developers.google.com/workspace/guides/create-credentials)
8. Test a small file with no personal information. Confirm the account and quota, check the six folders for its date and inspect the file from a second device. Check that its link stays restricted when opened by someone without access. Do not change public permissions on sensitive data during testing.

## Verify a different signing key

On the welcome page, Google Cloud setup offers the device's signing fingerprint. Alternatively run the following with the Android Build Tools on PATH.

```sh
apksigner verify --print-certs path/to/build.apk
keytool -list -v -keystore "$HOME/.android/debug.keystore" -alias androiddebugkey
keytool -list -v -keystore "$MC_STORE" -alias "$MC_ALIAS"
```

Use certificate SHA-1, not the APK SHA-256 checksum or public key digest. Android's default debug keystore has the standard debug password. Keep personal signing credentials private.

If the chooser closes unexpectedly, confirm package, signing key, selected project, consent audience, enabled API, test email and Play services. A 403 may indicate a disabled API, account policy, rate limiting or storage quota. Reconnect from Settings for revoked or expired consent. Workers never open consent dialogs. See [troubleshooting](../troubleshooting/README.md).

## Self-build checklist

1. Follow [Build and signing](../development/BUILD.md) with your own debug or release key. See [.env.example](../../.env.example). The debug key is normally created during the first debug build.
2. Register the exact installed package and certificate from that build. A different key changes the fingerprint, even for identical code. Register the public APK identity only if you maintain its authorized Cloud project. A package and certificate pair may already be registered elsewhere.
3. Android OAuth client IDs identify applications and are public identifiers. This app uses Google Play services authorization and needs no client JSON in the APK. Never put web client secrets, bearer tokens or service account files into source, screenshots or logs.
4. Keep debug and release registrations distinct. Test with a dedicated account and revoke access when finished. See [Google Play services authorization](https://developers.google.com/identity/authorization/android).
