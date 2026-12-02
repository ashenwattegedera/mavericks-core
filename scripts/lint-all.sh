#!/usr/bin/env bash
set -euo pipefail

CORE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export PATH="$HOME/.cargo/bin:$PATH"

cd "$CORE_DIR"
echo "==> Checking formatting in mavericks-core"
cargo fmt --all -- --check

echo "==> Running clippy in mavericks-core"
cargo clippy --workspace --all-targets -- -D warnings
