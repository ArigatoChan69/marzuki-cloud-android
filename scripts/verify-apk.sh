#!/usr/bin/env bash
set -euo pipefail
apk=${1:?APK path}
variant=${2:?debug or release}
version=${3:?version}
report=$(apksigner verify --verbose --print-certs "$apk")
echo "$report" | grep -E 'Signer #1 certificate (DN|SHA-256 digest|SHA-1 digest)'
zipalign -c -P 16 4 "$apk"
metadata=$(aapt dump badging "$apk")
grep -F "package: name='win.marzuki.cloud' " <<<"$metadata" | grep -F "versionName='$version'"
grep -Fx "native-code: 'arm64-v8a'" <<<"$metadata"
grep -Fx "sdkVersion:'29'" <<<"$metadata"
if [[ $variant == release ]]; then
  if grep -Fq 'application-debuggable' <<<"$metadata" || grep -iq 'CN=Android Debug' <<<"$report"; then
    echo 'Unexpected debug release' >&2; exit 1
  fi
  if [[ -n ${SIGNER_SHA256:-} ]]; then
    grep -Fqx "Signer #1 certificate SHA-256 digest: $SIGNER_SHA256" <<<"$report"
  fi
fi
lib=$(mktemp)
trap 'rm -f "$lib"' EXIT
unzip -p "$apk" lib/arm64-v8a/libmarzuki.so > "$lib"
readelf -Ws "$lib" | grep 'Java_win_marzuki_cloud_Bridge_invoke$'
readelf -lW "$lib" | awk '/ LOAD / {n++; if ($NF!="0x4000" && $NF!="0x10000") exit 1} END{if (!n) exit 1}'
