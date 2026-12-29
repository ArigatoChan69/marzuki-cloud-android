#!/usr/bin/env bash
# Build one variant. An unsigned release or a debug fallback cannot pass these checks.
set -euo pipefail
cd "$(dirname "$0")/.."
: "${ANDROID_HOME:?Set ANDROID_HOME}"
source scripts/env.sh
variant=${1:-debug}
version=$(sed -n 's/^version="\(.*\)"/\1/p' Cargo.toml)
case "$variant" in
  debug) flags=(); suffix=-debug ;;
  release)
    : "${MC_STORE:?Private keystore path required}" "${MC_ALIAS:?Missing alias}" "${MC_PASS:?Missing keystore password}"
    flags=(--release); suffix= ;;
  *) echo "Usage: scripts/build.sh [debug|release]" >&2; exit 2 ;;
esac
abi=arm64-v8a
mkdir -p dist "app/src/main/jniLibs/$abi"
cargo build --locked --target aarch64-linux-android "${flags[@]}"
cp "target/aarch64-linux-android/$variant/libmarzuki.so" "app/src/main/jniLibs/$abi/"
"${GRADLE:-./gradlew}" ":app:assemble${variant^}"
out="MarzukiCloud-v$version-$abi$suffix.apk"
cp "app/build/outputs/apk/$variant/app-$variant.apk" "dist/$out"
scripts/verify-apk.sh "dist/$out" "$variant" "$version"
(cd dist && sha256sum "$out" > "$variant-SHA256SUMS.txt")
if [[ $variant == release ]]; then cp dist/release-SHA256SUMS.txt dist/SHA256SUMS.txt; fi
