// 776d835da5ffa646, compute: CS_Gather_Classified_18
// Restored host bindings. Dispatch-uniform descriptor and constant dword reads used by the main march
// are evaluated once into groupshared march_k, followed by one group barrier.

#include "view_heap_layout.hlsli"

static uint _788;
static bool _10358;

static const uint _74[70] = { 0u, 2u, 1u, 3u, 0u, 0u, 0u, 1056964608u, 0u, 0u, 0u, 1056964608u, 0u, 0u, 0u, 1056964608u, 1056964608u, 1056964608u, 0u, 1056964608u, 0u, 1056964608u, 0u, 1056964608u, 1056964608u, 1056964608u, 1056964608u, 1056964608u, 0u, 0u, 0u, 3212902400u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u };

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
Texture1D<float4> heap_tex1d(uint i) { Texture1D<float4> r = ResourceDescriptorHeap[i]; return r; }
RWTexture3D<float4> heap_rwtex3d(uint i) { RWTexture3D<float4> r = ResourceDescriptorHeap[i]; return r; }
RWTexture2D<float4> heap_rwtex2d(uint i) { RWTexture2D<float4> r = ResourceDescriptorHeap[i]; return r; }

groupshared uint march_k[415];


static uint3 gl_WorkGroupID;
static uint3 gl_LocalInvocationID;
struct SPIRV_Cross_Input
{
    uint3 gl_WorkGroupID : SV_GroupID;
    uint3 gl_LocalInvocationID : SV_GroupThreadID;
};

