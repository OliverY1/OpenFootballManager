#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

MATCHES="${1:-100}"

echo "1) Running Rust unit & integration tests..."
cargo test --workspace

echo "2) Building release binaries..."
cargo build --release --bin ofm-cli --bin ofm-bridge

echo "3) Running scientific simulation calibration benchmark ($MATCHES matches)..."
python3 research/validate_simulation.py --matches "$MATCHES" --tactics-matches 20 --strict
