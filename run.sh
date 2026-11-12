#!/usr/bin/env bash
# Build the frontend, then start the Rust server at http://127.0.0.1:8080
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$HOME/.volatilityx-tools/node-v26.13.1-darwin-arm64/bin:$PATH"
(cd frontend && [ -d node_modules ] || npm install)
(cd frontend && npm run build)
cargo run --release -p vx-api
