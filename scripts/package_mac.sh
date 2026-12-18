#!/usr/bin/env bash
# Builds macOS .dmg installers for Apple Silicon (arm64) and Intel (x64).
# Requires: macOS, Xcode Command Line Tools, rustup, Node.js 20+.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "error: macOS packaging must run on macOS." >&2
  exit 1
fi

RUST_TARGETS=(aarch64-apple-darwin x86_64-apple-darwin)
UNIVERSAL_DIR="$ROOT_DIR/target/universal-apple-darwin/release"

echo "Installing Rust targets: ${RUST_TARGETS[*]}..."
rustup target add "${RUST_TARGETS[@]}"

for target in "${RUST_TARGETS[@]}"; do
  echo "Building Rust simulation engine (release, $target)..."
  MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-11.0}" \
    cargo build --release -p ofm-bridge --target "$target"
done

echo "Creating universal ofm-bridge binary..."
mkdir -p "$UNIVERSAL_DIR"
lipo -create -output "$UNIVERSAL_DIR/ofm-bridge" \
  "$ROOT_DIR/target/aarch64-apple-darwin/release/ofm-bridge" \
  "$ROOT_DIR/target/x86_64-apple-darwin/release/ofm-bridge"
lipo -info "$UNIVERSAL_DIR/ofm-bridge"

echo "Building macOS .dmg installers (arm64 + x64)..."
cd "$ROOT_DIR/app"
if [[ ! -d node_modules ]]; then
  npm ci
fi
npm run dist:mac

echo "Done! macOS installers created at:"
ls -lh "$ROOT_DIR/app/release/"*.dmg
