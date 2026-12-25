#!/bin/bash
# Builds the page with the effects inside it.
#   page/build.sh        only build
#   page/build.sh live   build, then show it on http://localhost:7878
set -euo pipefail
cd "$(dirname "$0")"
target="${CARGO_TARGET_DIR:-target}"

flags=()
if [ ! -d "$(rustc --print sysroot)/lib/rustlib/wasm32-unknown-unknown" ]; then
    # Espressif's Rust has no ready-made library for the browser, so build it too.
    flags=(-Z build-std=std,panic_abort)
fi
cargo build --release --target wasm32-unknown-unknown "${flags[@]}"

mkdir -p "$target/site"
cp index.html breadboard.svg breadboard.jpg "$target/wasm32-unknown-unknown/release/page.wasm" "$target/site/"
# Riffs from tabs, only on this computer. Git leaves the file out, so it is never published.
if [ -f riffs.local.json ]; then cp riffs.local.json "$target/site/"; fi

if [ "${1:-}" = live ]; then
    echo "Open http://localhost:7878 in your browser. Ctrl+C stops it."
    exec python3 -m http.server 7878 --bind 127.0.0.1 --directory "$target/site"
fi
