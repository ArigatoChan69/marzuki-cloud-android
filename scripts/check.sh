#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
"${GRADLE:-./gradlew}" :app:testDebugUnitTest :app:lintDebug --rerun-tasks
