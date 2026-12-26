#!/bin/sh
# Builds the game into dist/: index.html and the files beside it, to be
# served from any web server. Needs the wasm32-unknown-unknown target, and
# wasm-bindgen-cli of the version in Cargo.lock; uses wasm-opt if there is
# one (QUICK=1 skips it).
set -e
cd "$(dirname "$0")"
target="${CARGO_TARGET_DIR:-target}"
cargo build --release --locked --target wasm32-unknown-unknown
mkdir -p dist
wasm-bindgen --target no-modules --no-typescript --out-dir dist --out-name lamplighter \
    "$target/wasm32-unknown-unknown/release/lamplighter.wasm"
if [ -z "$QUICK" ] && command -v wasm-opt >/dev/null; then
    # (Only what every browser with WebGL 2 in use today can read.)
    wasm-opt -O3 --mvp-features --enable-bulk-memory --enable-mutable-globals \
        --enable-nontrapping-float-to-int --enable-reference-types \
        --enable-sign-ext --enable-multivalue --enable-bulk-memory-opt \
        dist/lamplighter_bg.wasm -o dist/small.wasm
    mv dist/small.wasm dist/lamplighter_bg.wasm
fi
cp -r page/. dist/
ls -l dist
