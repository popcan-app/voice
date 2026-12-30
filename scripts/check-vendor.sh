#!/bin/sh
set -eu
cd "$(dirname "$0")/../vendor"
bad=0
while read -r hash path; do
  [ "$(git hash-object --no-filters "tinyasr/$path")" = "$hash" ] || { echo "changed: $path"; bad=1; }
done < tinyasr.blobs
[ "$(find tinyasr -type f | wc -l)" -eq "$(wc -l < tinyasr.blobs)" ] || { echo "a file is missing or was added"; bad=1; }
exit $bad
