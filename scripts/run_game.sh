#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

if [[ ! -x "$ROOT_DIR/target/release/ofm-bridge" && ! -x "$ROOT_DIR/target/debug/ofm-bridge" ]]; then
    echo "Compiled Rust engine not found. Building now..."
    "$ROOT_DIR/scripts/build.sh"
fi

if [[ "${1:-}" == "--godot" ]]; then
    GODOT_BIN="${GODOT_BIN:-godot4}"
    exec "$GODOT_BIN" --path "$ROOT_DIR/client"
fi

cd "$ROOT_DIR/app"
if [[ ! -d "node_modules" ]]; then
    echo "Installing desktop UI dependencies..."
    npm install
fi

if [[ ! -d "dist" ]]; then
    echo "Building Modern Broadcast desktop UI..."
    npm run build
fi

echo "Launching Open Football Manager v1.0.1..."
unset ELECTRON_RUN_AS_NODE
exec npx electron .
