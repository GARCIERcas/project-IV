#!/bin/sh
set -eu
[ "$(uname -sm)" = "Linux x86_64" ] || { echo "requires x86_64 Linux" >&2; exit 1; }
out=target/iv-synthetic
mkdir -p "$out"
gcc -std=c11 -O2 -maccumulate-outgoing-args -Wall -Wextra -Werror -c experiments/abi/peer.c -o "$out/peer.o"
for opt in 0 2; do
    rustc --test --edition=2021 -D warnings -C opt-level="$opt" -C link-arg="$out/peer.o" experiments/abi/interop.rs -o "$out/interop-$opt"
    "$out/interop-$opt"
done
