#!/bin/sh
set -eu
mkdir -p "$1"
out=$(cd "$1" && pwd)
cd "$(dirname "$0")/.."
work=$(mktemp -d)
top="$work/speak-source"
mkdir -p "$top/scripts"
git archive HEAD speak scripts/espeak.sh scripts/speak.sh scripts/runtime.sh Dockerfile | tar xf - -C "$top"
sh scripts/espeak.sh source "$top/espeak-ng"
rm -rf "$top/espeak-ng/.git"
mkdir -p "$top/speak/.cargo"
(cd "$top/speak" && cargo vendor --locked vendor > .cargo/config.toml 2> /dev/null)
(cd "$top/speak" && CARGO_HOME="$work/empty" cargo metadata --locked --offline --features espeak --format-version 1 > /dev/null)
cat > "$top/README" <<'T'
The complete source of the program speak and of eSpeak NG, which it links. GPL-3.0-or-later, see speak/LICENSE.
The corrections in speak/espeak/letters.patch are applied already. To build for amd64 (or arm64):

    sh scripts/espeak.sh amd64 "$PWD/espeak-ng" "$PWD/lib"
    sh scripts/espeak.sh data "$PWD/espeak-ng" "$PWD/share"
    cd speak && ESPEAK_DIR="$PWD/../lib" cargo build --release --locked --offline --features espeak

ONNX Runtime 1.22.0 (MIT) is loaded at start and not linked: https://github.com/microsoft/onnxruntime/tree/v1.22.0
T
tar czf "$out/speak-source.tar.gz" -C "$work" --owner=0 --group=0 speak-source
rm -rf "$work"
