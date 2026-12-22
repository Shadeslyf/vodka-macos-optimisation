#!/bin/sh
set -eu
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
SRC="$ROOT/tools/macos/metal-sidecar"
OUT="$ROOT/target/macos/metal-sidecar"
mkdir -p "$OUT"

/usr/bin/clang++ -arch arm64 -std=c++17 -dynamiclib -O2 -fPIC -fobjc-arc \
    -framework Metal -framework Foundation \
    "$SRC/larp_metal.mm" -o "$OUT/liblarp_metal.dylib"
/usr/bin/lipo "$OUT/liblarp_metal.dylib" -verify_arch arm64

/usr/bin/clang -arch arm64 -O2 "$SRC/test_sidecar.c" "$OUT/liblarp_metal.dylib" \
    -Wl,-rpath,"$OUT" -o "$OUT/test_sidecar"
/usr/bin/clang -arch arm64 -O2 "$SRC/larp_metal_server.c" "$OUT/liblarp_metal.dylib" \
    -Wl,-rpath,"$OUT" -o "$OUT/larp-metal-server"
"$OUT/test_sidecar"
echo "Built and verified $OUT/liblarp_metal.dylib and $OUT/larp-metal-server"
