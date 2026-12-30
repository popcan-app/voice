#!/bin/sh
set -eu
[ $# -eq 1 ] || { echo "browser.sh <folder>"; exit 2; }
target=wasm32-unknown-unknown
rustup target add "$target"
mkdir -p "$1"
out=$(cd "$1" && pwd)
cd "$(dirname "$0")/.."
paths="--remap-path-prefix=$(pwd)=/src --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$(rustc --print sysroot)=/rust"
export RUSTC="$(pwd)/scripts/rustc.sh"
for kind in simd relaxed; do
  features=+simd128
  [ "$kind" = simd ] || features=+simd128,+relaxed-simd
  to="${CARGO_TARGET_DIR:-target}/browser-$kind"
  RUSTFLAGS="-C target-feature=$features $paths" cargo build --release --locked -p voice-browser --target "$target" --target-dir "$to"
  cp "$to/$target/release/hear.wasm" "$out/hear-$kind.wasm"
done
cp browser/hear.js browser/hear.d.ts "$out/"
for f in browser/clips/*.s16; do cp "$f" "$out/clip-$(basename "$f")"; done
python3 -I scripts/browser.py "$out"
