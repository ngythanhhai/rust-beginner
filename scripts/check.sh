#!/usr/bin/env bash
# Everything CI checks. Run it before opening a pull request.
set -euo pipefail
cd "$(dirname "$0")/.."

echo "==> formatting"
cargo fmt --all --check

echo "==> exercises compile (todo!() stubs)"
cargo check --workspace --all-targets

echo "==> clippy on solutions"
cargo clippy --workspace --all-targets --all-features -- -D warnings

echo "==> tests against solutions"
cargo test --workspace --all-features

echo "==> translations"
./scripts/check-i18n.sh

echo "All checks passed."
