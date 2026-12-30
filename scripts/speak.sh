#!/bin/sh
set -eu
case "$1" in
  amd64) target=x86_64-unknown-linux-gnu cross=x86_64-linux-gnu ;;
  arm64) target=aarch64-unknown-linux-gnu cross=aarch64-linux-gnu ;;
  *) echo "speak.sh amd64|arm64 <folder with libespeak-ng.a and libucd.a> <folder>"; exit 2 ;;
esac
rustup target add "$target"
export ESPEAK_DIR="$2"
export RUSTFLAGS="-C linker=$cross-gcc --remap-path-prefix=$(pwd)=/src --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
cargo build --release --locked --features espeak --target "$target" --manifest-path speak/Cargo.toml
mkdir -p "$3/bin"
cp "${CARGO_TARGET_DIR:-speak/target}/$target/release/speak" "$3/bin/"
