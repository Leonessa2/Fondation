#!/bin/sh
# Compile le moteur de règles en WebAssembly pour l'interface.
# Résultat : client/src/moteur-wasm/ (jamais mis dans le dépôt, refait à chaque construction).
# La version de l'outil wasm-bindgen doit être celle de crates/moteur-wasm/Cargo.toml.
set -eu
cd "$(dirname "$0")/.."
cargo build -p moteur-wasm --target wasm32-unknown-unknown --release --locked
wasm-bindgen --target web --out-dir client/src/moteur-wasm \
  "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/moteur_wasm.wasm"
ls -l client/src/moteur-wasm
