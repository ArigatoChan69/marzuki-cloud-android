# Build and signing

1. Install Git, a C compiler, Python 3, binutils, unzip and OpenJDK 21 on Linux. Install [Rust with rustup](https://rustup.rs/). Open a new terminal and check `rustc --version` and `java -version`.
2. Install [Android Studio](https://developer.android.com/studio). Open SDK Manager, note the SDK location and install Android SDK Command-line Tools (latest). Accept licenses you agree to in SDK Manager.
3. Clone the project with `git clone https://github.com/ArigatoChan69/marzuki-cloud-android.git`, then run `cd marzuki-cloud-android`. Adapt the SDK location below to match SDK Manager.

The tested host is x86-64 Linux. Install JDK 21, Rust 1.99.0 with rustup, the Android SDK command-line tools, platform-tools, platform 35, Build Tools 35.0.0 and NDK r27d. Gradle wrapper 8.11.1 and Android Gradle Plugin 8.9.2 are pinned. Rust and Android dependency versions are recorded in Cargo.lock and app/gradle.lockfile. The distribution checksum is pinned in the wrapper properties.

```sh
export ANDROID_HOME="$HOME/Android/Sdk"
export PATH="$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$PATH"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.3.13750724"
sdkmanager "platform-tools" "platforms;android-35" "build-tools;35.0.0" "ndk;27.3.13750724"
rustup toolchain install 1.99.0 --component rustfmt,clippy
rustup override set 1.99.0
rustup target add aarch64-linux-android
scripts/check.sh
scripts/build.sh debug
```

The build script sets the Android clang and llvm-ar paths, builds the Rust library separately for each variant, stages it under the ARM64 JNI directory, invokes Gradle and verifies the APKs. Use the script for packaging. Gradle alone will package whatever native binary is already staged. Set GRADLE to a local Gradle 8.11.1 executable to avoid a wrapper download. The tests need the host shared library and Robolectric's Android runtime. The check script builds that library. Regenerate the bundled notices using the [notice generation instructions](../../THIRD_PARTY_LICENSES.md) after dependency changes.

## Personal release signing

The release script requires an explicit private keystore. Debug builds use the Android debug keystore and must stay out of Releases. The delivered release used a separate locally generated test certificate. Neither private key is in the source distribution. Rebuilding with another certificate creates a different Android identity.

For a long-lived key, use a private directory outside the project and a protected backup. Enter passwords via prompts or a local secret manager. Never commit them.

```sh
umask 077
export MC_STORE="$HOME/.android/marzuki-personal.p12"
export MC_ALIAS=marzuki
keytool -genkeypair -keystore "$MC_STORE" -storetype PKCS12 -alias "$MC_ALIAS" -keyalg RSA -keysize 3072 -validity 10000
read -rs -p "Keystore password " MC_PASS
export MC_PASS
scripts/build.sh release
unset MC_PASS
```

For an existing key with a distinct key password also set MC_KEY_PASS privately. Keep the package and signing key, and increment versionCode for updates. Register the SHA-1 for the certificate actually used. A local build can reproduce the source configuration, but signatures will differ with another key. No bit-for-bit reproducibility claim is made.

For release verification run `sha256sum -c SHA256SUMS.txt` from dist. The build also checks apksigner results, AAPT metadata and ELF LOAD alignment. NDK r27 uses an explicit 16 KiB linker alignment flag following [Android page size guidance](https://developer.android.com/guide/practices/page-sizes).


Find your APK in `dist/`. For Drive access use [the developer setup](../configuration/developer.md).

## Maintainer release checklist

Use a clean reviewed commit. Update Cargo, Android version name and code, in-app version and changelog together. Keep the signing key backed up in encrypted storage offline. Set SIGNER_SHA256 to the trusted certificate fingerprint in [SECURITY.md](../../SECURITY.md). Run the checks and signed build above on a trusted machine. Inspect the unpacked APK and history with a redacting secret scanner. Review notices, media and the device checklist. Publish only the verified APK and its checksum next to the matching tag. Use a prerelease for incomplete validation. The [release workflow](../../.github/workflows/release.yml) downloads and checks the public bytes independently. Signing credentials stay off GitHub.