void comp_main()
{
    uint4 p_87 = ud[1u];
    uint p_95 = p_87.y;
    uint p_96 = p_87.x;
    uint p_110 = asuint(asfloat(table_lists.Load<uint>((min((((p_96 + 3232u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_114 = (p_110 >> 31u) != 0u;
    uint p_115 = min(p_114 ? HEAP_VIEW_SLOT : p_110, NULL_SLOT);
    uint p_118 = p_114 ? (p_110 << 4u) : 0u;
    uint p_179 = asuint(asfloat(table_lists.Load<uint>((min((((p_95 + 64u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_181 = (p_179 >> 31u) != 0u;
    uint p_182 = min(p_181 ? HEAP_VIEW_SLOT : p_179, NULL_SLOT);
    uint p_196 = p_181 ? (p_179 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(p_179, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint p_251 = asuint(asfloat(table_lists.Load<uint>((min((((p_96 + 288u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_253 = (p_251 >> 31u) != 0u;
    uint p_254 = min(p_253 ? HEAP_VIEW_SLOT : p_251, NULL_SLOT);
    uint p_266 = p_253 ? (p_251 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(p_251, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint p_715 = asuint(asfloat(table_lists.Load<uint>((min((((p_96 + 256u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_717 = (p_715 >> 31u) != 0u;
    uint p_718 = min(p_717 ? HEAP_VIEW_SLOT : p_715, NULL_SLOT);
    uint p_730 = p_717 ? (p_715 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(p_715, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint p_884 = asuint(asfloat(table_lists.Load<uint>((min((((p_96 + 3168u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_886 = (p_884 >> 31u) != 0u;
    uint p_887 = min(p_886 ? HEAP_VIEW_SLOT : p_884, NULL_SLOT);
    uint p_889 = p_886 ? (p_884 << 4u) : 0u;
    uint p_1890 = min((p_889 + 176u), 2147483584u) >> 2u;
    uint p_1907 = min((p_889 + 192u), 2147483584u) >> 2u;
    uint p_1919 = min((p_889 + 224u), 2147483584u) >> 2u;
    uint p_2047 = min((p_118 + 2592u), 2147483584u) >> 2u;
    uint p_2068 = min((p_118 + 1152u), 2147483584u) >> 2u;
    uint p_2212 = min((p_118 + 2624u), 2147483584u) >> 2u;
    uint p_2281 = min((p_118 + 2608u), 2147483584u) >> 2u;
    uint p_2347 = min((p_118 + 1968u), 2147483584u) >> 2u;
    uint p_2364 = min((p_118 + 1984u), 2147483584u) >> 2u;
    uint p_2414 = min((p_118 + 2000u), 2147483584u) >> 2u;
    uint p_2453 = min((p_118 + 2384u), 2147483584u) >> 2u;
    uint p_2474 = min((p_118 + 2976u), 2147483584u) >> 2u;
    uint p_2495 = min((p_118 + 2992u), 2147483584u) >> 2u;
    uint p_2516 = min((p_118 + 3008u), 2147483584u) >> 2u;
    uint p_2533 = min((p_118 + 3024u), 2147483584u) >> 2u;
    uint p_2554 = min((p_118 + 3040u), 2147483584u) >> 2u;
    uint p_2653 = min((p_118 + 2384u), 2147483584u) >> 2u;
    uint p_2674 = min((p_118 + 3088u), 2147483584u) >> 2u;
    uint p_2695 = min((p_118 + 3104u), 2147483584u) >> 2u;
    uint p_2716 = min((p_118 + 3120u), 2147483584u) >> 2u;
    uint p_2733 = min((p_118 + 3136u), 2147483584u) >> 2u;
    uint p_2754 = min((p_118 + 3152u), 2147483584u) >> 2u;
    uint p_2857 = min((p_118 + 2384u), 2147483584u) >> 2u;
    uint p_2877 = min((p_118 + 3200u), 2147483584u) >> 2u;
    uint p_2898 = min((p_118 + 3216u), 2147483584u) >> 2u;
    uint p_2918 = min((p_118 + 3232u), 2147483584u) >> 2u;
    uint p_2935 = min((p_118 + 3248u), 2147483584u) >> 2u;
    uint p_2956 = min((p_118 + 3264u), 2147483584u) >> 2u;
    uint p_3059 = min((p_118 + 2384u), 2147483584u) >> 2u;
    uint p_3080 = min((p_118 + 3312u), 2147483584u) >> 2u;
    uint p_3101 = min((p_118 + 3328u), 2147483584u) >> 2u;
    uint p_3122 = min((p_118 + 3344u), 2147483584u) >> 2u;
    uint p_3139 = min((p_118 + 3360u), 2147483584u) >> 2u;
    uint p_3160 = min((p_118 + 3376u), 2147483584u) >> 2u;
    uint p_3269 = min((p_118 + 656u), 2147483584u) >> 2u;
    uint p_3286 = min((p_118 + 848u), 2147483584u) >> 2u;
    uint p_3303 = min((p_118 + 944u), 2147483584u) >> 2u;
    uint p_3320 = min((p_118 + 1952u), 2147483584u) >> 2u;
    uint p_3440 = 1756u + p_266;
    uint p_3461 = min((p_118 + 2624u), 2147483584u) >> 2u;
    uint p_3482 = min((p_118 + 2032u), 2147483584u) >> 2u;
    uint p_3549 = min((p_118 + 528u), 2147483584u) >> 2u;
    uint p_3562 = min((p_118 + 544u), 2147483584u) >> 2u;
    uint p_3589 = 56u + p_196;
    uint p_3648 = min((p_118 + 624u), 2147483584u) >> 2u;
    uint p_3665 = min((p_118 + 720u), 2147483584u) >> 2u;
    uint p_3678 = min((p_118 + 816u), 2147483584u) >> 2u;
    uint p_3695 = min((p_118 + 912u), 2147483584u) >> 2u;
    uint p_3790 = min((p_118 + 496u), 2147483584u) >> 2u;
    uint p_3811 = min((p_118 + 512u), 2147483584u) >> 2u;
    uint p_3899 = min((p_118 + 480u), 2147483584u) >> 2u;
    uint p_4169 = asuint(asfloat(table_lists.Load<uint>((min((((p_95 + 608u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_4171 = (p_4169 >> 31u) != 0u;
    uint p_4172 = min(p_4171 ? HEAP_VIEW_SLOT : p_4169, NULL_SLOT);
    uint p_4174 = p_4171 ? (p_4169 << 4u) : 0u;
    uint p_4179 = min((p_4174 + 528u), 2147483584u) >> 2u;
    uint p_4199 = min((p_4174 + 544u), 2147483584u) >> 2u;
    uint p_4220 = min((p_4174 + 560u), 2147483584u) >> 2u;
    uint p_4335 = min((p_118 + 1088u), 2147483584u) >> 2u;
    uint p_4349 = min((p_118 + 2960u), 2147483584u) >> 2u;
    uint p_4412 = asuint(asfloat(table_lists.Load<uint>((min(((p_95 >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_4414 = (p_4412 >> 31u) != 0u;
    uint p_4415 = min(p_4414 ? HEAP_VIEW_SLOT : p_4412, NULL_SLOT);
    uint p_4427 = p_4414 ? (p_4412 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(p_4412, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint p_4428 = 272u + p_4427;
    uint p_4437 = 276u + p_4427;
    uint p_4446 = 280u + p_4427;
    uint p_4490 = min(p_4174, 2147483584u) >> 2u;
    uint p_4506 = min((p_4174 + 16u), 2147483584u) >> 2u;
    uint p_4522 = min((p_4174 + 32u), 2147483584u) >> 2u;
    uint p_4569 = min((p_4174 + 144u), 2147483584u) >> 2u;
    uint p_4585 = min((p_4174 + 160u), 2147483584u) >> 2u;
    uint p_4601 = min((p_4174 + 176u), 2147483584u) >> 2u;
    uint p_4617 = min((p_4174 + 192u), 2147483584u) >> 2u;
    uint p_4634 = min((p_4174 + 208u), 2147483584u) >> 2u;
    uint p_4653 = min((p_4174 + 224u), 2147483584u) >> 2u;
    uint p_4670 = min((p_4174 + 240u), 2147483584u) >> 2u;
    uint p_4686 = min((p_4174 + 256u), 2147483584u) >> 2u;
    uint p_4759 = 1324u + p_266;
    uint p_5033 = 1324u + p_266;
    uint p_5233 = 1324u + p_266;
    uint p_5583 = 1324u + p_266;
    uint p_5918 = 1024u + p_730;
    uint p_5927 = 1028u + p_730;
    uint p_5944 = asuint(asfloat(table_lists.Load<uint>((min((((p_96 + 192u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_5946 = (p_5944 >> 31u) != 0u;
    uint p_5947 = min(p_5946 ? HEAP_VIEW_SLOT : p_5944, NULL_SLOT);
    uint p_5959 = p_5946 ? (p_5944 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(p_5944, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint p_5960 = 8u + p_5959;
    uint p_5968 = 1996u + p_730;
    uint p_5977 = 2000u + p_730;
    uint p_5985 = 2004u + p_730;
    uint p_6044 = asuint(asfloat(table_lists.Load<uint>((min((((p_96 + 352u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_6046 = (p_6044 >> 31u) != 0u;
    uint p_6047 = min(p_6046 ? HEAP_VIEW_SLOT : p_6044, NULL_SLOT);
    uint p_6059 = p_6046 ? (p_6044 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(p_6044, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint p_6060 = 144u + p_6059;
    uint p_6068 = 148u + p_6059;
    uint p_6077 = 152u + p_6059;
    uint p_6086 = 156u + p_6059;
    uint p_6116 = min((p_118 + 1104u), 2147483584u) >> 2u;
    uint p_6192 = 240u + p_6059;
    uint p_6275 = 1012u + p_730;
    uint p_6492 = min((p_118 + 2368u), 2147483584u) >> 2u;
    uint p_6771 = min((p_118 + 1184u), 2147483584u) >> 2u;
    uint p_6897 = min((p_118 + 1968u), 2147483584u) >> 2u;
    uint p_6915 = min((p_118 + 1984u), 2147483584u) >> 2u;
    uint p_6985 = min((p_118 + 2384u), 2147483584u) >> 2u;
    uint p_7005 = min((p_118 + 2976u), 2147483584u) >> 2u;
    uint p_7021 = min((p_118 + 2992u), 2147483584u) >> 2u;
    uint p_7037 = min((p_118 + 3008u), 2147483584u) >> 2u;
    uint p_7053 = min((p_118 + 3024u), 2147483584u) >> 2u;
    uint p_7069 = min((p_118 + 3040u), 2147483584u) >> 2u;
    uint p_7171 = min((p_118 + 2384u), 2147483584u) >> 2u;
    uint p_7191 = min((p_118 + 3088u), 2147483584u) >> 2u;
    uint p_7207 = min((p_118 + 3104u), 2147483584u) >> 2u;
    uint p_7223 = min((p_118 + 3120u), 2147483584u) >> 2u;
    uint p_7239 = min((p_118 + 3136u), 2147483584u) >> 2u;
    uint p_7255 = min((p_118 + 3152u), 2147483584u) >> 2u;
    uint p_7361 = min((p_118 + 2384u), 2147483584u) >> 2u;
    uint p_7381 = min((p_118 + 3200u), 2147483584u) >> 2u;
    uint p_7397 = min((p_118 + 3216u), 2147483584u) >> 2u;
    uint p_7413 = min((p_118 + 3232u), 2147483584u) >> 2u;
    uint p_7429 = min((p_118 + 3248u), 2147483584u) >> 2u;
    uint p_7445 = min((p_118 + 3264u), 2147483584u) >> 2u;
    uint p_7551 = min((p_118 + 2384u), 2147483584u) >> 2u;
    uint p_7571 = min((p_118 + 3312u), 2147483584u) >> 2u;
    uint p_7587 = min((p_118 + 3328u), 2147483584u) >> 2u;
    uint p_7603 = min((p_118 + 3344u), 2147483584u) >> 2u;
    uint p_7619 = min((p_118 + 3360u), 2147483584u) >> 2u;
    uint p_7635 = min((p_118 + 3376u), 2147483584u) >> 2u;
    uint p_7742 = min((p_118 + 944u), 2147483584u) >> 2u;
    uint p_7904 = min((p_118 + 2080u), 2147483584u) >> 2u;
    uint p_7921 = min((p_118 + 2096u), 2147483584u) >> 2u;
    uint p_8061 = min((p_118 + 2176u), 2147483584u) >> 2u;
    uint p_8088 = min((p_118 + 2224u), 2147483584u) >> 2u;
    uint p_8109 = min((p_118 + 2240u), 2147483584u) >> 2u;
    uint p_8133 = min((p_118 + 2256u), 2147483584u) >> 2u;
    uint p_8186 = min((p_118 + 2192u), 2147483584u) >> 2u;
    uint p_8205 = min((p_118 + 2880u), 2147483584u) >> 2u;
    uint p_8352 = 1224u + p_266;
    uint p_8752 = min((p_118 + 2464u), 2147483584u) >> 2u;
    uint p_8773 = min((p_118 + 2480u), 2147483584u) >> 2u;
    uint p_8999 = 576u + p_730;
    march_k[0] = heap_bab(min((p_887), NULL_SLOT)).Load<uint>((min((p_889 + 80u), 2147483584u) >> 2u) * 4 + 0);
    march_k[1] = table_lists.Load<uint>((min((((p_96 + 2784u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[2] = table_lists.Load<uint>((min((((p_96 + 1280u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[3] = table_lists.Load<uint>((min((((p_96 + 2560u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[4] = table_lists.Load<uint>((min((((p_96 + 2944u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[5] = table_lists.Load<uint>((min((((p_96 + 2656u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[6] = heap_bab(min((p_887), NULL_SLOT)).Load<uint>((p_1890 + 1u) * 4 + 0);
    march_k[7] = heap_bab(min((p_887), NULL_SLOT)).Load<uint>((p_1890 + 2u) * 4 + 0);
    march_k[8] = heap_bab(min((p_887), NULL_SLOT)).Load<uint>((p_1890 + 3u) * 4 + 0);
    march_k[9] = heap_bab(min((p_887), NULL_SLOT)).Load<uint>((p_1907) * 4 + 0);
    march_k[10] = heap_bab(min((p_887), NULL_SLOT)).Load<uint>((p_1907 + 1u) * 4 + 0);
    march_k[11] = heap_bab(min((p_887), NULL_SLOT)).Load<uint>((p_1919) * 4 + 0);
    march_k[12] = heap_bab(min((p_887), NULL_SLOT)).Load<uint>((p_1919 + 1u) * 4 + 0);
    march_k[13] = heap_bab(min((p_887), NULL_SLOT)).Load<uint>((p_1919 + 2u) * 4 + 0);
    march_k[14] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2047) * 4 + 0);
    march_k[15] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2047 + 1u) * 4 + 0);
    march_k[16] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2047 + 2u) * 4 + 0);
    march_k[17] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2047 + 3u) * 4 + 0);
    march_k[18] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2068) * 4 + 0);
    march_k[19] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2068 + 1u) * 4 + 0);
    march_k[20] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((min((p_118 + 1008u), 2147483584u) >> 2u) * 4 + 0);
    march_k[21] = table_lists.Load<uint>((min((((p_96 + 832u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[22] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2212) * 4 + 0);
    march_k[23] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2212 + 1u) * 4 + 0);
    march_k[24] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2212 + 2u) * 4 + 0);
    march_k[25] = table_lists.Load<uint>((min((((p_96 + 768u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[26] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2281) * 4 + 0);
    march_k[27] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2281 + 1u) * 4 + 0);
    march_k[28] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2281 + 2u) * 4 + 0);
    march_k[29] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2281 + 3u) * 4 + 0);
    march_k[30] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2347) * 4 + 0);
    march_k[31] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2347 + 1u) * 4 + 0);
    march_k[32] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2347 + 2u) * 4 + 0);
    march_k[33] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2364) * 4 + 0);
    march_k[34] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2364 + 1u) * 4 + 0);
    march_k[35] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2364 + 2u) * 4 + 0);
    march_k[36] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2414) * 4 + 0);
    march_k[37] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2414 + 1u) * 4 + 0);
    march_k[38] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2414 + 2u) * 4 + 0);
    march_k[39] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2453) * 4 + 0);
    march_k[40] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2453 + 1u) * 4 + 0);
    march_k[41] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2453 + 2u) * 4 + 0);
    march_k[42] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2453 + 3u) * 4 + 0);
    march_k[43] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2474) * 4 + 0);
    march_k[44] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2474 + 1u) * 4 + 0);
    march_k[45] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2474 + 2u) * 4 + 0);
    march_k[46] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2474 + 3u) * 4 + 0);
    march_k[47] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2495) * 4 + 0);
    march_k[48] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2495 + 1u) * 4 + 0);
    march_k[49] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2495 + 2u) * 4 + 0);
    march_k[50] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2495 + 3u) * 4 + 0);
    march_k[51] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2516) * 4 + 0);
    march_k[52] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2516 + 2u) * 4 + 0);
    march_k[53] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2516 + 3u) * 4 + 0);
    march_k[54] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2533) * 4 + 0);
    march_k[55] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2533 + 1u) * 4 + 0);
    march_k[56] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2533 + 2u) * 4 + 0);
    march_k[57] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2533 + 3u) * 4 + 0);
    march_k[58] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2554) * 4 + 0);
    march_k[59] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2554 + 1u) * 4 + 0);
    march_k[60] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2554 + 2u) * 4 + 0);
    march_k[61] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2554 + 3u) * 4 + 0);
    march_k[62] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2653) * 4 + 0);
    march_k[63] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2653 + 1u) * 4 + 0);
    march_k[64] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2653 + 2u) * 4 + 0);
    march_k[65] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2653 + 3u) * 4 + 0);
    march_k[66] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2674) * 4 + 0);
    march_k[67] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2674 + 1u) * 4 + 0);
    march_k[68] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2674 + 2u) * 4 + 0);
    march_k[69] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2674 + 3u) * 4 + 0);
    march_k[70] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2695) * 4 + 0);
    march_k[71] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2695 + 1u) * 4 + 0);
    march_k[72] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2695 + 2u) * 4 + 0);
    march_k[73] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2695 + 3u) * 4 + 0);
    march_k[74] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2716) * 4 + 0);
    march_k[75] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2716 + 2u) * 4 + 0);
    march_k[76] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2716 + 3u) * 4 + 0);
    march_k[77] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2733) * 4 + 0);
    march_k[78] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2733 + 1u) * 4 + 0);
    march_k[79] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2733 + 2u) * 4 + 0);
    march_k[80] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2733 + 3u) * 4 + 0);
    march_k[81] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2754) * 4 + 0);
    march_k[82] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2754 + 1u) * 4 + 0);
    march_k[83] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2754 + 2u) * 4 + 0);
    march_k[84] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2754 + 3u) * 4 + 0);
    march_k[85] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2857) * 4 + 0);
    march_k[86] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2857 + 1u) * 4 + 0);
    march_k[87] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2857 + 2u) * 4 + 0);
    march_k[88] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2857 + 3u) * 4 + 0);
    march_k[89] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2877) * 4 + 0);
    march_k[90] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2877 + 1u) * 4 + 0);
    march_k[91] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2877 + 2u) * 4 + 0);
    march_k[92] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2877 + 3u) * 4 + 0);
    march_k[93] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2898) * 4 + 0);
    march_k[94] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2898 + 1u) * 4 + 0);
    march_k[95] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2898 + 2u) * 4 + 0);
    march_k[96] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2898 + 3u) * 4 + 0);
    march_k[97] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2918) * 4 + 0);
    march_k[98] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2918 + 2u) * 4 + 0);
    march_k[99] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2918 + 3u) * 4 + 0);
    march_k[100] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2935) * 4 + 0);
    march_k[101] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2935 + 1u) * 4 + 0);
    march_k[102] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2935 + 2u) * 4 + 0);
    march_k[103] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2935 + 3u) * 4 + 0);
    march_k[104] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2956) * 4 + 0);
    march_k[105] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2956 + 1u) * 4 + 0);
    march_k[106] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2956 + 2u) * 4 + 0);
    march_k[107] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2956 + 3u) * 4 + 0);
    march_k[108] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3059) * 4 + 0);
    march_k[109] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3059 + 1u) * 4 + 0);
    march_k[110] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3059 + 2u) * 4 + 0);
    march_k[111] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3059 + 3u) * 4 + 0);
    march_k[112] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3080) * 4 + 0);
    march_k[113] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3080 + 1u) * 4 + 0);
    march_k[114] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3080 + 2u) * 4 + 0);
    march_k[115] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3080 + 3u) * 4 + 0);
    march_k[116] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3101) * 4 + 0);
    march_k[117] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3101 + 1u) * 4 + 0);
    march_k[118] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3101 + 2u) * 4 + 0);
    march_k[119] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3101 + 3u) * 4 + 0);
    march_k[120] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3122) * 4 + 0);
    march_k[121] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3122 + 2u) * 4 + 0);
    march_k[122] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3122 + 3u) * 4 + 0);
    march_k[123] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3139) * 4 + 0);
    march_k[124] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3139 + 1u) * 4 + 0);
    march_k[125] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3139 + 2u) * 4 + 0);
    march_k[126] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3139 + 3u) * 4 + 0);
    march_k[127] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3160) * 4 + 0);
    march_k[128] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3160 + 1u) * 4 + 0);
    march_k[129] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3160 + 2u) * 4 + 0);
    march_k[130] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3160 + 3u) * 4 + 0);
    march_k[131] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3269) * 4 + 0);
    march_k[132] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3269 + 1u) * 4 + 0);
    march_k[133] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3269 + 2u) * 4 + 0);
    march_k[134] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3286) * 4 + 0);
    march_k[135] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3286 + 1u) * 4 + 0);
    march_k[136] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3286 + 2u) * 4 + 0);
    march_k[137] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3303) * 4 + 0);
    march_k[138] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3303 + 1u) * 4 + 0);
    march_k[139] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3303 + 2u) * 4 + 0);
    march_k[140] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3320) * 4 + 0);
    march_k[141] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3320 + 1u) * 4 + 0);
    march_k[142] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3320 + 2u) * 4 + 0);
    march_k[143] = heap_bab(min((p_254), NULL_SLOT)).Load<uint>((min(((p_3440 < p_266) ? 1756u : p_3440), 2147483584u) >> 2u) * 4 + 0);
    march_k[144] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>(((min((p_118 + 1968u), 2147483584u) >> 2u) + 3u) * 4 + 0);
    march_k[145] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3461) * 4 + 0);
    march_k[146] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3461 + 1u) * 4 + 0);
    march_k[147] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3482) * 4 + 0);
    march_k[148] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3482 + 1u) * 4 + 0);
    march_k[149] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3482 + 2u) * 4 + 0);
    march_k[150] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>(((min((p_118 + 2640u), 2147483584u) >> 2u) + 2u) * 4 + 0);
    march_k[151] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3549) * 4 + 0);
    march_k[152] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3549 + 1u) * 4 + 0);
    march_k[153] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3562) * 4 + 0);
    march_k[154] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3562 + 1u) * 4 + 0);
    march_k[155] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>(((min((p_118 + 2672u), 2147483584u) >> 2u) + 3u) * 4 + 0);
    march_k[156] = table_lists.Load<uint>((min((((p_96 + 800u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[157] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((min((p_118 + 2864u), 2147483584u) >> 2u) * 4 + 0);
    march_k[158] = heap_bab(min((p_182), NULL_SLOT)).Load<uint>((min(((p_3589 < p_196) ? 56u : p_3589), 2147483584u) >> 2u) * 4 + 0);
    march_k[159] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3648) * 4 + 0);
    march_k[160] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3648 + 1u) * 4 + 0);
    march_k[161] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3648 + 2u) * 4 + 0);
    march_k[162] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3665) * 4 + 0);
    march_k[163] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3665 + 1u) * 4 + 0);
    march_k[164] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3678) * 4 + 0);
    march_k[165] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3678 + 1u) * 4 + 0);
    march_k[166] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3678 + 2u) * 4 + 0);
    march_k[167] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3695) * 4 + 0);
    march_k[168] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3695 + 1u) * 4 + 0);
    march_k[169] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3695 + 2u) * 4 + 0);
    march_k[170] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3790) * 4 + 0);
    march_k[171] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3790 + 1u) * 4 + 0);
    march_k[172] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3790 + 2u) * 4 + 0);
    march_k[173] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3790 + 3u) * 4 + 0);
    march_k[174] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3811) * 4 + 0);
    march_k[175] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3811 + 1u) * 4 + 0);
    march_k[176] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3811 + 2u) * 4 + 0);
    march_k[177] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3811 + 3u) * 4 + 0);
    march_k[178] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3899 + 2u) * 4 + 0);
    march_k[179] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3899 + 3u) * 4 + 0);
    march_k[180] = table_lists.Load<uint>((min((((p_96 + 1376u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[181] = table_lists.Load<uint>((min((((p_95 + 608u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[182] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4179) * 4 + 0);
    march_k[183] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4179 + 1u) * 4 + 0);
    march_k[184] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4179 + 2u) * 4 + 0);
    march_k[185] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4179 + 3u) * 4 + 0);
    march_k[186] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4199) * 4 + 0);
    march_k[187] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4199 + 1u) * 4 + 0);
    march_k[188] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4199 + 2u) * 4 + 0);
    march_k[189] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4199 + 3u) * 4 + 0);
    march_k[190] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4220) * 4 + 0);
    march_k[191] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4220 + 1u) * 4 + 0);
    march_k[192] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4220 + 2u) * 4 + 0);
    march_k[193] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4220 + 3u) * 4 + 0);
    march_k[194] = table_lists.Load<uint>((min((((p_96 + 2048u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[195] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_4335 + 1u) * 4 + 0);
    march_k[196] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_4335 + 2u) * 4 + 0);
    march_k[197] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_4349 + 2u) * 4 + 0);
    march_k[198] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_4349 + 3u) * 4 + 0);
    march_k[199] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>(((min((p_4174 + 48u), 2147483584u) >> 2u) + 3u) * 4 + 0);
    march_k[200] = table_lists.Load<uint>((min(((p_95 >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[201] = view_shifts.Load<uint>((min((min(p_4412, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[202] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>(((min((p_4174 + 448u), 2147483584u) >> 2u) + 1u) * 4 + 0);
    march_k[203] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>(((min((p_4174 + 368u), 2147483584u) >> 2u) + 2u) * 4 + 0);
    march_k[204] = heap_bab(min((p_4415), NULL_SLOT)).Load<uint>((min(((p_4437 < p_4427) ? 276u : p_4437), 2147483584u) >> 2u) * 4 + 0);
    march_k[205] = heap_bab(min((p_4415), NULL_SLOT)).Load<uint>((min(((p_4428 < p_4427) ? 272u : p_4428), 2147483584u) >> 2u) * 4 + 0);
    march_k[206] = heap_bab(min((p_4415), NULL_SLOT)).Load<uint>((min(((p_4446 < p_4427) ? 280u : p_4446), 2147483584u) >> 2u) * 4 + 0);
    march_k[207] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4490) * 4 + 0);
    march_k[208] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4490 + 1u) * 4 + 0);
    march_k[209] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4490 + 2u) * 4 + 0);
    march_k[210] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4506) * 4 + 0);
    march_k[211] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4506 + 1u) * 4 + 0);
    march_k[212] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4506 + 2u) * 4 + 0);
    march_k[213] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4522) * 4 + 0);
    march_k[214] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4522 + 1u) * 4 + 0);
    march_k[215] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4522 + 2u) * 4 + 0);
    march_k[216] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4569) * 4 + 0);
    march_k[217] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4569 + 1u) * 4 + 0);
    march_k[218] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4569 + 2u) * 4 + 0);
    march_k[219] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4585) * 4 + 0);
    march_k[220] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4585 + 1u) * 4 + 0);
    march_k[221] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4585 + 2u) * 4 + 0);
    march_k[222] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4601) * 4 + 0);
    march_k[223] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4601 + 1u) * 4 + 0);
    march_k[224] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4601 + 2u) * 4 + 0);
    march_k[225] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4617) * 4 + 0);
    march_k[226] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4617 + 1u) * 4 + 0);
    march_k[227] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4617 + 2u) * 4 + 0);
    march_k[228] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4634) * 4 + 0);
    march_k[229] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4634 + 1u) * 4 + 0);
    march_k[230] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4634 + 2u) * 4 + 0);
    march_k[231] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4653) * 4 + 0);
    march_k[232] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4653 + 1u) * 4 + 0);
    march_k[233] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4653 + 2u) * 4 + 0);
    march_k[234] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4670) * 4 + 0);
    march_k[235] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4670 + 1u) * 4 + 0);
    march_k[236] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4670 + 2u) * 4 + 0);
    march_k[237] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4686) * 4 + 0);
    march_k[238] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4686 + 1u) * 4 + 0);
    march_k[239] = heap_bab(min((p_4172), NULL_SLOT)).Load<uint>((p_4686 + 2u) * 4 + 0);
    march_k[240] = heap_bab(min((p_254), NULL_SLOT)).Load<uint>((min(((p_4759 < p_266) ? 1324u : p_4759), 2147483584u) >> 2u) * 4 + 0);
    march_k[241] = heap_bab(min((p_254), NULL_SLOT)).Load<uint>((min(((p_5033 < p_266) ? 1324u : p_5033), 2147483584u) >> 2u) * 4 + 0);
    march_k[242] = heap_bab(min((p_254), NULL_SLOT)).Load<uint>((min(((p_5233 < p_266) ? 1324u : p_5233), 2147483584u) >> 2u) * 4 + 0);
    march_k[243] = table_lists.Load<uint>((min((((p_96 + 1600u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[244] = table_lists.Load<uint>((min((((p_96 + 1344u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[245] = table_lists.Load<uint>((min((((p_96 + 640u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[246] = heap_bab(min((p_254), NULL_SLOT)).Load<uint>((min(((p_5583 < p_266) ? 1324u : p_5583), 2147483584u) >> 2u) * 4 + 0);
    march_k[247] = table_lists.Load<uint>((min((((p_96 + 2144u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[248] = heap_bab(min((p_718), NULL_SLOT)).Load<uint>((min(((p_5918 < p_730) ? 1024u : p_5918), 2147483584u) >> 2u) * 4 + 0);
    march_k[249] = table_lists.Load<uint>((min((((p_96 + 192u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[250] = view_shifts.Load<uint>((min((min(p_5944, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[251] = heap_bab(min((p_5947), NULL_SLOT)).Load<uint>((min(((p_5960 < p_5959) ? 8u : p_5960), 2147483584u) >> 2u) * 4 + 0);
    march_k[252] = heap_bab(min((p_718), NULL_SLOT)).Load<uint>((min(((p_5985 < p_730) ? 2004u : p_5985), 2147483584u) >> 2u) * 4 + 0);
    march_k[253] = heap_bab(min((p_718), NULL_SLOT)).Load<uint>((min(((p_5968 < p_730) ? 1996u : p_5968), 2147483584u) >> 2u) * 4 + 0);
    march_k[254] = heap_bab(min((p_718), NULL_SLOT)).Load<uint>((min(((p_5977 < p_730) ? 2000u : p_5977), 2147483584u) >> 2u) * 4 + 0);
    march_k[255] = table_lists.Load<uint>((min((((p_96 + 992u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[256] = table_lists.Load<uint>((min((((p_96 + 1152u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[257] = table_lists.Load<uint>((min((((p_96 + 352u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[258] = view_shifts.Load<uint>((min((min(p_6044, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[259] = heap_bab(min((p_6047), NULL_SLOT)).Load<uint>((min(((p_6060 < p_6059) ? 144u : p_6060), 2147483584u) >> 2u) * 4 + 0);
    march_k[260] = heap_bab(min((p_6047), NULL_SLOT)).Load<uint>((min(((p_6068 < p_6059) ? 148u : p_6068), 2147483584u) >> 2u) * 4 + 0);
    march_k[261] = heap_bab(min((p_6047), NULL_SLOT)).Load<uint>((min(((p_6077 < p_6059) ? 152u : p_6077), 2147483584u) >> 2u) * 4 + 0);
    march_k[262] = heap_bab(min((p_6047), NULL_SLOT)).Load<uint>((min(((p_6086 < p_6059) ? 156u : p_6086), 2147483584u) >> 2u) * 4 + 0);
    march_k[263] = table_lists.Load<uint>((min((((p_96 + 2848u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[264] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6116) * 4 + 0);
    march_k[265] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6116 + 1u) * 4 + 0);
    march_k[266] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6116 + 2u) * 4 + 0);
    march_k[267] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6116 + 3u) * 4 + 0);
    march_k[268] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>(((min((p_118 + 2144u), 2147483584u) >> 2u) + 3u) * 4 + 0);
    march_k[269] = heap_bab(min((p_6047), NULL_SLOT)).Load<uint>((min(((p_6192 < p_6059) ? 240u : p_6192), 2147483584u) >> 2u) * 4 + 0);
    march_k[270] = heap_bab(min((p_718), NULL_SLOT)).Load<uint>((min(((p_5927 < p_730) ? 1028u : p_5927), 2147483584u) >> 2u) * 4 + 0);
    march_k[271] = heap_bab(min((p_5947), NULL_SLOT)).Load<uint>((min(p_5959, 2147483584u) >> 2u) * 4 + 0);
    march_k[272] = heap_bab(min((p_718), NULL_SLOT)).Load<uint>((min(((p_6275 < p_730) ? 1012u : p_6275), 2147483584u) >> 2u) * 4 + 0);
    march_k[273] = table_lists.Load<uint>((min((((p_96 + 2528u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[274] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>(((min((p_118 + 2576u), 2147483584u) >> 2u) + 2u) * 4 + 0);
    march_k[275] = table_lists.Load<uint>((min((((p_96 + 3104u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[276] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6492 + 2u) * 4 + 0);
    march_k[277] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6492 + 3u) * 4 + 0);
    march_k[278] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6771) * 4 + 0);
    march_k[279] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6771 + 1u) * 4 + 0);
    march_k[280] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6771 + 2u) * 4 + 0);
    march_k[281] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((min((p_118 + 3072u), 2147483584u) >> 2u) * 4 + 0);
    march_k[282] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((min((p_118 + 3184u), 2147483584u) >> 2u) * 4 + 0);
    march_k[283] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((min((p_118 + 3296u), 2147483584u) >> 2u) * 4 + 0);
    march_k[284] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((min((p_118 + 3408u), 2147483584u) >> 2u) * 4 + 0);
    march_k[285] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6897) * 4 + 0);
    march_k[286] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6897 + 1u) * 4 + 0);
    march_k[287] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6897 + 2u) * 4 + 0);
    march_k[288] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6915) * 4 + 0);
    march_k[289] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6915 + 1u) * 4 + 0);
    march_k[290] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6915 + 2u) * 4 + 0);
    march_k[291] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6985) * 4 + 0);
    march_k[292] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6985 + 1u) * 4 + 0);
    march_k[293] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6985 + 2u) * 4 + 0);
    march_k[294] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6985 + 3u) * 4 + 0);
    march_k[295] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7005) * 4 + 0);
    march_k[296] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7005 + 1u) * 4 + 0);
    march_k[297] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7005 + 3u) * 4 + 0);
    march_k[298] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7021) * 4 + 0);
    march_k[299] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7021 + 1u) * 4 + 0);
    march_k[300] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7021 + 3u) * 4 + 0);
    march_k[301] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7037) * 4 + 0);
    march_k[302] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7037 + 2u) * 4 + 0);
    march_k[303] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7037 + 3u) * 4 + 0);
    march_k[304] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7053) * 4 + 0);
    march_k[305] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7053 + 1u) * 4 + 0);
    march_k[306] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7053 + 3u) * 4 + 0);
    march_k[307] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7069) * 4 + 0);
    march_k[308] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7069 + 1u) * 4 + 0);
    march_k[309] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7069 + 3u) * 4 + 0);
    march_k[310] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7171) * 4 + 0);
    march_k[311] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7171 + 1u) * 4 + 0);
    march_k[312] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7171 + 2u) * 4 + 0);
    march_k[313] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7171 + 3u) * 4 + 0);
    march_k[314] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7191) * 4 + 0);
    march_k[315] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7191 + 1u) * 4 + 0);
    march_k[316] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7191 + 3u) * 4 + 0);
    march_k[317] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7207) * 4 + 0);
    march_k[318] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7207 + 1u) * 4 + 0);
    march_k[319] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7207 + 3u) * 4 + 0);
    march_k[320] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7223) * 4 + 0);
    march_k[321] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7223 + 2u) * 4 + 0);
    march_k[322] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7223 + 3u) * 4 + 0);
    march_k[323] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7239) * 4 + 0);
    march_k[324] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7239 + 1u) * 4 + 0);
    march_k[325] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7239 + 3u) * 4 + 0);
    march_k[326] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7255) * 4 + 0);
    march_k[327] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7255 + 1u) * 4 + 0);
    march_k[328] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7255 + 3u) * 4 + 0);
    march_k[329] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7361) * 4 + 0);
    march_k[330] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7361 + 1u) * 4 + 0);
    march_k[331] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7361 + 2u) * 4 + 0);
    march_k[332] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7361 + 3u) * 4 + 0);
    march_k[333] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7381) * 4 + 0);
    march_k[334] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7381 + 1u) * 4 + 0);
    march_k[335] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7381 + 3u) * 4 + 0);
    march_k[336] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7397) * 4 + 0);
    march_k[337] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7397 + 1u) * 4 + 0);
    march_k[338] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7397 + 3u) * 4 + 0);
    march_k[339] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7413) * 4 + 0);
    march_k[340] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7413 + 2u) * 4 + 0);
    march_k[341] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7413 + 3u) * 4 + 0);
    march_k[342] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7429) * 4 + 0);
    march_k[343] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7429 + 1u) * 4 + 0);
    march_k[344] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7429 + 3u) * 4 + 0);
    march_k[345] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7445) * 4 + 0);
    march_k[346] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7445 + 1u) * 4 + 0);
    march_k[347] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7445 + 3u) * 4 + 0);
    march_k[348] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7551) * 4 + 0);
    march_k[349] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7551 + 1u) * 4 + 0);
    march_k[350] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7551 + 2u) * 4 + 0);
    march_k[351] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7551 + 3u) * 4 + 0);
    march_k[352] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7571) * 4 + 0);
    march_k[353] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7571 + 1u) * 4 + 0);
    march_k[354] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7571 + 3u) * 4 + 0);
    march_k[355] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7587) * 4 + 0);
    march_k[356] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7587 + 1u) * 4 + 0);
    march_k[357] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7587 + 3u) * 4 + 0);
    march_k[358] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7603) * 4 + 0);
    march_k[359] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7603 + 2u) * 4 + 0);
    march_k[360] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7603 + 3u) * 4 + 0);
    march_k[361] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7619) * 4 + 0);
    march_k[362] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7619 + 1u) * 4 + 0);
    march_k[363] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7619 + 3u) * 4 + 0);
    march_k[364] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7635) * 4 + 0);
    march_k[365] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7635 + 1u) * 4 + 0);
    march_k[366] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7635 + 3u) * 4 + 0);
    march_k[367] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7742) * 4 + 0);
    march_k[368] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7742 + 1u) * 4 + 0);
    march_k[369] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7742 + 2u) * 4 + 0);
    march_k[370] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7904) * 4 + 0);
    march_k[371] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7904 + 1u) * 4 + 0);
    march_k[372] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7904 + 2u) * 4 + 0);
    march_k[373] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7921) * 4 + 0);
    march_k[374] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7921 + 1u) * 4 + 0);
    march_k[375] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7921 + 2u) * 4 + 0);
    march_k[376] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8061) * 4 + 0);
    march_k[377] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8061 + 1u) * 4 + 0);
    march_k[378] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8061 + 2u) * 4 + 0);
    march_k[379] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8088) * 4 + 0);
    march_k[380] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8088 + 1u) * 4 + 0);
    march_k[381] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8088 + 2u) * 4 + 0);
    march_k[382] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8088 + 3u) * 4 + 0);
    march_k[383] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8109) * 4 + 0);
    march_k[384] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8109 + 1u) * 4 + 0);
    march_k[385] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8109 + 2u) * 4 + 0);
    march_k[386] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8109 + 3u) * 4 + 0);
    march_k[387] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>(((min((p_118 + 2208u), 2147483584u) >> 2u) + 2u) * 4 + 0);
    march_k[388] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8133) * 4 + 0);
    march_k[389] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8133 + 1u) * 4 + 0);
    march_k[390] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8133 + 2u) * 4 + 0);
    march_k[391] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8133 + 3u) * 4 + 0);
    march_k[392] = table_lists.Load<uint>((min((((p_96 + 2112u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[393] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8186 + 1u) * 4 + 0);
    march_k[394] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8186 + 2u) * 4 + 0);
    march_k[395] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8186 + 3u) * 4 + 0);
    march_k[396] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8205 + 1u) * 4 + 0);
    march_k[397] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8205 + 2u) * 4 + 0);
    march_k[398] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8205 + 3u) * 4 + 0);
    march_k[399] = heap_bab(min((p_254), NULL_SLOT)).Load<uint>((min(((p_8352 < p_266) ? 1224u : p_8352), 2147483584u) >> 2u) * 4 + 0);
    march_k[400] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8752) * 4 + 0);
    march_k[401] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8752 + 1u) * 4 + 0);
    march_k[402] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8752 + 2u) * 4 + 0);
    march_k[403] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8752 + 3u) * 4 + 0);
    march_k[404] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8773) * 4 + 0);
    march_k[405] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8773 + 1u) * 4 + 0);
    march_k[406] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8773 + 2u) * 4 + 0);
    march_k[407] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8773 + 3u) * 4 + 0);
    march_k[408] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>(((min((p_118 + 2496u), 2147483584u) >> 2u) + 2u) * 4 + 0);
    march_k[409] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((min((p_118 + 2512u), 2147483584u) >> 2u) * 4 + 0);
    march_k[410] = table_lists.Load<uint>((min((((p_96 + 1120u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[411] = table_lists.Load<uint>((min((((p_96 + 1696u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[412] = heap_bab(min((p_718), NULL_SLOT)).Load<uint>((min(((p_8999 < p_730) ? 576u : p_8999), 2147483584u) >> 2u) * 4 + 0);
    march_k[413] = table_lists.Load<uint>((min((((p_95 + 384u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[414] = table_lists.Load<uint>((min((((p_95 + 352u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    GroupMemoryBarrierWithGroupSync();

    uint4 _87 = ud[1u];
    uint _95 = _87.y;
    uint _96 = _87.x;
    uint _110 = asuint(asfloat(table_lists.Load<uint>((min((((_96 + 3232u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _114 = (_110 >> 31u) != 0u;
    uint _115 = min(_114 ? HEAP_VIEW_SLOT : _110, NULL_SLOT);
    uint _118 = _114 ? (_110 << 4u) : 0u;
    uint _124 = min((_118 + 432u), 2147483584u) >> 2u;
    float2 _133 = asfloat(uint2(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_124) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_124 + 1u) * 4 + 0)));
    uint _139 = min((_118 + 2400u), 2147483584u) >> 2u;
    float4 _152 = asfloat(uint4(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_139) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_139 + 1u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_139 + 2u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_139 + 3u) * 4 + 0)));
    uint _154 = asuint(_152.w);
    uint _158 = min((_118 + 2416u), 2147483584u) >> 2u;
    float2 _165 = asfloat(uint2(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_158) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_158 + 1u) * 4 + 0)));
    uint _179 = asuint(asfloat(table_lists.Load<uint>((min((((_95 + 64u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _181 = (_179 >> 31u) != 0u;
    uint _182 = min(_181 ? HEAP_VIEW_SLOT : _179, NULL_SLOT);
    uint _196 = _181 ? (_179 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(_179, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint _197 = 40u + _196;
    uint _206 = 44u + _196;
    uint _215 = 48u + _196;
    uint _224 = 68u + _196;
    uint _233 = 72u + _196;
    uint _251 = asuint(asfloat(table_lists.Load<uint>((min((((_96 + 288u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _253 = (_251 >> 31u) != 0u;
    uint _254 = min(_253 ? HEAP_VIEW_SLOT : _251, NULL_SLOT);
    uint _266 = _253 ? (_251 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(_251, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint _267 = 900u + _266;
    uint _277 = 904u + _266;
    uint _287 = 16u + _196;
    uint _296 = 20u + _196;
    uint _305 = 24u + _196;
    uint _314 = 28u + _196;
    uint _323 = 32u + _196;
    uint _332 = 36u + _196;
    uint _344 = asuint(asfloat(heap_bab(min((_254), NULL_SLOT)).Load<uint>((min(((_267 < _266) ? 900u : _267), 2147483584u) >> 2u) * 4 + 0))) + 4294967295u;
    uint _347 = asuint(asfloat(heap_bab(min((_254), NULL_SLOT)).Load<uint>((min(((_277 < _266) ? 904u : _277), 2147483584u) >> 2u) * 4 + 0))) + 4294967295u;
    uint _365 = (asuint(heap_buf(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 32u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).Load(min((((asuint(_165.x) * asuint(_165.y)) * 18u) + (gl_WorkGroupID.x + _87.w)), 134217727u)).x));
    uint _374 = (((_365 >> 8u) & 255u) << 2u) + gl_LocalInvocationID.y;
    uint _375 = ((_365 << 3u) & 2040u) + gl_LocalInvocationID.x;
    uint _376 = _374 << 1u;
    uint _386 = asuint(asfloat(table_lists.Load<uint>((min((((_95 + 160u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    float4 _390 = heap_tex2d(min((_386), NULL_SLOT)).Load(int3(uint2(_375, _374), 0u));
    float _393 = _390.y;
    uint _394 = asuint(_393);
    uint _395 = _375 << 1u;
    uint _409 = uint((2863311531ull * uint64_t(_375)) >> 32ull) >> 1u;
    uint _410 = uint((2863311531ull * uint64_t(_374)) >> 32ull) >> 1u;
    uint _412 = (_409 << 1u) + _409;
    uint _414 = (_410 << 1u) + _410;
    uint _415 = 1u + _412;
    float4 _416 = heap_tex2d(min((_386), NULL_SLOT)).Load(int3(uint2(_412, _414), 0u));
    float _418 = _416.y;
    uint _420 = 2u + _412;
    uint _421 = 1u + _414;
    uint _422 = 2u + _414;
    float4 _423 = heap_tex2d(min((_386), NULL_SLOT)).Load(int3(uint2(_415, _414), 0u));
    float _425 = _423.y;
    uint _426 = asuint(_425);
    float4 _427 = heap_tex2d(min((_386), NULL_SLOT)).Load(int3(uint2(_420, _414), 0u));
    float _429 = _427.y;
    uint _430 = asuint(_429);
    float4 _431 = heap_tex2d(min((_386), NULL_SLOT)).Load(int3(uint2(_412, _421), 0u));
    float _433 = _431.y;
    uint _434 = asuint(_433);
    float4 _435 = heap_tex2d(min((_386), NULL_SLOT)).Load(int3(uint2(_415, _421), 0u));
    float _437 = _435.y;
    uint _438 = asuint(_437);
    uint _439 = uint(_390.x);
    bool _441 = 2u == _439;
    bool _442 = 3u == _439;
    uint _446 = (_442 || _441) ? (1u | _376) : _376;
    float4 _447 = heap_tex2d(min((_386), NULL_SLOT)).Load(int3(uint2(_412, _422), 0u));
    float _449 = _447.y;
    uint _450 = asuint(_449);
    float4 _451 = heap_tex2d(min((_386), NULL_SLOT)).Load(int3(uint2(_420, _421), 0u));
    float _453 = _451.y;
    uint _454 = asuint(_453);
    float4 _455 = heap_tex2d(min((_386), NULL_SLOT)).Load(int3(uint2(_415, _422), 0u));
    float _457 = _455.y;
    uint _458 = asuint(_457);
    uint _459 = _442 ? _395 : ((_441 || (1u == _439)) ? (1u | _395) : _395);
    float4 _461 = heap_tex2d(min((_386), NULL_SLOT)).Load(int3(uint2(_420, _422), 0u));
    float _463 = _461.y;
    uint _464 = asuint(_463);
    float _470 = ((asuint(_418) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _418);
    uint _471 = asuint(_470);
    precise float _473 = 0.5f + float(_446);
    float _481 = (((_471 | _426) & 2147483647u) == 0u) ? asfloat(_471 & _426) : max(_470, _425);
    uint _483 = asuint(_481);
    float _489 = (((_483 | _430) & 2147483647u) == 0u) ? asfloat(_483 & _430) : max(_481, _429);
    uint _490 = asuint(_489);
    precise float _491 = 0.5f + float(_459);
    precise float _492 = _133.y * _473;
    float _499 = (((_490 | _434) & 2147483647u) == 0u) ? asfloat(_490 & _434) : max(_489, _433);
    uint _501 = asuint(_499);
    float _507 = (((_501 | _438) & 2147483647u) == 0u) ? asfloat(_501 & _438) : max(_499, _437);
    uint _508 = asuint(_507);
    precise float _509 = _133.x * _491;
    precise float _510 = asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_233 < _196) ? 72u : _233), 2147483584u) >> 2u) * 4 + 0)) * _492;
    precise float _511 = asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_224 < _196) ? 68u : _224), 2147483584u) >> 2u) * 4 + 0)) * _509;
    uint _512 = uint(_510);
    float _513 = mad(_509, 2.0f, -1.0f);
    uint _516 = uint(_511);
    uint _517 = _512 >> 4u;
    float _546 = (((_508 | _454) & 2147483647u) == 0u) ? asfloat(_508 & _454) : max(_507, _453);
    uint _548 = asuint(_546);
    float _554 = (((_548 | _450) & 2147483647u) == 0u) ? asfloat(_548 & _450) : max(_546, _449);
    uint _555 = asuint(_554);
    float _556 = mad(_492, -2.0f, 1.0f);
    float _565 = (((_555 | _458) & 2147483647u) == 0u) ? asfloat(_555 & _458) : max(_554, _457);
    uint _567 = asuint(_565);
    bool _579 = _393 == ((((_567 | _464) & 2147483647u) == 0u) ? asfloat(_567 & _464) : max(_565, _463));
    float _580 = mad(asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_287 < _196) ? 16u : _287), 2147483584u) >> 2u) * 4 + 0)), _513, mad(_556, asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_296 < _196) ? 20u : _296), 2147483584u) >> 2u) * 4 + 0)), asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_305 < _196) ? 24u : _305), 2147483584u) >> 2u) * 4 + 0))));
    float _581 = mad(asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_314 < _196) ? 28u : _314), 2147483584u) >> 2u) * 4 + 0)), _513, mad(_556, asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_323 < _196) ? 32u : _323), 2147483584u) >> 2u) * 4 + 0)), asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_332 < _196) ? 36u : _332), 2147483584u) >> 2u) * 4 + 0))));
    float _582 = mad(asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_197 < _196) ? 40u : _197), 2147483584u) >> 2u) * 4 + 0)), _513, mad(_556, asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_206 < _196) ? 44u : _206), 2147483584u) >> 2u) * 4 + 0)), asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_215 < _196) ? 48u : _215), 2147483584u) >> 2u) * 4 + 0))));
    uint _662;
    if (0u != (heap_tex2du(min((asuint(asfloat(table_lists.Load<uint>((min((((_96 + 2272u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).Load(int3(uint2((_344 < _516) ? _344 : _516, (_347 < _517) ? _347 : _517), 0u)).x & (1u << ((15u & _512) & 31u))))
    {
        float4 _601 = heap_tex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 128u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).GatherRed(samp0, float2(_509, _492));
        float _602 = _601.x;
        float _604 = _601.y;
        float _606 = _601.z;
        float _608 = _601.w;
        uint _611 = asuint(_602) | asuint(_604);
        float _615 = ((_611 & 2147483647u) == 0u) ? asfloat(_611) : min(_602, _604);
        uint _618 = asuint(_615) | asuint(_606);
        float _622 = ((_618 & 2147483647u) == 0u) ? asfloat(_618) : min(_615, _606);
        uint _625 = asuint(_622) | asuint(_608);
        float _629 = ((_625 & 2147483647u) == 0u) ? asfloat(_625) : min(_622, _608);
        uint _10356;
        if (0.0f < _629)
        {
            uint _631 = 8u + _196;
            float _638 = asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_631 < _196) ? 8u : _631), 2147483584u) >> 2u) * 4 + 0));
            uint _639 = 12u + _196;
            precise float _648 = asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_639 < _196) ? 12u : _639), 2147483584u) >> 2u) * 4 + 0)) + 1.0f;
            precise float _649 = _648 - _629;
            precise float _650 = 1.0f / _649;
            precise float _651 = _638 * _650;
            float _655 = ((_638 == 0.0f) || (_650 == 0.0f)) ? 0.0f : _651;
            _10356 = asuint(((asuint(_655) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _655));
        }
        else
        {
            _10356 = 0u;
        }
        _662 = _10356;
    }
    else
    {
        _662 = 0u;
    }
    precise float _663 = _581 * _581;
    float _665 = mad(_582, _582, mad(_580, _580, _663));
    precise float _666 = 4.0f * _665;
    float _669 = (_665 == 0.0f) ? 0.0f : _666;
    uint _680 = asuint(asfloat(table_lists.Load<uint>((min((((_95 + 640u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _682 = (_680 >> 31u) != 0u;
    uint _683 = min(_682 ? HEAP_VIEW_SLOT : _680, NULL_SLOT);
    uint _685 = _682 ? (_680 << 4u) : 0u;
    uint _691 = min((_685 + 192u), 2147483584u) >> 2u;
    float3 _702 = asfloat(uint3(heap_bab(min((_683), NULL_SLOT)).Load<uint>((_691) * 4 + 0), heap_bab(min((_683), NULL_SLOT)).Load<uint>((_691 + 1u) * 4 + 0), heap_bab(min((_683), NULL_SLOT)).Load<uint>((_691 + 2u) * 4 + 0)));
    float _703 = _702.x;
    float _704 = _702.y;
    float _705 = _702.z;
    uint _715 = asuint(asfloat(table_lists.Load<uint>((min((((_96 + 256u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _717 = (_715 >> 31u) != 0u;
    uint _718 = min(_717 ? HEAP_VIEW_SLOT : _715, NULL_SLOT);
    uint _730 = _717 ? (_715 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(_715, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint _731 = 592u + _730;
    float _739 = asfloat(heap_bab(min((_718), NULL_SLOT)).Load<uint>((min(((_731 < _730) ? 592u : _731), 2147483584u) >> 2u) * 4 + 0));
    uint _740 = 596u + _730;
    float _748 = asfloat(heap_bab(min((_718), NULL_SLOT)).Load<uint>((min(((_740 < _730) ? 596u : _740), 2147483584u) >> 2u) * 4 + 0));
    uint _749 = 600u + _730;
    float _757 = asfloat(heap_bab(min((_718), NULL_SLOT)).Load<uint>((min(((_749 < _730) ? 600u : _749), 2147483584u) >> 2u) * 4 + 0));
    uint _758 = 604u + _730;
    float _766 = asfloat(heap_bab(min((_718), NULL_SLOT)).Load<uint>((min(((_758 < _730) ? 604u : _758), 2147483584u) >> 2u) * 4 + 0));
    uint _770 = min((_118 + 992u), 2147483584u) >> 2u;
    float3 _780 = asfloat(uint3(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_770) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_770 + 1u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_770 + 2u) * 4 + 0)));
    float _781 = _780.x;
    float _783 = _780.z;
    uint _787 = min((_118 + 2320u), 2147483584u) >> 2u;
    float4 _799 = asfloat(uint4(_788, heap_bab(min((_115), NULL_SLOT)).Load<uint>((_787 + 1u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_787 + 2u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_787 + 3u) * 4 + 0)));
    uint _801 = asuint(_799.y);
    float _802 = _799.z;
    float _803 = _799.w;
    precise float _804 = 0.0f - _703;
    precise float _805 = (-0.0f) - _704;
    precise float _807 = _805 - _766;
    precise float _808 = (-0.0f) - _703;
    precise float _809 = _808 - _757;
    precise float _810 = (-0.0f) - _705;
    precise float _811 = _802 + _810;
    precise float _812 = _780.y + _802;
    precise float _813 = 0.0f - _704;
    precise float _814 = _807 * _807;
    precise float _815 = _809 * _809;
    precise float _816 = _811 * _811;
    precise float _817 = _807 * _581;
    bool _819 = _581 == 0.0f;
    precise float _822 = _812 * _812;
    precise float _823 = 0.0f - _705;
    precise float _824 = _814 + _815;
    precise float _826 = _816 + _824;
    precise float _828 = mad(_811, _582, mad(_809, _580, ((_807 == 0.0f) || _819) ? 0.0f : _817)) * 2.0f;
    precise float _829 = _826 - _822;
    precise float _830 = _829 * _669;
    bool _832 = _669 == 0.0f;
    precise float _835 = (-0.0f) - (((_829 == 0.0f) || _832) ? 0.0f : _830);
    float _836 = mad(_828, _828, _835);
    bool _838 = !(0.0f == _665);
    bool _839 = (0.0f > _836) ? false : _838;
    float _842 = _839 ? sqrt(_836) : (-1.0f);
    precise float _843 = _665 + _665;
    precise float _845 = 1.0f / (_839 ? _843 : (-1.0f));
    float _846 = _839 ? _845 : _836;
    precise float _847 = (-0.0f) - _828;
    precise float _848 = _847 - _842;
    float _849 = _839 ? _848 : _816;
    precise float _850 = _842 - _828;
    float _851 = _839 ? _850 : (-1.0f);
    precise float _852 = _849 * _846;
    bool _854 = _846 == 0.0f;
    float _857 = _839 ? (((_849 == 0.0f) || _854) ? 0.0f : _852) : (-1.0f);
    uint _858 = asuint(_857);
    precise float _859 = _851 * _846;
    float _863 = _839 ? (((_851 == 0.0f) || _854) ? 0.0f : _859) : (-1.0f);
    uint _864 = asuint(_863);
    precise float _865 = 0.001000000047497451305389404296875f * _823;
    precise float _869 = 0.001000000047497451305389404296875f * _804;
    precise float _872 = 0.001000000047497451305389404296875f * _813;
    uint _884 = asuint(asfloat(table_lists.Load<uint>((min((((_96 + 3168u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _886 = (_884 >> 31u) != 0u;
    uint _887 = min(_886 ? HEAP_VIEW_SLOT : _884, NULL_SLOT);
    uint _889 = _886 ? (_884 << 4u) : 0u;
    uint _894 = min((_889 + 32u), 2147483584u) >> 2u;
    float4 _907 = asfloat(uint4(heap_bab(min((_887), NULL_SLOT)).Load<uint>((_894) * 4 + 0), heap_bab(min((_887), NULL_SLOT)).Load<uint>((_894 + 1u) * 4 + 0), heap_bab(min((_887), NULL_SLOT)).Load<uint>((_894 + 2u) * 4 + 0), heap_bab(min((_887), NULL_SLOT)).Load<uint>((_894 + 3u) * 4 + 0)));
    float _908 = _907.x;
    precise float _912 = ((_823 == 0.0f) ? 0.0f : _865) - _907.w;
    precise float _913 = ((_804 == 0.0f) ? 0.0f : _869) - _907.y;
    precise float _914 = ((_813 == 0.0f) ? 0.0f : _872) - _907.z;
    precise float _915 = _908 + _912;
    precise float _916 = _913 * _913;
    precise float _917 = _914 * _914;
    precise float _918 = _914 * _581;
    precise float _922 = _915 * _915;
    precise float _923 = _917 + _916;
    precise float _924 = _908 * _908;
    precise float _926 = _922 + _923;
    precise float _928 = mad(_915, _582, mad(_913, _580, ((_914 == 0.0f) || _819) ? 0.0f : _918)) * 2.0f;
    precise float _929 = _926 - _924;
    precise float _930 = _929 * _669;
    float _933 = ((_929 == 0.0f) || _832) ? 0.0f : _930;
    precise float _934 = (-0.0f) - _933;
    float _935 = mad(_928, _928, _934);
    bool _937 = (0.0f > _935) ? false : _838;
    float _939 = _937 ? sqrt(_935) : _933;
    precise float _942 = 1.0f / (_937 ? _843 : (-1000.0f));
    float _943 = _937 ? _942 : (-1000.0f);
    precise float _944 = (-0.0f) - _928;
    precise float _945 = _944 - _939;
    float _946 = _937 ? _945 : _935;
    precise float _947 = _939 - _928;
    float _948 = _937 ? _947 : _933;
    precise float _949 = _948 * _943;
    bool _951 = _943 == 0.0f;
    float _954 = _937 ? (((_948 == 0.0f) || _951) ? 0.0f : _949) : _933;
    precise float _956 = _946 * _943;
    precise float _961 = 1000.0f * _954;
    float _963 = _937 ? _961 : (-1000.0f);
    precise float _965 = 1000.0f * (_937 ? (((_946 == 0.0f) || _951) ? 0.0f : _956) : _914);
    float _966 = _937 ? _965 : (-1000.0f);
    uint _967 = asuint(_966);
    bool _971 = (0.0f < _963) ? (!(0.0f < _966)) : true;
    uint _1001;
    uint _1002;
    if (_971)
    {
        _1001 = asuint(_954);
        _1002 = _967;
    }
    else
    {
        uint _973 = 56u + _196;
        bool _982 = asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_973 < _196) ? 56u : _973), 2147483584u) >> 2u) * 4 + 0)) < _393;
        uint _984 = _394 | _967;
        float _988 = ((_984 & 2147483647u) == 0u) ? asfloat(_984) : min(_393, _966);
        uint _991 = asuint(_988) | asuint(_963);
        _1001 = asuint(_982 ? (((_991 & 2147483647u) == 0u) ? asfloat(_991) : min(_988, _963)) : _954);
        _1002 = (!_982) ? 1u : (_982 ? 0u : _967);
    }
    bool _1004 = 0u != (_971 ? 1u : _1002);
    float _1012 = _1004 ? ((((_858 | _864) & 2147483647u) == 0u) ? asfloat(_858 & _864) : max(_857, _863)) : _946;
    uint _1017 = _394 | asuint(_1012);
    uint _1027 = _1004 ? (((0.0f < _857) ? _1004 : ((0.0f < _863) && _1004)) ? asuint(_1004 ? (((_1017 & 2147483647u) == 0u) ? asfloat(_1017) : min(_393, _1012)) : _863) : 0u) : _1001;
    uint _1037 = asuint(asfloat(table_lists.Load<uint>((min((((_96 + 3200u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _1039 = (_1037 >> 31u) != 0u;
    uint _1040 = min(_1039 ? HEAP_VIEW_SLOT : _1037, NULL_SLOT);
    uint _1046 = min((_1039 ? (_1037 << 4u) : 0u), 2147483584u) >> 2u;
    float4 _1054 = asfloat(uint4(_788, _788, heap_bab(min((_1040), NULL_SLOT)).Load<uint>((_1046 + 2u) * 4 + 0), heap_bab(min((_1040), NULL_SLOT)).Load<uint>((_1046 + 3u) * 4 + 0)));
    float _1055 = _1054.z;
    float _1056 = _1054.w;
    uint _1069 = min((_118 + 2048u), 2147483584u) >> 2u;
    float4 _1080 = asfloat(uint4(_788, heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1069 + 1u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1069 + 2u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1069 + 3u) * 4 + 0)));
    float _1081 = _1080.y;
    float _1082 = _1080.z;
    float _1084 = _1080.w;
    uint _1088 = asuint(_1082) | _1027;
    float _1092 = ((_1088 & 2147483647u) == 0u) ? asfloat(_1088) : min(_1082, asfloat(_1027));
    uint _1093 = asuint(_1092);
    uint _1094 = (uint(int(asfloat(heap_bab(min((_115), NULL_SLOT)).Load<uint>((min((_118 + 1200u), 2147483584u) >> 2u) * 4 + 0)))));
    precise float _1112 = _1055 * _509;
    bool _1114 = _509 == 0.0f;
    precise float _1117 = _1056 * _492;
    bool _1119 = _492 == 0.0f;
    uint _1136 = ((uint((uint64_t(_1094) | (uint64_t(uint(int(_1094) >> int(31u))) << 32ull)) << 2ull) + 17960u) - 17960u) >> 2u;
    float4 _1154 = heap_tex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 192u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).Load(int3(uint2(uint(((_1055 == 0.0f) || _1114) ? 0.0f : _1112), uint(((_1056 == 0.0f) || _1119) ? 0.0f : _1117)), 0u));
    float _1156 = _1154.x;
    float _1157 = float(int(_74[(_1136 > 69u) ? 69u : _1136]));
    uint _1160 = (_154 >> 9u) & 1u;
    precise float _1162 = 0.25f * _1157;
    precise float _1166 = ((_1157 == 0.0f) ? 0.0f : _1162) + heap_tex2darr(min((asuint(asfloat(table_lists.Load<uint>((min((((_96 + 2400u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).Load(int4(uint3(63u & _459, 63u & _446, 0u), 0u)).x;
    float _1167 = frac(_1166);
    float _1169 = (_1167 >= 1.0f) ? 0.999999940395355224609375f : _1167;
    uint _1189;
    uint _1190;
    if ((_154 & 512u) == 0u)
    {
        _1189 = 4294967295u;
        _1190 = _1160;
    }
    else
    {
        uint _1185 = asuint(heap_tex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 256u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).Load(int3(uint2(_375, _374), 0u)).x);
        _1189 = _1185;
        _1190 = _1160 & uint(4294967295u != _1185);
    }
    float _1191 = asfloat(_662);
    bool _1192 = _1191 <= _1092;
    uint _1196 = min((_118 + 1040u), 2147483584u) >> 2u;
    float4 _1204 = asfloat(uint4(_788, _788, heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1196 + 2u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1196 + 3u) * 4 + 0)));
    float _1205 = _1204.z;
    float _1206 = _1204.w;
    bool _1207 = _1205 < 1.0f;
    uint _9097;
    uint _9098;
    uint _9099;
    uint _9100;
    uint _9101;
    uint _9102;
    uint _9103;
    uint _9104;
    uint _9105;
    uint _9106;
    uint _9107;
    uint _9108;
    uint _9109;
    uint _9110;
    uint _9111;
    uint _9112;
    uint _9113;
    uint _9114;
    uint _9115;
    uint _9116;
    uint _9117;
    uint _9118;
    uint _9119;
    uint _9120;
    uint _9121;
    bool _10210;
    if (_1207 ? (!_1192) : true)
    {
        _9097 = 0u;
        _9098 = 0u;
        _9099 = 0u;
        _9100 = 0u;
        _9101 = 0u;
        _9102 = 0u;
        _9103 = 0u;
        _9104 = 0u;
        _9105 = 0u;
        _9106 = 0u;
        _9107 = _662;
        _9108 = 0u;
        _9109 = 0u;
        _9110 = 0u;
        _9111 = 1065353216u;
        _9112 = 1065353216u;
        _9113 = 1065353216u;
        _9114 = 0u;
        _9115 = 0u;
        _9116 = 1065353216u;
        _9117 = 1065353216u;
        _9118 = 1065353216u;
        _9119 = _662;
        _9120 = 0u;
        _9121 = 0u;
        _10210 = true;
    }
    else
    {
        float _1210 = rsqrt(_665);
        precise float _1211 = _1210 * _581;
        bool _1212 = _1210 == 0.0f;
        float _1214 = (_1212 || _819) ? 0.0f : _1211;
        precise float _1215 = _1210 * _580;
        float _1218 = (_1212 || (_580 == 0.0f)) ? 0.0f : _1215;
        precise float _1219 = _1210 * _582;
        float _1222 = (_1212 || (_582 == 0.0f)) ? 0.0f : _1219;
        uint _1226 = min((_118 + 1136u), 2147483584u) >> 2u;
        float2 _1233 = asfloat(uint2(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1226) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1226 + 1u) * 4 + 0)));
        uint _1241 = min((_118 + 1168u), 2147483584u) >> 2u;
        float3 _1251 = asfloat(uint3(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1241) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1241 + 1u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1241 + 2u) * 4 + 0)));
        float _1252 = _1251.x;
        float _1253 = _1251.y;
        float _1254 = _1251.z;
        uint _1258 = min((_118 + 2016u), 2147483584u) >> 2u;
        float4 _1271 = asfloat(uint4(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1258) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1258 + 1u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1258 + 2u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1258 + 3u) * 4 + 0)));
        float _1272 = _1271.x;
        float _1273 = _1271.y;
        float _1274 = _1271.z;
        float _1275 = _1271.w;
        uint _1279 = min((_118 + 2448u), 2147483584u) >> 2u;
        float3 _1289 = asfloat(uint3(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1279) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1279 + 1u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1279 + 2u) * 4 + 0)));
        float _1290 = _1289.x;
        float _1291 = _1289.y;
        float _1292 = _1289.z;
        uint _1296 = min((_118 + 2560u), 2147483584u) >> 2u;
        float4 _1309 = asfloat(uint4(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1296) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1296 + 1u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1296 + 2u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1296 + 3u) * 4 + 0)));
        float _1310 = _1309.x;
        float _1311 = _1309.y;
        float _1312 = _1309.z;
        float _1313 = _1309.w;
        uint _1317 = min((_118 + 2848u), 2147483584u) >> 2u;
        float2 _1324 = asfloat(uint2(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1317) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1317 + 1u) * 4 + 0)));
        float _1325 = _1324.x;
        float _1326 = _1324.y;
        float4 _1335 = asfloat(uint4(_788, _788, _788, heap_bab(min((_887), NULL_SLOT)).Load<uint>(((min((_889 + 96u), 2147483584u) >> 2u) + 3u) * 4 + 0)));
        float _1336 = _1335.w;
        precise float _1337 = _1253 * _1214;
        bool _1338 = _1253 == 0.0f;
        bool _1339 = _1214 == 0.0f;
        precise float _1342 = (-1.6715400218963623046875f) + _1275;
        precise float _1344 = 5.528250217437744140625f + _1275;
        precise float _1346 = _1310 * _1310;
        precise float _1347 = (-0.641583025455474853515625f) + _1275;
        precise float _1350 = 1.0f / _1342;
        precise float _1351 = _1336 * _1336;
        precise float _1352 = 1.0f - _1346;
        precise float _1353 = 1.0f + _1346;
        float _1354 = mad(_1254, _1222, mad(_1252, _1218, (_1338 || _1339) ? 0.0f : _1337));
        precise float _1356 = 1.0f / _1344;
        precise float _1357 = 2.0f + _1351;
        precise float _1358 = 1.0f - _1351;
        precise float _1359 = 1.0f + _1351;
        float _1360 = min(_1354, -1.0f);
        float _1368 = ((asuint(_1354) & 2147483647u) > 2139095040u) ? min(_1360, 1.0f) : max(_1360, min(max(_1354, -1.0f), 1.0f));
        precise float _1369 = (-0.1429086029529571533203125f) * _1350;
        precise float _1373 = 1.0f / _1357;
        precise float _1374 = 0.119366206228733062744140625f * _1358;
        float _1377 = (_1358 == 0.0f) ? 0.0f : _1374;
        float _1378 = abs(_1368);
        precise float _1382 = 1.0f - _1378;
        float _1385 = exp2((_1350 == 0.0f) ? 0.0f : _1369);
        precise float _1388 = 11.96409702301025390625f * _1356;
        precise float _1392 = _1377 * _1373;
        float _1396 = ((_1377 == 0.0f) || (_1373 == 0.0f)) ? 0.0f : _1392;
        float _1397 = mad(_1368, _1368, 1.0f);
        float _1398 = sqrt(_1382);
        float _1399 = mad(_1378, mad(_1378, mad(_1378, -0.0187292993068695068359375f, 0.074261002242565155029296875f), -0.212114393711090087890625f), 1.570728778839111328125f);
        precise float _1401 = 5.229610919952392578125f - ((_1356 == 0.0f) ? 0.0f : _1388);
        bool _1403 = _1207 && _1192;
        bool _1404 = (0.0f < _1368) && _1403;
        precise float _1406 = _1385 * _1385;
        precise float _1407 = 1.0f / _1347;
        precise float _1408 = _1398 * _1399;
        uint _1409 = asuint(_1408);
        precise float _1410 = (-0.0f) - _1398;
        uint _1413 = asuint(mad(_1410, _1399, 3.1415927410125732421875f));
        precise float _1417 = 3.9102900028228759765625f + _1275;
        precise float _1419 = 1.0f + _1406;
        float _1420 = exp2(_1401);
        precise float _1423 = 0.86429691314697265625f * _1407;
        precise float _1427 = 1.0f - _1406;
        precise float _1428 = _1368 * _1368;
        precise float _1429 = 1.0f / _1417;
        float _1430 = asfloat(((!(_1378 >= 0.0f)) && _1403) ? _1413 : _1409);
        precise float _1431 = 2.86478900909423828125f * _1430;
        precise float _1436 = (-0.96067333221435546875f) - ((_1407 == 0.0f) ? 0.0f : _1423);
        precise float _1438 = 0.079577468335628509521484375f * _1427;
        float _1441 = (_1427 == 0.0f) ? 0.0f : _1438;
        uint _1452 = asuint(asfloat(table_lists.Load<uint>((min((((_96 + 1088u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
        float4 _1458 = heap_tex2d(min((_1452), NULL_SLOT)).SampleLevel(samp0, float2(asfloat(_1404 ? 1054867456u : 1058013184u), clamp((_1430 == 0.0f) ? 0.0f : _1431, 0.0f, 1.0f)), 0.0f);
        float _1460 = _1458.x;
        float _1461 = _1458.y;
        float _1462 = _1458.z;
        precise float _1463 = 3.183724880218505859375f * _1429;
        precise float _1467 = 0.0596831031143665313720703125f * _1397;
        bool _1469 = _1397 == 0.0f;
        float _1470 = _1469 ? 0.0f : _1467;
        precise float _1471 = (-0.618820965290069580078125f) - ((_1429 == 0.0f) ? 0.0f : _1463);
        float _1473 = exp2(_1471);
        precise float _1474 = _1368 + _1368;
        precise float _1477 = (-0.0f) - _1474;
        precise float _1481 = 0.3333333432674407958984375f * _1420;
        float _1484 = (_1420 == 0.0f) ? 0.0f : _1481;
        precise float _1485 = _1473 * _1473;
        float _1486 = log2(mad(_1477, _1385, _1419));
        precise float _1488 = (-0.52359879016876220703125f) + asfloat(((!((-0.0f) >= _1368)) && _1403) ? _1413 : _1409);
        precise float _1490 = 1.0f + _1485;
        float _1491 = log2(mad(_1310, _1477, _1353));
        precise float _1492 = _1485 + _1485;
        precise float _1493 = 1.0f - _1485;
        float _1495 = log2(mad(_1336, _1477, _1359));
        precise float _1496 = 1.5f * _1486;
        precise float _1500 = 1.0f + _1492;
        precise float _1501 = 0.079577468335628509521484375f * _1493;
        float _1503 = (_1493 == 0.0f) ? 0.0f : _1501;
        float _1504 = log2(mad(_1477, _1473, _1490));
        precise float _1505 = 1.5f * _1491;
        precise float _1508 = _1500 * _1484;
        precise float _1514 = 1.5f * _1495;
        precise float _1517 = 1.0f + (((_1500 == 0.0f) || (_1484 == 0.0f)) ? 0.0f : _1508);
        precise float _1518 = 1.5f * _1504;
        precise float _1524 = 1.0f / exp2((_1504 == 0.0f) ? 0.0f : _1518);
        precise float _1525 = 1.0f / exp2((_1491 == 0.0f) ? 0.0f : _1505);
        precise float _1526 = 1.0f / exp2((_1486 == 0.0f) ? 0.0f : _1496);
        precise float _1527 = _1503 * _1524;
        float _1531 = ((_1503 == 0.0f) || (_1524 == 0.0f)) ? 0.0f : _1527;
        float _1533 = mad(_1428, _1420, 1.0f);
        precise float _1534 = _1352 * _1525;
        float _1538 = ((_1352 == 0.0f) || (_1525 == 0.0f)) ? 0.0f : _1534;
        precise float _1539 = _1396 * _1397;
        float _1542 = ((_1396 == 0.0f) || _1469) ? 0.0f : _1539;
        precise float _1543 = 1.0f / _1517;
        precise float _1544 = _1441 * _1526;
        float _1548 = ((_1441 == 0.0f) || (_1526 == 0.0f)) ? 0.0f : _1544;
        precise float _1549 = _1531 * _1533;
        precise float _1554 = 0.079577468335628509521484375f * _1538;
        float _1556 = (_1538 == 0.0f) ? 0.0f : _1554;
        precise float _1557 = 1.90985929965972900390625f * _1488;
        float _1561 = clamp((_1488 == 0.0f) ? 0.0f : _1557, 0.0f, 1.0f);
        precise float _1562 = 1.0f / exp2((_1495 == 0.0f) ? 0.0f : _1514);
        precise float _1563 = (-0.0f) - _1548;
        precise float _1565 = _1311 * _1556;
        float _1569 = ((_1311 == 0.0f) || (_1556 == 0.0f)) ? 0.0f : _1565;
        precise float _1570 = _1542 * _1562;
        float _1574 = ((_1542 == 0.0f) || (_1562 == 0.0f)) ? 0.0f : _1570;
        float _1575 = mad(exp2(_1436), mad(((_1531 == 0.0f) || (_1533 == 0.0f)) ? 0.0f : _1549, _1543, _1563), _1548);
        float _1576 = asfloat(_1404 ? asuint(_1233.x) : asuint(_1233.y));
        precise float _1577 = _1576 * _1460;
        bool _1578 = _1576 == 0.0f;
        float _1581 = (_1578 || (_1460 == 0.0f)) ? 0.0f : _1577;
        precise float _1582 = _1576 * _1461;
        float _1585 = (_1578 || (_1461 == 0.0f)) ? 0.0f : _1582;
        precise float _1586 = _1576 * _1462;
        float _1589 = (_1578 || (_1462 == 0.0f)) ? 0.0f : _1586;
        uint _1593;
        uint _1595;
        uint _1597;
        uint _1599;
        uint _1601;
        uint _1603;
        uint _1605;
        uint _1607;
        uint _1609;
        uint _1611;
        uint _1613;
        uint _1615;
        uint _1617;
        uint _1626;
        uint _1628;
        uint _1630;
        uint _1646;
        uint _1650;
        uint _1619;
        uint _1621;
        uint _1623;
        uint _1633;
        uint _1635;
        uint _1637;
        uint _1639;
        uint _1641;
        uint _1643;
        uint _1648;
        bool _10212;
        uint _10228;
        uint _10230;
        uint _10232;
        uint _10234;
        uint _10236;
        uint _10238;
        uint _10240;
        uint _10242;
        uint _10244;
        uint _10246;
        uint _10248;
        uint _10250;
        uint _10252;
        uint _10254;
        uint _10256;
        uint _10258;
        uint _10260;
        uint _10262;
        uint _10264;
        uint _10266;
        uint _10268;
        uint _10270;
        uint _10272;
        uint _1590 = 0u;
        uint _1592 = 0u;
        uint _1594 = 0u;
        uint _1596 = 0u;
        uint _1598 = 0u;
        uint _1600 = _662;
        uint _1602 = 0u;
        uint _1604 = 0u;
        uint _1606 = 0u;
        uint _1608 = 0u;
        uint _1610 = 0u;
        uint _1612 = 0u;
        uint _1614 = 0u;
        uint _1616 = _662;
        uint _1618 = 0u;
        uint _1620 = 0u;
        uint _1622 = 0u;
        uint _1624 = 1065353216u;
        uint _1627 = 1065353216u;
        uint _1629 = 1065353216u;
        uint _1631 = 0u;
        uint _1632 = 0u;
        uint _1634 = 0u;
        uint _1636 = 1065353216u;
        uint _1638 = 1065353216u;
        uint _1640 = 1065353216u;
        uint _1642 = _801;
        uint _1644 = 1036831949u;
        uint _1647 = 0u;
        uint _1649 = 0u;
        float _1651;
        float _1672;
        uint _1673;
        float _1674;
        float _1681;
        float _1682;
        float _1683;
        float _1684;
        bool _1689;
        float _1690;
        uint _1691;
        bool _1693;
        float _1694;
        uint _1695;
        float _1700;
        uint _1701;
        float _1702;
        float _1706;
        bool _1710;
        float _1713;
        bool _1714;
        for (;;)
        {
            _1651 = asfloat(_1600);
            precise float _1652 = _1092 - _1651;
            uint _1653 = asuint(_1652);
            precise float _1654 = 0.0500000007450580596923828125f + _908;
            float _1664 = (((1008981770u | _1653) & 2147483647u) == 0u) ? asfloat(1008981770u & _1653) : max(0.00999999977648258209228515625f, _1652);
            uint _1668 = _1644 | asuint(_1664);
            _1672 = ((_1668 & 2147483647u) == 0u) ? asfloat(_1668) : min(asfloat(_1644), _1664);
            _1673 = asuint(_1672);
            _1674 = mad(_1672, _1169, _1651);
            uint _1677 = asuint(_1674) | _1093;
            _1681 = ((_1677 & 2147483647u) == 0u) ? asfloat(_1677) : min(_1674, _1092);
            _1682 = mad(_1681, _581, _813);
            _1683 = mad(_1681, _580, _804);
            _1684 = mad(_1681, _582, _823);
            precise float _1685 = _1682 - _766;
            precise float _1686 = _1683 - _757;
            precise float _1687 = _802 + _1684;
            precise float _1688 = 0.001000000047497451305389404296875f * _1682;
            _1689 = _1682 == 0.0f;
            _1690 = _1689 ? 0.0f : _1688;
            _1691 = asuint(_1690);
            precise float _1692 = 0.001000000047497451305389404296875f * _1683;
            _1693 = _1683 == 0.0f;
            _1694 = _1693 ? 0.0f : _1692;
            _1695 = asuint(_1694);
            precise float _1696 = _1685 * _1685;
            precise float _1699 = _1690 * _1690;
            _1700 = mad(0.001000000047497451305389404296875f, _1684, _908);
            _1701 = asuint(_1700);
            _1702 = sqrt(mad(_1687, _1687, mad(_1686, _1686, _1696)));
            precise float _1705 = _1702 - _802;
            _1706 = sqrt(mad(_1700, _1700, mad(_1694, _1694, _1699)));
            precise float _1707 = _1705 - _781;
            precise float _1708 = _1707 * _783;
            _1710 = _783 == 0.0f;
            _1713 = clamp(((_1707 == 0.0f) || _1710) ? 0.0f : _1708, 0.0f, 1.0f);
            _1714 = _1654 >= _1706;
            uint _1768;
            uint _1769;
            uint _1770;
            if (_1714)
            {
                precise float _1715 = _1706 - _908;
                precise float _1717 = 1.0f / _1706;
                precise float _1718 = _1690 * _1717;
                bool _1720 = _1717 == 0.0f;
                float _1722 = ((_1690 == 0.0f) || _1720) ? 0.0f : _1718;
                precise float _1723 = _1700 * _1717;
                float _1726 = ((_1700 == 0.0f) || _1720) ? 0.0f : _1723;
                precise float _1734 = asfloat(march_k[0]) - _908;
                float _1736 = min(_1715, 0.0500000007450580596923828125f);
                precise float _1747 = _1694 * _1717;
                float _1750 = ((_1694 == 0.0f) || _1720) ? 0.0f : _1747;
                precise float _1751 = _908 + ((((asuint(_1715) & 2147483647u) > 2139095040u) || ((asuint(_1734) & 2147483647u) > 2139095040u)) ? min(_1736, _1734) : max(_1736, min(max(_1715, 0.0500000007450580596923828125f), _1734)));
                precise float _1752 = _1751 * _1750;
                bool _1753 = _1751 == 0.0f;
                precise float _1758 = _1751 * _1722;
                precise float _1763 = _1751 * _1726;
                _1768 = asuint((_1753 || (_1726 == 0.0f)) ? 0.0f : _1763);
                _1769 = asuint((_1753 || (_1750 == 0.0f)) ? 0.0f : _1752);
                _1770 = asuint((_1753 || (_1722 == 0.0f)) ? 0.0f : _1758);
            }
            else
            {
                _1768 = _1701;
                _1769 = _1695;
                _1770 = _1691;
            }
            precise float _1771 = _1084 * _1681;
            bool _1773 = _1681 == 0.0f;
            float _1776 = sqrt(((_1084 == 0.0f) || _1773) ? 0.0f : _1771);
            float _1777 = asfloat(_1770);
            precise float _1778 = _1253 * _1777;
            float _1782 = asfloat(_1769);
            float4 _1800 = heap_tex3d(min((asuint(asfloat(march_k[1]))), NULL_SLOT)).SampleLevel(samp1, float3(_509, _492, _1776), 0.0f);
            float _1802 = _1800.x;
            float _1803 = _1800.y;
            float _1804 = _1800.z;
            float4 _1818 = heap_tex3d(min((asuint(asfloat(march_k[2]))), NULL_SLOT)).SampleLevel(samp1, float3(_509, _492, _1776), 0.0f);
            float _1820 = _1818.x;
            float _1821 = _1818.y;
            float _1822 = _1818.z;
            float _1823 = asfloat(_1768);
            float _1824 = mad(_1254, _1823, mad(_1252, _1782, (_1338 || (_1777 == 0.0f)) ? 0.0f : _1778));
            float4 _1837 = heap_tex3d(min((asuint(asfloat(march_k[3]))), NULL_SLOT)).SampleLevel(samp1, float3(_509, _492, _1776), 0.0f);
            float _1839 = _1837.x;
            float _1840 = _1837.y;
            float _1841 = _1837.z;
            float4 _1855 = heap_tex3d(min((asuint(asfloat(march_k[4]))), NULL_SLOT)).SampleLevel(samp1, float3(_509, _492, _1776), 0.0f);
            float _1857 = _1855.x;
            float _1858 = _1855.y;
            float _1859 = _1855.z;
            float4 _1873 = heap_tex3d(min((asuint(asfloat(march_k[5]))), NULL_SLOT)).SampleLevel(samp1, float3(_509, _492, _1776), 0.0f);
            precise float _1878 = (-0.0f) - _1824;
            float _1879 = mad(_1878, _1253, _1777);
            float _1880 = mad(_1878, _1252, _1782);
            float _1881 = mad(_1878, _1254, _1823);
            precise float _1883 = _1879 * _1879;
            precise float _1886 = 1.0f - _908;
            uint _1890 = min((_889 + 176u), 2147483584u) >> 2u;
            float4 _1901 = asfloat(uint4(_788, march_k[6], march_k[7], march_k[8]));
            float _1903 = _1901.z;
            float _1904 = _1901.w;
            uint _1907 = min((_889 + 192u), 2147483584u) >> 2u;
            float2 _1914 = asfloat(uint2(march_k[9], march_k[10]));
            float _1915 = _1914.x;
            uint _1919 = min((_889 + 224u), 2147483584u) >> 2u;
            float3 _1929 = asfloat(uint3(march_k[11], march_k[12], march_k[13]));
            float _1930 = _1929.x;
            uint _1934 = (0.0f < _1824) ? 1065353216u : 0u;
            precise float _1935 = _1886 + sqrt(mad(_1881, _1881, mad(_1880, _1880, _1883)));
            float _1936 = clamp(_1935, 0.0f, 1.0f);
            uint _1937 = asuint(_1936);
            float _1945 = (((_1934 | _1937) & 2147483647u) == 0u) ? asfloat(_1934 & _1937) : max(asfloat(_1934), _1936);
            precise float _1946 = _1930 * _1681;
            float _1950 = clamp(((_1930 == 0.0f) || _1773) ? 0.0f : _1946, 0.0f, 1.0f);
            precise float _1951 = _1903 - _1950;
            precise float _1952 = _1904 * _1951;
            float _1956 = ((_1904 == 0.0f) || (_1951 == 0.0f)) ? 0.0f : _1952;
            precise float _1957 = _1802 * _1470;
            bool _1959 = _1470 == 0.0f;
            precise float _1962 = _1803 * _1470;
            precise float _1966 = _1804 * _1470;
            precise float _1970 = _1820 * _1574;
            bool _1972 = _1574 == 0.0f;
            precise float _1975 = _1821 * _1574;
            precise float _1979 = _1822 * _1574;
            bool _1983 = _1903 > _1950;
            precise float _1984 = _1956 + _1950;
            precise float _1986 = _1903 * _1950;
            float _1991 = _1983 ? (((_1903 == 0.0f) || (_1950 == 0.0f)) ? 0.0f : _1986) : _1950;
            precise float _1992 = 1.0f / (_1983 ? _1984 : _1956);
            float _1993 = _1983 ? _1992 : _1956;
            precise float _1994 = _1991 * _1993;
            float _1999 = _1983 ? (((_1991 == 0.0f) || (_1993 == 0.0f)) ? 0.0f : _1994) : _1950;
            bool _2000 = !_1983;
            precise float _2001 = 1.00000095367431640625f - _1999;
            precise float _2005 = 1.0f - _1903;
            float _2006 = _2000 ? _2005 : _1820;
            precise float _2007 = (-1.0f) + _1999;
            float _2008 = _2000 ? _2007 : _1999;
            precise float _2009 = (_2000 ? _2001 : asfloat(_1647)) - _1993;
            precise float _2011 = _2006 * _2008;
            precise float _2017 = 1.0f / (_2000 ? _2009 : _1993);
            float _2020 = _2000 ? mad(_2000 ? (((_2006 == 0.0f) || (_2008 == 0.0f)) ? 0.0f : _2011) : _1999, _2000 ? _2017 : _1993, 1.0f) : _1999;
            precise float _2022 = (((_1820 == 0.0f) || _1972) ? 0.0f : _1970) + (((_1802 == 0.0f) || _1959) ? 0.0f : _1957);
            precise float _2023 = (((_1822 == 0.0f) || _1972) ? 0.0f : _1979) + (((_1804 == 0.0f) || _1959) ? 0.0f : _1966);
            precise float _2024 = (((_1821 == 0.0f) || _1972) ? 0.0f : _1975) + (((_1803 == 0.0f) || _1959) ? 0.0f : _1962);
            precise float _2030 = _1901.y + (-1.0f);
            float _2033 = mad(_2022, _1945, _1873.x);
            float _2034 = mad(_2024, _1945, _1873.y);
            float _2035 = mad(_2023, _1945, _1873.z);
            float _2036 = mad(_2030, clamp(((asuint(_2020) & 2147483647u) == 0u) ? _2020 : max(_2020, _2020), 0.0f, 1.0f), 1.0f);
            precise float _2039 = 9.9999997473787516355514526367188e-05f * _2036;
            float _2042 = (_2036 == 0.0f) ? 0.0f : _2039;
            uint _2047 = min((_118 + 2592u), 2147483584u) >> 2u;
            float4 _2060 = asfloat(uint4(march_k[14], march_k[15], march_k[16], march_k[17]));
            float _2061 = _2060.x;
            float _2062 = _2060.y;
            float _2063 = _2060.z;
            float _2064 = _2060.w;
            uint _2068 = min((_118 + 1152u), 2147483584u) >> 2u;
            float2 _2075 = asfloat(uint2(march_k[18], march_k[19]));
            float _2076 = _2075.x;
            precise float _2078 = _1914.y - _1915;
            precise float _2079 = _2061 * _2033;
            float _2083 = ((_2061 == 0.0f) || (_2033 == 0.0f)) ? 0.0f : _2079;
            precise float _2084 = _2062 * _2034;
            float _2088 = ((_2062 == 0.0f) || (_2034 == 0.0f)) ? 0.0f : _2084;
            precise float _2089 = _2063 * _2035;
            float _2093 = ((_2063 == 0.0f) || (_2035 == 0.0f)) ? 0.0f : _2089;
            float _2094 = mad(_2078, clamp(mad(_1702, _1929.y, _1929.z), 0.0f, 1.0f), _1915);
            precise float _2095 = _2042 * _2094;
            float _2099 = ((_2042 == 0.0f) || (_2094 == 0.0f)) ? 0.0f : _2095;
            precise float _2100 = _2099 * _1839;
            bool _2101 = _2099 == 0.0f;
            float _2104 = (_2101 || (_1839 == 0.0f)) ? 0.0f : _2100;
            uint _2105 = asuint(_2104);
            precise float _2106 = _2099 * _1840;
            float _2109 = (_2101 || (_1840 == 0.0f)) ? 0.0f : _2106;
            uint _2110 = asuint(_2109);
            precise float _2111 = _2099 * _1841;
            float _2114 = (_2101 || (_1841 == 0.0f)) ? 0.0f : _2111;
            uint _2115 = asuint(_2114);
            precise float _2116 = _2099 * _1857;
            float _2119 = (_2101 || (_1857 == 0.0f)) ? 0.0f : _2116;
            precise float _2121 = _2099 * _1858;
            float _2124 = (_2101 || (_1858 == 0.0f)) ? 0.0f : _2121;
            precise float _2126 = _2099 * _1859;
            float _2129 = (_2101 || (_1859 == 0.0f)) ? 0.0f : _2126;
            precise float _2131 = _2093 * _2099;
            float _2134 = ((_2093 == 0.0f) || _2101) ? 0.0f : _2131;
            float _2141 = (((_2105 | _2110) & 2147483647u) == 0u) ? asfloat(_2105 & _2110) : max(_2104, _2109);
            uint _2143 = asuint(_2141);
            float _2149 = (((_2143 | _2115) & 2147483647u) == 0u) ? asfloat(_2143 & _2115) : max(_2141, _2114);
            precise float _2151 = _2083 * _2099;
            float _2154 = ((_2083 == 0.0f) || _2101) ? 0.0f : _2151;
            precise float _2155 = _2088 * _2099;
            float _2158 = ((_2088 == 0.0f) || _2101) ? 0.0f : _2155;
            precise float _2159 = _2076 * _2149;
            uint _3425;
            uint _3426;
            uint _3427;
            uint _3428;
            uint _3429;
            uint _3430;
            uint _3431;
            uint _3432;
            uint _3433;
            uint _3434;
            uint _3435;
            uint _3436;
            uint _3437;
            uint _3438;
            uint _3439;
            if ((_1325 > _1713) ? (!(0.0f < _1713)) : true)
            {
                _3425 = asuint(_2124);
                _3426 = asuint(_2119);
                _3427 = asuint(_2129);
                _3428 = 0u;
                _3429 = 0u;
                _3430 = 0u;
                _3431 = 0u;
                _3432 = 0u;
                _3433 = 0u;
                _3434 = 0u;
                _3435 = asuint(_2149);
                _3436 = 0u;
                _3437 = 0u;
                _3438 = 0u;
                _3439 = 0u;
            }
            else
            {
                float _2172 = asfloat(march_k[20]);
                float4 _2189 = heap_tex3d(min((asuint(asfloat(march_k[21]))), NULL_SLOT)).SampleLevel(samp2, float3(mad(_2172, _1683, 0.5f), mad(_2172, _1682, 0.5f), _1713), 0.0f);
                float _2191 = _2189.x;
                float _2192 = _2189.y;
                float _2193 = _2189.z;
                float _2194 = _2189.w;
                bool _2195 = 0.0f < _2192;
                bool _2196 = 0.0f < _2191;
                bool _2197 = 0.0f < _2193;
                bool _2198 = 0.0f < _2194;
                uint _3258;
                if (_2198 ? false : (_2197 ? false : (_2196 ? false : (!_2195))))
                {
                    _3258 = 0u;
                }
                else
                {
                    precise float _2203 = _704 + _1682;
                    precise float _2204 = _703 + _1683;
                    precise float _2205 = _705 + _1684;
                    precise float _2206 = _2203 * _2203;
                    uint _2212 = min((_118 + 2624u), 2147483584u) >> 2u;
                    float3 _2222 = asfloat(uint3(march_k[22], march_k[23], march_k[24]));
                    float _2225 = _2222.z;
                    float _2226 = sqrt(mad(_2205, _2205, mad(_2204, _2204, _2206)));
                    precise float _2227 = 32.0f * _1713;
                    float _2231 = clamp((_1713 == 0.0f) ? 0.0f : _2227, 0.0f, 1.0f);
                    precise float _2232 = _2231 * _2191;
                    bool _2233 = _2231 == 0.0f;
                    float _2236 = (_2233 || (_2191 == 0.0f)) ? 0.0f : _2232;
                    precise float _2237 = _2231 * _2192;
                    float _2240 = (_2233 || (_2192 == 0.0f)) ? 0.0f : _2237;
                    precise float _2241 = _2231 * _2193;
                    float _2244 = (_2233 || (_2193 == 0.0f)) ? 0.0f : _2241;
                    precise float _2245 = _2231 * _2194;
                    float _2248 = (_2233 || (_2194 == 0.0f)) ? 0.0f : _2245;
                    float _2250 = clamp(mad(_2226, _2222.x, _2222.y), 0.0f, 1.0f);
                    bool _2251 = 0.0f < _2250;
                    uint _2331;
                    uint _2332;
                    if (_2251 ? false : true)
                    {
                        _2331 = 0u;
                        _2332 = 0u;
                    }
                    else
                    {
                        precise float _2256 = _2244 + _2248;
                        float4 _2271 = heap_tex3d(min((asuint(asfloat(march_k[25]))), NULL_SLOT)).SampleLevel(samp3, float3(mad(_2225, _1683, _1272), mad(_2225, _1682, _1273), mad(_2225, _1684, _1274)), 0.0f);
                        precise float _2275 = _2236 + _2240;
                        precise float _2276 = _2275 + _2256;
                        precise float _2277 = 1.0f / _2276;
                        uint _2281 = min((_118 + 2608u), 2147483584u) >> 2u;
                        float4 _2294 = asfloat(uint4(march_k[26], march_k[27], march_k[28], march_k[29]));
                        float _2296 = _2294.y;
                        precise float _2299 = _2296 * _2240;
                        float _2306 = mad(_2294.z, _2244, mad(_2294.w, _2248, mad(_2294.x, _2236, ((_2296 == 0.0f) || (_2240 == 0.0f)) ? 0.0f : _2299)));
                        precise float _2307 = _2306 * _2277;
                        float _2311 = ((_2306 == 0.0f) || (_2277 == 0.0f)) ? 0.0f : _2307;
                        precise float _2312 = _2311 * _2250;
                        float _2316 = ((_2311 == 0.0f) || (_2250 == 0.0f)) ? 0.0f : _2312;
                        precise float _2317 = (-0.5f) + _2271.x;
                        precise float _2319 = (-0.5f) + _2271.y;
                        precise float _2320 = _2317 * _2316;
                        bool _2322 = _2316 == 0.0f;
                        precise float _2326 = _2319 * _2316;
                        _2331 = asuint(((_2319 == 0.0f) || _2322) ? 0.0f : _2326);
                        _2332 = asuint(((_2317 == 0.0f) || _2322) ? 0.0f : _2320);
                    }
                    bool _2336 = _2251 ? false : (_2198 || (_2197 || (_2196 || _2195)));
                    float _2339 = asfloat(_2336 ? 0u : _2332);
                    precise float _2340 = _2339 + _1684;
                    precise float _2342 = asfloat(_2336 ? 0u : _2331) + _1682;
                    precise float _2343 = _2339 + _1683;
                    uint _2347 = min((_118 + 1968u), 2147483584u) >> 2u;
                    float3 _2357 = asfloat(uint3(march_k[30], march_k[31], march_k[32]));
                    uint _2364 = min((_118 + 1984u), 2147483584u) >> 2u;
                    float3 _2374 = asfloat(uint3(march_k[33], march_k[34], march_k[35]));
                    float _2378 = _152.x;
                    float _2379 = _152.y;
                    float _2380 = _152.z;
                    uint _2395 = asuint(asfloat(march_k[25]));
                    float4 _2400 = heap_tex3d(min((_2395), NULL_SLOT)).SampleLevel(samp4, float3(mad(_2379, _2343, _2374.x), mad(_2379, _2342, _2374.y), mad(_2379, _2340, _2374.z)), 0.0f);
                    float4 _2404 = heap_tex3d(min((_2395), NULL_SLOT)).SampleLevel(samp4, float3(mad(_2378, _2343, _2357.x), mad(_2378, _2342, _2357.y), mad(_2378, _2340, _2357.z)), 0.0f);
                    uint _2438;
                    uint _2439;
                    if ((_2226 < abs(_1081)) ? false : true)
                    {
                        _2438 = 1056964608u;
                        _2439 = 1056964608u;
                    }
                    else
                    {
                        uint _2414 = min((_118 + 2000u), 2147483584u) >> 2u;
                        float3 _2424 = asfloat(uint3(march_k[36], march_k[37], march_k[38]));
                        float4 _2432 = heap_tex3d(min((_2395), NULL_SLOT)).SampleLevel(samp4, float3(mad(_2380, _2343, _2424.x), mad(_2380, _2342, _2424.y), mad(_2380, _2340, _2424.z)), 0.0f);
                        _2438 = asuint(_2432.x);
                        _2439 = asuint(_2432.y);
                    }
                    float _2440 = mad(_2404.x, 2.0f, -1.0f);
                    float _2441 = mad(_2400.x, 2.0f, -1.0f);
                    float _2443 = mad(asfloat(_2438), 2.0f, -1.0f);
                    float _2444 = mad(_2404.y, 2.0f, -1.0f);
                    float _2445 = mad(_2400.y, 2.0f, -1.0f);
                    float _2447 = mad(asfloat(_2439), 2.0f, -1.0f);
                    uint _2648;
                    if ((0.0f < _2236) ? false : true)
                    {
                        _2648 = 0u;
                    }
                    else
                    {
                        uint _2453 = min((_118 + 2384u), 2147483584u) >> 2u;
                        float4 _2466 = asfloat(uint4(march_k[39], march_k[40], march_k[41], march_k[42]));
                        float _2469 = _2466.z;
                        uint _2474 = min((_118 + 2976u), 2147483584u) >> 2u;
                        float4 _2487 = asfloat(uint4(march_k[43], march_k[44], march_k[45], march_k[46]));
                        float _2488 = _2487.x;
                        float _2489 = _2487.y;
                        float _2490 = _2487.z;
                        float _2491 = _2487.w;
                        uint _2495 = min((_118 + 2992u), 2147483584u) >> 2u;
                        float4 _2508 = asfloat(uint4(march_k[47], march_k[48], march_k[49], march_k[50]));
                        uint _2516 = min((_118 + 3008u), 2147483584u) >> 2u;
                        float4 _2526 = asfloat(uint4(march_k[51], _788, march_k[52], march_k[53]));
                        float _2527 = _2526.x;
                        uint _2533 = min((_118 + 3024u), 2147483584u) >> 2u;
                        float4 _2546 = asfloat(uint4(march_k[54], march_k[55], march_k[56], march_k[57]));
                        float _2547 = _2546.x;
                        float _2548 = _2546.y;
                        float _2549 = _2546.z;
                        float _2550 = _2546.w;
                        uint _2554 = min((_118 + 3040u), 2147483584u) >> 2u;
                        float4 _2567 = asfloat(uint4(march_k[58], march_k[59], march_k[60], march_k[61]));
                        precise float _2572 = _2466.w - _2469;
                        precise float _2573 = _2548 * _2441;
                        precise float _2578 = _2508.y - _2489;
                        float _2580 = clamp(mad(_1713, _2526.w, _2526.z), 0.0f, 1.0f);
                        precise float _2581 = _2508.x - _2488;
                        precise float _2582 = _2547 * _2440;
                        float _2587 = mad(_2567.y, _2445, ((_2548 == 0.0f) || (_2441 == 0.0f)) ? 0.0f : _2573);
                        precise float _2588 = _2549 * _2443;
                        float _2593 = mad(_2578, _2580, _2489);
                        precise float _2594 = _2508.z - _2490;
                        precise float _2597 = _2567.w - _2550;
                        precise float _2598 = _2587 * _2593;
                        precise float _2604 = _2508.w - _2491;
                        precise float _2608 = _2527 * _2236;
                        float _2613 = clamp(((_2527 == 0.0f) || (_2236 == 0.0f)) ? 0.0f : _2608, 0.0f, 1.0f);
                        float _2614 = mad(_2604, _2580, _2491);
                        precise float _2616 = _2614 * _2613;
                        float _2620 = ((_2614 == 0.0f) || (_2613 == 0.0f)) ? 0.0f : _2616;
                        precise float _2621 = mad(_2597, _2236, _2550) + mad(mad(_2567.z, _2447, ((_2549 == 0.0f) || (_2443 == 0.0f)) ? 0.0f : _2588), mad(_2594, _2580, _2490), mad(mad(_2567.x, _2444, ((_2547 == 0.0f) || (_2440 == 0.0f)) ? 0.0f : _2582), mad(_2581, _2580, _2488), ((_2587 == 0.0f) || (_2593 == 0.0f)) ? 0.0f : _2598));
                        precise float _2622 = _2620 * _2621;
                        float _2626 = ((_2620 == 0.0f) || (_2621 == 0.0f)) ? 0.0f : _2622;
                        float _2631 = ((asuint(_2626) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2626);
                        precise float _2632 = _2236 - _2631;
                        float _2636 = mad(_2572, clamp(mad(abs(_2632), _2466.y, _2466.x), 0.0f, 1.0f), _2469);
                        precise float _2637 = _2636 * _2631;
                        float _2641 = ((_2636 == 0.0f) || (_2631 == 0.0f)) ? 0.0f : _2637;
                        _2648 = asuint(((asuint(_2641) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2641));
                    }
                    uint _2852;
                    if ((0.0f < _2240) ? false : true)
                    {
                        _2852 = _2648;
                    }
                    else
                    {
                        uint _2653 = min((_118 + 2384u), 2147483584u) >> 2u;
                        float4 _2666 = asfloat(uint4(march_k[62], march_k[63], march_k[64], march_k[65]));
                        float _2669 = _2666.z;
                        uint _2674 = min((_118 + 3088u), 2147483584u) >> 2u;
                        float4 _2687 = asfloat(uint4(march_k[66], march_k[67], march_k[68], march_k[69]));
                        float _2688 = _2687.x;
                        float _2689 = _2687.y;
                        float _2690 = _2687.z;
                        float _2691 = _2687.w;
                        uint _2695 = min((_118 + 3104u), 2147483584u) >> 2u;
                        float4 _2708 = asfloat(uint4(march_k[70], march_k[71], march_k[72], march_k[73]));
                        uint _2716 = min((_118 + 3120u), 2147483584u) >> 2u;
                        float4 _2726 = asfloat(uint4(march_k[74], _788, march_k[75], march_k[76]));
                        float _2727 = _2726.x;
                        uint _2733 = min((_118 + 3136u), 2147483584u) >> 2u;
                        float4 _2746 = asfloat(uint4(march_k[77], march_k[78], march_k[79], march_k[80]));
                        float _2747 = _2746.x;
                        float _2748 = _2746.y;
                        float _2749 = _2746.z;
                        float _2750 = _2746.w;
                        uint _2754 = min((_118 + 3152u), 2147483584u) >> 2u;
                        float4 _2767 = asfloat(uint4(march_k[81], march_k[82], march_k[83], march_k[84]));
                        precise float _2772 = _2666.w - _2669;
                        precise float _2773 = _2748 * _2441;
                        precise float _2778 = _2708.y - _2689;
                        float _2780 = clamp(mad(_1713, _2726.w, _2726.z), 0.0f, 1.0f);
                        precise float _2781 = _2708.x - _2688;
                        precise float _2782 = _2747 * _2440;
                        float _2787 = mad(_2767.y, _2445, ((_2748 == 0.0f) || (_2441 == 0.0f)) ? 0.0f : _2773);
                        precise float _2788 = _2749 * _2443;
                        float _2793 = mad(_2778, _2780, _2689);
                        precise float _2794 = _2708.z - _2690;
                        precise float _2797 = _2767.w - _2750;
                        precise float _2798 = _2787 * _2793;
                        precise float _2804 = _2708.w - _2691;
                        precise float _2808 = _2727 * _2240;
                        float _2813 = clamp(((_2727 == 0.0f) || (_2240 == 0.0f)) ? 0.0f : _2808, 0.0f, 1.0f);
                        float _2814 = mad(_2804, _2780, _2691);
                        precise float _2816 = _2814 * _2813;
                        float _2820 = ((_2814 == 0.0f) || (_2813 == 0.0f)) ? 0.0f : _2816;
                        precise float _2821 = mad(_2797, _2240, _2750) + mad(mad(_2767.z, _2447, ((_2749 == 0.0f) || (_2443 == 0.0f)) ? 0.0f : _2788), mad(_2794, _2780, _2690), mad(mad(_2767.x, _2444, ((_2747 == 0.0f) || (_2440 == 0.0f)) ? 0.0f : _2782), mad(_2781, _2780, _2688), ((_2787 == 0.0f) || (_2793 == 0.0f)) ? 0.0f : _2798));
                        precise float _2822 = _2820 * _2821;
                        float _2826 = ((_2820 == 0.0f) || (_2821 == 0.0f)) ? 0.0f : _2822;
                        float _2831 = ((asuint(_2826) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2826);
                        precise float _2832 = _2240 - _2831;
                        float _2836 = mad(_2772, clamp(mad(abs(_2832), _2666.y, _2666.x), 0.0f, 1.0f), _2669);
                        precise float _2837 = _2836 * _2831;
                        float _2841 = ((_2836 == 0.0f) || (_2831 == 0.0f)) ? 0.0f : _2837;
                        uint _2842 = asuint(_2841);
                        _2852 = asuint((((_2648 | _2842) & 2147483647u) == 0u) ? asfloat(_2648 & _2842) : max(asfloat(_2648), _2841));
                    }
                    uint _3054;
                    if ((0.0f < _2244) ? false : true)
                    {
                        _3054 = _2852;
                    }
                    else
                    {
                        uint _2857 = min((_118 + 2384u), 2147483584u) >> 2u;
                        float4 _2870 = asfloat(uint4(march_k[85], march_k[86], march_k[87], march_k[88]));
                        float _2873 = _2870.z;
                        uint _2877 = min((_118 + 3200u), 2147483584u) >> 2u;
                        float4 _2890 = asfloat(uint4(march_k[89], march_k[90], march_k[91], march_k[92]));
                        float _2891 = _2890.x;
                        float _2892 = _2890.y;
                        float _2893 = _2890.z;
                        float _2894 = _2890.w;
                        uint _2898 = min((_118 + 3216u), 2147483584u) >> 2u;
                        float4 _2911 = asfloat(uint4(march_k[93], march_k[94], march_k[95], march_k[96]));
                        uint _2918 = min((_118 + 3232u), 2147483584u) >> 2u;
                        float4 _2928 = asfloat(uint4(march_k[97], _788, march_k[98], march_k[99]));
                        float _2929 = _2928.x;
                        uint _2935 = min((_118 + 3248u), 2147483584u) >> 2u;
                        float4 _2948 = asfloat(uint4(march_k[100], march_k[101], march_k[102], march_k[103]));
                        float _2949 = _2948.x;
                        float _2950 = _2948.y;
                        float _2951 = _2948.z;
                        float _2952 = _2948.w;
                        uint _2956 = min((_118 + 3264u), 2147483584u) >> 2u;
                        float4 _2969 = asfloat(uint4(march_k[104], march_k[105], march_k[106], march_k[107]));
                        precise float _2974 = _2870.w - _2873;
                        precise float _2975 = _2950 * _2441;
                        precise float _2980 = _2911.y - _2892;
                        float _2982 = clamp(mad(_1713, _2928.w, _2928.z), 0.0f, 1.0f);
                        precise float _2983 = _2911.x - _2891;
                        precise float _2984 = _2949 * _2440;
                        float _2989 = mad(_2969.y, _2445, ((_2950 == 0.0f) || (_2441 == 0.0f)) ? 0.0f : _2975);
                        precise float _2990 = _2951 * _2443;
                        float _2995 = mad(_2980, _2982, _2892);
                        precise float _2996 = _2911.z - _2893;
                        precise float _2999 = _2969.w - _2952;
                        precise float _3000 = _2989 * _2995;
                        precise float _3006 = _2911.w - _2894;
                        precise float _3010 = _2929 * _2244;
                        float _3015 = clamp(((_2929 == 0.0f) || (_2244 == 0.0f)) ? 0.0f : _3010, 0.0f, 1.0f);
                        float _3016 = mad(_3006, _2982, _2894);
                        precise float _3018 = _3016 * _3015;
                        float _3022 = ((_3016 == 0.0f) || (_3015 == 0.0f)) ? 0.0f : _3018;
                        precise float _3023 = mad(_2999, _2244, _2952) + mad(mad(_2969.z, _2447, ((_2951 == 0.0f) || (_2443 == 0.0f)) ? 0.0f : _2990), mad(_2996, _2982, _2893), mad(mad(_2969.x, _2444, ((_2949 == 0.0f) || (_2440 == 0.0f)) ? 0.0f : _2984), mad(_2983, _2982, _2891), ((_2989 == 0.0f) || (_2995 == 0.0f)) ? 0.0f : _3000));
                        precise float _3024 = _3022 * _3023;
                        float _3028 = ((_3022 == 0.0f) || (_3023 == 0.0f)) ? 0.0f : _3024;
                        float _3033 = ((asuint(_3028) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3028);
                        precise float _3034 = _2244 - _3033;
                        float _3038 = mad(_2974, clamp(mad(abs(_3034), _2870.y, _2870.x), 0.0f, 1.0f), _2873);
                        precise float _3039 = _3038 * _3033;
                        float _3043 = ((_3038 == 0.0f) || (_3033 == 0.0f)) ? 0.0f : _3039;
                        uint _3044 = asuint(_3043);
                        _3054 = asuint((((_2852 | _3044) & 2147483647u) == 0u) ? asfloat(_2852 & _3044) : max(asfloat(_2852), _3043));
                    }
                    uint _10355;
                    if ((0.0f < _2248) ? false : true)
                    {
                        _10355 = _3054;
                    }
                    else
                    {
                        uint _3059 = min((_118 + 2384u), 2147483584u) >> 2u;
                        float4 _3072 = asfloat(uint4(march_k[108], march_k[109], march_k[110], march_k[111]));
                        float _3075 = _3072.z;
                        uint _3080 = min((_118 + 3312u), 2147483584u) >> 2u;
                        float4 _3093 = asfloat(uint4(march_k[112], march_k[113], march_k[114], march_k[115]));
                        float _3094 = _3093.x;
                        float _3095 = _3093.y;
                        float _3096 = _3093.z;
                        float _3097 = _3093.w;
                        uint _3101 = min((_118 + 3328u), 2147483584u) >> 2u;
                        float4 _3114 = asfloat(uint4(march_k[116], march_k[117], march_k[118], march_k[119]));
                        uint _3122 = min((_118 + 3344u), 2147483584u) >> 2u;
                        float4 _3132 = asfloat(uint4(march_k[120], _788, march_k[121], march_k[122]));
                        float _3133 = _3132.x;
                        uint _3139 = min((_118 + 3360u), 2147483584u) >> 2u;
                        float4 _3152 = asfloat(uint4(march_k[123], march_k[124], march_k[125], march_k[126]));
                        float _3153 = _3152.x;
                        float _3154 = _3152.y;
                        float _3155 = _3152.z;
                        float _3156 = _3152.w;
                        uint _3160 = min((_118 + 3376u), 2147483584u) >> 2u;
                        float4 _3173 = asfloat(uint4(march_k[127], march_k[128], march_k[129], march_k[130]));
                        precise float _3178 = _3072.w - _3075;
                        precise float _3179 = _3154 * _2441;
                        precise float _3184 = _3114.y - _3095;
                        float _3186 = clamp(mad(_1713, _3132.w, _3132.z), 0.0f, 1.0f);
                        precise float _3187 = _3114.x - _3094;
                        precise float _3188 = _3153 * _2440;
                        float _3193 = mad(_3173.y, _2445, ((_3154 == 0.0f) || (_2441 == 0.0f)) ? 0.0f : _3179);
                        precise float _3194 = _3155 * _2443;
                        float _3199 = mad(_3184, _3186, _3095);
                        precise float _3200 = _3114.z - _3096;
                        precise float _3204 = _3193 * _3199;
                        precise float _3209 = _3114.w - _3097;
                        precise float _3210 = _3173.w - _3156;
                        precise float _3212 = _3133 * _2248;
                        float _3217 = clamp(((_3133 == 0.0f) || (_2248 == 0.0f)) ? 0.0f : _3212, 0.0f, 1.0f);
                        float _3219 = mad(_3209, _3186, _3097);
                        precise float _3222 = _3219 * _3217;
                        float _3226 = ((_3219 == 0.0f) || (_3217 == 0.0f)) ? 0.0f : _3222;
                        precise float _3227 = mad(_3210, _2248, _3156) + mad(mad(_3173.z, _2447, ((_3155 == 0.0f) || (_2443 == 0.0f)) ? 0.0f : _3194), mad(_3200, _3186, _3096), mad(mad(_3173.x, _2444, ((_3153 == 0.0f) || (_2440 == 0.0f)) ? 0.0f : _3188), mad(_3187, _3186, _3094), ((_3193 == 0.0f) || (_3199 == 0.0f)) ? 0.0f : _3204));
                        precise float _3228 = _3226 * _3227;
                        float _3232 = ((_3226 == 0.0f) || (_3227 == 0.0f)) ? 0.0f : _3228;
                        float _3237 = ((asuint(_3232) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3232);
                        precise float _3238 = _2248 - _3237;
                        float _3242 = mad(_3178, clamp(mad(abs(_3238), _3072.y, _3072.x), 0.0f, 1.0f), _3075);
                        precise float _3243 = _3242 * _3237;
                        float _3247 = ((_3242 == 0.0f) || (_3237 == 0.0f)) ? 0.0f : _3243;
                        uint _3248 = asuint(_3247);
                        _10355 = asuint((((_3054 | _3248) & 2147483647u) == 0u) ? asfloat(_3054 & _3248) : max(asfloat(_3054), _3247));
                    }
                    _3258 = _10355;
                }
                float _3259 = asfloat(_3258);
                float _3264 = clamp(((_3258 & 2147483647u) == 0u) ? _3259 : max(_3259, _3259), 0.0f, 1.0f);
                uint _3269 = min((_118 + 656u), 2147483584u) >> 2u;
                float3 _3279 = asfloat(uint3(march_k[131], march_k[132], march_k[133]));
                float _3280 = _3279.x;
                float _3281 = _3279.y;
                float _3282 = _3279.z;
                uint _3286 = min((_118 + 848u), 2147483584u) >> 2u;
                float3 _3296 = asfloat(uint3(march_k[134], march_k[135], march_k[136]));
                float _3297 = _3296.x;
                float _3298 = _3296.y;
                float _3299 = _3296.z;
                uint _3303 = min((_118 + 944u), 2147483584u) >> 2u;
                float3 _3313 = asfloat(uint3(march_k[137], march_k[138], march_k[139]));
                float _3314 = _3313.x;
                float _3315 = _3313.y;
                float _3316 = _3313.z;
                uint _3320 = min((_118 + 1952u), 2147483584u) >> 2u;
                float3 _3330 = asfloat(uint3(march_k[140], march_k[141], march_k[142]));
                precise float _3334 = _3297 * _3264;
                bool _3336 = _3264 == 0.0f;
                float _3338 = ((_3297 == 0.0f) || _3336) ? 0.0f : _3334;
                uint _3339 = asuint(_3338);
                precise float _3340 = _3298 * _3264;
                float _3343 = ((_3298 == 0.0f) || _3336) ? 0.0f : _3340;
                uint _3344 = asuint(_3343);
                precise float _3345 = _3299 * _3264;
                float _3348 = ((_3299 == 0.0f) || _3336) ? 0.0f : _3345;
                uint _3349 = asuint(_3348);
                float _3362 = (((_3339 | _3344) & 2147483647u) == 0u) ? asfloat(_3339 & _3344) : max(_3338, _3343);
                uint _3364 = asuint(_3362);
                float _3370 = (((_3364 | _3349) & 2147483647u) == 0u) ? asfloat(_3364 & _3349) : max(_3362, _3348);
                precise float _3371 = _3315 * _3370;
                bool _3373 = _3370 == 0.0f;
                float _3375 = ((_3315 == 0.0f) || _3373) ? 0.0f : _3371;
                precise float _3376 = _3314 * _3370;
                float _3379 = ((_3314 == 0.0f) || _3373) ? 0.0f : _3376;
                precise float _3380 = _3316 * _3370;
                float _3383 = ((_3316 == 0.0f) || _3373) ? 0.0f : _3380;
                precise float _3384 = _3280 * _3370;
                precise float _3389 = _3281 * _3370;
                precise float _3394 = _3375 * _3375;
                precise float _3395 = _3282 * _3370;
                precise float _3400 = _3370 + _2149;
                float _3404 = sqrt(mad(_3383, _3383, mad(_3379, _3379, _3394)));
                precise float _3406 = (-0.0f) - _3330.x;
                precise float _3407 = _3404 * _3406;
                bool _3408 = _3404 == 0.0f;
                precise float _3413 = (-0.0f) - _3330.y;
                precise float _3414 = _3404 * _3413;
                precise float _3419 = (-0.0f) - _3330.z;
                precise float _3420 = _3404 * _3419;
                _3425 = asuint(mad(_3315, _3264, _2124));
                _3426 = asuint(mad(_3314, _3264, _2119));
                _3427 = asuint(mad(_3316, _3264, _2129));
                _3428 = asuint((_3408 || (_3419 == 0.0f)) ? 0.0f : _3420);
                _3429 = asuint(_3404);
                _3430 = asuint((_3408 || (_3413 == 0.0f)) ? 0.0f : _3414);
                _3431 = asuint((_3408 || (_3406 == 0.0f)) ? 0.0f : _3407);
                _3432 = _3349;
                _3433 = _3344;
                _3434 = _3339;
                _3435 = asuint(_3400);
                _3436 = asuint(((_3282 == 0.0f) || _3373) ? 0.0f : _3395);
                _3437 = asuint(((_3280 == 0.0f) || _3373) ? 0.0f : _3384);
                _3438 = asuint(((_3281 == 0.0f) || _3373) ? 0.0f : _3389);
                _3439 = asuint(_3264);
            }
            uint _3440 = 1756u + _266;
            uint _3770;
            uint _3771;
            uint _3772;
            uint _3773;
            uint _3774;
            uint _3775;
            uint _3776;
            uint _3777;
            uint _3778;
            uint _3779;
            uint _3780;
            uint _3781;
            uint _3782;
            if (asfloat(march_k[143]) > _1684)
            {
                float4 _3457 = asfloat(uint4(_788, _788, _788, march_k[144]));
                float _3458 = _3457.w;
                uint _3461 = min((_118 + 2624u), 2147483584u) >> 2u;
                float2 _3468 = asfloat(uint2(march_k[145], march_k[146]));
                float _3472 = clamp(mad(_1681, _3468.x, _3468.y), 0.0f, 1.0f);
                precise float _3473 = _3458 * _3472;
                float _3477 = ((_3458 == 0.0f) || (_3472 == 0.0f)) ? 0.0f : _3473;
                uint _3539;
                uint _3540;
                if (0.0f < _3477)
                {
                    uint _3482 = min((_118 + 2032u), 2147483584u) >> 2u;
                    float3 _3492 = asfloat(uint3(march_k[147], march_k[148], march_k[149]));
                    float3 _3504 = asfloat(uint3(_788, _788, march_k[150]));
                    float _3505 = _3504.z;
                    float4 _3522 = heap_tex3d(min((asuint(asfloat(march_k[25]))), NULL_SLOT)).SampleLevel(samp3, float3(mad(_3505, _1683, _3492.x), mad(_3505, _1682, _3492.y), mad(_3505, _1684, _3492.z)), 0.0f);
                    precise float _3526 = (-0.5f) + _3522.x;
                    precise float _3527 = (-0.5f) + _3522.y;
                    precise float _3528 = _3526 * _3477;
                    bool _3530 = _3477 == 0.0f;
                    precise float _3534 = _3527 * _3477;
                    _3539 = asuint(((_3526 == 0.0f) || _3530) ? 0.0f : _3528);
                    _3540 = asuint(((_3527 == 0.0f) || _3530) ? 0.0f : _3534);
                }
                else
                {
                    _3539 = 0u;
                    _3540 = 0u;
                }
                float _3541 = asfloat(_3539);
                precise float _3542 = _3541 + _1683;
                precise float _3544 = asfloat(_3540) + _1682;
                precise float _3545 = _3541 + _1684;
                uint _3549 = min((_118 + 528u), 2147483584u) >> 2u;
                float2 _3556 = asfloat(uint2(march_k[151], march_k[152]));
                uint _3562 = min((_118 + 544u), 2147483584u) >> 2u;
                float2 _3569 = asfloat(uint2(march_k[153], march_k[154]));
                uint _3589 = 56u + _196;
                precise float _3597 = 1.0f - _3569.y;
                precise float _3599 = 1.0000000116860974230803549289703e-07f + asfloat(uint4(_788, _788, _788, march_k[155])).w;
                precise float _3601 = (-0.0f) - _3556.y;
                precise float _3603 = 1.0f / _3599;
                float4 _3618 = heap_tex2d(min((asuint(asfloat(march_k[156]))), NULL_SLOT)).SampleLevel(samp5, float2(mad(_3556.x, _3542, _3569.x), mad(_3544, _3601, _3597)), 0.0f);
                float _3621 = _3618.y;
                float _3622 = _3618.z;
                precise float _3625 = _3621 - asfloat(march_k[157]);
                precise float _3626 = _3618.x - _3545;
                precise float _3628 = _3626 * _3603;
                float _3633 = clamp(((_3626 == 0.0f) || (_3603 == 0.0f)) ? 0.0f : _3628, 0.0f, 1.0f);
                uint _3636 = (_1684 < _3625) ? 0u : 1065353216u;
                precise float _3638 = _3633 * _3622;
                float _3642 = ((_3633 == 0.0f) || (_3622 == 0.0f)) ? 0.0f : _3638;
                uint _3643 = (asfloat(march_k[158]) < _1651) ? (((_3545 < _3621) && (0.0f < _3621)) ? 1065353216u : 0u) : _1634;
                uint _10341;
                uint _10342;
                uint _10343;
                uint _10344;
                uint _10345;
                uint _10346;
                uint _10347;
                uint _10348;
                uint _10349;
                uint _10350;
                uint _10351;
                uint _10352;
                uint _10353;
                uint _10354;
                if (0.0f < _3642)
                {
                    uint _3648 = min((_118 + 624u), 2147483584u) >> 2u;
                    float3 _3658 = asfloat(uint3(march_k[159], march_k[160], march_k[161]));
                    uint _3665 = min((_118 + 720u), 2147483584u) >> 2u;
                    float2 _3672 = asfloat(uint2(march_k[162], march_k[163]));
                    float _3673 = _3672.x;
                    float _3674 = _3672.y;
                    uint _3678 = min((_118 + 816u), 2147483584u) >> 2u;
                    float3 _3688 = asfloat(uint3(march_k[164], march_k[165], march_k[166]));
                    float _3689 = _3688.x;
                    float _3690 = _3688.y;
                    float _3691 = _3688.z;
                    uint _3695 = min((_118 + 912u), 2147483584u) >> 2u;
                    float3 _3705 = asfloat(uint3(march_k[167], march_k[168], march_k[169]));
                    precise float _3709 = _3689 * _3642;
                    bool _3711 = _3642 == 0.0f;
                    float _3713 = ((_3689 == 0.0f) || _3711) ? 0.0f : _3709;
                    uint _3714 = asuint(_3713);
                    precise float _3715 = _3690 * _3642;
                    float _3718 = ((_3690 == 0.0f) || _3711) ? 0.0f : _3715;
                    uint _3719 = asuint(_3718);
                    precise float _3720 = _3691 * _3642;
                    float _3723 = ((_3691 == 0.0f) || _3711) ? 0.0f : _3720;
                    uint _3724 = asuint(_3723);
                    float _3740 = (((_3714 | _3719) & 2147483647u) == 0u) ? asfloat(_3714 & _3719) : max(_3713, _3718);
                    uint _3742 = asuint(_3740);
                    float _3748 = (((_3742 | _3724) & 2147483647u) == 0u) ? asfloat(_3742 & _3724) : max(_3740, _3723);
                    precise float _3759 = _3673 * _3748;
                    bool _3761 = _3748 == 0.0f;
                    precise float _3765 = _3674 * _3748;
                    _10341 = _3643;
                    _10342 = asuint(mad(_3705.y, _3642, asfloat(_3425)));
                    _10343 = asuint(mad(_3705.x, _3642, asfloat(_3426)));
                    _10344 = asuint(mad(_3705.z, _3642, asfloat(_3427)));
                    _10345 = _3724;
                    _10346 = _3636;
                    _10347 = _3719;
                    _10348 = _3714;
                    _10349 = asuint(((_3674 == 0.0f) || _3761) ? 0.0f : _3765);
                    _10350 = asuint(((_3673 == 0.0f) || _3761) ? 0.0f : _3759);
                    _10351 = asuint(_3748);
                    _10352 = asuint(mad(_3658.z, _3748, asfloat(_3436)));
                    _10353 = asuint(mad(_3658.x, _3748, asfloat(_3437)));
                    _10354 = asuint(mad(_3658.y, _3748, asfloat(_3438)));
                }
                else
                {
                    _10341 = _3643;
                    _10342 = _3425;
                    _10343 = _3426;
                    _10344 = _3427;
                    _10345 = 0u;
                    _10346 = _3636;
                    _10347 = 0u;
                    _10348 = 0u;
                    _10349 = 0u;
                    _10350 = 0u;
                    _10351 = 0u;
                    _10352 = _3436;
                    _10353 = _3437;
                    _10354 = _3438;
                }
                _1635 = _10341;
                _3770 = _10342;
                _3771 = _10343;
                _3772 = _10344;
                _3773 = _10345;
                _3774 = _10346;
                _3775 = _10347;
                _3776 = _10348;
                _3777 = _10349;
                _3778 = _10350;
                _3779 = _10351;
                _3780 = _10352;
                _3781 = _10353;
                _3782 = _10354;
            }
            else
            {
                _1635 = _1634;
                _3770 = _3425;
                _3771 = _3426;
                _3772 = _3427;
                _3773 = 0u;
                _3774 = 1065353216u;
                _3775 = 0u;
                _3776 = 0u;
                _3777 = 0u;
                _3778 = 0u;
                _3779 = 0u;
                _3780 = _3436;
                _3781 = _3437;
                _3782 = _3438;
            }
            float _3783 = asfloat(_3779);
            precise float _3785 = _3783 + asfloat(_3435);
            float _3786 = mad(_2075.y, _3783, ((_2076 == 0.0f) || (_2149 == 0.0f)) ? 0.0f : _2159);
            uint _3790 = min((_118 + 496u), 2147483584u) >> 2u;
            float4 _3803 = asfloat(uint4(march_k[170], march_k[171], march_k[172], march_k[173]));
            float _3808 = _3803.w;
            uint _3811 = min((_118 + 512u), 2147483584u) >> 2u;
            float4 _3824 = asfloat(uint4(march_k[174], march_k[175], march_k[176], march_k[177]));
            float _3825 = _3824.x;
            float _3826 = _3824.y;
            float _3827 = _3824.z;
            float _3828 = _3824.w;
            precise float _3829 = _3828 * _3783;
            float _3833 = ((_3828 == 0.0f) || (_3783 == 0.0f)) ? 0.0f : _3829;
            bool _3834 = 0.0f < _3785;
            precise float _3835 = 1.0f / _3785;
            float _3836 = _3834 ? _3835 : _3783;
            precise float _3837 = _3836 * _3786;
            bool _3838 = _3836 == 0.0f;
            float _3842 = _3834 ? ((_3838 || (_3786 == 0.0f)) ? 0.0f : _3837) : _3786;
            precise float _3843 = _3836 * _3785;
            float _3847 = _3834 ? ((_3838 || (_3785 == 0.0f)) ? 0.0f : _3843) : 1.0f;
            uint _3848 = asuint(_3847);
            precise float _3849 = _3836 * _3833;
            float _3853 = _3834 ? ((_3838 || (_3833 == 0.0f)) ? 0.0f : _3849) : _3833;
            float _3854 = asfloat(_3778);
            precise float _3855 = _3836 * _3854;
            float _3859 = _3834 ? ((_3838 || (_3854 == 0.0f)) ? 0.0f : _3855) : _3854;
            float _3860 = asfloat(_3777);
            precise float _3861 = _3836 * _3860;
            float _3865 = _3834 ? ((_3838 || (_3860 == 0.0f)) ? 0.0f : _3861) : _3860;
            float _3866 = asfloat(_3781);
            precise float _3867 = _3836 * _3866;
            float _3871 = _3834 ? ((_3838 || (_3866 == 0.0f)) ? 0.0f : _3867) : _3866;
            float _3872 = asfloat(_3782);
            precise float _3873 = _3836 * _3872;
            float _3877 = _3834 ? ((_3838 || (_3872 == 0.0f)) ? 0.0f : _3873) : _3872;
            float _3878 = asfloat(_3780);
            precise float _3879 = _3836 * _3878;
            float _3883 = _3834 ? ((_3838 || (_3878 == 0.0f)) ? 0.0f : _3879) : _3878;
            float _3885 = clamp(mad(_3803.x, _1651, _3803.y), 0.0f, 1.0f);
            uint _4152;
            uint _4153;
            uint _4154;
            uint _4155;
            uint _4156;
            if (1.0f > _3885)
            {
                uint _10335;
                uint _10336;
                uint _10337;
                uint _10338;
                uint _10339;
                uint _10340;
                if (((0.0f < _3865) || (0.0f > _3865)) ? (!((0.0f < _3859) || (0.0f > _3859))) : true)
                {
                    _10335 = _3770;
                    _10336 = _3771;
                    _10337 = _3772;
                    _10338 = _3773;
                    _10339 = _3775;
                    _10340 = _3776;
                }
                else
                {
                    precise float _3895 = 1.0f / _3865;
                    uint _3899 = min((_118 + 480u), 2147483584u) >> 2u;
                    float4 _3907 = asfloat(uint4(_788, _788, march_k[178], march_k[179]));
                    float _3908 = _3907.z;
                    float _3909 = _3907.w;
                    precise float _3910 = _3908 * _1683;
                    bool _3911 = _3908 == 0.0f;
                    float _3913 = (_3911 || _1693) ? 0.0f : _3910;
                    uint _3914 = asuint(_3803.z) * 3u;
                    precise float _3915 = _3908 * _1682;
                    float _3917 = (_3911 || _1689) ? 0.0f : _3915;
                    precise float _3919 = _3909 * _1684;
                    float _3923 = ((_3909 == 0.0f) || (_1684 == 0.0f)) ? 0.0f : _3919;
                    precise float _3932 = _3825 * _3853;
                    bool _3934 = _3853 == 0.0f;
                    float _3936 = ((_3825 == 0.0f) || _3934) ? 0.0f : _3932;
                    uint _3938 = ((uint((uint64_t(_3914) | (uint64_t(uint(int(_3914) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _3943 = _3914 + 1u;
                    precise float _3944 = _3808 + (-1.0f);
                    precise float _3946 = _3826 * _3853;
                    float _3949 = ((_3826 == 0.0f) || _3934) ? 0.0f : _3946;
                    precise float _3956 = _3827 * _3853;
                    float _3959 = ((_3827 == 0.0f) || _3934) ? 0.0f : _3956;
                    precise float _3961 = _3944 * _3936;
                    bool _3962 = _3944 == 0.0f;
                    bool _3963 = _3936 == 0.0f;
                    uint _3967 = ((uint((uint64_t(_3943) | (uint64_t(uint(int(_3943) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _3972 = _3914 + 2u;
                    precise float _3973 = _3944 * _3949;
                    bool _3974 = _3949 == 0.0f;
                    precise float _3978 = (-0.0f) - ((_3962 || _3963) ? 0.0f : _3961);
                    precise float _3986 = _3944 * _3959;
                    bool _3987 = _3959 == 0.0f;
                    precise float _3991 = _3808 * _3936;
                    bool _3992 = _3808 == 0.0f;
                    uint _3996 = ((uint((uint64_t(_3972) | (uint64_t(uint(int(_3972) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _4001 = _3914 + 3u;
                    precise float _4002 = _3808 * _3949;
                    precise float _4006 = _3808 * _3959;
                    precise float _4015 = (-0.0f) - ((_3992 || _3963) ? 0.0f : _3991);
                    precise float _4018 = (-0.0f) - ((_3962 || _3974) ? 0.0f : _3973);
                    uint _4021 = ((uint((uint64_t(_4001) | (uint64_t(uint(int(_4001) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _4026 = _3914 + 4u;
                    precise float _4027 = (-0.0f) - ((_3992 || _3974) ? 0.0f : _4002);
                    precise float _4030 = (-0.0f) - ((_3962 || _3987) ? 0.0f : _3986);
                    precise float _4038 = (-0.0f) - ((_3992 || _3987) ? 0.0f : _4006);
                    uint _4041 = _3914 + 5u;
                    uint _4043 = ((uint((uint64_t(_4026) | (uint64_t(uint(int(_4026) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _4063 = ((uint((uint64_t(_4041) | (uint64_t(uint(int(_4041) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _4083 = asuint(asfloat(march_k[180]));
                    float4 _4088 = heap_tex3d(min((_4083), NULL_SLOT)).SampleLevel(samp4, float3(mad(asfloat(_74[(_3938 > 69u) ? 69u : _3938]), _3853, mad(_3913, 4.0f, _4015)), mad(asfloat(_74[(_3967 > 69u) ? 69u : _3967]), _3853, mad(_3917, 4.0f, _4027)), mad(asfloat(_74[(_3996 > 69u) ? 69u : _3996]), _3853, mad(_3923, 4.0f, _4038))), 0.0f);
                    float _4090 = _4088.x;
                    precise float _4094 = heap_tex3d(min((_4083), NULL_SLOT)).SampleLevel(samp4, float3(mad(asfloat(_74[(_4021 > 69u) ? 69u : _4021]), _3853, mad(_3913, 4.0f, _3978)), mad(asfloat(_74[(_4043 > 69u) ? 69u : _4043]), _3853, mad(_3917, 4.0f, _4018)), mad(asfloat(_74[(_4063 > 69u) ? 69u : _4063]), _3853, mad(_3923, 4.0f, _4030))), 0.0f).x - _4090;
                    precise float _4095 = _4090 - _3859;
                    float _4096 = mad(_3808, _4094, _4095);
                    precise float _4097 = _4096 * _3895;
                    float _4102 = clamp(((_4096 == 0.0f) || (_3895 == 0.0f)) ? 0.0f : _4097, 0.0f, 1.0f);
                    precise float _4103 = _4102 * _4102;
                    precise float _4104 = (-2.0f) * _4102;
                    precise float _4105 = _4104 + 3.0f;
                    precise float _4107 = _4103 * _4105;
                    precise float _4112 = (-0.0f) - _4103;
                    float _4114 = mad(mad(_4112, _4105, 1.0f), _3885, ((_4103 == 0.0f) || (_4105 == 0.0f)) ? 0.0f : _4107);
                    float _4115 = asfloat(_3776);
                    precise float _4116 = _4114 * _4115;
                    bool _4117 = _4114 == 0.0f;
                    float _4122 = asfloat(_3775);
                    precise float _4123 = _4114 * _4122;
                    float _4128 = asfloat(_3773);
                    precise float _4129 = _4114 * _4128;
                    float _4134 = asfloat(_3771);
                    precise float _4135 = _4114 * _4134;
                    float _4140 = asfloat(_3770);
                    precise float _4141 = _4114 * _4140;
                    float _4146 = asfloat(_3772);
                    precise float _4147 = _4114 * _4146;
                    _10335 = asuint((_4117 || (_4140 == 0.0f)) ? 0.0f : _4141);
                    _10336 = asuint((_4117 || (_4134 == 0.0f)) ? 0.0f : _4135);
                    _10337 = asuint((_4117 || (_4146 == 0.0f)) ? 0.0f : _4147);
                    _10338 = asuint((_4117 || (_4128 == 0.0f)) ? 0.0f : _4129);
                    _10339 = asuint((_4117 || (_4122 == 0.0f)) ? 0.0f : _4123);
                    _10340 = asuint((_4117 || (_4115 == 0.0f)) ? 0.0f : _4116);
                }
                _4152 = _10335;
                _4153 = _10336;
                _4154 = _10337;
                _4155 = _10338;
                _4156 = _10339;
                _1648 = _10340;
            }
            else
            {
                _4152 = _3770;
                _4153 = _3771;
                _4154 = _3772;
                _4155 = _3773;
                _4156 = _3775;
                _1648 = _3776;
            }
            precise float _4157 = _703 + _1683;
            precise float _4158 = _704 + _1682;
            precise float _4159 = _705 + _1684;
            uint _4169 = asuint(asfloat(march_k[181]));
            bool _4171 = (_4169 >> 31u) != 0u;
            uint _4172 = min(_4171 ? HEAP_VIEW_SLOT : _4169, NULL_SLOT);
            uint _4174 = _4171 ? (_4169 << 4u) : 0u;
            uint _4179 = min((_4174 + 528u), 2147483584u) >> 2u;
            float4 _4192 = asfloat(uint4(march_k[182], march_k[183], march_k[184], march_k[185]));
            float _4193 = _4192.x;
            uint _4199 = min((_4174 + 544u), 2147483584u) >> 2u;
            float4 _4212 = asfloat(uint4(march_k[186], march_k[187], march_k[188], march_k[189]));
            float _4213 = _4212.x;
            uint _4220 = min((_4174 + 560u), 2147483584u) >> 2u;
            float4 _4233 = asfloat(uint4(march_k[190], march_k[191], march_k[192], march_k[193]));
            float _4234 = _4233.x;
            precise float _4238 = _4193 * _4157;
            bool _4240 = _4157 == 0.0f;
            precise float _4243 = _4213 * _4157;
            precise float _4247 = _4234 * _4157;
            precise float _4257 = _4192.w + mad(_4192.z, _4159, mad(_4192.y, _4158, ((_4193 == 0.0f) || _4240) ? 0.0f : _4238));
            precise float _4258 = _4212.w + mad(_4212.z, _4159, mad(_4212.y, _4158, ((_4213 == 0.0f) || _4240) ? 0.0f : _4243));
            precise float _4259 = _4233.w + mad(_4233.z, _4159, mad(_4233.y, _4158, ((_4234 == 0.0f) || _4240) ? 0.0f : _4247));
            float _4260 = mad(_4257, 2.0f, -1.0f);
            float _4262 = mad(_4258, 2.0f, -1.0f);
            uint _4268 = 2147483647u & asuint(_4262);
            uint _4269 = 2147483647u & asuint(_4260);
            uint _4308;
            uint _4309;
            uint _4310;
            uint _4311;
            if ((abs(_4262) > 1.0f) || (abs(_4260) > 1.0f))
            {
                _4308 = 1065353216u;
                _4309 = 0u;
                _4310 = 0u;
                _4311 = 0u;
            }
            else
            {
                float4 _4283 = heap_tex2d(min((asuint(asfloat(march_k[194]))), NULL_SLOT)).SampleLevel(samp0, float2(_4257, _4258), 1.0f);
                precise float _4300 = (-0.89999997615814208984375f) + ((((_4269 | _4268) & 2147483647u) == 0u) ? asfloat(_4269 & _4268) : max(asfloat(_4269), asfloat(_4268)));
                precise float _4302 = 10.0f * _4300;
                _4308 = asuint(clamp((_4300 == 0.0f) ? 0.0f : _4302, 0.0f, 1.0f));
                _4309 = asuint(_4283.x);
                _4310 = asuint(_4283.y);
                _4311 = asuint(_4283.z);
            }
            precise float _4314 = (-0.0f) - asfloat(_4309);
            float _4315 = mad(asfloat(_4310), _4259, _4314);
            float _4320 = ((asuint(_4315) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4315);
            uint _4324 = _4311 | asuint(_4320);
            float _4328 = ((_4324 & 2147483647u) == 0u) ? asfloat(_4324) : min(asfloat(_4311), _4320);
            precise float _4329 = (-1.44269502162933349609375f) * _4328;
            uint _4335 = min((_118 + 1088u), 2147483584u) >> 2u;
            float3 _4343 = asfloat(uint3(_788, march_k[195], march_k[196]));
            uint _4349 = min((_118 + 2960u), 2147483584u) >> 2u;
            float4 _4357 = asfloat(uint4(_788, _788, march_k[197], march_k[198]));
            precise float _4371 = _4343.y + exp2((_4328 == 0.0f) ? 0.0f : _4329);
            float _4374 = clamp(mad(_1651, _4357.z, _4357.w), 0.0f, 1.0f);
            bool _4375 = asuint(asfloat(uint4(_788, _788, _788, march_k[199])).w) == 0u;
            float _4380 = clamp(((asuint(_4371) & 2147483647u) == 0u) ? _4371 : max(_4371, _4371), 0.0f, 1.0f);
            precise float _4381 = 1.0f - _4371;
            float _4382 = clamp(_4381, 0.0f, 1.0f);
            precise float _4383 = _4374 * _3847;
            bool _4385 = _3847 == 0.0f;
            float _4387 = ((_4374 == 0.0f) || _4385) ? 0.0f : _4383;
            uint _4388 = asuint(_4387);
            precise float _4389 = _4343.z - _4380;
            float _4390 = asfloat(_4308);
            precise float _4391 = _4382 * _4390;
            float _4396 = mad(_4389, _4390, _4380);
            uint _5907;
            uint _5908;
            uint _5909;
            uint _5910;
            uint _5911;
            uint _5912;
            if (_4375)
            {
                _5907 = 1065353216u;
                _5908 = 1065353216u;
                _5909 = 1065353216u;
                _5910 = _4388;
                _5911 = _4388;
                _5912 = _4388;
            }
            else
            {
                uint _10304;
                uint _10307;
                uint _10310;
                uint _10313;
                uint _10316;
                uint _10319;
                if (_1312 > _1674)
                {
                    precise float _4398 = (-16.0f) + _1651;
                    precise float _4400 = 0.071428574621677398681640625f * _4398;
                    uint _4412 = asuint(asfloat(march_k[200]));
                    bool _4414 = (_4412 >> 31u) != 0u;
                    uint _4415 = min(_4414 ? HEAP_VIEW_SLOT : _4412, NULL_SLOT);
                    uint _4427 = _4414 ? (_4412 << 4u) : asuint(asfloat(march_k[201]));
                    uint _4428 = 272u + _4427;
                    uint _4437 = 276u + _4427;
                    uint _4446 = 280u + _4427;
                    uint _4465 = asuint(asfloat(uint2(_788, march_k[202])).y);
                    float3 _4474 = asfloat(uint3(_788, _788, march_k[203]));
                    float _4475 = _4474.z;
                    precise float _4476 = (-0.0f) - asfloat(march_k[204]);
                    precise float _4477 = _1214 * _4476;
                    bool _4481 = _4465 != 0u;
                    precise float _4482 = _4475 + _4475;
                    precise float _4483 = (-0.0f) - asfloat(march_k[205]);
                    precise float _4486 = 0.5f - _4482;
                    precise float _4487 = (-0.0f) - asfloat(march_k[206]);
                    float _4488 = mad(_1222, _4487, mad(_1218, _4483, (_1339 || (_4476 == 0.0f)) ? 0.0f : _4477));
                    uint _4490 = min(_4174, 2147483584u) >> 2u;
                    float3 _4500 = asfloat(uint3(march_k[207], march_k[208], march_k[209]));
                    float _4501 = _4500.x;
                    float _4502 = _4500.y;
                    float _4503 = _4500.z;
                    uint _4506 = min((_4174 + 16u), 2147483584u) >> 2u;
                    float3 _4516 = asfloat(uint3(march_k[210], march_k[211], march_k[212]));
                    float _4517 = _4516.x;
                    float _4518 = _4516.y;
                    float _4519 = _4516.z;
                    uint _4522 = min((_4174 + 32u), 2147483584u) >> 2u;
                    float3 _4532 = asfloat(uint3(march_k[213], march_k[214], march_k[215]));
                    float _4533 = _4532.x;
                    float _4534 = _4532.y;
                    float _4535 = _4532.z;
                    precise float _4536 = _4488 * _4488;
                    precise float _4542 = _1326 + (-2.0f);
                    precise float _4543 = (-0.0f) - mad(mad(_4536, -0.698131024837493896484375f, -0.872663974761962890625f), _4488, 1.57079637050628662109375f);
                    precise float _4544 = 0.3183098733425140380859375f * _4543;
                    precise float _4548 = ((_4543 == 0.0f) ? 0.0f : _4544) + 1.0f;
                    float _4549 = clamp(_4548, 0.0f, 1.0f);
                    precise float _4550 = _4501 * _4157;
                    bool _4551 = _4501 == 0.0f;
                    precise float _4554 = _4502 * _4157;
                    bool _4555 = _4502 == 0.0f;
                    precise float _4558 = _4503 * _4157;
                    bool _4559 = _4503 == 0.0f;
                    uint _4569 = min((_4174 + 144u), 2147483584u) >> 2u;
                    float3 _4579 = asfloat(uint3(march_k[216], march_k[217], march_k[218]));
                    float _4580 = _4579.x;
                    float _4581 = _4579.y;
                    float _4582 = _4579.z;
                    uint _4585 = min((_4174 + 160u), 2147483584u) >> 2u;
                    float3 _4595 = asfloat(uint3(march_k[219], march_k[220], march_k[221]));
                    float _4596 = _4595.x;
                    float _4597 = _4595.y;
                    float _4598 = _4595.z;
                    uint _4601 = min((_4174 + 176u), 2147483584u) >> 2u;
                    float3 _4611 = asfloat(uint3(march_k[222], march_k[223], march_k[224]));
                    float _4612 = _4611.x;
                    float _4613 = _4611.y;
                    float _4614 = _4611.z;
                    uint _4617 = min((_4174 + 192u), 2147483584u) >> 2u;
                    float3 _4627 = asfloat(uint3(march_k[225], march_k[226], march_k[227]));
                    float _4628 = _4627.x;
                    float _4629 = _4627.y;
                    float _4630 = _4627.z;
                    uint _4634 = min((_4174 + 208u), 2147483584u) >> 2u;
                    float3 _4644 = asfloat(uint3(march_k[228], march_k[229], march_k[230]));
                    float _4645 = _4644.x;
                    uint _4646 = asuint(_4645);
                    float _4647 = _4644.y;
                    uint _4648 = asuint(_4647);
                    float _4649 = _4644.z;
                    uint _4650 = asuint(_4649);
                    uint _4653 = min((_4174 + 224u), 2147483584u) >> 2u;
                    float3 _4663 = asfloat(uint3(march_k[231], march_k[232], march_k[233]));
                    float _4664 = _4663.x;
                    float _4665 = _4663.y;
                    float _4666 = _4663.z;
                    uint _4670 = min((_4174 + 240u), 2147483584u) >> 2u;
                    float3 _4680 = asfloat(uint3(march_k[234], march_k[235], march_k[236]));
                    float _4681 = _4680.x;
                    float _4682 = _4680.y;
                    float _4683 = _4680.z;
                    uint _4686 = min((_4174 + 256u), 2147483584u) >> 2u;
                    float3 _4696 = asfloat(uint3(march_k[237], march_k[238], march_k[239]));
                    float _4697 = _4696.x;
                    float _4698 = _4696.y;
                    float _4699 = _4696.z;
                    precise float _4700 = (-0.0f) - _4549;
                    float _4702 = mad(_4533, _4159, mad(_4517, _4158, (_4551 || _4240) ? 0.0f : _4550));
                    float _4703 = mad(_4534, _4159, mad(_4518, _4158, (_4555 || _4240) ? 0.0f : _4554));
                    float _4704 = mad(_4535, _4159, mad(_4519, _4158, (_4559 || _4240) ? 0.0f : _4558));
                    float _4706 = round(mad(mad(_4700, _4542, -1.0f), clamp((_4398 == 0.0f) ? 0.0f : _4400, 0.0f, 1.0f), mad(_4549, _4542, 2.0f)));
                    uint _4707 = asuint(_4706);
                    float _4714 = (((1065353216u | _4707) & 2147483647u) == 0u) ? asfloat(1065353216u & _4707) : max(1.0f, _4706);
                    float _4716 = mad(_4580, _4702, _4645);
                    float _4718 = mad(_4581, _4703, _4647);
                    float _4720 = mad(_4582, _4704, _4649);
                    float _4722 = abs(_4716);
                    float _4723 = abs(_4718);
                    uint _4725 = asuint(_4722);
                    uint _4726 = asuint(_4723);
                    float _4732 = (((_4725 | _4726) & 2147483647u) == 0u) ? asfloat(_4725 & _4726) : max(_4722, _4723);
                    uint _4733 = asuint(_4732);
                    uint _4756;
                    if (_4465 == 0u)
                    {
                        _4756 = _4733;
                    }
                    else
                    {
                        precise float _4734 = (-0.5f) + _4720;
                        precise float _4736 = (-0.4000000059604644775390625f) + abs(_4734);
                        float _4742 = ((asuint(_4736) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4736);
                        precise float _4743 = 5.000000476837158203125f * _4742;
                        float _4746 = (_4742 == 0.0f) ? 0.0f : _4743;
                        uint _4747 = asuint(_4746);
                        _4756 = asuint((((_4747 | _4733) & 2147483647u) == 0u) ? asfloat(_4747 & _4733) : max(_4746, _4732));
                    }
                    uint _4771;
                    if (_4486 > asfloat(_4756))
                    {
                        uint _4759 = 1324u + _266;
                        _4771 = (asuint(asfloat(march_k[240])) == 1065353216u) ? 9u : 8u;
                    }
                    else
                    {
                        _4771 = 8u;
                    }
                    float _4772 = mad(_4596, _4702, _4664);
                    float _4774 = mad(_4597, _4703, _4665);
                    float _4776 = mad(_4598, _4704, _4666);
                    float _4778 = abs(_4772);
                    float _4779 = abs(_4774);
                    uint _4781 = asuint(_4778);
                    uint _4782 = asuint(_4779);
                    float _4788 = (((_4781 | _4782) & 2147483647u) == 0u) ? asfloat(_4781 & _4782) : max(_4778, _4779);
                    uint _4789 = asuint(_4788);
                    uint _4810;
                    if (_4481)
                    {
                        precise float _4790 = (-0.5f) + _4776;
                        precise float _4792 = (-0.4000000059604644775390625f) + abs(_4790);
                        float _4797 = ((asuint(_4792) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4792);
                        precise float _4798 = 5.000000476837158203125f * _4797;
                        float _4800 = (_4797 == 0.0f) ? 0.0f : _4798;
                        uint _4801 = asuint(_4800);
                        _4810 = asuint((((_4801 | _4789) & 2147483647u) == 0u) ? asfloat(_4801 & _4789) : max(_4800, _4788));
                    }
                    else
                    {
                        _4810 = _4789;
                    }
                    uint _4814 = (_4486 > asfloat(_4810)) ? (2u | _4771) : _4771;
                    float _4815 = mad(_4612, _4702, _4681);
                    float _4817 = mad(_4613, _4703, _4682);
                    float _4819 = mad(_4614, _4704, _4683);
                    float _4821 = abs(_4815);
                    float _4822 = abs(_4817);
                    uint _4824 = asuint(_4821);
                    uint _4825 = asuint(_4822);
                    float _4831 = (((_4824 | _4825) & 2147483647u) == 0u) ? asfloat(_4824 & _4825) : max(_4821, _4822);
                    uint _4832 = asuint(_4831);
                    uint _4853;
                    if (_4481)
                    {
                        precise float _4833 = (-0.5f) + _4819;
                        precise float _4835 = (-0.4000000059604644775390625f) + abs(_4833);
                        float _4840 = ((asuint(_4835) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4835);
                        precise float _4841 = 5.000000476837158203125f * _4840;
                        float _4843 = (_4840 == 0.0f) ? 0.0f : _4841;
                        uint _4844 = asuint(_4843);
                        _4853 = asuint((((_4844 | _4832) & 2147483647u) == 0u) ? asfloat(_4844 & _4832) : max(_4843, _4831));
                    }
                    else
                    {
                        _4853 = _4832;
                    }
                    float _4858 = mad(_4629, _4703, _4698);
                    float _4860 = mad(_4628, _4702, _4697);
                    float _4862 = mad(_4630, _4704, _4699);
                    float _4864 = abs(_4860);
                    float _4865 = abs(_4858);
                    uint _4867 = asuint(_4864);
                    uint _4868 = asuint(_4865);
                    float _4874 = (((_4867 | _4868) & 2147483647u) == 0u) ? asfloat(_4867 & _4868) : max(_4864, _4865);
                    uint _4875 = asuint(_4874);
                    uint _4896;
                    if (_4481)
                    {
                        precise float _4876 = (-0.5f) + _4862;
                        precise float _4878 = (-0.4000000059604644775390625f) + abs(_4876);
                        float _4883 = ((asuint(_4878) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4878);
                        precise float _4884 = 5.000000476837158203125f * _4883;
                        float _4886 = (_4883 == 0.0f) ? 0.0f : _4884;
                        uint _4887 = asuint(_4886);
                        _4896 = asuint((((_4887 | _4875) & 2147483647u) == 0u) ? asfloat(_4887 & _4875) : max(_4886, _4874));
                    }
                    else
                    {
                        _4896 = _4875;
                    }
                    uint _4897 = firstbitlow((_4486 > asfloat(_4853)) ? (4u | _4814) : _4814);
                    bool _4898 = 1u == _4897;
                    bool _4899 = 2u == _4897;
                    bool _4900 = 3u == _4897;
                    precise float _4905 = 0.5f + float(int(_4897));
                    uint _4908 = _4899 ? asuint(_4819) : (_4898 ? asuint(_4776) : asuint(_4720));
                    uint _4910 = _4900 ? asuint(_4860) : (_4899 ? asuint(_4815) : (_4898 ? asuint(_4772) : asuint(_4716)));
                    uint _4911 = _4900 ? asuint(_4862) : _4908;
                    precise float _4913 = _4905 + asfloat(_4900 ? asuint(_4858) : (_4899 ? asuint(_4817) : (_4898 ? asuint(_4774) : asuint(_4718))));
                    precise float _4915 = 0.5f + asfloat(_4910);
                    uint _4916 = asuint(_4915);
                    precise float _4917 = 0.25f * _4913;
                    float _4919 = (_4913 == 0.0f) ? 0.0f : _4917;
                    uint _4920 = asuint(_4919);
                    bool _4921 = 1.0f < _4714;
                    uint _5766;
                    uint _5767;
                    uint _5768;
                    uint _5769;
                    uint _5770;
                    uint _5771;
                    uint _5772;
                    uint _5773;
                    uint _5774;
                    uint _5775;
                    uint _5776;
                    uint _5777;
                    if (_4921)
                    {
                        precise float _4922 = _1672 + _1651;
                        precise float _4926 = 1.0f / _4714;
                        precise float _4929 = _703 + mad(_1651, _580, _804);
                        precise float _4931 = _704 + mad(_1651, _581, _813);
                        precise float _4932 = _703 + mad(_4922, _580, _804);
                        precise float _4933 = _704 + mad(_4922, _581, _813);
                        precise float _4934 = _705 + mad(_4922, _582, _823);
                        precise float _4935 = _705 + mad(_1651, _582, _823);
                        precise float _4936 = _1169 * _4926;
                        bool _4938 = _4926 == 0.0f;
                        float _4940 = ((_1169 == 0.0f) || _4938) ? 0.0f : _4936;
                        precise float _4941 = _4501 * _4929;
                        bool _4942 = _4929 == 0.0f;
                        precise float _4945 = _4502 * _4929;
                        precise float _4948 = _4503 * _4929;
                        precise float _4951 = _4501 * _4932;
                        bool _4952 = _4932 == 0.0f;
                        precise float _4955 = _4502 * _4932;
                        precise float _4958 = _4503 * _4932;
                        float _4967 = mad(_4533, _4935, mad(_4517, _4931, (_4551 || _4942) ? 0.0f : _4941));
                        float _4968 = mad(_4534, _4935, mad(_4518, _4931, (_4555 || _4942) ? 0.0f : _4945));
                        float _4971 = mad(_4535, _4935, mad(_4519, _4931, (_4559 || _4942) ? 0.0f : _4948));
                        precise float _4973 = (-1.0f) + _1169;
                        precise float _4974 = mad(_4534, _4934, mad(_4518, _4933, (_4555 || _4952) ? 0.0f : _4955)) - _4968;
                        uint _4975 = asuint(_4974);
                        precise float _4976 = mad(_4533, _4934, mad(_4517, _4933, (_4551 || _4952) ? 0.0f : _4951)) - _4967;
                        uint _4977 = asuint(_4976);
                        precise float _4978 = mad(_4535, _4934, mad(_4519, _4933, (_4559 || _4952) ? 0.0f : _4958)) - _4971;
                        uint _4979 = asuint(_4978);
                        precise float _4980 = _4973 + _4714;
                        float _4981 = mad(_4940, _4974, _4968);
                        uint _4982 = asuint(_4981);
                        float _4983 = mad(_4940, _4976, _4967);
                        precise float _4984 = _4980 * _4926;
                        float _4987 = ((_4980 == 0.0f) || _4938) ? 0.0f : _4984;
                        float _4988 = mad(_4940, _4978, _4971);
                        float _4989 = mad(_4580, _4983, _4645);
                        float _4991 = mad(_4581, _4981, _4647);
                        float _4993 = mad(_4987, _4976, _4967);
                        float _4994 = mad(_4987, _4974, _4968);
                        float _4995 = mad(_4987, _4978, _4971);
                        float _4996 = mad(_4582, _4988, _4649);
                        float _4998 = abs(_4989);
                        float _4999 = abs(_4991);
                        uint _5001 = asuint(_4998);
                        uint _5002 = asuint(_4999);
                        float _5008 = (((_5001 | _5002) & 2147483647u) == 0u) ? asfloat(_5001 & _5002) : max(_4998, _4999);
                        uint _5009 = asuint(_5008);
                        uint _5030;
                        if (_4481)
                        {
                            precise float _5010 = (-0.5f) + _4996;
                            precise float _5012 = (-0.4000000059604644775390625f) + abs(_5010);
                            float _5017 = ((asuint(_5012) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5012);
                            precise float _5018 = 5.000000476837158203125f * _5017;
                            float _5020 = (_5017 == 0.0f) ? 0.0f : _5018;
                            uint _5021 = asuint(_5020);
                            _5030 = asuint((((_5021 | _5009) & 2147483647u) == 0u) ? asfloat(_5021 & _5009) : max(_5020, _5008));
                        }
                        else
                        {
                            _5030 = _5009;
                        }
                        uint _5044;
                        if (_4486 > asfloat(_5030))
                        {
                            uint _5033 = 1324u + _266;
                            _5044 = (asuint(asfloat(march_k[241])) == 1065353216u) ? 9u : 8u;
                        }
                        else
                        {
                            _5044 = 8u;
                        }
                        float _5045 = mad(_4596, _4983, _4664);
                        float _5047 = mad(_4597, _4981, _4665);
                        float _5049 = mad(_4598, _4988, _4666);
                        float _5051 = abs(_5045);
                        float _5052 = abs(_5047);
                        uint _5054 = asuint(_5051);
                        uint _5055 = asuint(_5052);
                        float _5061 = (((_5054 | _5055) & 2147483647u) == 0u) ? asfloat(_5054 & _5055) : max(_5051, _5052);
                        uint _5062 = asuint(_5061);
                        uint _5083;
                        if (_4481)
                        {
                            precise float _5063 = (-0.5f) + _5049;
                            precise float _5065 = (-0.4000000059604644775390625f) + abs(_5063);
                            float _5070 = ((asuint(_5065) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5065);
                            precise float _5071 = 5.000000476837158203125f * _5070;
                            float _5073 = (_5070 == 0.0f) ? 0.0f : _5071;
                            uint _5074 = asuint(_5073);
                            _5083 = asuint((((_5074 | _5062) & 2147483647u) == 0u) ? asfloat(_5074 & _5062) : max(_5073, _5061));
                        }
                        else
                        {
                            _5083 = _5062;
                        }
                        uint _5087 = (_4486 > asfloat(_5083)) ? (2u | _5044) : _5044;
                        float _5088 = mad(_4612, _4983, _4681);
                        float _5090 = mad(_4613, _4981, _4682);
                        float _5092 = mad(_4614, _4988, _4683);
                        float _5094 = abs(_5088);
                        float _5095 = abs(_5090);
                        uint _5097 = asuint(_5094);
                        uint _5098 = asuint(_5095);
                        float _5104 = (((_5097 | _5098) & 2147483647u) == 0u) ? asfloat(_5097 & _5098) : max(_5094, _5095);
                        uint _5105 = asuint(_5104);
                        uint _5126;
                        if (_4481)
                        {
                            precise float _5106 = (-0.5f) + _5092;
                            precise float _5108 = (-0.4000000059604644775390625f) + abs(_5106);
                            float _5113 = ((asuint(_5108) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5108);
                            precise float _5114 = 5.000000476837158203125f * _5113;
                            float _5116 = (_5113 == 0.0f) ? 0.0f : _5114;
                            uint _5117 = asuint(_5116);
                            _5126 = asuint((((_5117 | _5105) & 2147483647u) == 0u) ? asfloat(_5117 & _5105) : max(_5116, _5104));
                        }
                        else
                        {
                            _5126 = _5105;
                        }
                        float _5131 = mad(_4628, _4983, _4697);
                        float _5133 = mad(_4629, _4981, _4698);
                        float _5135 = mad(_4630, _4988, _4699);
                        float _5137 = abs(_5131);
                        float _5138 = abs(_5133);
                        uint _5140 = asuint(_5137);
                        uint _5141 = asuint(_5138);
                        float _5147 = (((_5140 | _5141) & 2147483647u) == 0u) ? asfloat(_5140 & _5141) : max(_5137, _5138);
                        uint _5148 = asuint(_5147);
                        uint _5169;
                        if (_4481)
                        {
                            precise float _5149 = (-0.5f) + _5135;
                            precise float _5151 = (-0.4000000059604644775390625f) + abs(_5149);
                            float _5156 = ((asuint(_5151) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5151);
                            precise float _5157 = 5.000000476837158203125f * _5156;
                            float _5159 = (_5156 == 0.0f) ? 0.0f : _5157;
                            uint _5160 = asuint(_5159);
                            _5169 = asuint((((_5160 | _5148) & 2147483647u) == 0u) ? asfloat(_5160 & _5148) : max(_5159, _5147));
                        }
                        else
                        {
                            _5169 = _5148;
                        }
                        uint _5170 = firstbitlow((_4486 > asfloat(_5126)) ? (4u | _5087) : _5087);
                        bool _5171 = 1u == _5170;
                        bool _5172 = 2u == _5170;
                        bool _5173 = 3u == _5170;
                        precise float _5180 = 0.5f + float(int(_5170));
                        float _5184 = mad(_4580, _4993, _4645);
                        float _5186 = mad(_4581, _4994, _4647);
                        precise float _5189 = _5180 + asfloat(_5173 ? asuint(_5133) : (_5172 ? asuint(_5090) : (_5171 ? asuint(_5047) : asuint(_4991))));
                        float _5191 = mad(_4582, _4995, _4649);
                        precise float _5194 = 0.5f + asfloat(_5173 ? asuint(_5131) : (_5172 ? asuint(_5088) : (_5171 ? asuint(_5045) : asuint(_4989))));
                        float _5195 = abs(_5184);
                        float _5196 = abs(_5186);
                        uint _5198 = asuint(_5195);
                        uint _5199 = asuint(_5196);
                        float _5205 = (((_5198 | _5199) & 2147483647u) == 0u) ? asfloat(_5198 & _5199) : max(_5195, _5196);
                        uint _5206 = asuint(_5205);
                        precise float _5207 = 0.25f * _5189;
                        float _5209 = (_5189 == 0.0f) ? 0.0f : _5207;
                        uint _5230;
                        if (_4481)
                        {
                            precise float _5210 = (-0.5f) + _5191;
                            precise float _5212 = (-0.4000000059604644775390625f) + abs(_5210);
                            float _5217 = ((asuint(_5212) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5212);
                            precise float _5218 = 5.000000476837158203125f * _5217;
                            float _5220 = (_5217 == 0.0f) ? 0.0f : _5218;
                            uint _5221 = asuint(_5220);
                            _5230 = asuint((((_5221 | _5206) & 2147483647u) == 0u) ? asfloat(_5221 & _5206) : max(_5220, _5205));
                        }
                        else
                        {
                            _5230 = _5206;
                        }
                        uint _5244;
                        if (_4486 > asfloat(_5230))
                        {
                            uint _5233 = 1324u + _266;
                            _5244 = (asuint(asfloat(march_k[242])) == 1065353216u) ? 9u : 8u;
                        }
                        else
                        {
                            _5244 = 8u;
                        }
                        float _5245 = mad(_4596, _4993, _4664);
                        float _5247 = mad(_4597, _4994, _4665);
                        float _5249 = mad(_4598, _4995, _4666);
                        float _5251 = abs(_5245);
                        float _5252 = abs(_5247);
                        uint _5254 = asuint(_5251);
                        uint _5255 = asuint(_5252);
                        float _5261 = (((_5254 | _5255) & 2147483647u) == 0u) ? asfloat(_5254 & _5255) : max(_5251, _5252);
                        uint _5262 = asuint(_5261);
                        uint _5283;
                        if (_4481)
                        {
                            precise float _5263 = (-0.5f) + _5249;
                            precise float _5265 = (-0.4000000059604644775390625f) + abs(_5263);
                            float _5270 = ((asuint(_5265) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5265);
                            precise float _5271 = 5.000000476837158203125f * _5270;
                            float _5273 = (_5270 == 0.0f) ? 0.0f : _5271;
                            uint _5274 = asuint(_5273);
                            _5283 = asuint((((_5274 | _5262) & 2147483647u) == 0u) ? asfloat(_5274 & _5262) : max(_5273, _5261));
                        }
                        else
                        {
                            _5283 = _5262;
                        }
                        uint _5287 = (_4486 > asfloat(_5283)) ? (2u | _5244) : _5244;
                        float _5288 = mad(_4612, _4993, _4681);
                        float _5290 = mad(_4613, _4994, _4682);
                        float _5292 = mad(_4614, _4995, _4683);
                        float _5294 = abs(_5288);
                        float _5295 = abs(_5290);
                        uint _5297 = asuint(_5294);
                        uint _5298 = asuint(_5295);
                        float _5304 = (((_5297 | _5298) & 2147483647u) == 0u) ? asfloat(_5297 & _5298) : max(_5294, _5295);
                        uint _5305 = asuint(_5304);
                        uint _5326;
                        if (_4481)
                        {
                            precise float _5306 = (-0.5f) + _5292;
                            precise float _5308 = (-0.4000000059604644775390625f) + abs(_5306);
                            float _5313 = ((asuint(_5308) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5308);
                            precise float _5314 = 5.000000476837158203125f * _5313;
                            float _5316 = (_5313 == 0.0f) ? 0.0f : _5314;
                            uint _5317 = asuint(_5316);
                            _5326 = asuint((((_5317 | _5305) & 2147483647u) == 0u) ? asfloat(_5317 & _5305) : max(_5316, _5304));
                        }
                        else
                        {
                            _5326 = _5305;
                        }
                        float _5330 = asfloat(_5173 ? asuint(_5135) : (_5172 ? asuint(_5092) : (_5171 ? asuint(_5049) : asuint(_4996))));
                        bool _5331 = 1.0f < _5330;
                        bool _5333 = 0.0f > _5330;
                        uint _5334 = firstbitlow((_4486 > asfloat(_5326)) ? (4u | _5287) : _5287);
                        bool _5335 = 1u == _5334;
                        bool _5336 = 2u == _5334;
                        bool _5337 = 3u == _5334;
                        precise float _5348 = 0.5f + float(int(_5334));
                        uint _5353 = _5337 ? asuint(mad(_4628, _4993, _4697)) : (_5336 ? asuint(_5288) : (_5335 ? asuint(_5245) : asuint(_5184)));
                        precise float _5355 = _5348 + asfloat(_5337 ? asuint(mad(_4629, _4994, _4698)) : (_5336 ? asuint(_5290) : (_5335 ? asuint(_5247) : asuint(_5186))));
                        uint _5356 = _5337 ? asuint(mad(_4630, _4995, _4699)) : (_5336 ? asuint(_5292) : (_5335 ? asuint(_5249) : asuint(_5191)));
                        precise float _5358 = 0.5f + asfloat(_5353);
                        precise float _5359 = 0.25f * _5355;
                        float _5361 = (_5355 == 0.0f) ? 0.0f : _5359;
                        bool _5363 = _5333 ? false : (!_5331);
                        uint _10323;
                        uint _10324;
                        uint _10325;
                        uint _10326;
                        uint _10327;
                        uint _10328;
                        uint _10329;
                        uint _10330;
                        uint _10331;
                        uint _10332;
                        uint _10333;
                        uint _10334;
                        if (4294967295u == (_5363 ? (((abs(asfloat(_5363 ? (_5173 ? _5169 : (_5363 ? (_5172 ? _5126 : (_5363 ? (_5171 ? _5083 : _5030) : _5353)) : _5353)) : _5353)) <= 0.5f) && (_5333 ? false : (_5331 ? false : true))) ? 4294967295u : 0u) : 0u))
                        {
                            uint _5419;
                            uint _5420;
                            uint _5421;
                            if (heap_tex2d(min((asuint(asfloat(march_k[243]))), NULL_SLOT)).SampleLevel(samp6, float2(_4915, _4919), 0.0f).x < asfloat(_4911))
                            {
                                float4 _5411 = heap_tex2d(min((asuint(asfloat(march_k[244]))), NULL_SLOT)).SampleLevel(samp0, float2(_4915, _4919), 0.0f);
                                _5419 = asuint(_5411.x);
                                _5420 = asuint(_5411.y);
                                _5421 = asuint(_5411.z);
                            }
                            else
                            {
                                _5419 = 1065353216u;
                                _5420 = 1065353216u;
                                _5421 = 1065353216u;
                            }
                            precise float _5422 = (-1.0f) + _4714;
                            bool _5424 = 1.0f < _5422;
                            uint _5433 = asuint(asfloat(march_k[245]));
                            uint _5444 = asuint(heap_tex2d(min((_5433), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_5194, _5209), _5330).xxxx.x);
                            bool _5445 = _5170 == _5334;
                            uint _5497;
                            uint _5498;
                            uint _5499;
                            uint _5500;
                            uint _5501;
                            uint _5502;
                            if (_5445)
                            {
                                uint _5483;
                                uint _5484;
                                uint _5485;
                                uint _5486;
                                uint _5487;
                                if (_5424)
                                {
                                    bool _10214;
                                    uint _5446 = 0u;
                                    uint _5448 = 1065353216u;
                                    uint _5450 = _5444;
                                    uint _5449;
                                    uint _5451;
                                    uint _5457;
                                    uint _5469;
                                    uint _5471;
                                    bool _5480;
                                    for (;;)
                                    {
                                        precise float _5452 = 1.0f / _5422;
                                        precise float _5453 = _5355 - _5189;
                                        precise float _5454 = _5358 - _5194;
                                        precise float _5456 = asfloat(_5356) - _5330;
                                        _5457 = asuint(_5456);
                                        precise float _5458 = 0.25f * _5453;
                                        float _5461 = asfloat(_5448);
                                        precise float _5462 = _5461 * _5452;
                                        float _5466 = ((_5461 == 0.0f) || (_5452 == 0.0f)) ? 0.0f : _5462;
                                        precise float _5467 = 1.0f + _5461;
                                        _5449 = asuint(_5467);
                                        float _5468 = mad(_5466, _5454, _5194);
                                        _5469 = asuint(_5468);
                                        float _5470 = mad((_5453 == 0.0f) ? 0.0f : _5458, _5466, _5209);
                                        _5471 = asuint(_5470);
                                        precise float _5479 = heap_tex2d(min((_5433), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_5468, _5470), mad(_5466, _5456, _5330)).xxxx.x + asfloat(_5450);
                                        _5451 = asuint(_5479);
                                        _5480 = _5467 >= _5422;
                                        if (_5480)
                                        {
                                            _10214 = false;
                                            break;
                                        }
                                        else
                                        {
                                            uint _5447 = _5446 + 1u;
                                            if (_5447 < 4096u)
                                            {
                                                _5446 = _5447;
                                                _5448 = _5449;
                                                _5450 = _5451;
                                                continue;
                                            }
                                            else
                                            {
                                                _10214 = true;
                                                break;
                                            }
                                        }
                                    }
                                    if (_10214)
                                    {
                                        _10212 = false;
                                        _10228 = _788;
                                        _10230 = _788;
                                        _10232 = _788;
                                        _10234 = _788;
                                        _10236 = _788;
                                        _10238 = _788;
                                        _10240 = _788;
                                        _10242 = _788;
                                        _10244 = _788;
                                        _10246 = _788;
                                        _10248 = _788;
                                        _10250 = _788;
                                        _10252 = _788;
                                        _10254 = _788;
                                        _10256 = _788;
                                        _10258 = _788;
                                        _10260 = _788;
                                        _10262 = _788;
                                        _10264 = _788;
                                        _10266 = _788;
                                        _10268 = _788;
                                        _10270 = _788;
                                        _10272 = _788;
                                        break;
                                    }
                                    _5483 = _5471;
                                    _5484 = _5469;
                                    _5485 = _5457;
                                    _5486 = _5449;
                                    _5487 = _5451;
                                }
                                else
                                {
                                    _5483 = _4648;
                                    _5484 = _4650;
                                    _5485 = _4977;
                                    _5486 = _4975;
                                    _5487 = _5444;
                                }
                                precise float _5495 = heap_tex2d(min((_5433), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_5358, _5361), asfloat(_5356)).xxxx.x + asfloat(_5487);
                                _5497 = asuint(_5495);
                                _5498 = _5483;
                                _5499 = _5484;
                                _5500 = _5485;
                                _5501 = _5486;
                                _5502 = _5487;
                            }
                            else
                            {
                                _5497 = _4646;
                                _5498 = _4648;
                                _5499 = _4650;
                                _5500 = _4977;
                                _5501 = _4975;
                                _5502 = _5444;
                            }
                            uint _5732;
                            uint _5733;
                            uint _5734;
                            if (_5445)
                            {
                                _5732 = _5497;
                                _5733 = _5502;
                                _5734 = _4911;
                            }
                            else
                            {
                                uint _5721;
                                uint _5722;
                                if (_5424)
                                {
                                    uint _5506;
                                    uint _5508;
                                    uint _5716;
                                    bool _10216;
                                    uint _5503 = 0u;
                                    uint _5505 = _5502;
                                    uint _5507 = 1065353216u;
                                    float _5515;
                                    float _5536;
                                    float _5537;
                                    float _5538;
                                    uint _5541;
                                    uint _5544;
                                    float _5546;
                                    uint _5547;
                                    float _5558;
                                    uint _5559;
                                    for (;;)
                                    {
                                        precise float _5509 = _4980 - _1169;
                                        precise float _5510 = 1.0f / _5422;
                                        precise float _5511 = _5509 * _4926;
                                        float _5514 = ((_5509 == 0.0f) || _4938) ? 0.0f : _5511;
                                        _5515 = asfloat(_5507);
                                        precise float _5516 = _5515 * _5510;
                                        float _5520 = ((_5515 == 0.0f) || (_5510 == 0.0f)) ? 0.0f : _5516;
                                        float _5521 = asfloat(_5500);
                                        precise float _5522 = _5521 * _5514;
                                        bool _5524 = _5514 == 0.0f;
                                        float _5527 = asfloat(_5501);
                                        precise float _5528 = _5527 * _5514;
                                        precise float _5532 = _4978 * _5514;
                                        _5536 = mad(_5520, ((_5521 == 0.0f) || _5524) ? 0.0f : _5522, _4983);
                                        _5537 = mad(_5520, ((_5527 == 0.0f) || _5524) ? 0.0f : _5528, _4981);
                                        _5538 = mad(_5520, ((_4978 == 0.0f) || _5524) ? 0.0f : _5532, _4988);
                                        float _5540 = mad(_4580, _5536, asfloat(_5497));
                                        _5541 = asuint(_5540);
                                        float _5543 = mad(_4581, _5537, asfloat(_5498));
                                        _5544 = asuint(_5543);
                                        _5546 = mad(_4582, _5538, asfloat(_5499));
                                        _5547 = asuint(_5546);
                                        float _5548 = abs(_5540);
                                        float _5549 = abs(_5543);
                                        uint _5551 = asuint(_5548);
                                        uint _5552 = asuint(_5549);
                                        _5558 = (((_5551 | _5552) & 2147483647u) == 0u) ? asfloat(_5551 & _5552) : max(_5548, _5549);
                                        _5559 = asuint(_5558);
                                        uint _5580;
                                        if (_4481)
                                        {
                                            precise float _5560 = (-0.5f) + _5546;
                                            precise float _5562 = (-0.4000000059604644775390625f) + abs(_5560);
                                            float _5567 = ((asuint(_5562) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5562);
                                            precise float _5568 = 5.000000476837158203125f * _5567;
                                            float _5570 = (_5567 == 0.0f) ? 0.0f : _5568;
                                            uint _5571 = asuint(_5570);
                                            _5580 = asuint((((_5571 | _5559) & 2147483647u) == 0u) ? asfloat(_5571 & _5559) : max(_5570, _5558));
                                        }
                                        else
                                        {
                                            _5580 = _5559;
                                        }
                                        uint _5594;
                                        if (_4486 > asfloat(_5580))
                                        {
                                            uint _5583 = 1324u + _266;
                                            _5594 = (asuint(asfloat(march_k[246])) == 1065353216u) ? 9u : 8u;
                                        }
                                        else
                                        {
                                            _5594 = 8u;
                                        }
                                        float _5595 = mad(_4596, _5536, _4664);
                                        float _5597 = mad(_4597, _5537, _4665);
                                        float _5599 = mad(_4598, _5538, _4666);
                                        float _5601 = abs(_5595);
                                        float _5602 = abs(_5597);
                                        uint _5604 = asuint(_5601);
                                        uint _5605 = asuint(_5602);
                                        float _5611 = (((_5604 | _5605) & 2147483647u) == 0u) ? asfloat(_5604 & _5605) : max(_5601, _5602);
                                        uint _5612 = asuint(_5611);
                                        uint _5633;
                                        if (_4481)
                                        {
                                            precise float _5613 = (-0.5f) + _5599;
                                            precise float _5615 = (-0.4000000059604644775390625f) + abs(_5613);
                                            float _5620 = ((asuint(_5615) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5615);
                                            precise float _5621 = 5.000000476837158203125f * _5620;
                                            float _5623 = (_5620 == 0.0f) ? 0.0f : _5621;
                                            uint _5624 = asuint(_5623);
                                            _5633 = asuint((((_5624 | _5612) & 2147483647u) == 0u) ? asfloat(_5624 & _5612) : max(_5623, _5611));
                                        }
                                        else
                                        {
                                            _5633 = _5612;
                                        }
                                        uint _5637 = (_4486 > asfloat(_5633)) ? (2u | _5594) : _5594;
                                        float _5638 = mad(_4612, _5536, _4681);
                                        float _5640 = mad(_4613, _5537, _4682);
                                        float _5642 = mad(_4614, _5538, _4683);
                                        float _5644 = abs(_5638);
                                        float _5645 = abs(_5640);
                                        uint _5647 = asuint(_5644);
                                        uint _5648 = asuint(_5645);
                                        float _5654 = (((_5647 | _5648) & 2147483647u) == 0u) ? asfloat(_5647 & _5648) : max(_5644, _5645);
                                        uint _5655 = asuint(_5654);
                                        uint _5676;
                                        if (_4481)
                                        {
                                            precise float _5656 = (-0.5f) + _5642;
                                            precise float _5658 = (-0.4000000059604644775390625f) + abs(_5656);
                                            float _5663 = ((asuint(_5658) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5658);
                                            precise float _5664 = 5.000000476837158203125f * _5663;
                                            float _5666 = (_5663 == 0.0f) ? 0.0f : _5664;
                                            uint _5667 = asuint(_5666);
                                            _5676 = asuint((((_5667 | _5655) & 2147483647u) == 0u) ? asfloat(_5667 & _5655) : max(_5666, _5654));
                                        }
                                        else
                                        {
                                            _5676 = _5655;
                                        }
                                        precise float _5681 = 1.0f + _5515;
                                        _5508 = asuint(_5681);
                                        uint _5682 = firstbitlow((_4486 > asfloat(_5676)) ? (4u | _5637) : _5637);
                                        bool _5683 = 1u == _5682;
                                        bool _5684 = 2u == _5682;
                                        bool _5685 = 3u == _5682;
                                        precise float _5696 = 0.5f + float(int(_5682));
                                        precise float _5703 = _5696 + asfloat(_5685 ? asuint(mad(_4629, _5537, _4698)) : (_5684 ? asuint(_5640) : (_5683 ? asuint(_5597) : _5544)));
                                        precise float _5706 = 0.5f + asfloat(_5685 ? asuint(mad(_4628, _5536, _4697)) : (_5684 ? asuint(_5638) : (_5683 ? asuint(_5595) : _5541)));
                                        precise float _5707 = 0.25f * _5703;
                                        float4 _5714 = heap_tex2d(min((_5433), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_5706, (_5703 == 0.0f) ? 0.0f : _5707), asfloat(_5685 ? asuint(mad(_4630, _5538, _4699)) : (_5684 ? asuint(_5642) : (_5683 ? asuint(_5599) : _5547)))).xxxx;
                                        float _5715 = _5714.x;
                                        _5716 = asuint(_5715);
                                        precise float _5718 = _5715 + asfloat(_5505);
                                        _5506 = asuint(_5718);
                                        if (_5681 >= _5422)
                                        {
                                            _10216 = false;
                                            break;
                                        }
                                        else
                                        {
                                            uint _5504 = _5503 + 1u;
                                            if (_5504 < 4096u)
                                            {
                                                _5503 = _5504;
                                                _5505 = _5506;
                                                _5507 = _5508;
                                                continue;
                                            }
                                            else
                                            {
                                                _10216 = true;
                                                break;
                                            }
                                        }
                                    }
                                    if (_10216)
                                    {
                                        _10212 = false;
                                        _10228 = _788;
                                        _10230 = _788;
                                        _10232 = _788;
                                        _10234 = _788;
                                        _10236 = _788;
                                        _10238 = _788;
                                        _10240 = _788;
                                        _10242 = _788;
                                        _10244 = _788;
                                        _10246 = _788;
                                        _10248 = _788;
                                        _10250 = _788;
                                        _10252 = _788;
                                        _10254 = _788;
                                        _10256 = _788;
                                        _10258 = _788;
                                        _10260 = _788;
                                        _10262 = _788;
                                        _10264 = _788;
                                        _10266 = _788;
                                        _10268 = _788;
                                        _10270 = _788;
                                        _10272 = _788;
                                        break;
                                    }
                                    _5721 = _5506;
                                    _5722 = _5716;
                                }
                                else
                                {
                                    _5721 = _5502;
                                    _5722 = _4911;
                                }
                                precise float _5730 = heap_tex2d(min((_5433), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_5358, _5361), asfloat(_5356)).xxxx.x + asfloat(_5721);
                                _5732 = asuint(_5730);
                                _5733 = _5721;
                                _5734 = _5722;
                            }
                            float _5735 = asfloat(_5732);
                            precise float _5736 = _5735 * _4926;
                            float _5739 = ((_5735 == 0.0f) || _4938) ? 0.0f : _5736;
                            float _5740 = asfloat(_5419);
                            precise float _5741 = _5739 * _5740;
                            bool _5742 = _5739 == 0.0f;
                            uint _5746 = asuint((_5742 || (_5740 == 0.0f)) ? 0.0f : _5741);
                            float _5747 = asfloat(_5420);
                            precise float _5748 = _5739 * _5747;
                            uint _5752 = asuint((_5742 || (_5747 == 0.0f)) ? 0.0f : _5748);
                            float _5753 = asfloat(_5421);
                            precise float _5754 = _5739 * _5753;
                            uint _5758 = asuint((_5742 || (_5753 == 0.0f)) ? 0.0f : _5754);
                            _10323 = _5746;
                            _10324 = _5752;
                            _10325 = _5758;
                            _10326 = _5752;
                            _10327 = _5746;
                            _10328 = _5758;
                            _10329 = _5501;
                            _10330 = _4979;
                            _10331 = _4982;
                            _10332 = _5733;
                            _10333 = asuint(_5422);
                            _10334 = _5734;
                        }
                        else
                        {
                            _10323 = _3848;
                            _10324 = _3848;
                            _10325 = _3848;
                            _10326 = _3848;
                            _10327 = _3848;
                            _10328 = _3848;
                            _10329 = _4975;
                            _10330 = _4979;
                            _10331 = _4982;
                            _10332 = _4916;
                            _10333 = _4920;
                            _10334 = _4911;
                        }
                        _5766 = _10323;
                        _5767 = _10324;
                        _5768 = _10325;
                        _5769 = _10326;
                        _5770 = _10327;
                        _5771 = _10328;
                        _5772 = _10329;
                        _5773 = _10330;
                        _5774 = _10331;
                        _5775 = _10332;
                        _5776 = _10333;
                        _5777 = _10334;
                    }
                    else
                    {
                        _5766 = _4756;
                        _5767 = _4908;
                        _5768 = _4910;
                        _5769 = asuint(_4714);
                        _5770 = _4646;
                        _5771 = _4648;
                        _5772 = _4810;
                        _5773 = _4896;
                        _5774 = _4853;
                        _5775 = _4916;
                        _5776 = _4920;
                        _5777 = _4911;
                    }
                    uint _10303;
                    uint _10306;
                    uint _10309;
                    uint _10312;
                    uint _10315;
                    uint _10318;
                    if (_4921)
                    {
                        _10303 = _5766;
                        _10306 = _5767;
                        _10309 = _5768;
                        _10312 = _5769;
                        _10315 = _5770;
                        _10318 = _5771;
                    }
                    else
                    {
                        float _5778 = asfloat(_5777);
                        bool _5779 = 0.0f > _5778;
                        bool _5780 = 1.0f < _5778;
                        bool _5782 = _5780 ? false : (!_5779);
                        uint _10302;
                        uint _10305;
                        uint _10308;
                        uint _10311;
                        uint _10314;
                        uint _10317;
                        if (4294967295u == (_5782 ? (((abs(asfloat(_5782 ? (_4900 ? _5773 : (_5782 ? (_4899 ? _5774 : (_5782 ? (_4898 ? _5772 : _5766) : _5766)) : _5766)) : _5766)) <= 0.5f) && (_5780 ? false : (_5779 ? false : true))) ? 4294967295u : 0u) : 0u))
                        {
                            float _5811 = asfloat(_5775);
                            float _5812 = asfloat(_5776);
                            float4 _5814 = heap_tex2d(min((asuint(asfloat(march_k[247]))), NULL_SLOT)).SampleLevel(samp6, float2(_5811, _5812), 0.0f);
                            uint _5898;
                            uint _5899;
                            uint _5900;
                            if (_5778 <= _5814.y)
                            {
                                uint _5855;
                                uint _5856;
                                uint _5857;
                                if (heap_tex2d(min((asuint(asfloat(march_k[243]))), NULL_SLOT)).SampleLevel(samp6, float2(_5811, _5812), 0.0f).x < _5778)
                                {
                                    float4 _5847 = heap_tex2d(min((asuint(asfloat(march_k[244]))), NULL_SLOT)).SampleLevel(samp0, float2(_5811, _5812), 0.0f);
                                    _5855 = asuint(_5847.x);
                                    _5856 = asuint(_5847.y);
                                    _5857 = asuint(_5847.z);
                                }
                                else
                                {
                                    _5855 = 1065353216u;
                                    _5856 = 1065353216u;
                                    _5857 = 1065353216u;
                                }
                                uint _10320;
                                uint _10321;
                                uint _10322;
                                if (_5778 >= _5814.x)
                                {
                                    float4 _5874 = heap_tex2d(min((asuint(asfloat(march_k[245]))), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_5811, _5812), _5778).xxxx;
                                    float _5875 = _5874.x;
                                    float _5876 = asfloat(_5855);
                                    precise float _5877 = _5875 * _5876;
                                    bool _5878 = _5875 == 0.0f;
                                    float _5883 = asfloat(_5856);
                                    precise float _5884 = _5875 * _5883;
                                    float _5889 = asfloat(_5857);
                                    precise float _5890 = _5875 * _5889;
                                    _10320 = asuint((_5878 || (_5876 == 0.0f)) ? 0.0f : _5877);
                                    _10321 = asuint((_5878 || (_5883 == 0.0f)) ? 0.0f : _5884);
                                    _10322 = asuint((_5878 || (_5889 == 0.0f)) ? 0.0f : _5890);
                                }
                                else
                                {
                                    _10320 = _5855;
                                    _10321 = _5856;
                                    _10322 = _5857;
                                }
                                _5898 = _10320;
                                _5899 = _10321;
                                _5900 = _10322;
                            }
                            else
                            {
                                _5898 = 0u;
                                _5899 = 0u;
                                _5900 = 0u;
                            }
                            _10302 = _5898;
                            _10305 = _5899;
                            _10308 = _5900;
                            _10311 = _5899;
                            _10314 = _5898;
                            _10317 = _5900;
                        }
                        else
                        {
                            _10302 = _3848;
                            _10305 = _3848;
                            _10308 = _3848;
                            _10311 = _3848;
                            _10314 = _3848;
                            _10317 = _3848;
                        }
                        _10303 = _10302;
                        _10306 = _10305;
                        _10309 = _10308;
                        _10312 = _10311;
                        _10315 = _10314;
                        _10318 = _10317;
                    }
                    _10304 = _10303;
                    _10307 = _10306;
                    _10310 = _10309;
                    _10313 = _10312;
                    _10316 = _10315;
                    _10319 = _10318;
                }
                else
                {
                    _10304 = 1065353216u;
                    _10307 = 1065353216u;
                    _10310 = 1065353216u;
                    _10313 = _3848;
                    _10316 = _3848;
                    _10319 = _3848;
                }
                _5907 = _10304;
                _5908 = _10307;
                _5909 = _10310;
                _5910 = _10313;
                _5911 = _10316;
                _5912 = _10319;
            }
            precise float _5913 = 0.00012500000593718141317367553710938f * _1684;
            bool _5915 = _1684 == 0.0f;
            float _5917 = log2(_5915 ? 0.0f : _5913);
            uint _5918 = 1024u + _730;
            float _5926 = asfloat(march_k[248]);
            uint _5927 = 1028u + _730;
            uint _5944 = asuint(asfloat(march_k[249]));
            bool _5946 = (_5944 >> 31u) != 0u;
            uint _5947 = min(_5946 ? HEAP_VIEW_SLOT : _5944, NULL_SLOT);
            uint _5959 = _5946 ? (_5944 << 4u) : asuint(asfloat(march_k[250]));
            uint _5960 = 8u + _5959;
            float _5967 = asfloat(march_k[251]);
            uint _5968 = 1996u + _730;
            uint _5977 = 2000u + _730;
            uint _5985 = 2004u + _730;
            float _5993 = asfloat(march_k[252]);
            precise float _5994 = 0.25f * _5917;
            float _5998 = mad(_5993, _4157, asfloat(march_k[253]));
            float _5999 = mad(_5993, _4158, asfloat(march_k[254]));
            float4 _6013 = heap_tex2darr(min((asuint(asfloat(march_k[255]))), NULL_SLOT)).SampleLevel(samp0, float3(_5998, _5999, 0.0f), 0.0f);
            float4 _6030 = heap_tex2darr(min((asuint(asfloat(march_k[256]))), NULL_SLOT)).SampleLevel(samp0, float3(_5998, _5999, 0.0f), 0.0f);
            float _6032 = _6030.x;
            float _6033 = _6030.y;
            float _6034 = _6030.z;
            uint _6044 = asuint(asfloat(march_k[257]));
            bool _6046 = (_6044 >> 31u) != 0u;
            uint _6047 = min(_6046 ? HEAP_VIEW_SLOT : _6044, NULL_SLOT);
            uint _6059 = _6046 ? (_6044 << 4u) : asuint(asfloat(march_k[258]));
            uint _6060 = 144u + _6059;
            float _6067 = asfloat(march_k[259]);
            uint _6068 = 148u + _6059;
            float _6076 = asfloat(march_k[260]);
            uint _6077 = 152u + _6059;
            float _6085 = asfloat(march_k[261]);
            uint _6086 = 156u + _6059;
            float _6094 = asfloat(march_k[262]);
            float4 _6109 = heap_tex1d(min((asuint(asfloat(march_k[263]))), NULL_SLOT)).SampleLevel(samp0, exp2((_5917 == 0.0f) ? 0.0f : _5994), 0.0f);
            float _6110 = _6109.x;
            float _6111 = _6109.y;
            float _6112 = _6109.z;
            uint _6116 = min((_118 + 1104u), 2147483584u) >> 2u;
            float4 _6129 = asfloat(uint4(march_k[264], march_k[265], march_k[266], march_k[267]));
            float _6130 = _6129.x;
            float _6131 = _6129.y;
            float _6132 = _6129.z;
            float4 _6141 = asfloat(uint4(_788, _788, _788, march_k[268]));
            float _6142 = _6141.w;
            precise float _6143 = _6013.y - _6033;
            precise float _6144 = _6013.x - _6032;
            precise float _6145 = 0.886227548122406005859375f * _6033;
            float _6148 = (_6033 == 0.0f) ? 0.0f : _6145;
            precise float _6149 = _6013.z - _6034;
            precise float _6150 = _6142 * _1684;
            float _6154 = clamp(((_6142 == 0.0f) || _5915) ? 0.0f : _6150, 0.0f, 1.0f);
            precise float _6155 = 0.886227548122406005859375f * _6143;
            float _6157 = (_6143 == 0.0f) ? 0.0f : _6155;
            precise float _6158 = 0.886227548122406005859375f * _6032;
            float _6160 = (_6032 == 0.0f) ? 0.0f : _6158;
            precise float _6161 = _5967 * _6148;
            bool _6162 = _5967 == 0.0f;
            precise float _6166 = 0.886227548122406005859375f * _6144;
            float _6168 = (_6144 == 0.0f) ? 0.0f : _6166;
            precise float _6169 = 0.886227548122406005859375f * _6149;
            float _6171 = (_6149 == 0.0f) ? 0.0f : _6169;
            precise float _6172 = _5967 * _6157;
            precise float _6176 = _5967 * _6160;
            precise float _6180 = 0.886227548122406005859375f * _6034;
            float _6182 = (_6034 == 0.0f) ? 0.0f : _6180;
            precise float _6183 = _5967 * _6168;
            precise float _6187 = _5967 * _6171;
            float _6191 = mad((_6162 || (_6157 == 0.0f)) ? 0.0f : _6172, _6154, (_6162 || (_6148 == 0.0f)) ? 0.0f : _6161);
            uint _6192 = 240u + _6059;
            float _6199 = asfloat(march_k[269]);
            precise float _6200 = _5967 * _6182;
            float _6204 = mad((_6162 || (_6168 == 0.0f)) ? 0.0f : _6183, _6154, (_6162 || (_6160 == 0.0f)) ? 0.0f : _6176);
            precise float _6206 = asfloat(_5911) - _4387;
            precise float _6207 = _6191 * _3847;
            float _6210 = ((_6191 == 0.0f) || _4385) ? 0.0f : _6207;
            precise float _6213 = asfloat(_5910) - _4387;
            float _6214 = mad((_6162 || (_6171 == 0.0f)) ? 0.0f : _6187, _6154, (_6162 || (_6182 == 0.0f)) ? 0.0f : _6200);
            precise float _6215 = _6204 * _3847;
            float _6218 = ((_6204 == 0.0f) || _4385) ? 0.0f : _6215;
            precise float _6221 = _6210 * _6210;
            precise float _6223 = asfloat(_5912) - _4387;
            precise float _6224 = _6214 * _3847;
            float _6227 = ((_6214 == 0.0f) || _4385) ? 0.0f : _6224;
            precise float _6229 = _6130 * _6110;
            float _6233 = ((_6130 == 0.0f) || (_6110 == 0.0f)) ? 0.0f : _6229;
            float _6234 = log2(mad(asfloat(march_k[270]), _1674, 1.0f));
            precise float _6236 = _6131 * _6111;
            float _6240 = ((_6131 == 0.0f) || (_6111 == 0.0f)) ? 0.0f : _6236;
            precise float _6241 = _6132 * _6112;
            float _6245 = ((_6132 == 0.0f) || (_6112 == 0.0f)) ? 0.0f : _6241;
            float _6246 = mad(_1313, _6223, _4387);
            float _6247 = mad(_1313, _6213, _4387);
            float _6249 = mad(_1313, _6206, _4387);
            precise float _6250 = _6094 * _6240;
            bool _6251 = _6094 == 0.0f;
            bool _6252 = _6240 == 0.0f;
            float _6254 = (_6251 || _6252) ? 0.0f : _6250;
            precise float _6255 = _6094 * _6233;
            bool _6256 = _6233 == 0.0f;
            float _6258 = (_6251 || _6256) ? 0.0f : _6255;
            precise float _6259 = _5926 * _6234;
            float _6263 = ((_5926 == 0.0f) || (_6234 == 0.0f)) ? 0.0f : _6259;
            float _6264 = sqrt(mad(_6227, _6227, mad(_6218, _6218, _6221)));
            precise float _6265 = _6094 * _6245;
            bool _6266 = _6245 == 0.0f;
            float _6268 = (_6251 || _6266) ? 0.0f : _6265;
            uint _6377;
            uint _6378;
            uint _6379;
            if (1.0f > _6263)
            {
                float _6274 = asfloat(march_k[271]);
                uint _6275 = 1012u + _730;
                precise float _6286 = 1.0f / float(asuint(asfloat(march_k[272])));
                precise float _6287 = _6263 - _6286;
                precise float _6289 = (-0.949999988079071044921875f) + _6263;
                precise float _6295 = 19.999996185302734375f * _6289;
                float _6299 = clamp((_6289 == 0.0f) ? 0.0f : _6295, 0.0f, 1.0f);
                float4 _6313 = heap_tex3d(min((asuint(asfloat(march_k[273]))), NULL_SLOT)).SampleLevel(samp0, float3(_509, _492, ((asuint(_6287) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6287)), 0.0f);
                float _6315 = _6313.x;
                float _6316 = _6313.y;
                float _6317 = _6313.z;
                precise float _6318 = 0.886227548122406005859375f * _6317;
                float _6320 = (_6317 == 0.0f) ? 0.0f : _6318;
                precise float _6322 = 0.886227548122406005859375f * _6316;
                float _6324 = (_6316 == 0.0f) ? 0.0f : _6322;
                precise float _6326 = 0.886227548122406005859375f * _6315;
                float _6328 = (_6315 == 0.0f) ? 0.0f : _6326;
                float _6333 = ((asuint(_6320) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6320);
                float _6337 = ((asuint(_6324) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6324);
                float _6341 = ((asuint(_6328) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6328);
                precise float _6342 = (-0.0f) - _6274;
                precise float _6344 = _6274 * _6333;
                bool _6345 = _6274 == 0.0f;
                precise float _6350 = _6274 * _6341;
                precise float _6355 = _6274 * _6337;
                float _6359 = mad(mad(_6342, _6333, _6214), _6299, (_6345 || (_6333 == 0.0f)) ? 0.0f : _6344);
                float _6360 = mad(mad(_6342, _6341, _6204), _6299, (_6345 || (_6341 == 0.0f)) ? 0.0f : _6350);
                float _6361 = mad(mad(_6342, _6337, _6191), _6299, (_6345 || (_6337 == 0.0f)) ? 0.0f : _6355);
                precise float _6362 = _6359 * _3847;
                precise float _6367 = _6360 * _3847;
                precise float _6372 = _6361 * _3847;
                _6377 = asuint(((_6361 == 0.0f) || _4385) ? 0.0f : _6372);
                _6378 = asuint(((_6359 == 0.0f) || _4385) ? 0.0f : _6362);
                _6379 = asuint(((_6360 == 0.0f) || _4385) ? 0.0f : _6367);
            }
            else
            {
                _6377 = asuint(_6210);
                _6378 = asuint(_6227);
                _6379 = asuint(_6218);
            }
            bool _6381 = 0.0f < asfloat(_3439);
            float3 _6390 = asfloat(uint3(_788, _788, march_k[274]));
            float _6391 = _6390.z;
            float _6392 = asfloat(_3774);
            precise float _6393 = _6391 * _6392;
            bool _6395 = _6392 == 0.0f;
            float _6397 = ((_6391 == 0.0f) || _6395) ? 0.0f : _6393;
            float _6398 = asfloat(_6379);
            precise float _6399 = _6397 * _6398;
            bool _6400 = _6397 == 0.0f;
            float _6403 = (_6400 || (_6398 == 0.0f)) ? 0.0f : _6399;
            float _6404 = asfloat(_6377);
            precise float _6405 = _6397 * _6404;
            float _6408 = (_6400 || (_6404 == 0.0f)) ? 0.0f : _6405;
            float _6409 = asfloat(_6378);
            precise float _6410 = _6397 * _6409;
            float _6413 = (_6400 || (_6409 == 0.0f)) ? 0.0f : _6410;
            precise float _6414 = _2064 * _6403;
            bool _6415 = _2064 == 0.0f;
            precise float _6419 = _2064 * _6408;
            precise float _6423 = _2064 * _6413;
            uint _6468;
            uint _6469;
            uint _6470;
            if (_6381)
            {
                float _6432 = asfloat(march_k[20]);
                float4 _6448 = heap_tex3d(min((asuint(asfloat(march_k[275]))), NULL_SLOT)).SampleLevel(samp2, float3(mad(_6432, _1683, 0.5f), mad(_6432, _1682, 0.5f), _1713), 0.0f);
                float _6450 = _6448.x;
                float _6451 = _6448.y;
                float _6452 = _6448.z;
                precise float _6453 = _5967 * _6450;
                precise float _6458 = _5967 * _6451;
                precise float _6463 = _5967 * _6452;
                _6468 = asuint((_6162 || (_6452 == 0.0f)) ? 0.0f : _6463);
                _6469 = asuint((_6162 || (_6451 == 0.0f)) ? 0.0f : _6458);
                _6470 = asuint((_6162 || (_6450 == 0.0f)) ? 0.0f : _6453);
            }
            else
            {
                _6468 = 0u;
                _6469 = 0u;
                _6470 = 0u;
            }
            float _6471 = asfloat(_1648);
            float _6472 = asfloat(_4156);
            float _6473 = asfloat(_4155);
            float _6480 = (((_1648 | _4156) & 2147483647u) == 0u) ? asfloat(_1648 & _4156) : max(_6471, _6472);
            uint _6482 = asuint(_6480);
            uint _6492 = min((_118 + 2368u), 2147483584u) >> 2u;
            float4 _6500 = asfloat(uint4(_788, _788, march_k[276], march_k[277]));
            float _6503 = mad(_6500.z, (((_6482 | _4155) & 2147483647u) == 0u) ? asfloat(_6482 & _4155) : max(_6480, _6473), -1.0f);
            precise float _6504 = _6503 * (-2.0f);
            float _6507 = clamp((_6503 == 0.0f) ? 0.0f : _6504, 0.0f, 1.0f);
            precise float _6508 = _6507 * _3842;
            float _6512 = ((_6507 == 0.0f) || (_3842 == 0.0f)) ? 0.0f : _6508;
            precise float _6515 = (-0.0f) - _6512;
            float _6516 = mad(_6515, _6512, 1.0f);
            float _6517 = log2(mad(_1477, _6512, mad(_6512, _6512, 1.0f)));
            precise float _6518 = 1.5f * _6517;
            precise float _6522 = 1.0f / exp2((_6517 == 0.0f) ? 0.0f : _6518);
            precise float _6523 = _6516 * _6522;
            float _6527 = ((_6516 == 0.0f) || (_6522 == 0.0f)) ? 0.0f : _6523;
            precise float _6528 = 0.079577468335628509521484375f * _6527;
            float _6530 = (_6527 == 0.0f) ? 0.0f : _6528;
            uint _6558;
            uint _6559;
            uint _6560;
            if (0.0f < _3871)
            {
                precise float _6532 = 0.3125f * _3877;
                float4 _6537 = heap_tex2d(min((_1452), NULL_SLOT)).SampleLevel(samp0, float2((_3877 == 0.0f) ? 0.0f : _6532, _1561), 0.0f);
                float _6539 = _6537.x;
                float _6540 = _6537.y;
                float _6541 = _6537.z;
                precise float _6542 = _6539 * _3871;
                bool _6544 = _3871 == 0.0f;
                precise float _6548 = _6540 * _3871;
                precise float _6553 = _6541 * _3871;
                _6558 = asuint(((_6541 == 0.0f) || _6544) ? 0.0f : _6553);
                _6559 = asuint(((_6540 == 0.0f) || _6544) ? 0.0f : _6548);
                _6560 = asuint(((_6539 == 0.0f) || _6544) ? 0.0f : _6542);
            }
            else
            {
                _6558 = 0u;
                _6559 = 0u;
                _6560 = 0u;
            }
            bool _6561 = 0.0f < _3883;
            precise float _6562 = 1.25f * _1713;
            float _6567 = _6561 ? clamp((_1713 == 0.0f) ? 0.0f : _6562, 0.0f, 1.0f) : _1713;
            precise float _6568 = _1581 * _3883;
            bool _6570 = _3883 == 0.0f;
            precise float _6574 = _1585 * _3883;
            precise float _6579 = _1589 * _3883;
            float _6584 = asfloat(_6560);
            float _6586 = _6561 ? mad(_6561 ? (((_1581 == 0.0f) || _6570) ? 0.0f : _6568) : _3871, _6567, _6584) : _6584;
            float _6587 = asfloat(_6559);
            float _6589 = _6561 ? mad(_6561 ? (((_1585 == 0.0f) || _6570) ? 0.0f : _6574) : _3877, _6567, _6587) : _6587;
            float _6590 = asfloat(_6558);
            float _6592 = _6561 ? mad(_6561 ? (((_1589 == 0.0f) || _6570) ? 0.0f : _6579) : _3883, _6567, _6590) : _6590;
            precise float _6593 = _6249 * _4396;
            bool _6594 = _6249 == 0.0f;
            bool _6595 = _4396 == 0.0f;
            float _6597 = (_6594 || _6595) ? 0.0f : _6593;
            precise float _6598 = _6247 * _4396;
            bool _6599 = _6247 == 0.0f;
            float _6601 = (_6599 || _6595) ? 0.0f : _6598;
            precise float _6602 = _4396 + (-0.5f);
            precise float _6603 = _6602 * 2.0f;
            float _6604 = clamp(_6603, 0.0f, 1.0f);
            precise float _6605 = _6392 * _1569;
            float _6608 = (_6395 || (_1569 == 0.0f)) ? 0.0f : _6605;
            precise float _6609 = _6246 * _4396;
            bool _6610 = _6246 == 0.0f;
            float _6612 = (_6610 || _6595) ? 0.0f : _6609;
            precise float _6613 = _6597 * _6233;
            float _6616 = ((_6597 == 0.0f) || _6256) ? 0.0f : _6613;
            precise float _6617 = _6601 * _6240;
            float _6620 = ((_6601 == 0.0f) || _6252) ? 0.0f : _6617;
            precise float _6621 = _6604 * _6586;
            bool _6622 = _6604 == 0.0f;
            float _6626 = mad(_6604, _6586, _6530);
            float _6627 = mad(_6604, _6589, _6530);
            precise float _6628 = _6199 * _6616;
            bool _6629 = _6199 == 0.0f;
            float _6632 = (_6629 || (_6616 == 0.0f)) ? 0.0f : _6628;
            precise float _6633 = _6199 * _6620;
            float _6636 = (_6629 || (_6620 == 0.0f)) ? 0.0f : _6633;
            precise float _6637 = _6604 * _6589;
            precise float _6641 = _6604 * _6592;
            float _6645 = mad(_6604, _6592, _6530);
            precise float _6646 = _6608 * _6249;
            bool _6647 = _6608 == 0.0f;
            float _6649 = (_6647 || _6594) ? 0.0f : _6646;
            precise float _6650 = _6632 * _6626;
            precise float _6655 = _6636 * _6627;
            precise float _6660 = _6608 * _6247;
            float _6662 = (_6647 || _6599) ? 0.0f : _6660;
            precise float _6663 = _6608 * _6246;
            float _6665 = (_6647 || _6610) ? 0.0f : _6663;
            precise float _6666 = _6612 * _6245;
            float _6669 = ((_6612 == 0.0f) || _6266) ? 0.0f : _6666;
            precise float _6670 = _6649 * _6264;
            bool _6672 = _6264 == 0.0f;
            float _6674 = ((_6649 == 0.0f) || _6672) ? 0.0f : _6670;
            precise float _6675 = 1.0f - _4396;
            precise float _6676 = _6662 * _6264;
            float _6679 = ((_6662 == 0.0f) || _6672) ? 0.0f : _6676;
            precise float _6680 = _6665 * _6264;
            float _6683 = ((_6665 == 0.0f) || _6672) ? 0.0f : _6680;
            precise float _6684 = _6199 * _6669;
            float _6687 = (_6629 || (_6669 == 0.0f)) ? 0.0f : _6684;
            precise float _6688 = _6067 * _6674;
            float _6692 = ((_6067 == 0.0f) || (_6674 == 0.0f)) ? 0.0f : _6688;
            float _6693 = mad(0.5f, _6675, _4396);
            precise float _6694 = _6076 * _6679;
            float _6698 = ((_6076 == 0.0f) || (_6679 == 0.0f)) ? 0.0f : _6694;
            precise float _6699 = _6085 * _6683;
            float _6703 = ((_6085 == 0.0f) || (_6683 == 0.0f)) ? 0.0f : _6699;
            precise float _6704 = _6687 * _6645;
            precise float _6709 = _6692 * _6693;
            bool _6710 = _6692 == 0.0f;
            bool _6711 = _6693 == 0.0f;
            precise float _6714 = _6698 * _6693;
            bool _6715 = _6698 == 0.0f;
            precise float _6718 = _6703 * _6693;
            bool _6719 = _6703 == 0.0f;
            uint _8055;
            uint _8056;
            uint _8057;
            if (_6381)
            {
                float _6731 = (((_1624 | _1627) & 2147483647u) == 0u) ? asfloat(_1624 & _1627) : max(asfloat(_1624), asfloat(_1627));
                uint _6733 = asuint(_6731);
                precise float _6740 = (-0.0f) - _1674;
                precise float _6741 = 0.00019999999494757503271102905273438f * _6740;
                precise float _6745 = ((_6740 == 0.0f) ? 0.0f : _6741) + 1.0f;
                float _6746 = clamp(_6745, 0.0f, 1.0f);
                float _6747 = sqrt((((_6733 | _1629) & 2147483647u) == 0u) ? asfloat(_6733 & _1629) : max(_6731, asfloat(_1629)));
                precise float _6748 = 8.0f * _6746;
                float _6751 = (_6746 == 0.0f) ? 0.0f : _6748;
                precise float _6752 = _6751 * _6747;
                float _6756 = ((_6751 == 0.0f) || (_6747 == 0.0f)) ? 0.0f : _6752;
                uint _6757 = asuint(_6756);
                uint _6766 = uint(int((((1082130432u | _6757) & 2147483647u) == 0u) ? asfloat(1082130432u & _6757) : max(4.0f, _6756)));
                uint _7824;
                uint _7825;
                uint _7826;
                if (int(0u) < int(_6766))
                {
                    uint _6771 = min((_118 + 1184u), 2147483584u) >> 2u;
                    float3 _6781 = asfloat(uint3(march_k[278], march_k[279], march_k[280]));
                    float _6782 = _6781.x;
                    float _6783 = _6781.y;
                    float _6784 = _6781.z;
                    float _6791 = asfloat(march_k[281]);
                    float _6798 = asfloat(march_k[282]);
                    float _6805 = asfloat(march_k[283]);
                    float _6812 = asfloat(march_k[284]);
                    uint _6816;
                    uint _6818;
                    uint _6820;
                    uint _6822;
                    bool _10218;
                    bool _10220;
                    uint _6813 = 0u;
                    uint _6815 = 0u;
                    uint _6817 = 1065353216u;
                    uint _6819 = 1065353216u;
                    uint _6821 = 1065353216u;
                    uint _6823 = 0u;
                    uint _6824;
                    float _6838;
                    float _6839;
                    float _6840;
                    float _6844;
                    float _6855;
                    bool _6859;
                    for (;;)
                    {
                        precise float _6826 = 0.5f + float(int(_6815));
                        precise float _6828 = 1.0f / float(int(_6766));
                        precise float _6829 = _6826 * _6828;
                        float _6833 = ((_6826 == 0.0f) || (_6828 == 0.0f)) ? 0.0f : _6829;
                        precise float _6834 = _6833 * _6833;
                        precise float _6835 = 500.0f * _6834;
                        _6838 = (_6834 == 0.0f) ? 0.0f : _6835;
                        _6824 = asuint(_6838);
                        _6839 = mad(_6783, _6838, _1682);
                        _6840 = mad(_6782, _6838, _1683);
                        precise float _6841 = _6839 - _766;
                        precise float _6842 = _6840 - _757;
                        precise float _6843 = _6841 * _6841;
                        _6844 = mad(_6784, _6838, _1684);
                        precise float _6846 = _802 + _6844;
                        precise float _6849 = sqrt(mad(_6846, _6846, mad(_6842, _6842, _6843))) - _802;
                        precise float _6850 = _6849 - _781;
                        precise float _6851 = _6850 * _783;
                        _6855 = clamp(((_6850 == 0.0f) || _1710) ? 0.0f : _6851, 0.0f, 1.0f);
                        _6859 = (1.0f > _6855) ? (!(0.0f < _6855)) : true;
                        uint _7772;
                        uint _7773;
                        uint _7774;
                        if (_6859)
                        {
                            _7772 = 0u;
                            _7773 = 0u;
                            _7774 = 0u;
                        }
                        else
                        {
                            float _6865 = asfloat(march_k[20]);
                            float4 _6881 = heap_tex3d(min((asuint(asfloat(march_k[21]))), NULL_SLOT)).SampleLevel(samp2, float3(mad(_6865, _6840, 0.5f), mad(_6865, _6839, 0.5f), _6855), 0.0f);
                            float _6883 = _6881.x;
                            float _6884 = _6881.y;
                            float _6885 = _6881.z;
                            float _6886 = _6881.w;
                            uint _7733;
                            if ((0.0f < _6886) ? false : ((0.0f < _6885) ? false : ((0.0f < _6883) ? false : (!(0.0f < _6884)))))
                            {
                                _7733 = 0u;
                            }
                            else
                            {
                                uint _6897 = min((_118 + 1968u), 2147483584u) >> 2u;
                                float3 _6907 = asfloat(uint3(march_k[285], march_k[286], march_k[287]));
                                float _6911 = _152.x;
                                float _6912 = _152.y;
                                uint _6915 = min((_118 + 1984u), 2147483584u) >> 2u;
                                float3 _6925 = asfloat(uint3(march_k[288], march_k[289], march_k[290]));
                                uint _6943 = asuint(asfloat(march_k[25]));
                                float4 _6948 = heap_tex3d(min((_6943), NULL_SLOT)).SampleLevel(samp4, float3(mad(_6911, _6840, _6907.x), mad(_6911, _6839, _6907.y), mad(_6911, _6844, _6907.z)), 2.0f);
                                float4 _6952 = heap_tex3d(min((_6943), NULL_SLOT)).SampleLevel(samp4, float3(mad(_6912, _6840, _6925.x), mad(_6912, _6839, _6925.y), mad(_6912, _6844, _6925.z)), 2.0f);
                                precise float _6956 = 32.0f * _6855;
                                float _6959 = clamp((_6855 == 0.0f) ? 0.0f : _6956, 0.0f, 1.0f);
                                precise float _6960 = _6959 * _6883;
                                bool _6961 = _6959 == 0.0f;
                                float _6964 = (_6961 || (_6883 == 0.0f)) ? 0.0f : _6960;
                                precise float _6965 = _6959 * _6884;
                                float _6968 = (_6961 || (_6884 == 0.0f)) ? 0.0f : _6965;
                                precise float _6969 = _6959 * _6885;
                                float _6972 = (_6961 || (_6885 == 0.0f)) ? 0.0f : _6969;
                                precise float _6973 = _6959 * _6886;
                                float _6976 = (_6961 || (_6886 == 0.0f)) ? 0.0f : _6973;
                                float _6977 = mad(_6948.x, 2.0f, -1.0f);
                                float _6978 = mad(_6948.y, 2.0f, -1.0f);
                                float _6979 = mad(_6952.y, 2.0f, -1.0f);
                                float _6980 = mad(_6952.x, 2.0f, -1.0f);
                                uint _7166;
                                if ((0.0f < _6964) ? false : true)
                                {
                                    _7166 = 0u;
                                }
                                else
                                {
                                    uint _6985 = min((_118 + 2384u), 2147483584u) >> 2u;
                                    float4 _6998 = asfloat(uint4(march_k[291], march_k[292], march_k[293], march_k[294]));
                                    float _7001 = _6998.z;
                                    uint _7005 = min((_118 + 2976u), 2147483584u) >> 2u;
                                    float4 _7015 = asfloat(uint4(march_k[295], march_k[296], _788, march_k[297]));
                                    float _7016 = _7015.x;
                                    float _7017 = _7015.y;
                                    float _7018 = _7015.w;
                                    uint _7021 = min((_118 + 2992u), 2147483584u) >> 2u;
                                    float4 _7031 = asfloat(uint4(march_k[298], march_k[299], _788, march_k[300]));
                                    uint _7037 = min((_118 + 3008u), 2147483584u) >> 2u;
                                    float4 _7047 = asfloat(uint4(march_k[301], _788, march_k[302], march_k[303]));
                                    float _7048 = _7047.x;
                                    uint _7053 = min((_118 + 3024u), 2147483584u) >> 2u;
                                    float4 _7063 = asfloat(uint4(march_k[304], march_k[305], _788, march_k[306]));
                                    float _7064 = _7063.x;
                                    float _7065 = _7063.y;
                                    float _7066 = _7063.w;
                                    uint _7069 = min((_118 + 3040u), 2147483584u) >> 2u;
                                    float4 _7079 = asfloat(uint4(march_k[307], march_k[308], _788, march_k[309]));
                                    precise float _7083 = _7031.y - _7017;
                                    precise float _7085 = _7079.w - _7066;
                                    precise float _7087 = _7031.x - _7016;
                                    precise float _7089 = _7031.w - _7018;
                                    precise float _7091 = _7065 * _6980;
                                    float _7097 = clamp(mad(_6855, _7047.w, _7047.z), 0.0f, 1.0f);
                                    uint _7098 = (asuint(_7085));
                                    uint _7099 = (asuint(_7083));
                                    uint _7100 = (asuint(_7089));
                                    uint _7101 = (asuint(_7087));
                                    precise float _7102 = _7064 * _6977;
                                    float _7113 = mad(asfloat(_7100), _7097, _7018);
                                    precise float _7114 = _7048 * _6964;
                                    float _7119 = clamp(((_7048 == 0.0f) || (_6964 == 0.0f)) ? 0.0f : _7114, 0.0f, 1.0f);
                                    precise float _7124 = _7113 * _7119;
                                    float _7128 = ((_7113 == 0.0f) || (_7119 == 0.0f)) ? 0.0f : _7124;
                                    float _7129 = mad(mad(_7079.x, _6978, ((_7064 == 0.0f) || (_6977 == 0.0f)) ? 0.0f : _7102), mad(asfloat(_7101), _7097, _7016), mad(mad(_7079.y, _6979, ((_7065 == 0.0f) || (_6980 == 0.0f)) ? 0.0f : _7091), mad(asfloat(_7099), _7097, _7017), mad(asfloat(_7098), _6964, _7066)));
                                    precise float _7130 = _6998.w - _7001;
                                    precise float _7132 = _7128 * _7129;
                                    float _7136 = ((_7128 == 0.0f) || (_7129 == 0.0f)) ? 0.0f : _7132;
                                    uint _7138 = (asuint(_7130));
                                    float _7142 = ((asuint(_7136) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7136);
                                    precise float _7143 = (-0.0f) - _7142;
                                    precise float _7145 = _6791 * _7142;
                                    float _7149 = ((_6791 == 0.0f) || (_7142 == 0.0f)) ? 0.0f : _7145;
                                    float _7154 = mad(asfloat(_7138), clamp(mad(abs(mad(_7143, _6791, _6964)), _6998.y, _6998.x), 0.0f, 1.0f), _7001);
                                    precise float _7155 = _7154 * _7149;
                                    float _7159 = ((_7154 == 0.0f) || (_7149 == 0.0f)) ? 0.0f : _7155;
                                    _7166 = asuint(((asuint(_7159) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7159));
                                }
                                uint _7356;
                                if ((0.0f < _6968) ? false : true)
                                {
                                    _7356 = _7166;
                                }
                                else
                                {
                                    uint _7171 = min((_118 + 2384u), 2147483584u) >> 2u;
                                    float4 _7184 = asfloat(uint4(march_k[310], march_k[311], march_k[312], march_k[313]));
                                    float _7187 = _7184.z;
                                    uint _7191 = min((_118 + 3088u), 2147483584u) >> 2u;
                                    float4 _7201 = asfloat(uint4(march_k[314], march_k[315], _788, march_k[316]));
                                    float _7202 = _7201.x;
                                    float _7203 = _7201.y;
                                    float _7204 = _7201.w;
                                    uint _7207 = min((_118 + 3104u), 2147483584u) >> 2u;
                                    float4 _7217 = asfloat(uint4(march_k[317], march_k[318], _788, march_k[319]));
                                    uint _7223 = min((_118 + 3120u), 2147483584u) >> 2u;
                                    float4 _7233 = asfloat(uint4(march_k[320], _788, march_k[321], march_k[322]));
                                    float _7234 = _7233.x;
                                    uint _7239 = min((_118 + 3136u), 2147483584u) >> 2u;
                                    float4 _7249 = asfloat(uint4(march_k[323], march_k[324], _788, march_k[325]));
                                    float _7250 = _7249.x;
                                    float _7251 = _7249.y;
                                    float _7252 = _7249.w;
                                    uint _7255 = min((_118 + 3152u), 2147483584u) >> 2u;
                                    float4 _7265 = asfloat(uint4(march_k[326], march_k[327], _788, march_k[328]));
                                    precise float _7269 = _7217.y - _7203;
                                    precise float _7271 = _7265.w - _7252;
                                    precise float _7273 = _7217.x - _7202;
                                    precise float _7275 = _7217.w - _7204;
                                    precise float _7277 = _7251 * _6980;
                                    float _7283 = clamp(mad(_6855, _7233.w, _7233.z), 0.0f, 1.0f);
                                    uint _7284 = (asuint(_7271));
                                    uint _7285 = (asuint(_7269));
                                    uint _7286 = (asuint(_7275));
                                    uint _7287 = (asuint(_7273));
                                    precise float _7288 = _7250 * _6977;
                                    float _7299 = mad(asfloat(_7286), _7283, _7204);
                                    precise float _7300 = _7234 * _6968;
                                    float _7305 = clamp(((_7234 == 0.0f) || (_6968 == 0.0f)) ? 0.0f : _7300, 0.0f, 1.0f);
                                    precise float _7310 = _7299 * _7305;
                                    float _7314 = ((_7299 == 0.0f) || (_7305 == 0.0f)) ? 0.0f : _7310;
                                    float _7315 = mad(mad(_7265.x, _6978, ((_7250 == 0.0f) || (_6977 == 0.0f)) ? 0.0f : _7288), mad(asfloat(_7287), _7283, _7202), mad(mad(_7265.y, _6979, ((_7251 == 0.0f) || (_6980 == 0.0f)) ? 0.0f : _7277), mad(asfloat(_7285), _7283, _7203), mad(asfloat(_7284), _6968, _7252)));
                                    precise float _7316 = _7184.w - _7187;
                                    precise float _7318 = _7314 * _7315;
                                    float _7322 = ((_7314 == 0.0f) || (_7315 == 0.0f)) ? 0.0f : _7318;
                                    uint _7324 = (asuint(_7316));
                                    float _7328 = ((asuint(_7322) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7322);
                                    precise float _7329 = (-0.0f) - _7328;
                                    precise float _7331 = _6798 * _7328;
                                    float _7335 = ((_6798 == 0.0f) || (_7328 == 0.0f)) ? 0.0f : _7331;
                                    float _7340 = mad(asfloat(_7324), clamp(mad(abs(mad(_7329, _6798, _6968)), _7184.y, _7184.x), 0.0f, 1.0f), _7187);
                                    precise float _7341 = _7340 * _7335;
                                    float _7345 = ((_7340 == 0.0f) || (_7335 == 0.0f)) ? 0.0f : _7341;
                                    uint _7346 = asuint(_7345);
                                    _7356 = asuint((((_7166 | _7346) & 2147483647u) == 0u) ? asfloat(_7166 & _7346) : max(asfloat(_7166), _7345));
                                }
                                uint _7546;
                                if ((0.0f < _6972) ? false : true)
                                {
                                    _7546 = _7356;
                                }
                                else
                                {
                                    uint _7361 = min((_118 + 2384u), 2147483584u) >> 2u;
                                    float4 _7374 = asfloat(uint4(march_k[329], march_k[330], march_k[331], march_k[332]));
                                    float _7377 = _7374.z;
                                    uint _7381 = min((_118 + 3200u), 2147483584u) >> 2u;
                                    float4 _7391 = asfloat(uint4(march_k[333], march_k[334], _788, march_k[335]));
                                    float _7392 = _7391.x;
                                    float _7393 = _7391.y;
                                    float _7394 = _7391.w;
                                    uint _7397 = min((_118 + 3216u), 2147483584u) >> 2u;
                                    float4 _7407 = asfloat(uint4(march_k[336], march_k[337], _788, march_k[338]));
                                    uint _7413 = min((_118 + 3232u), 2147483584u) >> 2u;
                                    float4 _7423 = asfloat(uint4(march_k[339], _788, march_k[340], march_k[341]));
                                    float _7424 = _7423.x;
                                    uint _7429 = min((_118 + 3248u), 2147483584u) >> 2u;
                                    float4 _7439 = asfloat(uint4(march_k[342], march_k[343], _788, march_k[344]));
                                    float _7440 = _7439.x;
                                    float _7441 = _7439.y;
                                    float _7442 = _7439.w;
                                    uint _7445 = min((_118 + 3264u), 2147483584u) >> 2u;
                                    float4 _7455 = asfloat(uint4(march_k[345], march_k[346], _788, march_k[347]));
                                    precise float _7459 = _7407.y - _7393;
                                    precise float _7461 = _7455.w - _7442;
                                    precise float _7463 = _7407.x - _7392;
                                    precise float _7465 = _7407.w - _7394;
                                    precise float _7467 = _7441 * _6980;
                                    float _7473 = clamp(mad(_6855, _7423.w, _7423.z), 0.0f, 1.0f);
                                    uint _7474 = (asuint(_7461));
                                    uint _7475 = (asuint(_7459));
                                    uint _7476 = (asuint(_7465));
                                    uint _7477 = (asuint(_7463));
                                    precise float _7478 = _7440 * _6977;
                                    float _7489 = mad(asfloat(_7476), _7473, _7394);
                                    precise float _7490 = _7424 * _6972;
                                    float _7495 = clamp(((_7424 == 0.0f) || (_6972 == 0.0f)) ? 0.0f : _7490, 0.0f, 1.0f);
                                    precise float _7500 = _7489 * _7495;
                                    float _7504 = ((_7489 == 0.0f) || (_7495 == 0.0f)) ? 0.0f : _7500;
                                    float _7505 = mad(mad(_7455.x, _6978, ((_7440 == 0.0f) || (_6977 == 0.0f)) ? 0.0f : _7478), mad(asfloat(_7477), _7473, _7392), mad(mad(_7455.y, _6979, ((_7441 == 0.0f) || (_6980 == 0.0f)) ? 0.0f : _7467), mad(asfloat(_7475), _7473, _7393), mad(asfloat(_7474), _6972, _7442)));
                                    precise float _7506 = _7374.w - _7377;
                                    precise float _7508 = _7504 * _7505;
                                    float _7512 = ((_7504 == 0.0f) || (_7505 == 0.0f)) ? 0.0f : _7508;
                                    uint _7514 = (asuint(_7506));
                                    float _7518 = ((asuint(_7512) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7512);
                                    precise float _7519 = (-0.0f) - _7518;
                                    precise float _7521 = _6805 * _7518;
                                    float _7525 = ((_6805 == 0.0f) || (_7518 == 0.0f)) ? 0.0f : _7521;
                                    float _7530 = mad(asfloat(_7514), clamp(mad(abs(mad(_7519, _6805, _6972)), _7374.y, _7374.x), 0.0f, 1.0f), _7377);
                                    precise float _7531 = _7530 * _7525;
                                    float _7535 = ((_7530 == 0.0f) || (_7525 == 0.0f)) ? 0.0f : _7531;
                                    uint _7536 = asuint(_7535);
                                    _7546 = asuint((((_7356 | _7536) & 2147483647u) == 0u) ? asfloat(_7356 & _7536) : max(asfloat(_7356), _7535));
                                }
                                uint _10301;
                                if ((0.0f < _6976) ? false : true)
                                {
                                    _10301 = _7546;
                                }
                                else
                                {
                                    uint _7551 = min((_118 + 2384u), 2147483584u) >> 2u;
                                    float4 _7564 = asfloat(uint4(march_k[348], march_k[349], march_k[350], march_k[351]));
                                    float _7567 = _7564.z;
                                    uint _7571 = min((_118 + 3312u), 2147483584u) >> 2u;
                                    float4 _7581 = asfloat(uint4(march_k[352], march_k[353], _788, march_k[354]));
                                    float _7582 = _7581.x;
                                    float _7583 = _7581.y;
                                    float _7584 = _7581.w;
                                    uint _7587 = min((_118 + 3328u), 2147483584u) >> 2u;
                                    float4 _7597 = asfloat(uint4(march_k[355], march_k[356], _788, march_k[357]));
                                    uint _7603 = min((_118 + 3344u), 2147483584u) >> 2u;
                                    float4 _7613 = asfloat(uint4(march_k[358], _788, march_k[359], march_k[360]));
                                    float _7614 = _7613.x;
                                    uint _7619 = min((_118 + 3360u), 2147483584u) >> 2u;
                                    float4 _7629 = asfloat(uint4(march_k[361], march_k[362], _788, march_k[363]));
                                    float _7630 = _7629.x;
                                    float _7631 = _7629.y;
                                    float _7632 = _7629.w;
                                    uint _7635 = min((_118 + 3376u), 2147483584u) >> 2u;
                                    float4 _7645 = asfloat(uint4(march_k[364], march_k[365], _788, march_k[366]));
                                    precise float _7649 = _7564.w - _7567;
                                    precise float _7650 = _7597.y - _7583;
                                    precise float _7652 = _7645.w - _7632;
                                    precise float _7654 = _7597.x - _7582;
                                    precise float _7656 = _7597.w - _7584;
                                    precise float _7658 = _7631 * _6980;
                                    float _7664 = clamp(mad(_6855, _7613.w, _7613.z), 0.0f, 1.0f);
                                    uint _7665 = (asuint(_7650));
                                    uint _7666 = (asuint(_7652));
                                    uint _7667 = (asuint(_7656));
                                    uint _7668 = (asuint(_7654));
                                    precise float _7669 = _7630 * _6977;
                                    float _7681 = mad(asfloat(_7667), _7664, _7584);
                                    precise float _7682 = _7614 * _6976;
                                    float _7687 = clamp(((_7614 == 0.0f) || (_6976 == 0.0f)) ? 0.0f : _7682, 0.0f, 1.0f);
                                    precise float _7691 = _7681 * _7687;
                                    float _7695 = ((_7681 == 0.0f) || (_7687 == 0.0f)) ? 0.0f : _7691;
                                    float _7696 = mad(mad(_7645.x, _6978, ((_7630 == 0.0f) || (_6977 == 0.0f)) ? 0.0f : _7669), mad(asfloat(_7668), _7664, _7582), mad(mad(_7645.y, _6979, ((_7631 == 0.0f) || (_6980 == 0.0f)) ? 0.0f : _7658), mad(asfloat(_7665), _7664, _7583), mad(asfloat(_7666), _6976, _7632)));
                                    precise float _7697 = _7695 * _7696;
                                    float _7701 = ((_7695 == 0.0f) || (_7696 == 0.0f)) ? 0.0f : _7697;
                                    float _7706 = ((asuint(_7701) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7701);
                                    precise float _7707 = (-0.0f) - _7706;
                                    precise float _7709 = _6812 * _7706;
                                    float _7713 = ((_6812 == 0.0f) || (_7706 == 0.0f)) ? 0.0f : _7709;
                                    float _7717 = mad(_7649, clamp(mad(abs(mad(_7707, _6812, _6976)), _7564.y, _7564.x), 0.0f, 1.0f), _7567);
                                    precise float _7718 = _7717 * _7713;
                                    float _7722 = ((_7717 == 0.0f) || (_7713 == 0.0f)) ? 0.0f : _7718;
                                    uint _7723 = asuint(_7722);
                                    _10301 = asuint((((_7546 | _7723) & 2147483647u) == 0u) ? asfloat(_7546 & _7723) : max(asfloat(_7546), _7722));
                                }
                                _7733 = _10301;
                            }
                            float _7734 = asfloat(_7733);
                            float _7739 = clamp(((_7733 & 2147483647u) == 0u) ? _7734 : max(_7734, _7734), 0.0f, 1.0f);
                            uint _7742 = min((_118 + 944u), 2147483584u) >> 2u;
                            float3 _7752 = asfloat(uint3(march_k[367], march_k[368], march_k[369]));
                            float _7753 = _7752.x;
                            float _7754 = _7752.y;
                            float _7755 = _7752.z;
                            precise float _7756 = _7753 * _7739;
                            bool _7758 = _7739 == 0.0f;
                            precise float _7762 = _7754 * _7739;
                            precise float _7767 = _7755 * _7739;
                            _7772 = asuint(((_7755 == 0.0f) || _7758) ? 0.0f : _7767);
                            _7773 = asuint(((_7754 == 0.0f) || _7758) ? 0.0f : _7762);
                            _7774 = asuint(((_7753 == 0.0f) || _7758) ? 0.0f : _7756);
                        }
                        precise float _7776 = _6838 - asfloat(_6823);
                        precise float _7777 = (-1.44269502162933349609375f) * _7776;
                        float _7779 = (_7776 == 0.0f) ? 0.0f : _7777;
                        float _7780 = asfloat(_7774);
                        precise float _7781 = _7779 * _7780;
                        bool _7782 = _7779 == 0.0f;
                        float _7786 = asfloat(_7773);
                        precise float _7787 = _7779 * _7786;
                        float _7791 = asfloat(_7772);
                        precise float _7792 = _7779 * _7791;
                        float _7796 = exp2((_7782 || (_7780 == 0.0f)) ? 0.0f : _7781);
                        float _7797 = exp2((_7782 || (_7786 == 0.0f)) ? 0.0f : _7787);
                        float _7798 = exp2((_7782 || (_7791 == 0.0f)) ? 0.0f : _7792);
                        float _7799 = asfloat(_6821);
                        precise float _7800 = _7796 * _7799;
                        float _7804 = ((_7796 == 0.0f) || (_7799 == 0.0f)) ? 0.0f : _7800;
                        _6822 = asuint(_7804);
                        float _7805 = asfloat(_6819);
                        precise float _7806 = _7797 * _7805;
                        float _7810 = ((_7797 == 0.0f) || (_7805 == 0.0f)) ? 0.0f : _7806;
                        _6820 = asuint(_7810);
                        float _7812 = asfloat(_6817);
                        precise float _7813 = _7798 * _7812;
                        float _7817 = ((_7798 == 0.0f) || (_7812 == 0.0f)) ? 0.0f : _7813;
                        _6818 = asuint(_7817);
                        if ((0.0f == _7817) || ((0.0f == _7810) || (0.0f == _7804)))
                        {
                            _10218 = false;
                            _10220 = false;
                            break;
                        }
                        _6816 = _6815 + 1u;
                        if (int(_6816) >= int(_6766))
                        {
                            _10218 = true;
                            _10220 = false;
                            break;
                        }
                        else
                        {
                            uint _6814 = _6813 + 1u;
                            if (_6814 < 4096u)
                            {
                                _6813 = _6814;
                                _6815 = _6816;
                                _6817 = _6818;
                                _6819 = _6820;
                                _6821 = _6822;
                                _6823 = _6824;
                                continue;
                            }
                            else
                            {
                                _10218 = _10358;
                                _10220 = true;
                                break;
                            }
                        }
                    }
                    if (_10220)
                    {
                        _10212 = false;
                        _10228 = _788;
                        _10230 = _788;
                        _10232 = _788;
                        _10234 = _788;
                        _10236 = _788;
                        _10238 = _788;
                        _10240 = _788;
                        _10242 = _788;
                        _10244 = _788;
                        _10246 = _788;
                        _10248 = _788;
                        _10250 = _788;
                        _10252 = _788;
                        _10254 = _788;
                        _10256 = _788;
                        _10258 = _788;
                        _10260 = _788;
                        _10262 = _788;
                        _10264 = _788;
                        _10266 = _788;
                        _10268 = _788;
                        _10270 = _788;
                        _10272 = _788;
                        break;
                    }
                    uint _10298;
                    uint _10299;
                    uint _10300;
                    if (_10218)
                    {
                        _10298 = _6818;
                        _10299 = _6820;
                        _10300 = _6822;
                    }
                    else
                    {
                        _10298 = _6818;
                        _10299 = _6820;
                        _10300 = _6822;
                    }
                    _7824 = _10298;
                    _7825 = _10299;
                    _7826 = _10300;
                }
                else
                {
                    _7824 = 1065353216u;
                    _7825 = 1065353216u;
                    _7826 = 1065353216u;
                }
                precise float _7827 = (-0.100000001490116119384765625f) + _4380;
                precise float _7830 = (-0.00999999977648258209228515625f) + asfloat(_7826);
                precise float _7833 = (-0.00999999977648258209228515625f) + asfloat(_7825);
                precise float _7835 = (-0.00999999977648258209228515625f) + asfloat(_7824);
                precise float _7836 = _7827 + (((_4382 == 0.0f) || (_4390 == 0.0f)) ? 0.0f : _4391);
                precise float _7837 = 1.01010096073150634765625f * _7830;
                float _7841 = clamp((_7830 == 0.0f) ? 0.0f : _7837, 0.0f, 1.0f);
                precise float _7842 = (-0.0f) - _7830;
                precise float _7843 = _7842 * 1.01010096073150634765625f;
                precise float _7846 = ((_7842 == 0.0f) ? 0.0f : _7843) + 1.0f;
                precise float _7848 = 1.01010096073150634765625f * _7835;
                float _7851 = clamp((_7835 == 0.0f) ? 0.0f : _7848, 0.0f, 1.0f);
                precise float _7852 = (-0.0f) - _7835;
                precise float _7853 = _7852 * 1.01010096073150634765625f;
                precise float _7856 = ((_7852 == 0.0f) ? 0.0f : _7853) + 1.0f;
                precise float _7858 = 1.01010096073150634765625f * _7833;
                float _7861 = clamp((_7833 == 0.0f) ? 0.0f : _7858, 0.0f, 1.0f);
                precise float _7862 = (-0.0f) - _7833;
                precise float _7863 = _7862 * 1.01010096073150634765625f;
                precise float _7866 = ((_7862 == 0.0f) ? 0.0f : _7863) + 1.0f;
                precise float _7868 = 1.111111164093017578125f * _7836;
                float _7872 = clamp((_7836 == 0.0f) ? 0.0f : _7868, 0.0f, 1.0f);
                float _7882 = (((_3434 | _3433) & 2147483647u) == 0u) ? asfloat(_3434 & _3433) : max(asfloat(_3434), asfloat(_3433));
                uint _7884 = asuint(_7882);
                float _7890 = (((_7884 | _3432) & 2147483647u) == 0u) ? asfloat(_7884 & _3432) : max(_7882, asfloat(_3432));
                float _7891 = mad(0.5f, clamp(_7856, 0.0f, 1.0f), _7851);
                float _7892 = mad(0.5f, clamp(_7846, 0.0f, 1.0f), _7841);
                float _7893 = mad(0.5f, clamp(_7866, 0.0f, 1.0f), _7861);
                float _7894 = asfloat(_5907);
                precise float _7895 = _7872 * _7894;
                bool _7896 = _7872 == 0.0f;
                uint _7904 = min((_118 + 2080u), 2147483584u) >> 2u;
                float3 _7914 = asfloat(uint3(march_k[370], march_k[371], march_k[372]));
                uint _7921 = min((_118 + 2096u), 2147483584u) >> 2u;
                float3 _7931 = asfloat(uint3(march_k[373], march_k[374], march_k[375]));
                precise float _7935 = _7892 * _6692;
                precise float _7939 = _7893 * _6698;
                precise float _7943 = _7891 * _6703;
                float _7947 = asfloat(_5908);
                precise float _7949 = _7872 * _7947;
                float _7953 = asfloat(_5909);
                precise float _7954 = _7872 * _7953;
                float _7959 = abs(_6129.w);
                float _7960 = mad(_7959, mad(_7872, _7894, -1.0f), 1.0f);
                float _7961 = mad(_7959, mad(_7872, _7947, -1.0f), 1.0f);
                precise float _7962 = _6258 * _7841;
                bool _7964 = _7841 == 0.0f;
                float _7966 = ((_6258 == 0.0f) || _7964) ? 0.0f : _7962;
                precise float _7967 = _6254 * _7861;
                bool _7969 = _7861 == 0.0f;
                float _7971 = ((_6254 == 0.0f) || _7969) ? 0.0f : _7967;
                float _7972 = mad(_7959, mad(_7872, _7953, -1.0f), 1.0f);
                precise float _7973 = _7960 * _7841;
                precise float _7977 = (-0.0f) - _7960;
                precise float _7979 = _7961 * _7861;
                precise float _7983 = (-0.0f) - _7961;
                precise float _7985 = _6268 * _7851;
                bool _7987 = _7851 == 0.0f;
                float _7989 = ((_6268 == 0.0f) || _7987) ? 0.0f : _7985;
                precise float _7990 = _7972 * _7851;
                float _7997 = clamp(mad(_7890, _7914.x, _7931.x), 0.0f, 1.0f);
                precise float _8000 = (-0.0f) - _7972;
                float _8004 = clamp(mad(_7890, _7914.z, _7931.z), 0.0f, 1.0f);
                precise float _8005 = _7997 * _1575;
                float _8011 = asfloat(_6470);
                precise float _8012 = _8004 * _8011;
                bool _8013 = _8004 == 0.0f;
                float _8017 = mad(0.3183098733425140380859375f, clamp(mad(_7890, _7914.y, _7931.y), 0.0f, 1.0f), ((_7997 == 0.0f) || (_1575 == 0.0f)) ? 0.0f : _8005);
                precise float _8018 = _8017 + ((_6622 || (_6586 == 0.0f)) ? 0.0f : _6621);
                precise float _8019 = _8017 + ((_6622 || (_6589 == 0.0f)) ? 0.0f : _6637);
                precise float _8020 = _8017 + ((_6622 || (_6592 == 0.0f)) ? 0.0f : _6641);
                precise float _8021 = _7966 * _8018;
                precise float _8026 = _7971 * _8019;
                precise float _8031 = _7989 * _8020;
                float _8036 = asfloat(_6469);
                precise float _8037 = _8004 * _8036;
                float _8041 = asfloat(_6468);
                precise float _8042 = _8004 * _8041;
                _8055 = asuint(mad((_8013 || (_8041 == 0.0f)) ? 0.0f : _8042, mad(0.75f, mad(_8000, _7851, 1.0f), ((_7972 == 0.0f) || _7987) ? 0.0f : _7990), mad(((_7989 == 0.0f) || (_8020 == 0.0f)) ? 0.0f : _8031, (_7896 || (_7953 == 0.0f)) ? 0.0f : _7954, ((_7891 == 0.0f) || _6719) ? 0.0f : _7943)));
                _8056 = asuint(mad((_8013 || (_8036 == 0.0f)) ? 0.0f : _8037, mad(0.75f, mad(_7983, _7861, 1.0f), ((_7961 == 0.0f) || _7969) ? 0.0f : _7979), mad(((_7971 == 0.0f) || (_8019 == 0.0f)) ? 0.0f : _8026, (_7896 || (_7947 == 0.0f)) ? 0.0f : _7949, ((_7893 == 0.0f) || _6715) ? 0.0f : _7939)));
                _8057 = asuint(mad((_8013 || (_8011 == 0.0f)) ? 0.0f : _8012, mad(0.75f, mad(_7977, _7841, 1.0f), ((_7960 == 0.0f) || _7964) ? 0.0f : _7973), mad(((_7966 == 0.0f) || (_8018 == 0.0f)) ? 0.0f : _8021, (_7896 || (_7894 == 0.0f)) ? 0.0f : _7895, ((_7892 == 0.0f) || _6710) ? 0.0f : _7935)));
            }
            else
            {
                _8055 = 0u;
                _8056 = 0u;
                _8057 = 0u;
            }
            uint _8061 = min((_118 + 2176u), 2147483584u) >> 2u;
            float3 _8071 = asfloat(uint3(march_k[376], march_k[377], march_k[378]));
            uint _8088 = min((_118 + 2224u), 2147483584u) >> 2u;
            float4 _8101 = asfloat(uint4(march_k[379], march_k[380], march_k[381], march_k[382]));
            uint _8109 = min((_118 + 2240u), 2147483584u) >> 2u;
            float4 _8122 = asfloat(uint4(march_k[383], march_k[384], march_k[385], march_k[386]));
            float _8125 = _8122.z;
            precise float _8127 = 1.0f / asfloat(uint3(_788, _788, march_k[387])).z;
            uint _8133 = min((_118 + 2256u), 2147483584u) >> 2u;
            float4 _8146 = asfloat(uint4(march_k[388], march_k[389], march_k[390], march_k[391]));
            float _8149 = _8146.z;
            float _8150 = _8146.w;
            precise float _8151 = _1684 * _8127;
            precise float _8157 = 1.0f + log2((_5915 || (_8127 == 0.0f)) ? 0.0f : _8151);
            precise float _8158 = _6500.w + _8157;
            float4 _8178 = heap_tex2d(min((asuint(asfloat(march_k[392]))), NULL_SLOT)).SampleLevel(samp5, float2(mad(_8101.z, _1683, _8101.x), mad(_8101.w, _1682, _8101.y)), ((asuint(_8158) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _8158));
            uint _8186 = min((_118 + 2192u), 2147483584u) >> 2u;
            float4 _8197 = asfloat(uint4(_788, march_k[393], march_k[394], march_k[395]));
            float _8200 = _8197.w;
            precise float _8201 = _4158 * _4158;
            uint _8205 = min((_118 + 2880u), 2147483584u) >> 2u;
            float4 _8216 = asfloat(uint4(_788, march_k[396], march_k[397], march_k[398]));
            precise float _8221 = _8122.w - _8125;
            precise float _8225 = 1.0f - mad(_8197.z, _1684, _8197.y);
            float _8229 = log2(clamp(_8225, 0.0f, 1.0f));
            float _8230 = mad(_8221, clamp(mad(sqrt(mad(_4159, _4159, mad(_4157, _4157, _8201))), _8122.x, _8122.y), 0.0f, 1.0f), _8125);
            precise float _8231 = _8200 * _8229;
            float _8236 = exp2(((_8200 == 0.0f) || (_8229 == 0.0f)) ? 0.0f : _8231);
            float _8237 = mad(_8071.x, _8178.x, _8216.y);
            float _8238 = mad(_8071.y, _8178.y, _8216.z);
            float _8239 = mad(_8071.z, _8178.z, _8216.w);
            precise float _8240 = _8236 * _8237;
            bool _8241 = _8236 == 0.0f;
            float _8244 = (_8241 || (_8237 == 0.0f)) ? 0.0f : _8240;
            precise float _8245 = _8236 * _8238;
            float _8248 = (_8241 || (_8238 == 0.0f)) ? 0.0f : _8245;
            precise float _8249 = _8236 * _8239;
            float _8252 = (_8241 || (_8239 == 0.0f)) ? 0.0f : _8249;
            precise float _8253 = _8244 * _8230;
            bool _8255 = _8230 == 0.0f;
            float _8257 = ((_8244 == 0.0f) || _8255) ? 0.0f : _8253;
            precise float _8258 = _8248 * _8230;
            float _8261 = ((_8248 == 0.0f) || _8255) ? 0.0f : _8258;
            precise float _8262 = _8252 * _8230;
            float _8265 = ((_8252 == 0.0f) || _8255) ? 0.0f : _8262;
            uint _8286;
            if (_8149 == (-1.0f))
            {
                _8286 = 1065353216u;
            }
            else
            {
                precise float _8266 = _1682 - _8146.y;
                precise float _8267 = _1683 - _8146.x;
                precise float _8268 = 1.0f - _8150;
                precise float _8269 = _8266 * _8266;
                precise float _8272 = 1.0f / _8268;
                precise float _8273 = (-0.0f) - _8150;
                float _8274 = mad(_8149, sqrt(mad(_8267, _8267, _8269)), _8273);
                precise float _8275 = _8274 * _8272;
                float _8280 = clamp(((_8274 == 0.0f) || (_8272 == 0.0f)) ? 0.0f : _8275, 0.0f, 1.0f);
                precise float _8281 = (-2.0f) * _8280;
                precise float _8282 = _8281 + 3.0f;
                precise float _8283 = _8280 * _8280;
                _8286 = asuint(mad(_8283, _8282, 9.9999997473787516355514526367188e-05f));
            }
            precise float _8287 = (-0.25f) + _4396;
            float _8289 = asfloat(_8286);
            precise float _8290 = _8261 * _8289;
            bool _8292 = _8289 == 0.0f;
            float _8294 = ((_8261 == 0.0f) || _8292) ? 0.0f : _8290;
            precise float _8296 = _8257 * _8289;
            float _8299 = ((_8257 == 0.0f) || _8292) ? 0.0f : _8296;
            precise float _8300 = _8265 * _8289;
            float _8303 = ((_8265 == 0.0f) || _8292) ? 0.0f : _8300;
            precise float _8304 = _2158 * _6247;
            float _8307 = ((_2158 == 0.0f) || _6599) ? 0.0f : _8304;
            precise float _8308 = 1.33333337306976318359375f * _8287;
            float _8312 = clamp((_8287 == 0.0f) ? 0.0f : _8308, 0.0f, 1.0f);
            float _8313 = asfloat(_4375 ? _3848 : 1065353216u);
            precise float _8315 = _8294 * _6392;
            precise float _8319 = _2154 * _6249;
            float _8322 = ((_2154 == 0.0f) || _6594) ? 0.0f : _8319;
            precise float _8323 = _2134 * _6246;
            float _8326 = ((_2134 == 0.0f) || _6610) ? 0.0f : _8323;
            precise float _8329 = _8299 * _6392;
            precise float _8333 = _8303 * _6392;
            precise float _8338 = _8307 * _8312;
            bool _8340 = _8312 == 0.0f;
            float _8342 = ((_8307 == 0.0f) || _8340) ? 0.0f : _8338;
            float _8344 = asfloat(_8056);
            float _8345 = asfloat(_3433);
            precise float _8346 = _8344 * _8345;
            precise float _8351 = _6403 + ((_6710 || _6711) ? 0.0f : _6709);
            uint _8352 = 1224u + _266;
            float _8360 = asfloat(march_k[399]);
            precise float _8362 = _6408 + ((_6715 || _6711) ? 0.0f : _6714);
            precise float _8363 = _6413 + ((_6719 || _6711) ? 0.0f : _6718);
            float _8364 = asfloat(_8057);
            float _8365 = asfloat(_3434);
            precise float _8366 = _8364 * _8365;
            precise float _8372 = _8322 * _8312;
            float _8375 = ((_8322 == 0.0f) || _8340) ? 0.0f : _8372;
            float _8377 = asfloat(_8055);
            float _8378 = asfloat(_3432);
            precise float _8379 = _8377 * _8378;
            precise float _8385 = _8326 * _8312;
            float _8388 = ((_8326 == 0.0f) || _8340) ? 0.0f : _8385;
            precise float _8390 = _8365 + _2104;
            precise float _8391 = _8345 + _2109;
            precise float _8392 = _8378 + _2114;
            precise float _8399 = _8390 + _6471;
            uint _8400 = asuint(_8399);
            precise float _8401 = _8391 + _6472;
            uint _8402 = asuint(_8401);
            float _8403 = min(_8342, 0.0f);
            bool _8411 = (asuint(_8360) & 2147483647u) > 2139095040u;
            float _8413 = (((asuint(_8342) & 2147483647u) > 2139095040u) || _8411) ? min(_8403, _8360) : max(_8403, min(max(_8342, 0.0f), _8360));
            float _8414 = min(_8375, 0.0f);
            float _8422 = (((asuint(_8375) & 2147483647u) > 2139095040u) || _8411) ? min(_8414, _8360) : max(_8414, min(max(_8375, 0.0f), _8360));
            float _8423 = min(_8388, 0.0f);
            float _8431 = (((asuint(_8388) & 2147483647u) > 2139095040u) || _8411) ? min(_8423, _8360) : max(_8423, min(max(_8388, 0.0f), _8360));
            precise float _8434 = _8413 * _6392;
            precise float _8438 = _1672 + _1651;
            _1601 = asuint(_8438);
            precise float _8439 = _8422 * _6392;
            precise float _8444 = _8431 * _6392;
            precise float _8448 = _8392 + _6473;
            uint _8449 = asuint(_8448);
            float _8450 = asfloat(_1189);
            float _8453 = mad(((_8422 == 0.0f) || _6395) ? 0.0f : _8439, _8313, mad(mad(mad(_8313, _8299, ((_6632 == 0.0f) || (_6626 == 0.0f)) ? 0.0f : _6650), _6392, _8351), _6471, mad(mad(((_8299 == 0.0f) || _6395) ? 0.0f : _8329, _8313, (_6415 || (_6403 == 0.0f)) ? 0.0f : _6414), _2104, ((_8364 == 0.0f) || (_8365 == 0.0f)) ? 0.0f : _8366)));
            float _8454 = mad(((_8413 == 0.0f) || _6395) ? 0.0f : _8434, _8313, mad(mad(mad(_8313, _8294, ((_6636 == 0.0f) || (_6627 == 0.0f)) ? 0.0f : _6655), _6392, _8362), _6472, mad(mad(((_8294 == 0.0f) || _6395) ? 0.0f : _8315, _8313, (_6415 || (_6408 == 0.0f)) ? 0.0f : _6419), _2109, ((_8344 == 0.0f) || (_8345 == 0.0f)) ? 0.0f : _8346)));
            float _8455 = mad(((_8431 == 0.0f) || _6395) ? 0.0f : _8444, _8313, mad(mad(mad(_8313, _8303, ((_6687 == 0.0f) || (_6645 == 0.0f)) ? 0.0f : _6704), _6392, _8363), _6473, mad(mad(((_8303 == 0.0f) || _6395) ? 0.0f : _8333, _8313, (_6415 || (_6413 == 0.0f)) ? 0.0f : _6423), _2114, ((_8377 == 0.0f) || (_8378 == 0.0f)) ? 0.0f : _8379)));
            float _8462 = (((_8400 | _8402) & 2147483647u) == 0u) ? asfloat(_8400 & _8402) : max(_8399, _8401);
            uint _8464 = asuint(_8462);
            float _8470 = (((_8464 | _8449) & 2147483647u) == 0u) ? asfloat(_8464 & _8449) : max(_8462, _8448);
            uint _8471 = asuint(_8470);
            float _8472 = asfloat(_4153);
            float _8481 = (((897988541u | _4153) & 2147483647u) == 0u) ? asfloat(897988541u & _4153) : max(9.9999999747524270787835121154785e-07f, _8472);
            float _8482 = asfloat(_4152);
            float _8489 = (((897988541u | _4152) & 2147483647u) == 0u) ? asfloat(897988541u & _4152) : max(9.9999999747524270787835121154785e-07f, _8482);
            float _8490 = asfloat(_4154);
            float _8497 = (((897988541u | _4154) & 2147483647u) == 0u) ? asfloat(897988541u & _4154) : max(9.9999999747524270787835121154785e-07f, _8490);
            if ((_8450 < _8438) ? (!(_1651 < _8450)) : true)
            {
                _1619 = _1618;
                _1621 = _1620;
                _1623 = _1622;
                _1633 = _1632;
                _1637 = _1636;
                _1639 = _1638;
                _1641 = _1640;
            }
            else
            {
                precise float _8500 = _8450 - _1651;
                precise float _8501 = 1.0f / _8481;
                precise float _8502 = (-1.44269502162933349609375f) * _8500;
                float _8504 = (_8500 == 0.0f) ? 0.0f : _8502;
                precise float _8505 = 1.0f / _8489;
                precise float _8506 = _8504 * _8472;
                bool _8507 = _8504 == 0.0f;
                precise float _8511 = _8504 * _8482;
                precise float _8515 = _8504 * _8490;
                precise float _8519 = 1.0f / _8497;
                float _8520 = exp2((_8507 || (_8472 == 0.0f)) ? 0.0f : _8506);
                float _8521 = exp2((_8507 || (_8482 == 0.0f)) ? 0.0f : _8511);
                float _8522 = exp2((_8507 || (_8490 == 0.0f)) ? 0.0f : _8515);
                precise float _8523 = 1.0f - _8520;
                precise float _8524 = 1.0f - _8521;
                precise float _8525 = _8523 * _8453;
                float _8529 = ((_8523 == 0.0f) || (_8453 == 0.0f)) ? 0.0f : _8525;
                float _8530 = asfloat(_1624);
                precise float _8531 = _8520 * _8530;
                precise float _8537 = 1.0f - _8522;
                precise float _8538 = _8524 * _8454;
                float _8542 = ((_8524 == 0.0f) || (_8454 == 0.0f)) ? 0.0f : _8538;
                precise float _8543 = _8529 * _8501;
                precise float _8548 = _8537 * _8455;
                float _8552 = ((_8537 == 0.0f) || (_8455 == 0.0f)) ? 0.0f : _8548;
                precise float _8553 = _8542 * _8505;
                float _8558 = asfloat(_1629);
                precise float _8559 = _8522 * _8558;
                precise float _8568 = _8552 * _8519;
                float _8573 = asfloat(_1627);
                precise float _8574 = _8521 * _8573;
                _1619 = 1u;
                _1621 = asuint(mad(((_8552 == 0.0f) || (_8519 == 0.0f)) ? 0.0f : _8568, _8558, asfloat(_1598)));
                _1623 = asuint(mad(((_8542 == 0.0f) || (_8505 == 0.0f)) ? 0.0f : _8553, _8573, asfloat(_1596)));
                _1633 = asuint(mad(((_8529 == 0.0f) || (_8501 == 0.0f)) ? 0.0f : _8543, _8530, asfloat(_1594)));
                _1637 = asuint(((_8522 == 0.0f) || (_8558 == 0.0f)) ? 0.0f : _8559);
                _1639 = asuint(((_8520 == 0.0f) || (_8530 == 0.0f)) ? 0.0f : _8531);
                _1641 = asuint(((_8521 == 0.0f) || (_8573 == 0.0f)) ? 0.0f : _8574);
            }
            precise float _8586 = (-1.44269502162933349609375f) * _1672;
            float _8588 = (_1672 == 0.0f) ? 0.0f : _8586;
            float _8589 = asfloat(_3429);
            precise float _8590 = 1.0f / _8589;
            bool _8591 = 0.0f < _8589;
            float _8592 = asfloat(_1616);
            precise float _8593 = _1651 - _8592;
            precise float _8595 = 1.0f + asfloat(_1649);
            _1650 = asuint(_8595);
            precise float _8596 = _8588 * _8472;
            bool _8597 = _8588 == 0.0f;
            precise float _8601 = _8588 * _8490;
            precise float _8605 = _8588 * _8482;
            precise float _8609 = 1.0f / _8481;
            float _8610 = asfloat(_3431);
            precise float _8611 = _8610 * _8590;
            bool _8613 = _8590 == 0.0f;
            float _8617 = asfloat(_3428);
            precise float _8618 = _8617 * _8590;
            float _8623 = exp2((_8597 || (_8472 == 0.0f)) ? 0.0f : _8596);
            float _8624 = exp2((_8597 || (_8482 == 0.0f)) ? 0.0f : _8605);
            float _8625 = exp2((_8597 || (_8490 == 0.0f)) ? 0.0f : _8601);
            precise float _8626 = 1.0f - _8623;
            precise float _8627 = 1.0f / _8497;
            precise float _8628 = _8626 * _8453;
            float _8632 = ((_8626 == 0.0f) || (_8453 == 0.0f)) ? 0.0f : _8628;
            precise float _8633 = 1.0f - _8624;
            float _8634 = asfloat(_3430);
            precise float _8635 = _8634 * _8590;
            precise float _8640 = 1.0f - _8625;
            precise float _8641 = 1.0f / _8489;
            precise float _8642 = _8633 * _8454;
            float _8646 = ((_8633 == 0.0f) || (_8454 == 0.0f)) ? 0.0f : _8642;
            precise float _8647 = _8632 * _8609;
            float _8651 = ((_8632 == 0.0f) || (_8609 == 0.0f)) ? 0.0f : _8647;
            uint _8652 = asuint(_8651);
            precise float _8653 = _8640 * _8455;
            float _8657 = ((_8640 == 0.0f) || (_8455 == 0.0f)) ? 0.0f : _8653;
            precise float _8658 = 1.0f / _1206;
            float _8659 = asfloat(_1624);
            float _8661 = mad(_8651, _8659, asfloat(_1594));
            _1595 = asuint(_8661);
            precise float _8662 = _8623 * _8659;
            float _8666 = ((_8623 == 0.0f) || (_8659 == 0.0f)) ? 0.0f : _8662;
            _1626 = asuint(_8666);
            precise float _8667 = _8657 * _8627;
            float _8671 = ((_8657 == 0.0f) || (_8627 == 0.0f)) ? 0.0f : _8667;
            uint _8672 = asuint(_8671);
            precise float _8673 = _8646 * _8641;
            float _8677 = ((_8646 == 0.0f) || (_8641 == 0.0f)) ? 0.0f : _8673;
            uint _8678 = asuint(_8677);
            float _8681 = asfloat(_1629);
            float _8683 = mad(_8671, _8681, asfloat(_1598));
            _1599 = asuint(_8683);
            float _8690 = (((_8652 | _8678) & 2147483647u) == 0u) ? asfloat(_8652 & _8678) : max(_8651, _8677);
            uint _8692 = asuint(_8690);
            float _8698 = (((_8692 | _8672) & 2147483647u) == 0u) ? asfloat(_8692 & _8672) : max(_8690, _8671);
            uint _8699 = asuint(_8698);
            float _8700 = asfloat(_1627);
            float _8702 = mad(_8677, _8700, asfloat(_1596));
            _1597 = asuint(_8702);
            precise float _8703 = _8666 * _8666;
            precise float _8704 = _8625 * _8681;
            float _8708 = ((_8625 == 0.0f) || (_8681 == 0.0f)) ? 0.0f : _8704;
            _1630 = asuint(_8708);
            float _8718 = (((730643660u | _8699) & 2147483647u) == 0u) ? asfloat(730643660u & _8699) : max(9.9999999600419720025001879548654e-13f, _8698);
            precise float _8719 = _8438 * _8658;
            bool _8720 = _8438 == 0.0f;
            float _8724 = clamp((_8720 || (_8658 == 0.0f)) ? 0.0f : _8719, 0.0f, 1.0f);
            precise float _8725 = _8703 * _8703;
            precise float _8726 = _8624 * _8700;
            float _8730 = ((_8624 == 0.0f) || (_8700 == 0.0f)) ? 0.0f : _8726;
            _1628 = asuint(_8730);
            _1607 = asuint(mad(_8718, _1651, asfloat(_1606)));
            precise float _8734 = _8718 + asfloat(_1604);
            _1605 = asuint(_8734);
            _1613 = asuint(mad(asfloat(_8591 ? asuint(((_8610 == 0.0f) || _8613) ? 0.0f : _8611) : 0u), _8718, asfloat(_1612)));
            _1611 = asuint(mad(asfloat(_8591 ? asuint(((_8634 == 0.0f) || _8613) ? 0.0f : _8635) : 0u), _8718, asfloat(_1610)));
            _1609 = asuint(mad(asfloat(_8591 ? asuint(((_8617 == 0.0f) || _8613) ? 0.0f : _8618) : 0u), _8718, asfloat(_1608)));
            _1617 = asuint(mad(_8725, _8593, _8592));
            precise float _8746 = _8718 + asfloat(_1614);
            _1615 = asuint(_8746);
            uint _8986;
            if (1.0f > _8724)
            {
                precise float _8748 = _1292 + (-1.0f);
                uint _8752 = min((_118 + 2464u), 2147483584u) >> 2u;
                float4 _8765 = asfloat(uint4(march_k[400], march_k[401], march_k[402], march_k[403]));
                float _8766 = _8765.x;
                float _8767 = _8765.y;
                float _8769 = _8765.w;
                uint _8773 = min((_118 + 2480u), 2147483584u) >> 2u;
                float4 _8786 = asfloat(uint4(march_k[404], march_k[405], march_k[406], march_k[407]));
                float _8793 = _8786.w;
                float3 _8802 = asfloat(uint3(_788, _788, march_k[408]));
                float _8803 = _8802.z;
                float _8812 = float(asuint(_8786.y));
                float _8813 = float(asuint(_8786.x));
                float _8814 = float(asuint(_8786.z));
                float _8815 = log2(mad(_8765.z, _8438, 1.0f));
                precise float _8816 = (-1.0f) + _8812;
                precise float _8818 = _8812 * _492;
                precise float _8822 = (-1.0f) + _8813;
                precise float _8824 = _8813 * _509;
                precise float _8828 = (-1.0f) + _8814;
                float _8830 = floor(((_8812 == 0.0f) || _1119) ? 0.0f : _8818);
                float _8832 = floor(((_8813 == 0.0f) || _1114) ? 0.0f : _8824);
                precise float _8834 = _8769 * _8815;
                float _8838 = ((_8769 == 0.0f) || (_8815 == 0.0f)) ? 0.0f : _8834;
                uint _8840 = asuint(_8816) | asuint(_8830);
                precise float _8845 = _1291 + (-1.0f);
                uint _8847 = asuint(_8822) | asuint(_8832);
                precise float _8852 = _8814 * _8838;
                float _8876 = floor(((_8814 == 0.0f) || (_8838 == 0.0f)) ? 0.0f : _8852);
                float _8878 = asfloat(_1642);
                precise float _8879 = 1.0f - _8878;
                uint _8883 = asuint(_8828) | asuint(_8876);
                float _8894 = (((_1626 | _1628) & 2147483647u) == 0u) ? asfloat(_1626 & _1628) : max(_8666, _8730);
                uint _8896 = asuint(_8894);
                uint _8903 = uint(int(((_8883 & 2147483647u) == 0u) ? asfloat(_8883) : min(_8828, _8876)));
                precise float _8904 = 1.0f - ((((_8896 | _1630) & 2147483647u) == 0u) ? asfloat(_8896 & _1630) : max(_8894, _8708));
                float _8920 = float(int(_8903));
                precise float _8921 = _8766 * _8438;
                precise float _8925 = _8803 * _8920;
                float _8929 = ((_8803 == 0.0f) || (_8920 == 0.0f)) ? 0.0f : _8925;
                precise float _8931 = _8793 * _8929;
                precise float _8937 = (-1.0f) + exp2(((_8766 == 0.0f) || _8720) ? 0.0f : _8921);
                precise float _8938 = _8767 * _8937;
                precise float _8944 = (-1.0f) + exp2(((_8793 == 0.0f) || (_8929 == 0.0f)) ? 0.0f : _8931);
                float _8945 = mad(clamp(((_8767 == 0.0f) || (_8937 == 0.0f)) ? 0.0f : _8938, 0.0f, 1.0f), mad(mad(_8724, _8845, 1.0f), _1290, -0.100000001490116119384765625f), 0.100000001490116119384765625f);
                precise float _8947 = (-0.0f) - asfloat(march_k[409]);
                float _8948 = mad(_8944, _8947, _8438);
                precise float _8954 = (-0.0f) - clamp(_8879, 0.0f, 1.0f);
                float _8956 = clamp(mad(_8954, _8724, heap_tex3d(min((asuint(asfloat(march_k[410]))), NULL_SLOT)).SampleLevel(samp0, float3(_509, _492, _8838), 0.0f).x), 0.0f, 1.0f);
                float _8957 = mad(0.100000001490116119384765625f, _8904, 1.0f);
                float _8958 = mad(_8748, _8956, 1.0f);
                precise float _8959 = _8878 - _8956;
                precise float _8966 = heap_tex3d(min((asuint(asfloat(march_k[411]))), NULL_SLOT)).Load(int4(uint3(uint(int(((_8847 & 2147483647u) == 0u) ? asfloat(_8847) : min(_8822, _8832))), uint(int(((_8840 & 2147483647u) == 0u) ? asfloat(_8840) : min(_8816, _8830))), _8903), 0u)).x - (((asuint(_8948) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _8948));
                precise float _8967 = _8958 * _8945;
                float _8971 = ((_8958 == 0.0f) || (_8945 == 0.0f)) ? 0.0f : _8967;
                precise float _8973 = _8957 * _8966;
                float _8977 = ((_8957 == 0.0f) || (_8966 == 0.0f)) ? 0.0f : _8973;
                uint _8980 = asuint(_8971) | asuint(_8977);
                _1643 = asuint(((asuint(_8959) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _8959));
                _8986 = asuint(((_8980 & 2147483647u) == 0u) ? asfloat(_8980) : min(_8971, _8977));
            }
            else
            {
                _1643 = _1642;
                _8986 = _1673;
            }
            _1646 = asuint((((1036831949u | _8986) & 2147483647u) == 0u) ? asfloat(1036831949u & _8986) : max(0.100000001490116119384765625f, asfloat(_8986)));
            if (_579)
            {
                precise float _8995 = 68.0f * _739;
                float _8998 = (_739 == 0.0f) ? 0.0f : _8995;
                uint _8999 = 576u + _730;
                precise float _9008 = 1.0f / asfloat(march_k[412]);
                float _9009 = asfloat(_1631);
                precise float _9010 = _9009 * _9008;
                bool _9012 = _9008 == 0.0f;
                precise float _9016 = _8438 * _9008;
                float _9022 = log2(mad(clamp(((_9009 == 0.0f) || _9012) ? 0.0f : _9010, 0.0f, 1.0f), _748, 1.0f));
                float _9023 = log2(mad(clamp((_8720 || _9012) ? 0.0f : _9016, 0.0f, 1.0f), _748, 1.0f));
                precise float _9024 = _8998 * _9022;
                bool _9025 = _8998 == 0.0f;
                precise float _9029 = _8998 * _9023;
                uint _9033 = uint(int((_9025 || (_9022 == 0.0f)) ? 0.0f : _9024));
                uint _9034 = uint(int((_9025 || (_9023 == 0.0f)) ? 0.0f : _9029));
                if (int(_9033) < int(_9034))
                {
                    bool _10222;
                    uint _9036 = 0u;
                    uint _9038 = _9033;
                    uint _9039;
                    bool _9068;
                    for (;;)
                    {
                        heap_rwtex3d(min((asuint(asfloat(march_k[413]))), NULL_SLOT))[uint3(_409, _410, _9038)] = float4(_8661, _8702, _8683, 0.0f);
                        heap_rwtex3d(min((asuint(asfloat(march_k[414]))), NULL_SLOT))[uint3(_409, _410, _9038)] = float4(_8666, _8730, _8708, 1.0f);
                        _9039 = 1u + _9038;
                        _9068 = _9039 == _9034;
                        if (_9068)
                        {
                            _10222 = false;
                            break;
                        }
                        else
                        {
                            uint _9037 = _9036 + 1u;
                            if (_9037 < 4096u)
                            {
                                _9036 = _9037;
                                _9038 = _9039;
                                continue;
                            }
                            else
                            {
                                _10222 = true;
                                break;
                            }
                        }
                    }
                    if (_10222)
                    {
                        _10212 = false;
                        _10228 = _1595;
                        _10230 = _1597;
                        _10232 = _1599;
                        _10234 = _1601;
                        _10236 = _788;
                        _10238 = _1605;
                        _10240 = _1607;
                        _10242 = _1609;
                        _10244 = _1611;
                        _10246 = _1613;
                        _10248 = _1615;
                        _10250 = _1617;
                        _10252 = _1619;
                        _10254 = _1621;
                        _10256 = _1623;
                        _10258 = _1626;
                        _10260 = _1628;
                        _10262 = _1630;
                        _10264 = _1633;
                        _10266 = _1637;
                        _10268 = _1639;
                        _10270 = _1641;
                        _10272 = _1650;
                        break;
                    }
                }
            }
            _1593 = _1592 + 1u;
            float _9083 = asfloat(_1635);
            _1603 = (_8438 > _1156) ? _1602 : asuint((((_1602 | _8471) & 2147483647u) == 0u) ? asfloat(_1602 & _8471) : max(asfloat(_1602), _8470));
            if ((int(_1593) > int(9999u)) ? false : (((0.0f < _9083) || (0.0f > _9083)) ? false : ((_8438 > _1092) ? false : ((_1205 >= _8708) ? ((_1205 >= _8730) ? (!(_1205 >= _8666)) : true) : true))))
            {
                uint _1591 = _1590 + 1u;
                if (_1591 < 4096u)
                {
                    _1590 = _1591;
                    _1592 = _1593;
                    _1594 = _1595;
                    _1596 = _1597;
                    _1598 = _1599;
                    _1600 = _1601;
                    _1602 = _1603;
                    _1604 = _1605;
                    _1606 = _1607;
                    _1608 = _1609;
                    _1610 = _1611;
                    _1612 = _1613;
                    _1614 = _1615;
                    _1616 = _1617;
                    _1618 = _1619;
                    _1620 = _1621;
                    _1622 = _1623;
                    _1624 = _1626;
                    _1627 = _1628;
                    _1629 = _1630;
                    _1631 = _1601;
                    _1632 = _1633;
                    _1634 = _1635;
                    _1636 = _1637;
                    _1638 = _1639;
                    _1640 = _1641;
                    _1642 = _1643;
                    _1644 = _1646;
                    _1647 = _1648;
                    _1649 = _1650;
                    continue;
                }
                else
                {
                    _10212 = false;
                    _10228 = _1595;
                    _10230 = _1597;
                    _10232 = _1599;
                    _10234 = _1601;
                    _10236 = _1603;
                    _10238 = _1605;
                    _10240 = _1607;
                    _10242 = _1609;
                    _10244 = _1611;
                    _10246 = _1613;
                    _10248 = _1615;
                    _10250 = _1617;
                    _10252 = _1619;
                    _10254 = _1621;
                    _10256 = _1623;
                    _10258 = _1626;
                    _10260 = _1628;
                    _10262 = _1630;
                    _10264 = _1633;
                    _10266 = _1637;
                    _10268 = _1639;
                    _10270 = _1641;
                    _10272 = _1650;
                    break;
                }
            }
            else
            {
                _10212 = true;
                _10228 = _1595;
                _10230 = _1597;
                _10232 = _1599;
                _10234 = _1601;
                _10236 = _1603;
                _10238 = _1605;
                _10240 = _1607;
                _10242 = _1609;
                _10244 = _1611;
                _10246 = _1613;
                _10248 = _1615;
                _10250 = _1617;
                _10252 = _1619;
                _10254 = _1621;
                _10256 = _1623;
                _10258 = _1626;
                _10260 = _1628;
                _10262 = _1630;
                _10264 = _1633;
                _10266 = _1637;
                _10268 = _1639;
                _10270 = _1641;
                _10272 = _1650;
                break;
            }
        }
        uint _10273;
        uint _10274;
        uint _10275;
        uint _10276;
        uint _10277;
        uint _10278;
        uint _10279;
        uint _10280;
        uint _10281;
        uint _10282;
        uint _10283;
        uint _10284;
        uint _10285;
        uint _10286;
        uint _10287;
        uint _10288;
        uint _10289;
        uint _10290;
        uint _10291;
        uint _10292;
        uint _10293;
        uint _10294;
        uint _10295;
        uint _10296;
        uint _10297;
        bool _10357;
        if (_10212)
        {
            _10273 = _10228;
            _10274 = _10230;
            _10275 = _10232;
            _10276 = _10236;
            _10277 = _10238;
            _10278 = _10240;
            _10279 = _10242;
            _10280 = _10244;
            _10281 = _10246;
            _10282 = _10248;
            _10283 = _10250;
            _10284 = _10252;
            _10285 = _10254;
            _10286 = _10256;
            _10287 = _10258;
            _10288 = _10260;
            _10289 = _10262;
            _10290 = _10264;
            _10291 = _1635;
            _10292 = _10266;
            _10293 = _10268;
            _10294 = _10270;
            _10295 = _10234;
            _10296 = _10272;
            _10297 = _10234;
            _10357 = true;
        }
        else
        {
            _10273 = _788;
            _10274 = _788;
            _10275 = _788;
            _10276 = _788;
            _10277 = _788;
            _10278 = _788;
            _10279 = _788;
            _10280 = _788;
            _10281 = _788;
            _10282 = _788;
            _10283 = _788;
            _10284 = _788;
            _10285 = _788;
            _10286 = _788;
            _10287 = _788;
            _10288 = _788;
            _10289 = _788;
            _10290 = _788;
            _10291 = _788;
            _10292 = _788;
            _10293 = _788;
            _10294 = _788;
            _10295 = _788;
            _10296 = _788;
            _10297 = _788;
            _10357 = false;
        }
        _9097 = _10273;
        _9098 = _10274;
        _9099 = _10275;
        _9100 = _10276;
        _9101 = _10277;
        _9102 = _10278;
        _9103 = _10279;
        _9104 = _10280;
        _9105 = _10281;
        _9106 = _10282;
        _9107 = _10283;
        _9108 = _10284;
        _9109 = _10285;
        _9110 = _10286;
        _9111 = _10287;
        _9112 = _10288;
        _9113 = _10289;
        _9114 = _10290;
        _9115 = _10291;
        _9116 = _10292;
        _9117 = _10293;
        _9118 = _10294;
        _9119 = _10295;
        _9120 = _10296;
        _9121 = _10297;
        _10210 = _10357;
    }
    if (_10210)
    {
        bool _10224;
        if (_579)
        {
            uint _9122 = 576u + _730;
            precise float _9130 = 1.0f / asfloat(heap_bab(min((_718), NULL_SLOT)).Load<uint>((min(((_9122 < _730) ? 576u : _9122), 2147483584u) >> 2u) * 4 + 0));
            float _9131 = asfloat(_9121);
            precise float _9132 = _9131 * _9130;
            bool _9134 = _9130 == 0.0f;
            precise float _9139 = 68.0f * _739;
            float _9141 = (_739 == 0.0f) ? 0.0f : _9139;
            float _9142 = log2(mad(clamp(((_9131 == 0.0f) || _9134) ? 0.0f : _9132, 0.0f, 1.0f), _748, 1.0f));
            precise float _9143 = _9141 * _9142;
            bool _9144 = _9141 == 0.0f;
            uint _9148 = uint(int((_9144 || (_9142 == 0.0f)) ? 0.0f : _9143));
            bool _10360;
            if (int(68u) > int(_9148))
            {
                precise float _9150 = _1092 * _9130;
                float _9156 = log2(mad(clamp(((_1092 == 0.0f) || _9134) ? 0.0f : _9150, 0.0f, 1.0f), _748, 1.0f));
                precise float _9157 = _9141 * _9156;
                uint _9161 = uint(int((_9144 || (_9156 == 0.0f)) ? 0.0f : _9157));
                bool _10226;
                uint _9162 = 0u;
                uint _9164 = _9148;
                uint _9165;
                bool _9201;
                for (;;)
                {
                    heap_rwtex3d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 384u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint3(_409, _410, _9164)] = float4(asfloat(_9097), asfloat(_9098), asfloat(_9099), 0.0f);
                    heap_rwtex3d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 352u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint3(_409, _410, _9164)] = float4(asfloat(_9111), asfloat(_9112), asfloat(_9113), asfloat((int(_9164) > int(_9161)) ? 0u : 1065353216u));
                    _9165 = 1u + _9164;
                    _9201 = 68u == _9165;
                    if (_9201)
                    {
                        _10226 = true;
                        break;
                    }
                    else
                    {
                        uint _9163 = _9162 + 1u;
                        if (_9163 < 4096u)
                        {
                            _9162 = _9163;
                            _9164 = _9165;
                            continue;
                        }
                        else
                        {
                            _10226 = false;
                            break;
                        }
                    }
                }
                bool _10359;
                if (_10226)
                {
                    _10359 = true;
                }
                else
                {
                    _10359 = false;
                }
                _10360 = _10359;
            }
            else
            {
                _10360 = true;
            }
            _10224 = _10360;
        }
        else
        {
            _10224 = true;
        }
        if (_10224)
        {
            precise float _9203 = 1.0f - _1205;
            precise float _9205 = asfloat(_9112) - _1205;
            precise float _9207 = asfloat(_9113) - _1205;
            precise float _9209 = asfloat(_9118) - _1205;
            precise float _9211 = asfloat(_9116) - _1205;
            precise float _9212 = 1.0f / _9203;
            uint _9214 = (asuint(_9212));
            uint _9215 = 56u + _196;
            uint _9226 = (_9214 >> 23u) & 255u;
            bool _9231 = _9226 == 255u;
            bool _9232 = (_9214 & 8388607u) == 0u;
            uint _9240 = _9231 ? 9u : ((_9226 == 0u) ? (_9232 ? 6u : 7u) : 8u);
            precise float _9255 = asfloat(_9111) - _1205;
            precise float _9257 = asfloat(_9117) - _1205;
            float _9260 = asfloat((((516u >> (((!_9232) && _9231) ? uint((_9214 & 4194304u) != 0u) : (((_9214 >> 31u) != 0u) ? (11u - _9240) : _9240))) & 1u) != 0u) ? (_9214 & 2147483647u) : _9214);
            precise float _9261 = _9260 * _9205;
            bool _9262 = _9260 == 0.0f;
            float _9266 = clamp((_9262 || (_9205 == 0.0f)) ? 0.0f : _9261, 0.0f, 1.0f);
            precise float _9268 = _9260 * _9255;
            float _9272 = clamp((_9262 || (_9255 == 0.0f)) ? 0.0f : _9268, 0.0f, 1.0f);
            precise float _9274 = _9260 * _9207;
            float _9278 = clamp((_9262 || (_9207 == 0.0f)) ? 0.0f : _9274, 0.0f, 1.0f);
            precise float _9280 = _9260 * _9257;
            precise float _9286 = _9260 * _9209;
            precise float _9292 = _9260 * _9211;
            float _9298 = asfloat(_9119);
            uint _9476;
            uint _9477;
            uint _9478;
            uint _9479;
            uint _9480;
            uint _9481;
            uint _9482;
            uint _9483;
            uint _9484;
            if ((asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_9215 < _196) ? 56u : _9215), 2147483584u) >> 2u) * 4 + 0)) < _9298) ? (!(0.0f < asfloat(_9115))) : true)
            {
                _9476 = asuint(_9278);
                _9477 = _9097;
                _9478 = _9098;
                _9479 = _9099;
                _9480 = _9101;
                _9481 = _9102;
                _9482 = _9107;
                _9483 = asuint(_9272);
                _9484 = asuint(_9266);
            }
            else
            {
                uint _9304 = 1772u + _266;
                uint _9313 = 1776u + _266;
                uint _9322 = 1760u + _266;
                uint _9331 = 1764u + _266;
                float4 _9355 = heap_tex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_96 + 608u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).SampleLevel(samp0, float2(mad(asfloat(heap_bab(min((_254), NULL_SLOT)).Load<uint>((min(((_9322 < _266) ? 1760u : _9322), 2147483584u) >> 2u) * 4 + 0)), mad(_9298, _580, _804), asfloat(heap_bab(min((_254), NULL_SLOT)).Load<uint>((min(((_9304 < _266) ? 1772u : _9304), 2147483584u) >> 2u) * 4 + 0))), mad(asfloat(heap_bab(min((_254), NULL_SLOT)).Load<uint>((min(((_9331 < _266) ? 1764u : _9331), 2147483584u) >> 2u) * 4 + 0)), mad(_9298, _581, _813), asfloat(heap_bab(min((_254), NULL_SLOT)).Load<uint>((min(((_9313 < _266) ? 1776u : _9313), 2147483584u) >> 2u) * 4 + 0)))), 0.0f);
                float _9357 = _9355.x;
                float _9358 = _9355.y;
                float _9359 = _9355.z;
                uint _9362 = min((_118 + 2576u), 2147483584u) >> 2u;
                float2 _9369 = asfloat(uint2(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_9362) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_9362 + 1u) * 4 + 0)));
                uint _9380 = asuint(asfloat(table_lists.Load<uint>((min((((_96 + 192u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
                bool _9382 = (_9380 >> 31u) != 0u;
                uint _9395 = _9382 ? (_9380 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(_9380, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
                uint _9396 = 8u + _9395;
                float _9403 = asfloat(heap_bab(min((_9382 ? HEAP_VIEW_SLOT : _9380), NULL_SLOT)).Load<uint>((min(((_9396 < _9395) ? 8u : _9396), 2147483584u) >> 2u) * 4 + 0));
                float _9405 = clamp(mad(_9298, _9369.x, _9369.y), 0.0f, 1.0f);
                uint _9406 = asuint(_9405);
                float _9414 = (((1028443341u | _9406) & 2147483647u) == 0u) ? asfloat(1028443341u & _9406) : max(0.0500000007450580596923828125f, _9405);
                precise float _9415 = _9403 * _9358;
                bool _9416 = _9403 == 0.0f;
                float _9419 = (_9416 || (_9358 == 0.0f)) ? 0.0f : _9415;
                uint _9420 = asuint(_9419);
                precise float _9421 = _9403 * _9359;
                float _9424 = (_9416 || (_9359 == 0.0f)) ? 0.0f : _9421;
                uint _9425 = asuint(_9424);
                precise float _9426 = _9403 * _9357;
                float _9429 = (_9416 || (_9357 == 0.0f)) ? 0.0f : _9426;
                uint _9430 = asuint(_9429);
                precise float _9431 = _9419 * _9266;
                precise float _9436 = _9424 * _9278;
                precise float _9441 = _9429 * _9272;
                float _9452 = (((_9430 | _9420) & 2147483647u) == 0u) ? asfloat(_9430 & _9420) : max(_9429, _9419);
                uint _9454 = asuint(_9452);
                float _9460 = (((_9454 | _9425) & 2147483647u) == 0u) ? asfloat(_9454 & _9425) : max(_9452, _9424);
                precise float _9474 = _9460 + asfloat(_9101);
                _9476 = 0u;
                _9477 = asuint(mad(((_9429 == 0.0f) || (_9272 == 0.0f)) ? 0.0f : _9441, _9414, asfloat(_9097)));
                _9478 = asuint(mad(((_9419 == 0.0f) || (_9266 == 0.0f)) ? 0.0f : _9431, _9414, asfloat(_9098)));
                _9479 = asuint(mad(((_9424 == 0.0f) || (_9278 == 0.0f)) ? 0.0f : _9436, _9414, asfloat(_9099)));
                _9480 = asuint(_9474);
                _9481 = asuint(mad(_9460, _9298, asfloat(_9102)));
                _9482 = _9119;
                _9483 = 0u;
                _9484 = 0u;
            }
            precise float _9487 = _803 + _803;
            bool _9488 = (0u != _9108) || (0u == _1190);
            float _9493 = asfloat(_9482);
            uint _9495 = _9482 | _394;
            uint _9547;
            uint _9548;
            uint _9549;
            if (_9487 > _393)
            {
                uint _9508 = min((_118 + 2576u), 2147483584u) >> 2u;
                float2 _9515 = asfloat(uint2(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_9508) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_9508 + 1u) * 4 + 0)));
                float _9519 = clamp(mad(_393, _9515.x, _9515.y), 0.0f, 1.0f);
                uint _9520 = asuint(_9519);
                float _9527 = (((1028443341u | _9520) & 2147483647u) == 0u) ? asfloat(1028443341u & _9520) : max(0.0500000007450580596923828125f, _9519);
                float _9528 = asfloat(_9483);
                precise float _9529 = _9527 * _9528;
                bool _9530 = _9527 == 0.0f;
                float _9535 = asfloat(_9484);
                precise float _9536 = _9527 * _9535;
                float _9541 = asfloat(_9476);
                precise float _9542 = _9527 * _9541;
                _9547 = asuint((_9530 || (_9541 == 0.0f)) ? 0.0f : _9542);
                _9548 = asuint((_9530 || (_9528 == 0.0f)) ? 0.0f : _9529);
                _9549 = asuint((_9530 || (_9535 == 0.0f)) ? 0.0f : _9536);
            }
            else
            {
                _9547 = _9476;
                _9548 = _9483;
                _9549 = _9484;
            }
            float _9550 = asfloat(_9480);
            precise float _9551 = 1.0f / _9550;
            bool _9552 = 0.0f < _9550;
            float _9553 = asfloat(_9106);
            precise float _9554 = 1.0f / _9553;
            bool _9555 = 0.0f < _9553;
            float _9564 = asfloat(_9481);
            precise float _9565 = _9564 * _9551;
            float _9571 = asfloat(_9105);
            precise float _9572 = _9571 * _9554;
            bool _9574 = _9554 == 0.0f;
            uint _9578 = _9552 ? asuint(((_9564 == 0.0f) || (_9551 == 0.0f)) ? 0.0f : _9565) : _9481;
            float _9581 = asfloat(_9104);
            precise float _9582 = _9581 * _9554;
            float _9587 = asfloat(_9103);
            precise float _9588 = _9587 * _9554;
            precise float _9594 = 0.5f - _492;
            uint _9598 = min((_118 + 2576u), 2147483584u) >> 2u;
            float2 _9605 = asfloat(uint2(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_9598) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_9598 + 1u) * 4 + 0)));
            uint _9611 = min((_685 + 416u), 2147483584u) >> 2u;
            float4 _9621 = asfloat(uint4(heap_bab(min((_683), NULL_SLOT)).Load<uint>((_9611) * 4 + 0), heap_bab(min((_683), NULL_SLOT)).Load<uint>((_9611 + 1u) * 4 + 0), _788, heap_bab(min((_683), NULL_SLOT)).Load<uint>((_9611 + 3u) * 4 + 0)));
            float _9622 = _9621.x;
            float _9623 = _9621.y;
            float _9624 = _9621.w;
            uint _9627 = min((_685 + 432u), 2147483584u) >> 2u;
            float4 _9637 = asfloat(uint4(heap_bab(min((_683), NULL_SLOT)).Load<uint>((_9627) * 4 + 0), heap_bab(min((_683), NULL_SLOT)).Load<uint>((_9627 + 1u) * 4 + 0), _788, heap_bab(min((_683), NULL_SLOT)).Load<uint>((_9627 + 3u) * 4 + 0)));
            uint _9643 = min((_685 + 448u), 2147483584u) >> 2u;
            float4 _9653 = asfloat(uint4(heap_bab(min((_683), NULL_SLOT)).Load<uint>((_9643) * 4 + 0), heap_bab(min((_683), NULL_SLOT)).Load<uint>((_9643 + 1u) * 4 + 0), _788, heap_bab(min((_683), NULL_SLOT)).Load<uint>((_9643 + 3u) * 4 + 0)));
            uint _9660 = min((_685 + 464u), 2147483584u) >> 2u;
            float4 _9670 = asfloat(uint4(heap_bab(min((_683), NULL_SLOT)).Load<uint>((_9660) * 4 + 0), heap_bab(min((_683), NULL_SLOT)).Load<uint>((_9660 + 1u) * 4 + 0), _788, heap_bab(min((_683), NULL_SLOT)).Load<uint>((_9660 + 3u) * 4 + 0)));
            float _9676 = asfloat((_9552 || (0.0f > _9550)) ? _9578 : ((_9493 > _1191) ? asuint(((_9495 & 2147483647u) == 0u) ? asfloat(_9495) : min(_9493, _393)) : _394));
            uint _9688 = asuint(asfloat(table_lists.Load<uint>((min((((_96 + 192u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
            bool _9690 = (_9688 >> 31u) != 0u;
            uint _9703 = _9690 ? (_9688 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(_9688, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
            uint _9704 = 4u + _9703;
            float _9711 = asfloat(heap_bab(min((_9690 ? HEAP_VIEW_SLOT : _9688), NULL_SLOT)).Load<uint>((min(((_9704 < _9703) ? 4u : _9704), 2147483584u) >> 2u) * 4 + 0));
            precise float _9713 = mad(_9676, _580, _804) + asfloat(_9555 ? asuint(((_9571 == 0.0f) || _9574) ? 0.0f : _9572) : 0u);
            precise float _9715 = mad(_9676, _581, _813) + asfloat(_9555 ? asuint(((_9581 == 0.0f) || _9574) ? 0.0f : _9582) : 0u);
            precise float _9716 = 1.0f / ((((1065353216u | _9120) & 2147483647u) == 0u) ? asfloat(1065353216u & _9120) : max(1.0f, asfloat(_9120)));
            precise float _9717 = 0.5f - _509;
            precise float _9719 = mad(_9676, _582, _823) + asfloat(_9555 ? asuint(((_9587 == 0.0f) || _9574) ? 0.0f : _9588) : 0u);
            precise float _9720 = _703 + _9713;
            precise float _9721 = _704 + _9715;
            precise float _9722 = _705 + _9719;
            float _9725 = clamp(mad(asfloat(_1189), _9605.x, _9605.y), 0.0f, 1.0f);
            uint _9726 = asuint(_9725);
            precise float _9727 = _9550 * _9716;
            precise float _9732 = _9624 * _9720;
            bool _9734 = _9720 == 0.0f;
            precise float _9737 = _9622 * _9720;
            precise float _9741 = _9623 * _9720;
            float _9751 = (((1028443341u | _9726) & 2147483647u) == 0u) ? asfloat(1028443341u & _9726) : max(0.0500000007450580596923828125f, _9725);
            float _9755 = asfloat(_9477);
            precise float _9756 = _9711 * _9755;
            bool _9757 = _9711 == 0.0f;
            float _9760 = (_9757 || (_9755 == 0.0f)) ? 0.0f : _9756;
            float _9761 = asfloat(_9488 ? asuint(clamp((_9262 || (_9257 == 0.0f)) ? 0.0f : _9280, 0.0f, 1.0f)) : _9483);
            precise float _9762 = _9751 * _9761;
            bool _9763 = _9751 == 0.0f;
            float _9770 = asfloat(_9488 ? asuint(clamp((_9262 || (_9209 == 0.0f)) ? 0.0f : _9286, 0.0f, 1.0f)) : _9484);
            precise float _9771 = _9751 * _9770;
            float _9775 = asfloat(_9488 ? asuint(clamp((_9262 || (_9211 == 0.0f)) ? 0.0f : _9292, 0.0f, 1.0f)) : _9476);
            precise float _9776 = _9751 * _9775;
            precise float _9780 = _9670.w + mad(_9653.w, _9722, mad(_9637.w, _9721, ((_9624 == 0.0f) || _9734) ? 0.0f : _9732));
            precise float _9781 = _9670.x + mad(_9653.x, _9722, mad(_9637.x, _9721, ((_9622 == 0.0f) || _9734) ? 0.0f : _9737));
            precise float _9782 = _9670.y + mad(_9653.y, _9722, mad(_9637.y, _9721, ((_9623 == 0.0f) || _9734) ? 0.0f : _9741));
            float _9783 = asfloat(_9479);
            precise float _9784 = _9711 * _9783;
            float _9787 = (_9757 || (_9783 == 0.0f)) ? 0.0f : _9784;
            float _9788 = asfloat(_9478);
            precise float _9789 = _9711 * _9788;
            float _9792 = (_9757 || (_9788 == 0.0f)) ? 0.0f : _9789;
            precise float _9793 = 1.0f / _9780;
            float _9794 = asfloat(_9488 ? _9114 : _9477);
            precise float _9795 = _9711 * _9794;
            float _9799 = asfloat(_9488 ? _9110 : _9478);
            precise float _9800 = _9711 * _9799;
            float _9804 = asfloat(_9488 ? _9109 : _9479);
            precise float _9805 = _9711 * _9804;
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 512u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_375, _374)] = float4(_9760, _9792, _9787, 0.0f);
            precise float _9823 = 0.7153999805450439453125f * _9792;
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 448u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_375, _374)] = float4((_9757 || (_9794 == 0.0f)) ? 0.0f : _9795, (_9757 || (_9799 == 0.0f)) ? 0.0f : _9800, (_9757 || (_9804 == 0.0f)) ? 0.0f : _9805, 0.0f);
            float _9840 = asfloat(_9548);
            float _9841 = asfloat(_9549);
            float _9842 = asfloat(_9547);
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 320u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_375, _374)] = float4(_9840, _9841, _9842, 0.0f);
            precise float _9857 = _9781 * _9793;
            bool _9859 = _9793 == 0.0f;
            precise float _9862 = _9782 * _9793;
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 288u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_375, _374)] = float4((_9763 || (_9761 == 0.0f)) ? 0.0f : _9762, (_9763 || (_9770 == 0.0f)) ? 0.0f : _9771, (_9763 || (_9775 == 0.0f)) ? 0.0f : _9776, 0.0f);
            float _9899 = (((_9548 | _9549) & 2147483647u) == 0u) ? asfloat(_9548 & _9549) : max(_9840, _9841);
            uint _9901 = asuint(_9899);
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 480u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_375, _374)] = float4(mad(0.5f, ((_9781 == 0.0f) || _9859) ? 0.0f : _9857, _9717), mad(-0.5f, ((_9782 == 0.0f) || _9859) ? 0.0f : _9862, _9594), asfloat(_9578), ((_9550 == 0.0f) || (_9716 == 0.0f)) ? 0.0f : _9727);
            uint _9930 = asuint(asfloat(table_lists.Load<uint>((min((((_95 + 576u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
            float4 rmw0 = heap_rwtex2d(min((_9930), NULL_SLOT))[uint2(_375, _374)];
            heap_rwtex2d(min((_9930), NULL_SLOT))[uint2(_375, _374)] = float4((((897988541u | _9100) & 2147483647u) == 0u) ? asfloat(897988541u & _9100) : max(9.9999999747524270787835121154785e-07f, asfloat(_9100)), rmw0.yzw);
            uint _9949 = asuint(asfloat(table_lists.Load<uint>((min((((_95 + 416u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
            float4 _9952 = heap_rwtex2d(min((_9949), NULL_SLOT))[uint2(_375, _374)];
            heap_rwtex2d(min((_9949), NULL_SLOT))[uint2(_375, _374)] = float4(mad(_9952.x, (((_9901 | _9547) & 2147483647u) == 0u) ? asfloat(_9901 & _9547) : max(_9899, _9842), mad(0.07209999859333038330078125f, _9787, mad(0.2125000059604644775390625f, _9760, (_9792 == 0.0f) ? 0.0f : _9823))), _9952.yzw);
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 544u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_375, _374)] = 0.0f.xxxx;
            return;
        }
    }
}

[numthreads(8, 4, 1)]
void main(SPIRV_Cross_Input stage_input)
{
    gl_WorkGroupID = stage_input.gl_WorkGroupID;
    gl_LocalInvocationID = stage_input.gl_LocalInvocationID;
    comp_main();
}
