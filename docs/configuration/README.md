# Connect Google Drive

**Who can connect?** This alpha has no confirmed public Google OAuth rollout. A project owner must first register the APK with Google. If the project is in testing, your account must be on its test list. Installing the APK alone does not grant access. Do not post your email address in an issue.

<p align="center">
  <a href="../../assets/screenshots/01-welcome.webp"><img src="../../assets/screenshots/thumbs/01-welcome.webp" width="38%" alt="Welcome page with Connect Google Drive"></a>
  <a href="../../assets/screenshots/08-connect.webp"><img src="../../assets/screenshots/thumbs/08-connect.webp" width="38%" alt="Google setup with the signed alpha fingerprint"></a>
</p>

The two screens above are from the signed alpha, before consent.

1. Connect to the internet and make sure Google Play services is available on the phone.
2. Open **Marzuki Cloud**. Tap **Connect Google Drive**. The **Google Cloud setup** screen shows registration details for the person managing the app.
3. Choose the correct account in Android's Google interface. Review the name of the app and what it asks to access. Stop if Google blocks access or you do not recognize the request.
4. Approve access to files this app manages if you agree. Never send anyone your Google password, a sign-in code or an access token.
5. Check the account shown in Settings. [Select a small test folder](../installation/README.md#4-choose-what-to-back-up) and confirm a file opens in Drive.

If access expires, reconnect through the account in Settings. Testing access can expire after seven days. If access is denied, check [troubleshooting](../troubleshooting/README.md). Only the Google project owner can change its audience.

**Building your own copy?** Use the [developer guide](developer.md) to register your own signing certificate. Regular users do not need to create cloud credentials.
