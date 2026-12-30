#!/bin/sh
set -eu
case "$1" in
  amd64) target=x86_64-unknown-linux-musl ;;
  arm64) target=aarch64-unknown-linux-musl ;;
  *) echo "static.sh amd64|arm64 <folder>"; exit 2 ;;
esac
rustup target add "$target"
export RUSTFLAGS="-C target-feature=+crt-static -C linker=rust-lld --remap-path-prefix=$(pwd)=/src"
cargo build --release --locked --target "$target"
mkdir -p "$2"
cp "${CARGO_TARGET_DIR:-target}/$target/release/voice-recognize" "$2/"
