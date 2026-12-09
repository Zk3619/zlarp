// 915ed81ea580a276, compute: CS_Gather_Classified_3
// Restored host bindings. Dispatch-uniform descriptor and constant dword reads used by the main march
// are evaluated once into groupshared march_k, followed by one group barrier.
// The translation's [numthreads(32, 1, 1)] places lane i at pixel (i % 8, i / 8 % 4) of the 8 x 4 tile;
// here that is SV_GroupThreadID of [numthreads(8, 4, 1)], one wave of 32. The two WaveActiveBitOr of the
// light masks stay; the WaveReadLaneFirst of their masks and of title constants are each lane's own value.

#include "view_heap_layout.hlsli"

static uint _789;
static bool _11779;

static const uint _78[75] = { 0u, 2u, 1u, 3u, 0u, 0u, 0u, 1056964608u, 0u, 0u, 0u, 1056964608u, 0u, 0u, 0u, 1056964608u, 1056964608u, 1056964608u, 0u, 1056964608u, 0u, 1056964608u, 0u, 1056964608u, 1056964608u, 1056964608u, 1056964608u, 1056964608u, 0u, 0u, 0u, 3212902400u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u };

cbuffer UserData : register(b0, space0) { uint4 ud[2]; }

ByteAddressBuffer table_lists : register(t252, space1);
ByteAddressBuffer view_shifts : register(t253, space1);

SamplerState samp0 : register(s0, space0);
SamplerState samp1 : register(s1, space0);
SamplerState samp2 : register(s2, space0);
SamplerState samp3 : register(s3, space0);
SamplerState samp4 : register(s4, space0);
SamplerState samp5 : register(s5, space0);
SamplerState samp6 : register(s6, space0);
SamplerComparisonState samp7 : register(s7, space0);

ByteAddressBuffer heap_bab(uint i) { ByteAddressBuffer r = ResourceDescriptorHeap[i]; return r; }
Buffer<float4> heap_buf(uint i) { Buffer<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture2D<float4> heap_tex2d(uint i) { Texture2D<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture2D<uint4> heap_tex2du(uint i) { Texture2D<uint4> r = ResourceDescriptorHeap[i]; return r; }
Texture2DArray<float4> heap_tex2darr(uint i) { Texture2DArray<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture3D<float4> heap_tex3d(uint i) { Texture3D<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture3D<uint4> heap_tex3du(uint i) { Texture3D<uint4> r = ResourceDescriptorHeap[i]; return r; }
Texture1D<float4> heap_tex1d(uint i) { Texture1D<float4> r = ResourceDescriptorHeap[i]; return r; }
RWTexture3D<float4> heap_rwtex3d(uint i) { RWTexture3D<float4> r = ResourceDescriptorHeap[i]; return r; }
RWTexture2D<float4> heap_rwtex2d(uint i) { RWTexture2D<float4> r = ResourceDescriptorHeap[i]; return r; }

groupshared uint march_k[423];


uint spvPackHalf2x16(float2 value)
{
    uint2 Packed = f32tof16(value);
    return Packed.x | (Packed.y << 16);
}

float2 spvUnpackHalf2x16(uint value)
{
    return f16tof32(uint2(value & 0xffff, value >> 16));
}

static uint3 gl_WorkGroupID;
static uint3 gl_LocalInvocationID;
struct SPIRV_Cross_Input
{
    uint3 gl_WorkGroupID : SV_GroupID;
    uint3 gl_LocalInvocationID : SV_GroupThreadID;
};

void comp_main()
{
    uint4 p_91 = ud[1u];
    uint p_107 = p_91.y;
    uint p_108 = p_91.x;
    uint p_122 = asuint(asfloat(table_lists.Load<uint>((min((((p_108 + 3232u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_126 = (p_122 >> 31u) != 0u;
    uint p_127 = min(p_126 ? HEAP_VIEW_SLOT : p_122, NULL_SLOT);
    uint p_129 = p_126 ? (p_122 << 4u) : 0u;
    uint p_190 = asuint(asfloat(table_lists.Load<uint>((min((((p_107 + 64u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_192 = (p_190 >> 31u) != 0u;
    uint p_193 = min(p_192 ? HEAP_VIEW_SLOT : p_190, NULL_SLOT);
    uint p_207 = p_192 ? (p_190 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(p_190, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint p_272 = asuint(asfloat(table_lists.Load<uint>((min((((p_108 + 288u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_274 = (p_272 >> 31u) != 0u;
    uint p_275 = min(p_274 ? HEAP_VIEW_SLOT : p_272, NULL_SLOT);
    uint p_287 = p_274 ? (p_272 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(p_272, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint p_734 = asuint(asfloat(table_lists.Load<uint>((min((((p_108 + 256u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_736 = (p_734 >> 31u) != 0u;
    uint p_737 = min(p_736 ? HEAP_VIEW_SLOT : p_734, NULL_SLOT);
    uint p_749 = p_736 ? (p_734 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(p_734, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint p_888 = asuint(asfloat(table_lists.Load<uint>((min((((p_108 + 3168u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_890 = (p_888 >> 31u) != 0u;
    uint p_891 = min(p_890 ? HEAP_VIEW_SLOT : p_888, NULL_SLOT);
    uint p_893 = p_890 ? (p_888 << 4u) : 0u;
    uint p_1939 = min((p_893 + 176u), 2147483584u) >> 2u;
    uint p_1956 = min((p_893 + 192u), 2147483584u) >> 2u;
    uint p_1968 = min((p_893 + 224u), 2147483584u) >> 2u;
    uint p_2096 = min((p_129 + 2592u), 2147483584u) >> 2u;
    uint p_2117 = min((p_129 + 1152u), 2147483584u) >> 2u;
    uint p_2261 = min((p_129 + 2624u), 2147483584u) >> 2u;
    uint p_2330 = min((p_129 + 2608u), 2147483584u) >> 2u;
    uint p_2396 = min((p_129 + 1968u), 2147483584u) >> 2u;
    uint p_2413 = min((p_129 + 1984u), 2147483584u) >> 2u;
    uint p_2463 = min((p_129 + 2000u), 2147483584u) >> 2u;
    uint p_2502 = min((p_129 + 2384u), 2147483584u) >> 2u;
    uint p_2523 = min((p_129 + 2976u), 2147483584u) >> 2u;
    uint p_2544 = min((p_129 + 2992u), 2147483584u) >> 2u;
    uint p_2565 = min((p_129 + 3008u), 2147483584u) >> 2u;
    uint p_2582 = min((p_129 + 3024u), 2147483584u) >> 2u;
    uint p_2603 = min((p_129 + 3040u), 2147483584u) >> 2u;
    uint p_2702 = min((p_129 + 2384u), 2147483584u) >> 2u;
    uint p_2723 = min((p_129 + 3088u), 2147483584u) >> 2u;
    uint p_2744 = min((p_129 + 3104u), 2147483584u) >> 2u;
    uint p_2765 = min((p_129 + 3120u), 2147483584u) >> 2u;
    uint p_2782 = min((p_129 + 3136u), 2147483584u) >> 2u;
    uint p_2803 = min((p_129 + 3152u), 2147483584u) >> 2u;
    uint p_2906 = min((p_129 + 2384u), 2147483584u) >> 2u;
    uint p_2926 = min((p_129 + 3200u), 2147483584u) >> 2u;
    uint p_2947 = min((p_129 + 3216u), 2147483584u) >> 2u;
    uint p_2967 = min((p_129 + 3232u), 2147483584u) >> 2u;
    uint p_2984 = min((p_129 + 3248u), 2147483584u) >> 2u;
    uint p_3005 = min((p_129 + 3264u), 2147483584u) >> 2u;
    uint p_3108 = min((p_129 + 2384u), 2147483584u) >> 2u;
    uint p_3129 = min((p_129 + 3312u), 2147483584u) >> 2u;
    uint p_3150 = min((p_129 + 3328u), 2147483584u) >> 2u;
    uint p_3171 = min((p_129 + 3344u), 2147483584u) >> 2u;
    uint p_3188 = min((p_129 + 3360u), 2147483584u) >> 2u;
    uint p_3209 = min((p_129 + 3376u), 2147483584u) >> 2u;
    uint p_3318 = min((p_129 + 656u), 2147483584u) >> 2u;
    uint p_3335 = min((p_129 + 848u), 2147483584u) >> 2u;
    uint p_3352 = min((p_129 + 944u), 2147483584u) >> 2u;
    uint p_3369 = min((p_129 + 1952u), 2147483584u) >> 2u;
    uint p_3489 = 1756u + p_287;
    uint p_3510 = min((p_129 + 2624u), 2147483584u) >> 2u;
    uint p_3531 = min((p_129 + 2032u), 2147483584u) >> 2u;
    uint p_3598 = min((p_129 + 528u), 2147483584u) >> 2u;
    uint p_3611 = min((p_129 + 544u), 2147483584u) >> 2u;
    uint p_3638 = 56u + p_207;
    uint p_3697 = min((p_129 + 624u), 2147483584u) >> 2u;
    uint p_3714 = min((p_129 + 720u), 2147483584u) >> 2u;
    uint p_3727 = min((p_129 + 816u), 2147483584u) >> 2u;
    uint p_3744 = min((p_129 + 912u), 2147483584u) >> 2u;
    uint p_3851 = min((p_129 + 496u), 2147483584u) >> 2u;
    uint p_3872 = min((p_129 + 512u), 2147483584u) >> 2u;
    uint p_5000 = min((p_129 + 480u), 2147483584u) >> 2u;
    uint p_5266 = asuint(asfloat(table_lists.Load<uint>((min((((p_107 + 608u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_5268 = (p_5266 >> 31u) != 0u;
    uint p_5269 = min(p_5268 ? HEAP_VIEW_SLOT : p_5266, NULL_SLOT);
    uint p_5271 = p_5268 ? (p_5266 << 4u) : 0u;
    uint p_5276 = min((p_5271 + 528u), 2147483584u) >> 2u;
    uint p_5296 = min((p_5271 + 544u), 2147483584u) >> 2u;
    uint p_5317 = min((p_5271 + 560u), 2147483584u) >> 2u;
    uint p_5432 = min((p_129 + 1088u), 2147483584u) >> 2u;
    uint p_5446 = min((p_129 + 2960u), 2147483584u) >> 2u;
    uint p_5509 = asuint(asfloat(table_lists.Load<uint>((min(((p_107 >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_5511 = (p_5509 >> 31u) != 0u;
    uint p_5512 = min(p_5511 ? HEAP_VIEW_SLOT : p_5509, NULL_SLOT);
    uint p_5524 = p_5511 ? (p_5509 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(p_5509, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint p_5525 = 272u + p_5524;
    uint p_5534 = 276u + p_5524;
    uint p_5543 = 280u + p_5524;
    uint p_5587 = min(p_5271, 2147483584u) >> 2u;
    uint p_5603 = min((p_5271 + 16u), 2147483584u) >> 2u;
    uint p_5619 = min((p_5271 + 32u), 2147483584u) >> 2u;
    uint p_5666 = min((p_5271 + 144u), 2147483584u) >> 2u;
    uint p_5682 = min((p_5271 + 160u), 2147483584u) >> 2u;
    uint p_5698 = min((p_5271 + 176u), 2147483584u) >> 2u;
    uint p_5714 = min((p_5271 + 192u), 2147483584u) >> 2u;
    uint p_5731 = min((p_5271 + 208u), 2147483584u) >> 2u;
    uint p_5750 = min((p_5271 + 224u), 2147483584u) >> 2u;
    uint p_5767 = min((p_5271 + 240u), 2147483584u) >> 2u;
    uint p_5783 = min((p_5271 + 256u), 2147483584u) >> 2u;
    uint p_5856 = 1324u + p_287;
    uint p_6130 = 1324u + p_287;
    uint p_6330 = 1324u + p_287;
    uint p_6679 = 1324u + p_287;
    uint p_7021 = 1024u + p_749;
    uint p_7030 = 1028u + p_749;
    uint p_7047 = asuint(asfloat(table_lists.Load<uint>((min((((p_108 + 192u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_7049 = (p_7047 >> 31u) != 0u;
    uint p_7050 = min(p_7049 ? HEAP_VIEW_SLOT : p_7047, NULL_SLOT);
    uint p_7062 = p_7049 ? (p_7047 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(p_7047, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint p_7063 = 8u + p_7062;
    uint p_7071 = 1996u + p_749;
    uint p_7080 = 2000u + p_749;
    uint p_7088 = 2004u + p_749;
    uint p_7147 = asuint(asfloat(table_lists.Load<uint>((min((((p_108 + 352u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_7149 = (p_7147 >> 31u) != 0u;
    uint p_7150 = min(p_7149 ? HEAP_VIEW_SLOT : p_7147, NULL_SLOT);
    uint p_7162 = p_7149 ? (p_7147 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(p_7147, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint p_7163 = 144u + p_7162;
    uint p_7171 = 148u + p_7162;
    uint p_7180 = 152u + p_7162;
    uint p_7189 = 156u + p_7162;
    uint p_7219 = min((p_129 + 1104u), 2147483584u) >> 2u;
    uint p_7253 = asuint(asfloat(table_lists.Load<uint>((min(((p_107 >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_7255 = (p_7253 >> 31u) != 0u;
    uint p_7256 = min(p_7255 ? HEAP_VIEW_SLOT : p_7253, NULL_SLOT);
    uint p_7268 = p_7255 ? (p_7253 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(p_7253, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint p_7269 = 328u + p_7268;
    uint p_7278 = 332u + p_7268;
    uint p_7287 = 336u + p_7268;
    uint p_7369 = 240u + p_7162;
    uint p_7443 = 1012u + p_749;
    uint p_7660 = min((p_129 + 2368u), 2147483584u) >> 2u;
    uint p_7951 = min((p_129 + 1184u), 2147483584u) >> 2u;
    uint p_8077 = min((p_129 + 1968u), 2147483584u) >> 2u;
    uint p_8095 = min((p_129 + 1984u), 2147483584u) >> 2u;
    uint p_8165 = min((p_129 + 2384u), 2147483584u) >> 2u;
    uint p_8185 = min((p_129 + 2976u), 2147483584u) >> 2u;
    uint p_8201 = min((p_129 + 2992u), 2147483584u) >> 2u;
    uint p_8217 = min((p_129 + 3008u), 2147483584u) >> 2u;
    uint p_8233 = min((p_129 + 3024u), 2147483584u) >> 2u;
    uint p_8249 = min((p_129 + 3040u), 2147483584u) >> 2u;
    uint p_8351 = min((p_129 + 2384u), 2147483584u) >> 2u;
    uint p_8371 = min((p_129 + 3088u), 2147483584u) >> 2u;
    uint p_8387 = min((p_129 + 3104u), 2147483584u) >> 2u;
    uint p_8403 = min((p_129 + 3120u), 2147483584u) >> 2u;
    uint p_8419 = min((p_129 + 3136u), 2147483584u) >> 2u;
    uint p_8435 = min((p_129 + 3152u), 2147483584u) >> 2u;
    uint p_8541 = min((p_129 + 2384u), 2147483584u) >> 2u;
    uint p_8561 = min((p_129 + 3200u), 2147483584u) >> 2u;
    uint p_8577 = min((p_129 + 3216u), 2147483584u) >> 2u;
    uint p_8593 = min((p_129 + 3232u), 2147483584u) >> 2u;
    uint p_8609 = min((p_129 + 3248u), 2147483584u) >> 2u;
    uint p_8625 = min((p_129 + 3264u), 2147483584u) >> 2u;
    uint p_8731 = min((p_129 + 2384u), 2147483584u) >> 2u;
    uint p_8751 = min((p_129 + 3312u), 2147483584u) >> 2u;
    uint p_8767 = min((p_129 + 3328u), 2147483584u) >> 2u;
    uint p_8783 = min((p_129 + 3344u), 2147483584u) >> 2u;
    uint p_8799 = min((p_129 + 3360u), 2147483584u) >> 2u;
    uint p_8815 = min((p_129 + 3376u), 2147483584u) >> 2u;
    uint p_8922 = min((p_129 + 944u), 2147483584u) >> 2u;
    uint p_9084 = min((p_129 + 2080u), 2147483584u) >> 2u;
    uint p_9101 = min((p_129 + 2096u), 2147483584u) >> 2u;
    uint p_9241 = min((p_129 + 2176u), 2147483584u) >> 2u;
    uint p_9268 = min((p_129 + 2224u), 2147483584u) >> 2u;
    uint p_9289 = min((p_129 + 2240u), 2147483584u) >> 2u;
    uint p_9313 = min((p_129 + 2256u), 2147483584u) >> 2u;
    uint p_9366 = min((p_129 + 2192u), 2147483584u) >> 2u;
    uint p_9385 = min((p_129 + 2880u), 2147483584u) >> 2u;
    uint p_9521 = 1224u + p_287;
    uint p_9936 = min((p_129 + 2464u), 2147483584u) >> 2u;
    uint p_9957 = min((p_129 + 2480u), 2147483584u) >> 2u;
    uint p_10179 = 576u + p_749;
    uint p_10188 = 592u + p_749;
    uint p_10197 = 596u + p_749;
    march_k[0] = heap_bab(min((p_891), NULL_SLOT)).Load<uint>((min((p_893 + 80u), 2147483584u) >> 2u) * 4 + 0);
    march_k[1] = table_lists.Load<uint>((min((((p_108 + 2784u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[2] = table_lists.Load<uint>((min((((p_108 + 1280u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[3] = table_lists.Load<uint>((min((((p_108 + 2560u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[4] = table_lists.Load<uint>((min((((p_108 + 2944u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[5] = table_lists.Load<uint>((min((((p_108 + 2656u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[6] = heap_bab(min((p_891), NULL_SLOT)).Load<uint>((p_1939 + 1u) * 4 + 0);
    march_k[7] = heap_bab(min((p_891), NULL_SLOT)).Load<uint>((p_1939 + 2u) * 4 + 0);
    march_k[8] = heap_bab(min((p_891), NULL_SLOT)).Load<uint>((p_1939 + 3u) * 4 + 0);
    march_k[9] = heap_bab(min((p_891), NULL_SLOT)).Load<uint>((p_1956) * 4 + 0);
    march_k[10] = heap_bab(min((p_891), NULL_SLOT)).Load<uint>((p_1956 + 1u) * 4 + 0);
    march_k[11] = heap_bab(min((p_891), NULL_SLOT)).Load<uint>((p_1968) * 4 + 0);
    march_k[12] = heap_bab(min((p_891), NULL_SLOT)).Load<uint>((p_1968 + 1u) * 4 + 0);
    march_k[13] = heap_bab(min((p_891), NULL_SLOT)).Load<uint>((p_1968 + 2u) * 4 + 0);
    march_k[14] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2096) * 4 + 0);
    march_k[15] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2096 + 1u) * 4 + 0);
    march_k[16] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2096 + 2u) * 4 + 0);
    march_k[17] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2096 + 3u) * 4 + 0);
    march_k[18] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2117) * 4 + 0);
    march_k[19] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2117 + 1u) * 4 + 0);
    march_k[20] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((min((p_129 + 1008u), 2147483584u) >> 2u) * 4 + 0);
    march_k[21] = table_lists.Load<uint>((min((((p_108 + 832u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[22] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2261) * 4 + 0);
    march_k[23] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2261 + 1u) * 4 + 0);
    march_k[24] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2261 + 2u) * 4 + 0);
    march_k[25] = table_lists.Load<uint>((min((((p_108 + 768u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[26] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2330) * 4 + 0);
    march_k[27] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2330 + 1u) * 4 + 0);
    march_k[28] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2330 + 2u) * 4 + 0);
    march_k[29] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2330 + 3u) * 4 + 0);
    march_k[30] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2396) * 4 + 0);
    march_k[31] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2396 + 1u) * 4 + 0);
    march_k[32] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2396 + 2u) * 4 + 0);
    march_k[33] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2413) * 4 + 0);
    march_k[34] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2413 + 1u) * 4 + 0);
    march_k[35] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2413 + 2u) * 4 + 0);
    march_k[36] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2463) * 4 + 0);
    march_k[37] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2463 + 1u) * 4 + 0);
    march_k[38] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2463 + 2u) * 4 + 0);
    march_k[39] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2502) * 4 + 0);
    march_k[40] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2502 + 1u) * 4 + 0);
    march_k[41] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2502 + 2u) * 4 + 0);
    march_k[42] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2502 + 3u) * 4 + 0);
    march_k[43] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2523) * 4 + 0);
    march_k[44] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2523 + 1u) * 4 + 0);
    march_k[45] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2523 + 2u) * 4 + 0);
    march_k[46] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2523 + 3u) * 4 + 0);
    march_k[47] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2544) * 4 + 0);
    march_k[48] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2544 + 1u) * 4 + 0);
    march_k[49] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2544 + 2u) * 4 + 0);
    march_k[50] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2544 + 3u) * 4 + 0);
    march_k[51] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2565) * 4 + 0);
    march_k[52] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2565 + 2u) * 4 + 0);
    march_k[53] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2565 + 3u) * 4 + 0);
    march_k[54] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2582) * 4 + 0);
    march_k[55] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2582 + 1u) * 4 + 0);
    march_k[56] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2582 + 2u) * 4 + 0);
    march_k[57] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2582 + 3u) * 4 + 0);
    march_k[58] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2603) * 4 + 0);
    march_k[59] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2603 + 1u) * 4 + 0);
    march_k[60] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2603 + 2u) * 4 + 0);
    march_k[61] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2603 + 3u) * 4 + 0);
    march_k[62] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2702) * 4 + 0);
    march_k[63] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2702 + 1u) * 4 + 0);
    march_k[64] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2702 + 2u) * 4 + 0);
    march_k[65] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2702 + 3u) * 4 + 0);
    march_k[66] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2723) * 4 + 0);
    march_k[67] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2723 + 1u) * 4 + 0);
    march_k[68] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2723 + 2u) * 4 + 0);
    march_k[69] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2723 + 3u) * 4 + 0);
    march_k[70] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2744) * 4 + 0);
    march_k[71] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2744 + 1u) * 4 + 0);
    march_k[72] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2744 + 2u) * 4 + 0);
    march_k[73] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2744 + 3u) * 4 + 0);
    march_k[74] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2765) * 4 + 0);
    march_k[75] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2765 + 2u) * 4 + 0);
    march_k[76] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2765 + 3u) * 4 + 0);
    march_k[77] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2782) * 4 + 0);
    march_k[78] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2782 + 1u) * 4 + 0);
    march_k[79] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2782 + 2u) * 4 + 0);
    march_k[80] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2782 + 3u) * 4 + 0);
    march_k[81] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2803) * 4 + 0);
    march_k[82] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2803 + 1u) * 4 + 0);
    march_k[83] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2803 + 2u) * 4 + 0);
    march_k[84] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2803 + 3u) * 4 + 0);
    march_k[85] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2906) * 4 + 0);
    march_k[86] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2906 + 1u) * 4 + 0);
    march_k[87] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2906 + 2u) * 4 + 0);
    march_k[88] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2906 + 3u) * 4 + 0);
    march_k[89] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2926) * 4 + 0);
    march_k[90] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2926 + 1u) * 4 + 0);
    march_k[91] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2926 + 2u) * 4 + 0);
    march_k[92] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2926 + 3u) * 4 + 0);
    march_k[93] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2947) * 4 + 0);
    march_k[94] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2947 + 1u) * 4 + 0);
    march_k[95] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2947 + 2u) * 4 + 0);
    march_k[96] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2947 + 3u) * 4 + 0);
    march_k[97] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2967) * 4 + 0);
    march_k[98] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2967 + 2u) * 4 + 0);
    march_k[99] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2967 + 3u) * 4 + 0);
    march_k[100] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2984) * 4 + 0);
    march_k[101] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2984 + 1u) * 4 + 0);
    march_k[102] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2984 + 2u) * 4 + 0);
    march_k[103] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_2984 + 3u) * 4 + 0);
    march_k[104] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3005) * 4 + 0);
    march_k[105] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3005 + 1u) * 4 + 0);
    march_k[106] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3005 + 2u) * 4 + 0);
    march_k[107] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3005 + 3u) * 4 + 0);
    march_k[108] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3108) * 4 + 0);
    march_k[109] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3108 + 1u) * 4 + 0);
    march_k[110] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3108 + 2u) * 4 + 0);
    march_k[111] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3108 + 3u) * 4 + 0);
    march_k[112] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3129) * 4 + 0);
    march_k[113] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3129 + 1u) * 4 + 0);
    march_k[114] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3129 + 2u) * 4 + 0);
    march_k[115] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3129 + 3u) * 4 + 0);
    march_k[116] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3150) * 4 + 0);
    march_k[117] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3150 + 1u) * 4 + 0);
    march_k[118] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3150 + 2u) * 4 + 0);
    march_k[119] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3150 + 3u) * 4 + 0);
    march_k[120] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3171) * 4 + 0);
    march_k[121] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3171 + 2u) * 4 + 0);
    march_k[122] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3171 + 3u) * 4 + 0);
    march_k[123] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3188) * 4 + 0);
    march_k[124] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3188 + 1u) * 4 + 0);
    march_k[125] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3188 + 2u) * 4 + 0);
    march_k[126] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3188 + 3u) * 4 + 0);
    march_k[127] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3209) * 4 + 0);
    march_k[128] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3209 + 1u) * 4 + 0);
    march_k[129] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3209 + 2u) * 4 + 0);
    march_k[130] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3209 + 3u) * 4 + 0);
    march_k[131] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3318) * 4 + 0);
    march_k[132] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3318 + 1u) * 4 + 0);
    march_k[133] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3318 + 2u) * 4 + 0);
    march_k[134] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3335) * 4 + 0);
    march_k[135] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3335 + 1u) * 4 + 0);
    march_k[136] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3335 + 2u) * 4 + 0);
    march_k[137] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3352) * 4 + 0);
    march_k[138] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3352 + 1u) * 4 + 0);
    march_k[139] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3352 + 2u) * 4 + 0);
    march_k[140] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3369) * 4 + 0);
    march_k[141] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3369 + 1u) * 4 + 0);
    march_k[142] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3369 + 2u) * 4 + 0);
    march_k[143] = heap_bab(min((p_275), NULL_SLOT)).Load<uint>((min(((p_3489 < p_287) ? 1756u : p_3489), 2147483584u) >> 2u) * 4 + 0);
    march_k[144] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>(((min((p_129 + 1968u), 2147483584u) >> 2u) + 3u) * 4 + 0);
    march_k[145] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3510) * 4 + 0);
    march_k[146] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3510 + 1u) * 4 + 0);
    march_k[147] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3531) * 4 + 0);
    march_k[148] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3531 + 1u) * 4 + 0);
    march_k[149] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3531 + 2u) * 4 + 0);
    march_k[150] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>(((min((p_129 + 2640u), 2147483584u) >> 2u) + 2u) * 4 + 0);
    march_k[151] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3598) * 4 + 0);
    march_k[152] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3598 + 1u) * 4 + 0);
    march_k[153] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3611) * 4 + 0);
    march_k[154] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3611 + 1u) * 4 + 0);
    march_k[155] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>(((min((p_129 + 2672u), 2147483584u) >> 2u) + 3u) * 4 + 0);
    march_k[156] = table_lists.Load<uint>((min((((p_108 + 800u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[157] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((min((p_129 + 2864u), 2147483584u) >> 2u) * 4 + 0);
    march_k[158] = heap_bab(min((p_193), NULL_SLOT)).Load<uint>((min(((p_3638 < p_207) ? 56u : p_3638), 2147483584u) >> 2u) * 4 + 0);
    march_k[159] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3697) * 4 + 0);
    march_k[160] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3697 + 1u) * 4 + 0);
    march_k[161] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3697 + 2u) * 4 + 0);
    march_k[162] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3714) * 4 + 0);
    march_k[163] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3714 + 1u) * 4 + 0);
    march_k[164] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3727) * 4 + 0);
    march_k[165] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3727 + 1u) * 4 + 0);
    march_k[166] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3727 + 2u) * 4 + 0);
    march_k[167] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3744) * 4 + 0);
    march_k[168] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3744 + 1u) * 4 + 0);
    march_k[169] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3744 + 2u) * 4 + 0);
    march_k[170] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3851) * 4 + 0);
    march_k[171] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3851 + 1u) * 4 + 0);
    march_k[172] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3851 + 2u) * 4 + 0);
    march_k[173] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3851 + 3u) * 4 + 0);
    march_k[174] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3872) * 4 + 0);
    march_k[175] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3872 + 1u) * 4 + 0);
    march_k[176] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3872 + 2u) * 4 + 0);
    march_k[177] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_3872 + 3u) * 4 + 0);
    march_k[178] = table_lists.Load<uint>((min((((p_108 + 1856u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[179] = table_lists.Load<uint>((min((((p_108 + 160u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[180] = table_lists.Load<uint>((min((((p_108 + 1376u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[181] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_5000 + 2u) * 4 + 0);
    march_k[182] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_5000 + 3u) * 4 + 0);
    march_k[183] = table_lists.Load<uint>((min((((p_107 + 608u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[184] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5276) * 4 + 0);
    march_k[185] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5276 + 1u) * 4 + 0);
    march_k[186] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5276 + 2u) * 4 + 0);
    march_k[187] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5276 + 3u) * 4 + 0);
    march_k[188] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5296) * 4 + 0);
    march_k[189] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5296 + 1u) * 4 + 0);
    march_k[190] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5296 + 2u) * 4 + 0);
    march_k[191] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5296 + 3u) * 4 + 0);
    march_k[192] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5317) * 4 + 0);
    march_k[193] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5317 + 1u) * 4 + 0);
    march_k[194] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5317 + 2u) * 4 + 0);
    march_k[195] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5317 + 3u) * 4 + 0);
    march_k[196] = table_lists.Load<uint>((min((((p_108 + 2048u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[197] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_5432 + 1u) * 4 + 0);
    march_k[198] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_5432 + 2u) * 4 + 0);
    march_k[199] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_5446 + 2u) * 4 + 0);
    march_k[200] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_5446 + 3u) * 4 + 0);
    march_k[201] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>(((min((p_5271 + 48u), 2147483584u) >> 2u) + 3u) * 4 + 0);
    march_k[202] = table_lists.Load<uint>((min(((p_107 >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[203] = view_shifts.Load<uint>((min((min(p_5509, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[204] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>(((min((p_5271 + 448u), 2147483584u) >> 2u) + 1u) * 4 + 0);
    march_k[205] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>(((min((p_5271 + 368u), 2147483584u) >> 2u) + 2u) * 4 + 0);
    march_k[206] = heap_bab(min((p_5512), NULL_SLOT)).Load<uint>((min(((p_5534 < p_5524) ? 276u : p_5534), 2147483584u) >> 2u) * 4 + 0);
    march_k[207] = heap_bab(min((p_5512), NULL_SLOT)).Load<uint>((min(((p_5525 < p_5524) ? 272u : p_5525), 2147483584u) >> 2u) * 4 + 0);
    march_k[208] = heap_bab(min((p_5512), NULL_SLOT)).Load<uint>((min(((p_5543 < p_5524) ? 280u : p_5543), 2147483584u) >> 2u) * 4 + 0);
    march_k[209] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5587) * 4 + 0);
    march_k[210] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5587 + 1u) * 4 + 0);
    march_k[211] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5587 + 2u) * 4 + 0);
    march_k[212] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5603) * 4 + 0);
    march_k[213] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5603 + 1u) * 4 + 0);
    march_k[214] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5603 + 2u) * 4 + 0);
    march_k[215] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5619) * 4 + 0);
    march_k[216] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5619 + 1u) * 4 + 0);
    march_k[217] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5619 + 2u) * 4 + 0);
    march_k[218] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5666) * 4 + 0);
    march_k[219] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5666 + 1u) * 4 + 0);
    march_k[220] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5666 + 2u) * 4 + 0);
    march_k[221] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5682) * 4 + 0);
    march_k[222] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5682 + 1u) * 4 + 0);
    march_k[223] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5682 + 2u) * 4 + 0);
    march_k[224] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5698) * 4 + 0);
    march_k[225] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5698 + 1u) * 4 + 0);
    march_k[226] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5698 + 2u) * 4 + 0);
    march_k[227] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5714) * 4 + 0);
    march_k[228] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5714 + 1u) * 4 + 0);
    march_k[229] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5714 + 2u) * 4 + 0);
    march_k[230] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5731) * 4 + 0);
    march_k[231] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5731 + 1u) * 4 + 0);
    march_k[232] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5731 + 2u) * 4 + 0);
    march_k[233] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5750) * 4 + 0);
    march_k[234] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5750 + 1u) * 4 + 0);
    march_k[235] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5750 + 2u) * 4 + 0);
    march_k[236] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5767) * 4 + 0);
    march_k[237] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5767 + 1u) * 4 + 0);
    march_k[238] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5767 + 2u) * 4 + 0);
    march_k[239] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5783) * 4 + 0);
    march_k[240] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5783 + 1u) * 4 + 0);
    march_k[241] = heap_bab(min((p_5269), NULL_SLOT)).Load<uint>((p_5783 + 2u) * 4 + 0);
    march_k[242] = heap_bab(min((p_275), NULL_SLOT)).Load<uint>((min(((p_5856 < p_287) ? 1324u : p_5856), 2147483584u) >> 2u) * 4 + 0);
    march_k[243] = heap_bab(min((p_275), NULL_SLOT)).Load<uint>((min(((p_6130 < p_287) ? 1324u : p_6130), 2147483584u) >> 2u) * 4 + 0);
    march_k[244] = heap_bab(min((p_275), NULL_SLOT)).Load<uint>((min(((p_6330 < p_287) ? 1324u : p_6330), 2147483584u) >> 2u) * 4 + 0);
    march_k[245] = table_lists.Load<uint>((min((((p_108 + 1600u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[246] = table_lists.Load<uint>((min((((p_108 + 1344u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[247] = table_lists.Load<uint>((min((((p_108 + 640u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[248] = heap_bab(min((p_275), NULL_SLOT)).Load<uint>((min(((p_6679 < p_287) ? 1324u : p_6679), 2147483584u) >> 2u) * 4 + 0);
    march_k[249] = table_lists.Load<uint>((min((((p_108 + 2144u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[250] = heap_bab(min((p_737), NULL_SLOT)).Load<uint>((min(((p_7021 < p_749) ? 1024u : p_7021), 2147483584u) >> 2u) * 4 + 0);
    march_k[251] = table_lists.Load<uint>((min((((p_108 + 192u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[252] = view_shifts.Load<uint>((min((min(p_7047, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[253] = heap_bab(min((p_7050), NULL_SLOT)).Load<uint>((min(((p_7063 < p_7062) ? 8u : p_7063), 2147483584u) >> 2u) * 4 + 0);
    march_k[254] = heap_bab(min((p_737), NULL_SLOT)).Load<uint>((min(((p_7088 < p_749) ? 2004u : p_7088), 2147483584u) >> 2u) * 4 + 0);
    march_k[255] = heap_bab(min((p_737), NULL_SLOT)).Load<uint>((min(((p_7071 < p_749) ? 1996u : p_7071), 2147483584u) >> 2u) * 4 + 0);
    march_k[256] = heap_bab(min((p_737), NULL_SLOT)).Load<uint>((min(((p_7080 < p_749) ? 2000u : p_7080), 2147483584u) >> 2u) * 4 + 0);
    march_k[257] = table_lists.Load<uint>((min((((p_108 + 992u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[258] = table_lists.Load<uint>((min((((p_108 + 1152u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[259] = table_lists.Load<uint>((min((((p_108 + 352u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[260] = view_shifts.Load<uint>((min((min(p_7147, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[261] = heap_bab(min((p_7150), NULL_SLOT)).Load<uint>((min(((p_7163 < p_7162) ? 144u : p_7163), 2147483584u) >> 2u) * 4 + 0);
    march_k[262] = heap_bab(min((p_7150), NULL_SLOT)).Load<uint>((min(((p_7171 < p_7162) ? 148u : p_7171), 2147483584u) >> 2u) * 4 + 0);
    march_k[263] = heap_bab(min((p_7150), NULL_SLOT)).Load<uint>((min(((p_7180 < p_7162) ? 152u : p_7180), 2147483584u) >> 2u) * 4 + 0);
    march_k[264] = heap_bab(min((p_7150), NULL_SLOT)).Load<uint>((min(((p_7189 < p_7162) ? 156u : p_7189), 2147483584u) >> 2u) * 4 + 0);
    march_k[265] = table_lists.Load<uint>((min((((p_108 + 2848u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[266] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_7219) * 4 + 0);
    march_k[267] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_7219 + 1u) * 4 + 0);
    march_k[268] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_7219 + 2u) * 4 + 0);
    march_k[269] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_7219 + 3u) * 4 + 0);
    march_k[270] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>(((min((p_129 + 2144u), 2147483584u) >> 2u) + 3u) * 4 + 0);
    march_k[271] = view_shifts.Load<uint>((min((min(p_7253, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[272] = heap_bab(min((p_7256), NULL_SLOT)).Load<uint>((min(((p_7278 < p_7268) ? 332u : p_7278), 2147483584u) >> 2u) * 4 + 0);
    march_k[273] = heap_bab(min((p_7256), NULL_SLOT)).Load<uint>((min(((p_7287 < p_7268) ? 336u : p_7287), 2147483584u) >> 2u) * 4 + 0);
    march_k[274] = heap_bab(min((p_7256), NULL_SLOT)).Load<uint>((min(((p_7269 < p_7268) ? 328u : p_7269), 2147483584u) >> 2u) * 4 + 0);
    march_k[275] = heap_bab(min((p_7150), NULL_SLOT)).Load<uint>((min(((p_7369 < p_7162) ? 240u : p_7369), 2147483584u) >> 2u) * 4 + 0);
    march_k[276] = heap_bab(min((p_737), NULL_SLOT)).Load<uint>((min(((p_7030 < p_749) ? 1028u : p_7030), 2147483584u) >> 2u) * 4 + 0);
    march_k[277] = heap_bab(min((p_7050), NULL_SLOT)).Load<uint>((min(p_7062, 2147483584u) >> 2u) * 4 + 0);
    march_k[278] = heap_bab(min((p_737), NULL_SLOT)).Load<uint>((min(((p_7443 < p_749) ? 1012u : p_7443), 2147483584u) >> 2u) * 4 + 0);
    march_k[279] = table_lists.Load<uint>((min((((p_108 + 2528u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[280] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>(((min((p_129 + 2576u), 2147483584u) >> 2u) + 2u) * 4 + 0);
    march_k[281] = table_lists.Load<uint>((min((((p_108 + 3104u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[282] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_7660 + 2u) * 4 + 0);
    march_k[283] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_7660 + 3u) * 4 + 0);
    march_k[284] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_7951) * 4 + 0);
    march_k[285] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_7951 + 1u) * 4 + 0);
    march_k[286] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_7951 + 2u) * 4 + 0);
    march_k[287] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((min((p_129 + 3072u), 2147483584u) >> 2u) * 4 + 0);
    march_k[288] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((min((p_129 + 3184u), 2147483584u) >> 2u) * 4 + 0);
    march_k[289] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((min((p_129 + 3296u), 2147483584u) >> 2u) * 4 + 0);
    march_k[290] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((min((p_129 + 3408u), 2147483584u) >> 2u) * 4 + 0);
    march_k[291] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8077) * 4 + 0);
    march_k[292] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8077 + 1u) * 4 + 0);
    march_k[293] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8077 + 2u) * 4 + 0);
    march_k[294] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8095) * 4 + 0);
    march_k[295] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8095 + 1u) * 4 + 0);
    march_k[296] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8095 + 2u) * 4 + 0);
    march_k[297] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8165) * 4 + 0);
    march_k[298] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8165 + 1u) * 4 + 0);
    march_k[299] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8165 + 2u) * 4 + 0);
    march_k[300] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8165 + 3u) * 4 + 0);
    march_k[301] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8185) * 4 + 0);
    march_k[302] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8185 + 1u) * 4 + 0);
    march_k[303] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8185 + 3u) * 4 + 0);
    march_k[304] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8201) * 4 + 0);
    march_k[305] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8201 + 1u) * 4 + 0);
    march_k[306] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8201 + 3u) * 4 + 0);
    march_k[307] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8217) * 4 + 0);
    march_k[308] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8217 + 2u) * 4 + 0);
    march_k[309] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8217 + 3u) * 4 + 0);
    march_k[310] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8233) * 4 + 0);
    march_k[311] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8233 + 1u) * 4 + 0);
    march_k[312] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8233 + 3u) * 4 + 0);
    march_k[313] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8249) * 4 + 0);
    march_k[314] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8249 + 1u) * 4 + 0);
    march_k[315] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8249 + 3u) * 4 + 0);
    march_k[316] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8351) * 4 + 0);
    march_k[317] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8351 + 1u) * 4 + 0);
    march_k[318] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8351 + 2u) * 4 + 0);
    march_k[319] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8351 + 3u) * 4 + 0);
    march_k[320] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8371) * 4 + 0);
    march_k[321] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8371 + 1u) * 4 + 0);
    march_k[322] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8371 + 3u) * 4 + 0);
    march_k[323] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8387) * 4 + 0);
    march_k[324] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8387 + 1u) * 4 + 0);
    march_k[325] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8387 + 3u) * 4 + 0);
    march_k[326] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8403) * 4 + 0);
    march_k[327] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8403 + 2u) * 4 + 0);
    march_k[328] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8403 + 3u) * 4 + 0);
    march_k[329] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8419) * 4 + 0);
    march_k[330] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8419 + 1u) * 4 + 0);
    march_k[331] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8419 + 3u) * 4 + 0);
    march_k[332] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8435) * 4 + 0);
    march_k[333] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8435 + 1u) * 4 + 0);
    march_k[334] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8435 + 3u) * 4 + 0);
    march_k[335] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8541) * 4 + 0);
    march_k[336] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8541 + 1u) * 4 + 0);
    march_k[337] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8541 + 2u) * 4 + 0);
    march_k[338] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8541 + 3u) * 4 + 0);
    march_k[339] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8561) * 4 + 0);
    march_k[340] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8561 + 1u) * 4 + 0);
    march_k[341] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8561 + 3u) * 4 + 0);
    march_k[342] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8577) * 4 + 0);
    march_k[343] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8577 + 1u) * 4 + 0);
    march_k[344] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8577 + 3u) * 4 + 0);
    march_k[345] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8593) * 4 + 0);
    march_k[346] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8593 + 2u) * 4 + 0);
    march_k[347] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8593 + 3u) * 4 + 0);
    march_k[348] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8609) * 4 + 0);
    march_k[349] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8609 + 1u) * 4 + 0);
    march_k[350] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8609 + 3u) * 4 + 0);
    march_k[351] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8625) * 4 + 0);
    march_k[352] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8625 + 1u) * 4 + 0);
    march_k[353] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8625 + 3u) * 4 + 0);
    march_k[354] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8731) * 4 + 0);
    march_k[355] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8731 + 1u) * 4 + 0);
    march_k[356] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8731 + 2u) * 4 + 0);
    march_k[357] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8731 + 3u) * 4 + 0);
    march_k[358] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8751) * 4 + 0);
    march_k[359] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8751 + 1u) * 4 + 0);
    march_k[360] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8751 + 3u) * 4 + 0);
    march_k[361] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8767) * 4 + 0);
    march_k[362] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8767 + 1u) * 4 + 0);
    march_k[363] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8767 + 3u) * 4 + 0);
    march_k[364] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8783) * 4 + 0);
    march_k[365] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8783 + 2u) * 4 + 0);
    march_k[366] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8783 + 3u) * 4 + 0);
    march_k[367] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8799) * 4 + 0);
    march_k[368] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8799 + 1u) * 4 + 0);
    march_k[369] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8799 + 3u) * 4 + 0);
    march_k[370] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8815) * 4 + 0);
    march_k[371] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8815 + 1u) * 4 + 0);
    march_k[372] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8815 + 3u) * 4 + 0);
    march_k[373] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8922) * 4 + 0);
    march_k[374] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8922 + 1u) * 4 + 0);
    march_k[375] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_8922 + 2u) * 4 + 0);
    march_k[376] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9084) * 4 + 0);
    march_k[377] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9084 + 1u) * 4 + 0);
    march_k[378] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9084 + 2u) * 4 + 0);
    march_k[379] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9101) * 4 + 0);
    march_k[380] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9101 + 1u) * 4 + 0);
    march_k[381] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9101 + 2u) * 4 + 0);
    march_k[382] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9241) * 4 + 0);
    march_k[383] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9241 + 1u) * 4 + 0);
    march_k[384] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9241 + 2u) * 4 + 0);
    march_k[385] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9268) * 4 + 0);
    march_k[386] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9268 + 1u) * 4 + 0);
    march_k[387] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9268 + 2u) * 4 + 0);
    march_k[388] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9268 + 3u) * 4 + 0);
    march_k[389] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9289) * 4 + 0);
    march_k[390] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9289 + 1u) * 4 + 0);
    march_k[391] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9289 + 2u) * 4 + 0);
    march_k[392] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9289 + 3u) * 4 + 0);
    march_k[393] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>(((min((p_129 + 2208u), 2147483584u) >> 2u) + 2u) * 4 + 0);
    march_k[394] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9313) * 4 + 0);
    march_k[395] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9313 + 1u) * 4 + 0);
    march_k[396] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9313 + 2u) * 4 + 0);
    march_k[397] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9313 + 3u) * 4 + 0);
    march_k[398] = table_lists.Load<uint>((min((((p_108 + 2112u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[399] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9366 + 1u) * 4 + 0);
    march_k[400] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9366 + 2u) * 4 + 0);
    march_k[401] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9366 + 3u) * 4 + 0);
    march_k[402] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9385 + 1u) * 4 + 0);
    march_k[403] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9385 + 2u) * 4 + 0);
    march_k[404] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9385 + 3u) * 4 + 0);
    march_k[405] = heap_bab(min((p_275), NULL_SLOT)).Load<uint>((min(((p_9521 < p_287) ? 1224u : p_9521), 2147483584u) >> 2u) * 4 + 0);
    march_k[406] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9936) * 4 + 0);
    march_k[407] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9936 + 1u) * 4 + 0);
    march_k[408] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9936 + 2u) * 4 + 0);
    march_k[409] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9936 + 3u) * 4 + 0);
    march_k[410] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9957) * 4 + 0);
    march_k[411] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9957 + 1u) * 4 + 0);
    march_k[412] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9957 + 2u) * 4 + 0);
    march_k[413] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((p_9957 + 3u) * 4 + 0);
    march_k[414] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>(((min((p_129 + 2496u), 2147483584u) >> 2u) + 2u) * 4 + 0);
    march_k[415] = heap_bab(min((p_127), NULL_SLOT)).Load<uint>((min((p_129 + 2512u), 2147483584u) >> 2u) * 4 + 0);
    march_k[416] = table_lists.Load<uint>((min((((p_108 + 1120u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[417] = table_lists.Load<uint>((min((((p_108 + 1696u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[418] = heap_bab(min((p_737), NULL_SLOT)).Load<uint>((min(((p_10188 < p_749) ? 592u : p_10188), 2147483584u) >> 2u) * 4 + 0);
    march_k[419] = heap_bab(min((p_737), NULL_SLOT)).Load<uint>((min(((p_10197 < p_749) ? 596u : p_10197), 2147483584u) >> 2u) * 4 + 0);
    march_k[420] = heap_bab(min((p_737), NULL_SLOT)).Load<uint>((min(((p_10179 < p_749) ? 576u : p_10179), 2147483584u) >> 2u) * 4 + 0);
    march_k[421] = table_lists.Load<uint>((min((((p_107 + 384u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[422] = table_lists.Load<uint>((min((((p_107 + 352u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    GroupMemoryBarrierWithGroupSync();

    uint4 _91 = ud[1u];
    uint _107 = _91.y;
    uint _108 = _91.x;
    uint _122 = asuint(asfloat(table_lists.Load<uint>((min((((_108 + 3232u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _126 = (_122 >> 31u) != 0u;
    uint _127 = min(_126 ? HEAP_VIEW_SLOT : _122, NULL_SLOT);
    uint _129 = _126 ? (_122 << 4u) : 0u;
    uint _135 = min((_129 + 432u), 2147483584u) >> 2u;
    float2 _144 = asfloat(uint2(heap_bab(min((_127), NULL_SLOT)).Load<uint>((_135) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_135 + 1u) * 4 + 0)));
    uint _150 = min((_129 + 2400u), 2147483584u) >> 2u;
    float4 _163 = asfloat(uint4(heap_bab(min((_127), NULL_SLOT)).Load<uint>((_150) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_150 + 1u) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_150 + 2u) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_150 + 3u) * 4 + 0)));
    uint _165 = asuint(_163.w);
    uint _169 = min((_129 + 2416u), 2147483584u) >> 2u;
    float2 _176 = asfloat(uint2(heap_bab(min((_127), NULL_SLOT)).Load<uint>((_169) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_169 + 1u) * 4 + 0)));
    uint _190 = asuint(asfloat(table_lists.Load<uint>((min((((_107 + 64u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _192 = (_190 >> 31u) != 0u;
    uint _193 = min(_192 ? HEAP_VIEW_SLOT : _190, NULL_SLOT);
    uint _207 = _192 ? (_190 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(_190, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint _208 = 40u + _207;
    uint _217 = 44u + _207;
    uint _226 = 48u + _207;
    uint _235 = 52u + _207;
    float _243 = asfloat(heap_bab(min((_193), NULL_SLOT)).Load<uint>((min(((_235 < _207) ? 52u : _235), 2147483584u) >> 2u) * 4 + 0));
    uint _245 = 68u + _207;
    uint _254 = 72u + _207;
    uint _272 = asuint(asfloat(table_lists.Load<uint>((min((((_108 + 288u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _274 = (_272 >> 31u) != 0u;
    uint _275 = min(_274 ? HEAP_VIEW_SLOT : _272, NULL_SLOT);
    uint _287 = _274 ? (_272 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(_272, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint _288 = 900u + _287;
    uint _298 = 904u + _287;
    uint _308 = 16u + _207;
    uint _317 = 20u + _207;
    uint _326 = 24u + _207;
    uint _335 = 28u + _207;
    uint _344 = 32u + _207;
    uint _353 = 36u + _207;
    uint _364 = asuint(asfloat(heap_bab(min((_275), NULL_SLOT)).Load<uint>((min(((_288 < _287) ? 900u : _288), 2147483584u) >> 2u) * 4 + 0))) + 4294967295u;
    uint _367 = asuint(asfloat(heap_bab(min((_275), NULL_SLOT)).Load<uint>((min(((_298 < _287) ? 904u : _298), 2147483584u) >> 2u) * 4 + 0))) + 4294967295u;
    uint _385 = (asuint(heap_buf(min((asuint(asfloat(table_lists.Load<uint>((min((((_107 + 32u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).Load(min((((asuint(_176.x) * asuint(_176.y)) * 3u) + (gl_WorkGroupID.x + _91.w)), 134217727u)).x));
    uint _393 = (((_385 >> 8u) & 255u) << 2u) + gl_LocalInvocationID.y;
    uint _394 = ((_385 << 3u) & 2040u) + gl_LocalInvocationID.x;
    uint _395 = _393 << 1u;
    uint _405 = asuint(asfloat(table_lists.Load<uint>((min((((_107 + 160u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    float4 _409 = heap_tex2d(min((_405), NULL_SLOT)).Load(int3(uint2(_394, _393), 0u));
    float _412 = _409.y;
    uint _413 = asuint(_412);
    uint _414 = _394 << 1u;
    uint _428 = uint((2863311531ull * uint64_t(_394)) >> 32ull) >> 1u;
    uint _429 = uint((2863311531ull * uint64_t(_393)) >> 32ull) >> 1u;
    uint _431 = (_428 << 1u) + _428;
    uint _433 = (_429 << 1u) + _429;
    uint _434 = 1u + _431;
    float4 _435 = heap_tex2d(min((_405), NULL_SLOT)).Load(int3(uint2(_431, _433), 0u));
    float _437 = _435.y;
    uint _439 = 2u + _431;
    uint _440 = 1u + _433;
    uint _441 = 2u + _433;
    float4 _442 = heap_tex2d(min((_405), NULL_SLOT)).Load(int3(uint2(_434, _433), 0u));
    float _444 = _442.y;
    uint _445 = asuint(_444);
    float4 _446 = heap_tex2d(min((_405), NULL_SLOT)).Load(int3(uint2(_439, _433), 0u));
    float _448 = _446.y;
    uint _449 = asuint(_448);
    float4 _450 = heap_tex2d(min((_405), NULL_SLOT)).Load(int3(uint2(_431, _440), 0u));
    float _452 = _450.y;
    uint _453 = asuint(_452);
    float4 _454 = heap_tex2d(min((_405), NULL_SLOT)).Load(int3(uint2(_434, _440), 0u));
    float _456 = _454.y;
    uint _457 = asuint(_456);
    uint _458 = uint(_409.x);
    bool _460 = 2u == _458;
    bool _461 = 3u == _458;
    uint _465 = (_461 || _460) ? (1u | _395) : _395;
    float4 _466 = heap_tex2d(min((_405), NULL_SLOT)).Load(int3(uint2(_431, _441), 0u));
    float _468 = _466.y;
    uint _469 = asuint(_468);
    float4 _470 = heap_tex2d(min((_405), NULL_SLOT)).Load(int3(uint2(_439, _440), 0u));
    float _472 = _470.y;
    uint _473 = asuint(_472);
    float4 _474 = heap_tex2d(min((_405), NULL_SLOT)).Load(int3(uint2(_434, _441), 0u));
    float _476 = _474.y;
    uint _477 = asuint(_476);
    uint _478 = _461 ? _414 : ((_460 || (1u == _458)) ? (1u | _414) : _414);
    float4 _480 = heap_tex2d(min((_405), NULL_SLOT)).Load(int3(uint2(_439, _441), 0u));
    float _482 = _480.y;
    uint _483 = asuint(_482);
    float _489 = ((asuint(_437) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _437);
    uint _490 = asuint(_489);
    precise float _492 = 0.5f + float(_465);
    float _500 = (((_490 | _445) & 2147483647u) == 0u) ? asfloat(_490 & _445) : max(_489, _444);
    uint _502 = asuint(_500);
    float _508 = (((_502 | _449) & 2147483647u) == 0u) ? asfloat(_502 & _449) : max(_500, _448);
    uint _509 = asuint(_508);
    precise float _510 = 0.5f + float(_478);
    precise float _511 = _144.y * _492;
    float _518 = (((_509 | _453) & 2147483647u) == 0u) ? asfloat(_509 & _453) : max(_508, _452);
    uint _520 = asuint(_518);
    float _526 = (((_520 | _457) & 2147483647u) == 0u) ? asfloat(_520 & _457) : max(_518, _456);
    uint _527 = asuint(_526);
    precise float _528 = _144.x * _510;
    precise float _529 = asfloat(heap_bab(min((_193), NULL_SLOT)).Load<uint>((min(((_254 < _207) ? 72u : _254), 2147483584u) >> 2u) * 4 + 0)) * _511;
    precise float _530 = asfloat(heap_bab(min((_193), NULL_SLOT)).Load<uint>((min(((_245 < _207) ? 68u : _245), 2147483584u) >> 2u) * 4 + 0)) * _528;
    uint _531 = uint(_529);
    float _532 = mad(_528, 2.0f, -1.0f);
    uint _535 = uint(_530);
    uint _536 = _531 >> 4u;
    float _565 = (((_527 | _473) & 2147483647u) == 0u) ? asfloat(_527 & _473) : max(_526, _472);
    uint _567 = asuint(_565);
    float _573 = (((_567 | _469) & 2147483647u) == 0u) ? asfloat(_567 & _469) : max(_565, _468);
    uint _574 = asuint(_573);
    float _575 = mad(_511, -2.0f, 1.0f);
    float _584 = (((_574 | _477) & 2147483647u) == 0u) ? asfloat(_574 & _477) : max(_573, _476);
    uint _586 = asuint(_584);
    bool _598 = _412 == ((((_586 | _483) & 2147483647u) == 0u) ? asfloat(_586 & _483) : max(_584, _482));
    float _599 = mad(asfloat(heap_bab(min((_193), NULL_SLOT)).Load<uint>((min(((_308 < _207) ? 16u : _308), 2147483584u) >> 2u) * 4 + 0)), _532, mad(_575, asfloat(heap_bab(min((_193), NULL_SLOT)).Load<uint>((min(((_317 < _207) ? 20u : _317), 2147483584u) >> 2u) * 4 + 0)), asfloat(heap_bab(min((_193), NULL_SLOT)).Load<uint>((min(((_326 < _207) ? 24u : _326), 2147483584u) >> 2u) * 4 + 0))));
    float _600 = mad(asfloat(heap_bab(min((_193), NULL_SLOT)).Load<uint>((min(((_335 < _207) ? 28u : _335), 2147483584u) >> 2u) * 4 + 0)), _532, mad(_575, asfloat(heap_bab(min((_193), NULL_SLOT)).Load<uint>((min(((_344 < _207) ? 32u : _344), 2147483584u) >> 2u) * 4 + 0)), asfloat(heap_bab(min((_193), NULL_SLOT)).Load<uint>((min(((_353 < _207) ? 36u : _353), 2147483584u) >> 2u) * 4 + 0))));
    float _601 = mad(asfloat(heap_bab(min((_193), NULL_SLOT)).Load<uint>((min(((_208 < _207) ? 40u : _208), 2147483584u) >> 2u) * 4 + 0)), _532, mad(_575, asfloat(heap_bab(min((_193), NULL_SLOT)).Load<uint>((min(((_217 < _207) ? 44u : _217), 2147483584u) >> 2u) * 4 + 0)), asfloat(heap_bab(min((_193), NULL_SLOT)).Load<uint>((min(((_226 < _207) ? 48u : _226), 2147483584u) >> 2u) * 4 + 0))));
    uint _681;
    if (0u != (heap_tex2du(min((asuint(asfloat(table_lists.Load<uint>((min((((_108 + 2272u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).Load(int3(uint2((_364 < _535) ? _364 : _535, (_367 < _536) ? _367 : _536), 0u)).x & (1u << ((15u & _531) & 31u))))
    {
        float4 _620 = heap_tex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_107 + 128u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).GatherRed(samp0, float2(_528, _511));
        float _621 = _620.x;
        float _623 = _620.y;
        float _625 = _620.z;
        float _627 = _620.w;
        uint _630 = asuint(_621) | asuint(_623);
        float _634 = ((_630 & 2147483647u) == 0u) ? asfloat(_630) : min(_621, _623);
        uint _637 = asuint(_634) | asuint(_625);
        float _641 = ((_637 & 2147483647u) == 0u) ? asfloat(_637) : min(_634, _625);
        uint _644 = asuint(_641) | asuint(_627);
        float _648 = ((_644 & 2147483647u) == 0u) ? asfloat(_644) : min(_641, _627);
        uint _11776;
        if (0.0f < _648)
        {
            uint _650 = 8u + _207;
            float _657 = asfloat(heap_bab(min((_193), NULL_SLOT)).Load<uint>((min(((_650 < _207) ? 8u : _650), 2147483584u) >> 2u) * 4 + 0));
            uint _658 = 12u + _207;
            precise float _667 = asfloat(heap_bab(min((_193), NULL_SLOT)).Load<uint>((min(((_658 < _207) ? 12u : _658), 2147483584u) >> 2u) * 4 + 0)) + 1.0f;
            precise float _668 = _667 - _648;
            precise float _669 = 1.0f / _668;
            precise float _670 = _657 * _669;
            float _674 = ((_657 == 0.0f) || (_669 == 0.0f)) ? 0.0f : _670;
            _11776 = asuint(((asuint(_674) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _674));
        }
        else
        {
            _11776 = 0u;
        }
        _681 = _11776;
    }
    else
    {
        _681 = 0u;
    }
    precise float _682 = _600 * _600;
    float _684 = mad(_601, _601, mad(_599, _599, _682));
    precise float _685 = 4.0f * _684;
    float _688 = (_684 == 0.0f) ? 0.0f : _685;
    uint _699 = asuint(asfloat(table_lists.Load<uint>((min((((_107 + 640u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _701 = (_699 >> 31u) != 0u;
    uint _702 = min(_701 ? HEAP_VIEW_SLOT : _699, NULL_SLOT);
    uint _704 = _701 ? (_699 << 4u) : 0u;
    uint _710 = min((_704 + 192u), 2147483584u) >> 2u;
    float3 _721 = asfloat(uint3(heap_bab(min((_702), NULL_SLOT)).Load<uint>((_710) * 4 + 0), heap_bab(min((_702), NULL_SLOT)).Load<uint>((_710 + 1u) * 4 + 0), heap_bab(min((_702), NULL_SLOT)).Load<uint>((_710 + 2u) * 4 + 0)));
    float _722 = _721.x;
    float _723 = _721.y;
    float _724 = _721.z;
    uint _734 = asuint(asfloat(table_lists.Load<uint>((min((((_108 + 256u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _736 = (_734 >> 31u) != 0u;
    uint _737 = min(_736 ? HEAP_VIEW_SLOT : _734, NULL_SLOT);
    uint _749 = _736 ? (_734 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(_734, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint _750 = 600u + _749;
    float _758 = asfloat(heap_bab(min((_737), NULL_SLOT)).Load<uint>((min(((_750 < _749) ? 600u : _750), 2147483584u) >> 2u) * 4 + 0));
    uint _759 = 604u + _749;
    float _767 = asfloat(heap_bab(min((_737), NULL_SLOT)).Load<uint>((min(((_759 < _749) ? 604u : _759), 2147483584u) >> 2u) * 4 + 0));
    uint _771 = min((_129 + 992u), 2147483584u) >> 2u;
    float3 _781 = asfloat(uint3(heap_bab(min((_127), NULL_SLOT)).Load<uint>((_771) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_771 + 1u) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_771 + 2u) * 4 + 0)));
    float _782 = _781.x;
    float _784 = _781.z;
    uint _788 = min((_129 + 2320u), 2147483584u) >> 2u;
    float4 _800 = asfloat(uint4(_789, heap_bab(min((_127), NULL_SLOT)).Load<uint>((_788 + 1u) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_788 + 2u) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_788 + 3u) * 4 + 0)));
    uint _802 = asuint(_800.y);
    float _803 = _800.z;
    float _804 = _800.w;
    precise float _805 = 0.0f - _722;
    precise float _807 = (-0.0f) - _723;
    precise float _809 = _807 - _767;
    precise float _810 = (-0.0f) - _722;
    precise float _811 = _810 - _758;
    precise float _812 = (-0.0f) - _724;
    precise float _813 = _803 + _812;
    precise float _814 = _781.y + _803;
    uint _815 = (asuint(_805));
    precise float _816 = _809 * _809;
    precise float _817 = _811 * _811;
    precise float _818 = _813 * _813;
    precise float _819 = _809 * _600;
    bool _821 = _600 == 0.0f;
    precise float _824 = _814 * _814;
    precise float _825 = 0.0f - _723;
    precise float _826 = _816 + _817;
    precise float _827 = 0.0f - _724;
    precise float _829 = _818 + _826;
    precise float _831 = mad(_813, _601, mad(_811, _599, ((_809 == 0.0f) || _821) ? 0.0f : _819)) * 2.0f;
    precise float _832 = _829 - _824;
    precise float _833 = _832 * _688;
    bool _835 = _688 == 0.0f;
    precise float _838 = (-0.0f) - (((_832 == 0.0f) || _835) ? 0.0f : _833);
    float _839 = mad(_831, _831, _838);
    bool _841 = !(0.0f == _684);
    bool _842 = (0.0f > _839) ? false : _841;
    float _845 = _842 ? sqrt(_839) : (-1.0f);
    precise float _846 = _684 + _684;
    precise float _848 = 1.0f / (_842 ? _846 : (-1.0f));
    float _849 = _842 ? _848 : _839;
    precise float _850 = (-0.0f) - _831;
    precise float _851 = _850 - _845;
    float _852 = _842 ? _851 : _809;
    precise float _853 = _845 - _831;
    float _854 = _842 ? _853 : (-1.0f);
    precise float _855 = _852 * _849;
    bool _857 = _849 == 0.0f;
    float _860 = _842 ? (((_852 == 0.0f) || _857) ? 0.0f : _855) : (-1.0f);
    uint _861 = asuint(_860);
    precise float _862 = _854 * _849;
    float _866 = _842 ? (((_854 == 0.0f) || _857) ? 0.0f : _862) : (-1.0f);
    uint _867 = asuint(_866);
    precise float _868 = 0.001000000047497451305389404296875f * _827;
    float _872 = asfloat(_815);
    precise float _873 = 0.001000000047497451305389404296875f * _872;
    precise float _876 = 0.001000000047497451305389404296875f * _825;
    uint _888 = asuint(asfloat(table_lists.Load<uint>((min((((_108 + 3168u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _890 = (_888 >> 31u) != 0u;
    uint _891 = min(_890 ? HEAP_VIEW_SLOT : _888, NULL_SLOT);
    uint _893 = _890 ? (_888 << 4u) : 0u;
    uint _898 = min((_893 + 32u), 2147483584u) >> 2u;
    float4 _911 = asfloat(uint4(heap_bab(min((_891), NULL_SLOT)).Load<uint>((_898) * 4 + 0), heap_bab(min((_891), NULL_SLOT)).Load<uint>((_898 + 1u) * 4 + 0), heap_bab(min((_891), NULL_SLOT)).Load<uint>((_898 + 2u) * 4 + 0), heap_bab(min((_891), NULL_SLOT)).Load<uint>((_898 + 3u) * 4 + 0)));
    float _912 = _911.x;
    precise float _916 = ((_827 == 0.0f) ? 0.0f : _868) - _911.w;
    precise float _917 = ((_872 == 0.0f) ? 0.0f : _873) - _911.y;
    precise float _918 = ((_825 == 0.0f) ? 0.0f : _876) - _911.z;
    precise float _919 = _912 + _916;
    precise float _920 = _917 * _917;
    precise float _921 = _918 * _918;
    precise float _922 = _918 * _600;
    precise float _926 = _919 * _919;
    precise float _927 = _921 + _920;
    precise float _928 = _912 * _912;
    precise float _930 = _926 + _927;
    precise float _932 = mad(_919, _601, mad(_917, _599, ((_918 == 0.0f) || _821) ? 0.0f : _922)) * 2.0f;
    precise float _933 = _930 - _928;
    precise float _934 = _933 * _688;
    precise float _938 = (-0.0f) - (((_933 == 0.0f) || _835) ? 0.0f : _934);
    float _939 = mad(_932, _932, _938);
    bool _941 = (0.0f > _939) ? false : _841;
    float _943 = _941 ? sqrt(_939) : (-1000.0f);
    precise float _946 = 1.0f / (_941 ? _846 : (-1000.0f));
    float _947 = _941 ? _946 : (-1000.0f);
    precise float _948 = (-0.0f) - _932;
    precise float _949 = _948 - _943;
    float _950 = _941 ? _949 : _939;
    precise float _951 = _943 - _932;
    float _952 = _941 ? _951 : (-1000.0f);
    precise float _953 = _952 * _947;
    bool _955 = _947 == 0.0f;
    precise float _959 = _950 * _947;
    precise float _964 = 1000.0f * (_941 ? (((_952 == 0.0f) || _955) ? 0.0f : _953) : (-1000.0f));
    float _966 = _941 ? _964 : (-1000.0f);
    uint _967 = asuint(_966);
    precise float _968 = 1000.0f * (_941 ? (((_950 == 0.0f) || _955) ? 0.0f : _959) : _932);
    float _969 = _941 ? _968 : (-1000.0f);
    uint _970 = asuint(_969);
    bool _974 = (0.0f < _966) ? (!(0.0f < _969)) : true;
    uint _1004;
    uint _1005;
    if (_974)
    {
        _1004 = _967;
        _1005 = _970;
    }
    else
    {
        uint _976 = 56u + _207;
        bool _985 = asfloat(heap_bab(min((_193), NULL_SLOT)).Load<uint>((min(((_976 < _207) ? 56u : _976), 2147483584u) >> 2u) * 4 + 0)) < _412;
        uint _987 = _413 | _970;
        float _991 = ((_987 & 2147483647u) == 0u) ? asfloat(_987) : min(_412, _969);
        uint _994 = asuint(_991) | _967;
        _1004 = asuint(_985 ? (((_994 & 2147483647u) == 0u) ? asfloat(_994) : min(_991, _966)) : _966);
        _1005 = (!_985) ? 1u : (_985 ? 0u : _970);
    }
    bool _1007 = 0u != (_974 ? 1u : _1005);
    float _1016 = _1007 ? ((((_861 | _867) & 2147483647u) == 0u) ? asfloat(_861 & _867) : max(_860, _866)) : asfloat(_1004);
    uint _1017 = asuint(_1016);
    uint _1021 = _413 | _1017;
    uint _1031 = _1007 ? (((0.0f < _860) ? _1007 : ((0.0f < _866) && _1007)) ? asuint(_1007 ? (((_1021 & 2147483647u) == 0u) ? asfloat(_1021) : min(_412, _1016)) : _866) : 0u) : _1017;
    uint _1059 = asuint(asfloat(table_lists.Load<uint>((min((((_108 + 3200u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _1061 = (_1059 >> 31u) != 0u;
    uint _1062 = min(_1061 ? HEAP_VIEW_SLOT : _1059, NULL_SLOT);
    uint _1064 = _1061 ? (_1059 << 4u) : 0u;
    uint _1068 = min(_1064, 2147483584u) >> 2u;
    float4 _1076 = asfloat(uint4(_789, _789, heap_bab(min((_1062), NULL_SLOT)).Load<uint>((_1068 + 2u) * 4 + 0), heap_bab(min((_1062), NULL_SLOT)).Load<uint>((_1068 + 3u) * 4 + 0)));
    float _1077 = _1076.z;
    float _1078 = _1076.w;
    uint _1089 = min((_129 + 2048u), 2147483584u) >> 2u;
    float4 _1100 = asfloat(uint4(_789, heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1089 + 1u) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1089 + 2u) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1089 + 3u) * 4 + 0)));
    float _1101 = _1100.y;
    float _1102 = _1100.z;
    float _1104 = _1100.w;
    precise float _1105 = _1077 * _528;
    bool _1107 = _528 == 0.0f;
    precise float _1110 = _1078 * _511;
    bool _1112 = _511 == 0.0f;
    uint _1117 = asuint(_1102) | _1031;
    float _1121 = ((_1117 & 2147483647u) == 0u) ? asfloat(_1117) : min(_1102, asfloat(_1031));
    uint _1122 = asuint(_1121);
    uint _1123 = uint(((_1077 == 0.0f) || _1107) ? 0.0f : _1105);
    uint _1124 = uint(((_1078 == 0.0f) || _1112) ? 0.0f : _1110);
    float4 _1137 = heap_tex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_107 + 192u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).Load(int3(uint2(_1123, _1124), 0u));
    float _1139 = _1137.x;
    uint _1140 = (uint(int(asfloat(heap_bab(min((_127), NULL_SLOT)).Load<uint>((min((_129 + 1200u), 2147483584u) >> 2u) * 4 + 0)))));
    uint _1152 = ((uint((uint64_t(_1140) | (uint64_t(uint(int(_1140) >> int(31u))) << 32ull)) << 2ull) + 19796u) - 19796u) >> 2u;
    float _1161 = float(int(_78[(_1152 > 74u) ? 74u : _1152]));
    uint _1164 = (_165 >> 9u) & 1u;
    precise float _1166 = 0.25f * _1161;
    precise float _1170 = ((_1161 == 0.0f) ? 0.0f : _1166) + heap_tex2darr(min((asuint(asfloat(table_lists.Load<uint>((min((((_108 + 2400u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).Load(int4(uint3(63u & _478, 63u & _465, 0u), 0u)).x;
    float _1171 = frac(_1170);
    float _1173 = (_1171 >= 1.0f) ? 0.999999940395355224609375f : _1171;
    uint _1193;
    uint _1194;
    if ((_165 & 512u) == 0u)
    {
        _1193 = 4294967295u;
        _1194 = _1164;
    }
    else
    {
        uint _1189 = asuint(heap_tex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_107 + 256u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).Load(int3(uint2(_394, _393), 0u)).x);
        _1193 = _1189;
        _1194 = _1164 & uint(4294967295u != _1189);
    }
    float _1195 = asfloat(_681);
    bool _1196 = _1195 <= _1121;
    uint _1200 = min((_129 + 1040u), 2147483584u) >> 2u;
    float4 _1208 = asfloat(uint4(_789, _789, heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1200 + 2u) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1200 + 3u) * 4 + 0)));
    float _1209 = _1208.z;
    float _1210 = _1208.w;
    bool _1211 = _1209 < 1.0f;
    uint _10299;
    uint _10300;
    uint _10301;
    uint _10302;
    uint _10303;
    uint _10304;
    uint _10305;
    uint _10306;
    uint _10307;
    uint _10308;
    uint _10309;
    uint _10310;
    uint _10311;
    uint _10312;
    uint _10313;
    uint _10314;
    uint _10315;
    uint _10316;
    uint _10317;
    uint _10318;
    uint _10319;
    uint _10320;
    uint _10321;
    uint _10322;
    uint _10323;
    bool _11538;
    if (_1211 ? (!_1196) : true)
    {
        _10299 = 0u;
        _10300 = 0u;
        _10301 = 0u;
        _10302 = 0u;
        _10303 = 0u;
        _10304 = 0u;
        _10305 = 0u;
        _10306 = 0u;
        _10307 = 0u;
        _10308 = 0u;
        _10309 = _681;
        _10310 = 0u;
        _10311 = 0u;
        _10312 = 0u;
        _10313 = 0u;
        _10314 = 1065353216u;
        _10315 = 1065353216u;
        _10316 = 1065353216u;
        _10317 = 0u;
        _10318 = 1065353216u;
        _10319 = 1065353216u;
        _10320 = 1065353216u;
        _10321 = _681;
        _10322 = 0u;
        _10323 = 0u;
        _11538 = true;
    }
    else
    {
        float _1214 = rsqrt(_684);
        precise float _1215 = _1214 * _600;
        bool _1216 = _1214 == 0.0f;
        float _1218 = (_1216 || _821) ? 0.0f : _1215;
        precise float _1219 = _1214 * _599;
        float _1222 = (_1216 || (_599 == 0.0f)) ? 0.0f : _1219;
        precise float _1223 = _1214 * _601;
        float _1226 = (_1216 || (_601 == 0.0f)) ? 0.0f : _1223;
        uint _1230 = min((_129 + 1168u), 2147483584u) >> 2u;
        float3 _1240 = asfloat(uint3(heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1230) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1230 + 1u) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1230 + 2u) * 4 + 0)));
        float _1241 = _1240.x;
        float _1242 = _1240.y;
        float _1243 = _1240.z;
        uint _1247 = min((_129 + 2016u), 2147483584u) >> 2u;
        float4 _1260 = asfloat(uint4(heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1247) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1247 + 1u) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1247 + 2u) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1247 + 3u) * 4 + 0)));
        float _1261 = _1260.x;
        float _1262 = _1260.y;
        float _1263 = _1260.z;
        float _1264 = _1260.w;
        float4 _1277 = heap_tex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_108 + 1728u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).Load(int3(uint2(_1123, _1124), 0u));
        float _1279 = _1277.y;
        uint _1284 = min((_129 + 2560u), 2147483584u) >> 2u;
        float4 _1297 = asfloat(uint4(heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1284) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1284 + 1u) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1284 + 2u) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1284 + 3u) * 4 + 0)));
        float _1298 = _1297.x;
        float _1299 = _1297.y;
        float _1300 = _1297.z;
        float _1301 = _1297.w;
        uint _1305 = min((_129 + 1136u), 2147483584u) >> 2u;
        float2 _1312 = asfloat(uint2(heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1305) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1305 + 1u) * 4 + 0)));
        uint _1320 = min((_129 + 2848u), 2147483584u) >> 2u;
        float2 _1327 = asfloat(uint2(heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1320) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1320 + 1u) * 4 + 0)));
        float _1328 = _1327.x;
        float _1329 = _1327.y;
        uint _1333 = min((_129 + 2448u), 2147483584u) >> 2u;
        float3 _1343 = asfloat(uint3(heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1333) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1333 + 1u) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_1333 + 2u) * 4 + 0)));
        float _1344 = _1343.x;
        float _1345 = _1343.y;
        float _1346 = _1343.z;
        float4 _1355 = asfloat(uint4(_789, _789, _789, heap_bab(min((_891), NULL_SLOT)).Load<uint>(((min((_893 + 96u), 2147483584u) >> 2u) + 3u) * 4 + 0)));
        float _1356 = _1355.w;
        precise float _1357 = _1242 * _1218;
        bool _1358 = _1242 == 0.0f;
        bool _1359 = _1218 == 0.0f;
        precise float _1362 = 3.9102900028228759765625f + _1264;
        precise float _1364 = (-1.6715400218963623046875f) + _1264;
        precise float _1366 = 5.528250217437744140625f + _1264;
        precise float _1368 = (-0.641583025455474853515625f) + _1264;
        precise float _1371 = 1.0f / _1362;
        precise float _1372 = _1298 * _1298;
        float _1373 = mad(_1243, _1226, mad(_1241, _1222, (_1358 || _1359) ? 0.0f : _1357));
        precise float _1375 = 1.0f / _1364;
        precise float _1376 = _1356 * _1356;
        precise float _1377 = 1.0f - _1372;
        precise float _1378 = 1.0f + _1372;
        float _1379 = min(_1373, -1.0f);
        float _1387 = ((asuint(_1373) & 2147483647u) > 2139095040u) ? min(_1379, 1.0f) : max(_1379, min(max(_1373, -1.0f), 1.0f));
        precise float _1388 = 3.183724880218505859375f * _1371;
        precise float _1392 = 1.0f / _1366;
        precise float _1393 = 2.0f + _1376;
        precise float _1394 = 1.0f - _1376;
        float _1395 = abs(_1387);
        precise float _1399 = 1.0f - _1395;
        precise float _1402 = (-0.618820965290069580078125f) - ((_1371 == 0.0f) ? 0.0f : _1388);
        float _1406 = sqrt(_1399);
        precise float _1407 = (-0.1429086029529571533203125f) * _1375;
        bool _1411 = _1211 && _1196;
        bool _1412 = (0.0f < _1387) && _1411;
        precise float _1416 = 11.96409702301025390625f * _1392;
        float _1420 = mad(_1395, mad(_1395, mad(_1395, -0.0187292993068695068359375f, 0.074261002242565155029296875f), -0.212114393711090087890625f), 1.570728778839111328125f);
        float _1422 = exp2(_1402);
        precise float _1423 = _1387 + _1387;
        precise float _1424 = 0.119366206228733062744140625f * _1394;
        float _1427 = (_1394 == 0.0f) ? 0.0f : _1424;
        precise float _1428 = 5.229610919952392578125f - ((_1392 == 0.0f) ? 0.0f : _1416);
        precise float _1430 = 1.0f + _1376;
        precise float _1431 = _1406 * _1420;
        uint _1432 = asuint(_1431);
        precise float _1433 = (-0.0f) - _1406;
        uint _1436 = asuint(mad(_1433, _1420, 3.1415927410125732421875f));
        float _1437 = exp2((_1375 == 0.0f) ? 0.0f : _1407);
        precise float _1438 = (-0.0f) - _1423;
        precise float _1441 = _1422 * _1422;
        precise float _1444 = 1.0f / _1368;
        uint _1447 = min((_1064 + 16u), 2147483584u) >> 2u;
        float2 _1454 = asfloat(uint2(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((_1447) * 4 + 0), heap_bab(min((_1062), NULL_SLOT)).Load<uint>((_1447 + 1u) * 4 + 0)));
        float _1455 = _1454.x;
        float _1456 = _1454.y;
        precise float _1458 = 1.0f + _1441;
        float _1459 = asfloat(((!(_1395 >= 0.0f)) && _1411) ? _1436 : _1432);
        precise float _1460 = 2.86478900909423828125f * _1459;
        precise float _1465 = _1437 * _1437;
        precise float _1466 = 1.0f / _1393;
        float _1467 = mad(_1387, _1387, 1.0f);
        uint _1478 = asuint(asfloat(table_lists.Load<uint>((min((((_108 + 1088u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
        float4 _1484 = heap_tex2d(min((_1478), NULL_SLOT)).SampleLevel(samp0, float2(asfloat(_1412 ? 1054867456u : 1058013184u), clamp((_1459 == 0.0f) ? 0.0f : _1460, 0.0f, 1.0f)), 0.0f);
        float _1486 = _1484.x;
        float _1487 = _1484.y;
        float _1488 = _1484.z;
        precise float _1489 = 1.0f + _1465;
        precise float _1490 = 0.86429691314697265625f * _1444;
        float _1494 = log2(mad(_1298, _1438, _1378));
        precise float _1495 = 0.0596831031143665313720703125f * _1467;
        bool _1497 = _1467 == 0.0f;
        float _1498 = _1497 ? 0.0f : _1495;
        precise float _1501 = _1427 * _1466;
        float _1505 = ((_1427 == 0.0f) || (_1466 == 0.0f)) ? 0.0f : _1501;
        float _1506 = log2(mad(_1438, _1422, _1458));
        precise float _1507 = _1441 + _1441;
        precise float _1508 = (-0.96067333221435546875f) - ((_1444 == 0.0f) ? 0.0f : _1490);
        precise float _1510 = _1387 * _1387;
        precise float _1511 = _1505 * _1467;
        float _1514 = ((_1505 == 0.0f) || _1497) ? 0.0f : _1511;
        float _1515 = exp2(_1428);
        precise float _1516 = 1.5f * _1494;
        precise float _1520 = 1.0f + _1507;
        precise float _1521 = 1.0f - _1441;
        float _1523 = log2(mad(_1438, _1437, _1489));
        precise float _1524 = 1.5f * _1506;
        precise float _1527 = 0.079577468335628509521484375f * _1521;
        float _1530 = (_1521 == 0.0f) ? 0.0f : _1527;
        precise float _1534 = 0.3333333432674407958984375f * _1515;
        float _1537 = (_1515 == 0.0f) ? 0.0f : _1534;
        float _1538 = mad(_1510, _1515, 1.0f);
        precise float _1540 = (-0.52359879016876220703125f) + asfloat(((!((-0.0f) >= _1387)) && _1411) ? _1436 : _1432);
        float _1542 = log2(mad(_1356, _1438, _1430));
        precise float _1543 = _1520 * _1537;
        precise float _1548 = 1.5f * _1523;
        precise float _1552 = 1.0f - _1465;
        precise float _1553 = 1.0f + (((_1520 == 0.0f) || (_1537 == 0.0f)) ? 0.0f : _1543);
        precise float _1555 = 1.5f * _1542;
        precise float _1558 = 0.079577468335628509521484375f * _1552;
        float _1560 = (_1552 == 0.0f) ? 0.0f : _1558;
        precise float _1562 = 1.0f / exp2((_1494 == 0.0f) ? 0.0f : _1516);
        precise float _1563 = 1.0f / exp2((_1506 == 0.0f) ? 0.0f : _1524);
        precise float _1565 = _1377 * _1562;
        float _1569 = ((_1377 == 0.0f) || (_1562 == 0.0f)) ? 0.0f : _1565;
        precise float _1570 = 1.0f / exp2((_1523 == 0.0f) ? 0.0f : _1548);
        precise float _1571 = 1.0f / _1553;
        precise float _1572 = _1530 * _1563;
        float _1576 = ((_1530 == 0.0f) || (_1563 == 0.0f)) ? 0.0f : _1572;
        precise float _1577 = 1.0f / exp2((_1542 == 0.0f) ? 0.0f : _1555);
        precise float _1578 = _1576 * _1538;
        precise float _1583 = _1560 * _1570;
        float _1587 = ((_1560 == 0.0f) || (_1570 == 0.0f)) ? 0.0f : _1583;
        precise float _1588 = 0.079577468335628509521484375f * _1569;
        float _1590 = (_1569 == 0.0f) ? 0.0f : _1588;
        precise float _1591 = (-0.0f) - _1587;
        precise float _1593 = _1299 * _1590;
        float _1597 = ((_1299 == 0.0f) || (_1590 == 0.0f)) ? 0.0f : _1593;
        precise float _1598 = 1.90985929965972900390625f * _1540;
        float _1602 = clamp((_1540 == 0.0f) ? 0.0f : _1598, 0.0f, 1.0f);
        float _1603 = mad(exp2(_1508), mad(((_1576 == 0.0f) || (_1538 == 0.0f)) ? 0.0f : _1578, _1571, _1591), _1587);
        float _1604 = min(_1279, _243);
        precise float _1618 = (((((asuint(_1279) & 2147483647u) > 2139095040u) || ((asuint(_243) & 2147483647u) > 2139095040u)) || ((asuint(_1456) & 2147483647u) > 2139095040u)) ? min(_1604, _1456) : max(_1604, min(max(_1279, _243), _1456))) - _1455;
        precise float _1619 = _1514 * _1577;
        float _1623 = ((_1514 == 0.0f) || (_1577 == 0.0f)) ? 0.0f : _1619;
        precise float _1624 = 1.0f / _1618;
        float _1625 = asfloat(_1412 ? asuint(_1312.x) : asuint(_1312.y));
        precise float _1626 = _1625 * _1486;
        bool _1627 = _1625 == 0.0f;
        float _1630 = (_1627 || (_1486 == 0.0f)) ? 0.0f : _1626;
        precise float _1631 = _1625 * _1487;
        float _1634 = (_1627 || (_1487 == 0.0f)) ? 0.0f : _1631;
        precise float _1635 = _1625 * _1488;
        float _1638 = (_1627 || (_1488 == 0.0f)) ? 0.0f : _1635;
        uint _1642;
        uint _1644;
        uint _1646;
        uint _1648;
        uint _1650;
        uint _1652;
        uint _1654;
        uint _1656;
        uint _1658;
        uint _1660;
        uint _1662;
        uint _1664;
        uint _1666;
        uint _1668;
        uint _1679;
        uint _1681;
        uint _1683;
        uint _1697;
        uint _1670;
        uint _1672;
        uint _1674;
        uint _1676;
        uint _1686;
        uint _1688;
        uint _1690;
        uint _1692;
        uint _1694;
        uint _1699;
        bool _11540;
        uint _11560;
        uint _11562;
        uint _11564;
        uint _11566;
        uint _11568;
        uint _11570;
        uint _11572;
        uint _11574;
        uint _11576;
        uint _11578;
        uint _11580;
        uint _11582;
        uint _11584;
        uint _11586;
        uint _11588;
        uint _11590;
        uint _11592;
        uint _11594;
        uint _11596;
        uint _11598;
        uint _11600;
        uint _11602;
        uint _11604;
        uint _1639 = 0u;
        uint _1641 = 0u;
        uint _1643 = 0u;
        uint _1645 = 0u;
        uint _1647 = 0u;
        uint _1649 = 0u;
        uint _1651 = 0u;
        uint _1653 = _681;
        uint _1655 = 0u;
        uint _1657 = 0u;
        uint _1659 = 0u;
        uint _1661 = 0u;
        uint _1663 = 0u;
        uint _1665 = 0u;
        uint _1667 = _681;
        uint _1669 = 0u;
        uint _1671 = 0u;
        uint _1673 = 0u;
        uint _1675 = 0u;
        uint _1677 = 1065353216u;
        uint _1680 = 1065353216u;
        uint _1682 = 1065353216u;
        uint _1684 = 0u;
        uint _1685 = 0u;
        uint _1687 = 1065353216u;
        uint _1689 = 1065353216u;
        uint _1691 = 1065353216u;
        uint _1693 = _802;
        uint _1695 = 1036831949u;
        uint _1698 = 0u;
        float _1700;
        float _1721;
        uint _1722;
        float _1723;
        float _1730;
        float _1731;
        float _1732;
        float _1733;
        bool _1735;
        float _1736;
        uint _1737;
        bool _1739;
        float _1740;
        uint _1741;
        float _1743;
        uint _1744;
        float _1752;
        float _1754;
        bool _1759;
        float _1762;
        bool _1763;
        for (;;)
        {
            _1700 = asfloat(_1653);
            precise float _1701 = _1121 - _1700;
            uint _1702 = asuint(_1701);
            precise float _1703 = 0.0500000007450580596923828125f + _912;
            float _1713 = (((1008981770u | _1702) & 2147483647u) == 0u) ? asfloat(1008981770u & _1702) : max(0.00999999977648258209228515625f, _1701);
            uint _1717 = _1695 | asuint(_1713);
            _1721 = ((_1717 & 2147483647u) == 0u) ? asfloat(_1717) : min(asfloat(_1695), _1713);
            _1722 = asuint(_1721);
            _1723 = mad(_1721, _1173, _1700);
            uint _1726 = asuint(_1723) | _1122;
            _1730 = ((_1726 & 2147483647u) == 0u) ? asfloat(_1726) : min(_1723, _1121);
            _1731 = mad(_1730, _600, _825);
            _1732 = mad(_1730, _599, _872);
            _1733 = mad(_1730, _601, _827);
            precise float _1734 = 0.001000000047497451305389404296875f * _1731;
            _1735 = _1731 == 0.0f;
            _1736 = _1735 ? 0.0f : _1734;
            _1737 = asuint(_1736);
            precise float _1738 = 0.001000000047497451305389404296875f * _1732;
            _1739 = _1732 == 0.0f;
            _1740 = _1739 ? 0.0f : _1738;
            _1741 = asuint(_1740);
            precise float _1742 = _803 + _1733;
            _1743 = mad(0.001000000047497451305389404296875f, _1733, _912);
            _1744 = asuint(_1743);
            precise float _1745 = _1731 - _767;
            precise float _1746 = _1732 - _758;
            precise float _1747 = _1745 * _1745;
            precise float _1749 = _1736 * _1736;
            _1752 = sqrt(mad(_1742, _1742, mad(_1746, _1746, _1747)));
            _1754 = sqrt(mad(_1743, _1743, mad(_1740, _1740, _1749)));
            precise float _1755 = _1752 - _803;
            precise float _1756 = _1755 - _782;
            precise float _1757 = _1756 * _784;
            _1759 = _784 == 0.0f;
            _1762 = clamp(((_1756 == 0.0f) || _1759) ? 0.0f : _1757, 0.0f, 1.0f);
            _1763 = _1703 >= _1754;
            uint _1817;
            uint _1818;
            uint _1819;
            if (_1763)
            {
                precise float _1764 = _1754 - _912;
                precise float _1766 = 1.0f / _1754;
                precise float _1767 = _1736 * _1766;
                bool _1769 = _1766 == 0.0f;
                float _1771 = ((_1736 == 0.0f) || _1769) ? 0.0f : _1767;
                precise float _1779 = asfloat(march_k[0]) - _912;
                float _1781 = min(_1764, 0.0500000007450580596923828125f);
                precise float _1792 = _1740 * _1766;
                float _1795 = ((_1740 == 0.0f) || _1769) ? 0.0f : _1792;
                precise float _1796 = _1743 * _1766;
                float _1799 = ((_1743 == 0.0f) || _1769) ? 0.0f : _1796;
                precise float _1800 = _912 + ((((asuint(_1764) & 2147483647u) > 2139095040u) || ((asuint(_1779) & 2147483647u) > 2139095040u)) ? min(_1781, _1779) : max(_1781, min(max(_1764, 0.0500000007450580596923828125f), _1779)));
                precise float _1801 = _1800 * _1795;
                bool _1802 = _1800 == 0.0f;
                precise float _1807 = _1800 * _1771;
                precise float _1812 = _1800 * _1799;
                _1817 = asuint((_1802 || (_1799 == 0.0f)) ? 0.0f : _1812);
                _1818 = asuint((_1802 || (_1795 == 0.0f)) ? 0.0f : _1801);
                _1819 = asuint((_1802 || (_1771 == 0.0f)) ? 0.0f : _1807);
            }
            else
            {
                _1817 = _1744;
                _1818 = _1741;
                _1819 = _1737;
            }
            precise float _1820 = _1104 * _1730;
            bool _1822 = _1730 == 0.0f;
            float _1825 = sqrt(((_1104 == 0.0f) || _1822) ? 0.0f : _1820);
            float _1826 = asfloat(_1819);
            precise float _1827 = _1242 * _1826;
            float _1831 = asfloat(_1818);
            float4 _1849 = heap_tex3d(min((asuint(asfloat(march_k[1]))), NULL_SLOT)).SampleLevel(samp1, float3(_528, _511, _1825), 0.0f);
            float _1851 = _1849.x;
            float _1852 = _1849.y;
            float _1853 = _1849.z;
            float4 _1867 = heap_tex3d(min((asuint(asfloat(march_k[2]))), NULL_SLOT)).SampleLevel(samp1, float3(_528, _511, _1825), 0.0f);
            float _1869 = _1867.x;
            float _1870 = _1867.y;
            float _1871 = _1867.z;
            float _1872 = asfloat(_1817);
            float _1873 = mad(_1243, _1872, mad(_1241, _1831, (_1358 || (_1826 == 0.0f)) ? 0.0f : _1827));
            float4 _1886 = heap_tex3d(min((asuint(asfloat(march_k[3]))), NULL_SLOT)).SampleLevel(samp1, float3(_528, _511, _1825), 0.0f);
            float _1888 = _1886.x;
            float _1889 = _1886.y;
            float _1890 = _1886.z;
            float4 _1904 = heap_tex3d(min((asuint(asfloat(march_k[4]))), NULL_SLOT)).SampleLevel(samp1, float3(_528, _511, _1825), 0.0f);
            float _1906 = _1904.x;
            float _1907 = _1904.y;
            float _1908 = _1904.z;
            float4 _1922 = heap_tex3d(min((asuint(asfloat(march_k[5]))), NULL_SLOT)).SampleLevel(samp1, float3(_528, _511, _1825), 0.0f);
            precise float _1927 = (-0.0f) - _1873;
            float _1928 = mad(_1927, _1242, _1826);
            float _1929 = mad(_1927, _1241, _1831);
            float _1930 = mad(_1927, _1243, _1872);
            precise float _1932 = _1928 * _1928;
            precise float _1935 = 1.0f - _912;
            uint _1939 = min((_893 + 176u), 2147483584u) >> 2u;
            float4 _1950 = asfloat(uint4(_789, march_k[6], march_k[7], march_k[8]));
            float _1952 = _1950.z;
            float _1953 = _1950.w;
            uint _1956 = min((_893 + 192u), 2147483584u) >> 2u;
            float2 _1963 = asfloat(uint2(march_k[9], march_k[10]));
            float _1964 = _1963.x;
            uint _1968 = min((_893 + 224u), 2147483584u) >> 2u;
            float3 _1978 = asfloat(uint3(march_k[11], march_k[12], march_k[13]));
            float _1979 = _1978.x;
            uint _1983 = (0.0f < _1873) ? 1065353216u : 0u;
            precise float _1984 = _1935 + sqrt(mad(_1930, _1930, mad(_1929, _1929, _1932)));
            float _1985 = clamp(_1984, 0.0f, 1.0f);
            uint _1986 = asuint(_1985);
            float _1994 = (((_1983 | _1986) & 2147483647u) == 0u) ? asfloat(_1983 & _1986) : max(asfloat(_1983), _1985);
            precise float _1995 = _1979 * _1730;
            float _1999 = clamp(((_1979 == 0.0f) || _1822) ? 0.0f : _1995, 0.0f, 1.0f);
            precise float _2000 = _1952 - _1999;
            precise float _2001 = _1953 * _2000;
            float _2005 = ((_1953 == 0.0f) || (_2000 == 0.0f)) ? 0.0f : _2001;
            precise float _2006 = _1851 * _1498;
            bool _2008 = _1498 == 0.0f;
            precise float _2011 = _1852 * _1498;
            precise float _2015 = _1853 * _1498;
            precise float _2019 = _1869 * _1623;
            bool _2021 = _1623 == 0.0f;
            precise float _2024 = _1870 * _1623;
            precise float _2028 = _1871 * _1623;
            bool _2032 = _1952 > _1999;
            precise float _2033 = _2005 + _1999;
            precise float _2035 = _1952 * _1999;
            float _2040 = _2032 ? (((_1952 == 0.0f) || (_1999 == 0.0f)) ? 0.0f : _2035) : _1999;
            precise float _2041 = 1.0f / (_2032 ? _2033 : _2005);
            float _2042 = _2032 ? _2041 : _2005;
            precise float _2043 = _2040 * _2042;
            float _2048 = _2032 ? (((_2040 == 0.0f) || (_2042 == 0.0f)) ? 0.0f : _2043) : _1999;
            bool _2049 = !_2032;
            precise float _2050 = 1.00000095367431640625f - _2048;
            precise float _2054 = 1.0f - _1952;
            float _2055 = _2049 ? _2054 : _1869;
            precise float _2056 = (-1.0f) + _2048;
            float _2057 = _2049 ? _2056 : _2048;
            precise float _2058 = (_2049 ? _2050 : asfloat(_1698)) - _2042;
            precise float _2060 = _2055 * _2057;
            precise float _2066 = 1.0f / (_2049 ? _2058 : _2042);
            float _2069 = _2049 ? mad(_2049 ? (((_2055 == 0.0f) || (_2057 == 0.0f)) ? 0.0f : _2060) : _2048, _2049 ? _2066 : _2042, 1.0f) : _2048;
            precise float _2071 = (((_1869 == 0.0f) || _2021) ? 0.0f : _2019) + (((_1851 == 0.0f) || _2008) ? 0.0f : _2006);
            precise float _2072 = (((_1871 == 0.0f) || _2021) ? 0.0f : _2028) + (((_1853 == 0.0f) || _2008) ? 0.0f : _2015);
            precise float _2073 = (((_1870 == 0.0f) || _2021) ? 0.0f : _2024) + (((_1852 == 0.0f) || _2008) ? 0.0f : _2011);
            precise float _2079 = _1950.y + (-1.0f);
            float _2082 = mad(_2071, _1994, _1922.x);
            float _2083 = mad(_2073, _1994, _1922.y);
            float _2084 = mad(_2072, _1994, _1922.z);
            float _2085 = mad(_2079, clamp(((asuint(_2069) & 2147483647u) == 0u) ? _2069 : max(_2069, _2069), 0.0f, 1.0f), 1.0f);
            precise float _2088 = 9.9999997473787516355514526367188e-05f * _2085;
            float _2091 = (_2085 == 0.0f) ? 0.0f : _2088;
            uint _2096 = min((_129 + 2592u), 2147483584u) >> 2u;
            float4 _2109 = asfloat(uint4(march_k[14], march_k[15], march_k[16], march_k[17]));
            float _2110 = _2109.x;
            float _2111 = _2109.y;
            float _2112 = _2109.z;
            float _2113 = _2109.w;
            uint _2117 = min((_129 + 1152u), 2147483584u) >> 2u;
            float2 _2124 = asfloat(uint2(march_k[18], march_k[19]));
            float _2125 = _2124.x;
            precise float _2127 = _1963.y - _1964;
            precise float _2128 = _2110 * _2082;
            float _2132 = ((_2110 == 0.0f) || (_2082 == 0.0f)) ? 0.0f : _2128;
            precise float _2133 = _2111 * _2083;
            float _2137 = ((_2111 == 0.0f) || (_2083 == 0.0f)) ? 0.0f : _2133;
            precise float _2138 = _2112 * _2084;
            float _2142 = ((_2112 == 0.0f) || (_2084 == 0.0f)) ? 0.0f : _2138;
            float _2143 = mad(_2127, clamp(mad(_1752, _1978.y, _1978.z), 0.0f, 1.0f), _1964);
            precise float _2144 = _2091 * _2143;
            float _2148 = ((_2091 == 0.0f) || (_2143 == 0.0f)) ? 0.0f : _2144;
            precise float _2149 = _2148 * _1888;
            bool _2150 = _2148 == 0.0f;
            float _2153 = (_2150 || (_1888 == 0.0f)) ? 0.0f : _2149;
            uint _2154 = asuint(_2153);
            precise float _2155 = _2148 * _1889;
            float _2158 = (_2150 || (_1889 == 0.0f)) ? 0.0f : _2155;
            uint _2159 = asuint(_2158);
            precise float _2160 = _2148 * _1890;
            float _2163 = (_2150 || (_1890 == 0.0f)) ? 0.0f : _2160;
            uint _2164 = asuint(_2163);
            precise float _2165 = _2148 * _1906;
            float _2168 = (_2150 || (_1906 == 0.0f)) ? 0.0f : _2165;
            precise float _2170 = _2148 * _1907;
            float _2173 = (_2150 || (_1907 == 0.0f)) ? 0.0f : _2170;
            precise float _2175 = _2148 * _1908;
            float _2178 = (_2150 || (_1908 == 0.0f)) ? 0.0f : _2175;
            precise float _2180 = _2142 * _2148;
            float _2183 = ((_2142 == 0.0f) || _2150) ? 0.0f : _2180;
            float _2190 = (((_2154 | _2159) & 2147483647u) == 0u) ? asfloat(_2154 & _2159) : max(_2153, _2158);
            uint _2192 = asuint(_2190);
            float _2198 = (((_2192 | _2164) & 2147483647u) == 0u) ? asfloat(_2192 & _2164) : max(_2190, _2163);
            precise float _2200 = _2132 * _2148;
            float _2203 = ((_2132 == 0.0f) || _2150) ? 0.0f : _2200;
            precise float _2204 = _2137 * _2148;
            float _2207 = ((_2137 == 0.0f) || _2150) ? 0.0f : _2204;
            precise float _2208 = _2125 * _2198;
            uint _3474;
            uint _3475;
            uint _3476;
            uint _3477;
            uint _3478;
            uint _3479;
            uint _3480;
            uint _3481;
            uint _3482;
            uint _3483;
            uint _3484;
            uint _3485;
            uint _3486;
            uint _3487;
            uint _3488;
            if ((_1328 > _1762) ? (!(0.0f < _1762)) : true)
            {
                _3474 = asuint(_2173);
                _3475 = asuint(_2168);
                _3476 = asuint(_2178);
                _3477 = 0u;
                _3478 = 0u;
                _3479 = 0u;
                _3480 = 0u;
                _3481 = 0u;
                _3482 = 0u;
                _3483 = 0u;
                _3484 = asuint(_2198);
                _3485 = 0u;
                _3486 = 0u;
                _3487 = 0u;
                _3488 = 0u;
            }
            else
            {
                float _2221 = asfloat(march_k[20]);
                float4 _2238 = heap_tex3d(min((asuint(asfloat(march_k[21]))), NULL_SLOT)).SampleLevel(samp2, float3(mad(_2221, _1732, 0.5f), mad(_2221, _1731, 0.5f), _1762), 0.0f);
                float _2240 = _2238.x;
                float _2241 = _2238.y;
                float _2242 = _2238.z;
                float _2243 = _2238.w;
                bool _2244 = 0.0f < _2241;
                bool _2245 = 0.0f < _2240;
                bool _2246 = 0.0f < _2242;
                bool _2247 = 0.0f < _2243;
                uint _3307;
                if (_2247 ? false : (_2246 ? false : (_2245 ? false : (!_2244))))
                {
                    _3307 = 0u;
                }
                else
                {
                    precise float _2252 = _723 + _1731;
                    precise float _2253 = _722 + _1732;
                    precise float _2254 = _724 + _1733;
                    precise float _2255 = _2252 * _2252;
                    uint _2261 = min((_129 + 2624u), 2147483584u) >> 2u;
                    float3 _2271 = asfloat(uint3(march_k[22], march_k[23], march_k[24]));
                    float _2274 = _2271.z;
                    float _2275 = sqrt(mad(_2254, _2254, mad(_2253, _2253, _2255)));
                    precise float _2276 = 32.0f * _1762;
                    float _2280 = clamp((_1762 == 0.0f) ? 0.0f : _2276, 0.0f, 1.0f);
                    precise float _2281 = _2280 * _2240;
                    bool _2282 = _2280 == 0.0f;
                    float _2285 = (_2282 || (_2240 == 0.0f)) ? 0.0f : _2281;
                    precise float _2286 = _2280 * _2241;
                    float _2289 = (_2282 || (_2241 == 0.0f)) ? 0.0f : _2286;
                    precise float _2290 = _2280 * _2242;
                    float _2293 = (_2282 || (_2242 == 0.0f)) ? 0.0f : _2290;
                    precise float _2294 = _2280 * _2243;
                    float _2297 = (_2282 || (_2243 == 0.0f)) ? 0.0f : _2294;
                    float _2299 = clamp(mad(_2275, _2271.x, _2271.y), 0.0f, 1.0f);
                    bool _2300 = 0.0f < _2299;
                    uint _2380;
                    uint _2381;
                    if (_2300 ? false : true)
                    {
                        _2380 = 0u;
                        _2381 = 0u;
                    }
                    else
                    {
                        precise float _2305 = _2293 + _2297;
                        float4 _2320 = heap_tex3d(min((asuint(asfloat(march_k[25]))), NULL_SLOT)).SampleLevel(samp3, float3(mad(_2274, _1732, _1261), mad(_2274, _1731, _1262), mad(_2274, _1733, _1263)), 0.0f);
                        precise float _2324 = _2285 + _2289;
                        precise float _2325 = _2324 + _2305;
                        precise float _2326 = 1.0f / _2325;
                        uint _2330 = min((_129 + 2608u), 2147483584u) >> 2u;
                        float4 _2343 = asfloat(uint4(march_k[26], march_k[27], march_k[28], march_k[29]));
                        float _2345 = _2343.y;
                        precise float _2348 = _2345 * _2289;
                        float _2355 = mad(_2343.z, _2293, mad(_2343.w, _2297, mad(_2343.x, _2285, ((_2345 == 0.0f) || (_2289 == 0.0f)) ? 0.0f : _2348)));
                        precise float _2356 = _2355 * _2326;
                        float _2360 = ((_2355 == 0.0f) || (_2326 == 0.0f)) ? 0.0f : _2356;
                        precise float _2361 = _2360 * _2299;
                        float _2365 = ((_2360 == 0.0f) || (_2299 == 0.0f)) ? 0.0f : _2361;
                        precise float _2366 = (-0.5f) + _2320.x;
                        precise float _2368 = (-0.5f) + _2320.y;
                        precise float _2369 = _2366 * _2365;
                        bool _2371 = _2365 == 0.0f;
                        precise float _2375 = _2368 * _2365;
                        _2380 = asuint(((_2368 == 0.0f) || _2371) ? 0.0f : _2375);
                        _2381 = asuint(((_2366 == 0.0f) || _2371) ? 0.0f : _2369);
                    }
                    bool _2385 = _2300 ? false : (_2247 || (_2246 || (_2245 || _2244)));
                    float _2388 = asfloat(_2385 ? 0u : _2381);
                    precise float _2389 = _2388 + _1733;
                    precise float _2391 = asfloat(_2385 ? 0u : _2380) + _1731;
                    precise float _2392 = _2388 + _1732;
                    uint _2396 = min((_129 + 1968u), 2147483584u) >> 2u;
                    float3 _2406 = asfloat(uint3(march_k[30], march_k[31], march_k[32]));
                    uint _2413 = min((_129 + 1984u), 2147483584u) >> 2u;
                    float3 _2423 = asfloat(uint3(march_k[33], march_k[34], march_k[35]));
                    float _2427 = _163.x;
                    float _2428 = _163.y;
                    float _2429 = _163.z;
                    uint _2444 = asuint(asfloat(march_k[25]));
                    float4 _2449 = heap_tex3d(min((_2444), NULL_SLOT)).SampleLevel(samp4, float3(mad(_2428, _2392, _2423.x), mad(_2428, _2391, _2423.y), mad(_2428, _2389, _2423.z)), 0.0f);
                    float4 _2453 = heap_tex3d(min((_2444), NULL_SLOT)).SampleLevel(samp4, float3(mad(_2427, _2392, _2406.x), mad(_2427, _2391, _2406.y), mad(_2427, _2389, _2406.z)), 0.0f);
                    uint _2487;
                    uint _2488;
                    if ((_2275 < abs(_1101)) ? false : true)
                    {
                        _2487 = 1056964608u;
                        _2488 = 1056964608u;
                    }
                    else
                    {
                        uint _2463 = min((_129 + 2000u), 2147483584u) >> 2u;
                        float3 _2473 = asfloat(uint3(march_k[36], march_k[37], march_k[38]));
                        float4 _2481 = heap_tex3d(min((_2444), NULL_SLOT)).SampleLevel(samp4, float3(mad(_2429, _2392, _2473.x), mad(_2429, _2391, _2473.y), mad(_2429, _2389, _2473.z)), 0.0f);
                        _2487 = asuint(_2481.x);
                        _2488 = asuint(_2481.y);
                    }
                    float _2489 = mad(_2453.x, 2.0f, -1.0f);
                    float _2490 = mad(_2449.x, 2.0f, -1.0f);
                    float _2492 = mad(asfloat(_2487), 2.0f, -1.0f);
                    float _2493 = mad(_2453.y, 2.0f, -1.0f);
                    float _2494 = mad(_2449.y, 2.0f, -1.0f);
                    float _2496 = mad(asfloat(_2488), 2.0f, -1.0f);
                    uint _2697;
                    if ((0.0f < _2285) ? false : true)
                    {
                        _2697 = 0u;
                    }
                    else
                    {
                        uint _2502 = min((_129 + 2384u), 2147483584u) >> 2u;
                        float4 _2515 = asfloat(uint4(march_k[39], march_k[40], march_k[41], march_k[42]));
                        float _2518 = _2515.z;
                        uint _2523 = min((_129 + 2976u), 2147483584u) >> 2u;
                        float4 _2536 = asfloat(uint4(march_k[43], march_k[44], march_k[45], march_k[46]));
                        float _2537 = _2536.x;
                        float _2538 = _2536.y;
                        float _2539 = _2536.z;
                        float _2540 = _2536.w;
                        uint _2544 = min((_129 + 2992u), 2147483584u) >> 2u;
                        float4 _2557 = asfloat(uint4(march_k[47], march_k[48], march_k[49], march_k[50]));
                        uint _2565 = min((_129 + 3008u), 2147483584u) >> 2u;
                        float4 _2575 = asfloat(uint4(march_k[51], _789, march_k[52], march_k[53]));
                        float _2576 = _2575.x;
                        uint _2582 = min((_129 + 3024u), 2147483584u) >> 2u;
                        float4 _2595 = asfloat(uint4(march_k[54], march_k[55], march_k[56], march_k[57]));
                        float _2596 = _2595.x;
                        float _2597 = _2595.y;
                        float _2598 = _2595.z;
                        float _2599 = _2595.w;
                        uint _2603 = min((_129 + 3040u), 2147483584u) >> 2u;
                        float4 _2616 = asfloat(uint4(march_k[58], march_k[59], march_k[60], march_k[61]));
                        precise float _2621 = _2515.w - _2518;
                        precise float _2622 = _2597 * _2490;
                        precise float _2627 = _2557.y - _2538;
                        float _2629 = clamp(mad(_1762, _2575.w, _2575.z), 0.0f, 1.0f);
                        precise float _2630 = _2557.x - _2537;
                        precise float _2631 = _2596 * _2489;
                        float _2636 = mad(_2616.y, _2494, ((_2597 == 0.0f) || (_2490 == 0.0f)) ? 0.0f : _2622);
                        precise float _2637 = _2598 * _2492;
                        float _2642 = mad(_2627, _2629, _2538);
                        precise float _2643 = _2557.z - _2539;
                        precise float _2646 = _2616.w - _2599;
                        precise float _2647 = _2636 * _2642;
                        precise float _2653 = _2557.w - _2540;
                        precise float _2657 = _2576 * _2285;
                        float _2662 = clamp(((_2576 == 0.0f) || (_2285 == 0.0f)) ? 0.0f : _2657, 0.0f, 1.0f);
                        float _2663 = mad(_2653, _2629, _2540);
                        precise float _2665 = _2663 * _2662;
                        float _2669 = ((_2663 == 0.0f) || (_2662 == 0.0f)) ? 0.0f : _2665;
                        precise float _2670 = mad(_2646, _2285, _2599) + mad(mad(_2616.z, _2496, ((_2598 == 0.0f) || (_2492 == 0.0f)) ? 0.0f : _2637), mad(_2643, _2629, _2539), mad(mad(_2616.x, _2493, ((_2596 == 0.0f) || (_2489 == 0.0f)) ? 0.0f : _2631), mad(_2630, _2629, _2537), ((_2636 == 0.0f) || (_2642 == 0.0f)) ? 0.0f : _2647));
                        precise float _2671 = _2669 * _2670;
                        float _2675 = ((_2669 == 0.0f) || (_2670 == 0.0f)) ? 0.0f : _2671;
                        float _2680 = ((asuint(_2675) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2675);
                        precise float _2681 = _2285 - _2680;
                        float _2685 = mad(_2621, clamp(mad(abs(_2681), _2515.y, _2515.x), 0.0f, 1.0f), _2518);
                        precise float _2686 = _2685 * _2680;
                        float _2690 = ((_2685 == 0.0f) || (_2680 == 0.0f)) ? 0.0f : _2686;
                        _2697 = asuint(((asuint(_2690) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2690));
                    }
                    uint _2901;
                    if ((0.0f < _2289) ? false : true)
                    {
                        _2901 = _2697;
                    }
                    else
                    {
                        uint _2702 = min((_129 + 2384u), 2147483584u) >> 2u;
                        float4 _2715 = asfloat(uint4(march_k[62], march_k[63], march_k[64], march_k[65]));
                        float _2718 = _2715.z;
                        uint _2723 = min((_129 + 3088u), 2147483584u) >> 2u;
                        float4 _2736 = asfloat(uint4(march_k[66], march_k[67], march_k[68], march_k[69]));
                        float _2737 = _2736.x;
                        float _2738 = _2736.y;
                        float _2739 = _2736.z;
                        float _2740 = _2736.w;
                        uint _2744 = min((_129 + 3104u), 2147483584u) >> 2u;
                        float4 _2757 = asfloat(uint4(march_k[70], march_k[71], march_k[72], march_k[73]));
                        uint _2765 = min((_129 + 3120u), 2147483584u) >> 2u;
                        float4 _2775 = asfloat(uint4(march_k[74], _789, march_k[75], march_k[76]));
                        float _2776 = _2775.x;
                        uint _2782 = min((_129 + 3136u), 2147483584u) >> 2u;
                        float4 _2795 = asfloat(uint4(march_k[77], march_k[78], march_k[79], march_k[80]));
                        float _2796 = _2795.x;
                        float _2797 = _2795.y;
                        float _2798 = _2795.z;
                        float _2799 = _2795.w;
                        uint _2803 = min((_129 + 3152u), 2147483584u) >> 2u;
                        float4 _2816 = asfloat(uint4(march_k[81], march_k[82], march_k[83], march_k[84]));
                        precise float _2821 = _2715.w - _2718;
                        precise float _2822 = _2797 * _2490;
                        precise float _2827 = _2757.y - _2738;
                        float _2829 = clamp(mad(_1762, _2775.w, _2775.z), 0.0f, 1.0f);
                        precise float _2830 = _2757.x - _2737;
                        precise float _2831 = _2796 * _2489;
                        float _2836 = mad(_2816.y, _2494, ((_2797 == 0.0f) || (_2490 == 0.0f)) ? 0.0f : _2822);
                        precise float _2837 = _2798 * _2492;
                        float _2842 = mad(_2827, _2829, _2738);
                        precise float _2843 = _2757.z - _2739;
                        precise float _2846 = _2816.w - _2799;
                        precise float _2847 = _2836 * _2842;
                        precise float _2853 = _2757.w - _2740;
                        precise float _2857 = _2776 * _2289;
                        float _2862 = clamp(((_2776 == 0.0f) || (_2289 == 0.0f)) ? 0.0f : _2857, 0.0f, 1.0f);
                        float _2863 = mad(_2853, _2829, _2740);
                        precise float _2865 = _2863 * _2862;
                        float _2869 = ((_2863 == 0.0f) || (_2862 == 0.0f)) ? 0.0f : _2865;
                        precise float _2870 = mad(_2846, _2289, _2799) + mad(mad(_2816.z, _2496, ((_2798 == 0.0f) || (_2492 == 0.0f)) ? 0.0f : _2837), mad(_2843, _2829, _2739), mad(mad(_2816.x, _2493, ((_2796 == 0.0f) || (_2489 == 0.0f)) ? 0.0f : _2831), mad(_2830, _2829, _2737), ((_2836 == 0.0f) || (_2842 == 0.0f)) ? 0.0f : _2847));
                        precise float _2871 = _2869 * _2870;
                        float _2875 = ((_2869 == 0.0f) || (_2870 == 0.0f)) ? 0.0f : _2871;
                        float _2880 = ((asuint(_2875) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2875);
                        precise float _2881 = _2289 - _2880;
                        float _2885 = mad(_2821, clamp(mad(abs(_2881), _2715.y, _2715.x), 0.0f, 1.0f), _2718);
                        precise float _2886 = _2885 * _2880;
                        float _2890 = ((_2885 == 0.0f) || (_2880 == 0.0f)) ? 0.0f : _2886;
                        uint _2891 = asuint(_2890);
                        _2901 = asuint((((_2697 | _2891) & 2147483647u) == 0u) ? asfloat(_2697 & _2891) : max(asfloat(_2697), _2890));
                    }
                    uint _3103;
                    if ((0.0f < _2293) ? false : true)
                    {
                        _3103 = _2901;
                    }
                    else
                    {
                        uint _2906 = min((_129 + 2384u), 2147483584u) >> 2u;
                        float4 _2919 = asfloat(uint4(march_k[85], march_k[86], march_k[87], march_k[88]));
                        float _2922 = _2919.z;
                        uint _2926 = min((_129 + 3200u), 2147483584u) >> 2u;
                        float4 _2939 = asfloat(uint4(march_k[89], march_k[90], march_k[91], march_k[92]));
                        float _2940 = _2939.x;
                        float _2941 = _2939.y;
                        float _2942 = _2939.z;
                        float _2943 = _2939.w;
                        uint _2947 = min((_129 + 3216u), 2147483584u) >> 2u;
                        float4 _2960 = asfloat(uint4(march_k[93], march_k[94], march_k[95], march_k[96]));
                        uint _2967 = min((_129 + 3232u), 2147483584u) >> 2u;
                        float4 _2977 = asfloat(uint4(march_k[97], _789, march_k[98], march_k[99]));
                        float _2978 = _2977.x;
                        uint _2984 = min((_129 + 3248u), 2147483584u) >> 2u;
                        float4 _2997 = asfloat(uint4(march_k[100], march_k[101], march_k[102], march_k[103]));
                        float _2998 = _2997.x;
                        float _2999 = _2997.y;
                        float _3000 = _2997.z;
                        float _3001 = _2997.w;
                        uint _3005 = min((_129 + 3264u), 2147483584u) >> 2u;
                        float4 _3018 = asfloat(uint4(march_k[104], march_k[105], march_k[106], march_k[107]));
                        precise float _3023 = _2919.w - _2922;
                        precise float _3024 = _2999 * _2490;
                        precise float _3029 = _2960.y - _2941;
                        float _3031 = clamp(mad(_1762, _2977.w, _2977.z), 0.0f, 1.0f);
                        precise float _3032 = _2960.x - _2940;
                        precise float _3033 = _2998 * _2489;
                        float _3038 = mad(_3018.y, _2494, ((_2999 == 0.0f) || (_2490 == 0.0f)) ? 0.0f : _3024);
                        precise float _3039 = _3000 * _2492;
                        float _3044 = mad(_3029, _3031, _2941);
                        precise float _3045 = _2960.z - _2942;
                        precise float _3048 = _3018.w - _3001;
                        precise float _3049 = _3038 * _3044;
                        precise float _3055 = _2960.w - _2943;
                        precise float _3059 = _2978 * _2293;
                        float _3064 = clamp(((_2978 == 0.0f) || (_2293 == 0.0f)) ? 0.0f : _3059, 0.0f, 1.0f);
                        float _3065 = mad(_3055, _3031, _2943);
                        precise float _3067 = _3065 * _3064;
                        float _3071 = ((_3065 == 0.0f) || (_3064 == 0.0f)) ? 0.0f : _3067;
                        precise float _3072 = mad(_3048, _2293, _3001) + mad(mad(_3018.z, _2496, ((_3000 == 0.0f) || (_2492 == 0.0f)) ? 0.0f : _3039), mad(_3045, _3031, _2942), mad(mad(_3018.x, _2493, ((_2998 == 0.0f) || (_2489 == 0.0f)) ? 0.0f : _3033), mad(_3032, _3031, _2940), ((_3038 == 0.0f) || (_3044 == 0.0f)) ? 0.0f : _3049));
                        precise float _3073 = _3071 * _3072;
                        float _3077 = ((_3071 == 0.0f) || (_3072 == 0.0f)) ? 0.0f : _3073;
                        float _3082 = ((asuint(_3077) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3077);
                        precise float _3083 = _2293 - _3082;
                        float _3087 = mad(_3023, clamp(mad(abs(_3083), _2919.y, _2919.x), 0.0f, 1.0f), _2922);
                        precise float _3088 = _3087 * _3082;
                        float _3092 = ((_3087 == 0.0f) || (_3082 == 0.0f)) ? 0.0f : _3088;
                        uint _3093 = asuint(_3092);
                        _3103 = asuint((((_2901 | _3093) & 2147483647u) == 0u) ? asfloat(_2901 & _3093) : max(asfloat(_2901), _3092));
                    }
                    uint _11775;
                    if ((0.0f < _2297) ? false : true)
                    {
                        _11775 = _3103;
                    }
                    else
                    {
                        uint _3108 = min((_129 + 2384u), 2147483584u) >> 2u;
                        float4 _3121 = asfloat(uint4(march_k[108], march_k[109], march_k[110], march_k[111]));
                        float _3124 = _3121.z;
                        uint _3129 = min((_129 + 3312u), 2147483584u) >> 2u;
                        float4 _3142 = asfloat(uint4(march_k[112], march_k[113], march_k[114], march_k[115]));
                        float _3143 = _3142.x;
                        float _3144 = _3142.y;
                        float _3145 = _3142.z;
                        float _3146 = _3142.w;
                        uint _3150 = min((_129 + 3328u), 2147483584u) >> 2u;
                        float4 _3163 = asfloat(uint4(march_k[116], march_k[117], march_k[118], march_k[119]));
                        uint _3171 = min((_129 + 3344u), 2147483584u) >> 2u;
                        float4 _3181 = asfloat(uint4(march_k[120], _789, march_k[121], march_k[122]));
                        float _3182 = _3181.x;
                        uint _3188 = min((_129 + 3360u), 2147483584u) >> 2u;
                        float4 _3201 = asfloat(uint4(march_k[123], march_k[124], march_k[125], march_k[126]));
                        float _3202 = _3201.x;
                        float _3203 = _3201.y;
                        float _3204 = _3201.z;
                        float _3205 = _3201.w;
                        uint _3209 = min((_129 + 3376u), 2147483584u) >> 2u;
                        float4 _3222 = asfloat(uint4(march_k[127], march_k[128], march_k[129], march_k[130]));
                        precise float _3227 = _3121.w - _3124;
                        precise float _3228 = _3203 * _2490;
                        precise float _3233 = _3163.y - _3144;
                        float _3235 = clamp(mad(_1762, _3181.w, _3181.z), 0.0f, 1.0f);
                        precise float _3236 = _3163.x - _3143;
                        precise float _3237 = _3202 * _2489;
                        float _3242 = mad(_3222.y, _2494, ((_3203 == 0.0f) || (_2490 == 0.0f)) ? 0.0f : _3228);
                        precise float _3243 = _3204 * _2492;
                        float _3248 = mad(_3233, _3235, _3144);
                        precise float _3249 = _3163.z - _3145;
                        precise float _3253 = _3242 * _3248;
                        precise float _3258 = _3163.w - _3146;
                        precise float _3259 = _3222.w - _3205;
                        precise float _3261 = _3182 * _2297;
                        float _3266 = clamp(((_3182 == 0.0f) || (_2297 == 0.0f)) ? 0.0f : _3261, 0.0f, 1.0f);
                        float _3268 = mad(_3258, _3235, _3146);
                        precise float _3271 = _3268 * _3266;
                        float _3275 = ((_3268 == 0.0f) || (_3266 == 0.0f)) ? 0.0f : _3271;
                        precise float _3276 = mad(_3259, _2297, _3205) + mad(mad(_3222.z, _2496, ((_3204 == 0.0f) || (_2492 == 0.0f)) ? 0.0f : _3243), mad(_3249, _3235, _3145), mad(mad(_3222.x, _2493, ((_3202 == 0.0f) || (_2489 == 0.0f)) ? 0.0f : _3237), mad(_3236, _3235, _3143), ((_3242 == 0.0f) || (_3248 == 0.0f)) ? 0.0f : _3253));
                        precise float _3277 = _3275 * _3276;
                        float _3281 = ((_3275 == 0.0f) || (_3276 == 0.0f)) ? 0.0f : _3277;
                        float _3286 = ((asuint(_3281) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3281);
                        precise float _3287 = _2297 - _3286;
                        float _3291 = mad(_3227, clamp(mad(abs(_3287), _3121.y, _3121.x), 0.0f, 1.0f), _3124);
                        precise float _3292 = _3291 * _3286;
                        float _3296 = ((_3291 == 0.0f) || (_3286 == 0.0f)) ? 0.0f : _3292;
                        uint _3297 = asuint(_3296);
                        _11775 = asuint((((_3103 | _3297) & 2147483647u) == 0u) ? asfloat(_3103 & _3297) : max(asfloat(_3103), _3296));
                    }
                    _3307 = _11775;
                }
                float _3308 = asfloat(_3307);
                float _3313 = clamp(((_3307 & 2147483647u) == 0u) ? _3308 : max(_3308, _3308), 0.0f, 1.0f);
                uint _3318 = min((_129 + 656u), 2147483584u) >> 2u;
                float3 _3328 = asfloat(uint3(march_k[131], march_k[132], march_k[133]));
                float _3329 = _3328.x;
                float _3330 = _3328.y;
                float _3331 = _3328.z;
                uint _3335 = min((_129 + 848u), 2147483584u) >> 2u;
                float3 _3345 = asfloat(uint3(march_k[134], march_k[135], march_k[136]));
                float _3346 = _3345.x;
                float _3347 = _3345.y;
                float _3348 = _3345.z;
                uint _3352 = min((_129 + 944u), 2147483584u) >> 2u;
                float3 _3362 = asfloat(uint3(march_k[137], march_k[138], march_k[139]));
                float _3363 = _3362.x;
                float _3364 = _3362.y;
                float _3365 = _3362.z;
                uint _3369 = min((_129 + 1952u), 2147483584u) >> 2u;
                float3 _3379 = asfloat(uint3(march_k[140], march_k[141], march_k[142]));
                precise float _3383 = _3346 * _3313;
                bool _3385 = _3313 == 0.0f;
                float _3387 = ((_3346 == 0.0f) || _3385) ? 0.0f : _3383;
                uint _3388 = asuint(_3387);
                precise float _3389 = _3347 * _3313;
                float _3392 = ((_3347 == 0.0f) || _3385) ? 0.0f : _3389;
                uint _3393 = asuint(_3392);
                precise float _3394 = _3348 * _3313;
                float _3397 = ((_3348 == 0.0f) || _3385) ? 0.0f : _3394;
                uint _3398 = asuint(_3397);
                float _3411 = (((_3388 | _3393) & 2147483647u) == 0u) ? asfloat(_3388 & _3393) : max(_3387, _3392);
                uint _3413 = asuint(_3411);
                float _3419 = (((_3413 | _3398) & 2147483647u) == 0u) ? asfloat(_3413 & _3398) : max(_3411, _3397);
                precise float _3420 = _3364 * _3419;
                bool _3422 = _3419 == 0.0f;
                float _3424 = ((_3364 == 0.0f) || _3422) ? 0.0f : _3420;
                precise float _3425 = _3363 * _3419;
                float _3428 = ((_3363 == 0.0f) || _3422) ? 0.0f : _3425;
                precise float _3429 = _3365 * _3419;
                float _3432 = ((_3365 == 0.0f) || _3422) ? 0.0f : _3429;
                precise float _3433 = _3329 * _3419;
                precise float _3438 = _3330 * _3419;
                precise float _3443 = _3424 * _3424;
                precise float _3444 = _3331 * _3419;
                precise float _3449 = _3419 + _2198;
                float _3453 = sqrt(mad(_3432, _3432, mad(_3428, _3428, _3443)));
                precise float _3455 = (-0.0f) - _3379.x;
                precise float _3456 = _3453 * _3455;
                bool _3457 = _3453 == 0.0f;
                precise float _3462 = (-0.0f) - _3379.y;
                precise float _3463 = _3453 * _3462;
                precise float _3468 = (-0.0f) - _3379.z;
                precise float _3469 = _3453 * _3468;
                _3474 = asuint(mad(_3364, _3313, _2173));
                _3475 = asuint(mad(_3363, _3313, _2168));
                _3476 = asuint(mad(_3365, _3313, _2178));
                _3477 = asuint((_3457 || (_3468 == 0.0f)) ? 0.0f : _3469);
                _3478 = asuint(_3453);
                _3479 = asuint((_3457 || (_3462 == 0.0f)) ? 0.0f : _3463);
                _3480 = asuint((_3457 || (_3455 == 0.0f)) ? 0.0f : _3456);
                _3481 = _3398;
                _3482 = _3393;
                _3483 = _3388;
                _3484 = asuint(_3449);
                _3485 = asuint(((_3331 == 0.0f) || _3422) ? 0.0f : _3444);
                _3486 = asuint(((_3329 == 0.0f) || _3422) ? 0.0f : _3433);
                _3487 = asuint(((_3330 == 0.0f) || _3422) ? 0.0f : _3438);
                _3488 = asuint(_3313);
            }
            uint _3489 = 1756u + _287;
            uint _3819;
            uint _3820;
            uint _3821;
            uint _3822;
            uint _3823;
            uint _3824;
            uint _3825;
            uint _3826;
            uint _3827;
            uint _3828;
            uint _3829;
            uint _3830;
            uint _3831;
            if (asfloat(march_k[143]) > _1733)
            {
                float4 _3506 = asfloat(uint4(_789, _789, _789, march_k[144]));
                float _3507 = _3506.w;
                uint _3510 = min((_129 + 2624u), 2147483584u) >> 2u;
                float2 _3517 = asfloat(uint2(march_k[145], march_k[146]));
                float _3521 = clamp(mad(_1730, _3517.x, _3517.y), 0.0f, 1.0f);
                precise float _3522 = _3507 * _3521;
                float _3526 = ((_3507 == 0.0f) || (_3521 == 0.0f)) ? 0.0f : _3522;
                uint _3588;
                uint _3589;
                if (0.0f < _3526)
                {
                    uint _3531 = min((_129 + 2032u), 2147483584u) >> 2u;
                    float3 _3541 = asfloat(uint3(march_k[147], march_k[148], march_k[149]));
                    float3 _3553 = asfloat(uint3(_789, _789, march_k[150]));
                    float _3554 = _3553.z;
                    float4 _3571 = heap_tex3d(min((asuint(asfloat(march_k[25]))), NULL_SLOT)).SampleLevel(samp3, float3(mad(_3554, _1732, _3541.x), mad(_3554, _1731, _3541.y), mad(_3554, _1733, _3541.z)), 0.0f);
                    precise float _3575 = (-0.5f) + _3571.x;
                    precise float _3576 = (-0.5f) + _3571.y;
                    precise float _3577 = _3575 * _3526;
                    bool _3579 = _3526 == 0.0f;
                    precise float _3583 = _3576 * _3526;
                    _3588 = asuint(((_3575 == 0.0f) || _3579) ? 0.0f : _3577);
                    _3589 = asuint(((_3576 == 0.0f) || _3579) ? 0.0f : _3583);
                }
                else
                {
                    _3588 = 0u;
                    _3589 = 0u;
                }
                float _3590 = asfloat(_3588);
                precise float _3591 = _3590 + _1732;
                precise float _3593 = asfloat(_3589) + _1731;
                precise float _3594 = _3590 + _1733;
                uint _3598 = min((_129 + 528u), 2147483584u) >> 2u;
                float2 _3605 = asfloat(uint2(march_k[151], march_k[152]));
                uint _3611 = min((_129 + 544u), 2147483584u) >> 2u;
                float2 _3618 = asfloat(uint2(march_k[153], march_k[154]));
                uint _3638 = 56u + _207;
                precise float _3646 = 1.0f - _3618.y;
                precise float _3648 = 1.0000000116860974230803549289703e-07f + asfloat(uint4(_789, _789, _789, march_k[155])).w;
                precise float _3650 = (-0.0f) - _3605.y;
                precise float _3652 = 1.0f / _3648;
                float4 _3667 = heap_tex2d(min((asuint(asfloat(march_k[156]))), NULL_SLOT)).SampleLevel(samp5, float2(mad(_3605.x, _3591, _3618.x), mad(_3593, _3650, _3646)), 0.0f);
                float _3670 = _3667.y;
                float _3671 = _3667.z;
                precise float _3674 = _3670 - asfloat(march_k[157]);
                precise float _3675 = _3667.x - _3594;
                precise float _3677 = _3675 * _3652;
                float _3682 = clamp(((_3675 == 0.0f) || (_3652 == 0.0f)) ? 0.0f : _3677, 0.0f, 1.0f);
                uint _3685 = (_1733 < _3674) ? 0u : 1065353216u;
                precise float _3687 = _3682 * _3671;
                float _3691 = ((_3682 == 0.0f) || (_3671 == 0.0f)) ? 0.0f : _3687;
                uint _3692 = (asfloat(march_k[158]) < _1700) ? (((_3594 < _3670) && (0.0f < _3670)) ? 1065353216u : 0u) : _1685;
                uint _11761;
                uint _11762;
                uint _11763;
                uint _11764;
                uint _11765;
                uint _11766;
                uint _11767;
                uint _11768;
                uint _11769;
                uint _11770;
                uint _11771;
                uint _11772;
                uint _11773;
                uint _11774;
                if (0.0f < _3691)
                {
                    uint _3697 = min((_129 + 624u), 2147483584u) >> 2u;
                    float3 _3707 = asfloat(uint3(march_k[159], march_k[160], march_k[161]));
                    uint _3714 = min((_129 + 720u), 2147483584u) >> 2u;
                    float2 _3721 = asfloat(uint2(march_k[162], march_k[163]));
                    float _3722 = _3721.x;
                    float _3723 = _3721.y;
                    uint _3727 = min((_129 + 816u), 2147483584u) >> 2u;
                    float3 _3737 = asfloat(uint3(march_k[164], march_k[165], march_k[166]));
                    float _3738 = _3737.x;
                    float _3739 = _3737.y;
                    float _3740 = _3737.z;
                    uint _3744 = min((_129 + 912u), 2147483584u) >> 2u;
                    float3 _3754 = asfloat(uint3(march_k[167], march_k[168], march_k[169]));
                    precise float _3758 = _3738 * _3691;
                    bool _3760 = _3691 == 0.0f;
                    float _3762 = ((_3738 == 0.0f) || _3760) ? 0.0f : _3758;
                    uint _3763 = asuint(_3762);
                    precise float _3764 = _3739 * _3691;
                    float _3767 = ((_3739 == 0.0f) || _3760) ? 0.0f : _3764;
                    uint _3768 = asuint(_3767);
                    precise float _3769 = _3740 * _3691;
                    float _3772 = ((_3740 == 0.0f) || _3760) ? 0.0f : _3769;
                    uint _3773 = asuint(_3772);
                    float _3789 = (((_3763 | _3768) & 2147483647u) == 0u) ? asfloat(_3763 & _3768) : max(_3762, _3767);
                    uint _3791 = asuint(_3789);
                    float _3797 = (((_3791 | _3773) & 2147483647u) == 0u) ? asfloat(_3791 & _3773) : max(_3789, _3772);
                    precise float _3808 = _3722 * _3797;
                    bool _3810 = _3797 == 0.0f;
                    precise float _3814 = _3723 * _3797;
                    _11761 = _3692;
                    _11762 = asuint(mad(_3754.y, _3691, asfloat(_3474)));
                    _11763 = asuint(mad(_3754.x, _3691, asfloat(_3475)));
                    _11764 = asuint(mad(_3754.z, _3691, asfloat(_3476)));
                    _11765 = _3773;
                    _11766 = _3685;
                    _11767 = _3768;
                    _11768 = _3763;
                    _11769 = asuint(_3797);
                    _11770 = asuint(mad(_3707.z, _3797, asfloat(_3485)));
                    _11771 = asuint(mad(_3707.x, _3797, asfloat(_3486)));
                    _11772 = asuint(mad(_3707.y, _3797, asfloat(_3487)));
                    _11773 = asuint(((_3723 == 0.0f) || _3810) ? 0.0f : _3814);
                    _11774 = asuint(((_3722 == 0.0f) || _3810) ? 0.0f : _3808);
                }
                else
                {
                    _11761 = _3692;
                    _11762 = _3474;
                    _11763 = _3475;
                    _11764 = _3476;
                    _11765 = 0u;
                    _11766 = _3685;
                    _11767 = 0u;
                    _11768 = 0u;
                    _11769 = 0u;
                    _11770 = _3485;
                    _11771 = _3486;
                    _11772 = _3487;
                    _11773 = 0u;
                    _11774 = 0u;
                }
                _1686 = _11761;
                _3819 = _11762;
                _3820 = _11763;
                _3821 = _11764;
                _3822 = _11765;
                _3823 = _11766;
                _3824 = _11767;
                _3825 = _11768;
                _3826 = _11769;
                _3827 = _11770;
                _3828 = _11771;
                _3829 = _11772;
                _3830 = _11773;
                _3831 = _11774;
            }
            else
            {
                _1686 = _1685;
                _3819 = _3474;
                _3820 = _3475;
                _3821 = _3476;
                _3822 = 0u;
                _3823 = 1065353216u;
                _3824 = 0u;
                _3825 = 0u;
                _3826 = 0u;
                _3827 = _3485;
                _3828 = _3486;
                _3829 = _3487;
                _3830 = 0u;
                _3831 = 0u;
            }
            float _3832 = asfloat(_3826);
            precise float _3834 = _3832 + asfloat(_3484);
            uint _3835 = asuint(_3834);
            precise float _3836 = _1730 - _1455;
            precise float _3837 = _723 + _1731;
            precise float _3838 = _722 + _1732;
            precise float _3839 = _3836 * _1624;
            float _3844 = clamp(((_3836 == 0.0f) || (_1624 == 0.0f)) ? 0.0f : _3839, 0.0f, 1.0f);
            precise float _3845 = _724 + _1733;
            uint _3847 = asuint(mad(_2124.y, _3832, ((_2125 == 0.0f) || (_2198 == 0.0f)) ? 0.0f : _2208));
            uint _3851 = min((_129 + 496u), 2147483584u) >> 2u;
            float4 _3864 = asfloat(uint4(march_k[170], march_k[171], march_k[172], march_k[173]));
            float _3869 = _3864.w;
            uint _3872 = min((_129 + 512u), 2147483584u) >> 2u;
            float4 _3885 = asfloat(uint4(march_k[174], march_k[175], march_k[176], march_k[177]));
            float _3886 = _3885.x;
            float _3887 = _3885.y;
            float _3888 = _3885.z;
            float _3889 = _3885.w;
            precise float _3890 = _3889 * _3832;
            uint _3895 = asuint(((_3889 == 0.0f) || (_3832 == 0.0f)) ? 0.0f : _3890);
            uint _4909;
            uint _4910;
            uint _4911;
            uint _4912;
            uint _4913;
            uint _4914;
            uint _4915;
            uint _4916;
            uint _4917;
            uint _4918;
            uint _4919;
            uint _4920;
            uint _4921;
            uint _4922;
            uint _4923;
            uint _4924;
            uint _4925;
            uint _4926;
            uint _4927;
            uint _4928;
            uint _4929;
            uint _4930;
            if (1.00000011920928955078125f > _3844)
            {
                precise float _3898 = 32.0f * _3844;
                uint _3901 = uint((_3844 == 0.0f) ? 0.0f : _3898);
                uint _3904 = (_3901 << 2u) + (_3901 << 1u);
                uint _3915 = asuint(asfloat(march_k[178]));
                uint _3922 = WaveActiveBitOr(heap_tex3du(min((_3915), NULL_SLOT)).Load(int4(uint3(_1123, _1124, 5u + _3904), 0u)).x);
                uint _11718;
                uint _11720;
                uint _11722;
                uint _11724;
                uint _11726;
                uint _11728;
                uint _11730;
                uint _11732;
                uint _11734;
                uint _11736;
                uint _11738;
                uint _11740;
                uint _11742;
                uint _11744;
                uint _11746;
                uint _11748;
                uint _11750;
                uint _11752;
                uint _11754;
                uint _11756;
                uint _11758;
                uint _11760;
                if (_3922 == 0u)
                {
                    _11718 = _3819;
                    _11720 = _3820;
                    _11722 = _3821;
                    _11724 = _2164;
                    _11726 = _2159;
                    _11728 = _2154;
                    _11730 = _3481;
                    _11732 = _3482;
                    _11734 = _3483;
                    _11736 = _3822;
                    _11738 = _3824;
                    _11740 = _3825;
                    _11742 = _3847;
                    _11744 = _3827;
                    _11746 = _3828;
                    _11748 = _3829;
                    _11750 = _3830;
                    _11752 = _3831;
                    _11754 = _3895;
                    _11756 = 0u;
                    _11758 = _3835;
                    _11760 = _3835;
                }
                else
                {
                    uint _3924 = firstbithigh(_3922);
                    uint _3928 = firstbitlow(_3922);
                    uint _3929 = 31u - ((_3924 == 4294967295u) ? 4294967295u : (31u - _3924));
                    uint _11717;
                    uint _11719;
                    uint _11721;
                    uint _11723;
                    uint _11725;
                    uint _11727;
                    uint _11729;
                    uint _11731;
                    uint _11733;
                    uint _11735;
                    uint _11737;
                    uint _11739;
                    uint _11741;
                    uint _11743;
                    uint _11745;
                    uint _11747;
                    uint _11749;
                    uint _11751;
                    uint _11753;
                    uint _11755;
                    uint _11757;
                    uint _11759;
                    if (_3928 > _3929)
                    {
                        _11717 = _3819;
                        _11719 = _3820;
                        _11721 = _3821;
                        _11723 = _2164;
                        _11725 = _2159;
                        _11727 = _2154;
                        _11729 = _3481;
                        _11731 = _3482;
                        _11733 = _3483;
                        _11735 = _3822;
                        _11737 = _3824;
                        _11739 = _3825;
                        _11741 = _3847;
                        _11743 = _3827;
                        _11745 = _3828;
                        _11747 = _3829;
                        _11749 = _3830;
                        _11751 = _3831;
                        _11753 = _3895;
                        _11755 = 0u;
                        _11757 = _3835;
                        _11759 = _3835;
                    }
                    else
                    {
                        uint _3978;
                        uint _3934;
                        uint _3936;
                        uint _3938;
                        uint _3940;
                        uint _3942;
                        uint _3944;
                        uint _3946;
                        uint _3948;
                        uint _3950;
                        uint _3952;
                        uint _3954;
                        uint _3956;
                        uint _3958;
                        uint _3960;
                        uint _3962;
                        uint _3964;
                        uint _3966;
                        uint _3968;
                        uint _3970;
                        uint _3972;
                        uint _3974;
                        uint _3976;
                        bool _11544;
                        uint _11606;
                        uint _11608;
                        uint _11610;
                        uint _11612;
                        uint _11614;
                        uint _11616;
                        uint _11618;
                        uint _11620;
                        uint _11622;
                        uint _11624;
                        uint _11626;
                        uint _11628;
                        uint _11630;
                        uint _11632;
                        uint _11634;
                        uint _11636;
                        uint _11638;
                        uint _11640;
                        uint _11642;
                        uint _11644;
                        uint _11646;
                        uint _11648;
                        uint _3931 = 0u;
                        uint _3933 = _3819;
                        uint _3935 = _3820;
                        uint _3937 = _3821;
                        uint _3939 = _2164;
                        uint _3941 = _2159;
                        uint _3943 = _2154;
                        uint _3945 = _3481;
                        uint _3947 = _3482;
                        uint _3949 = _3483;
                        uint _3951 = _3822;
                        uint _3953 = _3824;
                        uint _3955 = _3825;
                        uint _3957 = _3847;
                        uint _3959 = _3827;
                        uint _3961 = _3828;
                        uint _3963 = _3829;
                        uint _3965 = _3830;
                        uint _3967 = _3831;
                        uint _3969 = _3895;
                        uint _3971 = 0u;
                        uint _3973 = _3835;
                        uint _3975 = _3835;
                        uint _3977 = _3928;
                        uint _3979;
                        uint _3984;
                        bool _3985;
                        for (;;)
                        {
                            _3979 = (_3977);
                            _3984 = WaveActiveBitOr(heap_tex3du(min((_3915), NULL_SLOT)).Load(int4(uint3(_1123, _1124, _3979 + _3904), 0u)).x);
                            _3985 = _3984 == 0u;
                            if (_3985)
                            {
                                _3934 = _3933;
                                _3936 = _3935;
                                _3938 = _3937;
                                _3940 = _3939;
                                _3942 = _3941;
                                _3944 = _3943;
                                _3946 = _3945;
                                _3948 = _3947;
                                _3950 = _3949;
                                _3952 = _3951;
                                _3954 = _3953;
                                _3956 = _3955;
                                _3958 = _3957;
                                _3960 = _3959;
                                _3962 = _3961;
                                _3964 = _3963;
                                _3966 = _3965;
                                _3968 = _3967;
                                _3970 = _3969;
                                _3972 = _3971;
                                _3974 = _3973;
                                _3976 = _3975;
                            }
                            else
                            {
                                uint _3989;
                                uint _3991;
                                uint _3993;
                                uint _4007;
                                uint _4009;
                                uint _4011;
                                uint _4013;
                                uint _4017;
                                uint _4019;
                                uint _4021;
                                uint _4023;
                                uint _4025;
                                uint _4027;
                                uint _4029;
                                uint _4031;
                                uint _4033;
                                uint _3995;
                                uint _3997;
                                uint _3999;
                                uint _4001;
                                uint _4003;
                                uint _4005;
                                uint _4015;
                                bool _11543;
                                bool _11778;
                                uint _3986 = 0u;
                                uint _3988 = _3933;
                                uint _3990 = _3935;
                                uint _3992 = _3937;
                                uint _3994 = _3939;
                                uint _3996 = _3941;
                                uint _3998 = _3943;
                                uint _4000 = _3945;
                                uint _4002 = _3947;
                                uint _4004 = _3949;
                                uint _4006 = _3951;
                                uint _4008 = _3953;
                                uint _4010 = _3955;
                                uint _4012 = _3957;
                                uint _4014 = _3959;
                                uint _4016 = _3961;
                                uint _4018 = _3963;
                                uint _4020 = _3965;
                                uint _4022 = _3967;
                                uint _4024 = _3969;
                                uint _4026 = _3971;
                                uint _4028 = _3973;
                                uint _4030 = _3975;
                                uint _4032 = _3984;
                                uint _4034;
                                uint _4040;
                                uint _4048;
                                float _4062;
                                float _4063;
                                float _4064;
                                float _4067;
                                float _4068;
                                float _4069;
                                uint _4102;
                                uint _4111;
                                uint _4120;
                                uint _4129;
                                uint _4138;
                                float _4169;
                                float _4201;
                                float _4233;
                                bool _4294;
                                float _4315;
                                uint _4316;
                                float _4324;
                                uint _4325;
                                float _4332;
                                uint _4333;
                                for (;;)
                                {
                                    _4034 = (_4032);
                                    uint _4036 = firstbitlow(_4034);
                                    uint _4037 = _4036 + (_3979 << 5u);
                                    uint _4039 = _4037 << 1u;
                                    _4040 = _4037 * 9u;
                                    uint _4045 = (_4040 + 2u) << 4u;
                                    uint _4046 = (_4040 + 7u) << 4u;
                                    _4048 = 1u << ((_4036 & 31u) & 31u);
                                    uint _4057 = asuint(asfloat(march_k[179]));
                                    float4 _4061 = heap_buf(min((_4057), NULL_SLOT)).Load(min(_4039, 134217727u));
                                    _4062 = _4061.x;
                                    _4063 = _4061.y;
                                    _4064 = _4061.z;
                                    float4 _4066 = heap_buf(min((_4057), NULL_SLOT)).Load(min((_4039 | 1u), 134217727u));
                                    _4067 = _4066.x;
                                    _4068 = _4066.y;
                                    _4069 = _4066.z;
                                    _4102 = asuint(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4045 + 12u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)));
                                    _4111 = asuint(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4045 + 16u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)));
                                    _4120 = asuint(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4045 + 20u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)));
                                    _4129 = asuint(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4045 + 24u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)));
                                    _4138 = asuint(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4045 + 28u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)));
                                    float _4145 = asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + (_4046 & 4294967292u)), 2147483584u) >> 2u) * 4 + 0));
                                    float _4153 = asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4046 + 4u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0));
                                    float _4161 = asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4046 + 8u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0));
                                    _4169 = asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4046 + 12u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0));
                                    _4201 = asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4046 + 28u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0));
                                    _4233 = asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4046 + 44u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0));
                                    float _4257 = asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4046 + 56u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0));
                                    precise float _4268 = _3838 - asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + (_4045 & 4294967292u)), 2147483584u) >> 2u) * 4 + 0));
                                    precise float _4269 = _3837 - asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4045 + 4u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0));
                                    precise float _4270 = _3845 - asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4045 + 8u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0));
                                    precise float _4274 = _4161 * _4268;
                                    bool _4276 = _4268 == 0.0f;
                                    precise float _4279 = _4153 * _4268;
                                    precise float _4283 = _4145 * _4268;
                                    _4294 = ((_4138 >> 2u) & 1u) != 1u;
                                    float _4295 = asfloat(((_4257 < 0.0f) || (_4257 > 0.0f)) ? asuint(_4257) : 953267991u);
                                    precise float _4296 = _4295 + _4295;
                                    float _4297 = mad(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4046 + 40u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)), _4270, mad(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4046 + 24u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)), _4269, ((_4161 == 0.0f) || _4276) ? 0.0f : _4274));
                                    float _4298 = mad(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4046 + 36u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)), _4270, mad(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4046 + 20u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)), _4269, ((_4153 == 0.0f) || _4276) ? 0.0f : _4279));
                                    float _4299 = mad(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4046 + 32u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)), _4270, mad(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4046 + 16u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)), _4269, ((_4145 == 0.0f) || _4276) ? 0.0f : _4283));
                                    precise float _4300 = 1.0f / _4296;
                                    precise float _4302 = 4.0f * _4298;
                                    precise float _4305 = (-0.0f) - _4257;
                                    float _4306 = mad(_4305, _4298, mad(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4046 + 52u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)), _4297, 1.0f));
                                    precise float _4307 = _4306 * _4306;
                                    precise float _4310 = sqrt(mad(_4295, (_4298 == 0.0f) ? 0.0f : _4302, _4307)) - _4306;
                                    precise float _4311 = _4310 * _4300;
                                    _4315 = ((_4310 == 0.0f) || (_4300 == 0.0f)) ? 0.0f : _4311;
                                    _4316 = asuint(_4315);
                                    precise float _4319 = 1.0f / mad(_4315, _4257, 1.0f);
                                    precise float _4320 = _4297 * _4319;
                                    _4324 = ((_4297 == 0.0f) || (_4319 == 0.0f)) ? 0.0f : _4320;
                                    _4325 = asuint(_4324);
                                    precise float _4327 = 1.0f / mad(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4046 + 48u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)), _4324, mad(_4315, asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4046 + 60u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)), 1.0f));
                                    precise float _4328 = _4299 * _4327;
                                    _4332 = ((_4299 == 0.0f) || (_4327 == 0.0f)) ? 0.0f : _4328;
                                    _4333 = asuint(_4332);
                                    uint _4342;
                                    uint _4343;
                                    uint _4344;
                                    if (_4294)
                                    {
                                        precise float _4337 = _4315 * _4315;
                                        uint _4341 = asuint(sqrt(mad(_4332, _4332, mad(_4324, _4324, _4337))));
                                        _4342 = _4341;
                                        _4343 = _4341;
                                        _4344 = _4341;
                                    }
                                    else
                                    {
                                        _4342 = 2147483647u & _4325;
                                        _4343 = 2147483647u & _4316;
                                        _4344 = 2147483647u & _4333;
                                    }
                                    _4033 = _4048 ^ _4034;
                                    precise float _4346 = (-0.0f) - asfloat(_4344);
                                    precise float _4350 = (-0.0f) - asfloat(_4343);
                                    precise float _4355 = (-0.0f) - asfloat(_4342);
                                    float2 _4360 = spvUnpackHalf2x16((_4102 >> 16u) & 65535u);
                                    float _4361 = _4360.x;
                                    float _4362 = log2(clamp(mad(_4169, _4346, _4169), 0.0f, 1.0f));
                                    float2 _4366 = spvUnpackHalf2x16(_4102 & 65535u);
                                    float _4367 = _4366.x;
                                    float _4370 = log2(clamp(mad(_4201, _4350, _4201), 0.0f, 1.0f));
                                    float2 _4373 = spvUnpackHalf2x16((_4138 >> 16u) & 65535u);
                                    float _4374 = _4373.x;
                                    float _4384 = log2(clamp(mad(_4233, _4355, _4233), 0.0f, 1.0f));
                                    precise float _4385 = _4361 * _4362;
                                    precise float _4390 = _4367 * _4370;
                                    float _4396 = clamp(exp2(((_4361 == 0.0f) || (_4362 == 0.0f)) ? 0.0f : _4385), 0.0f, 1.0f);
                                    precise float _4397 = _4374 * _4384;
                                    float _4403 = clamp(exp2(((_4367 == 0.0f) || (_4370 == 0.0f)) ? 0.0f : _4390), 0.0f, 1.0f);
                                    float2 _4405 = spvUnpackHalf2x16(_4120 & 65535u);
                                    float _4406 = _4405.x;
                                    precise float _4407 = 0.0039215688593685626983642578125f * _4396;
                                    float _4410 = (_4396 == 0.0f) ? 0.0f : _4407;
                                    float _4412 = clamp(exp2(((_4374 == 0.0f) || (_4384 == 0.0f)) ? 0.0f : _4397), 0.0f, 1.0f);
                                    float2 _4414 = spvUnpackHalf2x16((_4120 >> 16u) & 65535u);
                                    float _4415 = _4414.x;
                                    float _4417 = float(asuint(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((((_4040 + 6u) << 4u) | 12u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0))) & 255u);
                                    precise float _4419 = _4410 * _4403;
                                    float _4423 = ((_4410 == 0.0f) || (_4403 == 0.0f)) ? 0.0f : _4419;
                                    precise float _4426 = _4423 * _4412;
                                    float _4430 = ((_4423 == 0.0f) || (_4412 == 0.0f)) ? 0.0f : _4426;
                                    precise float _4432 = _4417 * _4430;
                                    float _4436 = ((_4417 == 0.0f) || (_4430 == 0.0f)) ? 0.0f : _4432;
                                    uint _4438 = (_4040 + 4u) << 4u;
                                    uint _4550;
                                    if ((10000.0f <= _4415) || (0.0f == _4406))
                                    {
                                        _4550 = asuint(_4436);
                                    }
                                    else
                                    {
                                        uint _4447 = asuint(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + (_4438 & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)));
                                        uint _4456 = asuint(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4438 + 4u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)));
                                        uint _4465 = asuint(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4438 + 12u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)));
                                        precise float _4507 = (-1.0f) + _4436;
                                        float _4509 = clamp(mad(heap_tex3d(min((asuint(asfloat(march_k[180]))), NULL_SLOT)).SampleLevel(samp4, float3(mad(spvUnpackHalf2x16((_4447 >> 16u) & 65535u).x, _4332, spvUnpackHalf2x16(_4447 & 65535u).x), mad(spvUnpackHalf2x16((_4465 >> 16u) & 65535u).x, _4315, spvUnpackHalf2x16((_4456 >> 16u) & 65535u).x), mad(spvUnpackHalf2x16(_4465 & 65535u).x, _4324, spvUnpackHalf2x16(_4456 & 65535u).x)), 0.0f).x, _4415, _4406), 0.0f, 1.0f);
                                        precise float _4510 = 1.0f / _4509;
                                        uint _4511 = asuint(_4510);
                                        precise float _4512 = _4507 + _4509;
                                        uint _4516 = (_4511 >> 23u) & 255u;
                                        bool _4521 = _4516 == 255u;
                                        bool _4522 = (_4511 & 8388607u) == 0u;
                                        uint _4528 = _4521 ? 9u : ((_4516 == 0u) ? (_4522 ? 6u : 7u) : 8u);
                                        float _4542 = asfloat((((516u >> (((!_4522) && _4521) ? uint((_4511 & 4194304u) != 0u) : (((_4511 >> 31u) != 0u) ? (11u - _4528) : _4528))) & 1u) != 0u) ? (2147483647u & _4511) : _4511);
                                        precise float _4543 = _4542 * _4512;
                                        _4550 = asuint(clamp(((_4542 == 0.0f) || (_4512 == 0.0f)) ? 0.0f : _4543, 0.0f, 1.0f));
                                    }
                                    float _4554 = asfloat(_4550);
                                    precise float _4555 = _4062 * _4554;
                                    bool _4557 = _4554 == 0.0f;
                                    float _4559 = ((_4062 == 0.0f) || _4557) ? 0.0f : _4555;
                                    uint _4560 = asuint(_4559);
                                    precise float _4562 = _4063 * _4554;
                                    float _4565 = ((_4063 == 0.0f) || _4557) ? 0.0f : _4562;
                                    uint _4566 = asuint(_4565);
                                    precise float _4567 = _4064 * _4554;
                                    float _4570 = ((_4064 == 0.0f) || _4557) ? 0.0f : _4567;
                                    uint _4571 = asuint(_4570);
                                    precise float _4572 = _4067 * _4554;
                                    float _4575 = ((_4067 == 0.0f) || _4557) ? 0.0f : _4572;
                                    precise float _4577 = _4068 * _4554;
                                    float _4580 = ((_4068 == 0.0f) || _4557) ? 0.0f : _4577;
                                    precise float _4582 = _4069 * _4554;
                                    float _4585 = ((_4069 == 0.0f) || _4557) ? 0.0f : _4582;
                                    float _4593 = (((_4560 | _4566) & 2147483647u) == 0u) ? asfloat(_4560 & _4566) : max(_4559, _4565);
                                    uint _4595 = asuint(_4593);
                                    float _4601 = (((_4595 | _4571) & 2147483647u) == 0u) ? asfloat(_4595 & _4571) : max(_4593, _4570);
                                    float2 _4604 = spvUnpackHalf2x16(_4111 & 65535u);
                                    float _4605 = _4604.x;
                                    uint _4621 = asuint(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((((_4040 + 5u) << 4u) | 12u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0)));
                                    float _4624 = float((_4129 >> 8u) & 255u);
                                    float _4626 = float(_4129 & 255u);
                                    float _4633 = float(((_4138 >> 3u) & 31u) & 255u);
                                    float2 _4635 = spvUnpackHalf2x16((_4129 >> 16u) & 65535u);
                                    float _4636 = _4635.x;
                                    precise float _4637 = 0.0039215688593685626983642578125f * _4626;
                                    float _4639 = (_4626 == 0.0f) ? 0.0f : _4637;
                                    float _4641 = float(((_4138 >> 8u) & 31u) & 255u);
                                    precise float _4642 = 0.0039215688593685626983642578125f * _4624;
                                    float _4644 = (_4624 == 0.0f) ? 0.0f : _4642;
                                    precise float _4645 = _4605 * _4601;
                                    bool _4647 = _4601 == 0.0f;
                                    float _4649 = ((_4605 == 0.0f) || _4647) ? 0.0f : _4645;
                                    precise float _4651 = 0.0322580635547637939453125f * _4633;
                                    float _4654 = (_4633 == 0.0f) ? 0.0f : _4651;
                                    precise float _4655 = _4636 * _4601;
                                    float _4658 = ((_4636 == 0.0f) || _4647) ? 0.0f : _4655;
                                    precise float _4660 = 0.0322580635547637939453125f * _4641;
                                    precise float _4663 = _4644 * _4601;
                                    float _4666 = ((_4644 == 0.0f) || _4647) ? 0.0f : _4663;
                                    precise float _4668 = _4639 * _4601;
                                    float _4671 = ((_4639 == 0.0f) || _4647) ? 0.0f : _4668;
                                    float2 _4675 = spvUnpackHalf2x16(asuint(asfloat(heap_bab(min((_1062), NULL_SLOT)).Load<uint>((min((_1064 + ((_4438 + 8u) & 4294967292u)), 2147483584u) >> 2u) * 4 + 0))) & 65535u);
                                    float _4676 = _4675.x;
                                    float2 _4679 = spvUnpackHalf2x16(_4621 & 65535u);
                                    float _4680 = _4679.x;
                                    float2 _4682 = spvUnpackHalf2x16((_4621 >> 16u) & 65535u);
                                    float _4683 = _4682.x;
                                    precise float _4685 = _4680 * _4601;
                                    float _4688 = ((_4680 == 0.0f) || _4647) ? 0.0f : _4685;
                                    precise float _4690 = _4683 * _4601;
                                    float _4693 = ((_4683 == 0.0f) || _4647) ? 0.0f : _4690;
                                    precise float _4695 = _4676 * _4601;
                                    float _4698 = ((_4676 == 0.0f) || _4647) ? 0.0f : _4695;
                                    uint _4843;
                                    uint _4844;
                                    uint _4845;
                                    uint _4846;
                                    uint _4847;
                                    uint _4848;
                                    uint _4849;
                                    uint _4850;
                                    uint _4851;
                                    uint _4852;
                                    uint _4853;
                                    uint _4854;
                                    uint _4855;
                                    uint _4856;
                                    if ((_4138 & 3u) == 0u)
                                    {
                                        _3995 = _3994;
                                        _3997 = _3996;
                                        _3999 = _3998;
                                        _4001 = _4000;
                                        _4003 = _4002;
                                        _4005 = _4004;
                                        _4015 = _4014;
                                        _4843 = asuint(_4575);
                                        _4844 = asuint(_4580);
                                        _4845 = asuint(_4585);
                                        _4846 = asuint(_4601);
                                        _4847 = _4566;
                                        _4848 = _4571;
                                        _4849 = _4560;
                                        _4850 = asuint(_4649);
                                        _4851 = asuint(_4658);
                                        _4852 = asuint(_4666);
                                        _4853 = asuint(_4671);
                                        _4854 = asuint(_4688);
                                        _4855 = asuint(_4693);
                                        _4856 = asuint(_4698);
                                    }
                                    else
                                    {
                                        precise float _4700 = 1.0f - _4436;
                                        precise float _4702 = _4559 - asfloat(_4010);
                                        precise float _4704 = _4565 - asfloat(_4008);
                                        precise float _4706 = _4570 - asfloat(_4006);
                                        precise float _4708 = _4575 - asfloat(_3990);
                                        precise float _4710 = _4580 - asfloat(_3988);
                                        precise float _4712 = _4585 - asfloat(_3992);
                                        precise float _4714 = _4649 - asfloat(_4030);
                                        precise float _4716 = _4658 - asfloat(_4012);
                                        precise float _4718 = _4666 - asfloat(_4018);
                                        precise float _4720 = _4671 - asfloat(_4016);
                                        precise float _4722 = _4693 - asfloat(_4022);
                                        precise float _4724 = _4688 - asfloat(_4020);
                                        precise float _4726 = _4698 - asfloat(_4024);
                                        precise float _4728 = _4601 - asfloat(_4028);
                                        precise float _4729 = _4702 * _4436;
                                        bool _4731 = _4436 == 0.0f;
                                        precise float _4735 = _4704 * _4436;
                                        precise float _4740 = _4706 * _4436;
                                        float _4745 = asfloat(_4004);
                                        precise float _4746 = _4700 * _4745;
                                        bool _4747 = _4700 == 0.0f;
                                        float _4752 = asfloat(_4002);
                                        precise float _4753 = _4700 * _4752;
                                        float _4758 = asfloat(_4000);
                                        precise float _4759 = _4700 * _4758;
                                        float _4764 = asfloat(_3998);
                                        precise float _4765 = _4700 * _4764;
                                        float _4770 = asfloat(_3996);
                                        precise float _4771 = _4700 * _4770;
                                        float _4776 = asfloat(_3994);
                                        precise float _4777 = _4700 * _4776;
                                        float _4782 = asfloat(_4014);
                                        precise float _4783 = _4700 * _4782;
                                        precise float _4788 = _4708 * _4436;
                                        precise float _4793 = _4710 * _4436;
                                        precise float _4798 = _4712 * _4436;
                                        precise float _4803 = _4714 * _4436;
                                        precise float _4808 = _4716 * _4436;
                                        precise float _4813 = _4718 * _4436;
                                        precise float _4818 = _4720 * _4436;
                                        precise float _4823 = _4722 * _4436;
                                        precise float _4828 = _4724 * _4436;
                                        precise float _4833 = _4726 * _4436;
                                        precise float _4838 = _4728 * _4436;
                                        _3995 = asuint((_4747 || (_4776 == 0.0f)) ? 0.0f : _4777);
                                        _3997 = asuint((_4747 || (_4770 == 0.0f)) ? 0.0f : _4771);
                                        _3999 = asuint((_4747 || (_4764 == 0.0f)) ? 0.0f : _4765);
                                        _4001 = asuint((_4747 || (_4758 == 0.0f)) ? 0.0f : _4759);
                                        _4003 = asuint((_4747 || (_4752 == 0.0f)) ? 0.0f : _4753);
                                        _4005 = asuint((_4747 || (_4745 == 0.0f)) ? 0.0f : _4746);
                                        _4015 = asuint((_4747 || (_4782 == 0.0f)) ? 0.0f : _4783);
                                        _4843 = asuint(((_4708 == 0.0f) || _4731) ? 0.0f : _4788);
                                        _4844 = asuint(((_4710 == 0.0f) || _4731) ? 0.0f : _4793);
                                        _4845 = asuint(((_4712 == 0.0f) || _4731) ? 0.0f : _4798);
                                        _4846 = asuint(((_4728 == 0.0f) || _4731) ? 0.0f : _4838);
                                        _4847 = asuint(((_4704 == 0.0f) || _4731) ? 0.0f : _4735);
                                        _4848 = asuint(((_4706 == 0.0f) || _4731) ? 0.0f : _4740);
                                        _4849 = asuint(((_4702 == 0.0f) || _4731) ? 0.0f : _4729);
                                        _4850 = asuint(((_4714 == 0.0f) || _4731) ? 0.0f : _4803);
                                        _4851 = asuint(((_4716 == 0.0f) || _4731) ? 0.0f : _4808);
                                        _4852 = asuint(((_4718 == 0.0f) || _4731) ? 0.0f : _4813);
                                        _4853 = asuint(((_4720 == 0.0f) || _4731) ? 0.0f : _4818);
                                        _4854 = asuint(((_4724 == 0.0f) || _4731) ? 0.0f : _4828);
                                        _4855 = asuint(((_4722 == 0.0f) || _4731) ? 0.0f : _4823);
                                        _4856 = asuint(((_4726 == 0.0f) || _4731) ? 0.0f : _4833);
                                    }
                                    precise float _4859 = asfloat(_4006) + asfloat(_4848);
                                    _4007 = asuint(_4859);
                                    precise float _4862 = asfloat(_4008) + asfloat(_4847);
                                    _4009 = asuint(_4862);
                                    float _4863 = asfloat(_4026);
                                    precise float _4864 = _4863 - _4654;
                                    precise float _4865 = _4654 - _4863;
                                    precise float _4868 = asfloat(_4010) + asfloat(_4849);
                                    _4011 = asuint(_4868);
                                    precise float _4871 = asfloat(_4020) + asfloat(_4854);
                                    _4021 = asuint(_4871);
                                    precise float _4874 = asfloat(_4022) + asfloat(_4855);
                                    _4023 = asuint(_4874);
                                    precise float _4877 = asfloat(_4024) + asfloat(_4856);
                                    _4025 = asuint(_4877);
                                    precise float _4881 = asfloat(_4018) + asfloat(_4852);
                                    _4019 = asuint(_4881);
                                    precise float _4884 = asfloat(_4016) + asfloat(_4853);
                                    _4017 = asuint(_4884);
                                    precise float _4887 = asfloat(_4030) + asfloat(_4850);
                                    _4031 = asuint(_4887);
                                    precise float _4890 = asfloat(_4012) + asfloat(_4851);
                                    _4013 = asuint(_4890);
                                    precise float _4893 = asfloat(_3992) + asfloat(_4845);
                                    _3993 = asuint(_4893);
                                    precise float _4896 = asfloat(_3988) + asfloat(_4844);
                                    _3989 = asuint(_4896);
                                    precise float _4899 = asfloat(_3990) + asfloat(_4843);
                                    _3991 = asuint(_4899);
                                    precise float _4902 = asfloat(_4846) + asfloat(_4028);
                                    _4029 = asuint(_4902);
                                    _4027 = asuint(mad(mad((_4641 == 0.0f) ? 0.0f : _4660, _4864, _4865), _4436, _4863));
                                    if (_4034 == _4048)
                                    {
                                        _11778 = false;
                                        _11543 = false;
                                        break;
                                    }
                                    else
                                    {
                                        uint _3987 = _3986 + 1u;
                                        if (_3987 < 4096u)
                                        {
                                            _3986 = _3987;
                                            _3988 = _3989;
                                            _3990 = _3991;
                                            _3992 = _3993;
                                            _3994 = _3995;
                                            _3996 = _3997;
                                            _3998 = _3999;
                                            _4000 = _4001;
                                            _4002 = _4003;
                                            _4004 = _4005;
                                            _4006 = _4007;
                                            _4008 = _4009;
                                            _4010 = _4011;
                                            _4012 = _4013;
                                            _4014 = _4015;
                                            _4016 = _4017;
                                            _4018 = _4019;
                                            _4020 = _4021;
                                            _4022 = _4023;
                                            _4024 = _4025;
                                            _4026 = _4027;
                                            _4028 = _4029;
                                            _4030 = _4031;
                                            _4032 = _4033;
                                            continue;
                                        }
                                        else
                                        {
                                            _11778 = true;
                                            _11543 = true;
                                            break;
                                        }
                                    }
                                }
                                if (_11543)
                                {
                                    _11544 = _11778;
                                    _11606 = _789;
                                    _11608 = _789;
                                    _11610 = _789;
                                    _11612 = _789;
                                    _11614 = _789;
                                    _11616 = _789;
                                    _11618 = _789;
                                    _11620 = _789;
                                    _11622 = _789;
                                    _11624 = _789;
                                    _11626 = _789;
                                    _11628 = _789;
                                    _11630 = _789;
                                    _11632 = _789;
                                    _11634 = _789;
                                    _11636 = _789;
                                    _11638 = _789;
                                    _11640 = _789;
                                    _11642 = _789;
                                    _11644 = _789;
                                    _11646 = _789;
                                    _11648 = _789;
                                    break;
                                }
                                _3934 = _3989;
                                _3936 = _3991;
                                _3938 = _3993;
                                _3940 = _3995;
                                _3942 = _3997;
                                _3944 = _3999;
                                _3946 = _4001;
                                _3948 = _4003;
                                _3950 = _4005;
                                _3952 = _4007;
                                _3954 = _4009;
                                _3956 = _4011;
                                _3958 = _4013;
                                _3960 = _4015;
                                _3962 = _4017;
                                _3964 = _4019;
                                _3966 = _4021;
                                _3968 = _4023;
                                _3970 = _4025;
                                _3972 = _4027;
                                _3974 = _4029;
                                _3976 = _4031;
                            }
                            _3978 = _3979 + 1u;
                            if (_3978 > _3929)
                            {
                                _11544 = false;
                                _11606 = _3934;
                                _11608 = _3936;
                                _11610 = _3938;
                                _11612 = _3940;
                                _11614 = _3942;
                                _11616 = _3944;
                                _11618 = _3946;
                                _11620 = _3948;
                                _11622 = _3950;
                                _11624 = _3952;
                                _11626 = _3954;
                                _11628 = _3956;
                                _11630 = _3958;
                                _11632 = _3960;
                                _11634 = _3962;
                                _11636 = _3964;
                                _11638 = _3966;
                                _11640 = _3968;
                                _11642 = _3970;
                                _11644 = _3972;
                                _11646 = _3974;
                                _11648 = _3976;
                                break;
                            }
                            else
                            {
                                uint _3932 = _3931 + 1u;
                                if (_3932 < 4096u)
                                {
                                    _3931 = _3932;
                                    _3933 = _3934;
                                    _3935 = _3936;
                                    _3937 = _3938;
                                    _3939 = _3940;
                                    _3941 = _3942;
                                    _3943 = _3944;
                                    _3945 = _3946;
                                    _3947 = _3948;
                                    _3949 = _3950;
                                    _3951 = _3952;
                                    _3953 = _3954;
                                    _3955 = _3956;
                                    _3957 = _3958;
                                    _3959 = _3960;
                                    _3961 = _3962;
                                    _3963 = _3964;
                                    _3965 = _3966;
                                    _3967 = _3968;
                                    _3969 = _3970;
                                    _3971 = _3972;
                                    _3973 = _3974;
                                    _3975 = _3976;
                                    _3977 = _3978;
                                    continue;
                                }
                                else
                                {
                                    _11544 = true;
                                    _11606 = _3934;
                                    _11608 = _3936;
                                    _11610 = _3938;
                                    _11612 = _3940;
                                    _11614 = _3942;
                                    _11616 = _3944;
                                    _11618 = _3946;
                                    _11620 = _3948;
                                    _11622 = _3950;
                                    _11624 = _3952;
                                    _11626 = _3954;
                                    _11628 = _3956;
                                    _11630 = _3958;
                                    _11632 = _3960;
                                    _11634 = _3962;
                                    _11636 = _3964;
                                    _11638 = _3966;
                                    _11640 = _3968;
                                    _11642 = _3970;
                                    _11644 = _3972;
                                    _11646 = _3974;
                                    _11648 = _3976;
                                    break;
                                }
                            }
                        }
                        if (_11544)
                        {
                            _11540 = false;
                            _11560 = _789;
                            _11562 = _789;
                            _11564 = _789;
                            _11566 = _789;
                            _11568 = _789;
                            _11570 = _789;
                            _11572 = _789;
                            _11574 = _789;
                            _11576 = _789;
                            _11578 = _789;
                            _11580 = _789;
                            _11582 = _789;
                            _11584 = _789;
                            _11586 = _789;
                            _11588 = _789;
                            _11590 = _789;
                            _11592 = _789;
                            _11594 = _789;
                            _11596 = _789;
                            _11598 = _789;
                            _11600 = _789;
                            _11602 = _789;
                            _11604 = _789;
                            break;
                        }
                        _11717 = _11606;
                        _11719 = _11608;
                        _11721 = _11610;
                        _11723 = _11612;
                        _11725 = _11614;
                        _11727 = _11616;
                        _11729 = _11618;
                        _11731 = _11620;
                        _11733 = _11622;
                        _11735 = _11624;
                        _11737 = _11626;
                        _11739 = _11628;
                        _11741 = _11630;
                        _11743 = _11632;
                        _11745 = _11634;
                        _11747 = _11636;
                        _11749 = _11638;
                        _11751 = _11640;
                        _11753 = _11642;
                        _11755 = _11644;
                        _11757 = _11646;
                        _11759 = _11648;
                    }
                    _11718 = _11717;
                    _11720 = _11719;
                    _11722 = _11721;
                    _11724 = _11723;
                    _11726 = _11725;
                    _11728 = _11727;
                    _11730 = _11729;
                    _11732 = _11731;
                    _11734 = _11733;
                    _11736 = _11735;
                    _11738 = _11737;
                    _11740 = _11739;
                    _11742 = _11741;
                    _11744 = _11743;
                    _11746 = _11745;
                    _11748 = _11747;
                    _11750 = _11749;
                    _11752 = _11751;
                    _11754 = _11753;
                    _11756 = _11755;
                    _11758 = _11757;
                    _11760 = _11759;
                }
                _4909 = _11718;
                _4910 = _11720;
                _4911 = _11722;
                _4912 = _11724;
                _4913 = _11726;
                _4914 = _11728;
                _4915 = _11730;
                _4916 = _11732;
                _4917 = _11734;
                _4918 = _11736;
                _4919 = _11738;
                _4920 = _11740;
                _4921 = _11742;
                _4922 = _11744;
                _4923 = _11746;
                _4924 = _11748;
                _4925 = _11750;
                _4926 = _11752;
                _4927 = _11754;
                _4928 = _11756;
                _4929 = _11758;
                _4930 = _11760;
            }
            else
            {
                _4909 = _3819;
                _4910 = _3820;
                _4911 = _3821;
                _4912 = _2164;
                _4913 = _2159;
                _4914 = _2154;
                _4915 = _3481;
                _4916 = _3482;
                _4917 = _3483;
                _4918 = _3822;
                _4919 = _3824;
                _4920 = _3825;
                _4921 = _3847;
                _4922 = _3827;
                _4923 = _3828;
                _4924 = _3829;
                _4925 = _3830;
                _4926 = _3831;
                _4927 = _3895;
                _4928 = 0u;
                _4929 = _3835;
                _4930 = _3835;
            }
            float _4931 = asfloat(_4929);
            bool _4932 = 0.0f < _4931;
            precise float _4933 = 1.0f / _4931;
            float _4934 = _4932 ? _4933 : _4931;
            float _4935 = asfloat(_4921);
            precise float _4936 = _4934 * _4935;
            bool _4937 = _4934 == 0.0f;
            float _4941 = _4932 ? ((_4937 || (_4935 == 0.0f)) ? 0.0f : _4936) : _4935;
            float _4942 = asfloat(_4930);
            precise float _4943 = _4934 * _4942;
            float _4947 = _4932 ? ((_4937 || (_4942 == 0.0f)) ? 0.0f : _4943) : 1.0f;
            uint _4948 = asuint(_4947);
            float _4949 = asfloat(_4927);
            precise float _4950 = _4934 * _4949;
            float _4954 = _4932 ? ((_4937 || (_4949 == 0.0f)) ? 0.0f : _4950) : _4949;
            float _4955 = asfloat(_4926);
            precise float _4956 = _4934 * _4955;
            float _4960 = _4932 ? ((_4937 || (_4955 == 0.0f)) ? 0.0f : _4956) : _4955;
            float _4961 = asfloat(_4925);
            precise float _4962 = _4934 * _4961;
            float _4966 = _4932 ? ((_4937 || (_4961 == 0.0f)) ? 0.0f : _4962) : _4961;
            float _4967 = asfloat(_4923);
            precise float _4968 = _4934 * _4967;
            float _4972 = _4932 ? ((_4937 || (_4967 == 0.0f)) ? 0.0f : _4968) : _4967;
            float _4973 = asfloat(_4924);
            precise float _4974 = _4934 * _4973;
            float _4978 = _4932 ? ((_4937 || (_4973 == 0.0f)) ? 0.0f : _4974) : _4973;
            float _4979 = asfloat(_4922);
            precise float _4980 = _4934 * _4979;
            float _4984 = _4932 ? ((_4937 || (_4979 == 0.0f)) ? 0.0f : _4980) : _4979;
            float _4986 = clamp(mad(_3864.x, _1700, _3864.y), 0.0f, 1.0f);
            uint _5252;
            uint _5253;
            uint _5254;
            uint _5255;
            uint _5256;
            if (1.0f > _4986)
            {
                uint _11711;
                uint _11712;
                uint _11713;
                uint _11714;
                uint _11715;
                uint _11716;
                if (((0.0f < _4966) || (0.0f > _4966)) ? (!((0.0f < _4960) || (0.0f > _4960))) : true)
                {
                    _11711 = _4909;
                    _11712 = _4910;
                    _11713 = _4911;
                    _11714 = _4918;
                    _11715 = _4919;
                    _11716 = _4920;
                }
                else
                {
                    precise float _4996 = 1.0f / _4966;
                    uint _5000 = min((_129 + 480u), 2147483584u) >> 2u;
                    float4 _5008 = asfloat(uint4(_789, _789, march_k[181], march_k[182]));
                    float _5009 = _5008.z;
                    float _5010 = _5008.w;
                    precise float _5011 = _5009 * _1732;
                    bool _5012 = _5009 == 0.0f;
                    float _5014 = (_5012 || _1739) ? 0.0f : _5011;
                    uint _5015 = asuint(_3864.z) * 3u;
                    precise float _5016 = _5009 * _1731;
                    float _5018 = (_5012 || _1735) ? 0.0f : _5016;
                    precise float _5020 = _5010 * _1733;
                    float _5024 = ((_5010 == 0.0f) || (_1733 == 0.0f)) ? 0.0f : _5020;
                    precise float _5033 = _3886 * _4954;
                    bool _5035 = _4954 == 0.0f;
                    float _5037 = ((_3886 == 0.0f) || _5035) ? 0.0f : _5033;
                    uint _5039 = ((uint((uint64_t(_5015) | (uint64_t(uint(int(_5015) >> int(31u))) << 32ull)) << 2ull) + 19812u) - 19796u) >> 2u;
                    uint _5044 = _5015 + 1u;
                    precise float _5045 = _3869 + (-1.0f);
                    precise float _5047 = _3887 * _4954;
                    float _5050 = ((_3887 == 0.0f) || _5035) ? 0.0f : _5047;
                    precise float _5057 = _3888 * _4954;
                    float _5060 = ((_3888 == 0.0f) || _5035) ? 0.0f : _5057;
                    precise float _5062 = _5045 * _5037;
                    bool _5063 = _5045 == 0.0f;
                    bool _5064 = _5037 == 0.0f;
                    uint _5068 = ((uint((uint64_t(_5044) | (uint64_t(uint(int(_5044) >> int(31u))) << 32ull)) << 2ull) + 19812u) - 19796u) >> 2u;
                    uint _5073 = _5015 + 2u;
                    precise float _5074 = _5045 * _5050;
                    bool _5075 = _5050 == 0.0f;
                    precise float _5079 = (-0.0f) - ((_5063 || _5064) ? 0.0f : _5062);
                    precise float _5087 = _5045 * _5060;
                    bool _5088 = _5060 == 0.0f;
                    precise float _5092 = _3869 * _5037;
                    bool _5093 = _3869 == 0.0f;
                    uint _5097 = ((uint((uint64_t(_5073) | (uint64_t(uint(int(_5073) >> int(31u))) << 32ull)) << 2ull) + 19812u) - 19796u) >> 2u;
                    uint _5102 = _5015 + 3u;
                    precise float _5103 = _3869 * _5050;
                    precise float _5107 = _3869 * _5060;
                    precise float _5116 = (-0.0f) - ((_5093 || _5064) ? 0.0f : _5092);
                    precise float _5119 = (-0.0f) - ((_5063 || _5075) ? 0.0f : _5074);
                    uint _5122 = ((uint((uint64_t(_5102) | (uint64_t(uint(int(_5102) >> int(31u))) << 32ull)) << 2ull) + 19812u) - 19796u) >> 2u;
                    uint _5127 = _5015 + 4u;
                    precise float _5128 = (-0.0f) - ((_5093 || _5075) ? 0.0f : _5103);
                    precise float _5131 = (-0.0f) - ((_5063 || _5088) ? 0.0f : _5087);
                    precise float _5139 = (-0.0f) - ((_5093 || _5088) ? 0.0f : _5107);
                    uint _5142 = _5015 + 5u;
                    uint _5144 = ((uint((uint64_t(_5127) | (uint64_t(uint(int(_5127) >> int(31u))) << 32ull)) << 2ull) + 19812u) - 19796u) >> 2u;
                    uint _5164 = ((uint((uint64_t(_5142) | (uint64_t(uint(int(_5142) >> int(31u))) << 32ull)) << 2ull) + 19812u) - 19796u) >> 2u;
                    uint _5183 = asuint(asfloat(march_k[180]));
                    float4 _5188 = heap_tex3d(min((_5183), NULL_SLOT)).SampleLevel(samp4, float3(mad(asfloat(_78[(_5039 > 74u) ? 74u : _5039]), _4954, mad(_5014, 4.0f, _5116)), mad(asfloat(_78[(_5068 > 74u) ? 74u : _5068]), _4954, mad(_5018, 4.0f, _5128)), mad(asfloat(_78[(_5097 > 74u) ? 74u : _5097]), _4954, mad(_5024, 4.0f, _5139))), 0.0f);
                    float _5190 = _5188.x;
                    precise float _5194 = _5190 - _4960;
                    precise float _5195 = heap_tex3d(min((_5183), NULL_SLOT)).SampleLevel(samp4, float3(mad(asfloat(_78[(_5122 > 74u) ? 74u : _5122]), _4954, mad(_5014, 4.0f, _5079)), mad(asfloat(_78[(_5144 > 74u) ? 74u : _5144]), _4954, mad(_5018, 4.0f, _5119)), mad(asfloat(_78[(_5164 > 74u) ? 74u : _5164]), _4954, mad(_5024, 4.0f, _5131))), 0.0f).x - _5190;
                    float _5196 = mad(_3869, _5195, _5194);
                    precise float _5197 = _5196 * _4996;
                    float _5202 = clamp(((_5196 == 0.0f) || (_4996 == 0.0f)) ? 0.0f : _5197, 0.0f, 1.0f);
                    precise float _5203 = _5202 * _5202;
                    precise float _5204 = (-2.0f) * _5202;
                    precise float _5205 = _5204 + 3.0f;
                    precise float _5207 = _5203 * _5205;
                    precise float _5212 = (-0.0f) - _5203;
                    float _5214 = mad(mad(_5212, _5205, 1.0f), _4986, ((_5203 == 0.0f) || (_5205 == 0.0f)) ? 0.0f : _5207);
                    float _5215 = asfloat(_4920);
                    precise float _5216 = _5214 * _5215;
                    bool _5217 = _5214 == 0.0f;
                    float _5222 = asfloat(_4919);
                    precise float _5223 = _5214 * _5222;
                    float _5228 = asfloat(_4918);
                    precise float _5229 = _5214 * _5228;
                    float _5234 = asfloat(_4910);
                    precise float _5235 = _5214 * _5234;
                    float _5240 = asfloat(_4909);
                    precise float _5241 = _5214 * _5240;
                    float _5246 = asfloat(_4911);
                    precise float _5247 = _5214 * _5246;
                    _11711 = asuint((_5217 || (_5240 == 0.0f)) ? 0.0f : _5241);
                    _11712 = asuint((_5217 || (_5234 == 0.0f)) ? 0.0f : _5235);
                    _11713 = asuint((_5217 || (_5246 == 0.0f)) ? 0.0f : _5247);
                    _11714 = asuint((_5217 || (_5228 == 0.0f)) ? 0.0f : _5229);
                    _11715 = asuint((_5217 || (_5222 == 0.0f)) ? 0.0f : _5223);
                    _11716 = asuint((_5217 || (_5215 == 0.0f)) ? 0.0f : _5216);
                }
                _5252 = _11711;
                _5253 = _11712;
                _5254 = _11713;
                _5255 = _11714;
                _5256 = _11715;
                _1699 = _11716;
            }
            else
            {
                _5252 = _4909;
                _5253 = _4910;
                _5254 = _4911;
                _5255 = _4918;
                _5256 = _4919;
                _1699 = _4920;
            }
            uint _5266 = asuint(asfloat(march_k[183]));
            bool _5268 = (_5266 >> 31u) != 0u;
            uint _5269 = min(_5268 ? HEAP_VIEW_SLOT : _5266, NULL_SLOT);
            uint _5271 = _5268 ? (_5266 << 4u) : 0u;
            uint _5276 = min((_5271 + 528u), 2147483584u) >> 2u;
            float4 _5289 = asfloat(uint4(march_k[184], march_k[185], march_k[186], march_k[187]));
            float _5290 = _5289.x;
            uint _5296 = min((_5271 + 544u), 2147483584u) >> 2u;
            float4 _5309 = asfloat(uint4(march_k[188], march_k[189], march_k[190], march_k[191]));
            float _5310 = _5309.x;
            uint _5317 = min((_5271 + 560u), 2147483584u) >> 2u;
            float4 _5330 = asfloat(uint4(march_k[192], march_k[193], march_k[194], march_k[195]));
            float _5331 = _5330.x;
            precise float _5335 = _5290 * _3838;
            bool _5337 = _3838 == 0.0f;
            precise float _5340 = _5310 * _3838;
            precise float _5344 = _5331 * _3838;
            precise float _5354 = _5289.w + mad(_5289.z, _3845, mad(_5289.y, _3837, ((_5290 == 0.0f) || _5337) ? 0.0f : _5335));
            precise float _5355 = _5309.w + mad(_5309.z, _3845, mad(_5309.y, _3837, ((_5310 == 0.0f) || _5337) ? 0.0f : _5340));
            precise float _5356 = _5330.w + mad(_5330.z, _3845, mad(_5330.y, _3837, ((_5331 == 0.0f) || _5337) ? 0.0f : _5344));
            float _5357 = mad(_5354, 2.0f, -1.0f);
            float _5359 = mad(_5355, 2.0f, -1.0f);
            uint _5365 = 2147483647u & asuint(_5357);
            uint _5366 = 2147483647u & asuint(_5359);
            uint _5405;
            uint _5406;
            uint _5407;
            uint _5408;
            if ((abs(_5359) > 1.0f) || (abs(_5357) > 1.0f))
            {
                _5405 = 1065353216u;
                _5406 = 0u;
                _5407 = 0u;
                _5408 = 0u;
            }
            else
            {
                float4 _5380 = heap_tex2d(min((asuint(asfloat(march_k[196]))), NULL_SLOT)).SampleLevel(samp0, float2(_5354, _5355), 1.0f);
                precise float _5397 = (-0.89999997615814208984375f) + ((((_5365 | _5366) & 2147483647u) == 0u) ? asfloat(_5365 & _5366) : max(asfloat(_5365), asfloat(_5366)));
                precise float _5399 = 10.0f * _5397;
                _5405 = asuint(clamp((_5397 == 0.0f) ? 0.0f : _5399, 0.0f, 1.0f));
                _5406 = asuint(_5380.x);
                _5407 = asuint(_5380.y);
                _5408 = asuint(_5380.z);
            }
            precise float _5411 = (-0.0f) - asfloat(_5406);
            float _5412 = mad(asfloat(_5407), _5356, _5411);
            float _5417 = ((asuint(_5412) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5412);
            uint _5421 = _5408 | asuint(_5417);
            float _5425 = ((_5421 & 2147483647u) == 0u) ? asfloat(_5421) : min(asfloat(_5408), _5417);
            precise float _5426 = (-1.44269502162933349609375f) * _5425;
            uint _5432 = min((_129 + 1088u), 2147483584u) >> 2u;
            float3 _5440 = asfloat(uint3(_789, march_k[197], march_k[198]));
            uint _5446 = min((_129 + 2960u), 2147483584u) >> 2u;
            float4 _5454 = asfloat(uint4(_789, _789, march_k[199], march_k[200]));
            precise float _5468 = _5440.y + exp2((_5425 == 0.0f) ? 0.0f : _5426);
            float _5471 = clamp(mad(_1700, _5454.z, _5454.w), 0.0f, 1.0f);
            bool _5472 = asuint(asfloat(uint4(_789, _789, _789, march_k[201])).w) == 0u;
            float _5477 = clamp(((asuint(_5468) & 2147483647u) == 0u) ? _5468 : max(_5468, _5468), 0.0f, 1.0f);
            precise float _5478 = 1.0f - _5468;
            float _5479 = clamp(_5478, 0.0f, 1.0f);
            precise float _5480 = _5471 * _4947;
            bool _5482 = _4947 == 0.0f;
            float _5484 = ((_5471 == 0.0f) || _5482) ? 0.0f : _5480;
            uint _5485 = asuint(_5484);
            precise float _5486 = _5440.z - _5477;
            float _5487 = asfloat(_5405);
            precise float _5488 = _5479 * _5487;
            float _5493 = mad(_5486, _5487, _5477);
            uint _7003;
            uint _7004;
            uint _7005;
            uint _7006;
            uint _7007;
            uint _7008;
            if (_5472)
            {
                _7003 = 1065353216u;
                _7004 = 1065353216u;
                _7005 = 1065353216u;
                _7006 = _5485;
                _7007 = _5485;
                _7008 = _5485;
            }
            else
            {
                uint _11680;
                uint _11683;
                uint _11686;
                uint _11689;
                uint _11692;
                uint _11695;
                if (_1300 > _1723)
                {
                    precise float _5495 = (-16.0f) + _1700;
                    precise float _5497 = 0.071428574621677398681640625f * _5495;
                    uint _5509 = asuint(asfloat(march_k[202]));
                    bool _5511 = (_5509 >> 31u) != 0u;
                    uint _5512 = min(_5511 ? HEAP_VIEW_SLOT : _5509, NULL_SLOT);
                    uint _5524 = _5511 ? (_5509 << 4u) : asuint(asfloat(march_k[203]));
                    uint _5525 = 272u + _5524;
                    uint _5534 = 276u + _5524;
                    uint _5543 = 280u + _5524;
                    uint _5562 = asuint(asfloat(uint2(_789, march_k[204])).y);
                    float3 _5571 = asfloat(uint3(_789, _789, march_k[205]));
                    float _5572 = _5571.z;
                    precise float _5573 = (-0.0f) - asfloat(march_k[206]);
                    precise float _5574 = _1218 * _5573;
                    bool _5578 = _5562 != 0u;
                    precise float _5579 = _5572 + _5572;
                    precise float _5580 = (-0.0f) - asfloat(march_k[207]);
                    precise float _5583 = 0.5f - _5579;
                    precise float _5584 = (-0.0f) - asfloat(march_k[208]);
                    float _5585 = mad(_1226, _5584, mad(_1222, _5580, (_1359 || (_5573 == 0.0f)) ? 0.0f : _5574));
                    uint _5587 = min(_5271, 2147483584u) >> 2u;
                    float3 _5597 = asfloat(uint3(march_k[209], march_k[210], march_k[211]));
                    float _5598 = _5597.x;
                    float _5599 = _5597.y;
                    float _5600 = _5597.z;
                    uint _5603 = min((_5271 + 16u), 2147483584u) >> 2u;
                    float3 _5613 = asfloat(uint3(march_k[212], march_k[213], march_k[214]));
                    float _5614 = _5613.x;
                    float _5615 = _5613.y;
                    float _5616 = _5613.z;
                    uint _5619 = min((_5271 + 32u), 2147483584u) >> 2u;
                    float3 _5629 = asfloat(uint3(march_k[215], march_k[216], march_k[217]));
                    float _5630 = _5629.x;
                    float _5631 = _5629.y;
                    float _5632 = _5629.z;
                    precise float _5633 = _5585 * _5585;
                    precise float _5639 = _1329 + (-2.0f);
                    precise float _5640 = (-0.0f) - mad(mad(_5633, -0.698131024837493896484375f, -0.872663974761962890625f), _5585, 1.57079637050628662109375f);
                    precise float _5641 = 0.3183098733425140380859375f * _5640;
                    precise float _5645 = ((_5640 == 0.0f) ? 0.0f : _5641) + 1.0f;
                    float _5646 = clamp(_5645, 0.0f, 1.0f);
                    precise float _5647 = _5598 * _3838;
                    bool _5648 = _5598 == 0.0f;
                    precise float _5651 = _5599 * _3838;
                    bool _5652 = _5599 == 0.0f;
                    precise float _5655 = _5600 * _3838;
                    bool _5656 = _5600 == 0.0f;
                    uint _5666 = min((_5271 + 144u), 2147483584u) >> 2u;
                    float3 _5676 = asfloat(uint3(march_k[218], march_k[219], march_k[220]));
                    float _5677 = _5676.x;
                    float _5678 = _5676.y;
                    float _5679 = _5676.z;
                    uint _5682 = min((_5271 + 160u), 2147483584u) >> 2u;
                    float3 _5692 = asfloat(uint3(march_k[221], march_k[222], march_k[223]));
                    float _5693 = _5692.x;
                    float _5694 = _5692.y;
                    float _5695 = _5692.z;
                    uint _5698 = min((_5271 + 176u), 2147483584u) >> 2u;
                    float3 _5708 = asfloat(uint3(march_k[224], march_k[225], march_k[226]));
                    float _5709 = _5708.x;
                    float _5710 = _5708.y;
                    float _5711 = _5708.z;
                    uint _5714 = min((_5271 + 192u), 2147483584u) >> 2u;
                    float3 _5724 = asfloat(uint3(march_k[227], march_k[228], march_k[229]));
                    float _5725 = _5724.x;
                    float _5726 = _5724.y;
                    float _5727 = _5724.z;
                    uint _5731 = min((_5271 + 208u), 2147483584u) >> 2u;
                    float3 _5741 = asfloat(uint3(march_k[230], march_k[231], march_k[232]));
                    float _5742 = _5741.x;
                    uint _5743 = asuint(_5742);
                    float _5744 = _5741.y;
                    uint _5745 = asuint(_5744);
                    float _5746 = _5741.z;
                    uint _5747 = asuint(_5746);
                    uint _5750 = min((_5271 + 224u), 2147483584u) >> 2u;
                    float3 _5760 = asfloat(uint3(march_k[233], march_k[234], march_k[235]));
                    float _5761 = _5760.x;
                    float _5762 = _5760.y;
                    float _5763 = _5760.z;
                    uint _5767 = min((_5271 + 240u), 2147483584u) >> 2u;
                    float3 _5777 = asfloat(uint3(march_k[236], march_k[237], march_k[238]));
                    float _5778 = _5777.x;
                    float _5779 = _5777.y;
                    float _5780 = _5777.z;
                    uint _5783 = min((_5271 + 256u), 2147483584u) >> 2u;
                    float3 _5793 = asfloat(uint3(march_k[239], march_k[240], march_k[241]));
                    float _5794 = _5793.x;
                    float _5795 = _5793.y;
                    float _5796 = _5793.z;
                    precise float _5797 = (-0.0f) - _5646;
                    float _5799 = mad(_5630, _3845, mad(_5614, _3837, (_5648 || _5337) ? 0.0f : _5647));
                    float _5800 = mad(_5631, _3845, mad(_5615, _3837, (_5652 || _5337) ? 0.0f : _5651));
                    float _5801 = mad(_5632, _3845, mad(_5616, _3837, (_5656 || _5337) ? 0.0f : _5655));
                    float _5803 = round(mad(mad(_5797, _5639, -1.0f), clamp((_5495 == 0.0f) ? 0.0f : _5497, 0.0f, 1.0f), mad(_5646, _5639, 2.0f)));
                    uint _5804 = asuint(_5803);
                    float _5811 = (((1065353216u | _5804) & 2147483647u) == 0u) ? asfloat(1065353216u & _5804) : max(1.0f, _5803);
                    float _5813 = mad(_5677, _5799, _5742);
                    float _5815 = mad(_5678, _5800, _5744);
                    float _5817 = mad(_5679, _5801, _5746);
                    float _5819 = abs(_5813);
                    float _5820 = abs(_5815);
                    uint _5822 = asuint(_5819);
                    uint _5823 = asuint(_5820);
                    float _5829 = (((_5822 | _5823) & 2147483647u) == 0u) ? asfloat(_5822 & _5823) : max(_5819, _5820);
                    uint _5830 = asuint(_5829);
                    uint _5853;
                    if (_5562 == 0u)
                    {
                        _5853 = _5830;
                    }
                    else
                    {
                        precise float _5831 = (-0.5f) + _5817;
                        precise float _5833 = (-0.4000000059604644775390625f) + abs(_5831);
                        float _5839 = ((asuint(_5833) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5833);
                        precise float _5840 = 5.000000476837158203125f * _5839;
                        float _5843 = (_5839 == 0.0f) ? 0.0f : _5840;
                        uint _5844 = asuint(_5843);
                        _5853 = asuint((((_5844 | _5830) & 2147483647u) == 0u) ? asfloat(_5844 & _5830) : max(_5843, _5829));
                    }
                    uint _5868;
                    if (_5583 > asfloat(_5853))
                    {
                        uint _5856 = 1324u + _287;
                        _5868 = (asuint(asfloat(march_k[242])) == 1065353216u) ? 9u : 8u;
                    }
                    else
                    {
                        _5868 = 8u;
                    }
                    float _5869 = mad(_5693, _5799, _5761);
                    float _5871 = mad(_5694, _5800, _5762);
                    float _5873 = mad(_5695, _5801, _5763);
                    float _5875 = abs(_5869);
                    float _5876 = abs(_5871);
                    uint _5878 = asuint(_5875);
                    uint _5879 = asuint(_5876);
                    float _5885 = (((_5878 | _5879) & 2147483647u) == 0u) ? asfloat(_5878 & _5879) : max(_5875, _5876);
                    uint _5886 = asuint(_5885);
                    uint _5907;
                    if (_5578)
                    {
                        precise float _5887 = (-0.5f) + _5873;
                        precise float _5889 = (-0.4000000059604644775390625f) + abs(_5887);
                        float _5894 = ((asuint(_5889) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5889);
                        precise float _5895 = 5.000000476837158203125f * _5894;
                        float _5897 = (_5894 == 0.0f) ? 0.0f : _5895;
                        uint _5898 = asuint(_5897);
                        _5907 = asuint((((_5898 | _5886) & 2147483647u) == 0u) ? asfloat(_5898 & _5886) : max(_5897, _5885));
                    }
                    else
                    {
                        _5907 = _5886;
                    }
                    uint _5911 = (_5583 > asfloat(_5907)) ? (2u | _5868) : _5868;
                    float _5912 = mad(_5709, _5799, _5778);
                    float _5914 = mad(_5710, _5800, _5779);
                    float _5916 = mad(_5711, _5801, _5780);
                    float _5918 = abs(_5912);
                    float _5919 = abs(_5914);
                    uint _5921 = asuint(_5918);
                    uint _5922 = asuint(_5919);
                    float _5928 = (((_5921 | _5922) & 2147483647u) == 0u) ? asfloat(_5921 & _5922) : max(_5918, _5919);
                    uint _5929 = asuint(_5928);
                    uint _5950;
                    if (_5578)
                    {
                        precise float _5930 = (-0.5f) + _5916;
                        precise float _5932 = (-0.4000000059604644775390625f) + abs(_5930);
                        float _5937 = ((asuint(_5932) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5932);
                        precise float _5938 = 5.000000476837158203125f * _5937;
                        float _5940 = (_5937 == 0.0f) ? 0.0f : _5938;
                        uint _5941 = asuint(_5940);
                        _5950 = asuint((((_5941 | _5929) & 2147483647u) == 0u) ? asfloat(_5941 & _5929) : max(_5940, _5928));
                    }
                    else
                    {
                        _5950 = _5929;
                    }
                    float _5955 = mad(_5726, _5800, _5795);
                    float _5957 = mad(_5725, _5799, _5794);
                    float _5959 = mad(_5727, _5801, _5796);
                    float _5961 = abs(_5957);
                    float _5962 = abs(_5955);
                    uint _5964 = asuint(_5961);
                    uint _5965 = asuint(_5962);
                    float _5971 = (((_5964 | _5965) & 2147483647u) == 0u) ? asfloat(_5964 & _5965) : max(_5961, _5962);
                    uint _5972 = asuint(_5971);
                    uint _5993;
                    if (_5578)
                    {
                        precise float _5973 = (-0.5f) + _5959;
                        precise float _5975 = (-0.4000000059604644775390625f) + abs(_5973);
                        float _5980 = ((asuint(_5975) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5975);
                        precise float _5981 = 5.000000476837158203125f * _5980;
                        float _5983 = (_5980 == 0.0f) ? 0.0f : _5981;
                        uint _5984 = asuint(_5983);
                        _5993 = asuint((((_5984 | _5972) & 2147483647u) == 0u) ? asfloat(_5984 & _5972) : max(_5983, _5971));
                    }
                    else
                    {
                        _5993 = _5972;
                    }
                    uint _5994 = firstbitlow((_5583 > asfloat(_5950)) ? (4u | _5911) : _5911);
                    bool _5995 = 1u == _5994;
                    bool _5996 = 2u == _5994;
                    bool _5997 = 3u == _5994;
                    precise float _6002 = 0.5f + float(int(_5994));
                    uint _6005 = _5996 ? asuint(_5916) : (_5995 ? asuint(_5873) : asuint(_5817));
                    uint _6007 = _5997 ? asuint(_5957) : (_5996 ? asuint(_5912) : (_5995 ? asuint(_5869) : asuint(_5813)));
                    uint _6008 = _5997 ? asuint(_5959) : _6005;
                    precise float _6010 = _6002 + asfloat(_5997 ? asuint(_5955) : (_5996 ? asuint(_5914) : (_5995 ? asuint(_5871) : asuint(_5815))));
                    precise float _6012 = 0.5f + asfloat(_6007);
                    uint _6013 = asuint(_6012);
                    precise float _6014 = 0.25f * _6010;
                    float _6016 = (_6010 == 0.0f) ? 0.0f : _6014;
                    uint _6017 = asuint(_6016);
                    bool _6018 = 1.0f < _5811;
                    uint _6862;
                    uint _6863;
                    uint _6864;
                    uint _6865;
                    uint _6866;
                    uint _6867;
                    uint _6868;
                    uint _6869;
                    uint _6870;
                    uint _6871;
                    uint _6872;
                    uint _6873;
                    if (_6018)
                    {
                        precise float _6019 = _1721 + _1700;
                        precise float _6023 = 1.0f / _5811;
                        precise float _6026 = _722 + mad(_1700, _599, _872);
                        precise float _6028 = _723 + mad(_1700, _600, _825);
                        precise float _6029 = _722 + mad(_6019, _599, _872);
                        precise float _6030 = _723 + mad(_6019, _600, _825);
                        precise float _6031 = _724 + mad(_6019, _601, _827);
                        precise float _6032 = _724 + mad(_1700, _601, _827);
                        precise float _6033 = _1173 * _6023;
                        bool _6035 = _6023 == 0.0f;
                        float _6037 = ((_1173 == 0.0f) || _6035) ? 0.0f : _6033;
                        precise float _6038 = _5598 * _6026;
                        bool _6039 = _6026 == 0.0f;
                        precise float _6042 = _5599 * _6026;
                        precise float _6045 = _5600 * _6026;
                        precise float _6048 = _5598 * _6029;
                        bool _6049 = _6029 == 0.0f;
                        precise float _6052 = _5599 * _6029;
                        precise float _6055 = _5600 * _6029;
                        float _6064 = mad(_5630, _6032, mad(_5614, _6028, (_5648 || _6039) ? 0.0f : _6038));
                        float _6066 = mad(_5631, _6032, mad(_5615, _6028, (_5652 || _6039) ? 0.0f : _6042));
                        precise float _6068 = (-1.0f) + _1173;
                        float _6070 = mad(_5632, _6032, mad(_5616, _6028, (_5656 || _6039) ? 0.0f : _6045));
                        precise float _6071 = mad(_5630, _6031, mad(_5614, _6030, (_5648 || _6049) ? 0.0f : _6048)) - _6064;
                        uint _6072 = asuint(_6071);
                        precise float _6073 = mad(_5631, _6031, mad(_5615, _6030, (_5652 || _6049) ? 0.0f : _6052)) - _6066;
                        precise float _6074 = _6068 + _5811;
                        uint _6075 = asuint(_6074);
                        precise float _6076 = mad(_5632, _6031, mad(_5616, _6030, (_5656 || _6049) ? 0.0f : _6055)) - _6070;
                        float _6077 = mad(_6037, _6071, _6064);
                        uint _6078 = asuint(_6077);
                        float _6079 = mad(_6037, _6073, _6066);
                        precise float _6080 = _6074 * _6023;
                        float _6083 = ((_6074 == 0.0f) || _6035) ? 0.0f : _6080;
                        float _6084 = mad(_6037, _6076, _6070);
                        uint _6085 = asuint(_6084);
                        float _6086 = mad(_5677, _6077, _5742);
                        float _6088 = mad(_5678, _6079, _5744);
                        float _6090 = mad(_6083, _6071, _6064);
                        float _6091 = mad(_6083, _6073, _6066);
                        float _6092 = mad(_6083, _6076, _6070);
                        float _6093 = mad(_5679, _6084, _5746);
                        float _6095 = abs(_6086);
                        float _6096 = abs(_6088);
                        uint _6098 = asuint(_6095);
                        uint _6099 = asuint(_6096);
                        float _6105 = (((_6098 | _6099) & 2147483647u) == 0u) ? asfloat(_6098 & _6099) : max(_6095, _6096);
                        uint _6106 = asuint(_6105);
                        uint _6127;
                        if (_5578)
                        {
                            precise float _6107 = (-0.5f) + _6093;
                            precise float _6109 = (-0.4000000059604644775390625f) + abs(_6107);
                            float _6114 = ((asuint(_6109) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6109);
                            precise float _6115 = 5.000000476837158203125f * _6114;
                            float _6117 = (_6114 == 0.0f) ? 0.0f : _6115;
                            uint _6118 = asuint(_6117);
                            _6127 = asuint((((_6118 | _6106) & 2147483647u) == 0u) ? asfloat(_6118 & _6106) : max(_6117, _6105));
                        }
                        else
                        {
                            _6127 = _6106;
                        }
                        uint _6141;
                        if (_5583 > asfloat(_6127))
                        {
                            uint _6130 = 1324u + _287;
                            _6141 = (asuint(asfloat(march_k[243])) == 1065353216u) ? 9u : 8u;
                        }
                        else
                        {
                            _6141 = 8u;
                        }
                        float _6142 = mad(_5693, _6077, _5761);
                        float _6144 = mad(_5694, _6079, _5762);
                        float _6146 = mad(_5695, _6084, _5763);
                        float _6148 = abs(_6142);
                        float _6149 = abs(_6144);
                        uint _6151 = asuint(_6148);
                        uint _6152 = asuint(_6149);
                        float _6158 = (((_6151 | _6152) & 2147483647u) == 0u) ? asfloat(_6151 & _6152) : max(_6148, _6149);
                        uint _6159 = asuint(_6158);
                        uint _6180;
                        if (_5578)
                        {
                            precise float _6160 = (-0.5f) + _6146;
                            precise float _6162 = (-0.4000000059604644775390625f) + abs(_6160);
                            float _6167 = ((asuint(_6162) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6162);
                            precise float _6168 = 5.000000476837158203125f * _6167;
                            float _6170 = (_6167 == 0.0f) ? 0.0f : _6168;
                            uint _6171 = asuint(_6170);
                            _6180 = asuint((((_6171 | _6159) & 2147483647u) == 0u) ? asfloat(_6171 & _6159) : max(_6170, _6158));
                        }
                        else
                        {
                            _6180 = _6159;
                        }
                        uint _6184 = (_5583 > asfloat(_6180)) ? (2u | _6141) : _6141;
                        float _6185 = mad(_5709, _6077, _5778);
                        float _6187 = mad(_5710, _6079, _5779);
                        float _6189 = mad(_5711, _6084, _5780);
                        float _6191 = abs(_6185);
                        float _6192 = abs(_6187);
                        uint _6194 = asuint(_6191);
                        uint _6195 = asuint(_6192);
                        float _6201 = (((_6194 | _6195) & 2147483647u) == 0u) ? asfloat(_6194 & _6195) : max(_6191, _6192);
                        uint _6202 = asuint(_6201);
                        uint _6223;
                        if (_5578)
                        {
                            precise float _6203 = (-0.5f) + _6189;
                            precise float _6205 = (-0.4000000059604644775390625f) + abs(_6203);
                            float _6210 = ((asuint(_6205) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6205);
                            precise float _6211 = 5.000000476837158203125f * _6210;
                            float _6213 = (_6210 == 0.0f) ? 0.0f : _6211;
                            uint _6214 = asuint(_6213);
                            _6223 = asuint((((_6214 | _6202) & 2147483647u) == 0u) ? asfloat(_6214 & _6202) : max(_6213, _6201));
                        }
                        else
                        {
                            _6223 = _6202;
                        }
                        float _6228 = mad(_5725, _6077, _5794);
                        float _6230 = mad(_5726, _6079, _5795);
                        float _6232 = mad(_5727, _6084, _5796);
                        float _6234 = abs(_6228);
                        float _6235 = abs(_6230);
                        uint _6237 = asuint(_6234);
                        uint _6238 = asuint(_6235);
                        float _6244 = (((_6237 | _6238) & 2147483647u) == 0u) ? asfloat(_6237 & _6238) : max(_6234, _6235);
                        uint _6245 = asuint(_6244);
                        uint _6266;
                        if (_5578)
                        {
                            precise float _6246 = (-0.5f) + _6232;
                            precise float _6248 = (-0.4000000059604644775390625f) + abs(_6246);
                            float _6253 = ((asuint(_6248) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6248);
                            precise float _6254 = 5.000000476837158203125f * _6253;
                            float _6256 = (_6253 == 0.0f) ? 0.0f : _6254;
                            uint _6257 = asuint(_6256);
                            _6266 = asuint((((_6257 | _6245) & 2147483647u) == 0u) ? asfloat(_6257 & _6245) : max(_6256, _6244));
                        }
                        else
                        {
                            _6266 = _6245;
                        }
                        uint _6267 = firstbitlow((_5583 > asfloat(_6223)) ? (4u | _6184) : _6184);
                        bool _6268 = 1u == _6267;
                        bool _6269 = 2u == _6267;
                        bool _6270 = 3u == _6267;
                        precise float _6277 = 0.5f + float(int(_6267));
                        float _6281 = mad(_5677, _6090, _5742);
                        float _6283 = mad(_5678, _6091, _5744);
                        precise float _6286 = _6277 + asfloat(_6270 ? asuint(_6230) : (_6269 ? asuint(_6187) : (_6268 ? asuint(_6144) : asuint(_6088))));
                        float _6288 = mad(_5679, _6092, _5746);
                        precise float _6291 = 0.5f + asfloat(_6270 ? asuint(_6228) : (_6269 ? asuint(_6185) : (_6268 ? asuint(_6142) : asuint(_6086))));
                        float _6292 = abs(_6281);
                        float _6293 = abs(_6283);
                        uint _6295 = asuint(_6292);
                        uint _6296 = asuint(_6293);
                        float _6302 = (((_6295 | _6296) & 2147483647u) == 0u) ? asfloat(_6295 & _6296) : max(_6292, _6293);
                        uint _6303 = asuint(_6302);
                        precise float _6304 = 0.25f * _6286;
                        float _6306 = (_6286 == 0.0f) ? 0.0f : _6304;
                        uint _6327;
                        if (_5578)
                        {
                            precise float _6307 = (-0.5f) + _6288;
                            precise float _6309 = (-0.4000000059604644775390625f) + abs(_6307);
                            float _6314 = ((asuint(_6309) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6309);
                            precise float _6315 = 5.000000476837158203125f * _6314;
                            float _6317 = (_6314 == 0.0f) ? 0.0f : _6315;
                            uint _6318 = asuint(_6317);
                            _6327 = asuint((((_6318 | _6303) & 2147483647u) == 0u) ? asfloat(_6318 & _6303) : max(_6317, _6302));
                        }
                        else
                        {
                            _6327 = _6303;
                        }
                        uint _6341;
                        if (_5583 > asfloat(_6327))
                        {
                            uint _6330 = 1324u + _287;
                            _6341 = (asuint(asfloat(march_k[244])) == 1065353216u) ? 9u : 8u;
                        }
                        else
                        {
                            _6341 = 8u;
                        }
                        float _6342 = mad(_5693, _6090, _5761);
                        float _6344 = mad(_5694, _6091, _5762);
                        float _6346 = mad(_5695, _6092, _5763);
                        float _6348 = abs(_6342);
                        float _6349 = abs(_6344);
                        uint _6351 = asuint(_6348);
                        uint _6352 = asuint(_6349);
                        float _6358 = (((_6351 | _6352) & 2147483647u) == 0u) ? asfloat(_6351 & _6352) : max(_6348, _6349);
                        uint _6359 = asuint(_6358);
                        uint _6380;
                        if (_5578)
                        {
                            precise float _6360 = (-0.5f) + _6346;
                            precise float _6362 = (-0.4000000059604644775390625f) + abs(_6360);
                            float _6367 = ((asuint(_6362) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6362);
                            precise float _6368 = 5.000000476837158203125f * _6367;
                            float _6370 = (_6367 == 0.0f) ? 0.0f : _6368;
                            uint _6371 = asuint(_6370);
                            _6380 = asuint((((_6371 | _6359) & 2147483647u) == 0u) ? asfloat(_6371 & _6359) : max(_6370, _6358));
                        }
                        else
                        {
                            _6380 = _6359;
                        }
                        uint _6384 = (_5583 > asfloat(_6380)) ? (2u | _6341) : _6341;
                        float _6385 = mad(_5709, _6090, _5778);
                        float _6387 = mad(_5710, _6091, _5779);
                        float _6389 = mad(_5711, _6092, _5780);
                        float _6391 = abs(_6385);
                        float _6392 = abs(_6387);
                        uint _6394 = asuint(_6391);
                        uint _6395 = asuint(_6392);
                        float _6401 = (((_6394 | _6395) & 2147483647u) == 0u) ? asfloat(_6394 & _6395) : max(_6391, _6392);
                        uint _6402 = asuint(_6401);
                        uint _6423;
                        if (_5578)
                        {
                            precise float _6403 = (-0.5f) + _6389;
                            precise float _6405 = (-0.4000000059604644775390625f) + abs(_6403);
                            float _6410 = ((asuint(_6405) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6405);
                            precise float _6411 = 5.000000476837158203125f * _6410;
                            float _6413 = (_6410 == 0.0f) ? 0.0f : _6411;
                            uint _6414 = asuint(_6413);
                            _6423 = asuint((((_6414 | _6402) & 2147483647u) == 0u) ? asfloat(_6414 & _6402) : max(_6413, _6401));
                        }
                        else
                        {
                            _6423 = _6402;
                        }
                        float _6427 = asfloat(_6270 ? asuint(_6232) : (_6269 ? asuint(_6189) : (_6268 ? asuint(_6146) : asuint(_6093))));
                        bool _6428 = 1.0f < _6427;
                        bool _6430 = 0.0f > _6427;
                        uint _6431 = firstbitlow((_5583 > asfloat(_6423)) ? (4u | _6384) : _6384);
                        bool _6432 = 1u == _6431;
                        bool _6433 = 2u == _6431;
                        bool _6434 = 3u == _6431;
                        precise float _6445 = 0.5f + float(int(_6431));
                        uint _6450 = _6434 ? asuint(mad(_5725, _6090, _5794)) : (_6433 ? asuint(_6385) : (_6432 ? asuint(_6342) : asuint(_6281)));
                        precise float _6452 = _6445 + asfloat(_6434 ? asuint(mad(_5726, _6091, _5795)) : (_6433 ? asuint(_6387) : (_6432 ? asuint(_6344) : asuint(_6283))));
                        uint _6453 = _6434 ? asuint(mad(_5727, _6092, _5796)) : (_6433 ? asuint(_6389) : (_6432 ? asuint(_6346) : asuint(_6288)));
                        precise float _6455 = 0.5f + asfloat(_6450);
                        precise float _6456 = 0.25f * _6452;
                        float _6458 = (_6452 == 0.0f) ? 0.0f : _6456;
                        bool _6460 = _6430 ? false : (!_6428);
                        uint _11699;
                        uint _11700;
                        uint _11701;
                        uint _11702;
                        uint _11703;
                        uint _11704;
                        uint _11705;
                        uint _11706;
                        uint _11707;
                        uint _11708;
                        uint _11709;
                        uint _11710;
                        if (4294967295u == (_6460 ? (((abs(asfloat(_6460 ? (_6270 ? _6266 : (_6460 ? (_6269 ? _6223 : (_6460 ? (_6268 ? _6180 : _6127) : _6450)) : _6450)) : _6450)) <= 0.5f) && (_6430 ? false : (_6428 ? false : true))) ? 4294967295u : 0u) : 0u))
                        {
                            uint _6516;
                            uint _6517;
                            uint _6518;
                            if (heap_tex2d(min((asuint(asfloat(march_k[245]))), NULL_SLOT)).SampleLevel(samp6, float2(_6012, _6016), 0.0f).x < asfloat(_6008))
                            {
                                float4 _6508 = heap_tex2d(min((asuint(asfloat(march_k[246]))), NULL_SLOT)).SampleLevel(samp0, float2(_6012, _6016), 0.0f);
                                _6516 = asuint(_6508.x);
                                _6517 = asuint(_6508.y);
                                _6518 = asuint(_6508.z);
                            }
                            else
                            {
                                _6516 = 1065353216u;
                                _6517 = 1065353216u;
                                _6518 = 1065353216u;
                            }
                            precise float _6519 = (-1.0f) + _5811;
                            bool _6521 = 1.0f < _6519;
                            uint _6530 = asuint(asfloat(march_k[247]));
                            uint _6541 = asuint(heap_tex2d(min((_6530), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_6291, _6306), _6427).xxxx.x);
                            bool _6542 = _6267 == _6431;
                            uint _6593;
                            uint _6594;
                            uint _6595;
                            uint _6596;
                            uint _6597;
                            uint _6598;
                            if (_6542)
                            {
                                uint _6579;
                                uint _6580;
                                uint _6581;
                                uint _6582;
                                uint _6583;
                                if (_6521)
                                {
                                    bool _11546;
                                    uint _6543 = 0u;
                                    uint _6545 = 1065353216u;
                                    uint _6547 = _6541;
                                    uint _6546;
                                    uint _6548;
                                    uint _6554;
                                    uint _6566;
                                    uint _6568;
                                    bool _6577;
                                    for (;;)
                                    {
                                        precise float _6549 = 1.0f / _6519;
                                        precise float _6550 = _6452 - _6286;
                                        precise float _6551 = _6455 - _6291;
                                        precise float _6553 = asfloat(_6453) - _6427;
                                        _6554 = asuint(_6553);
                                        precise float _6555 = 0.25f * _6550;
                                        float _6558 = asfloat(_6545);
                                        precise float _6559 = _6558 * _6549;
                                        float _6563 = ((_6558 == 0.0f) || (_6549 == 0.0f)) ? 0.0f : _6559;
                                        precise float _6564 = 1.0f + _6558;
                                        _6546 = asuint(_6564);
                                        float _6565 = mad(_6563, _6551, _6291);
                                        _6566 = asuint(_6565);
                                        float _6567 = mad((_6550 == 0.0f) ? 0.0f : _6555, _6563, _6306);
                                        _6568 = asuint(_6567);
                                        precise float _6576 = heap_tex2d(min((_6530), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_6565, _6567), mad(_6563, _6553, _6427)).xxxx.x + asfloat(_6547);
                                        _6548 = asuint(_6576);
                                        _6577 = _6564 >= _6519;
                                        if (_6577)
                                        {
                                            _11546 = false;
                                            break;
                                        }
                                        else
                                        {
                                            uint _6544 = _6543 + 1u;
                                            if (_6544 < 4096u)
                                            {
                                                _6543 = _6544;
                                                _6545 = _6546;
                                                _6547 = _6548;
                                                continue;
                                            }
                                            else
                                            {
                                                _11546 = true;
                                                break;
                                            }
                                        }
                                    }
                                    if (_11546)
                                    {
                                        _11540 = false;
                                        _11560 = _789;
                                        _11562 = _789;
                                        _11564 = _789;
                                        _11566 = _789;
                                        _11568 = _789;
                                        _11570 = _789;
                                        _11572 = _789;
                                        _11574 = _789;
                                        _11576 = _789;
                                        _11578 = _789;
                                        _11580 = _789;
                                        _11582 = _789;
                                        _11584 = _789;
                                        _11586 = _789;
                                        _11588 = _789;
                                        _11590 = _789;
                                        _11592 = _789;
                                        _11594 = _789;
                                        _11596 = _789;
                                        _11598 = _789;
                                        _11600 = _789;
                                        _11602 = _789;
                                        _11604 = _789;
                                        break;
                                    }
                                    _6579 = _6568;
                                    _6580 = _6566;
                                    _6581 = _6554;
                                    _6582 = _6546;
                                    _6583 = _6548;
                                }
                                else
                                {
                                    _6579 = _5745;
                                    _6580 = _5747;
                                    _6581 = _6078;
                                    _6582 = _6075;
                                    _6583 = _6541;
                                }
                                precise float _6591 = heap_tex2d(min((_6530), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_6455, _6458), asfloat(_6453)).xxxx.x + asfloat(_6583);
                                _6593 = asuint(_6591);
                                _6594 = _6579;
                                _6595 = _6580;
                                _6596 = _6581;
                                _6597 = _6582;
                                _6598 = _6583;
                            }
                            else
                            {
                                _6593 = _5743;
                                _6594 = _5745;
                                _6595 = _5747;
                                _6596 = _6078;
                                _6597 = _6075;
                                _6598 = _6541;
                            }
                            uint _6828;
                            uint _6829;
                            uint _6830;
                            if (_6542)
                            {
                                _6828 = _6593;
                                _6829 = _6598;
                                _6830 = _6008;
                            }
                            else
                            {
                                uint _6817;
                                uint _6818;
                                if (_6521)
                                {
                                    uint _6602;
                                    uint _6604;
                                    uint _6812;
                                    bool _11548;
                                    uint _6599 = 0u;
                                    uint _6601 = _6598;
                                    uint _6603 = 1065353216u;
                                    float _6612;
                                    float _6632;
                                    float _6633;
                                    float _6634;
                                    uint _6637;
                                    uint _6640;
                                    float _6642;
                                    uint _6643;
                                    float _6654;
                                    uint _6655;
                                    for (;;)
                                    {
                                        precise float _6606 = asfloat(_6597) - _1173;
                                        precise float _6607 = 1.0f / _6519;
                                        precise float _6608 = _6606 * _6023;
                                        float _6611 = ((_6606 == 0.0f) || _6035) ? 0.0f : _6608;
                                        _6612 = asfloat(_6603);
                                        precise float _6613 = _6612 * _6607;
                                        float _6617 = ((_6612 == 0.0f) || (_6607 == 0.0f)) ? 0.0f : _6613;
                                        precise float _6618 = _6071 * _6611;
                                        bool _6620 = _6611 == 0.0f;
                                        precise float _6623 = _6073 * _6611;
                                        precise float _6627 = _6076 * _6611;
                                        _6632 = mad(_6617, ((_6071 == 0.0f) || _6620) ? 0.0f : _6618, asfloat(_6596));
                                        _6633 = mad(_6617, ((_6073 == 0.0f) || _6620) ? 0.0f : _6623, _6079);
                                        _6634 = mad(_6617, ((_6076 == 0.0f) || _6620) ? 0.0f : _6627, _6084);
                                        float _6636 = mad(_5677, _6632, asfloat(_6593));
                                        _6637 = asuint(_6636);
                                        float _6639 = mad(_5678, _6633, asfloat(_6594));
                                        _6640 = asuint(_6639);
                                        _6642 = mad(_5679, _6634, asfloat(_6595));
                                        _6643 = asuint(_6642);
                                        float _6644 = abs(_6636);
                                        float _6645 = abs(_6639);
                                        uint _6647 = asuint(_6644);
                                        uint _6648 = asuint(_6645);
                                        _6654 = (((_6647 | _6648) & 2147483647u) == 0u) ? asfloat(_6647 & _6648) : max(_6644, _6645);
                                        _6655 = asuint(_6654);
                                        uint _6676;
                                        if (_5578)
                                        {
                                            precise float _6656 = (-0.5f) + _6642;
                                            precise float _6658 = (-0.4000000059604644775390625f) + abs(_6656);
                                            float _6663 = ((asuint(_6658) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6658);
                                            precise float _6664 = 5.000000476837158203125f * _6663;
                                            float _6666 = (_6663 == 0.0f) ? 0.0f : _6664;
                                            uint _6667 = asuint(_6666);
                                            _6676 = asuint((((_6667 | _6655) & 2147483647u) == 0u) ? asfloat(_6667 & _6655) : max(_6666, _6654));
                                        }
                                        else
                                        {
                                            _6676 = _6655;
                                        }
                                        uint _6690;
                                        if (_5583 > asfloat(_6676))
                                        {
                                            uint _6679 = 1324u + _287;
                                            _6690 = (asuint(asfloat(march_k[248])) == 1065353216u) ? 9u : 8u;
                                        }
                                        else
                                        {
                                            _6690 = 8u;
                                        }
                                        float _6691 = mad(_5693, _6632, _5761);
                                        float _6693 = mad(_5694, _6633, _5762);
                                        float _6695 = mad(_5695, _6634, _5763);
                                        float _6697 = abs(_6691);
                                        float _6698 = abs(_6693);
                                        uint _6700 = asuint(_6697);
                                        uint _6701 = asuint(_6698);
                                        float _6707 = (((_6700 | _6701) & 2147483647u) == 0u) ? asfloat(_6700 & _6701) : max(_6697, _6698);
                                        uint _6708 = asuint(_6707);
                                        uint _6729;
                                        if (_5578)
                                        {
                                            precise float _6709 = (-0.5f) + _6695;
                                            precise float _6711 = (-0.4000000059604644775390625f) + abs(_6709);
                                            float _6716 = ((asuint(_6711) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6711);
                                            precise float _6717 = 5.000000476837158203125f * _6716;
                                            float _6719 = (_6716 == 0.0f) ? 0.0f : _6717;
                                            uint _6720 = asuint(_6719);
                                            _6729 = asuint((((_6720 | _6708) & 2147483647u) == 0u) ? asfloat(_6720 & _6708) : max(_6719, _6707));
                                        }
                                        else
                                        {
                                            _6729 = _6708;
                                        }
                                        uint _6733 = (_5583 > asfloat(_6729)) ? (2u | _6690) : _6690;
                                        float _6734 = mad(_5709, _6632, _5778);
                                        float _6736 = mad(_5710, _6633, _5779);
                                        float _6738 = mad(_5711, _6634, _5780);
                                        float _6740 = abs(_6734);
                                        float _6741 = abs(_6736);
                                        uint _6743 = asuint(_6740);
                                        uint _6744 = asuint(_6741);
                                        float _6750 = (((_6743 | _6744) & 2147483647u) == 0u) ? asfloat(_6743 & _6744) : max(_6740, _6741);
                                        uint _6751 = asuint(_6750);
                                        uint _6772;
                                        if (_5578)
                                        {
                                            precise float _6752 = (-0.5f) + _6738;
                                            precise float _6754 = (-0.4000000059604644775390625f) + abs(_6752);
                                            float _6759 = ((asuint(_6754) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6754);
                                            precise float _6760 = 5.000000476837158203125f * _6759;
                                            float _6762 = (_6759 == 0.0f) ? 0.0f : _6760;
                                            uint _6763 = asuint(_6762);
                                            _6772 = asuint((((_6763 | _6751) & 2147483647u) == 0u) ? asfloat(_6763 & _6751) : max(_6762, _6750));
                                        }
                                        else
                                        {
                                            _6772 = _6751;
                                        }
                                        precise float _6777 = 1.0f + _6612;
                                        _6604 = asuint(_6777);
                                        uint _6778 = firstbitlow((_5583 > asfloat(_6772)) ? (4u | _6733) : _6733);
                                        bool _6779 = 1u == _6778;
                                        bool _6780 = 2u == _6778;
                                        bool _6781 = 3u == _6778;
                                        precise float _6792 = 0.5f + float(int(_6778));
                                        precise float _6799 = _6792 + asfloat(_6781 ? asuint(mad(_5726, _6633, _5795)) : (_6780 ? asuint(_6736) : (_6779 ? asuint(_6693) : _6640)));
                                        precise float _6802 = 0.5f + asfloat(_6781 ? asuint(mad(_5725, _6632, _5794)) : (_6780 ? asuint(_6734) : (_6779 ? asuint(_6691) : _6637)));
                                        precise float _6803 = 0.25f * _6799;
                                        float4 _6810 = heap_tex2d(min((_6530), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_6802, (_6799 == 0.0f) ? 0.0f : _6803), asfloat(_6781 ? asuint(mad(_5727, _6634, _5796)) : (_6780 ? asuint(_6738) : (_6779 ? asuint(_6695) : _6643)))).xxxx;
                                        float _6811 = _6810.x;
                                        _6812 = asuint(_6811);
                                        precise float _6814 = _6811 + asfloat(_6601);
                                        _6602 = asuint(_6814);
                                        if (_6777 >= _6519)
                                        {
                                            _11548 = false;
                                            break;
                                        }
                                        else
                                        {
                                            uint _6600 = _6599 + 1u;
                                            if (_6600 < 4096u)
                                            {
                                                _6599 = _6600;
                                                _6601 = _6602;
                                                _6603 = _6604;
                                                continue;
                                            }
                                            else
                                            {
                                                _11548 = true;
                                                break;
                                            }
                                        }
                                    }
                                    if (_11548)
                                    {
                                        _11540 = false;
                                        _11560 = _789;
                                        _11562 = _789;
                                        _11564 = _789;
                                        _11566 = _789;
                                        _11568 = _789;
                                        _11570 = _789;
                                        _11572 = _789;
                                        _11574 = _789;
                                        _11576 = _789;
                                        _11578 = _789;
                                        _11580 = _789;
                                        _11582 = _789;
                                        _11584 = _789;
                                        _11586 = _789;
                                        _11588 = _789;
                                        _11590 = _789;
                                        _11592 = _789;
                                        _11594 = _789;
                                        _11596 = _789;
                                        _11598 = _789;
                                        _11600 = _789;
                                        _11602 = _789;
                                        _11604 = _789;
                                        break;
                                    }
                                    _6817 = _6602;
                                    _6818 = _6812;
                                }
                                else
                                {
                                    _6817 = _6598;
                                    _6818 = _6008;
                                }
                                precise float _6826 = heap_tex2d(min((_6530), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_6455, _6458), asfloat(_6453)).xxxx.x + asfloat(_6817);
                                _6828 = asuint(_6826);
                                _6829 = _6817;
                                _6830 = _6818;
                            }
                            float _6831 = asfloat(_6828);
                            precise float _6832 = _6831 * _6023;
                            float _6835 = ((_6831 == 0.0f) || _6035) ? 0.0f : _6832;
                            float _6836 = asfloat(_6516);
                            precise float _6837 = _6835 * _6836;
                            bool _6838 = _6835 == 0.0f;
                            uint _6842 = asuint((_6838 || (_6836 == 0.0f)) ? 0.0f : _6837);
                            float _6843 = asfloat(_6517);
                            precise float _6844 = _6835 * _6843;
                            uint _6848 = asuint((_6838 || (_6843 == 0.0f)) ? 0.0f : _6844);
                            float _6849 = asfloat(_6518);
                            precise float _6850 = _6835 * _6849;
                            uint _6854 = asuint((_6838 || (_6849 == 0.0f)) ? 0.0f : _6850);
                            _11699 = _6842;
                            _11700 = _6848;
                            _11701 = _6854;
                            _11702 = _6848;
                            _11703 = _6842;
                            _11704 = _6854;
                            _11705 = _6597;
                            _11706 = _6072;
                            _11707 = _6085;
                            _11708 = _6829;
                            _11709 = asuint(_6519);
                            _11710 = _6830;
                        }
                        else
                        {
                            _11699 = _4948;
                            _11700 = _4948;
                            _11701 = _4948;
                            _11702 = _4948;
                            _11703 = _4948;
                            _11704 = _4948;
                            _11705 = _6075;
                            _11706 = _6072;
                            _11707 = _6085;
                            _11708 = _6013;
                            _11709 = _6017;
                            _11710 = _6008;
                        }
                        _6862 = _11699;
                        _6863 = _11700;
                        _6864 = _11701;
                        _6865 = _11702;
                        _6866 = _11703;
                        _6867 = _11704;
                        _6868 = _11705;
                        _6869 = _11706;
                        _6870 = _11707;
                        _6871 = _11708;
                        _6872 = _11709;
                        _6873 = _11710;
                    }
                    else
                    {
                        _6862 = _5853;
                        _6863 = _6005;
                        _6864 = _6007;
                        _6865 = asuint(_5811);
                        _6866 = _5743;
                        _6867 = _5745;
                        _6868 = _5907;
                        _6869 = _5993;
                        _6870 = _5950;
                        _6871 = _6013;
                        _6872 = _6017;
                        _6873 = _6008;
                    }
                    uint _11679;
                    uint _11682;
                    uint _11685;
                    uint _11688;
                    uint _11691;
                    uint _11694;
                    if (_6018)
                    {
                        _11679 = _6862;
                        _11682 = _6863;
                        _11685 = _6864;
                        _11688 = _6865;
                        _11691 = _6866;
                        _11694 = _6867;
                    }
                    else
                    {
                        float _6874 = asfloat(_6873);
                        bool _6875 = 0.0f > _6874;
                        bool _6876 = 1.0f < _6874;
                        bool _6878 = _6876 ? false : (!_6875);
                        uint _11678;
                        uint _11681;
                        uint _11684;
                        uint _11687;
                        uint _11690;
                        uint _11693;
                        if (4294967295u == (_6878 ? (((abs(asfloat(_6878 ? (_5997 ? _6869 : (_6878 ? (_5996 ? _6870 : (_6878 ? (_5995 ? _6868 : _6862) : _6862)) : _6862)) : _6862)) <= 0.5f) && (_6876 ? false : (_6875 ? false : true))) ? 4294967295u : 0u) : 0u))
                        {
                            float _6907 = asfloat(_6871);
                            float _6908 = asfloat(_6872);
                            float4 _6910 = heap_tex2d(min((asuint(asfloat(march_k[249]))), NULL_SLOT)).SampleLevel(samp6, float2(_6907, _6908), 0.0f);
                            uint _6994;
                            uint _6995;
                            uint _6996;
                            if (_6874 <= _6910.y)
                            {
                                uint _6951;
                                uint _6952;
                                uint _6953;
                                if (heap_tex2d(min((asuint(asfloat(march_k[245]))), NULL_SLOT)).SampleLevel(samp6, float2(_6907, _6908), 0.0f).x < _6874)
                                {
                                    float4 _6943 = heap_tex2d(min((asuint(asfloat(march_k[246]))), NULL_SLOT)).SampleLevel(samp0, float2(_6907, _6908), 0.0f);
                                    _6951 = asuint(_6943.x);
                                    _6952 = asuint(_6943.y);
                                    _6953 = asuint(_6943.z);
                                }
                                else
                                {
                                    _6951 = 1065353216u;
                                    _6952 = 1065353216u;
                                    _6953 = 1065353216u;
                                }
                                uint _11696;
                                uint _11697;
                                uint _11698;
                                if (_6874 >= _6910.x)
                                {
                                    float4 _6970 = heap_tex2d(min((asuint(asfloat(march_k[247]))), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_6907, _6908), _6874).xxxx;
                                    float _6971 = _6970.x;
                                    float _6972 = asfloat(_6951);
                                    precise float _6973 = _6971 * _6972;
                                    bool _6974 = _6971 == 0.0f;
                                    float _6979 = asfloat(_6952);
                                    precise float _6980 = _6971 * _6979;
                                    float _6985 = asfloat(_6953);
                                    precise float _6986 = _6971 * _6985;
                                    _11696 = asuint((_6974 || (_6972 == 0.0f)) ? 0.0f : _6973);
                                    _11697 = asuint((_6974 || (_6979 == 0.0f)) ? 0.0f : _6980);
                                    _11698 = asuint((_6974 || (_6985 == 0.0f)) ? 0.0f : _6986);
                                }
                                else
                                {
                                    _11696 = _6951;
                                    _11697 = _6952;
                                    _11698 = _6953;
                                }
                                _6994 = _11696;
                                _6995 = _11697;
                                _6996 = _11698;
                            }
                            else
                            {
                                _6994 = 0u;
                                _6995 = 0u;
                                _6996 = 0u;
                            }
                            _11678 = _6994;
                            _11681 = _6995;
                            _11684 = _6996;
                            _11687 = _6995;
                            _11690 = _6994;
                            _11693 = _6996;
                        }
                        else
                        {
                            _11678 = _4948;
                            _11681 = _4948;
                            _11684 = _4948;
                            _11687 = _4948;
                            _11690 = _4948;
                            _11693 = _4948;
                        }
                        _11679 = _11678;
                        _11682 = _11681;
                        _11685 = _11684;
                        _11688 = _11687;
                        _11691 = _11690;
                        _11694 = _11693;
                    }
                    _11680 = _11679;
                    _11683 = _11682;
                    _11686 = _11685;
                    _11689 = _11688;
                    _11692 = _11691;
                    _11695 = _11694;
                }
                else
                {
                    _11680 = 1065353216u;
                    _11683 = 1065353216u;
                    _11686 = 1065353216u;
                    _11689 = _4948;
                    _11692 = _4948;
                    _11695 = _4948;
                }
                _7003 = _11680;
                _7004 = _11683;
                _7005 = _11686;
                _7006 = _11689;
                _7007 = _11692;
                _7008 = _11695;
            }
            precise float _7009 = 0.00012500000593718141317367553710938f * _1733;
            bool _7011 = _1733 == 0.0f;
            precise float _7014 = asfloat(_7006) - _5484;
            precise float _7016 = asfloat(_7007) - _5484;
            precise float _7018 = asfloat(_7008) - _5484;
            float _7019 = log2(_7011 ? 0.0f : _7009);
            float _7020 = mad(_1301, _7014, _5484);
            uint _7021 = 1024u + _749;
            float _7029 = asfloat(march_k[250]);
            uint _7030 = 1028u + _749;
            uint _7047 = asuint(asfloat(march_k[251]));
            bool _7049 = (_7047 >> 31u) != 0u;
            uint _7050 = min(_7049 ? HEAP_VIEW_SLOT : _7047, NULL_SLOT);
            uint _7062 = _7049 ? (_7047 << 4u) : asuint(asfloat(march_k[252]));
            uint _7063 = 8u + _7062;
            float _7070 = asfloat(march_k[253]);
            uint _7071 = 1996u + _749;
            uint _7080 = 2000u + _749;
            uint _7088 = 2004u + _749;
            float _7096 = asfloat(march_k[254]);
            precise float _7097 = 0.25f * _7019;
            float _7101 = mad(_7096, _3838, asfloat(march_k[255]));
            float _7102 = mad(_7096, _3837, asfloat(march_k[256]));
            float4 _7116 = heap_tex2darr(min((asuint(asfloat(march_k[257]))), NULL_SLOT)).SampleLevel(samp0, float3(_7101, _7102, 0.0f), 0.0f);
            float4 _7133 = heap_tex2darr(min((asuint(asfloat(march_k[258]))), NULL_SLOT)).SampleLevel(samp0, float3(_7101, _7102, 0.0f), 0.0f);
            float _7135 = _7133.x;
            float _7136 = _7133.y;
            float _7137 = _7133.z;
            uint _7147 = asuint(asfloat(march_k[259]));
            bool _7149 = (_7147 >> 31u) != 0u;
            uint _7150 = min(_7149 ? HEAP_VIEW_SLOT : _7147, NULL_SLOT);
            uint _7162 = _7149 ? (_7147 << 4u) : asuint(asfloat(march_k[260]));
            uint _7163 = 144u + _7162;
            float _7170 = asfloat(march_k[261]);
            uint _7171 = 148u + _7162;
            float _7179 = asfloat(march_k[262]);
            uint _7180 = 152u + _7162;
            float _7188 = asfloat(march_k[263]);
            uint _7189 = 156u + _7162;
            float _7197 = asfloat(march_k[264]);
            float4 _7212 = heap_tex1d(min((asuint(asfloat(march_k[265]))), NULL_SLOT)).SampleLevel(samp0, exp2((_7019 == 0.0f) ? 0.0f : _7097), 0.0f);
            float _7213 = _7212.x;
            float _7214 = _7212.y;
            float _7215 = _7212.z;
            uint _7219 = min((_129 + 1104u), 2147483584u) >> 2u;
            float4 _7232 = asfloat(uint4(march_k[266], march_k[267], march_k[268], march_k[269]));
            float _7233 = _7232.x;
            float _7234 = _7232.y;
            float _7235 = _7232.z;
            float4 _7244 = asfloat(uint4(_789, _789, _789, march_k[270]));
            float _7245 = _7244.w;
            uint _7253 = asuint(asfloat(march_k[202]));
            bool _7255 = (_7253 >> 31u) != 0u;
            uint _7256 = min(_7255 ? HEAP_VIEW_SLOT : _7253, NULL_SLOT);
            uint _7268 = _7255 ? (_7253 << 4u) : asuint(asfloat(march_k[271]));
            uint _7269 = 328u + _7268;
            uint _7278 = 332u + _7268;
            uint _7287 = 336u + _7268;
            precise float _7296 = asfloat(march_k[272]) + (-1.0f);
            precise float _7297 = asfloat(march_k[273]) + (-1.0f);
            float _7298 = asfloat(_4928);
            float _7299 = mad(_7296, _7298, 1.0f);
            float _7300 = mad(_7297, _7298, 1.0f);
            precise float _7301 = _7116.y - _7136;
            precise float _7302 = _7116.x - _7135;
            precise float _7303 = 0.886227548122406005859375f * _7136;
            float _7306 = (_7136 == 0.0f) ? 0.0f : _7303;
            precise float _7307 = _7116.z - _7137;
            precise float _7308 = _7245 * _1733;
            float _7312 = clamp(((_7245 == 0.0f) || _7011) ? 0.0f : _7308, 0.0f, 1.0f);
            precise float _7313 = 0.886227548122406005859375f * _7301;
            float _7315 = (_7301 == 0.0f) ? 0.0f : _7313;
            precise float _7316 = 0.886227548122406005859375f * _7135;
            float _7318 = (_7135 == 0.0f) ? 0.0f : _7316;
            precise float _7319 = _7070 * _7306;
            bool _7320 = _7070 == 0.0f;
            precise float _7324 = 0.886227548122406005859375f * _7302;
            float _7326 = (_7302 == 0.0f) ? 0.0f : _7324;
            precise float _7327 = 0.886227548122406005859375f * _7307;
            float _7329 = (_7307 == 0.0f) ? 0.0f : _7327;
            precise float _7330 = _7070 * _7315;
            precise float _7334 = _7070 * _7318;
            precise float _7338 = 0.886227548122406005859375f * _7137;
            float _7340 = (_7137 == 0.0f) ? 0.0f : _7338;
            precise float _7341 = _7070 * _7326;
            precise float _7345 = asfloat(march_k[274]) + (-1.0f);
            float _7346 = mad((_7320 || (_7315 == 0.0f)) ? 0.0f : _7330, _7312, (_7320 || (_7306 == 0.0f)) ? 0.0f : _7319);
            precise float _7347 = _7070 * _7329;
            precise float _7351 = _7070 * _7340;
            float _7355 = mad((_7320 || (_7326 == 0.0f)) ? 0.0f : _7341, _7312, (_7320 || (_7318 == 0.0f)) ? 0.0f : _7334);
            float _7356 = mad(_7345, _7298, 1.0f);
            precise float _7357 = _7346 * _4947;
            float _7360 = ((_7346 == 0.0f) || _5482) ? 0.0f : _7357;
            float _7363 = mad((_7320 || (_7329 == 0.0f)) ? 0.0f : _7347, _7312, (_7320 || (_7340 == 0.0f)) ? 0.0f : _7351);
            precise float _7364 = _7355 * _4947;
            float _7367 = ((_7355 == 0.0f) || _5482) ? 0.0f : _7364;
            uint _7369 = 240u + _7162;
            float _7376 = asfloat(march_k[275]);
            precise float _7377 = _7360 * _7360;
            float _7378 = log2(mad(asfloat(march_k[276]), _1723, 1.0f));
            precise float _7379 = _7363 * _4947;
            float _7382 = ((_7363 == 0.0f) || _5482) ? 0.0f : _7379;
            precise float _7384 = _7233 * _7356;
            bool _7386 = _7356 == 0.0f;
            float _7388 = ((_7233 == 0.0f) || _7386) ? 0.0f : _7384;
            precise float _7389 = _7235 * _7300;
            bool _7391 = _7300 == 0.0f;
            float _7393 = ((_7235 == 0.0f) || _7391) ? 0.0f : _7389;
            precise float _7395 = _7234 * _7299;
            bool _7397 = _7299 == 0.0f;
            float _7399 = ((_7234 == 0.0f) || _7397) ? 0.0f : _7395;
            precise float _7400 = _7388 * _7213;
            float _7404 = ((_7388 == 0.0f) || (_7213 == 0.0f)) ? 0.0f : _7400;
            precise float _7405 = _7393 * _7215;
            float _7409 = ((_7393 == 0.0f) || (_7215 == 0.0f)) ? 0.0f : _7405;
            precise float _7411 = _7399 * _7214;
            float _7415 = ((_7399 == 0.0f) || (_7214 == 0.0f)) ? 0.0f : _7411;
            precise float _7416 = _7029 * _7378;
            float _7420 = ((_7029 == 0.0f) || (_7378 == 0.0f)) ? 0.0f : _7416;
            float _7421 = mad(_1301, _7018, _5484);
            float _7422 = mad(_1301, _7016, _5484);
            float _7423 = sqrt(mad(_7382, _7382, mad(_7367, _7367, _7377)));
            precise float _7424 = _7197 * _7409;
            bool _7425 = _7197 == 0.0f;
            bool _7426 = _7409 == 0.0f;
            float _7428 = (_7425 || _7426) ? 0.0f : _7424;
            precise float _7429 = _7197 * _7415;
            bool _7430 = _7415 == 0.0f;
            float _7432 = (_7425 || _7430) ? 0.0f : _7429;
            precise float _7433 = _7197 * _7404;
            bool _7434 = _7404 == 0.0f;
            float _7436 = (_7425 || _7434) ? 0.0f : _7433;
            uint _7545;
            uint _7546;
            uint _7547;
            if (1.0f > _7420)
            {
                float _7442 = asfloat(march_k[277]);
                uint _7443 = 1012u + _749;
                precise float _7454 = 1.0f / float(asuint(asfloat(march_k[278])));
                precise float _7455 = _7420 - _7454;
                precise float _7457 = (-0.949999988079071044921875f) + _7420;
                precise float _7463 = 19.999996185302734375f * _7457;
                float _7467 = clamp((_7457 == 0.0f) ? 0.0f : _7463, 0.0f, 1.0f);
                float4 _7481 = heap_tex3d(min((asuint(asfloat(march_k[279]))), NULL_SLOT)).SampleLevel(samp0, float3(_528, _511, ((asuint(_7455) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7455)), 0.0f);
                float _7483 = _7481.x;
                float _7484 = _7481.y;
                float _7485 = _7481.z;
                precise float _7486 = 0.886227548122406005859375f * _7485;
                float _7488 = (_7485 == 0.0f) ? 0.0f : _7486;
                precise float _7490 = 0.886227548122406005859375f * _7484;
                float _7492 = (_7484 == 0.0f) ? 0.0f : _7490;
                precise float _7494 = 0.886227548122406005859375f * _7483;
                float _7496 = (_7483 == 0.0f) ? 0.0f : _7494;
                float _7501 = ((asuint(_7488) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7488);
                float _7505 = ((asuint(_7492) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7492);
                float _7509 = ((asuint(_7496) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7496);
                precise float _7510 = (-0.0f) - _7442;
                precise float _7512 = _7442 * _7501;
                bool _7513 = _7442 == 0.0f;
                precise float _7518 = _7442 * _7505;
                precise float _7523 = _7442 * _7509;
                float _7527 = mad(mad(_7510, _7501, _7363), _7467, (_7513 || (_7501 == 0.0f)) ? 0.0f : _7512);
                float _7528 = mad(mad(_7510, _7505, _7346), _7467, (_7513 || (_7505 == 0.0f)) ? 0.0f : _7518);
                float _7529 = mad(mad(_7510, _7509, _7355), _7467, (_7513 || (_7509 == 0.0f)) ? 0.0f : _7523);
                precise float _7530 = _7527 * _4947;
                precise float _7535 = _7528 * _4947;
                precise float _7540 = _7529 * _4947;
                _7545 = asuint(((_7528 == 0.0f) || _5482) ? 0.0f : _7535);
                _7546 = asuint(((_7529 == 0.0f) || _5482) ? 0.0f : _7540);
                _7547 = asuint(((_7527 == 0.0f) || _5482) ? 0.0f : _7530);
            }
            else
            {
                _7545 = asuint(_7360);
                _7546 = asuint(_7367);
                _7547 = asuint(_7382);
            }
            bool _7549 = 0.0f < asfloat(_3488);
            float3 _7558 = asfloat(uint3(_789, _789, march_k[280]));
            float _7559 = _7558.z;
            float _7560 = asfloat(_3823);
            precise float _7561 = _7559 * _7560;
            bool _7563 = _7560 == 0.0f;
            float _7565 = ((_7559 == 0.0f) || _7563) ? 0.0f : _7561;
            float _7566 = asfloat(_7545);
            precise float _7567 = _7565 * _7566;
            bool _7568 = _7565 == 0.0f;
            float _7571 = (_7568 || (_7566 == 0.0f)) ? 0.0f : _7567;
            float _7572 = asfloat(_7546);
            precise float _7573 = _7565 * _7572;
            float _7576 = (_7568 || (_7572 == 0.0f)) ? 0.0f : _7573;
            float _7577 = asfloat(_7547);
            precise float _7578 = _7565 * _7577;
            float _7581 = (_7568 || (_7577 == 0.0f)) ? 0.0f : _7578;
            precise float _7582 = _2113 * _7571;
            bool _7583 = _2113 == 0.0f;
            precise float _7587 = _2113 * _7576;
            precise float _7591 = _2113 * _7581;
            uint _7636;
            uint _7637;
            uint _7638;
            if (_7549)
            {
                float _7600 = asfloat(march_k[20]);
                float4 _7616 = heap_tex3d(min((asuint(asfloat(march_k[281]))), NULL_SLOT)).SampleLevel(samp2, float3(mad(_7600, _1732, 0.5f), mad(_7600, _1731, 0.5f), _1762), 0.0f);
                float _7618 = _7616.x;
                float _7619 = _7616.y;
                float _7620 = _7616.z;
                precise float _7621 = _7070 * _7618;
                precise float _7626 = _7070 * _7619;
                precise float _7631 = _7070 * _7620;
                _7636 = asuint((_7320 || (_7620 == 0.0f)) ? 0.0f : _7631);
                _7637 = asuint((_7320 || (_7619 == 0.0f)) ? 0.0f : _7626);
                _7638 = asuint((_7320 || (_7618 == 0.0f)) ? 0.0f : _7621);
            }
            else
            {
                _7636 = 0u;
                _7637 = 0u;
                _7638 = 0u;
            }
            float _7639 = asfloat(_1699);
            float _7640 = asfloat(_5256);
            float _7641 = asfloat(_5255);
            float _7648 = (((_1699 | _5256) & 2147483647u) == 0u) ? asfloat(_1699 & _5256) : max(_7639, _7640);
            uint _7650 = asuint(_7648);
            uint _7660 = min((_129 + 2368u), 2147483584u) >> 2u;
            float4 _7668 = asfloat(uint4(_789, _789, march_k[282], march_k[283]));
            float _7671 = mad(_7668.z, (((_7650 | _5255) & 2147483647u) == 0u) ? asfloat(_7650 & _5255) : max(_7648, _7641), -1.0f);
            precise float _7672 = _7671 * (-2.0f);
            float _7675 = clamp((_7671 == 0.0f) ? 0.0f : _7672, 0.0f, 1.0f);
            precise float _7676 = _7675 * _4941;
            float _7680 = ((_7675 == 0.0f) || (_4941 == 0.0f)) ? 0.0f : _7676;
            precise float _7683 = (-0.0f) - _7680;
            float _7684 = mad(_7683, _7680, 1.0f);
            float _7685 = log2(mad(_1438, _7680, mad(_7680, _7680, 1.0f)));
            precise float _7686 = 1.5f * _7685;
            precise float _7690 = 1.0f / exp2((_7685 == 0.0f) ? 0.0f : _7686);
            precise float _7691 = _7684 * _7690;
            float _7695 = ((_7684 == 0.0f) || (_7690 == 0.0f)) ? 0.0f : _7691;
            precise float _7696 = 0.079577468335628509521484375f * _7695;
            float _7698 = (_7695 == 0.0f) ? 0.0f : _7696;
            uint _7726;
            uint _7727;
            uint _7728;
            if (0.0f < _4972)
            {
                precise float _7700 = 0.3125f * _4978;
                float4 _7705 = heap_tex2d(min((_1478), NULL_SLOT)).SampleLevel(samp0, float2((_4978 == 0.0f) ? 0.0f : _7700, _1602), 0.0f);
                float _7707 = _7705.x;
                float _7708 = _7705.y;
                float _7709 = _7705.z;
                precise float _7710 = _7707 * _4972;
                bool _7712 = _4972 == 0.0f;
                precise float _7716 = _7708 * _4972;
                precise float _7721 = _7709 * _4972;
                _7726 = asuint(((_7709 == 0.0f) || _7712) ? 0.0f : _7721);
                _7727 = asuint(((_7708 == 0.0f) || _7712) ? 0.0f : _7716);
                _7728 = asuint(((_7707 == 0.0f) || _7712) ? 0.0f : _7710);
            }
            else
            {
                _7726 = 0u;
                _7727 = 0u;
                _7728 = 0u;
            }
            bool _7729 = 0.0f < _4984;
            precise float _7730 = 1.25f * _1762;
            float _7735 = _7729 ? clamp((_1762 == 0.0f) ? 0.0f : _7730, 0.0f, 1.0f) : _1762;
            precise float _7736 = _1630 * _4984;
            bool _7738 = _4984 == 0.0f;
            precise float _7742 = _1634 * _4984;
            precise float _7747 = _1638 * _4984;
            float _7752 = asfloat(_7728);
            float _7754 = _7729 ? mad(_7729 ? (((_1630 == 0.0f) || _7738) ? 0.0f : _7736) : _4972, _7735, _7752) : _7752;
            float _7755 = asfloat(_7727);
            float _7757 = _7729 ? mad(_7729 ? (((_1634 == 0.0f) || _7738) ? 0.0f : _7742) : _4978, _7735, _7755) : _7755;
            float _7758 = asfloat(_7726);
            float _7760 = _7729 ? mad(_7729 ? (((_1638 == 0.0f) || _7738) ? 0.0f : _7747) : _4984, _7735, _7758) : _7758;
            precise float _7761 = _7422 * _5493;
            bool _7762 = _7422 == 0.0f;
            bool _7763 = _5493 == 0.0f;
            float _7765 = (_7762 || _7763) ? 0.0f : _7761;
            precise float _7766 = _5493 + (-0.5f);
            precise float _7767 = _7766 * 2.0f;
            float _7768 = clamp(_7767, 0.0f, 1.0f);
            precise float _7769 = _7020 * _5493;
            bool _7770 = _7020 == 0.0f;
            float _7772 = (_7770 || _7763) ? 0.0f : _7769;
            precise float _7773 = _7560 * _1597;
            float _7776 = (_7563 || (_1597 == 0.0f)) ? 0.0f : _7773;
            precise float _7777 = _7765 * _7404;
            float _7780 = ((_7765 == 0.0f) || _7434) ? 0.0f : _7777;
            precise float _7781 = _7768 * _7754;
            bool _7782 = _7768 == 0.0f;
            precise float _7786 = _7772 * _7415;
            float _7789 = ((_7772 == 0.0f) || _7430) ? 0.0f : _7786;
            float _7790 = mad(_7768, _7754, _7698);
            float _7791 = mad(_7768, _7757, _7698);
            precise float _7792 = _7376 * _7780;
            bool _7793 = _7376 == 0.0f;
            float _7796 = (_7793 || (_7780 == 0.0f)) ? 0.0f : _7792;
            precise float _7797 = _7768 * _7757;
            precise float _7801 = _7768 * _7760;
            float _7805 = mad(_7768, _7760, _7698);
            precise float _7806 = _7776 * _7422;
            bool _7807 = _7776 == 0.0f;
            float _7809 = (_7807 || _7762) ? 0.0f : _7806;
            precise float _7810 = _7796 * _7790;
            precise float _7815 = _7776 * _7020;
            float _7817 = (_7807 || _7770) ? 0.0f : _7815;
            precise float _7818 = _7376 * _7789;
            float _7821 = (_7793 || (_7789 == 0.0f)) ? 0.0f : _7818;
            precise float _7822 = _7776 * _7421;
            bool _7823 = _7421 == 0.0f;
            float _7825 = (_7807 || _7823) ? 0.0f : _7822;
            precise float _7826 = _7809 * _7356;
            float _7829 = ((_7809 == 0.0f) || _7386) ? 0.0f : _7826;
            precise float _7830 = _7421 * _5493;
            float _7832 = (_7823 || _7763) ? 0.0f : _7830;
            precise float _7833 = _7817 * _7299;
            float _7836 = ((_7817 == 0.0f) || _7397) ? 0.0f : _7833;
            precise float _7837 = _7821 * _7791;
            precise float _7842 = _7825 * _7300;
            float _7845 = ((_7825 == 0.0f) || _7391) ? 0.0f : _7842;
            precise float _7846 = _7829 * _7423;
            bool _7848 = _7423 == 0.0f;
            float _7850 = ((_7829 == 0.0f) || _7848) ? 0.0f : _7846;
            precise float _7851 = _7832 * _7409;
            float _7854 = ((_7832 == 0.0f) || _7426) ? 0.0f : _7851;
            precise float _7855 = 1.0f - _5493;
            precise float _7856 = _7836 * _7423;
            float _7859 = ((_7836 == 0.0f) || _7848) ? 0.0f : _7856;
            precise float _7860 = _7845 * _7423;
            float _7863 = ((_7845 == 0.0f) || _7848) ? 0.0f : _7860;
            precise float _7864 = _7170 * _7850;
            float _7868 = ((_7170 == 0.0f) || (_7850 == 0.0f)) ? 0.0f : _7864;
            float _7869 = mad(0.5f, _7855, _5493);
            precise float _7870 = _7376 * _7854;
            float _7873 = (_7793 || (_7854 == 0.0f)) ? 0.0f : _7870;
            precise float _7874 = _7179 * _7859;
            float _7878 = ((_7179 == 0.0f) || (_7859 == 0.0f)) ? 0.0f : _7874;
            precise float _7879 = _7188 * _7863;
            float _7883 = ((_7188 == 0.0f) || (_7863 == 0.0f)) ? 0.0f : _7879;
            precise float _7884 = _7868 * _7869;
            bool _7885 = _7868 == 0.0f;
            bool _7886 = _7869 == 0.0f;
            precise float _7889 = _7873 * _7805;
            precise float _7894 = _7878 * _7869;
            bool _7895 = _7878 == 0.0f;
            precise float _7898 = _7883 * _7869;
            bool _7899 = _7883 == 0.0f;
            uint _9235;
            uint _9236;
            uint _9237;
            if (_7549)
            {
                float _7911 = (((_1677 | _1680) & 2147483647u) == 0u) ? asfloat(_1677 & _1680) : max(asfloat(_1677), asfloat(_1680));
                uint _7913 = asuint(_7911);
                precise float _7920 = (-0.0f) - _1723;
                precise float _7921 = 0.00019999999494757503271102905273438f * _7920;
                precise float _7925 = ((_7920 == 0.0f) ? 0.0f : _7921) + 1.0f;
                float _7926 = clamp(_7925, 0.0f, 1.0f);
                float _7927 = sqrt((((_7913 | _1682) & 2147483647u) == 0u) ? asfloat(_7913 & _1682) : max(_7911, asfloat(_1682)));
                precise float _7928 = 8.0f * _7926;
                float _7931 = (_7926 == 0.0f) ? 0.0f : _7928;
                precise float _7932 = _7931 * _7927;
                float _7936 = ((_7931 == 0.0f) || (_7927 == 0.0f)) ? 0.0f : _7932;
                uint _7937 = asuint(_7936);
                uint _7946 = uint(int((((1082130432u | _7937) & 2147483647u) == 0u) ? asfloat(1082130432u & _7937) : max(4.0f, _7936)));
                uint _9004;
                uint _9005;
                uint _9006;
                if (int(0u) < int(_7946))
                {
                    uint _7951 = min((_129 + 1184u), 2147483584u) >> 2u;
                    float3 _7961 = asfloat(uint3(march_k[284], march_k[285], march_k[286]));
                    float _7962 = _7961.x;
                    float _7963 = _7961.y;
                    float _7964 = _7961.z;
                    float _7971 = asfloat(march_k[287]);
                    float _7978 = asfloat(march_k[288]);
                    float _7985 = asfloat(march_k[289]);
                    float _7992 = asfloat(march_k[290]);
                    uint _7996;
                    uint _7998;
                    uint _8000;
                    uint _8002;
                    bool _11550;
                    bool _11552;
                    uint _7993 = 0u;
                    uint _7995 = 0u;
                    uint _7997 = 1065353216u;
                    uint _7999 = 1065353216u;
                    uint _8001 = 1065353216u;
                    uint _8003 = 0u;
                    uint _8004;
                    float _8018;
                    float _8019;
                    float _8020;
                    float _8024;
                    float _8035;
                    bool _8039;
                    for (;;)
                    {
                        precise float _8006 = 0.5f + float(int(_7995));
                        precise float _8008 = 1.0f / float(int(_7946));
                        precise float _8009 = _8006 * _8008;
                        float _8013 = ((_8006 == 0.0f) || (_8008 == 0.0f)) ? 0.0f : _8009;
                        precise float _8014 = _8013 * _8013;
                        precise float _8015 = 500.0f * _8014;
                        _8018 = (_8014 == 0.0f) ? 0.0f : _8015;
                        _8004 = asuint(_8018);
                        _8019 = mad(_7963, _8018, _1731);
                        _8020 = mad(_7962, _8018, _1732);
                        precise float _8021 = _8019 - _767;
                        precise float _8022 = _8020 - _758;
                        precise float _8023 = _8021 * _8021;
                        _8024 = mad(_7964, _8018, _1733);
                        precise float _8026 = _803 + _8024;
                        precise float _8029 = sqrt(mad(_8026, _8026, mad(_8022, _8022, _8023))) - _803;
                        precise float _8030 = _8029 - _782;
                        precise float _8031 = _8030 * _784;
                        _8035 = clamp(((_8030 == 0.0f) || _1759) ? 0.0f : _8031, 0.0f, 1.0f);
                        _8039 = (1.0f > _8035) ? (!(0.0f < _8035)) : true;
                        uint _8952;
                        uint _8953;
                        uint _8954;
                        if (_8039)
                        {
                            _8952 = 0u;
                            _8953 = 0u;
                            _8954 = 0u;
                        }
                        else
                        {
                            float _8045 = asfloat(march_k[20]);
                            float4 _8061 = heap_tex3d(min((asuint(asfloat(march_k[21]))), NULL_SLOT)).SampleLevel(samp2, float3(mad(_8045, _8020, 0.5f), mad(_8045, _8019, 0.5f), _8035), 0.0f);
                            float _8063 = _8061.x;
                            float _8064 = _8061.y;
                            float _8065 = _8061.z;
                            float _8066 = _8061.w;
                            uint _8913;
                            if ((0.0f < _8066) ? false : ((0.0f < _8065) ? false : ((0.0f < _8063) ? false : (!(0.0f < _8064)))))
                            {
                                _8913 = 0u;
                            }
                            else
                            {
                                uint _8077 = min((_129 + 1968u), 2147483584u) >> 2u;
                                float3 _8087 = asfloat(uint3(march_k[291], march_k[292], march_k[293]));
                                float _8091 = _163.x;
                                float _8092 = _163.y;
                                uint _8095 = min((_129 + 1984u), 2147483584u) >> 2u;
                                float3 _8105 = asfloat(uint3(march_k[294], march_k[295], march_k[296]));
                                uint _8123 = asuint(asfloat(march_k[25]));
                                float4 _8128 = heap_tex3d(min((_8123), NULL_SLOT)).SampleLevel(samp4, float3(mad(_8091, _8020, _8087.x), mad(_8091, _8019, _8087.y), mad(_8091, _8024, _8087.z)), 2.0f);
                                float4 _8132 = heap_tex3d(min((_8123), NULL_SLOT)).SampleLevel(samp4, float3(mad(_8092, _8020, _8105.x), mad(_8092, _8019, _8105.y), mad(_8092, _8024, _8105.z)), 2.0f);
                                precise float _8136 = 32.0f * _8035;
                                float _8139 = clamp((_8035 == 0.0f) ? 0.0f : _8136, 0.0f, 1.0f);
                                precise float _8140 = _8139 * _8063;
                                bool _8141 = _8139 == 0.0f;
                                float _8144 = (_8141 || (_8063 == 0.0f)) ? 0.0f : _8140;
                                precise float _8145 = _8139 * _8064;
                                float _8148 = (_8141 || (_8064 == 0.0f)) ? 0.0f : _8145;
                                precise float _8149 = _8139 * _8065;
                                float _8152 = (_8141 || (_8065 == 0.0f)) ? 0.0f : _8149;
                                precise float _8153 = _8139 * _8066;
                                float _8156 = (_8141 || (_8066 == 0.0f)) ? 0.0f : _8153;
                                float _8157 = mad(_8128.x, 2.0f, -1.0f);
                                float _8158 = mad(_8128.y, 2.0f, -1.0f);
                                float _8159 = mad(_8132.y, 2.0f, -1.0f);
                                float _8160 = mad(_8132.x, 2.0f, -1.0f);
                                uint _8346;
                                if ((0.0f < _8144) ? false : true)
                                {
                                    _8346 = 0u;
                                }
                                else
                                {
                                    uint _8165 = min((_129 + 2384u), 2147483584u) >> 2u;
                                    float4 _8178 = asfloat(uint4(march_k[297], march_k[298], march_k[299], march_k[300]));
                                    float _8181 = _8178.z;
                                    uint _8185 = min((_129 + 2976u), 2147483584u) >> 2u;
                                    float4 _8195 = asfloat(uint4(march_k[301], march_k[302], _789, march_k[303]));
                                    float _8196 = _8195.x;
                                    float _8197 = _8195.y;
                                    float _8198 = _8195.w;
                                    uint _8201 = min((_129 + 2992u), 2147483584u) >> 2u;
                                    float4 _8211 = asfloat(uint4(march_k[304], march_k[305], _789, march_k[306]));
                                    uint _8217 = min((_129 + 3008u), 2147483584u) >> 2u;
                                    float4 _8227 = asfloat(uint4(march_k[307], _789, march_k[308], march_k[309]));
                                    float _8228 = _8227.x;
                                    uint _8233 = min((_129 + 3024u), 2147483584u) >> 2u;
                                    float4 _8243 = asfloat(uint4(march_k[310], march_k[311], _789, march_k[312]));
                                    float _8244 = _8243.x;
                                    float _8245 = _8243.y;
                                    float _8246 = _8243.w;
                                    uint _8249 = min((_129 + 3040u), 2147483584u) >> 2u;
                                    float4 _8259 = asfloat(uint4(march_k[313], march_k[314], _789, march_k[315]));
                                    precise float _8263 = _8211.y - _8197;
                                    precise float _8265 = _8259.w - _8246;
                                    precise float _8267 = _8211.x - _8196;
                                    precise float _8269 = _8211.w - _8198;
                                    precise float _8271 = _8245 * _8160;
                                    float _8277 = clamp(mad(_8035, _8227.w, _8227.z), 0.0f, 1.0f);
                                    uint _8278 = (asuint(_8265));
                                    uint _8279 = (asuint(_8263));
                                    uint _8280 = (asuint(_8269));
                                    uint _8281 = (asuint(_8267));
                                    precise float _8282 = _8244 * _8157;
                                    float _8293 = mad(asfloat(_8280), _8277, _8198);
                                    precise float _8294 = _8228 * _8144;
                                    float _8299 = clamp(((_8228 == 0.0f) || (_8144 == 0.0f)) ? 0.0f : _8294, 0.0f, 1.0f);
                                    precise float _8304 = _8293 * _8299;
                                    float _8308 = ((_8293 == 0.0f) || (_8299 == 0.0f)) ? 0.0f : _8304;
                                    float _8309 = mad(mad(_8259.x, _8158, ((_8244 == 0.0f) || (_8157 == 0.0f)) ? 0.0f : _8282), mad(asfloat(_8281), _8277, _8196), mad(mad(_8259.y, _8159, ((_8245 == 0.0f) || (_8160 == 0.0f)) ? 0.0f : _8271), mad(asfloat(_8279), _8277, _8197), mad(asfloat(_8278), _8144, _8246)));
                                    precise float _8310 = _8178.w - _8181;
                                    precise float _8312 = _8308 * _8309;
                                    float _8316 = ((_8308 == 0.0f) || (_8309 == 0.0f)) ? 0.0f : _8312;
                                    uint _8318 = (asuint(_8310));
                                    float _8322 = ((asuint(_8316) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _8316);
                                    precise float _8323 = (-0.0f) - _8322;
                                    precise float _8325 = _7971 * _8322;
                                    float _8329 = ((_7971 == 0.0f) || (_8322 == 0.0f)) ? 0.0f : _8325;
                                    float _8334 = mad(asfloat(_8318), clamp(mad(abs(mad(_8323, _7971, _8144)), _8178.y, _8178.x), 0.0f, 1.0f), _8181);
                                    precise float _8335 = _8334 * _8329;
                                    float _8339 = ((_8334 == 0.0f) || (_8329 == 0.0f)) ? 0.0f : _8335;
                                    _8346 = asuint(((asuint(_8339) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _8339));
                                }
                                uint _8536;
                                if ((0.0f < _8148) ? false : true)
                                {
                                    _8536 = _8346;
                                }
                                else
                                {
                                    uint _8351 = min((_129 + 2384u), 2147483584u) >> 2u;
                                    float4 _8364 = asfloat(uint4(march_k[316], march_k[317], march_k[318], march_k[319]));
                                    float _8367 = _8364.z;
                                    uint _8371 = min((_129 + 3088u), 2147483584u) >> 2u;
                                    float4 _8381 = asfloat(uint4(march_k[320], march_k[321], _789, march_k[322]));
                                    float _8382 = _8381.x;
                                    float _8383 = _8381.y;
                                    float _8384 = _8381.w;
                                    uint _8387 = min((_129 + 3104u), 2147483584u) >> 2u;
                                    float4 _8397 = asfloat(uint4(march_k[323], march_k[324], _789, march_k[325]));
                                    uint _8403 = min((_129 + 3120u), 2147483584u) >> 2u;
                                    float4 _8413 = asfloat(uint4(march_k[326], _789, march_k[327], march_k[328]));
                                    float _8414 = _8413.x;
                                    uint _8419 = min((_129 + 3136u), 2147483584u) >> 2u;
                                    float4 _8429 = asfloat(uint4(march_k[329], march_k[330], _789, march_k[331]));
                                    float _8430 = _8429.x;
                                    float _8431 = _8429.y;
                                    float _8432 = _8429.w;
                                    uint _8435 = min((_129 + 3152u), 2147483584u) >> 2u;
                                    float4 _8445 = asfloat(uint4(march_k[332], march_k[333], _789, march_k[334]));
                                    precise float _8449 = _8397.y - _8383;
                                    precise float _8451 = _8445.w - _8432;
                                    precise float _8453 = _8397.x - _8382;
                                    precise float _8455 = _8397.w - _8384;
                                    precise float _8457 = _8431 * _8160;
                                    float _8463 = clamp(mad(_8035, _8413.w, _8413.z), 0.0f, 1.0f);
                                    uint _8464 = (asuint(_8451));
                                    uint _8465 = (asuint(_8449));
                                    uint _8466 = (asuint(_8455));
                                    uint _8467 = (asuint(_8453));
                                    precise float _8468 = _8430 * _8157;
                                    float _8479 = mad(asfloat(_8466), _8463, _8384);
                                    precise float _8480 = _8414 * _8148;
                                    float _8485 = clamp(((_8414 == 0.0f) || (_8148 == 0.0f)) ? 0.0f : _8480, 0.0f, 1.0f);
                                    precise float _8490 = _8479 * _8485;
                                    float _8494 = ((_8479 == 0.0f) || (_8485 == 0.0f)) ? 0.0f : _8490;
                                    float _8495 = mad(mad(_8445.x, _8158, ((_8430 == 0.0f) || (_8157 == 0.0f)) ? 0.0f : _8468), mad(asfloat(_8467), _8463, _8382), mad(mad(_8445.y, _8159, ((_8431 == 0.0f) || (_8160 == 0.0f)) ? 0.0f : _8457), mad(asfloat(_8465), _8463, _8383), mad(asfloat(_8464), _8148, _8432)));
                                    precise float _8496 = _8364.w - _8367;
                                    precise float _8498 = _8494 * _8495;
                                    float _8502 = ((_8494 == 0.0f) || (_8495 == 0.0f)) ? 0.0f : _8498;
                                    uint _8504 = (asuint(_8496));
                                    float _8508 = ((asuint(_8502) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _8502);
                                    precise float _8509 = (-0.0f) - _8508;
                                    precise float _8511 = _7978 * _8508;
                                    float _8515 = ((_7978 == 0.0f) || (_8508 == 0.0f)) ? 0.0f : _8511;
                                    float _8520 = mad(asfloat(_8504), clamp(mad(abs(mad(_8509, _7978, _8148)), _8364.y, _8364.x), 0.0f, 1.0f), _8367);
                                    precise float _8521 = _8520 * _8515;
                                    float _8525 = ((_8520 == 0.0f) || (_8515 == 0.0f)) ? 0.0f : _8521;
                                    uint _8526 = asuint(_8525);
                                    _8536 = asuint((((_8346 | _8526) & 2147483647u) == 0u) ? asfloat(_8346 & _8526) : max(asfloat(_8346), _8525));
                                }
                                uint _8726;
                                if ((0.0f < _8152) ? false : true)
                                {
                                    _8726 = _8536;
                                }
                                else
                                {
                                    uint _8541 = min((_129 + 2384u), 2147483584u) >> 2u;
                                    float4 _8554 = asfloat(uint4(march_k[335], march_k[336], march_k[337], march_k[338]));
                                    float _8557 = _8554.z;
                                    uint _8561 = min((_129 + 3200u), 2147483584u) >> 2u;
                                    float4 _8571 = asfloat(uint4(march_k[339], march_k[340], _789, march_k[341]));
                                    float _8572 = _8571.x;
                                    float _8573 = _8571.y;
                                    float _8574 = _8571.w;
                                    uint _8577 = min((_129 + 3216u), 2147483584u) >> 2u;
                                    float4 _8587 = asfloat(uint4(march_k[342], march_k[343], _789, march_k[344]));
                                    uint _8593 = min((_129 + 3232u), 2147483584u) >> 2u;
                                    float4 _8603 = asfloat(uint4(march_k[345], _789, march_k[346], march_k[347]));
                                    float _8604 = _8603.x;
                                    uint _8609 = min((_129 + 3248u), 2147483584u) >> 2u;
                                    float4 _8619 = asfloat(uint4(march_k[348], march_k[349], _789, march_k[350]));
                                    float _8620 = _8619.x;
                                    float _8621 = _8619.y;
                                    float _8622 = _8619.w;
                                    uint _8625 = min((_129 + 3264u), 2147483584u) >> 2u;
                                    float4 _8635 = asfloat(uint4(march_k[351], march_k[352], _789, march_k[353]));
                                    precise float _8639 = _8587.y - _8573;
                                    precise float _8641 = _8635.w - _8622;
                                    precise float _8643 = _8587.x - _8572;
                                    precise float _8645 = _8587.w - _8574;
                                    precise float _8647 = _8621 * _8160;
                                    float _8653 = clamp(mad(_8035, _8603.w, _8603.z), 0.0f, 1.0f);
                                    uint _8654 = (asuint(_8641));
                                    uint _8655 = (asuint(_8639));
                                    uint _8656 = (asuint(_8645));
                                    uint _8657 = (asuint(_8643));
                                    precise float _8658 = _8620 * _8157;
                                    float _8669 = mad(asfloat(_8656), _8653, _8574);
                                    precise float _8670 = _8604 * _8152;
                                    float _8675 = clamp(((_8604 == 0.0f) || (_8152 == 0.0f)) ? 0.0f : _8670, 0.0f, 1.0f);
                                    precise float _8680 = _8669 * _8675;
                                    float _8684 = ((_8669 == 0.0f) || (_8675 == 0.0f)) ? 0.0f : _8680;
                                    float _8685 = mad(mad(_8635.x, _8158, ((_8620 == 0.0f) || (_8157 == 0.0f)) ? 0.0f : _8658), mad(asfloat(_8657), _8653, _8572), mad(mad(_8635.y, _8159, ((_8621 == 0.0f) || (_8160 == 0.0f)) ? 0.0f : _8647), mad(asfloat(_8655), _8653, _8573), mad(asfloat(_8654), _8152, _8622)));
                                    precise float _8686 = _8554.w - _8557;
                                    precise float _8688 = _8684 * _8685;
                                    float _8692 = ((_8684 == 0.0f) || (_8685 == 0.0f)) ? 0.0f : _8688;
                                    uint _8694 = (asuint(_8686));
                                    float _8698 = ((asuint(_8692) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _8692);
                                    precise float _8699 = (-0.0f) - _8698;
                                    precise float _8701 = _7985 * _8698;
                                    float _8705 = ((_7985 == 0.0f) || (_8698 == 0.0f)) ? 0.0f : _8701;
                                    float _8710 = mad(asfloat(_8694), clamp(mad(abs(mad(_8699, _7985, _8152)), _8554.y, _8554.x), 0.0f, 1.0f), _8557);
                                    precise float _8711 = _8710 * _8705;
                                    float _8715 = ((_8710 == 0.0f) || (_8705 == 0.0f)) ? 0.0f : _8711;
                                    uint _8716 = asuint(_8715);
                                    _8726 = asuint((((_8536 | _8716) & 2147483647u) == 0u) ? asfloat(_8536 & _8716) : max(asfloat(_8536), _8715));
                                }
                                uint _11677;
                                if ((0.0f < _8156) ? false : true)
                                {
                                    _11677 = _8726;
                                }
                                else
                                {
                                    uint _8731 = min((_129 + 2384u), 2147483584u) >> 2u;
                                    float4 _8744 = asfloat(uint4(march_k[354], march_k[355], march_k[356], march_k[357]));
                                    float _8747 = _8744.z;
                                    uint _8751 = min((_129 + 3312u), 2147483584u) >> 2u;
                                    float4 _8761 = asfloat(uint4(march_k[358], march_k[359], _789, march_k[360]));
                                    float _8762 = _8761.x;
                                    float _8763 = _8761.y;
                                    float _8764 = _8761.w;
                                    uint _8767 = min((_129 + 3328u), 2147483584u) >> 2u;
                                    float4 _8777 = asfloat(uint4(march_k[361], march_k[362], _789, march_k[363]));
                                    uint _8783 = min((_129 + 3344u), 2147483584u) >> 2u;
                                    float4 _8793 = asfloat(uint4(march_k[364], _789, march_k[365], march_k[366]));
                                    float _8794 = _8793.x;
                                    uint _8799 = min((_129 + 3360u), 2147483584u) >> 2u;
                                    float4 _8809 = asfloat(uint4(march_k[367], march_k[368], _789, march_k[369]));
                                    float _8810 = _8809.x;
                                    float _8811 = _8809.y;
                                    float _8812 = _8809.w;
                                    uint _8815 = min((_129 + 3376u), 2147483584u) >> 2u;
                                    float4 _8825 = asfloat(uint4(march_k[370], march_k[371], _789, march_k[372]));
                                    precise float _8829 = _8744.w - _8747;
                                    precise float _8830 = _8777.y - _8763;
                                    precise float _8832 = _8825.w - _8812;
                                    precise float _8834 = _8777.x - _8762;
                                    precise float _8836 = _8777.w - _8764;
                                    precise float _8838 = _8811 * _8160;
                                    float _8844 = clamp(mad(_8035, _8793.w, _8793.z), 0.0f, 1.0f);
                                    uint _8845 = (asuint(_8830));
                                    uint _8846 = (asuint(_8832));
                                    uint _8847 = (asuint(_8836));
                                    uint _8848 = (asuint(_8834));
                                    precise float _8849 = _8810 * _8157;
                                    float _8861 = mad(asfloat(_8847), _8844, _8764);
                                    precise float _8862 = _8794 * _8156;
                                    float _8867 = clamp(((_8794 == 0.0f) || (_8156 == 0.0f)) ? 0.0f : _8862, 0.0f, 1.0f);
                                    precise float _8871 = _8861 * _8867;
                                    float _8875 = ((_8861 == 0.0f) || (_8867 == 0.0f)) ? 0.0f : _8871;
                                    float _8876 = mad(mad(_8825.x, _8158, ((_8810 == 0.0f) || (_8157 == 0.0f)) ? 0.0f : _8849), mad(asfloat(_8848), _8844, _8762), mad(mad(_8825.y, _8159, ((_8811 == 0.0f) || (_8160 == 0.0f)) ? 0.0f : _8838), mad(asfloat(_8845), _8844, _8763), mad(asfloat(_8846), _8156, _8812)));
                                    precise float _8877 = _8875 * _8876;
                                    float _8881 = ((_8875 == 0.0f) || (_8876 == 0.0f)) ? 0.0f : _8877;
                                    float _8886 = ((asuint(_8881) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _8881);
                                    precise float _8887 = (-0.0f) - _8886;
                                    precise float _8889 = _7992 * _8886;
                                    float _8893 = ((_7992 == 0.0f) || (_8886 == 0.0f)) ? 0.0f : _8889;
                                    float _8897 = mad(_8829, clamp(mad(abs(mad(_8887, _7992, _8156)), _8744.y, _8744.x), 0.0f, 1.0f), _8747);
                                    precise float _8898 = _8897 * _8893;
                                    float _8902 = ((_8897 == 0.0f) || (_8893 == 0.0f)) ? 0.0f : _8898;
                                    uint _8903 = asuint(_8902);
                                    _11677 = asuint((((_8726 | _8903) & 2147483647u) == 0u) ? asfloat(_8726 & _8903) : max(asfloat(_8726), _8902));
                                }
                                _8913 = _11677;
                            }
                            float _8914 = asfloat(_8913);
                            float _8919 = clamp(((_8913 & 2147483647u) == 0u) ? _8914 : max(_8914, _8914), 0.0f, 1.0f);
                            uint _8922 = min((_129 + 944u), 2147483584u) >> 2u;
                            float3 _8932 = asfloat(uint3(march_k[373], march_k[374], march_k[375]));
                            float _8933 = _8932.x;
                            float _8934 = _8932.y;
                            float _8935 = _8932.z;
                            precise float _8936 = _8933 * _8919;
                            bool _8938 = _8919 == 0.0f;
                            precise float _8942 = _8934 * _8919;
                            precise float _8947 = _8935 * _8919;
                            _8952 = asuint(((_8935 == 0.0f) || _8938) ? 0.0f : _8947);
                            _8953 = asuint(((_8934 == 0.0f) || _8938) ? 0.0f : _8942);
                            _8954 = asuint(((_8933 == 0.0f) || _8938) ? 0.0f : _8936);
                        }
                        precise float _8956 = _8018 - asfloat(_8003);
                        precise float _8957 = (-1.44269502162933349609375f) * _8956;
                        float _8959 = (_8956 == 0.0f) ? 0.0f : _8957;
                        float _8960 = asfloat(_8954);
                        precise float _8961 = _8959 * _8960;
                        bool _8962 = _8959 == 0.0f;
                        float _8966 = asfloat(_8953);
                        precise float _8967 = _8959 * _8966;
                        float _8971 = asfloat(_8952);
                        precise float _8972 = _8959 * _8971;
                        float _8976 = exp2((_8962 || (_8960 == 0.0f)) ? 0.0f : _8961);
                        float _8977 = exp2((_8962 || (_8966 == 0.0f)) ? 0.0f : _8967);
                        float _8978 = exp2((_8962 || (_8971 == 0.0f)) ? 0.0f : _8972);
                        float _8979 = asfloat(_8001);
                        precise float _8980 = _8976 * _8979;
                        float _8984 = ((_8976 == 0.0f) || (_8979 == 0.0f)) ? 0.0f : _8980;
                        _8002 = asuint(_8984);
                        float _8985 = asfloat(_7999);
                        precise float _8986 = _8977 * _8985;
                        float _8990 = ((_8977 == 0.0f) || (_8985 == 0.0f)) ? 0.0f : _8986;
                        _8000 = asuint(_8990);
                        float _8992 = asfloat(_7997);
                        precise float _8993 = _8978 * _8992;
                        float _8997 = ((_8978 == 0.0f) || (_8992 == 0.0f)) ? 0.0f : _8993;
                        _7998 = asuint(_8997);
                        if ((0.0f == _8997) || ((0.0f == _8990) || (0.0f == _8984)))
                        {
                            _11550 = false;
                            _11552 = false;
                            break;
                        }
                        _7996 = _7995 + 1u;
                        if (int(_7996) >= int(_7946))
                        {
                            _11550 = true;
                            _11552 = false;
                            break;
                        }
                        else
                        {
                            uint _7994 = _7993 + 1u;
                            if (_7994 < 4096u)
                            {
                                _7993 = _7994;
                                _7995 = _7996;
                                _7997 = _7998;
                                _7999 = _8000;
                                _8001 = _8002;
                                _8003 = _8004;
                                continue;
                            }
                            else
                            {
                                _11550 = _11779;
                                _11552 = true;
                                break;
                            }
                        }
                    }
                    if (_11552)
                    {
                        _11540 = false;
                        _11560 = _789;
                        _11562 = _789;
                        _11564 = _789;
                        _11566 = _789;
                        _11568 = _789;
                        _11570 = _789;
                        _11572 = _789;
                        _11574 = _789;
                        _11576 = _789;
                        _11578 = _789;
                        _11580 = _789;
                        _11582 = _789;
                        _11584 = _789;
                        _11586 = _789;
                        _11588 = _789;
                        _11590 = _789;
                        _11592 = _789;
                        _11594 = _789;
                        _11596 = _789;
                        _11598 = _789;
                        _11600 = _789;
                        _11602 = _789;
                        _11604 = _789;
                        break;
                    }
                    uint _11674;
                    uint _11675;
                    uint _11676;
                    if (_11550)
                    {
                        _11674 = _7998;
                        _11675 = _8000;
                        _11676 = _8002;
                    }
                    else
                    {
                        _11674 = _7998;
                        _11675 = _8000;
                        _11676 = _8002;
                    }
                    _9004 = _11674;
                    _9005 = _11675;
                    _9006 = _11676;
                }
                else
                {
                    _9004 = 1065353216u;
                    _9005 = 1065353216u;
                    _9006 = 1065353216u;
                }
                precise float _9007 = (-0.100000001490116119384765625f) + _5477;
                precise float _9010 = (-0.00999999977648258209228515625f) + asfloat(_9006);
                precise float _9013 = (-0.00999999977648258209228515625f) + asfloat(_9005);
                precise float _9015 = (-0.00999999977648258209228515625f) + asfloat(_9004);
                precise float _9016 = _9007 + (((_5479 == 0.0f) || (_5487 == 0.0f)) ? 0.0f : _5488);
                precise float _9017 = 1.01010096073150634765625f * _9010;
                float _9021 = clamp((_9010 == 0.0f) ? 0.0f : _9017, 0.0f, 1.0f);
                precise float _9022 = (-0.0f) - _9010;
                precise float _9023 = _9022 * 1.01010096073150634765625f;
                precise float _9026 = ((_9022 == 0.0f) ? 0.0f : _9023) + 1.0f;
                precise float _9028 = 1.01010096073150634765625f * _9015;
                float _9031 = clamp((_9015 == 0.0f) ? 0.0f : _9028, 0.0f, 1.0f);
                precise float _9032 = (-0.0f) - _9015;
                precise float _9033 = _9032 * 1.01010096073150634765625f;
                precise float _9036 = ((_9032 == 0.0f) ? 0.0f : _9033) + 1.0f;
                precise float _9038 = 1.01010096073150634765625f * _9013;
                float _9041 = clamp((_9013 == 0.0f) ? 0.0f : _9038, 0.0f, 1.0f);
                precise float _9042 = (-0.0f) - _9013;
                precise float _9043 = _9042 * 1.01010096073150634765625f;
                precise float _9046 = ((_9042 == 0.0f) ? 0.0f : _9043) + 1.0f;
                precise float _9048 = 1.111111164093017578125f * _9016;
                float _9052 = clamp((_9016 == 0.0f) ? 0.0f : _9048, 0.0f, 1.0f);
                float _9062 = (((_4917 | _4916) & 2147483647u) == 0u) ? asfloat(_4917 & _4916) : max(asfloat(_4917), asfloat(_4916));
                uint _9064 = asuint(_9062);
                float _9070 = (((_9064 | _4915) & 2147483647u) == 0u) ? asfloat(_9064 & _4915) : max(_9062, asfloat(_4915));
                float _9071 = mad(0.5f, clamp(_9036, 0.0f, 1.0f), _9031);
                float _9072 = mad(0.5f, clamp(_9026, 0.0f, 1.0f), _9021);
                float _9073 = mad(0.5f, clamp(_9046, 0.0f, 1.0f), _9041);
                float _9074 = asfloat(_7003);
                precise float _9075 = _9052 * _9074;
                bool _9076 = _9052 == 0.0f;
                uint _9084 = min((_129 + 2080u), 2147483584u) >> 2u;
                float3 _9094 = asfloat(uint3(march_k[376], march_k[377], march_k[378]));
                uint _9101 = min((_129 + 2096u), 2147483584u) >> 2u;
                float3 _9111 = asfloat(uint3(march_k[379], march_k[380], march_k[381]));
                precise float _9115 = _9072 * _7868;
                precise float _9119 = _9073 * _7878;
                precise float _9123 = _9071 * _7883;
                float _9127 = asfloat(_7004);
                precise float _9129 = _9052 * _9127;
                float _9133 = asfloat(_7005);
                precise float _9134 = _9052 * _9133;
                float _9139 = abs(_7232.w);
                float _9140 = mad(_9139, mad(_9052, _9074, -1.0f), 1.0f);
                float _9141 = mad(_9139, mad(_9052, _9127, -1.0f), 1.0f);
                precise float _9142 = _7436 * _9021;
                bool _9144 = _9021 == 0.0f;
                float _9146 = ((_7436 == 0.0f) || _9144) ? 0.0f : _9142;
                precise float _9147 = _7432 * _9041;
                bool _9149 = _9041 == 0.0f;
                float _9151 = ((_7432 == 0.0f) || _9149) ? 0.0f : _9147;
                float _9152 = mad(_9139, mad(_9052, _9133, -1.0f), 1.0f);
                precise float _9153 = _9140 * _9021;
                precise float _9157 = (-0.0f) - _9140;
                precise float _9159 = _9141 * _9041;
                precise float _9163 = (-0.0f) - _9141;
                precise float _9165 = _7428 * _9031;
                bool _9167 = _9031 == 0.0f;
                float _9169 = ((_7428 == 0.0f) || _9167) ? 0.0f : _9165;
                precise float _9170 = _9152 * _9031;
                float _9177 = clamp(mad(_9070, _9094.x, _9111.x), 0.0f, 1.0f);
                precise float _9180 = (-0.0f) - _9152;
                float _9184 = clamp(mad(_9070, _9094.z, _9111.z), 0.0f, 1.0f);
                precise float _9185 = _9177 * _1603;
                float _9191 = asfloat(_7638);
                precise float _9192 = _9184 * _9191;
                bool _9193 = _9184 == 0.0f;
                float _9197 = mad(0.3183098733425140380859375f, clamp(mad(_9070, _9094.y, _9111.y), 0.0f, 1.0f), ((_9177 == 0.0f) || (_1603 == 0.0f)) ? 0.0f : _9185);
                precise float _9198 = _9197 + ((_7782 || (_7754 == 0.0f)) ? 0.0f : _7781);
                precise float _9199 = _9197 + ((_7782 || (_7757 == 0.0f)) ? 0.0f : _7797);
                precise float _9200 = _9197 + ((_7782 || (_7760 == 0.0f)) ? 0.0f : _7801);
                precise float _9201 = _9146 * _9198;
                precise float _9206 = _9151 * _9199;
                precise float _9211 = _9169 * _9200;
                float _9216 = asfloat(_7637);
                precise float _9217 = _9184 * _9216;
                float _9221 = asfloat(_7636);
                precise float _9222 = _9184 * _9221;
                _9235 = asuint(mad((_9193 || (_9221 == 0.0f)) ? 0.0f : _9222, mad(0.75f, mad(_9180, _9031, 1.0f), ((_9152 == 0.0f) || _9167) ? 0.0f : _9170), mad(((_9169 == 0.0f) || (_9200 == 0.0f)) ? 0.0f : _9211, (_9076 || (_9133 == 0.0f)) ? 0.0f : _9134, ((_9071 == 0.0f) || _7899) ? 0.0f : _9123)));
                _9236 = asuint(mad((_9193 || (_9216 == 0.0f)) ? 0.0f : _9217, mad(0.75f, mad(_9163, _9041, 1.0f), ((_9141 == 0.0f) || _9149) ? 0.0f : _9159), mad(((_9151 == 0.0f) || (_9199 == 0.0f)) ? 0.0f : _9206, (_9076 || (_9127 == 0.0f)) ? 0.0f : _9129, ((_9073 == 0.0f) || _7895) ? 0.0f : _9119)));
                _9237 = asuint(mad((_9193 || (_9191 == 0.0f)) ? 0.0f : _9192, mad(0.75f, mad(_9157, _9021, 1.0f), ((_9140 == 0.0f) || _9144) ? 0.0f : _9153), mad(((_9146 == 0.0f) || (_9198 == 0.0f)) ? 0.0f : _9201, (_9076 || (_9074 == 0.0f)) ? 0.0f : _9075, ((_9072 == 0.0f) || _7885) ? 0.0f : _9115)));
            }
            else
            {
                _9235 = 0u;
                _9236 = 0u;
                _9237 = 0u;
            }
            uint _9241 = min((_129 + 2176u), 2147483584u) >> 2u;
            float3 _9251 = asfloat(uint3(march_k[382], march_k[383], march_k[384]));
            uint _9268 = min((_129 + 2224u), 2147483584u) >> 2u;
            float4 _9281 = asfloat(uint4(march_k[385], march_k[386], march_k[387], march_k[388]));
            uint _9289 = min((_129 + 2240u), 2147483584u) >> 2u;
            float4 _9302 = asfloat(uint4(march_k[389], march_k[390], march_k[391], march_k[392]));
            float _9305 = _9302.z;
            precise float _9307 = 1.0f / asfloat(uint3(_789, _789, march_k[393])).z;
            uint _9313 = min((_129 + 2256u), 2147483584u) >> 2u;
            float4 _9326 = asfloat(uint4(march_k[394], march_k[395], march_k[396], march_k[397]));
            float _9329 = _9326.z;
            float _9330 = _9326.w;
            precise float _9331 = _1733 * _9307;
            precise float _9337 = 1.0f + log2((_7011 || (_9307 == 0.0f)) ? 0.0f : _9331);
            precise float _9338 = _7668.w + _9337;
            float4 _9358 = heap_tex2d(min((asuint(asfloat(march_k[398]))), NULL_SLOT)).SampleLevel(samp5, float2(mad(_9281.z, _1732, _9281.x), mad(_9281.w, _1731, _9281.y)), ((asuint(_9338) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _9338));
            uint _9366 = min((_129 + 2192u), 2147483584u) >> 2u;
            float4 _9377 = asfloat(uint4(_789, march_k[399], march_k[400], march_k[401]));
            float _9380 = _9377.w;
            precise float _9381 = _3837 * _3837;
            uint _9385 = min((_129 + 2880u), 2147483584u) >> 2u;
            float4 _9396 = asfloat(uint4(_789, march_k[402], march_k[403], march_k[404]));
            precise float _9402 = _9302.w - _9305;
            precise float _9405 = 1.0f - mad(_9377.z, _1733, _9377.y);
            float _9409 = log2(clamp(_9405, 0.0f, 1.0f));
            float _9410 = mad(_9402, clamp(mad(sqrt(mad(_3845, _3845, mad(_3838, _3838, _9381))), _9302.x, _9302.y), 0.0f, 1.0f), _9305);
            precise float _9411 = _9380 * _9409;
            float _9416 = exp2(((_9380 == 0.0f) || (_9409 == 0.0f)) ? 0.0f : _9411);
            float _9417 = mad(_9251.x, _9358.x, _9396.y);
            float _9418 = mad(_9251.y, _9358.y, _9396.z);
            float _9419 = mad(_9251.z, _9358.z, _9396.w);
            precise float _9420 = _9416 * _9417;
            bool _9421 = _9416 == 0.0f;
            float _9424 = (_9421 || (_9417 == 0.0f)) ? 0.0f : _9420;
            precise float _9425 = _9416 * _9418;
            float _9428 = (_9421 || (_9418 == 0.0f)) ? 0.0f : _9425;
            precise float _9429 = _9416 * _9419;
            float _9432 = (_9421 || (_9419 == 0.0f)) ? 0.0f : _9429;
            precise float _9433 = _9424 * _9410;
            bool _9435 = _9410 == 0.0f;
            float _9437 = ((_9424 == 0.0f) || _9435) ? 0.0f : _9433;
            precise float _9438 = _9428 * _9410;
            float _9441 = ((_9428 == 0.0f) || _9435) ? 0.0f : _9438;
            precise float _9442 = _9432 * _9410;
            float _9445 = ((_9432 == 0.0f) || _9435) ? 0.0f : _9442;
            uint _9466;
            if (_9329 == (-1.0f))
            {
                _9466 = 1065353216u;
            }
            else
            {
                precise float _9446 = _1731 - _9326.y;
                precise float _9447 = _1732 - _9326.x;
                precise float _9448 = 1.0f - _9330;
                precise float _9449 = _9446 * _9446;
                precise float _9452 = 1.0f / _9448;
                precise float _9453 = (-0.0f) - _9330;
                float _9454 = mad(_9329, sqrt(mad(_9447, _9447, _9449)), _9453);
                precise float _9455 = _9454 * _9452;
                float _9460 = clamp(((_9454 == 0.0f) || (_9452 == 0.0f)) ? 0.0f : _9455, 0.0f, 1.0f);
                precise float _9461 = (-2.0f) * _9460;
                precise float _9462 = _9461 + 3.0f;
                precise float _9463 = _9460 * _9460;
                _9466 = asuint(mad(_9463, _9462, 9.9999997473787516355514526367188e-05f));
            }
            float _9467 = asfloat(_9466);
            precise float _9468 = _9441 * _9467;
            bool _9470 = _9467 == 0.0f;
            float _9472 = ((_9441 == 0.0f) || _9470) ? 0.0f : _9468;
            precise float _9474 = _7581 + ((_7899 || _7886) ? 0.0f : _7898);
            precise float _9475 = (-0.25f) + _5493;
            precise float _9477 = _9437 * _9467;
            float _9480 = ((_9437 == 0.0f) || _9470) ? 0.0f : _9477;
            precise float _9481 = _9445 * _9467;
            float _9484 = ((_9445 == 0.0f) || _9470) ? 0.0f : _9481;
            precise float _9485 = _7576 + ((_7885 || _7886) ? 0.0f : _7884);
            precise float _9486 = _2207 * _7020;
            float _9489 = ((_2207 == 0.0f) || _7770) ? 0.0f : _9486;
            float _9490 = asfloat(_5472 ? _4948 : 1065353216u);
            precise float _9492 = _9472 * _7560;
            precise float _9496 = 1.33333337306976318359375f * _9475;
            float _9500 = clamp((_9475 == 0.0f) ? 0.0f : _9496, 0.0f, 1.0f);
            precise float _9501 = _7571 + ((_7895 || _7886) ? 0.0f : _7894);
            precise float _9504 = _2203 * _7422;
            float _9507 = ((_2203 == 0.0f) || _7762) ? 0.0f : _9504;
            precise float _9508 = _2183 * _7421;
            float _9511 = ((_2183 == 0.0f) || _7823) ? 0.0f : _9508;
            precise float _9512 = _9480 * _7560;
            precise float _9516 = _9484 * _7560;
            uint _9521 = 1224u + _287;
            float _9529 = asfloat(march_k[405]);
            precise float _9531 = _9489 * _9500;
            bool _9533 = _9500 == 0.0f;
            float _9535 = ((_9489 == 0.0f) || _9533) ? 0.0f : _9531;
            float _9537 = asfloat(_9236);
            float _9538 = asfloat(_4916);
            precise float _9539 = _9537 * _9538;
            float _9544 = asfloat(_9237);
            float _9545 = asfloat(_4917);
            precise float _9546 = _9544 * _9545;
            precise float _9552 = _9507 * _9500;
            float _9555 = ((_9507 == 0.0f) || _9533) ? 0.0f : _9552;
            float _9557 = asfloat(_9235);
            float _9558 = asfloat(_4915);
            precise float _9559 = _9557 * _9558;
            precise float _9565 = _9511 * _9500;
            float _9568 = ((_9511 == 0.0f) || _9533) ? 0.0f : _9565;
            float _9570 = asfloat(_4914);
            precise float _9571 = _9545 + _9570;
            float _9572 = asfloat(_4913);
            precise float _9573 = _9538 + _9572;
            float _9574 = asfloat(_4912);
            precise float _9575 = _9558 + _9574;
            precise float _9582 = _9571 + _7639;
            uint _9583 = asuint(_9582);
            precise float _9584 = _9573 + _7640;
            uint _9585 = asuint(_9584);
            float _9586 = min(_9535, 0.0f);
            bool _9594 = (asuint(_9529) & 2147483647u) > 2139095040u;
            float _9596 = (((asuint(_9535) & 2147483647u) > 2139095040u) || _9594) ? min(_9586, _9529) : max(_9586, min(max(_9535, 0.0f), _9529));
            float _9597 = min(_9555, 0.0f);
            float _9605 = (((asuint(_9555) & 2147483647u) > 2139095040u) || _9594) ? min(_9597, _9529) : max(_9597, min(max(_9555, 0.0f), _9529));
            float _9606 = min(_9568, 0.0f);
            float _9614 = (((asuint(_9568) & 2147483647u) > 2139095040u) || _9594) ? min(_9606, _9529) : max(_9606, min(max(_9568, 0.0f), _9529));
            precise float _9617 = _9596 * _7560;
            precise float _9621 = _1721 + _1700;
            _1654 = asuint(_9621);
            precise float _9622 = _9605 * _7560;
            precise float _9627 = _9614 * _7560;
            precise float _9631 = _9575 + _7641;
            uint _9632 = asuint(_9631);
            float _9633 = asfloat(_1193);
            float _9636 = mad(((_9605 == 0.0f) || _7563) ? 0.0f : _9622, _9490, mad(mad(mad(_9490, _9480, ((_7796 == 0.0f) || (_7790 == 0.0f)) ? 0.0f : _7810), _7560, _9485), _7639, mad(mad(((_9480 == 0.0f) || _7563) ? 0.0f : _9512, _9490, (_7583 || (_7576 == 0.0f)) ? 0.0f : _7587), _9570, ((_9544 == 0.0f) || (_9545 == 0.0f)) ? 0.0f : _9546)));
            float _9637 = mad(((_9596 == 0.0f) || _7563) ? 0.0f : _9617, _9490, mad(mad(mad(_9490, _9472, ((_7821 == 0.0f) || (_7791 == 0.0f)) ? 0.0f : _7837), _7560, _9501), _7640, mad(mad(((_9472 == 0.0f) || _7563) ? 0.0f : _9492, _9490, (_7583 || (_7571 == 0.0f)) ? 0.0f : _7582), _9572, ((_9537 == 0.0f) || (_9538 == 0.0f)) ? 0.0f : _9539)));
            float _9638 = mad(((_9614 == 0.0f) || _7563) ? 0.0f : _9627, _9490, mad(mad(mad(_9490, _9484, ((_7873 == 0.0f) || (_7805 == 0.0f)) ? 0.0f : _7889), _7560, _9474), _7641, mad(mad(((_9484 == 0.0f) || _7563) ? 0.0f : _9516, _9490, (_7583 || (_7581 == 0.0f)) ? 0.0f : _7591), _9574, ((_9557 == 0.0f) || (_9558 == 0.0f)) ? 0.0f : _9559)));
            float _9645 = (((_9583 | _9585) & 2147483647u) == 0u) ? asfloat(_9583 & _9585) : max(_9582, _9584);
            uint _9647 = asuint(_9645);
            float _9653 = (((_9647 | _9632) & 2147483647u) == 0u) ? asfloat(_9647 & _9632) : max(_9645, _9631);
            uint _9654 = asuint(_9653);
            float _9655 = asfloat(_5253);
            float _9664 = (((897988541u | _5253) & 2147483647u) == 0u) ? asfloat(897988541u & _5253) : max(9.9999999747524270787835121154785e-07f, _9655);
            float _9665 = asfloat(_5252);
            float _9672 = (((897988541u | _5252) & 2147483647u) == 0u) ? asfloat(897988541u & _5252) : max(9.9999999747524270787835121154785e-07f, _9665);
            float _9673 = asfloat(_5254);
            float _9680 = (((897988541u | _5254) & 2147483647u) == 0u) ? asfloat(897988541u & _5254) : max(9.9999999747524270787835121154785e-07f, _9673);
            if ((_9633 < _9621) ? (!(_1700 < _9633)) : true)
            {
                _1670 = _1669;
                _1672 = _1671;
                _1674 = _1673;
                _1676 = _1675;
                _1688 = _1687;
                _1690 = _1689;
                _1692 = _1691;
            }
            else
            {
                precise float _9683 = _9633 - _1700;
                precise float _9684 = 1.0f / _9664;
                precise float _9685 = (-1.44269502162933349609375f) * _9683;
                float _9687 = (_9683 == 0.0f) ? 0.0f : _9685;
                precise float _9688 = 1.0f / _9680;
                precise float _9689 = _9687 * _9655;
                bool _9690 = _9687 == 0.0f;
                precise float _9694 = _9687 * _9665;
                precise float _9698 = _9687 * _9673;
                precise float _9702 = 1.0f / _9672;
                float _9703 = exp2((_9690 || (_9655 == 0.0f)) ? 0.0f : _9689);
                float _9704 = exp2((_9690 || (_9665 == 0.0f)) ? 0.0f : _9694);
                float _9705 = exp2((_9690 || (_9673 == 0.0f)) ? 0.0f : _9698);
                precise float _9706 = 1.0f - _9703;
                precise float _9707 = 1.0f - _9704;
                precise float _9708 = _9706 * _9636;
                float _9712 = ((_9706 == 0.0f) || (_9636 == 0.0f)) ? 0.0f : _9708;
                float _9713 = asfloat(_1677);
                precise float _9714 = _9703 * _9713;
                precise float _9720 = 1.0f - _9705;
                precise float _9721 = _9707 * _9637;
                float _9725 = ((_9707 == 0.0f) || (_9637 == 0.0f)) ? 0.0f : _9721;
                precise float _9726 = _9712 * _9684;
                precise float _9731 = _9720 * _9638;
                float _9735 = ((_9720 == 0.0f) || (_9638 == 0.0f)) ? 0.0f : _9731;
                precise float _9736 = _9725 * _9702;
                float _9741 = asfloat(_1682);
                precise float _9742 = _9705 * _9741;
                precise float _9751 = _9735 * _9688;
                float _9756 = asfloat(_1680);
                precise float _9757 = _9704 * _9756;
                _1670 = 1u;
                _1672 = asuint(mad(((_9735 == 0.0f) || (_9688 == 0.0f)) ? 0.0f : _9751, _9741, asfloat(_1651)));
                _1674 = asuint(mad(((_9725 == 0.0f) || (_9702 == 0.0f)) ? 0.0f : _9736, _9756, asfloat(_1649)));
                _1676 = asuint(mad(((_9712 == 0.0f) || (_9684 == 0.0f)) ? 0.0f : _9726, _9713, asfloat(_1647)));
                _1688 = asuint(((_9705 == 0.0f) || (_9741 == 0.0f)) ? 0.0f : _9742);
                _1690 = asuint(((_9703 == 0.0f) || (_9713 == 0.0f)) ? 0.0f : _9714);
                _1692 = asuint(((_9704 == 0.0f) || (_9756 == 0.0f)) ? 0.0f : _9757);
            }
            precise float _9769 = (-1.44269502162933349609375f) * _1721;
            float _9771 = (_1721 == 0.0f) ? 0.0f : _9769;
            float _9772 = asfloat(_3478);
            precise float _9773 = 1.0f / _9772;
            bool _9774 = 0.0f < _9772;
            float _9775 = asfloat(_1667);
            precise float _9776 = _1700 - _9775;
            precise float _9777 = _9771 * _9655;
            bool _9778 = _9771 == 0.0f;
            precise float _9782 = _9771 * _9673;
            precise float _9786 = _9771 * _9665;
            precise float _9790 = 1.0f / _9664;
            float _9791 = asfloat(_3480);
            precise float _9792 = _9791 * _9773;
            bool _9794 = _9773 == 0.0f;
            float _9798 = asfloat(_3477);
            precise float _9799 = _9798 * _9773;
            float _9804 = exp2((_9778 || (_9655 == 0.0f)) ? 0.0f : _9777);
            float _9805 = exp2((_9778 || (_9665 == 0.0f)) ? 0.0f : _9786);
            precise float _9807 = asfloat(_1641) + 1.0f;
            float _9809 = exp2((_9778 || (_9673 == 0.0f)) ? 0.0f : _9782);
            precise float _9810 = 1.0f - _9804;
            _1642 = (asuint(_9807));
            precise float _9811 = 1.0f / _9680;
            precise float _9812 = _9810 * _9636;
            float _9816 = ((_9810 == 0.0f) || (_9636 == 0.0f)) ? 0.0f : _9812;
            precise float _9817 = 1.0f - _9805;
            float _9818 = asfloat(_3479);
            precise float _9819 = _9818 * _9773;
            precise float _9824 = 1.0f - _9809;
            precise float _9825 = 1.0f / _9672;
            precise float _9826 = _9817 * _9637;
            float _9830 = ((_9817 == 0.0f) || (_9637 == 0.0f)) ? 0.0f : _9826;
            precise float _9831 = _9816 * _9790;
            float _9835 = ((_9816 == 0.0f) || (_9790 == 0.0f)) ? 0.0f : _9831;
            uint _9836 = asuint(_9835);
            precise float _9837 = _9824 * _9638;
            float _9841 = ((_9824 == 0.0f) || (_9638 == 0.0f)) ? 0.0f : _9837;
            precise float _9842 = 1.0f / _1210;
            float _9843 = asfloat(_1677);
            float _9845 = mad(_9835, _9843, asfloat(_1647));
            _1648 = asuint(_9845);
            precise float _9846 = _9804 * _9843;
            float _9850 = ((_9804 == 0.0f) || (_9843 == 0.0f)) ? 0.0f : _9846;
            _1679 = asuint(_9850);
            precise float _9851 = _9841 * _9811;
            float _9855 = ((_9841 == 0.0f) || (_9811 == 0.0f)) ? 0.0f : _9851;
            uint _9856 = asuint(_9855);
            precise float _9857 = _9830 * _9825;
            float _9861 = ((_9830 == 0.0f) || (_9825 == 0.0f)) ? 0.0f : _9857;
            uint _9862 = asuint(_9861);
            float _9865 = asfloat(_1682);
            float _9867 = mad(_9855, _9865, asfloat(_1651));
            _1652 = asuint(_9867);
            float _9874 = (((_9836 | _9862) & 2147483647u) == 0u) ? asfloat(_9836 & _9862) : max(_9835, _9861);
            uint _9876 = asuint(_9874);
            float _9882 = (((_9876 | _9856) & 2147483647u) == 0u) ? asfloat(_9876 & _9856) : max(_9874, _9855);
            uint _9883 = asuint(_9882);
            float _9884 = asfloat(_1680);
            float _9886 = mad(_9861, _9884, asfloat(_1649));
            _1650 = asuint(_9886);
            precise float _9887 = _9850 * _9850;
            precise float _9888 = _9809 * _9865;
            float _9892 = ((_9809 == 0.0f) || (_9865 == 0.0f)) ? 0.0f : _9888;
            _1683 = asuint(_9892);
            float _9902 = (((730643660u | _9883) & 2147483647u) == 0u) ? asfloat(730643660u & _9883) : max(9.9999999600419720025001879548654e-13f, _9882);
            precise float _9903 = _9621 * _9842;
            bool _9904 = _9621 == 0.0f;
            float _9908 = clamp((_9904 || (_9842 == 0.0f)) ? 0.0f : _9903, 0.0f, 1.0f);
            precise float _9909 = _9887 * _9887;
            precise float _9910 = _9805 * _9884;
            float _9914 = ((_9805 == 0.0f) || (_9884 == 0.0f)) ? 0.0f : _9910;
            _1681 = asuint(_9914);
            _1662 = asuint(mad(_9902, _1700, asfloat(_1661)));
            precise float _9918 = _9902 + asfloat(_1655);
            _1656 = asuint(_9918);
            _1664 = asuint(mad(asfloat(_9774 ? asuint(((_9791 == 0.0f) || _9794) ? 0.0f : _9792) : 0u), _9902, asfloat(_1663)));
            _1660 = asuint(mad(asfloat(_9774 ? asuint(((_9818 == 0.0f) || _9794) ? 0.0f : _9819) : 0u), _9902, asfloat(_1659)));
            _1658 = asuint(mad(asfloat(_9774 ? asuint(((_9798 == 0.0f) || _9794) ? 0.0f : _9799) : 0u), _9902, asfloat(_1657)));
            _1668 = asuint(mad(_9909, _9776, _9775));
            precise float _9930 = _9902 + asfloat(_1665);
            _1666 = asuint(_9930);
            uint _10170;
            if (1.0f > _9908)
            {
                precise float _9932 = _1346 + (-1.0f);
                uint _9936 = min((_129 + 2464u), 2147483584u) >> 2u;
                float4 _9949 = asfloat(uint4(march_k[406], march_k[407], march_k[408], march_k[409]));
                float _9950 = _9949.x;
                float _9951 = _9949.y;
                float _9953 = _9949.w;
                uint _9957 = min((_129 + 2480u), 2147483584u) >> 2u;
                float4 _9970 = asfloat(uint4(march_k[410], march_k[411], march_k[412], march_k[413]));
                float _9977 = _9970.w;
                float3 _9986 = asfloat(uint3(_789, _789, march_k[414]));
                float _9987 = _9986.z;
                float _9996 = float(asuint(_9970.y));
                float _9997 = float(asuint(_9970.x));
                float _9998 = float(asuint(_9970.z));
                float _9999 = log2(mad(_9949.z, _9621, 1.0f));
                precise float _10000 = (-1.0f) + _9996;
                precise float _10002 = _9996 * _511;
                precise float _10006 = (-1.0f) + _9997;
                precise float _10008 = _9997 * _528;
                precise float _10012 = (-1.0f) + _9998;
                float _10014 = floor(((_9996 == 0.0f) || _1112) ? 0.0f : _10002);
                float _10016 = floor(((_9997 == 0.0f) || _1107) ? 0.0f : _10008);
                precise float _10018 = _9953 * _9999;
                float _10022 = ((_9953 == 0.0f) || (_9999 == 0.0f)) ? 0.0f : _10018;
                uint _10024 = asuint(_10000) | asuint(_10014);
                precise float _10029 = _1345 + (-1.0f);
                uint _10031 = asuint(_10006) | asuint(_10016);
                precise float _10036 = _9998 * _10022;
                float _10060 = floor(((_9998 == 0.0f) || (_10022 == 0.0f)) ? 0.0f : _10036);
                float _10062 = asfloat(_1693);
                precise float _10063 = 1.0f - _10062;
                uint _10067 = asuint(_10012) | asuint(_10060);
                float _10078 = (((_1679 | _1681) & 2147483647u) == 0u) ? asfloat(_1679 & _1681) : max(_9850, _9914);
                uint _10080 = asuint(_10078);
                uint _10087 = uint(int(((_10067 & 2147483647u) == 0u) ? asfloat(_10067) : min(_10012, _10060)));
                precise float _10088 = 1.0f - ((((_10080 | _1683) & 2147483647u) == 0u) ? asfloat(_10080 & _1683) : max(_10078, _9892));
                float _10104 = float(int(_10087));
                precise float _10105 = _9950 * _9621;
                precise float _10109 = _9987 * _10104;
                float _10113 = ((_9987 == 0.0f) || (_10104 == 0.0f)) ? 0.0f : _10109;
                precise float _10115 = _9977 * _10113;
                precise float _10121 = (-1.0f) + exp2(((_9950 == 0.0f) || _9904) ? 0.0f : _10105);
                precise float _10122 = _9951 * _10121;
                precise float _10128 = (-1.0f) + exp2(((_9977 == 0.0f) || (_10113 == 0.0f)) ? 0.0f : _10115);
                float _10129 = mad(clamp(((_9951 == 0.0f) || (_10121 == 0.0f)) ? 0.0f : _10122, 0.0f, 1.0f), mad(mad(_9908, _10029, 1.0f), _1344, -0.100000001490116119384765625f), 0.100000001490116119384765625f);
                precise float _10131 = (-0.0f) - asfloat(march_k[415]);
                float _10132 = mad(_10128, _10131, _9621);
                precise float _10138 = (-0.0f) - clamp(_10063, 0.0f, 1.0f);
                float _10140 = clamp(mad(_10138, _9908, heap_tex3d(min((asuint(asfloat(march_k[416]))), NULL_SLOT)).SampleLevel(samp0, float3(_528, _511, _10022), 0.0f).x), 0.0f, 1.0f);
                float _10141 = mad(0.100000001490116119384765625f, _10088, 1.0f);
                float _10142 = mad(_9932, _10140, 1.0f);
                precise float _10143 = _10062 - _10140;
                precise float _10150 = heap_tex3d(min((asuint(asfloat(march_k[417]))), NULL_SLOT)).Load(int4(uint3(uint(int(((_10031 & 2147483647u) == 0u) ? asfloat(_10031) : min(_10006, _10016))), uint(int(((_10024 & 2147483647u) == 0u) ? asfloat(_10024) : min(_10000, _10014))), _10087), 0u)).x - (((asuint(_10132) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _10132));
                precise float _10151 = _10142 * _10129;
                float _10155 = ((_10142 == 0.0f) || (_10129 == 0.0f)) ? 0.0f : _10151;
                precise float _10157 = _10141 * _10150;
                float _10161 = ((_10141 == 0.0f) || (_10150 == 0.0f)) ? 0.0f : _10157;
                uint _10164 = asuint(_10155) | asuint(_10161);
                _1694 = asuint(((asuint(_10143) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _10143));
                _10170 = asuint(((_10164 & 2147483647u) == 0u) ? asfloat(_10164) : min(_10155, _10161));
            }
            else
            {
                _1694 = _1693;
                _10170 = _1722;
            }
            _1697 = asuint((((1036831949u | _10170) & 2147483647u) == 0u) ? asfloat(1036831949u & _10170) : max(0.100000001490116119384765625f, asfloat(_10170)));
            if (_598)
            {
                uint _10179 = 576u + _749;
                uint _10188 = 592u + _749;
                float _10196 = asfloat(march_k[418]);
                uint _10197 = 596u + _749;
                float _10205 = asfloat(march_k[419]);
                precise float _10206 = 1.0f / asfloat(march_k[420]);
                precise float _10207 = 68.0f * _10196;
                float _10210 = (_10196 == 0.0f) ? 0.0f : _10207;
                float _10211 = asfloat(_1684);
                precise float _10212 = _10211 * _10206;
                bool _10214 = _10206 == 0.0f;
                precise float _10218 = _9621 * _10206;
                float _10224 = log2(mad(clamp(((_10211 == 0.0f) || _10214) ? 0.0f : _10212, 0.0f, 1.0f), _10205, 1.0f));
                float _10225 = log2(mad(clamp((_9904 || _10214) ? 0.0f : _10218, 0.0f, 1.0f), _10205, 1.0f));
                precise float _10226 = _10210 * _10224;
                bool _10227 = _10210 == 0.0f;
                precise float _10231 = _10210 * _10225;
                uint _10235 = uint(int((_10227 || (_10224 == 0.0f)) ? 0.0f : _10226));
                uint _10236 = uint(int((_10227 || (_10225 == 0.0f)) ? 0.0f : _10231));
                if (int(_10235) < int(_10236))
                {
                    bool _11554;
                    uint _10238 = 0u;
                    uint _10240 = _10235;
                    uint _10241;
                    bool _10270;
                    for (;;)
                    {
                        heap_rwtex3d(min((asuint(asfloat(march_k[421]))), NULL_SLOT))[uint3(_428, _429, _10240)] = float4(_9845, _9886, _9867, 0.0f);
                        heap_rwtex3d(min((asuint(asfloat(march_k[422]))), NULL_SLOT))[uint3(_428, _429, _10240)] = float4(_9850, _9914, _9892, 1.0f);
                        _10241 = 1u + _10240;
                        _10270 = _10241 == _10236;
                        if (_10270)
                        {
                            _11554 = false;
                            break;
                        }
                        else
                        {
                            uint _10239 = _10238 + 1u;
                            if (_10239 < 4096u)
                            {
                                _10238 = _10239;
                                _10240 = _10241;
                                continue;
                            }
                            else
                            {
                                _11554 = true;
                                break;
                            }
                        }
                    }
                    if (_11554)
                    {
                        _11540 = false;
                        _11560 = _1642;
                        _11562 = _789;
                        _11564 = _1648;
                        _11566 = _1650;
                        _11568 = _1652;
                        _11570 = _1654;
                        _11572 = _1656;
                        _11574 = _1658;
                        _11576 = _1660;
                        _11578 = _1662;
                        _11580 = _1664;
                        _11582 = _1666;
                        _11584 = _1668;
                        _11586 = _1670;
                        _11588 = _1672;
                        _11590 = _1674;
                        _11592 = _1676;
                        _11594 = _1679;
                        _11596 = _1681;
                        _11598 = _1683;
                        _11600 = _1688;
                        _11602 = _1690;
                        _11604 = _1692;
                        break;
                    }
                }
            }
            _1644 = _1643 + 1u;
            float _10285 = asfloat(_1686);
            _1646 = (_9621 > _1139) ? _1645 : asuint((((_1645 | _9654) & 2147483647u) == 0u) ? asfloat(_1645 & _9654) : max(asfloat(_1645), _9653));
            if ((int(_1644) > int(9999u)) ? false : (((0.0f < _10285) || (0.0f > _10285)) ? false : ((_9621 > _1121) ? false : ((_1209 >= _9892) ? ((_1209 >= _9914) ? (!(_1209 >= _9850)) : true) : true))))
            {
                uint _1640 = _1639 + 1u;
                if (_1640 < 4096u)
                {
                    _1639 = _1640;
                    _1641 = _1642;
                    _1643 = _1644;
                    _1645 = _1646;
                    _1647 = _1648;
                    _1649 = _1650;
                    _1651 = _1652;
                    _1653 = _1654;
                    _1655 = _1656;
                    _1657 = _1658;
                    _1659 = _1660;
                    _1661 = _1662;
                    _1663 = _1664;
                    _1665 = _1666;
                    _1667 = _1668;
                    _1669 = _1670;
                    _1671 = _1672;
                    _1673 = _1674;
                    _1675 = _1676;
                    _1677 = _1679;
                    _1680 = _1681;
                    _1682 = _1683;
                    _1684 = _1654;
                    _1685 = _1686;
                    _1687 = _1688;
                    _1689 = _1690;
                    _1691 = _1692;
                    _1693 = _1694;
                    _1695 = _1697;
                    _1698 = _1699;
                    continue;
                }
                else
                {
                    _11540 = false;
                    _11560 = _1642;
                    _11562 = _1646;
                    _11564 = _1648;
                    _11566 = _1650;
                    _11568 = _1652;
                    _11570 = _1654;
                    _11572 = _1656;
                    _11574 = _1658;
                    _11576 = _1660;
                    _11578 = _1662;
                    _11580 = _1664;
                    _11582 = _1666;
                    _11584 = _1668;
                    _11586 = _1670;
                    _11588 = _1672;
                    _11590 = _1674;
                    _11592 = _1676;
                    _11594 = _1679;
                    _11596 = _1681;
                    _11598 = _1683;
                    _11600 = _1688;
                    _11602 = _1690;
                    _11604 = _1692;
                    break;
                }
            }
            else
            {
                _11540 = true;
                _11560 = _1642;
                _11562 = _1646;
                _11564 = _1648;
                _11566 = _1650;
                _11568 = _1652;
                _11570 = _1654;
                _11572 = _1656;
                _11574 = _1658;
                _11576 = _1660;
                _11578 = _1662;
                _11580 = _1664;
                _11582 = _1666;
                _11584 = _1668;
                _11586 = _1670;
                _11588 = _1672;
                _11590 = _1674;
                _11592 = _1676;
                _11594 = _1679;
                _11596 = _1681;
                _11598 = _1683;
                _11600 = _1688;
                _11602 = _1690;
                _11604 = _1692;
                break;
            }
        }
        uint _11649;
        uint _11650;
        uint _11651;
        uint _11652;
        uint _11653;
        uint _11654;
        uint _11655;
        uint _11656;
        uint _11657;
        uint _11658;
        uint _11659;
        uint _11660;
        uint _11661;
        uint _11662;
        uint _11663;
        uint _11664;
        uint _11665;
        uint _11666;
        uint _11667;
        uint _11668;
        uint _11669;
        uint _11670;
        uint _11671;
        uint _11672;
        uint _11673;
        bool _11777;
        if (_11540)
        {
            _11649 = _11562;
            _11650 = _11564;
            _11651 = _11566;
            _11652 = _11568;
            _11653 = _11572;
            _11654 = _11574;
            _11655 = _11576;
            _11656 = _11578;
            _11657 = _11580;
            _11658 = _11582;
            _11659 = _11584;
            _11660 = _11586;
            _11661 = _11588;
            _11662 = _11590;
            _11663 = _11592;
            _11664 = _11594;
            _11665 = _11596;
            _11666 = _11598;
            _11667 = _1686;
            _11668 = _11600;
            _11669 = _11602;
            _11670 = _11604;
            _11671 = _11570;
            _11672 = _11560;
            _11673 = _11570;
            _11777 = true;
        }
        else
        {
            _11649 = _789;
            _11650 = _789;
            _11651 = _789;
            _11652 = _789;
            _11653 = _789;
            _11654 = _789;
            _11655 = _789;
            _11656 = _789;
            _11657 = _789;
            _11658 = _789;
            _11659 = _789;
            _11660 = _789;
            _11661 = _789;
            _11662 = _789;
            _11663 = _789;
            _11664 = _789;
            _11665 = _789;
            _11666 = _789;
            _11667 = _789;
            _11668 = _789;
            _11669 = _789;
            _11670 = _789;
            _11671 = _789;
            _11672 = _789;
            _11673 = _789;
            _11777 = false;
        }
        _10299 = _11649;
        _10300 = _11650;
        _10301 = _11651;
        _10302 = _11652;
        _10303 = _11653;
        _10304 = _11654;
        _10305 = _11655;
        _10306 = _11656;
        _10307 = _11657;
        _10308 = _11658;
        _10309 = _11659;
        _10310 = _11660;
        _10311 = _11661;
        _10312 = _11662;
        _10313 = _11663;
        _10314 = _11664;
        _10315 = _11665;
        _10316 = _11666;
        _10317 = _11667;
        _10318 = _11668;
        _10319 = _11669;
        _10320 = _11670;
        _10321 = _11671;
        _10322 = _11672;
        _10323 = _11673;
        _11538 = _11777;
    }
    if (_11538)
    {
        bool _11556;
        if (_598)
        {
            uint _10324 = 576u + _749;
            uint _10332 = 592u + _749;
            float _10339 = asfloat(heap_bab(min((_737), NULL_SLOT)).Load<uint>((min(((_10332 < _749) ? 592u : _10332), 2147483584u) >> 2u) * 4 + 0));
            uint _10340 = 596u + _749;
            float _10347 = asfloat(heap_bab(min((_737), NULL_SLOT)).Load<uint>((min(((_10340 < _749) ? 596u : _10340), 2147483584u) >> 2u) * 4 + 0));
            precise float _10348 = 1.0f / asfloat(heap_bab(min((_737), NULL_SLOT)).Load<uint>((min(((_10324 < _749) ? 576u : _10324), 2147483584u) >> 2u) * 4 + 0));
            float _10349 = asfloat(_10323);
            precise float _10350 = _10349 * _10348;
            bool _10352 = _10348 == 0.0f;
            precise float _10357 = 68.0f * _10339;
            float _10359 = (_10339 == 0.0f) ? 0.0f : _10357;
            float _10360 = log2(mad(clamp(((_10349 == 0.0f) || _10352) ? 0.0f : _10350, 0.0f, 1.0f), _10347, 1.0f));
            precise float _10361 = _10359 * _10360;
            bool _10362 = _10359 == 0.0f;
            uint _10366 = uint(int((_10362 || (_10360 == 0.0f)) ? 0.0f : _10361));
            bool _11781;
            if (int(68u) > int(_10366))
            {
                precise float _10368 = _1121 * _10348;
                float _10374 = log2(mad(clamp(((_1121 == 0.0f) || _10352) ? 0.0f : _10368, 0.0f, 1.0f), _10347, 1.0f));
                precise float _10375 = _10359 * _10374;
                uint _10379 = uint(int((_10362 || (_10374 == 0.0f)) ? 0.0f : _10375));
                bool _11558;
                uint _10380 = 0u;
                uint _10382 = _10366;
                uint _10383;
                bool _10419;
                for (;;)
                {
                    heap_rwtex3d(min((asuint(asfloat(table_lists.Load<uint>((min((((_107 + 384u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint3(_428, _429, _10382)] = float4(asfloat(_10300), asfloat(_10301), asfloat(_10302), 0.0f);
                    heap_rwtex3d(min((asuint(asfloat(table_lists.Load<uint>((min((((_107 + 352u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint3(_428, _429, _10382)] = float4(asfloat(_10314), asfloat(_10315), asfloat(_10316), asfloat((int(_10382) > int(_10379)) ? 0u : 1065353216u));
                    _10383 = 1u + _10382;
                    _10419 = 68u == _10383;
                    if (_10419)
                    {
                        _11558 = true;
                        break;
                    }
                    else
                    {
                        uint _10381 = _10380 + 1u;
                        if (_10381 < 4096u)
                        {
                            _10380 = _10381;
                            _10382 = _10383;
                            continue;
                        }
                        else
                        {
                            _11558 = false;
                            break;
                        }
                    }
                }
                bool _11780;
                if (_11558)
                {
                    _11780 = true;
                }
                else
                {
                    _11780 = false;
                }
                _11781 = _11780;
            }
            else
            {
                _11781 = true;
            }
            _11556 = _11781;
        }
        else
        {
            _11556 = true;
        }
        if (_11556)
        {
            precise float _10421 = 1.0f - _1209;
            precise float _10423 = asfloat(_10315) - _1209;
            precise float _10425 = asfloat(_10316) - _1209;
            precise float _10427 = asfloat(_10319) - _1209;
            precise float _10429 = asfloat(_10320) - _1209;
            precise float _10430 = 1.0f / _10421;
            uint _10432 = (asuint(_10430));
            uint _10433 = 56u + _207;
            uint _10443 = (_10432 >> 23u) & 255u;
            bool _10447 = _10443 == 255u;
            bool _10448 = (_10432 & 8388607u) == 0u;
            uint _10453 = _10447 ? 9u : ((_10443 == 0u) ? (_10448 ? 6u : 7u) : 8u);
            precise float _10466 = asfloat(_10314) - _1209;
            precise float _10468 = asfloat(_10318) - _1209;
            float _10471 = asfloat((((516u >> (((!_10448) && _10447) ? uint((_10432 & 4194304u) != 0u) : (((_10432 >> 31u) != 0u) ? (11u - _10453) : _10453))) & 1u) != 0u) ? (_10432 & 2147483647u) : _10432);
            precise float _10472 = _10471 * _10429;
            bool _10473 = _10471 == 0.0f;
            precise float _10479 = _10471 * _10466;
            float _10483 = clamp((_10473 || (_10466 == 0.0f)) ? 0.0f : _10479, 0.0f, 1.0f);
            precise float _10485 = _10471 * _10425;
            float _10489 = clamp((_10473 || (_10425 == 0.0f)) ? 0.0f : _10485, 0.0f, 1.0f);
            precise float _10491 = _10471 * _10423;
            float _10495 = clamp((_10473 || (_10423 == 0.0f)) ? 0.0f : _10491, 0.0f, 1.0f);
            precise float _10497 = _10471 * _10427;
            precise float _10503 = _10471 * _10468;
            float _10509 = asfloat(_10321);
            uint _10687;
            uint _10688;
            uint _10689;
            uint _10690;
            uint _10691;
            uint _10692;
            uint _10693;
            uint _10694;
            uint _10695;
            if ((asfloat(heap_bab(min((_193), NULL_SLOT)).Load<uint>((min(((_10433 < _207) ? 56u : _10433), 2147483584u) >> 2u) * 4 + 0)) < _10509) ? (!(0.0f < asfloat(_10317))) : true)
            {
                _10687 = asuint(_10489);
                _10688 = asuint(_10495);
                _10689 = _10300;
                _10690 = _10301;
                _10691 = _10302;
                _10692 = _10303;
                _10693 = _10306;
                _10694 = _10309;
                _10695 = asuint(_10483);
            }
            else
            {
                uint _10515 = 1772u + _287;
                uint _10524 = 1776u + _287;
                uint _10533 = 1760u + _287;
                uint _10542 = 1764u + _287;
                float4 _10566 = heap_tex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_108 + 608u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).SampleLevel(samp0, float2(mad(asfloat(heap_bab(min((_275), NULL_SLOT)).Load<uint>((min(((_10533 < _287) ? 1760u : _10533), 2147483584u) >> 2u) * 4 + 0)), mad(_10509, _599, _872), asfloat(heap_bab(min((_275), NULL_SLOT)).Load<uint>((min(((_10515 < _287) ? 1772u : _10515), 2147483584u) >> 2u) * 4 + 0))), mad(asfloat(heap_bab(min((_275), NULL_SLOT)).Load<uint>((min(((_10542 < _287) ? 1764u : _10542), 2147483584u) >> 2u) * 4 + 0)), mad(_10509, _600, _825), asfloat(heap_bab(min((_275), NULL_SLOT)).Load<uint>((min(((_10524 < _287) ? 1776u : _10524), 2147483584u) >> 2u) * 4 + 0)))), 0.0f);
                float _10568 = _10566.x;
                float _10569 = _10566.y;
                float _10570 = _10566.z;
                uint _10573 = min((_129 + 2576u), 2147483584u) >> 2u;
                float2 _10580 = asfloat(uint2(heap_bab(min((_127), NULL_SLOT)).Load<uint>((_10573) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_10573 + 1u) * 4 + 0)));
                uint _10591 = asuint(asfloat(table_lists.Load<uint>((min((((_108 + 192u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
                bool _10593 = (_10591 >> 31u) != 0u;
                uint _10606 = _10593 ? (_10591 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(_10591, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
                uint _10607 = 8u + _10606;
                float _10614 = asfloat(heap_bab(min((_10593 ? HEAP_VIEW_SLOT : _10591), NULL_SLOT)).Load<uint>((min(((_10607 < _10606) ? 8u : _10607), 2147483584u) >> 2u) * 4 + 0));
                float _10616 = clamp(mad(_10509, _10580.x, _10580.y), 0.0f, 1.0f);
                uint _10617 = asuint(_10616);
                float _10625 = (((1028443341u | _10617) & 2147483647u) == 0u) ? asfloat(1028443341u & _10617) : max(0.0500000007450580596923828125f, _10616);
                precise float _10626 = _10614 * _10568;
                bool _10627 = _10614 == 0.0f;
                float _10630 = (_10627 || (_10568 == 0.0f)) ? 0.0f : _10626;
                uint _10631 = asuint(_10630);
                precise float _10632 = _10614 * _10569;
                float _10635 = (_10627 || (_10569 == 0.0f)) ? 0.0f : _10632;
                uint _10636 = asuint(_10635);
                precise float _10637 = _10614 * _10570;
                float _10640 = (_10627 || (_10570 == 0.0f)) ? 0.0f : _10637;
                uint _10641 = asuint(_10640);
                precise float _10642 = _10630 * _10483;
                precise float _10647 = _10635 * _10495;
                precise float _10652 = _10640 * _10489;
                float _10663 = (((_10631 | _10636) & 2147483647u) == 0u) ? asfloat(_10631 & _10636) : max(_10630, _10635);
                uint _10665 = asuint(_10663);
                float _10671 = (((_10665 | _10641) & 2147483647u) == 0u) ? asfloat(_10665 & _10641) : max(_10663, _10640);
                precise float _10685 = _10671 + asfloat(_10303);
                _10687 = 0u;
                _10688 = 0u;
                _10689 = asuint(mad(((_10630 == 0.0f) || (_10483 == 0.0f)) ? 0.0f : _10642, _10625, asfloat(_10300)));
                _10690 = asuint(mad(((_10635 == 0.0f) || (_10495 == 0.0f)) ? 0.0f : _10647, _10625, asfloat(_10301)));
                _10691 = asuint(mad(((_10640 == 0.0f) || (_10489 == 0.0f)) ? 0.0f : _10652, _10625, asfloat(_10302)));
                _10692 = asuint(_10685);
                _10693 = asuint(mad(_10671, _10509, asfloat(_10306)));
                _10694 = _10321;
                _10695 = 0u;
            }
            precise float _10698 = _804 + _804;
            bool _10699 = (0u != _10310) || (0u == _1194);
            float _10704 = asfloat(_10694);
            uint _10706 = _10694 | _413;
            uint _10758;
            uint _10759;
            uint _10760;
            if (_10698 > _412)
            {
                uint _10719 = min((_129 + 2576u), 2147483584u) >> 2u;
                float2 _10726 = asfloat(uint2(heap_bab(min((_127), NULL_SLOT)).Load<uint>((_10719) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_10719 + 1u) * 4 + 0)));
                float _10730 = clamp(mad(_412, _10726.x, _10726.y), 0.0f, 1.0f);
                uint _10731 = asuint(_10730);
                float _10738 = (((1028443341u | _10731) & 2147483647u) == 0u) ? asfloat(1028443341u & _10731) : max(0.0500000007450580596923828125f, _10730);
                float _10739 = asfloat(_10695);
                precise float _10740 = _10738 * _10739;
                bool _10741 = _10738 == 0.0f;
                float _10746 = asfloat(_10688);
                precise float _10747 = _10738 * _10746;
                float _10752 = asfloat(_10687);
                precise float _10753 = _10738 * _10752;
                _10758 = asuint((_10741 || (_10752 == 0.0f)) ? 0.0f : _10753);
                _10759 = asuint((_10741 || (_10746 == 0.0f)) ? 0.0f : _10747);
                _10760 = asuint((_10741 || (_10739 == 0.0f)) ? 0.0f : _10740);
            }
            else
            {
                _10758 = _10687;
                _10759 = _10688;
                _10760 = _10695;
            }
            float _10761 = asfloat(_10692);
            precise float _10762 = 1.0f / _10761;
            bool _10763 = 0.0f < _10761;
            float _10764 = asfloat(_10308);
            precise float _10765 = 1.0f / _10764;
            bool _10766 = 0.0f < _10764;
            float _10775 = asfloat(_10693);
            precise float _10776 = _10775 * _10762;
            float _10782 = asfloat(_10307);
            precise float _10783 = _10782 * _10765;
            bool _10785 = _10765 == 0.0f;
            uint _10789 = _10763 ? asuint(((_10775 == 0.0f) || (_10762 == 0.0f)) ? 0.0f : _10776) : _10693;
            float _10792 = asfloat(_10305);
            precise float _10793 = _10792 * _10765;
            float _10798 = asfloat(_10304);
            precise float _10799 = _10798 * _10765;
            precise float _10805 = 0.5f - _528;
            uint _10809 = min((_129 + 2576u), 2147483584u) >> 2u;
            float2 _10816 = asfloat(uint2(heap_bab(min((_127), NULL_SLOT)).Load<uint>((_10809) * 4 + 0), heap_bab(min((_127), NULL_SLOT)).Load<uint>((_10809 + 1u) * 4 + 0)));
            uint _10822 = min((_704 + 416u), 2147483584u) >> 2u;
            float4 _10832 = asfloat(uint4(heap_bab(min((_702), NULL_SLOT)).Load<uint>((_10822) * 4 + 0), heap_bab(min((_702), NULL_SLOT)).Load<uint>((_10822 + 1u) * 4 + 0), _789, heap_bab(min((_702), NULL_SLOT)).Load<uint>((_10822 + 3u) * 4 + 0)));
            float _10833 = _10832.x;
            float _10834 = _10832.y;
            float _10835 = _10832.w;
            uint _10838 = min((_704 + 432u), 2147483584u) >> 2u;
            float4 _10848 = asfloat(uint4(heap_bab(min((_702), NULL_SLOT)).Load<uint>((_10838) * 4 + 0), heap_bab(min((_702), NULL_SLOT)).Load<uint>((_10838 + 1u) * 4 + 0), _789, heap_bab(min((_702), NULL_SLOT)).Load<uint>((_10838 + 3u) * 4 + 0)));
            uint _10854 = min((_704 + 448u), 2147483584u) >> 2u;
            float4 _10864 = asfloat(uint4(heap_bab(min((_702), NULL_SLOT)).Load<uint>((_10854) * 4 + 0), heap_bab(min((_702), NULL_SLOT)).Load<uint>((_10854 + 1u) * 4 + 0), _789, heap_bab(min((_702), NULL_SLOT)).Load<uint>((_10854 + 3u) * 4 + 0)));
            uint _10871 = min((_704 + 464u), 2147483584u) >> 2u;
            float4 _10881 = asfloat(uint4(heap_bab(min((_702), NULL_SLOT)).Load<uint>((_10871) * 4 + 0), heap_bab(min((_702), NULL_SLOT)).Load<uint>((_10871 + 1u) * 4 + 0), _789, heap_bab(min((_702), NULL_SLOT)).Load<uint>((_10871 + 3u) * 4 + 0)));
            float _10887 = asfloat((_10763 || (0.0f > _10761)) ? _10789 : ((_10704 > _1195) ? asuint(((_10706 & 2147483647u) == 0u) ? asfloat(_10706) : min(_10704, _412)) : _413));
            uint _10899 = asuint(asfloat(table_lists.Load<uint>((min((((_108 + 192u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
            bool _10901 = (_10899 >> 31u) != 0u;
            uint _10914 = _10901 ? (_10899 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(_10899, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
            uint _10915 = 4u + _10914;
            float _10922 = asfloat(heap_bab(min((_10901 ? HEAP_VIEW_SLOT : _10899), NULL_SLOT)).Load<uint>((min(((_10915 < _10914) ? 4u : _10915), 2147483584u) >> 2u) * 4 + 0));
            precise float _10923 = 0.5f - _511;
            precise float _10925 = mad(_10887, _599, _872) + asfloat(_10766 ? asuint(((_10782 == 0.0f) || _10785) ? 0.0f : _10783) : 0u);
            precise float _10927 = mad(_10887, _600, _825) + asfloat(_10766 ? asuint(((_10792 == 0.0f) || _10785) ? 0.0f : _10793) : 0u);
            precise float _10928 = 1.0f / ((((1065353216u | _10322) & 2147483647u) == 0u) ? asfloat(1065353216u & _10322) : max(1.0f, asfloat(_10322)));
            precise float _10930 = mad(_10887, _601, _827) + asfloat(_10766 ? asuint(((_10798 == 0.0f) || _10785) ? 0.0f : _10799) : 0u);
            precise float _10931 = _722 + _10925;
            precise float _10932 = _723 + _10927;
            precise float _10933 = _724 + _10930;
            float _10936 = clamp(mad(asfloat(_1193), _10816.x, _10816.y), 0.0f, 1.0f);
            uint _10937 = asuint(_10936);
            precise float _10938 = _10761 * _10928;
            precise float _10943 = _10835 * _10931;
            bool _10945 = _10931 == 0.0f;
            precise float _10948 = _10833 * _10931;
            precise float _10952 = _10834 * _10931;
            float _10962 = (((1028443341u | _10937) & 2147483647u) == 0u) ? asfloat(1028443341u & _10937) : max(0.0500000007450580596923828125f, _10936);
            float _10966 = asfloat(_10689);
            precise float _10967 = _10922 * _10966;
            bool _10968 = _10922 == 0.0f;
            float _10971 = (_10968 || (_10966 == 0.0f)) ? 0.0f : _10967;
            float _10972 = asfloat(_10699 ? asuint(clamp((_10473 || (_10427 == 0.0f)) ? 0.0f : _10497, 0.0f, 1.0f)) : _10695);
            precise float _10973 = _10962 * _10972;
            bool _10974 = _10962 == 0.0f;
            float _10981 = asfloat(_10699 ? asuint(clamp((_10473 || (_10468 == 0.0f)) ? 0.0f : _10503, 0.0f, 1.0f)) : _10687);
            precise float _10982 = _10962 * _10981;
            float _10986 = asfloat(_10699 ? asuint(clamp((_10473 || (_10429 == 0.0f)) ? 0.0f : _10472, 0.0f, 1.0f)) : _10688);
            precise float _10987 = _10962 * _10986;
            precise float _10991 = _10881.w + mad(_10864.w, _10933, mad(_10848.w, _10932, ((_10835 == 0.0f) || _10945) ? 0.0f : _10943));
            precise float _10992 = _10881.x + mad(_10864.x, _10933, mad(_10848.x, _10932, ((_10833 == 0.0f) || _10945) ? 0.0f : _10948));
            precise float _10993 = _10881.y + mad(_10864.y, _10933, mad(_10848.y, _10932, ((_10834 == 0.0f) || _10945) ? 0.0f : _10952));
            float _10994 = asfloat(_10690);
            precise float _10995 = _10922 * _10994;
            float _10998 = (_10968 || (_10994 == 0.0f)) ? 0.0f : _10995;
            float _10999 = asfloat(_10691);
            precise float _11000 = _10922 * _10999;
            float _11003 = (_10968 || (_10999 == 0.0f)) ? 0.0f : _11000;
            precise float _11004 = 1.0f / _10991;
            float _11005 = asfloat(_10699 ? _10313 : _10689);
            precise float _11006 = _10922 * _11005;
            float _11010 = asfloat(_10699 ? _10312 : _10690);
            precise float _11011 = _10922 * _11010;
            float _11015 = asfloat(_10699 ? _10311 : _10691);
            precise float _11016 = _10922 * _11015;
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_107 + 512u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_394, _393)] = float4(_10971, _10998, _11003, 0.0f);
            precise float _11034 = 0.7153999805450439453125f * _10998;
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_107 + 448u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_394, _393)] = float4((_10968 || (_11005 == 0.0f)) ? 0.0f : _11006, (_10968 || (_11010 == 0.0f)) ? 0.0f : _11011, (_10968 || (_11015 == 0.0f)) ? 0.0f : _11016, 0.0f);
            float _11051 = asfloat(_10760);
            float _11052 = asfloat(_10759);
            float _11053 = asfloat(_10758);
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_107 + 320u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_394, _393)] = float4(_11051, _11052, _11053, 0.0f);
            precise float _11068 = _10992 * _11004;
            bool _11070 = _11004 == 0.0f;
            precise float _11073 = _10993 * _11004;
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_107 + 288u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_394, _393)] = float4((_10974 || (_10972 == 0.0f)) ? 0.0f : _10973, (_10974 || (_10986 == 0.0f)) ? 0.0f : _10987, (_10974 || (_10981 == 0.0f)) ? 0.0f : _10982, 0.0f);
            float _11110 = (((_10760 | _10759) & 2147483647u) == 0u) ? asfloat(_10760 & _10759) : max(_11051, _11052);
            uint _11112 = asuint(_11110);
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_107 + 480u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_394, _393)] = float4(mad(0.5f, ((_10992 == 0.0f) || _11070) ? 0.0f : _11068, _10805), mad(-0.5f, ((_10993 == 0.0f) || _11070) ? 0.0f : _11073, _10923), asfloat(_10789), ((_10761 == 0.0f) || (_10928 == 0.0f)) ? 0.0f : _10938);
            uint _11141 = asuint(asfloat(table_lists.Load<uint>((min((((_107 + 576u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
            float4 rmw0 = heap_rwtex2d(min((_11141), NULL_SLOT))[uint2(_394, _393)];
            heap_rwtex2d(min((_11141), NULL_SLOT))[uint2(_394, _393)] = float4((((897988541u | _10299) & 2147483647u) == 0u) ? asfloat(897988541u & _10299) : max(9.9999999747524270787835121154785e-07f, asfloat(_10299)), rmw0.yzw);
            uint _11160 = asuint(asfloat(table_lists.Load<uint>((min((((_107 + 416u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
            float4 _11163 = heap_rwtex2d(min((_11160), NULL_SLOT))[uint2(_394, _393)];
            heap_rwtex2d(min((_11160), NULL_SLOT))[uint2(_394, _393)] = float4(mad(_11163.x, (((_11112 | _10758) & 2147483647u) == 0u) ? asfloat(_11112 & _10758) : max(_11110, _11053), mad(0.07209999859333038330078125f, _11003, mad(0.2125000059604644775390625f, _10971, (_10998 == 0.0f) ? 0.0f : _11034))), _11163.yzw);
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_107 + 544u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_394, _393)] = 0.0f.xxxx;
            return;
        }
    }
}


[WaveSize(32)]
[numthreads(8, 4, 1)]
void main(SPIRV_Cross_Input stage_input)
{
    gl_WorkGroupID = stage_input.gl_WorkGroupID;
    gl_LocalInvocationID = stage_input.gl_LocalInvocationID;
    comp_main();
}
