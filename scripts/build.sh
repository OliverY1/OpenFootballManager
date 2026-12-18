#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

echo "Building Open Football Manager Rust engine (release)..."
cargo build --release --bin ofm-cli --bin ofm-bridge
echo "Build complete:"
echo "  - target/release/ofm-bridge"
echo "  - target/release/ofm-cli"
