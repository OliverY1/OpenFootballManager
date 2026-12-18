#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

echo "Building Rust simulation engine (release)..."
cargo build --release -p ofm-bridge

echo "Building Linux AppImage..."
cd "$ROOT_DIR/app"
npm run dist:linux

echo "Done! Linux AppImage created at:"
ls -lh "$ROOT_DIR/app/release/"*.AppImage
