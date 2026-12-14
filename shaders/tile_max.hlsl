// One result per 128 input samples. Values describe synthetic tile priorities.
cbuffer Parameters : register(b0) { uint sampleCount; }
StructuredBuffer<uint> samples : register(t0);
RWStructuredBuffer<uint> peaks : register(u0);

#if USE_WAVE
groupshared uint peak;
#else
groupshared uint partial[128];
#endif

[RootSignature("RootConstants(num32BitConstants=1,b0), SRV(t0), UAV(u0)")]
[numthreads(128, 1, 1)]
void main(uint3 group : SV_GroupID, uint lane : SV_GroupIndex, uint3 tid : SV_DispatchThreadID)
{
    uint value = 0;
    if (tid.x < sampleCount) {
        value = samples[tid.x];
    }
    // Tail lanes participate in every barrier with the identity value.
#if USE_WAVE
    if (lane == 0) peak = 0;
    GroupMemoryBarrierWithGroupSync();
    uint wavePeak = WaveActiveMax(value);
    if (WaveIsFirstLane()) InterlockedMax(peak, wavePeak);
    GroupMemoryBarrierWithGroupSync();
    if (lane == 0) peaks[group.x] = peak;
#else
    partial[lane] = value;
    GroupMemoryBarrierWithGroupSync();
    [unroll]
    for (uint stride = 64; stride != 0; stride >>= 1) {
        if (lane < stride) partial[lane] = max(partial[lane], partial[lane + stride]);
        GroupMemoryBarrierWithGroupSync();
    }
    if (lane == 0) peaks[group.x] = partial[0];
#endif
}
