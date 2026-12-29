#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
git diff --quiet HEAD || { echo "Commit tracked changes before archiving"; exit 1; }
mkdir -p dist
git archive --format=zip --prefix=marzuki-cloud-android/ -o dist/source.zip HEAD
