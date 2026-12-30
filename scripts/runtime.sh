#!/bin/sh
set -eu
VERSION=1.22.0
case "$1" in
  amd64) name=x64 sum=8344d55f93d5bc5021ce342db50f62079daf39aaafb5d311a451846228be49b3 ;;
  arm64) name=aarch64 sum=bb76395092d150b52c7092dc6b8f2fe4d80f0f3bf0416d2f269193e347e24702 ;;
  *) echo "runtime.sh amd64|arm64 <folder>"; exit 2 ;;
esac
work=$(mktemp -d)
curl -sSfL -o "$work/a.tgz" "https://github.com/microsoft/onnxruntime/releases/download/v$VERSION/onnxruntime-linux-$name-$VERSION.tgz"
echo "$sum  $work/a.tgz" | sha256sum -c - > /dev/null
tar xzf "$work/a.tgz" -C "$work" --no-same-owner --strip-components=1
mkdir -p "$2/share/voice" "$2/licences/onnxruntime"
cp "$work/lib/libonnxruntime.so.$VERSION" "$2/share/voice/libonnxruntime.so"
cp "$work/LICENSE" "$work/ThirdPartyNotices.txt" "$2/licences/onnxruntime/"
rm -rf "$work"
