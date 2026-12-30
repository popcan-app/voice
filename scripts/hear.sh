#!/bin/sh
set -eu
case "$1" in
  amd64) target=x86_64-unknown-linux-musl ;;
  arm64) target=aarch64-unknown-linux-musl ;;
  *) echo "hear.sh amd64|arm64 <folder>"; exit 2 ;;
esac
rustup target add "$target"
export RUSTFLAGS="-C target-feature=+crt-static -C linker=rust-lld --remap-path-prefix=$(pwd)=/src --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
cargo build --release --locked --target "$target"
mkdir -p "$2/bin"
cp "${CARGO_TARGET_DIR:-target}/$target/release/voice-recognize" "${CARGO_TARGET_DIR:-target}/$target/release/voice" "$2/bin/"
