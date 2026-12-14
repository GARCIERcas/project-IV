#!/bin/sh
# Offline only. DXC_ROOT must be an isolated, verified Microsoft Linux distribution.
set -eu
root=${DXC_ROOT:-/workspace/iv-tools/dxc}
(cd "$root" && sha256sum -c - <<'SUMS'
32d5dd277688863a94bbf36664505dbb84cffc8b744886e15cd3d0b36ba892e6  bin/dxc
c127329a6762502410997afb4002c19aee74b095f5dac17bd102355ae90cb73e  bin/dxv
52876ddc5f6ebbb1e7004c588c36f9751267d0833df154eefe7941576b96a637  lib/libdxcompiler.so
2d77b4060d48f1fa047725913c2deda4274456c19b5ebb07da6a419324f604f2  lib/libdxil.so
SUMS
)
out=target/shaders
mkdir -p "$out"
for wave in 0 1; do
    base="$out/tile_max_$wave"
    "$root/bin/dxc" -T cs_6_0 -E main -HV 2021 -Ges -WX -O3 -D USE_WAVE="$wave" \
        -Fo "$base.dxil" -Fc "$base.asm" shaders/tile_max.hlsl
    "$root/bin/dxv" -o="$base.validated.dxil" "$base.dxil"
    cmp "$base.dxil" "$base.validated.dxil"
    grep -Fq "NumThreads=(128,1,1)" "$base.asm"
    grep -Eq "^; Parameters +cbuffer .* cb0 +1$" "$base.asm"
    grep -Eq "^; samples +texture .* t0 +1$" "$base.asm"
    grep -Eq "^; peaks +UAV .* u0 +1$" "$base.asm"
    "$root/bin/dxc" -dumpbin -extractrootsignature -Fo "$base.root" "$base.dxil"
    sha256sum "$base.dxil"
done
cmp "$out/tile_max_0.root" "$out/tile_max_1.root"
grep -q 'WaveActiveOp' "$out/tile_max_1.asm"
if grep -q 'WaveActiveOp' "$out/tile_max_0.asm"; then exit 1; fi
"$root/bin/dxc" -dumpbin -verifyrootsignature "$out/tile_max_0.root" "$out/tile_max_1.dxil"

# Negative control: compatible inputs but no output binding.
echo '#define MISSING_UAV "RootConstants(num32BitConstants=1,b0), SRV(t0)"' > "$out/negative.hlsl"
"$root/bin/dxc" -T rootsig_1_1 -E MISSING_UAV "$out/negative.hlsl" -Fo "$out/negative.root"
if "$root/bin/dxc" -dumpbin -verifyrootsignature "$out/negative.root" "$out/tile_max_1.dxil" >"$out/negative.log" 2>&1; then
    echo "Missing output binding was accepted" >&2
    exit 1
fi
grep -q 'UAV descriptor range.*not fully bound' "$out/negative.log"
echo " Missing UAV rejected."
