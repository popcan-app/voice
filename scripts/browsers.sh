#!/bin/sh
set -eu
[ $# -eq 2 ] || { echo "browsers.sh <built files of the browser> <folder of models>"; exit 2; }
image=mcr.microsoft.com/playwright:v1.66.1-noble@sha256:6e51ecafc37cbc4a35e851b5610767561f89e7f0de7d2e91032b74a24f854199
core=playwright-core-1.66.1
sum=278b23535e0c0047aba3e773dc6733320afcc029d045664ee56b6e0d272ec743
files=$(cd "$1" && pwd)
models=$(cd "$2" && pwd)
cd "$(dirname "$0")/.."
mkdir -p dist
curl -fsSL -o "dist/$core.tgz" "https://registry.npmjs.org/playwright-core/-/$core.tgz"
echo "$sum  dist/$core.tgz" | sha256sum -c -
rm -rf "dist/$core"
mkdir "dist/$core"
tar xzf "dist/$core.tgz" -C "dist/$core" --strip-components=1
docker run --rm --init --network none --shm-size 1g --cap-drop ALL --security-opt no-new-privileges --user pwuser -e HOME=/tmp -e TIMES -e EACH \
  -v "$PWD:/voice:ro" -v "$files:/files:ro" -v "$models:/models:ro" "$image" \
  node /voice/browser/test/browsers.mjs /files /models "/voice/dist/$core/index.js"
