# Security policy

The current alpha is under evaluation. Report against the newest build when safe. No long-term support or guaranteed response time is offered.

## Report privately

Use [Report a vulnerability](https://github.com/ArigatoChan69/marzuki-cloud-android/security/advisories/new) under the repository Security tab. Include the version, Android release, potential impact and minimal steps using invented data. Allow time for a private assessment and coordinated fix. Never send account credentials, an OAuth token, real files or signing keys. If private reporting is unavailable, wait for that channel to reopen. Do not put sensitive details in public issues.

If you suspect exposure, stop transfers, review Drive sharing and revoke app access in your [Google account](https://myaccount.google.com/connections). Rotate any exposed credentials with their provider. Removing a post cannot recall downloaded copies.

## Check the distributed APK

Use Android SDK Build Tools and compare the **Signer #1 certificate SHA-256 digest** with this public alpha certificate fingerprint.

```text
efc9e259b2d11f1bbb6617c23e7ab7a2743dc3c9fad06eac4c05130d33a83ab8
```

```sh
apksigner verify --verbose --print-certs MarzukiCloud-v0.1.0-alpha.1-arm64-v8a.apk
```

This identifies the certificate across updates. The separate SHA256SUMS.txt file identifies a particular APK. The SHA-1 fingerprint in [Google setup](docs/configuration/developer.md) is for client registration. None of these public identifiers can sign an update.

## Release boundaries

The maintainer signs offline with a dedicated non-debug test certificate. The private key and passwords stay outside Git and Actions. Public pull requests receive no signing materials. CI verifies the distributed APK against its declared version, ABI and certificate. See the [review record](docs/TEST_REPORT.md) and [privacy model](PRIVACY.md).
