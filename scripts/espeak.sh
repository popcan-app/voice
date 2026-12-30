#!/bin/sh
set -eu
COMMIT=212928b394a96e8fd2096616bfd54e17845c48f6
root=$(cd "$(dirname "$0")/.." && pwd)
case "${1:-}" in
  source)
    git init -q "$2"
    git -C "$2" fetch -q --depth 1 https://github.com/espeak-ng/espeak-ng "$COMMIT"
    [ "$(git -C "$2" rev-parse FETCH_HEAD)" = "$COMMIT" ]
    git -C "$2" checkout -q --detach FETCH_HEAD
    git -C "$2" apply "$root/speak/espeak/letters.patch"
    exit ;;
  data) target=data; cross= ;;
  amd64) target=espeak-ng; cross=x86_64-linux-gnu ;;
  arm64) target=espeak-ng; cross=aarch64-linux-gnu ;;
  *) echo "espeak.sh source <folder> | data|amd64|arm64 <source> <folder>"; exit 2 ;;
esac
source=$2
out=$3
build=$(mktemp -d)
set -- -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DCMAKE_POSITION_INDEPENDENT_CODE=ON -DUSE_ASYNC=OFF -DUSE_MBROLA=OFF \
  -DUSE_LIBSONIC=OFF -DSONIC_LIB=unused -DSONIC_INC=unused -DUSE_LIBPCAUDIO=OFF -DUSE_KLATT=OFF -DUSE_SPEECHPLAYER=OFF -DEXTRA_cmn=ON -DEXTRA_ru=ON \
  "-DCMAKE_C_FLAGS=-D_FILE_OFFSET_BITS=64 -DN_PATH_HOME=4096 -ffile-prefix-map=$source=/espeak-ng"
[ -z "$cross" ] || set -- "$@" -DCMAKE_SYSTEM_NAME=Linux "-DCMAKE_SYSTEM_PROCESSOR=${cross%%-*}" "-DCMAKE_C_COMPILER=$cross-gcc" "-DCMAKE_CXX_COMPILER=$cross-g++"
cmake -S "$source" -B "$build" "$@" > /dev/null
mkdir -p "$out"
if [ "$target" = data ]; then
  cmake --build "$build" -j "$(nproc)" > /dev/null
  cp -r "$build/espeak-ng-data" "$out/"
else
  cmake --build "$build" -j "$(nproc)" --target espeak-ng > /dev/null
  cp "$build/src/libespeak-ng/libespeak-ng.a" "$build/src/ucd-tools/libucd.a" "$out/"
fi
rm -rf "$build"
