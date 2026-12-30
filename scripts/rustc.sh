#!/bin/sh
set -eu
[ "$*" = -vV ] || exec rustc "$@"
said=$(rustc -vV)
echo "$said" | sed 's/^host: .*/host: x86_64-unknown-linux-gnu/'
