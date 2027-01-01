#!/bin/sh
# Builds the engine and its JavaScript bindings into web/src/lib/wasm.
# Needs: rustup target add wasm32-unknown-unknown
#        cargo install wasm-bindgen-cli --version 0.2.132 --locked
set -eu
cd "$(dirname "$0")/../.."
cargo build --release --target wasm32-unknown-unknown -p am-domino-wasm
wasm-bindgen --target web --out-dir web/src/lib/wasm \
	"${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/am_domino_wasm.wasm"
