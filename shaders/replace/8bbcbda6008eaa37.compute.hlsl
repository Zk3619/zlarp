// 8bbcbda6008eaa37, compute: CS_Gather_Classified_2
// Restored host bindings. Dispatch-uniform descriptor and constant dword reads used by the main march
// are evaluated once into groupshared march_k, followed by one group barrier.

#include "view_heap_layout.hlsli"

static uint _787;
static bool _10357;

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
    uint p_714 = asuint(asfloat(table_lists.Load<uint>((min((((p_96 + 256u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_716 = (p_714 >> 31u) != 0u;
    uint p_717 = min(p_716 ? HEAP_VIEW_SLOT : p_714, NULL_SLOT);
    uint p_729 = p_716 ? (p_714 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(p_714, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint p_883 = asuint(asfloat(table_lists.Load<uint>((min((((p_96 + 3168u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_885 = (p_883 >> 31u) != 0u;
    uint p_886 = min(p_885 ? HEAP_VIEW_SLOT : p_883, NULL_SLOT);
    uint p_888 = p_885 ? (p_883 << 4u) : 0u;
    uint p_1889 = min((p_888 + 176u), 2147483584u) >> 2u;
    uint p_1906 = min((p_888 + 192u), 2147483584u) >> 2u;
    uint p_1918 = min((p_888 + 224u), 2147483584u) >> 2u;
    uint p_2046 = min((p_118 + 2592u), 2147483584u) >> 2u;
    uint p_2067 = min((p_118 + 1152u), 2147483584u) >> 2u;
    uint p_2211 = min((p_118 + 2624u), 2147483584u) >> 2u;
    uint p_2280 = min((p_118 + 2608u), 2147483584u) >> 2u;
    uint p_2346 = min((p_118 + 1968u), 2147483584u) >> 2u;
    uint p_2363 = min((p_118 + 1984u), 2147483584u) >> 2u;
    uint p_2413 = min((p_118 + 2000u), 2147483584u) >> 2u;
    uint p_2452 = min((p_118 + 2384u), 2147483584u) >> 2u;
    uint p_2473 = min((p_118 + 2976u), 2147483584u) >> 2u;
    uint p_2494 = min((p_118 + 2992u), 2147483584u) >> 2u;
    uint p_2515 = min((p_118 + 3008u), 2147483584u) >> 2u;
    uint p_2532 = min((p_118 + 3024u), 2147483584u) >> 2u;
    uint p_2553 = min((p_118 + 3040u), 2147483584u) >> 2u;
    uint p_2652 = min((p_118 + 2384u), 2147483584u) >> 2u;
    uint p_2673 = min((p_118 + 3088u), 2147483584u) >> 2u;
    uint p_2694 = min((p_118 + 3104u), 2147483584u) >> 2u;
    uint p_2715 = min((p_118 + 3120u), 2147483584u) >> 2u;
    uint p_2732 = min((p_118 + 3136u), 2147483584u) >> 2u;
    uint p_2753 = min((p_118 + 3152u), 2147483584u) >> 2u;
    uint p_2856 = min((p_118 + 2384u), 2147483584u) >> 2u;
    uint p_2876 = min((p_118 + 3200u), 2147483584u) >> 2u;
    uint p_2897 = min((p_118 + 3216u), 2147483584u) >> 2u;
    uint p_2917 = min((p_118 + 3232u), 2147483584u) >> 2u;
    uint p_2934 = min((p_118 + 3248u), 2147483584u) >> 2u;
    uint p_2955 = min((p_118 + 3264u), 2147483584u) >> 2u;
    uint p_3058 = min((p_118 + 2384u), 2147483584u) >> 2u;
    uint p_3079 = min((p_118 + 3312u), 2147483584u) >> 2u;
    uint p_3100 = min((p_118 + 3328u), 2147483584u) >> 2u;
    uint p_3121 = min((p_118 + 3344u), 2147483584u) >> 2u;
    uint p_3138 = min((p_118 + 3360u), 2147483584u) >> 2u;
    uint p_3159 = min((p_118 + 3376u), 2147483584u) >> 2u;
    uint p_3268 = min((p_118 + 656u), 2147483584u) >> 2u;
    uint p_3285 = min((p_118 + 848u), 2147483584u) >> 2u;
    uint p_3302 = min((p_118 + 944u), 2147483584u) >> 2u;
    uint p_3319 = min((p_118 + 1952u), 2147483584u) >> 2u;
    uint p_3439 = 1756u + p_266;
    uint p_3460 = min((p_118 + 2624u), 2147483584u) >> 2u;
    uint p_3481 = min((p_118 + 2032u), 2147483584u) >> 2u;
    uint p_3548 = min((p_118 + 528u), 2147483584u) >> 2u;
    uint p_3561 = min((p_118 + 544u), 2147483584u) >> 2u;
    uint p_3588 = 56u + p_196;
    uint p_3647 = min((p_118 + 624u), 2147483584u) >> 2u;
    uint p_3664 = min((p_118 + 720u), 2147483584u) >> 2u;
    uint p_3677 = min((p_118 + 816u), 2147483584u) >> 2u;
    uint p_3694 = min((p_118 + 912u), 2147483584u) >> 2u;
    uint p_3789 = min((p_118 + 496u), 2147483584u) >> 2u;
    uint p_3810 = min((p_118 + 512u), 2147483584u) >> 2u;
    uint p_3898 = min((p_118 + 480u), 2147483584u) >> 2u;
    uint p_4168 = asuint(asfloat(table_lists.Load<uint>((min((((p_95 + 608u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_4170 = (p_4168 >> 31u) != 0u;
    uint p_4171 = min(p_4170 ? HEAP_VIEW_SLOT : p_4168, NULL_SLOT);
    uint p_4173 = p_4170 ? (p_4168 << 4u) : 0u;
    uint p_4178 = min((p_4173 + 528u), 2147483584u) >> 2u;
    uint p_4198 = min((p_4173 + 544u), 2147483584u) >> 2u;
    uint p_4219 = min((p_4173 + 560u), 2147483584u) >> 2u;
    uint p_4334 = min((p_118 + 1088u), 2147483584u) >> 2u;
    uint p_4348 = min((p_118 + 2960u), 2147483584u) >> 2u;
    uint p_4411 = asuint(asfloat(table_lists.Load<uint>((min(((p_95 >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_4413 = (p_4411 >> 31u) != 0u;
    uint p_4414 = min(p_4413 ? HEAP_VIEW_SLOT : p_4411, NULL_SLOT);
    uint p_4426 = p_4413 ? (p_4411 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(p_4411, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint p_4427 = 272u + p_4426;
    uint p_4436 = 276u + p_4426;
    uint p_4445 = 280u + p_4426;
    uint p_4489 = min(p_4173, 2147483584u) >> 2u;
    uint p_4505 = min((p_4173 + 16u), 2147483584u) >> 2u;
    uint p_4521 = min((p_4173 + 32u), 2147483584u) >> 2u;
    uint p_4568 = min((p_4173 + 144u), 2147483584u) >> 2u;
    uint p_4584 = min((p_4173 + 160u), 2147483584u) >> 2u;
    uint p_4600 = min((p_4173 + 176u), 2147483584u) >> 2u;
    uint p_4616 = min((p_4173 + 192u), 2147483584u) >> 2u;
    uint p_4633 = min((p_4173 + 208u), 2147483584u) >> 2u;
    uint p_4652 = min((p_4173 + 224u), 2147483584u) >> 2u;
    uint p_4669 = min((p_4173 + 240u), 2147483584u) >> 2u;
    uint p_4685 = min((p_4173 + 256u), 2147483584u) >> 2u;
    uint p_4758 = 1324u + p_266;
    uint p_5032 = 1324u + p_266;
    uint p_5232 = 1324u + p_266;
    uint p_5582 = 1324u + p_266;
    uint p_5917 = 1024u + p_729;
    uint p_5926 = 1028u + p_729;
    uint p_5943 = asuint(asfloat(table_lists.Load<uint>((min((((p_96 + 192u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_5945 = (p_5943 >> 31u) != 0u;
    uint p_5946 = min(p_5945 ? HEAP_VIEW_SLOT : p_5943, NULL_SLOT);
    uint p_5958 = p_5945 ? (p_5943 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(p_5943, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint p_5959 = 8u + p_5958;
    uint p_5967 = 1996u + p_729;
    uint p_5976 = 2000u + p_729;
    uint p_5984 = 2004u + p_729;
    uint p_6043 = asuint(asfloat(table_lists.Load<uint>((min((((p_96 + 352u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool p_6045 = (p_6043 >> 31u) != 0u;
    uint p_6046 = min(p_6045 ? HEAP_VIEW_SLOT : p_6043, NULL_SLOT);
    uint p_6058 = p_6045 ? (p_6043 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(p_6043, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint p_6059 = 144u + p_6058;
    uint p_6067 = 148u + p_6058;
    uint p_6076 = 152u + p_6058;
    uint p_6085 = 156u + p_6058;
    uint p_6115 = min((p_118 + 1104u), 2147483584u) >> 2u;
    uint p_6191 = 240u + p_6058;
    uint p_6274 = 1012u + p_729;
    uint p_6491 = min((p_118 + 2368u), 2147483584u) >> 2u;
    uint p_6770 = min((p_118 + 1184u), 2147483584u) >> 2u;
    uint p_6896 = min((p_118 + 1968u), 2147483584u) >> 2u;
    uint p_6914 = min((p_118 + 1984u), 2147483584u) >> 2u;
    uint p_6984 = min((p_118 + 2384u), 2147483584u) >> 2u;
    uint p_7004 = min((p_118 + 2976u), 2147483584u) >> 2u;
    uint p_7020 = min((p_118 + 2992u), 2147483584u) >> 2u;
    uint p_7036 = min((p_118 + 3008u), 2147483584u) >> 2u;
    uint p_7052 = min((p_118 + 3024u), 2147483584u) >> 2u;
    uint p_7068 = min((p_118 + 3040u), 2147483584u) >> 2u;
    uint p_7170 = min((p_118 + 2384u), 2147483584u) >> 2u;
    uint p_7190 = min((p_118 + 3088u), 2147483584u) >> 2u;
    uint p_7206 = min((p_118 + 3104u), 2147483584u) >> 2u;
    uint p_7222 = min((p_118 + 3120u), 2147483584u) >> 2u;
    uint p_7238 = min((p_118 + 3136u), 2147483584u) >> 2u;
    uint p_7254 = min((p_118 + 3152u), 2147483584u) >> 2u;
    uint p_7360 = min((p_118 + 2384u), 2147483584u) >> 2u;
    uint p_7380 = min((p_118 + 3200u), 2147483584u) >> 2u;
    uint p_7396 = min((p_118 + 3216u), 2147483584u) >> 2u;
    uint p_7412 = min((p_118 + 3232u), 2147483584u) >> 2u;
    uint p_7428 = min((p_118 + 3248u), 2147483584u) >> 2u;
    uint p_7444 = min((p_118 + 3264u), 2147483584u) >> 2u;
    uint p_7550 = min((p_118 + 2384u), 2147483584u) >> 2u;
    uint p_7570 = min((p_118 + 3312u), 2147483584u) >> 2u;
    uint p_7586 = min((p_118 + 3328u), 2147483584u) >> 2u;
    uint p_7602 = min((p_118 + 3344u), 2147483584u) >> 2u;
    uint p_7618 = min((p_118 + 3360u), 2147483584u) >> 2u;
    uint p_7634 = min((p_118 + 3376u), 2147483584u) >> 2u;
    uint p_7741 = min((p_118 + 944u), 2147483584u) >> 2u;
    uint p_7903 = min((p_118 + 2080u), 2147483584u) >> 2u;
    uint p_7920 = min((p_118 + 2096u), 2147483584u) >> 2u;
    uint p_8060 = min((p_118 + 2176u), 2147483584u) >> 2u;
    uint p_8087 = min((p_118 + 2224u), 2147483584u) >> 2u;
    uint p_8108 = min((p_118 + 2240u), 2147483584u) >> 2u;
    uint p_8132 = min((p_118 + 2256u), 2147483584u) >> 2u;
    uint p_8185 = min((p_118 + 2192u), 2147483584u) >> 2u;
    uint p_8204 = min((p_118 + 2880u), 2147483584u) >> 2u;
    uint p_8351 = 1224u + p_266;
    uint p_8751 = min((p_118 + 2464u), 2147483584u) >> 2u;
    uint p_8772 = min((p_118 + 2480u), 2147483584u) >> 2u;
    uint p_8998 = 576u + p_729;
    march_k[0] = heap_bab(min((p_886), NULL_SLOT)).Load<uint>((min((p_888 + 80u), 2147483584u) >> 2u) * 4 + 0);
    march_k[1] = table_lists.Load<uint>((min((((p_96 + 2784u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[2] = table_lists.Load<uint>((min((((p_96 + 1280u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[3] = table_lists.Load<uint>((min((((p_96 + 2560u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[4] = table_lists.Load<uint>((min((((p_96 + 2944u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[5] = table_lists.Load<uint>((min((((p_96 + 2656u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[6] = heap_bab(min((p_886), NULL_SLOT)).Load<uint>((p_1889 + 1u) * 4 + 0);
    march_k[7] = heap_bab(min((p_886), NULL_SLOT)).Load<uint>((p_1889 + 2u) * 4 + 0);
    march_k[8] = heap_bab(min((p_886), NULL_SLOT)).Load<uint>((p_1889 + 3u) * 4 + 0);
    march_k[9] = heap_bab(min((p_886), NULL_SLOT)).Load<uint>((p_1906) * 4 + 0);
    march_k[10] = heap_bab(min((p_886), NULL_SLOT)).Load<uint>((p_1906 + 1u) * 4 + 0);
    march_k[11] = heap_bab(min((p_886), NULL_SLOT)).Load<uint>((p_1918) * 4 + 0);
    march_k[12] = heap_bab(min((p_886), NULL_SLOT)).Load<uint>((p_1918 + 1u) * 4 + 0);
    march_k[13] = heap_bab(min((p_886), NULL_SLOT)).Load<uint>((p_1918 + 2u) * 4 + 0);
    march_k[14] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2046) * 4 + 0);
    march_k[15] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2046 + 1u) * 4 + 0);
    march_k[16] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2046 + 2u) * 4 + 0);
    march_k[17] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2046 + 3u) * 4 + 0);
    march_k[18] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2067) * 4 + 0);
    march_k[19] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2067 + 1u) * 4 + 0);
    march_k[20] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((min((p_118 + 1008u), 2147483584u) >> 2u) * 4 + 0);
    march_k[21] = table_lists.Load<uint>((min((((p_96 + 832u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[22] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2211) * 4 + 0);
    march_k[23] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2211 + 1u) * 4 + 0);
    march_k[24] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2211 + 2u) * 4 + 0);
    march_k[25] = table_lists.Load<uint>((min((((p_96 + 768u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[26] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2280) * 4 + 0);
    march_k[27] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2280 + 1u) * 4 + 0);
    march_k[28] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2280 + 2u) * 4 + 0);
    march_k[29] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2280 + 3u) * 4 + 0);
    march_k[30] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2346) * 4 + 0);
    march_k[31] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2346 + 1u) * 4 + 0);
    march_k[32] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2346 + 2u) * 4 + 0);
    march_k[33] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2363) * 4 + 0);
    march_k[34] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2363 + 1u) * 4 + 0);
    march_k[35] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2363 + 2u) * 4 + 0);
    march_k[36] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2413) * 4 + 0);
    march_k[37] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2413 + 1u) * 4 + 0);
    march_k[38] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2413 + 2u) * 4 + 0);
    march_k[39] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2452) * 4 + 0);
    march_k[40] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2452 + 1u) * 4 + 0);
    march_k[41] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2452 + 2u) * 4 + 0);
    march_k[42] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2452 + 3u) * 4 + 0);
    march_k[43] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2473) * 4 + 0);
    march_k[44] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2473 + 1u) * 4 + 0);
    march_k[45] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2473 + 2u) * 4 + 0);
    march_k[46] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2473 + 3u) * 4 + 0);
    march_k[47] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2494) * 4 + 0);
    march_k[48] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2494 + 1u) * 4 + 0);
    march_k[49] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2494 + 2u) * 4 + 0);
    march_k[50] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2494 + 3u) * 4 + 0);
    march_k[51] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2515) * 4 + 0);
    march_k[52] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2515 + 2u) * 4 + 0);
    march_k[53] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2515 + 3u) * 4 + 0);
    march_k[54] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2532) * 4 + 0);
    march_k[55] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2532 + 1u) * 4 + 0);
    march_k[56] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2532 + 2u) * 4 + 0);
    march_k[57] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2532 + 3u) * 4 + 0);
    march_k[58] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2553) * 4 + 0);
    march_k[59] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2553 + 1u) * 4 + 0);
    march_k[60] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2553 + 2u) * 4 + 0);
    march_k[61] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2553 + 3u) * 4 + 0);
    march_k[62] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2652) * 4 + 0);
    march_k[63] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2652 + 1u) * 4 + 0);
    march_k[64] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2652 + 2u) * 4 + 0);
    march_k[65] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2652 + 3u) * 4 + 0);
    march_k[66] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2673) * 4 + 0);
    march_k[67] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2673 + 1u) * 4 + 0);
    march_k[68] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2673 + 2u) * 4 + 0);
    march_k[69] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2673 + 3u) * 4 + 0);
    march_k[70] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2694) * 4 + 0);
    march_k[71] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2694 + 1u) * 4 + 0);
    march_k[72] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2694 + 2u) * 4 + 0);
    march_k[73] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2694 + 3u) * 4 + 0);
    march_k[74] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2715) * 4 + 0);
    march_k[75] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2715 + 2u) * 4 + 0);
    march_k[76] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2715 + 3u) * 4 + 0);
    march_k[77] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2732) * 4 + 0);
    march_k[78] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2732 + 1u) * 4 + 0);
    march_k[79] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2732 + 2u) * 4 + 0);
    march_k[80] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2732 + 3u) * 4 + 0);
    march_k[81] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2753) * 4 + 0);
    march_k[82] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2753 + 1u) * 4 + 0);
    march_k[83] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2753 + 2u) * 4 + 0);
    march_k[84] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2753 + 3u) * 4 + 0);
    march_k[85] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2856) * 4 + 0);
    march_k[86] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2856 + 1u) * 4 + 0);
    march_k[87] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2856 + 2u) * 4 + 0);
    march_k[88] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2856 + 3u) * 4 + 0);
    march_k[89] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2876) * 4 + 0);
    march_k[90] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2876 + 1u) * 4 + 0);
    march_k[91] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2876 + 2u) * 4 + 0);
    march_k[92] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2876 + 3u) * 4 + 0);
    march_k[93] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2897) * 4 + 0);
    march_k[94] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2897 + 1u) * 4 + 0);
    march_k[95] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2897 + 2u) * 4 + 0);
    march_k[96] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2897 + 3u) * 4 + 0);
    march_k[97] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2917) * 4 + 0);
    march_k[98] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2917 + 2u) * 4 + 0);
    march_k[99] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2917 + 3u) * 4 + 0);
    march_k[100] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2934) * 4 + 0);
    march_k[101] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2934 + 1u) * 4 + 0);
    march_k[102] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2934 + 2u) * 4 + 0);
    march_k[103] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2934 + 3u) * 4 + 0);
    march_k[104] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2955) * 4 + 0);
    march_k[105] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2955 + 1u) * 4 + 0);
    march_k[106] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2955 + 2u) * 4 + 0);
    march_k[107] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_2955 + 3u) * 4 + 0);
    march_k[108] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3058) * 4 + 0);
    march_k[109] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3058 + 1u) * 4 + 0);
    march_k[110] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3058 + 2u) * 4 + 0);
    march_k[111] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3058 + 3u) * 4 + 0);
    march_k[112] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3079) * 4 + 0);
    march_k[113] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3079 + 1u) * 4 + 0);
    march_k[114] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3079 + 2u) * 4 + 0);
    march_k[115] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3079 + 3u) * 4 + 0);
    march_k[116] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3100) * 4 + 0);
    march_k[117] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3100 + 1u) * 4 + 0);
    march_k[118] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3100 + 2u) * 4 + 0);
    march_k[119] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3100 + 3u) * 4 + 0);
    march_k[120] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3121) * 4 + 0);
    march_k[121] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3121 + 2u) * 4 + 0);
    march_k[122] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3121 + 3u) * 4 + 0);
    march_k[123] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3138) * 4 + 0);
    march_k[124] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3138 + 1u) * 4 + 0);
    march_k[125] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3138 + 2u) * 4 + 0);
    march_k[126] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3138 + 3u) * 4 + 0);
    march_k[127] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3159) * 4 + 0);
    march_k[128] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3159 + 1u) * 4 + 0);
    march_k[129] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3159 + 2u) * 4 + 0);
    march_k[130] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3159 + 3u) * 4 + 0);
    march_k[131] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3268) * 4 + 0);
    march_k[132] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3268 + 1u) * 4 + 0);
    march_k[133] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3268 + 2u) * 4 + 0);
    march_k[134] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3285) * 4 + 0);
    march_k[135] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3285 + 1u) * 4 + 0);
    march_k[136] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3285 + 2u) * 4 + 0);
    march_k[137] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3302) * 4 + 0);
    march_k[138] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3302 + 1u) * 4 + 0);
    march_k[139] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3302 + 2u) * 4 + 0);
    march_k[140] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3319) * 4 + 0);
    march_k[141] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3319 + 1u) * 4 + 0);
    march_k[142] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3319 + 2u) * 4 + 0);
    march_k[143] = heap_bab(min((p_254), NULL_SLOT)).Load<uint>((min(((p_3439 < p_266) ? 1756u : p_3439), 2147483584u) >> 2u) * 4 + 0);
    march_k[144] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>(((min((p_118 + 1968u), 2147483584u) >> 2u) + 3u) * 4 + 0);
    march_k[145] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3460) * 4 + 0);
    march_k[146] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3460 + 1u) * 4 + 0);
    march_k[147] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3481) * 4 + 0);
    march_k[148] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3481 + 1u) * 4 + 0);
    march_k[149] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3481 + 2u) * 4 + 0);
    march_k[150] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>(((min((p_118 + 2640u), 2147483584u) >> 2u) + 2u) * 4 + 0);
    march_k[151] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3548) * 4 + 0);
    march_k[152] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3548 + 1u) * 4 + 0);
    march_k[153] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3561) * 4 + 0);
    march_k[154] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3561 + 1u) * 4 + 0);
    march_k[155] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>(((min((p_118 + 2672u), 2147483584u) >> 2u) + 3u) * 4 + 0);
    march_k[156] = table_lists.Load<uint>((min((((p_96 + 800u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[157] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((min((p_118 + 2864u), 2147483584u) >> 2u) * 4 + 0);
    march_k[158] = heap_bab(min((p_182), NULL_SLOT)).Load<uint>((min(((p_3588 < p_196) ? 56u : p_3588), 2147483584u) >> 2u) * 4 + 0);
    march_k[159] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3647) * 4 + 0);
    march_k[160] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3647 + 1u) * 4 + 0);
    march_k[161] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3647 + 2u) * 4 + 0);
    march_k[162] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3664) * 4 + 0);
    march_k[163] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3664 + 1u) * 4 + 0);
    march_k[164] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3677) * 4 + 0);
    march_k[165] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3677 + 1u) * 4 + 0);
    march_k[166] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3677 + 2u) * 4 + 0);
    march_k[167] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3694) * 4 + 0);
    march_k[168] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3694 + 1u) * 4 + 0);
    march_k[169] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3694 + 2u) * 4 + 0);
    march_k[170] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3789) * 4 + 0);
    march_k[171] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3789 + 1u) * 4 + 0);
    march_k[172] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3789 + 2u) * 4 + 0);
    march_k[173] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3789 + 3u) * 4 + 0);
    march_k[174] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3810) * 4 + 0);
    march_k[175] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3810 + 1u) * 4 + 0);
    march_k[176] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3810 + 2u) * 4 + 0);
    march_k[177] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3810 + 3u) * 4 + 0);
    march_k[178] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3898 + 2u) * 4 + 0);
    march_k[179] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_3898 + 3u) * 4 + 0);
    march_k[180] = table_lists.Load<uint>((min((((p_96 + 1376u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[181] = table_lists.Load<uint>((min((((p_95 + 608u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[182] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4178) * 4 + 0);
    march_k[183] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4178 + 1u) * 4 + 0);
    march_k[184] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4178 + 2u) * 4 + 0);
    march_k[185] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4178 + 3u) * 4 + 0);
    march_k[186] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4198) * 4 + 0);
    march_k[187] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4198 + 1u) * 4 + 0);
    march_k[188] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4198 + 2u) * 4 + 0);
    march_k[189] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4198 + 3u) * 4 + 0);
    march_k[190] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4219) * 4 + 0);
    march_k[191] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4219 + 1u) * 4 + 0);
    march_k[192] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4219 + 2u) * 4 + 0);
    march_k[193] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4219 + 3u) * 4 + 0);
    march_k[194] = table_lists.Load<uint>((min((((p_96 + 2048u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[195] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_4334 + 1u) * 4 + 0);
    march_k[196] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_4334 + 2u) * 4 + 0);
    march_k[197] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_4348 + 2u) * 4 + 0);
    march_k[198] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_4348 + 3u) * 4 + 0);
    march_k[199] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>(((min((p_4173 + 48u), 2147483584u) >> 2u) + 3u) * 4 + 0);
    march_k[200] = table_lists.Load<uint>((min(((p_95 >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[201] = view_shifts.Load<uint>((min((min(p_4411, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[202] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>(((min((p_4173 + 448u), 2147483584u) >> 2u) + 1u) * 4 + 0);
    march_k[203] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>(((min((p_4173 + 368u), 2147483584u) >> 2u) + 2u) * 4 + 0);
    march_k[204] = heap_bab(min((p_4414), NULL_SLOT)).Load<uint>((min(((p_4436 < p_4426) ? 276u : p_4436), 2147483584u) >> 2u) * 4 + 0);
    march_k[205] = heap_bab(min((p_4414), NULL_SLOT)).Load<uint>((min(((p_4427 < p_4426) ? 272u : p_4427), 2147483584u) >> 2u) * 4 + 0);
    march_k[206] = heap_bab(min((p_4414), NULL_SLOT)).Load<uint>((min(((p_4445 < p_4426) ? 280u : p_4445), 2147483584u) >> 2u) * 4 + 0);
    march_k[207] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4489) * 4 + 0);
    march_k[208] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4489 + 1u) * 4 + 0);
    march_k[209] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4489 + 2u) * 4 + 0);
    march_k[210] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4505) * 4 + 0);
    march_k[211] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4505 + 1u) * 4 + 0);
    march_k[212] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4505 + 2u) * 4 + 0);
    march_k[213] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4521) * 4 + 0);
    march_k[214] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4521 + 1u) * 4 + 0);
    march_k[215] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4521 + 2u) * 4 + 0);
    march_k[216] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4568) * 4 + 0);
    march_k[217] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4568 + 1u) * 4 + 0);
    march_k[218] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4568 + 2u) * 4 + 0);
    march_k[219] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4584) * 4 + 0);
    march_k[220] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4584 + 1u) * 4 + 0);
    march_k[221] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4584 + 2u) * 4 + 0);
    march_k[222] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4600) * 4 + 0);
    march_k[223] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4600 + 1u) * 4 + 0);
    march_k[224] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4600 + 2u) * 4 + 0);
    march_k[225] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4616) * 4 + 0);
    march_k[226] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4616 + 1u) * 4 + 0);
    march_k[227] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4616 + 2u) * 4 + 0);
    march_k[228] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4633) * 4 + 0);
    march_k[229] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4633 + 1u) * 4 + 0);
    march_k[230] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4633 + 2u) * 4 + 0);
    march_k[231] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4652) * 4 + 0);
    march_k[232] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4652 + 1u) * 4 + 0);
    march_k[233] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4652 + 2u) * 4 + 0);
    march_k[234] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4669) * 4 + 0);
    march_k[235] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4669 + 1u) * 4 + 0);
    march_k[236] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4669 + 2u) * 4 + 0);
    march_k[237] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4685) * 4 + 0);
    march_k[238] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4685 + 1u) * 4 + 0);
    march_k[239] = heap_bab(min((p_4171), NULL_SLOT)).Load<uint>((p_4685 + 2u) * 4 + 0);
    march_k[240] = heap_bab(min((p_254), NULL_SLOT)).Load<uint>((min(((p_4758 < p_266) ? 1324u : p_4758), 2147483584u) >> 2u) * 4 + 0);
    march_k[241] = heap_bab(min((p_254), NULL_SLOT)).Load<uint>((min(((p_5032 < p_266) ? 1324u : p_5032), 2147483584u) >> 2u) * 4 + 0);
    march_k[242] = heap_bab(min((p_254), NULL_SLOT)).Load<uint>((min(((p_5232 < p_266) ? 1324u : p_5232), 2147483584u) >> 2u) * 4 + 0);
    march_k[243] = table_lists.Load<uint>((min((((p_96 + 1600u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[244] = table_lists.Load<uint>((min((((p_96 + 1344u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[245] = table_lists.Load<uint>((min((((p_96 + 640u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[246] = heap_bab(min((p_254), NULL_SLOT)).Load<uint>((min(((p_5582 < p_266) ? 1324u : p_5582), 2147483584u) >> 2u) * 4 + 0);
    march_k[247] = table_lists.Load<uint>((min((((p_96 + 2144u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[248] = heap_bab(min((p_717), NULL_SLOT)).Load<uint>((min(((p_5917 < p_729) ? 1024u : p_5917), 2147483584u) >> 2u) * 4 + 0);
    march_k[249] = table_lists.Load<uint>((min((((p_96 + 192u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[250] = view_shifts.Load<uint>((min((min(p_5943, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[251] = heap_bab(min((p_5946), NULL_SLOT)).Load<uint>((min(((p_5959 < p_5958) ? 8u : p_5959), 2147483584u) >> 2u) * 4 + 0);
    march_k[252] = heap_bab(min((p_717), NULL_SLOT)).Load<uint>((min(((p_5984 < p_729) ? 2004u : p_5984), 2147483584u) >> 2u) * 4 + 0);
    march_k[253] = heap_bab(min((p_717), NULL_SLOT)).Load<uint>((min(((p_5967 < p_729) ? 1996u : p_5967), 2147483584u) >> 2u) * 4 + 0);
    march_k[254] = heap_bab(min((p_717), NULL_SLOT)).Load<uint>((min(((p_5976 < p_729) ? 2000u : p_5976), 2147483584u) >> 2u) * 4 + 0);
    march_k[255] = table_lists.Load<uint>((min((((p_96 + 992u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[256] = table_lists.Load<uint>((min((((p_96 + 1152u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[257] = table_lists.Load<uint>((min((((p_96 + 352u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[258] = view_shifts.Load<uint>((min((min(p_6043, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[259] = heap_bab(min((p_6046), NULL_SLOT)).Load<uint>((min(((p_6059 < p_6058) ? 144u : p_6059), 2147483584u) >> 2u) * 4 + 0);
    march_k[260] = heap_bab(min((p_6046), NULL_SLOT)).Load<uint>((min(((p_6067 < p_6058) ? 148u : p_6067), 2147483584u) >> 2u) * 4 + 0);
    march_k[261] = heap_bab(min((p_6046), NULL_SLOT)).Load<uint>((min(((p_6076 < p_6058) ? 152u : p_6076), 2147483584u) >> 2u) * 4 + 0);
    march_k[262] = heap_bab(min((p_6046), NULL_SLOT)).Load<uint>((min(((p_6085 < p_6058) ? 156u : p_6085), 2147483584u) >> 2u) * 4 + 0);
    march_k[263] = table_lists.Load<uint>((min((((p_96 + 2848u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[264] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6115) * 4 + 0);
    march_k[265] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6115 + 1u) * 4 + 0);
    march_k[266] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6115 + 2u) * 4 + 0);
    march_k[267] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6115 + 3u) * 4 + 0);
    march_k[268] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>(((min((p_118 + 2144u), 2147483584u) >> 2u) + 3u) * 4 + 0);
    march_k[269] = heap_bab(min((p_6046), NULL_SLOT)).Load<uint>((min(((p_6191 < p_6058) ? 240u : p_6191), 2147483584u) >> 2u) * 4 + 0);
    march_k[270] = heap_bab(min((p_717), NULL_SLOT)).Load<uint>((min(((p_5926 < p_729) ? 1028u : p_5926), 2147483584u) >> 2u) * 4 + 0);
    march_k[271] = heap_bab(min((p_5946), NULL_SLOT)).Load<uint>((min(p_5958, 2147483584u) >> 2u) * 4 + 0);
    march_k[272] = heap_bab(min((p_717), NULL_SLOT)).Load<uint>((min(((p_6274 < p_729) ? 1012u : p_6274), 2147483584u) >> 2u) * 4 + 0);
    march_k[273] = table_lists.Load<uint>((min((((p_96 + 2528u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[274] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>(((min((p_118 + 2576u), 2147483584u) >> 2u) + 2u) * 4 + 0);
    march_k[275] = table_lists.Load<uint>((min((((p_96 + 3104u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[276] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6491 + 2u) * 4 + 0);
    march_k[277] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6491 + 3u) * 4 + 0);
    march_k[278] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6770) * 4 + 0);
    march_k[279] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6770 + 1u) * 4 + 0);
    march_k[280] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6770 + 2u) * 4 + 0);
    march_k[281] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((min((p_118 + 3072u), 2147483584u) >> 2u) * 4 + 0);
    march_k[282] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((min((p_118 + 3184u), 2147483584u) >> 2u) * 4 + 0);
    march_k[283] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((min((p_118 + 3296u), 2147483584u) >> 2u) * 4 + 0);
    march_k[284] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((min((p_118 + 3408u), 2147483584u) >> 2u) * 4 + 0);
    march_k[285] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6896) * 4 + 0);
    march_k[286] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6896 + 1u) * 4 + 0);
    march_k[287] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6896 + 2u) * 4 + 0);
    march_k[288] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6914) * 4 + 0);
    march_k[289] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6914 + 1u) * 4 + 0);
    march_k[290] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6914 + 2u) * 4 + 0);
    march_k[291] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6984) * 4 + 0);
    march_k[292] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6984 + 1u) * 4 + 0);
    march_k[293] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6984 + 2u) * 4 + 0);
    march_k[294] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_6984 + 3u) * 4 + 0);
    march_k[295] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7004) * 4 + 0);
    march_k[296] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7004 + 1u) * 4 + 0);
    march_k[297] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7004 + 3u) * 4 + 0);
    march_k[298] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7020) * 4 + 0);
    march_k[299] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7020 + 1u) * 4 + 0);
    march_k[300] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7020 + 3u) * 4 + 0);
    march_k[301] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7036) * 4 + 0);
    march_k[302] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7036 + 2u) * 4 + 0);
    march_k[303] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7036 + 3u) * 4 + 0);
    march_k[304] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7052) * 4 + 0);
    march_k[305] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7052 + 1u) * 4 + 0);
    march_k[306] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7052 + 3u) * 4 + 0);
    march_k[307] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7068) * 4 + 0);
    march_k[308] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7068 + 1u) * 4 + 0);
    march_k[309] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7068 + 3u) * 4 + 0);
    march_k[310] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7170) * 4 + 0);
    march_k[311] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7170 + 1u) * 4 + 0);
    march_k[312] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7170 + 2u) * 4 + 0);
    march_k[313] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7170 + 3u) * 4 + 0);
    march_k[314] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7190) * 4 + 0);
    march_k[315] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7190 + 1u) * 4 + 0);
    march_k[316] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7190 + 3u) * 4 + 0);
    march_k[317] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7206) * 4 + 0);
    march_k[318] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7206 + 1u) * 4 + 0);
    march_k[319] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7206 + 3u) * 4 + 0);
    march_k[320] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7222) * 4 + 0);
    march_k[321] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7222 + 2u) * 4 + 0);
    march_k[322] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7222 + 3u) * 4 + 0);
    march_k[323] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7238) * 4 + 0);
    march_k[324] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7238 + 1u) * 4 + 0);
    march_k[325] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7238 + 3u) * 4 + 0);
    march_k[326] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7254) * 4 + 0);
    march_k[327] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7254 + 1u) * 4 + 0);
    march_k[328] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7254 + 3u) * 4 + 0);
    march_k[329] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7360) * 4 + 0);
    march_k[330] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7360 + 1u) * 4 + 0);
    march_k[331] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7360 + 2u) * 4 + 0);
    march_k[332] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7360 + 3u) * 4 + 0);
    march_k[333] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7380) * 4 + 0);
    march_k[334] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7380 + 1u) * 4 + 0);
    march_k[335] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7380 + 3u) * 4 + 0);
    march_k[336] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7396) * 4 + 0);
    march_k[337] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7396 + 1u) * 4 + 0);
    march_k[338] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7396 + 3u) * 4 + 0);
    march_k[339] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7412) * 4 + 0);
    march_k[340] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7412 + 2u) * 4 + 0);
    march_k[341] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7412 + 3u) * 4 + 0);
    march_k[342] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7428) * 4 + 0);
    march_k[343] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7428 + 1u) * 4 + 0);
    march_k[344] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7428 + 3u) * 4 + 0);
    march_k[345] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7444) * 4 + 0);
    march_k[346] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7444 + 1u) * 4 + 0);
    march_k[347] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7444 + 3u) * 4 + 0);
    march_k[348] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7550) * 4 + 0);
    march_k[349] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7550 + 1u) * 4 + 0);
    march_k[350] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7550 + 2u) * 4 + 0);
    march_k[351] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7550 + 3u) * 4 + 0);
    march_k[352] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7570) * 4 + 0);
    march_k[353] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7570 + 1u) * 4 + 0);
    march_k[354] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7570 + 3u) * 4 + 0);
    march_k[355] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7586) * 4 + 0);
    march_k[356] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7586 + 1u) * 4 + 0);
    march_k[357] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7586 + 3u) * 4 + 0);
    march_k[358] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7602) * 4 + 0);
    march_k[359] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7602 + 2u) * 4 + 0);
    march_k[360] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7602 + 3u) * 4 + 0);
    march_k[361] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7618) * 4 + 0);
    march_k[362] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7618 + 1u) * 4 + 0);
    march_k[363] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7618 + 3u) * 4 + 0);
    march_k[364] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7634) * 4 + 0);
    march_k[365] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7634 + 1u) * 4 + 0);
    march_k[366] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7634 + 3u) * 4 + 0);
    march_k[367] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7741) * 4 + 0);
    march_k[368] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7741 + 1u) * 4 + 0);
    march_k[369] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7741 + 2u) * 4 + 0);
    march_k[370] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7903) * 4 + 0);
    march_k[371] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7903 + 1u) * 4 + 0);
    march_k[372] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7903 + 2u) * 4 + 0);
    march_k[373] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7920) * 4 + 0);
    march_k[374] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7920 + 1u) * 4 + 0);
    march_k[375] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_7920 + 2u) * 4 + 0);
    march_k[376] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8060) * 4 + 0);
    march_k[377] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8060 + 1u) * 4 + 0);
    march_k[378] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8060 + 2u) * 4 + 0);
    march_k[379] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8087) * 4 + 0);
    march_k[380] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8087 + 1u) * 4 + 0);
    march_k[381] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8087 + 2u) * 4 + 0);
    march_k[382] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8087 + 3u) * 4 + 0);
    march_k[383] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8108) * 4 + 0);
    march_k[384] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8108 + 1u) * 4 + 0);
    march_k[385] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8108 + 2u) * 4 + 0);
    march_k[386] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8108 + 3u) * 4 + 0);
    march_k[387] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>(((min((p_118 + 2208u), 2147483584u) >> 2u) + 2u) * 4 + 0);
    march_k[388] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8132) * 4 + 0);
    march_k[389] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8132 + 1u) * 4 + 0);
    march_k[390] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8132 + 2u) * 4 + 0);
    march_k[391] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8132 + 3u) * 4 + 0);
    march_k[392] = table_lists.Load<uint>((min((((p_96 + 2112u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[393] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8185 + 1u) * 4 + 0);
    march_k[394] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8185 + 2u) * 4 + 0);
    march_k[395] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8185 + 3u) * 4 + 0);
    march_k[396] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8204 + 1u) * 4 + 0);
    march_k[397] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8204 + 2u) * 4 + 0);
    march_k[398] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8204 + 3u) * 4 + 0);
    march_k[399] = heap_bab(min((p_254), NULL_SLOT)).Load<uint>((min(((p_8351 < p_266) ? 1224u : p_8351), 2147483584u) >> 2u) * 4 + 0);
    march_k[400] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8751) * 4 + 0);
    march_k[401] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8751 + 1u) * 4 + 0);
    march_k[402] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8751 + 2u) * 4 + 0);
    march_k[403] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8751 + 3u) * 4 + 0);
    march_k[404] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8772) * 4 + 0);
    march_k[405] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8772 + 1u) * 4 + 0);
    march_k[406] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8772 + 2u) * 4 + 0);
    march_k[407] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((p_8772 + 3u) * 4 + 0);
    march_k[408] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>(((min((p_118 + 2496u), 2147483584u) >> 2u) + 2u) * 4 + 0);
    march_k[409] = heap_bab(min((p_115), NULL_SLOT)).Load<uint>((min((p_118 + 2512u), 2147483584u) >> 2u) * 4 + 0);
    march_k[410] = table_lists.Load<uint>((min((((p_96 + 1120u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[411] = table_lists.Load<uint>((min((((p_96 + 1696u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0);
    march_k[412] = heap_bab(min((p_717), NULL_SLOT)).Load<uint>((min(((p_8998 < p_729) ? 576u : p_8998), 2147483584u) >> 2u) * 4 + 0);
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
    uint _343 = asuint(asfloat(heap_bab(min((_254), NULL_SLOT)).Load<uint>((min(((_267 < _266) ? 900u : _267), 2147483584u) >> 2u) * 4 + 0))) + 4294967295u;
    uint _346 = asuint(asfloat(heap_bab(min((_254), NULL_SLOT)).Load<uint>((min(((_277 < _266) ? 904u : _277), 2147483584u) >> 2u) * 4 + 0))) + 4294967295u;
    uint _364 = (asuint(heap_buf(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 32u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).Load(min((((asuint(_165.x) * asuint(_165.y)) << 1u) + (gl_WorkGroupID.x + _87.w)), 134217727u)).x));
    uint _373 = (((_364 >> 8u) & 255u) << 2u) + gl_LocalInvocationID.y;
    uint _374 = ((_364 << 3u) & 2040u) + gl_LocalInvocationID.x;
    uint _375 = _373 << 1u;
    uint _385 = asuint(asfloat(table_lists.Load<uint>((min((((_95 + 160u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    float4 _389 = heap_tex2d(min((_385), NULL_SLOT)).Load(int3(uint2(_374, _373), 0u));
    float _392 = _389.y;
    uint _393 = asuint(_392);
    uint _394 = _374 << 1u;
    uint _408 = uint((2863311531ull * uint64_t(_374)) >> 32ull) >> 1u;
    uint _409 = uint((2863311531ull * uint64_t(_373)) >> 32ull) >> 1u;
    uint _411 = (_408 << 1u) + _408;
    uint _413 = (_409 << 1u) + _409;
    uint _414 = 1u + _411;
    float4 _415 = heap_tex2d(min((_385), NULL_SLOT)).Load(int3(uint2(_411, _413), 0u));
    float _417 = _415.y;
    uint _419 = 2u + _411;
    uint _420 = 1u + _413;
    uint _421 = 2u + _413;
    float4 _422 = heap_tex2d(min((_385), NULL_SLOT)).Load(int3(uint2(_414, _413), 0u));
    float _424 = _422.y;
    uint _425 = asuint(_424);
    float4 _426 = heap_tex2d(min((_385), NULL_SLOT)).Load(int3(uint2(_419, _413), 0u));
    float _428 = _426.y;
    uint _429 = asuint(_428);
    float4 _430 = heap_tex2d(min((_385), NULL_SLOT)).Load(int3(uint2(_411, _420), 0u));
    float _432 = _430.y;
    uint _433 = asuint(_432);
    float4 _434 = heap_tex2d(min((_385), NULL_SLOT)).Load(int3(uint2(_414, _420), 0u));
    float _436 = _434.y;
    uint _437 = asuint(_436);
    uint _438 = uint(_389.x);
    bool _440 = 2u == _438;
    bool _441 = 3u == _438;
    uint _445 = (_441 || _440) ? (1u | _375) : _375;
    float4 _446 = heap_tex2d(min((_385), NULL_SLOT)).Load(int3(uint2(_411, _421), 0u));
    float _448 = _446.y;
    uint _449 = asuint(_448);
    float4 _450 = heap_tex2d(min((_385), NULL_SLOT)).Load(int3(uint2(_419, _420), 0u));
    float _452 = _450.y;
    uint _453 = asuint(_452);
    float4 _454 = heap_tex2d(min((_385), NULL_SLOT)).Load(int3(uint2(_414, _421), 0u));
    float _456 = _454.y;
    uint _457 = asuint(_456);
    uint _458 = _441 ? _394 : ((_440 || (1u == _438)) ? (1u | _394) : _394);
    float4 _460 = heap_tex2d(min((_385), NULL_SLOT)).Load(int3(uint2(_419, _421), 0u));
    float _462 = _460.y;
    uint _463 = asuint(_462);
    float _469 = ((asuint(_417) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _417);
    uint _470 = asuint(_469);
    precise float _472 = 0.5f + float(_445);
    float _480 = (((_470 | _425) & 2147483647u) == 0u) ? asfloat(_470 & _425) : max(_469, _424);
    uint _482 = asuint(_480);
    float _488 = (((_482 | _429) & 2147483647u) == 0u) ? asfloat(_482 & _429) : max(_480, _428);
    uint _489 = asuint(_488);
    precise float _490 = 0.5f + float(_458);
    precise float _491 = _133.y * _472;
    float _498 = (((_489 | _433) & 2147483647u) == 0u) ? asfloat(_489 & _433) : max(_488, _432);
    uint _500 = asuint(_498);
    float _506 = (((_500 | _437) & 2147483647u) == 0u) ? asfloat(_500 & _437) : max(_498, _436);
    uint _507 = asuint(_506);
    precise float _508 = _133.x * _490;
    precise float _509 = asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_233 < _196) ? 72u : _233), 2147483584u) >> 2u) * 4 + 0)) * _491;
    precise float _510 = asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_224 < _196) ? 68u : _224), 2147483584u) >> 2u) * 4 + 0)) * _508;
    uint _511 = uint(_509);
    float _512 = mad(_508, 2.0f, -1.0f);
    uint _515 = uint(_510);
    uint _516 = _511 >> 4u;
    float _545 = (((_507 | _453) & 2147483647u) == 0u) ? asfloat(_507 & _453) : max(_506, _452);
    uint _547 = asuint(_545);
    float _553 = (((_547 | _449) & 2147483647u) == 0u) ? asfloat(_547 & _449) : max(_545, _448);
    uint _554 = asuint(_553);
    float _555 = mad(_491, -2.0f, 1.0f);
    float _564 = (((_554 | _457) & 2147483647u) == 0u) ? asfloat(_554 & _457) : max(_553, _456);
    uint _566 = asuint(_564);
    bool _578 = _392 == ((((_566 | _463) & 2147483647u) == 0u) ? asfloat(_566 & _463) : max(_564, _462));
    float _579 = mad(asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_287 < _196) ? 16u : _287), 2147483584u) >> 2u) * 4 + 0)), _512, mad(_555, asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_296 < _196) ? 20u : _296), 2147483584u) >> 2u) * 4 + 0)), asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_305 < _196) ? 24u : _305), 2147483584u) >> 2u) * 4 + 0))));
    float _580 = mad(asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_314 < _196) ? 28u : _314), 2147483584u) >> 2u) * 4 + 0)), _512, mad(_555, asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_323 < _196) ? 32u : _323), 2147483584u) >> 2u) * 4 + 0)), asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_332 < _196) ? 36u : _332), 2147483584u) >> 2u) * 4 + 0))));
    float _581 = mad(asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_197 < _196) ? 40u : _197), 2147483584u) >> 2u) * 4 + 0)), _512, mad(_555, asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_206 < _196) ? 44u : _206), 2147483584u) >> 2u) * 4 + 0)), asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_215 < _196) ? 48u : _215), 2147483584u) >> 2u) * 4 + 0))));
    uint _661;
    if (0u != (heap_tex2du(min((asuint(asfloat(table_lists.Load<uint>((min((((_96 + 2272u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).Load(int3(uint2((_343 < _515) ? _343 : _515, (_346 < _516) ? _346 : _516), 0u)).x & (1u << ((15u & _511) & 31u))))
    {
        float4 _600 = heap_tex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 128u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).GatherRed(samp0, float2(_508, _491));
        float _601 = _600.x;
        float _603 = _600.y;
        float _605 = _600.z;
        float _607 = _600.w;
        uint _610 = asuint(_601) | asuint(_603);
        float _614 = ((_610 & 2147483647u) == 0u) ? asfloat(_610) : min(_601, _603);
        uint _617 = asuint(_614) | asuint(_605);
        float _621 = ((_617 & 2147483647u) == 0u) ? asfloat(_617) : min(_614, _605);
        uint _624 = asuint(_621) | asuint(_607);
        float _628 = ((_624 & 2147483647u) == 0u) ? asfloat(_624) : min(_621, _607);
        uint _10355;
        if (0.0f < _628)
        {
            uint _630 = 8u + _196;
            float _637 = asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_630 < _196) ? 8u : _630), 2147483584u) >> 2u) * 4 + 0));
            uint _638 = 12u + _196;
            precise float _647 = asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_638 < _196) ? 12u : _638), 2147483584u) >> 2u) * 4 + 0)) + 1.0f;
            precise float _648 = _647 - _628;
            precise float _649 = 1.0f / _648;
            precise float _650 = _637 * _649;
            float _654 = ((_637 == 0.0f) || (_649 == 0.0f)) ? 0.0f : _650;
            _10355 = asuint(((asuint(_654) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _654));
        }
        else
        {
            _10355 = 0u;
        }
        _661 = _10355;
    }
    else
    {
        _661 = 0u;
    }
    precise float _662 = _580 * _580;
    float _664 = mad(_581, _581, mad(_579, _579, _662));
    precise float _665 = 4.0f * _664;
    float _668 = (_664 == 0.0f) ? 0.0f : _665;
    uint _679 = asuint(asfloat(table_lists.Load<uint>((min((((_95 + 640u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _681 = (_679 >> 31u) != 0u;
    uint _682 = min(_681 ? HEAP_VIEW_SLOT : _679, NULL_SLOT);
    uint _684 = _681 ? (_679 << 4u) : 0u;
    uint _690 = min((_684 + 192u), 2147483584u) >> 2u;
    float3 _701 = asfloat(uint3(heap_bab(min((_682), NULL_SLOT)).Load<uint>((_690) * 4 + 0), heap_bab(min((_682), NULL_SLOT)).Load<uint>((_690 + 1u) * 4 + 0), heap_bab(min((_682), NULL_SLOT)).Load<uint>((_690 + 2u) * 4 + 0)));
    float _702 = _701.x;
    float _703 = _701.y;
    float _704 = _701.z;
    uint _714 = asuint(asfloat(table_lists.Load<uint>((min((((_96 + 256u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _716 = (_714 >> 31u) != 0u;
    uint _717 = min(_716 ? HEAP_VIEW_SLOT : _714, NULL_SLOT);
    uint _729 = _716 ? (_714 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(_714, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint _730 = 592u + _729;
    float _738 = asfloat(heap_bab(min((_717), NULL_SLOT)).Load<uint>((min(((_730 < _729) ? 592u : _730), 2147483584u) >> 2u) * 4 + 0));
    uint _739 = 596u + _729;
    float _747 = asfloat(heap_bab(min((_717), NULL_SLOT)).Load<uint>((min(((_739 < _729) ? 596u : _739), 2147483584u) >> 2u) * 4 + 0));
    uint _748 = 600u + _729;
    float _756 = asfloat(heap_bab(min((_717), NULL_SLOT)).Load<uint>((min(((_748 < _729) ? 600u : _748), 2147483584u) >> 2u) * 4 + 0));
    uint _757 = 604u + _729;
    float _765 = asfloat(heap_bab(min((_717), NULL_SLOT)).Load<uint>((min(((_757 < _729) ? 604u : _757), 2147483584u) >> 2u) * 4 + 0));
    uint _769 = min((_118 + 992u), 2147483584u) >> 2u;
    float3 _779 = asfloat(uint3(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_769) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_769 + 1u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_769 + 2u) * 4 + 0)));
    float _780 = _779.x;
    float _782 = _779.z;
    uint _786 = min((_118 + 2320u), 2147483584u) >> 2u;
    float4 _798 = asfloat(uint4(_787, heap_bab(min((_115), NULL_SLOT)).Load<uint>((_786 + 1u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_786 + 2u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_786 + 3u) * 4 + 0)));
    uint _800 = asuint(_798.y);
    float _801 = _798.z;
    float _802 = _798.w;
    precise float _803 = 0.0f - _702;
    precise float _804 = (-0.0f) - _703;
    precise float _806 = _804 - _765;
    precise float _807 = (-0.0f) - _702;
    precise float _808 = _807 - _756;
    precise float _809 = (-0.0f) - _704;
    precise float _810 = _801 + _809;
    precise float _811 = _779.y + _801;
    precise float _812 = 0.0f - _703;
    precise float _813 = _806 * _806;
    precise float _814 = _808 * _808;
    precise float _815 = _810 * _810;
    precise float _816 = _806 * _580;
    bool _818 = _580 == 0.0f;
    precise float _821 = _811 * _811;
    precise float _822 = 0.0f - _704;
    precise float _823 = _813 + _814;
    precise float _825 = _815 + _823;
    precise float _827 = mad(_810, _581, mad(_808, _579, ((_806 == 0.0f) || _818) ? 0.0f : _816)) * 2.0f;
    precise float _828 = _825 - _821;
    precise float _829 = _828 * _668;
    bool _831 = _668 == 0.0f;
    precise float _834 = (-0.0f) - (((_828 == 0.0f) || _831) ? 0.0f : _829);
    float _835 = mad(_827, _827, _834);
    bool _837 = !(0.0f == _664);
    bool _838 = (0.0f > _835) ? false : _837;
    float _841 = _838 ? sqrt(_835) : (-1.0f);
    precise float _842 = _664 + _664;
    precise float _844 = 1.0f / (_838 ? _842 : (-1.0f));
    float _845 = _838 ? _844 : _835;
    precise float _846 = (-0.0f) - _827;
    precise float _847 = _846 - _841;
    float _848 = _838 ? _847 : _815;
    precise float _849 = _841 - _827;
    float _850 = _838 ? _849 : (-1.0f);
    precise float _851 = _848 * _845;
    bool _853 = _845 == 0.0f;
    float _856 = _838 ? (((_848 == 0.0f) || _853) ? 0.0f : _851) : (-1.0f);
    uint _857 = asuint(_856);
    precise float _858 = _850 * _845;
    float _862 = _838 ? (((_850 == 0.0f) || _853) ? 0.0f : _858) : (-1.0f);
    uint _863 = asuint(_862);
    precise float _864 = 0.001000000047497451305389404296875f * _822;
    precise float _868 = 0.001000000047497451305389404296875f * _803;
    precise float _871 = 0.001000000047497451305389404296875f * _812;
    uint _883 = asuint(asfloat(table_lists.Load<uint>((min((((_96 + 3168u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _885 = (_883 >> 31u) != 0u;
    uint _886 = min(_885 ? HEAP_VIEW_SLOT : _883, NULL_SLOT);
    uint _888 = _885 ? (_883 << 4u) : 0u;
    uint _893 = min((_888 + 32u), 2147483584u) >> 2u;
    float4 _906 = asfloat(uint4(heap_bab(min((_886), NULL_SLOT)).Load<uint>((_893) * 4 + 0), heap_bab(min((_886), NULL_SLOT)).Load<uint>((_893 + 1u) * 4 + 0), heap_bab(min((_886), NULL_SLOT)).Load<uint>((_893 + 2u) * 4 + 0), heap_bab(min((_886), NULL_SLOT)).Load<uint>((_893 + 3u) * 4 + 0)));
    float _907 = _906.x;
    precise float _911 = ((_822 == 0.0f) ? 0.0f : _864) - _906.w;
    precise float _912 = ((_803 == 0.0f) ? 0.0f : _868) - _906.y;
    precise float _913 = ((_812 == 0.0f) ? 0.0f : _871) - _906.z;
    precise float _914 = _907 + _911;
    precise float _915 = _912 * _912;
    precise float _916 = _913 * _913;
    precise float _917 = _913 * _580;
    precise float _921 = _914 * _914;
    precise float _922 = _916 + _915;
    precise float _923 = _907 * _907;
    precise float _925 = _921 + _922;
    precise float _927 = mad(_914, _581, mad(_912, _579, ((_913 == 0.0f) || _818) ? 0.0f : _917)) * 2.0f;
    precise float _928 = _925 - _923;
    precise float _929 = _928 * _668;
    float _932 = ((_928 == 0.0f) || _831) ? 0.0f : _929;
    precise float _933 = (-0.0f) - _932;
    float _934 = mad(_927, _927, _933);
    bool _936 = (0.0f > _934) ? false : _837;
    float _938 = _936 ? sqrt(_934) : _932;
    precise float _941 = 1.0f / (_936 ? _842 : (-1000.0f));
    float _942 = _936 ? _941 : (-1000.0f);
    precise float _943 = (-0.0f) - _927;
    precise float _944 = _943 - _938;
    float _945 = _936 ? _944 : _934;
    precise float _946 = _938 - _927;
    float _947 = _936 ? _946 : _932;
    precise float _948 = _947 * _942;
    bool _950 = _942 == 0.0f;
    float _953 = _936 ? (((_947 == 0.0f) || _950) ? 0.0f : _948) : _932;
    precise float _955 = _945 * _942;
    precise float _960 = 1000.0f * _953;
    float _962 = _936 ? _960 : (-1000.0f);
    precise float _964 = 1000.0f * (_936 ? (((_945 == 0.0f) || _950) ? 0.0f : _955) : _913);
    float _965 = _936 ? _964 : (-1000.0f);
    uint _966 = asuint(_965);
    bool _970 = (0.0f < _962) ? (!(0.0f < _965)) : true;
    uint _1000;
    uint _1001;
    if (_970)
    {
        _1000 = asuint(_953);
        _1001 = _966;
    }
    else
    {
        uint _972 = 56u + _196;
        bool _981 = asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_972 < _196) ? 56u : _972), 2147483584u) >> 2u) * 4 + 0)) < _392;
        uint _983 = _393 | _966;
        float _987 = ((_983 & 2147483647u) == 0u) ? asfloat(_983) : min(_392, _965);
        uint _990 = asuint(_987) | asuint(_962);
        _1000 = asuint(_981 ? (((_990 & 2147483647u) == 0u) ? asfloat(_990) : min(_987, _962)) : _953);
        _1001 = (!_981) ? 1u : (_981 ? 0u : _966);
    }
    bool _1003 = 0u != (_970 ? 1u : _1001);
    float _1011 = _1003 ? ((((_857 | _863) & 2147483647u) == 0u) ? asfloat(_857 & _863) : max(_856, _862)) : _945;
    uint _1016 = _393 | asuint(_1011);
    uint _1026 = _1003 ? (((0.0f < _856) ? _1003 : ((0.0f < _862) && _1003)) ? asuint(_1003 ? (((_1016 & 2147483647u) == 0u) ? asfloat(_1016) : min(_392, _1011)) : _862) : 0u) : _1000;
    uint _1036 = asuint(asfloat(table_lists.Load<uint>((min((((_96 + 3200u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    bool _1038 = (_1036 >> 31u) != 0u;
    uint _1039 = min(_1038 ? HEAP_VIEW_SLOT : _1036, NULL_SLOT);
    uint _1045 = min((_1038 ? (_1036 << 4u) : 0u), 2147483584u) >> 2u;
    float4 _1053 = asfloat(uint4(_787, _787, heap_bab(min((_1039), NULL_SLOT)).Load<uint>((_1045 + 2u) * 4 + 0), heap_bab(min((_1039), NULL_SLOT)).Load<uint>((_1045 + 3u) * 4 + 0)));
    float _1054 = _1053.z;
    float _1055 = _1053.w;
    uint _1068 = min((_118 + 2048u), 2147483584u) >> 2u;
    float4 _1079 = asfloat(uint4(_787, heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1068 + 1u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1068 + 2u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1068 + 3u) * 4 + 0)));
    float _1080 = _1079.y;
    float _1081 = _1079.z;
    float _1083 = _1079.w;
    uint _1087 = asuint(_1081) | _1026;
    float _1091 = ((_1087 & 2147483647u) == 0u) ? asfloat(_1087) : min(_1081, asfloat(_1026));
    uint _1092 = asuint(_1091);
    uint _1093 = (uint(int(asfloat(heap_bab(min((_115), NULL_SLOT)).Load<uint>((min((_118 + 1200u), 2147483584u) >> 2u) * 4 + 0)))));
    precise float _1111 = _1054 * _508;
    bool _1113 = _508 == 0.0f;
    precise float _1116 = _1055 * _491;
    bool _1118 = _491 == 0.0f;
    uint _1135 = ((uint((uint64_t(_1093) | (uint64_t(uint(int(_1093) >> int(31u))) << 32ull)) << 2ull) + 17960u) - 17960u) >> 2u;
    float4 _1153 = heap_tex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 192u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).Load(int3(uint2(uint(((_1054 == 0.0f) || _1113) ? 0.0f : _1111), uint(((_1055 == 0.0f) || _1118) ? 0.0f : _1116)), 0u));
    float _1155 = _1153.x;
    float _1156 = float(int(_74[(_1135 > 69u) ? 69u : _1135]));
    uint _1159 = (_154 >> 9u) & 1u;
    precise float _1161 = 0.25f * _1156;
    precise float _1165 = ((_1156 == 0.0f) ? 0.0f : _1161) + heap_tex2darr(min((asuint(asfloat(table_lists.Load<uint>((min((((_96 + 2400u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).Load(int4(uint3(63u & _458, 63u & _445, 0u), 0u)).x;
    float _1166 = frac(_1165);
    float _1168 = (_1166 >= 1.0f) ? 0.999999940395355224609375f : _1166;
    uint _1188;
    uint _1189;
    if ((_154 & 512u) == 0u)
    {
        _1188 = 4294967295u;
        _1189 = _1159;
    }
    else
    {
        uint _1184 = asuint(heap_tex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 256u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).Load(int3(uint2(_374, _373), 0u)).x);
        _1188 = _1184;
        _1189 = _1159 & uint(4294967295u != _1184);
    }
    float _1190 = asfloat(_661);
    bool _1191 = _1190 <= _1091;
    uint _1195 = min((_118 + 1040u), 2147483584u) >> 2u;
    float4 _1203 = asfloat(uint4(_787, _787, heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1195 + 2u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1195 + 3u) * 4 + 0)));
    float _1204 = _1203.z;
    float _1205 = _1203.w;
    bool _1206 = _1204 < 1.0f;
    uint _9096;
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
    bool _10209;
    if (_1206 ? (!_1191) : true)
    {
        _9096 = 0u;
        _9097 = 0u;
        _9098 = 0u;
        _9099 = 0u;
        _9100 = 0u;
        _9101 = 0u;
        _9102 = 0u;
        _9103 = 0u;
        _9104 = 0u;
        _9105 = 0u;
        _9106 = _661;
        _9107 = 0u;
        _9108 = 0u;
        _9109 = 0u;
        _9110 = 1065353216u;
        _9111 = 1065353216u;
        _9112 = 1065353216u;
        _9113 = 0u;
        _9114 = 0u;
        _9115 = 1065353216u;
        _9116 = 1065353216u;
        _9117 = 1065353216u;
        _9118 = _661;
        _9119 = 0u;
        _9120 = 0u;
        _10209 = true;
    }
    else
    {
        float _1209 = rsqrt(_664);
        precise float _1210 = _1209 * _580;
        bool _1211 = _1209 == 0.0f;
        float _1213 = (_1211 || _818) ? 0.0f : _1210;
        precise float _1214 = _1209 * _579;
        float _1217 = (_1211 || (_579 == 0.0f)) ? 0.0f : _1214;
        precise float _1218 = _1209 * _581;
        float _1221 = (_1211 || (_581 == 0.0f)) ? 0.0f : _1218;
        uint _1225 = min((_118 + 1136u), 2147483584u) >> 2u;
        float2 _1232 = asfloat(uint2(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1225) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1225 + 1u) * 4 + 0)));
        uint _1240 = min((_118 + 1168u), 2147483584u) >> 2u;
        float3 _1250 = asfloat(uint3(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1240) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1240 + 1u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1240 + 2u) * 4 + 0)));
        float _1251 = _1250.x;
        float _1252 = _1250.y;
        float _1253 = _1250.z;
        uint _1257 = min((_118 + 2016u), 2147483584u) >> 2u;
        float4 _1270 = asfloat(uint4(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1257) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1257 + 1u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1257 + 2u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1257 + 3u) * 4 + 0)));
        float _1271 = _1270.x;
        float _1272 = _1270.y;
        float _1273 = _1270.z;
        float _1274 = _1270.w;
        uint _1278 = min((_118 + 2448u), 2147483584u) >> 2u;
        float3 _1288 = asfloat(uint3(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1278) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1278 + 1u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1278 + 2u) * 4 + 0)));
        float _1289 = _1288.x;
        float _1290 = _1288.y;
        float _1291 = _1288.z;
        uint _1295 = min((_118 + 2560u), 2147483584u) >> 2u;
        float4 _1308 = asfloat(uint4(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1295) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1295 + 1u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1295 + 2u) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1295 + 3u) * 4 + 0)));
        float _1309 = _1308.x;
        float _1310 = _1308.y;
        float _1311 = _1308.z;
        float _1312 = _1308.w;
        uint _1316 = min((_118 + 2848u), 2147483584u) >> 2u;
        float2 _1323 = asfloat(uint2(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1316) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_1316 + 1u) * 4 + 0)));
        float _1324 = _1323.x;
        float _1325 = _1323.y;
        float4 _1334 = asfloat(uint4(_787, _787, _787, heap_bab(min((_886), NULL_SLOT)).Load<uint>(((min((_888 + 96u), 2147483584u) >> 2u) + 3u) * 4 + 0)));
        float _1335 = _1334.w;
        precise float _1336 = _1252 * _1213;
        bool _1337 = _1252 == 0.0f;
        bool _1338 = _1213 == 0.0f;
        precise float _1341 = (-1.6715400218963623046875f) + _1274;
        precise float _1343 = 5.528250217437744140625f + _1274;
        precise float _1345 = _1309 * _1309;
        precise float _1346 = (-0.641583025455474853515625f) + _1274;
        precise float _1349 = 1.0f / _1341;
        precise float _1350 = _1335 * _1335;
        precise float _1351 = 1.0f - _1345;
        precise float _1352 = 1.0f + _1345;
        float _1353 = mad(_1253, _1221, mad(_1251, _1217, (_1337 || _1338) ? 0.0f : _1336));
        precise float _1355 = 1.0f / _1343;
        precise float _1356 = 2.0f + _1350;
        precise float _1357 = 1.0f - _1350;
        precise float _1358 = 1.0f + _1350;
        float _1359 = min(_1353, -1.0f);
        float _1367 = ((asuint(_1353) & 2147483647u) > 2139095040u) ? min(_1359, 1.0f) : max(_1359, min(max(_1353, -1.0f), 1.0f));
        precise float _1368 = (-0.1429086029529571533203125f) * _1349;
        precise float _1372 = 1.0f / _1356;
        precise float _1373 = 0.119366206228733062744140625f * _1357;
        float _1376 = (_1357 == 0.0f) ? 0.0f : _1373;
        float _1377 = abs(_1367);
        precise float _1381 = 1.0f - _1377;
        float _1384 = exp2((_1349 == 0.0f) ? 0.0f : _1368);
        precise float _1387 = 11.96409702301025390625f * _1355;
        precise float _1391 = _1376 * _1372;
        float _1395 = ((_1376 == 0.0f) || (_1372 == 0.0f)) ? 0.0f : _1391;
        float _1396 = mad(_1367, _1367, 1.0f);
        float _1397 = sqrt(_1381);
        float _1398 = mad(_1377, mad(_1377, mad(_1377, -0.0187292993068695068359375f, 0.074261002242565155029296875f), -0.212114393711090087890625f), 1.570728778839111328125f);
        precise float _1400 = 5.229610919952392578125f - ((_1355 == 0.0f) ? 0.0f : _1387);
        bool _1402 = _1206 && _1191;
        bool _1403 = (0.0f < _1367) && _1402;
        precise float _1405 = _1384 * _1384;
        precise float _1406 = 1.0f / _1346;
        precise float _1407 = _1397 * _1398;
        uint _1408 = asuint(_1407);
        precise float _1409 = (-0.0f) - _1397;
        uint _1412 = asuint(mad(_1409, _1398, 3.1415927410125732421875f));
        precise float _1416 = 3.9102900028228759765625f + _1274;
        precise float _1418 = 1.0f + _1405;
        float _1419 = exp2(_1400);
        precise float _1422 = 0.86429691314697265625f * _1406;
        precise float _1426 = 1.0f - _1405;
        precise float _1427 = _1367 * _1367;
        precise float _1428 = 1.0f / _1416;
        float _1429 = asfloat(((!(_1377 >= 0.0f)) && _1402) ? _1412 : _1408);
        precise float _1430 = 2.86478900909423828125f * _1429;
        precise float _1435 = (-0.96067333221435546875f) - ((_1406 == 0.0f) ? 0.0f : _1422);
        precise float _1437 = 0.079577468335628509521484375f * _1426;
        float _1440 = (_1426 == 0.0f) ? 0.0f : _1437;
        uint _1451 = asuint(asfloat(table_lists.Load<uint>((min((((_96 + 1088u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
        float4 _1457 = heap_tex2d(min((_1451), NULL_SLOT)).SampleLevel(samp0, float2(asfloat(_1403 ? 1054867456u : 1058013184u), clamp((_1429 == 0.0f) ? 0.0f : _1430, 0.0f, 1.0f)), 0.0f);
        float _1459 = _1457.x;
        float _1460 = _1457.y;
        float _1461 = _1457.z;
        precise float _1462 = 3.183724880218505859375f * _1428;
        precise float _1466 = 0.0596831031143665313720703125f * _1396;
        bool _1468 = _1396 == 0.0f;
        float _1469 = _1468 ? 0.0f : _1466;
        precise float _1470 = (-0.618820965290069580078125f) - ((_1428 == 0.0f) ? 0.0f : _1462);
        float _1472 = exp2(_1470);
        precise float _1473 = _1367 + _1367;
        precise float _1476 = (-0.0f) - _1473;
        precise float _1480 = 0.3333333432674407958984375f * _1419;
        float _1483 = (_1419 == 0.0f) ? 0.0f : _1480;
        precise float _1484 = _1472 * _1472;
        float _1485 = log2(mad(_1476, _1384, _1418));
        precise float _1487 = (-0.52359879016876220703125f) + asfloat(((!((-0.0f) >= _1367)) && _1402) ? _1412 : _1408);
        precise float _1489 = 1.0f + _1484;
        float _1490 = log2(mad(_1309, _1476, _1352));
        precise float _1491 = _1484 + _1484;
        precise float _1492 = 1.0f - _1484;
        float _1494 = log2(mad(_1335, _1476, _1358));
        precise float _1495 = 1.5f * _1485;
        precise float _1499 = 1.0f + _1491;
        precise float _1500 = 0.079577468335628509521484375f * _1492;
        float _1502 = (_1492 == 0.0f) ? 0.0f : _1500;
        float _1503 = log2(mad(_1476, _1472, _1489));
        precise float _1504 = 1.5f * _1490;
        precise float _1507 = _1499 * _1483;
        precise float _1513 = 1.5f * _1494;
        precise float _1516 = 1.0f + (((_1499 == 0.0f) || (_1483 == 0.0f)) ? 0.0f : _1507);
        precise float _1517 = 1.5f * _1503;
        precise float _1523 = 1.0f / exp2((_1503 == 0.0f) ? 0.0f : _1517);
        precise float _1524 = 1.0f / exp2((_1490 == 0.0f) ? 0.0f : _1504);
        precise float _1525 = 1.0f / exp2((_1485 == 0.0f) ? 0.0f : _1495);
        precise float _1526 = _1502 * _1523;
        float _1530 = ((_1502 == 0.0f) || (_1523 == 0.0f)) ? 0.0f : _1526;
        float _1532 = mad(_1427, _1419, 1.0f);
        precise float _1533 = _1351 * _1524;
        float _1537 = ((_1351 == 0.0f) || (_1524 == 0.0f)) ? 0.0f : _1533;
        precise float _1538 = _1395 * _1396;
        float _1541 = ((_1395 == 0.0f) || _1468) ? 0.0f : _1538;
        precise float _1542 = 1.0f / _1516;
        precise float _1543 = _1440 * _1525;
        float _1547 = ((_1440 == 0.0f) || (_1525 == 0.0f)) ? 0.0f : _1543;
        precise float _1548 = _1530 * _1532;
        precise float _1553 = 0.079577468335628509521484375f * _1537;
        float _1555 = (_1537 == 0.0f) ? 0.0f : _1553;
        precise float _1556 = 1.90985929965972900390625f * _1487;
        float _1560 = clamp((_1487 == 0.0f) ? 0.0f : _1556, 0.0f, 1.0f);
        precise float _1561 = 1.0f / exp2((_1494 == 0.0f) ? 0.0f : _1513);
        precise float _1562 = (-0.0f) - _1547;
        precise float _1564 = _1310 * _1555;
        float _1568 = ((_1310 == 0.0f) || (_1555 == 0.0f)) ? 0.0f : _1564;
        precise float _1569 = _1541 * _1561;
        float _1573 = ((_1541 == 0.0f) || (_1561 == 0.0f)) ? 0.0f : _1569;
        float _1574 = mad(exp2(_1435), mad(((_1530 == 0.0f) || (_1532 == 0.0f)) ? 0.0f : _1548, _1542, _1562), _1547);
        float _1575 = asfloat(_1403 ? asuint(_1232.x) : asuint(_1232.y));
        precise float _1576 = _1575 * _1459;
        bool _1577 = _1575 == 0.0f;
        float _1580 = (_1577 || (_1459 == 0.0f)) ? 0.0f : _1576;
        precise float _1581 = _1575 * _1460;
        float _1584 = (_1577 || (_1460 == 0.0f)) ? 0.0f : _1581;
        precise float _1585 = _1575 * _1461;
        float _1588 = (_1577 || (_1461 == 0.0f)) ? 0.0f : _1585;
        uint _1592;
        uint _1594;
        uint _1596;
        uint _1598;
        uint _1600;
        uint _1602;
        uint _1604;
        uint _1606;
        uint _1608;
        uint _1610;
        uint _1612;
        uint _1614;
        uint _1616;
        uint _1625;
        uint _1627;
        uint _1629;
        uint _1645;
        uint _1649;
        uint _1618;
        uint _1620;
        uint _1622;
        uint _1632;
        uint _1634;
        uint _1636;
        uint _1638;
        uint _1640;
        uint _1642;
        uint _1647;
        bool _10211;
        uint _10227;
        uint _10229;
        uint _10231;
        uint _10233;
        uint _10235;
        uint _10237;
        uint _10239;
        uint _10241;
        uint _10243;
        uint _10245;
        uint _10247;
        uint _10249;
        uint _10251;
        uint _10253;
        uint _10255;
        uint _10257;
        uint _10259;
        uint _10261;
        uint _10263;
        uint _10265;
        uint _10267;
        uint _10269;
        uint _10271;
        uint _1589 = 0u;
        uint _1591 = 0u;
        uint _1593 = 0u;
        uint _1595 = 0u;
        uint _1597 = 0u;
        uint _1599 = _661;
        uint _1601 = 0u;
        uint _1603 = 0u;
        uint _1605 = 0u;
        uint _1607 = 0u;
        uint _1609 = 0u;
        uint _1611 = 0u;
        uint _1613 = 0u;
        uint _1615 = _661;
        uint _1617 = 0u;
        uint _1619 = 0u;
        uint _1621 = 0u;
        uint _1623 = 1065353216u;
        uint _1626 = 1065353216u;
        uint _1628 = 1065353216u;
        uint _1630 = 0u;
        uint _1631 = 0u;
        uint _1633 = 0u;
        uint _1635 = 1065353216u;
        uint _1637 = 1065353216u;
        uint _1639 = 1065353216u;
        uint _1641 = _800;
        uint _1643 = 1036831949u;
        uint _1646 = 0u;
        uint _1648 = 0u;
        float _1650;
        float _1671;
        uint _1672;
        float _1673;
        float _1680;
        float _1681;
        float _1682;
        float _1683;
        bool _1688;
        float _1689;
        uint _1690;
        bool _1692;
        float _1693;
        uint _1694;
        float _1699;
        uint _1700;
        float _1701;
        float _1705;
        bool _1709;
        float _1712;
        bool _1713;
        for (;;)
        {
            _1650 = asfloat(_1599);
            precise float _1651 = _1091 - _1650;
            uint _1652 = asuint(_1651);
            precise float _1653 = 0.0500000007450580596923828125f + _907;
            float _1663 = (((1008981770u | _1652) & 2147483647u) == 0u) ? asfloat(1008981770u & _1652) : max(0.00999999977648258209228515625f, _1651);
            uint _1667 = _1643 | asuint(_1663);
            _1671 = ((_1667 & 2147483647u) == 0u) ? asfloat(_1667) : min(asfloat(_1643), _1663);
            _1672 = asuint(_1671);
            _1673 = mad(_1671, _1168, _1650);
            uint _1676 = asuint(_1673) | _1092;
            _1680 = ((_1676 & 2147483647u) == 0u) ? asfloat(_1676) : min(_1673, _1091);
            _1681 = mad(_1680, _580, _812);
            _1682 = mad(_1680, _579, _803);
            _1683 = mad(_1680, _581, _822);
            precise float _1684 = _1681 - _765;
            precise float _1685 = _1682 - _756;
            precise float _1686 = _801 + _1683;
            precise float _1687 = 0.001000000047497451305389404296875f * _1681;
            _1688 = _1681 == 0.0f;
            _1689 = _1688 ? 0.0f : _1687;
            _1690 = asuint(_1689);
            precise float _1691 = 0.001000000047497451305389404296875f * _1682;
            _1692 = _1682 == 0.0f;
            _1693 = _1692 ? 0.0f : _1691;
            _1694 = asuint(_1693);
            precise float _1695 = _1684 * _1684;
            precise float _1698 = _1689 * _1689;
            _1699 = mad(0.001000000047497451305389404296875f, _1683, _907);
            _1700 = asuint(_1699);
            _1701 = sqrt(mad(_1686, _1686, mad(_1685, _1685, _1695)));
            precise float _1704 = _1701 - _801;
            _1705 = sqrt(mad(_1699, _1699, mad(_1693, _1693, _1698)));
            precise float _1706 = _1704 - _780;
            precise float _1707 = _1706 * _782;
            _1709 = _782 == 0.0f;
            _1712 = clamp(((_1706 == 0.0f) || _1709) ? 0.0f : _1707, 0.0f, 1.0f);
            _1713 = _1653 >= _1705;
            uint _1767;
            uint _1768;
            uint _1769;
            if (_1713)
            {
                precise float _1714 = _1705 - _907;
                precise float _1716 = 1.0f / _1705;
                precise float _1717 = _1689 * _1716;
                bool _1719 = _1716 == 0.0f;
                float _1721 = ((_1689 == 0.0f) || _1719) ? 0.0f : _1717;
                precise float _1722 = _1699 * _1716;
                float _1725 = ((_1699 == 0.0f) || _1719) ? 0.0f : _1722;
                precise float _1733 = asfloat(march_k[0]) - _907;
                float _1735 = min(_1714, 0.0500000007450580596923828125f);
                precise float _1746 = _1693 * _1716;
                float _1749 = ((_1693 == 0.0f) || _1719) ? 0.0f : _1746;
                precise float _1750 = _907 + ((((asuint(_1714) & 2147483647u) > 2139095040u) || ((asuint(_1733) & 2147483647u) > 2139095040u)) ? min(_1735, _1733) : max(_1735, min(max(_1714, 0.0500000007450580596923828125f), _1733)));
                precise float _1751 = _1750 * _1749;
                bool _1752 = _1750 == 0.0f;
                precise float _1757 = _1750 * _1721;
                precise float _1762 = _1750 * _1725;
                _1767 = asuint((_1752 || (_1725 == 0.0f)) ? 0.0f : _1762);
                _1768 = asuint((_1752 || (_1749 == 0.0f)) ? 0.0f : _1751);
                _1769 = asuint((_1752 || (_1721 == 0.0f)) ? 0.0f : _1757);
            }
            else
            {
                _1767 = _1700;
                _1768 = _1694;
                _1769 = _1690;
            }
            precise float _1770 = _1083 * _1680;
            bool _1772 = _1680 == 0.0f;
            float _1775 = sqrt(((_1083 == 0.0f) || _1772) ? 0.0f : _1770);
            float _1776 = asfloat(_1769);
            precise float _1777 = _1252 * _1776;
            float _1781 = asfloat(_1768);
            float4 _1799 = heap_tex3d(min((asuint(asfloat(march_k[1]))), NULL_SLOT)).SampleLevel(samp1, float3(_508, _491, _1775), 0.0f);
            float _1801 = _1799.x;
            float _1802 = _1799.y;
            float _1803 = _1799.z;
            float4 _1817 = heap_tex3d(min((asuint(asfloat(march_k[2]))), NULL_SLOT)).SampleLevel(samp1, float3(_508, _491, _1775), 0.0f);
            float _1819 = _1817.x;
            float _1820 = _1817.y;
            float _1821 = _1817.z;
            float _1822 = asfloat(_1767);
            float _1823 = mad(_1253, _1822, mad(_1251, _1781, (_1337 || (_1776 == 0.0f)) ? 0.0f : _1777));
            float4 _1836 = heap_tex3d(min((asuint(asfloat(march_k[3]))), NULL_SLOT)).SampleLevel(samp1, float3(_508, _491, _1775), 0.0f);
            float _1838 = _1836.x;
            float _1839 = _1836.y;
            float _1840 = _1836.z;
            float4 _1854 = heap_tex3d(min((asuint(asfloat(march_k[4]))), NULL_SLOT)).SampleLevel(samp1, float3(_508, _491, _1775), 0.0f);
            float _1856 = _1854.x;
            float _1857 = _1854.y;
            float _1858 = _1854.z;
            float4 _1872 = heap_tex3d(min((asuint(asfloat(march_k[5]))), NULL_SLOT)).SampleLevel(samp1, float3(_508, _491, _1775), 0.0f);
            precise float _1877 = (-0.0f) - _1823;
            float _1878 = mad(_1877, _1252, _1776);
            float _1879 = mad(_1877, _1251, _1781);
            float _1880 = mad(_1877, _1253, _1822);
            precise float _1882 = _1878 * _1878;
            precise float _1885 = 1.0f - _907;
            uint _1889 = min((_888 + 176u), 2147483584u) >> 2u;
            float4 _1900 = asfloat(uint4(_787, march_k[6], march_k[7], march_k[8]));
            float _1902 = _1900.z;
            float _1903 = _1900.w;
            uint _1906 = min((_888 + 192u), 2147483584u) >> 2u;
            float2 _1913 = asfloat(uint2(march_k[9], march_k[10]));
            float _1914 = _1913.x;
            uint _1918 = min((_888 + 224u), 2147483584u) >> 2u;
            float3 _1928 = asfloat(uint3(march_k[11], march_k[12], march_k[13]));
            float _1929 = _1928.x;
            uint _1933 = (0.0f < _1823) ? 1065353216u : 0u;
            precise float _1934 = _1885 + sqrt(mad(_1880, _1880, mad(_1879, _1879, _1882)));
            float _1935 = clamp(_1934, 0.0f, 1.0f);
            uint _1936 = asuint(_1935);
            float _1944 = (((_1933 | _1936) & 2147483647u) == 0u) ? asfloat(_1933 & _1936) : max(asfloat(_1933), _1935);
            precise float _1945 = _1929 * _1680;
            float _1949 = clamp(((_1929 == 0.0f) || _1772) ? 0.0f : _1945, 0.0f, 1.0f);
            precise float _1950 = _1902 - _1949;
            precise float _1951 = _1903 * _1950;
            float _1955 = ((_1903 == 0.0f) || (_1950 == 0.0f)) ? 0.0f : _1951;
            precise float _1956 = _1801 * _1469;
            bool _1958 = _1469 == 0.0f;
            precise float _1961 = _1802 * _1469;
            precise float _1965 = _1803 * _1469;
            precise float _1969 = _1819 * _1573;
            bool _1971 = _1573 == 0.0f;
            precise float _1974 = _1820 * _1573;
            precise float _1978 = _1821 * _1573;
            bool _1982 = _1902 > _1949;
            precise float _1983 = _1955 + _1949;
            precise float _1985 = _1902 * _1949;
            float _1990 = _1982 ? (((_1902 == 0.0f) || (_1949 == 0.0f)) ? 0.0f : _1985) : _1949;
            precise float _1991 = 1.0f / (_1982 ? _1983 : _1955);
            float _1992 = _1982 ? _1991 : _1955;
            precise float _1993 = _1990 * _1992;
            float _1998 = _1982 ? (((_1990 == 0.0f) || (_1992 == 0.0f)) ? 0.0f : _1993) : _1949;
            bool _1999 = !_1982;
            precise float _2000 = 1.00000095367431640625f - _1998;
            precise float _2004 = 1.0f - _1902;
            float _2005 = _1999 ? _2004 : _1819;
            precise float _2006 = (-1.0f) + _1998;
            float _2007 = _1999 ? _2006 : _1998;
            precise float _2008 = (_1999 ? _2000 : asfloat(_1646)) - _1992;
            precise float _2010 = _2005 * _2007;
            precise float _2016 = 1.0f / (_1999 ? _2008 : _1992);
            float _2019 = _1999 ? mad(_1999 ? (((_2005 == 0.0f) || (_2007 == 0.0f)) ? 0.0f : _2010) : _1998, _1999 ? _2016 : _1992, 1.0f) : _1998;
            precise float _2021 = (((_1819 == 0.0f) || _1971) ? 0.0f : _1969) + (((_1801 == 0.0f) || _1958) ? 0.0f : _1956);
            precise float _2022 = (((_1821 == 0.0f) || _1971) ? 0.0f : _1978) + (((_1803 == 0.0f) || _1958) ? 0.0f : _1965);
            precise float _2023 = (((_1820 == 0.0f) || _1971) ? 0.0f : _1974) + (((_1802 == 0.0f) || _1958) ? 0.0f : _1961);
            precise float _2029 = _1900.y + (-1.0f);
            float _2032 = mad(_2021, _1944, _1872.x);
            float _2033 = mad(_2023, _1944, _1872.y);
            float _2034 = mad(_2022, _1944, _1872.z);
            float _2035 = mad(_2029, clamp(((asuint(_2019) & 2147483647u) == 0u) ? _2019 : max(_2019, _2019), 0.0f, 1.0f), 1.0f);
            precise float _2038 = 9.9999997473787516355514526367188e-05f * _2035;
            float _2041 = (_2035 == 0.0f) ? 0.0f : _2038;
            uint _2046 = min((_118 + 2592u), 2147483584u) >> 2u;
            float4 _2059 = asfloat(uint4(march_k[14], march_k[15], march_k[16], march_k[17]));
            float _2060 = _2059.x;
            float _2061 = _2059.y;
            float _2062 = _2059.z;
            float _2063 = _2059.w;
            uint _2067 = min((_118 + 1152u), 2147483584u) >> 2u;
            float2 _2074 = asfloat(uint2(march_k[18], march_k[19]));
            float _2075 = _2074.x;
            precise float _2077 = _1913.y - _1914;
            precise float _2078 = _2060 * _2032;
            float _2082 = ((_2060 == 0.0f) || (_2032 == 0.0f)) ? 0.0f : _2078;
            precise float _2083 = _2061 * _2033;
            float _2087 = ((_2061 == 0.0f) || (_2033 == 0.0f)) ? 0.0f : _2083;
            precise float _2088 = _2062 * _2034;
            float _2092 = ((_2062 == 0.0f) || (_2034 == 0.0f)) ? 0.0f : _2088;
            float _2093 = mad(_2077, clamp(mad(_1701, _1928.y, _1928.z), 0.0f, 1.0f), _1914);
            precise float _2094 = _2041 * _2093;
            float _2098 = ((_2041 == 0.0f) || (_2093 == 0.0f)) ? 0.0f : _2094;
            precise float _2099 = _2098 * _1838;
            bool _2100 = _2098 == 0.0f;
            float _2103 = (_2100 || (_1838 == 0.0f)) ? 0.0f : _2099;
            uint _2104 = asuint(_2103);
            precise float _2105 = _2098 * _1839;
            float _2108 = (_2100 || (_1839 == 0.0f)) ? 0.0f : _2105;
            uint _2109 = asuint(_2108);
            precise float _2110 = _2098 * _1840;
            float _2113 = (_2100 || (_1840 == 0.0f)) ? 0.0f : _2110;
            uint _2114 = asuint(_2113);
            precise float _2115 = _2098 * _1856;
            float _2118 = (_2100 || (_1856 == 0.0f)) ? 0.0f : _2115;
            precise float _2120 = _2098 * _1857;
            float _2123 = (_2100 || (_1857 == 0.0f)) ? 0.0f : _2120;
            precise float _2125 = _2098 * _1858;
            float _2128 = (_2100 || (_1858 == 0.0f)) ? 0.0f : _2125;
            precise float _2130 = _2092 * _2098;
            float _2133 = ((_2092 == 0.0f) || _2100) ? 0.0f : _2130;
            float _2140 = (((_2104 | _2109) & 2147483647u) == 0u) ? asfloat(_2104 & _2109) : max(_2103, _2108);
            uint _2142 = asuint(_2140);
            float _2148 = (((_2142 | _2114) & 2147483647u) == 0u) ? asfloat(_2142 & _2114) : max(_2140, _2113);
            precise float _2150 = _2082 * _2098;
            float _2153 = ((_2082 == 0.0f) || _2100) ? 0.0f : _2150;
            precise float _2154 = _2087 * _2098;
            float _2157 = ((_2087 == 0.0f) || _2100) ? 0.0f : _2154;
            precise float _2158 = _2075 * _2148;
            uint _3424;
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
            if ((_1324 > _1712) ? (!(0.0f < _1712)) : true)
            {
                _3424 = asuint(_2123);
                _3425 = asuint(_2118);
                _3426 = asuint(_2128);
                _3427 = 0u;
                _3428 = 0u;
                _3429 = 0u;
                _3430 = 0u;
                _3431 = 0u;
                _3432 = 0u;
                _3433 = 0u;
                _3434 = asuint(_2148);
                _3435 = 0u;
                _3436 = 0u;
                _3437 = 0u;
                _3438 = 0u;
            }
            else
            {
                float _2171 = asfloat(march_k[20]);
                float4 _2188 = heap_tex3d(min((asuint(asfloat(march_k[21]))), NULL_SLOT)).SampleLevel(samp2, float3(mad(_2171, _1682, 0.5f), mad(_2171, _1681, 0.5f), _1712), 0.0f);
                float _2190 = _2188.x;
                float _2191 = _2188.y;
                float _2192 = _2188.z;
                float _2193 = _2188.w;
                bool _2194 = 0.0f < _2191;
                bool _2195 = 0.0f < _2190;
                bool _2196 = 0.0f < _2192;
                bool _2197 = 0.0f < _2193;
                uint _3257;
                if (_2197 ? false : (_2196 ? false : (_2195 ? false : (!_2194))))
                {
                    _3257 = 0u;
                }
                else
                {
                    precise float _2202 = _703 + _1681;
                    precise float _2203 = _702 + _1682;
                    precise float _2204 = _704 + _1683;
                    precise float _2205 = _2202 * _2202;
                    uint _2211 = min((_118 + 2624u), 2147483584u) >> 2u;
                    float3 _2221 = asfloat(uint3(march_k[22], march_k[23], march_k[24]));
                    float _2224 = _2221.z;
                    float _2225 = sqrt(mad(_2204, _2204, mad(_2203, _2203, _2205)));
                    precise float _2226 = 32.0f * _1712;
                    float _2230 = clamp((_1712 == 0.0f) ? 0.0f : _2226, 0.0f, 1.0f);
                    precise float _2231 = _2230 * _2190;
                    bool _2232 = _2230 == 0.0f;
                    float _2235 = (_2232 || (_2190 == 0.0f)) ? 0.0f : _2231;
                    precise float _2236 = _2230 * _2191;
                    float _2239 = (_2232 || (_2191 == 0.0f)) ? 0.0f : _2236;
                    precise float _2240 = _2230 * _2192;
                    float _2243 = (_2232 || (_2192 == 0.0f)) ? 0.0f : _2240;
                    precise float _2244 = _2230 * _2193;
                    float _2247 = (_2232 || (_2193 == 0.0f)) ? 0.0f : _2244;
                    float _2249 = clamp(mad(_2225, _2221.x, _2221.y), 0.0f, 1.0f);
                    bool _2250 = 0.0f < _2249;
                    uint _2330;
                    uint _2331;
                    if (_2250 ? false : true)
                    {
                        _2330 = 0u;
                        _2331 = 0u;
                    }
                    else
                    {
                        precise float _2255 = _2243 + _2247;
                        float4 _2270 = heap_tex3d(min((asuint(asfloat(march_k[25]))), NULL_SLOT)).SampleLevel(samp3, float3(mad(_2224, _1682, _1271), mad(_2224, _1681, _1272), mad(_2224, _1683, _1273)), 0.0f);
                        precise float _2274 = _2235 + _2239;
                        precise float _2275 = _2274 + _2255;
                        precise float _2276 = 1.0f / _2275;
                        uint _2280 = min((_118 + 2608u), 2147483584u) >> 2u;
                        float4 _2293 = asfloat(uint4(march_k[26], march_k[27], march_k[28], march_k[29]));
                        float _2295 = _2293.y;
                        precise float _2298 = _2295 * _2239;
                        float _2305 = mad(_2293.z, _2243, mad(_2293.w, _2247, mad(_2293.x, _2235, ((_2295 == 0.0f) || (_2239 == 0.0f)) ? 0.0f : _2298)));
                        precise float _2306 = _2305 * _2276;
                        float _2310 = ((_2305 == 0.0f) || (_2276 == 0.0f)) ? 0.0f : _2306;
                        precise float _2311 = _2310 * _2249;
                        float _2315 = ((_2310 == 0.0f) || (_2249 == 0.0f)) ? 0.0f : _2311;
                        precise float _2316 = (-0.5f) + _2270.x;
                        precise float _2318 = (-0.5f) + _2270.y;
                        precise float _2319 = _2316 * _2315;
                        bool _2321 = _2315 == 0.0f;
                        precise float _2325 = _2318 * _2315;
                        _2330 = asuint(((_2318 == 0.0f) || _2321) ? 0.0f : _2325);
                        _2331 = asuint(((_2316 == 0.0f) || _2321) ? 0.0f : _2319);
                    }
                    bool _2335 = _2250 ? false : (_2197 || (_2196 || (_2195 || _2194)));
                    float _2338 = asfloat(_2335 ? 0u : _2331);
                    precise float _2339 = _2338 + _1683;
                    precise float _2341 = asfloat(_2335 ? 0u : _2330) + _1681;
                    precise float _2342 = _2338 + _1682;
                    uint _2346 = min((_118 + 1968u), 2147483584u) >> 2u;
                    float3 _2356 = asfloat(uint3(march_k[30], march_k[31], march_k[32]));
                    uint _2363 = min((_118 + 1984u), 2147483584u) >> 2u;
                    float3 _2373 = asfloat(uint3(march_k[33], march_k[34], march_k[35]));
                    float _2377 = _152.x;
                    float _2378 = _152.y;
                    float _2379 = _152.z;
                    uint _2394 = asuint(asfloat(march_k[25]));
                    float4 _2399 = heap_tex3d(min((_2394), NULL_SLOT)).SampleLevel(samp4, float3(mad(_2378, _2342, _2373.x), mad(_2378, _2341, _2373.y), mad(_2378, _2339, _2373.z)), 0.0f);
                    float4 _2403 = heap_tex3d(min((_2394), NULL_SLOT)).SampleLevel(samp4, float3(mad(_2377, _2342, _2356.x), mad(_2377, _2341, _2356.y), mad(_2377, _2339, _2356.z)), 0.0f);
                    uint _2437;
                    uint _2438;
                    if ((_2225 < abs(_1080)) ? false : true)
                    {
                        _2437 = 1056964608u;
                        _2438 = 1056964608u;
                    }
                    else
                    {
                        uint _2413 = min((_118 + 2000u), 2147483584u) >> 2u;
                        float3 _2423 = asfloat(uint3(march_k[36], march_k[37], march_k[38]));
                        float4 _2431 = heap_tex3d(min((_2394), NULL_SLOT)).SampleLevel(samp4, float3(mad(_2379, _2342, _2423.x), mad(_2379, _2341, _2423.y), mad(_2379, _2339, _2423.z)), 0.0f);
                        _2437 = asuint(_2431.x);
                        _2438 = asuint(_2431.y);
                    }
                    float _2439 = mad(_2403.x, 2.0f, -1.0f);
                    float _2440 = mad(_2399.x, 2.0f, -1.0f);
                    float _2442 = mad(asfloat(_2437), 2.0f, -1.0f);
                    float _2443 = mad(_2403.y, 2.0f, -1.0f);
                    float _2444 = mad(_2399.y, 2.0f, -1.0f);
                    float _2446 = mad(asfloat(_2438), 2.0f, -1.0f);
                    uint _2647;
                    if ((0.0f < _2235) ? false : true)
                    {
                        _2647 = 0u;
                    }
                    else
                    {
                        uint _2452 = min((_118 + 2384u), 2147483584u) >> 2u;
                        float4 _2465 = asfloat(uint4(march_k[39], march_k[40], march_k[41], march_k[42]));
                        float _2468 = _2465.z;
                        uint _2473 = min((_118 + 2976u), 2147483584u) >> 2u;
                        float4 _2486 = asfloat(uint4(march_k[43], march_k[44], march_k[45], march_k[46]));
                        float _2487 = _2486.x;
                        float _2488 = _2486.y;
                        float _2489 = _2486.z;
                        float _2490 = _2486.w;
                        uint _2494 = min((_118 + 2992u), 2147483584u) >> 2u;
                        float4 _2507 = asfloat(uint4(march_k[47], march_k[48], march_k[49], march_k[50]));
                        uint _2515 = min((_118 + 3008u), 2147483584u) >> 2u;
                        float4 _2525 = asfloat(uint4(march_k[51], _787, march_k[52], march_k[53]));
                        float _2526 = _2525.x;
                        uint _2532 = min((_118 + 3024u), 2147483584u) >> 2u;
                        float4 _2545 = asfloat(uint4(march_k[54], march_k[55], march_k[56], march_k[57]));
                        float _2546 = _2545.x;
                        float _2547 = _2545.y;
                        float _2548 = _2545.z;
                        float _2549 = _2545.w;
                        uint _2553 = min((_118 + 3040u), 2147483584u) >> 2u;
                        float4 _2566 = asfloat(uint4(march_k[58], march_k[59], march_k[60], march_k[61]));
                        precise float _2571 = _2465.w - _2468;
                        precise float _2572 = _2547 * _2440;
                        precise float _2577 = _2507.y - _2488;
                        float _2579 = clamp(mad(_1712, _2525.w, _2525.z), 0.0f, 1.0f);
                        precise float _2580 = _2507.x - _2487;
                        precise float _2581 = _2546 * _2439;
                        float _2586 = mad(_2566.y, _2444, ((_2547 == 0.0f) || (_2440 == 0.0f)) ? 0.0f : _2572);
                        precise float _2587 = _2548 * _2442;
                        float _2592 = mad(_2577, _2579, _2488);
                        precise float _2593 = _2507.z - _2489;
                        precise float _2596 = _2566.w - _2549;
                        precise float _2597 = _2586 * _2592;
                        precise float _2603 = _2507.w - _2490;
                        precise float _2607 = _2526 * _2235;
                        float _2612 = clamp(((_2526 == 0.0f) || (_2235 == 0.0f)) ? 0.0f : _2607, 0.0f, 1.0f);
                        float _2613 = mad(_2603, _2579, _2490);
                        precise float _2615 = _2613 * _2612;
                        float _2619 = ((_2613 == 0.0f) || (_2612 == 0.0f)) ? 0.0f : _2615;
                        precise float _2620 = mad(_2596, _2235, _2549) + mad(mad(_2566.z, _2446, ((_2548 == 0.0f) || (_2442 == 0.0f)) ? 0.0f : _2587), mad(_2593, _2579, _2489), mad(mad(_2566.x, _2443, ((_2546 == 0.0f) || (_2439 == 0.0f)) ? 0.0f : _2581), mad(_2580, _2579, _2487), ((_2586 == 0.0f) || (_2592 == 0.0f)) ? 0.0f : _2597));
                        precise float _2621 = _2619 * _2620;
                        float _2625 = ((_2619 == 0.0f) || (_2620 == 0.0f)) ? 0.0f : _2621;
                        float _2630 = ((asuint(_2625) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2625);
                        precise float _2631 = _2235 - _2630;
                        float _2635 = mad(_2571, clamp(mad(abs(_2631), _2465.y, _2465.x), 0.0f, 1.0f), _2468);
                        precise float _2636 = _2635 * _2630;
                        float _2640 = ((_2635 == 0.0f) || (_2630 == 0.0f)) ? 0.0f : _2636;
                        _2647 = asuint(((asuint(_2640) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2640));
                    }
                    uint _2851;
                    if ((0.0f < _2239) ? false : true)
                    {
                        _2851 = _2647;
                    }
                    else
                    {
                        uint _2652 = min((_118 + 2384u), 2147483584u) >> 2u;
                        float4 _2665 = asfloat(uint4(march_k[62], march_k[63], march_k[64], march_k[65]));
                        float _2668 = _2665.z;
                        uint _2673 = min((_118 + 3088u), 2147483584u) >> 2u;
                        float4 _2686 = asfloat(uint4(march_k[66], march_k[67], march_k[68], march_k[69]));
                        float _2687 = _2686.x;
                        float _2688 = _2686.y;
                        float _2689 = _2686.z;
                        float _2690 = _2686.w;
                        uint _2694 = min((_118 + 3104u), 2147483584u) >> 2u;
                        float4 _2707 = asfloat(uint4(march_k[70], march_k[71], march_k[72], march_k[73]));
                        uint _2715 = min((_118 + 3120u), 2147483584u) >> 2u;
                        float4 _2725 = asfloat(uint4(march_k[74], _787, march_k[75], march_k[76]));
                        float _2726 = _2725.x;
                        uint _2732 = min((_118 + 3136u), 2147483584u) >> 2u;
                        float4 _2745 = asfloat(uint4(march_k[77], march_k[78], march_k[79], march_k[80]));
                        float _2746 = _2745.x;
                        float _2747 = _2745.y;
                        float _2748 = _2745.z;
                        float _2749 = _2745.w;
                        uint _2753 = min((_118 + 3152u), 2147483584u) >> 2u;
                        float4 _2766 = asfloat(uint4(march_k[81], march_k[82], march_k[83], march_k[84]));
                        precise float _2771 = _2665.w - _2668;
                        precise float _2772 = _2747 * _2440;
                        precise float _2777 = _2707.y - _2688;
                        float _2779 = clamp(mad(_1712, _2725.w, _2725.z), 0.0f, 1.0f);
                        precise float _2780 = _2707.x - _2687;
                        precise float _2781 = _2746 * _2439;
                        float _2786 = mad(_2766.y, _2444, ((_2747 == 0.0f) || (_2440 == 0.0f)) ? 0.0f : _2772);
                        precise float _2787 = _2748 * _2442;
                        float _2792 = mad(_2777, _2779, _2688);
                        precise float _2793 = _2707.z - _2689;
                        precise float _2796 = _2766.w - _2749;
                        precise float _2797 = _2786 * _2792;
                        precise float _2803 = _2707.w - _2690;
                        precise float _2807 = _2726 * _2239;
                        float _2812 = clamp(((_2726 == 0.0f) || (_2239 == 0.0f)) ? 0.0f : _2807, 0.0f, 1.0f);
                        float _2813 = mad(_2803, _2779, _2690);
                        precise float _2815 = _2813 * _2812;
                        float _2819 = ((_2813 == 0.0f) || (_2812 == 0.0f)) ? 0.0f : _2815;
                        precise float _2820 = mad(_2796, _2239, _2749) + mad(mad(_2766.z, _2446, ((_2748 == 0.0f) || (_2442 == 0.0f)) ? 0.0f : _2787), mad(_2793, _2779, _2689), mad(mad(_2766.x, _2443, ((_2746 == 0.0f) || (_2439 == 0.0f)) ? 0.0f : _2781), mad(_2780, _2779, _2687), ((_2786 == 0.0f) || (_2792 == 0.0f)) ? 0.0f : _2797));
                        precise float _2821 = _2819 * _2820;
                        float _2825 = ((_2819 == 0.0f) || (_2820 == 0.0f)) ? 0.0f : _2821;
                        float _2830 = ((asuint(_2825) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2825);
                        precise float _2831 = _2239 - _2830;
                        float _2835 = mad(_2771, clamp(mad(abs(_2831), _2665.y, _2665.x), 0.0f, 1.0f), _2668);
                        precise float _2836 = _2835 * _2830;
                        float _2840 = ((_2835 == 0.0f) || (_2830 == 0.0f)) ? 0.0f : _2836;
                        uint _2841 = asuint(_2840);
                        _2851 = asuint((((_2647 | _2841) & 2147483647u) == 0u) ? asfloat(_2647 & _2841) : max(asfloat(_2647), _2840));
                    }
                    uint _3053;
                    if ((0.0f < _2243) ? false : true)
                    {
                        _3053 = _2851;
                    }
                    else
                    {
                        uint _2856 = min((_118 + 2384u), 2147483584u) >> 2u;
                        float4 _2869 = asfloat(uint4(march_k[85], march_k[86], march_k[87], march_k[88]));
                        float _2872 = _2869.z;
                        uint _2876 = min((_118 + 3200u), 2147483584u) >> 2u;
                        float4 _2889 = asfloat(uint4(march_k[89], march_k[90], march_k[91], march_k[92]));
                        float _2890 = _2889.x;
                        float _2891 = _2889.y;
                        float _2892 = _2889.z;
                        float _2893 = _2889.w;
                        uint _2897 = min((_118 + 3216u), 2147483584u) >> 2u;
                        float4 _2910 = asfloat(uint4(march_k[93], march_k[94], march_k[95], march_k[96]));
                        uint _2917 = min((_118 + 3232u), 2147483584u) >> 2u;
                        float4 _2927 = asfloat(uint4(march_k[97], _787, march_k[98], march_k[99]));
                        float _2928 = _2927.x;
                        uint _2934 = min((_118 + 3248u), 2147483584u) >> 2u;
                        float4 _2947 = asfloat(uint4(march_k[100], march_k[101], march_k[102], march_k[103]));
                        float _2948 = _2947.x;
                        float _2949 = _2947.y;
                        float _2950 = _2947.z;
                        float _2951 = _2947.w;
                        uint _2955 = min((_118 + 3264u), 2147483584u) >> 2u;
                        float4 _2968 = asfloat(uint4(march_k[104], march_k[105], march_k[106], march_k[107]));
                        precise float _2973 = _2869.w - _2872;
                        precise float _2974 = _2949 * _2440;
                        precise float _2979 = _2910.y - _2891;
                        float _2981 = clamp(mad(_1712, _2927.w, _2927.z), 0.0f, 1.0f);
                        precise float _2982 = _2910.x - _2890;
                        precise float _2983 = _2948 * _2439;
                        float _2988 = mad(_2968.y, _2444, ((_2949 == 0.0f) || (_2440 == 0.0f)) ? 0.0f : _2974);
                        precise float _2989 = _2950 * _2442;
                        float _2994 = mad(_2979, _2981, _2891);
                        precise float _2995 = _2910.z - _2892;
                        precise float _2998 = _2968.w - _2951;
                        precise float _2999 = _2988 * _2994;
                        precise float _3005 = _2910.w - _2893;
                        precise float _3009 = _2928 * _2243;
                        float _3014 = clamp(((_2928 == 0.0f) || (_2243 == 0.0f)) ? 0.0f : _3009, 0.0f, 1.0f);
                        float _3015 = mad(_3005, _2981, _2893);
                        precise float _3017 = _3015 * _3014;
                        float _3021 = ((_3015 == 0.0f) || (_3014 == 0.0f)) ? 0.0f : _3017;
                        precise float _3022 = mad(_2998, _2243, _2951) + mad(mad(_2968.z, _2446, ((_2950 == 0.0f) || (_2442 == 0.0f)) ? 0.0f : _2989), mad(_2995, _2981, _2892), mad(mad(_2968.x, _2443, ((_2948 == 0.0f) || (_2439 == 0.0f)) ? 0.0f : _2983), mad(_2982, _2981, _2890), ((_2988 == 0.0f) || (_2994 == 0.0f)) ? 0.0f : _2999));
                        precise float _3023 = _3021 * _3022;
                        float _3027 = ((_3021 == 0.0f) || (_3022 == 0.0f)) ? 0.0f : _3023;
                        float _3032 = ((asuint(_3027) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3027);
                        precise float _3033 = _2243 - _3032;
                        float _3037 = mad(_2973, clamp(mad(abs(_3033), _2869.y, _2869.x), 0.0f, 1.0f), _2872);
                        precise float _3038 = _3037 * _3032;
                        float _3042 = ((_3037 == 0.0f) || (_3032 == 0.0f)) ? 0.0f : _3038;
                        uint _3043 = asuint(_3042);
                        _3053 = asuint((((_2851 | _3043) & 2147483647u) == 0u) ? asfloat(_2851 & _3043) : max(asfloat(_2851), _3042));
                    }
                    uint _10354;
                    if ((0.0f < _2247) ? false : true)
                    {
                        _10354 = _3053;
                    }
                    else
                    {
                        uint _3058 = min((_118 + 2384u), 2147483584u) >> 2u;
                        float4 _3071 = asfloat(uint4(march_k[108], march_k[109], march_k[110], march_k[111]));
                        float _3074 = _3071.z;
                        uint _3079 = min((_118 + 3312u), 2147483584u) >> 2u;
                        float4 _3092 = asfloat(uint4(march_k[112], march_k[113], march_k[114], march_k[115]));
                        float _3093 = _3092.x;
                        float _3094 = _3092.y;
                        float _3095 = _3092.z;
                        float _3096 = _3092.w;
                        uint _3100 = min((_118 + 3328u), 2147483584u) >> 2u;
                        float4 _3113 = asfloat(uint4(march_k[116], march_k[117], march_k[118], march_k[119]));
                        uint _3121 = min((_118 + 3344u), 2147483584u) >> 2u;
                        float4 _3131 = asfloat(uint4(march_k[120], _787, march_k[121], march_k[122]));
                        float _3132 = _3131.x;
                        uint _3138 = min((_118 + 3360u), 2147483584u) >> 2u;
                        float4 _3151 = asfloat(uint4(march_k[123], march_k[124], march_k[125], march_k[126]));
                        float _3152 = _3151.x;
                        float _3153 = _3151.y;
                        float _3154 = _3151.z;
                        float _3155 = _3151.w;
                        uint _3159 = min((_118 + 3376u), 2147483584u) >> 2u;
                        float4 _3172 = asfloat(uint4(march_k[127], march_k[128], march_k[129], march_k[130]));
                        precise float _3177 = _3071.w - _3074;
                        precise float _3178 = _3153 * _2440;
                        precise float _3183 = _3113.y - _3094;
                        float _3185 = clamp(mad(_1712, _3131.w, _3131.z), 0.0f, 1.0f);
                        precise float _3186 = _3113.x - _3093;
                        precise float _3187 = _3152 * _2439;
                        float _3192 = mad(_3172.y, _2444, ((_3153 == 0.0f) || (_2440 == 0.0f)) ? 0.0f : _3178);
                        precise float _3193 = _3154 * _2442;
                        float _3198 = mad(_3183, _3185, _3094);
                        precise float _3199 = _3113.z - _3095;
                        precise float _3203 = _3192 * _3198;
                        precise float _3208 = _3113.w - _3096;
                        precise float _3209 = _3172.w - _3155;
                        precise float _3211 = _3132 * _2247;
                        float _3216 = clamp(((_3132 == 0.0f) || (_2247 == 0.0f)) ? 0.0f : _3211, 0.0f, 1.0f);
                        float _3218 = mad(_3208, _3185, _3096);
                        precise float _3221 = _3218 * _3216;
                        float _3225 = ((_3218 == 0.0f) || (_3216 == 0.0f)) ? 0.0f : _3221;
                        precise float _3226 = mad(_3209, _2247, _3155) + mad(mad(_3172.z, _2446, ((_3154 == 0.0f) || (_2442 == 0.0f)) ? 0.0f : _3193), mad(_3199, _3185, _3095), mad(mad(_3172.x, _2443, ((_3152 == 0.0f) || (_2439 == 0.0f)) ? 0.0f : _3187), mad(_3186, _3185, _3093), ((_3192 == 0.0f) || (_3198 == 0.0f)) ? 0.0f : _3203));
                        precise float _3227 = _3225 * _3226;
                        float _3231 = ((_3225 == 0.0f) || (_3226 == 0.0f)) ? 0.0f : _3227;
                        float _3236 = ((asuint(_3231) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3231);
                        precise float _3237 = _2247 - _3236;
                        float _3241 = mad(_3177, clamp(mad(abs(_3237), _3071.y, _3071.x), 0.0f, 1.0f), _3074);
                        precise float _3242 = _3241 * _3236;
                        float _3246 = ((_3241 == 0.0f) || (_3236 == 0.0f)) ? 0.0f : _3242;
                        uint _3247 = asuint(_3246);
                        _10354 = asuint((((_3053 | _3247) & 2147483647u) == 0u) ? asfloat(_3053 & _3247) : max(asfloat(_3053), _3246));
                    }
                    _3257 = _10354;
                }
                float _3258 = asfloat(_3257);
                float _3263 = clamp(((_3257 & 2147483647u) == 0u) ? _3258 : max(_3258, _3258), 0.0f, 1.0f);
                uint _3268 = min((_118 + 656u), 2147483584u) >> 2u;
                float3 _3278 = asfloat(uint3(march_k[131], march_k[132], march_k[133]));
                float _3279 = _3278.x;
                float _3280 = _3278.y;
                float _3281 = _3278.z;
                uint _3285 = min((_118 + 848u), 2147483584u) >> 2u;
                float3 _3295 = asfloat(uint3(march_k[134], march_k[135], march_k[136]));
                float _3296 = _3295.x;
                float _3297 = _3295.y;
                float _3298 = _3295.z;
                uint _3302 = min((_118 + 944u), 2147483584u) >> 2u;
                float3 _3312 = asfloat(uint3(march_k[137], march_k[138], march_k[139]));
                float _3313 = _3312.x;
                float _3314 = _3312.y;
                float _3315 = _3312.z;
                uint _3319 = min((_118 + 1952u), 2147483584u) >> 2u;
                float3 _3329 = asfloat(uint3(march_k[140], march_k[141], march_k[142]));
                precise float _3333 = _3296 * _3263;
                bool _3335 = _3263 == 0.0f;
                float _3337 = ((_3296 == 0.0f) || _3335) ? 0.0f : _3333;
                uint _3338 = asuint(_3337);
                precise float _3339 = _3297 * _3263;
                float _3342 = ((_3297 == 0.0f) || _3335) ? 0.0f : _3339;
                uint _3343 = asuint(_3342);
                precise float _3344 = _3298 * _3263;
                float _3347 = ((_3298 == 0.0f) || _3335) ? 0.0f : _3344;
                uint _3348 = asuint(_3347);
                float _3361 = (((_3338 | _3343) & 2147483647u) == 0u) ? asfloat(_3338 & _3343) : max(_3337, _3342);
                uint _3363 = asuint(_3361);
                float _3369 = (((_3363 | _3348) & 2147483647u) == 0u) ? asfloat(_3363 & _3348) : max(_3361, _3347);
                precise float _3370 = _3314 * _3369;
                bool _3372 = _3369 == 0.0f;
                float _3374 = ((_3314 == 0.0f) || _3372) ? 0.0f : _3370;
                precise float _3375 = _3313 * _3369;
                float _3378 = ((_3313 == 0.0f) || _3372) ? 0.0f : _3375;
                precise float _3379 = _3315 * _3369;
                float _3382 = ((_3315 == 0.0f) || _3372) ? 0.0f : _3379;
                precise float _3383 = _3279 * _3369;
                precise float _3388 = _3280 * _3369;
                precise float _3393 = _3374 * _3374;
                precise float _3394 = _3281 * _3369;
                precise float _3399 = _3369 + _2148;
                float _3403 = sqrt(mad(_3382, _3382, mad(_3378, _3378, _3393)));
                precise float _3405 = (-0.0f) - _3329.x;
                precise float _3406 = _3403 * _3405;
                bool _3407 = _3403 == 0.0f;
                precise float _3412 = (-0.0f) - _3329.y;
                precise float _3413 = _3403 * _3412;
                precise float _3418 = (-0.0f) - _3329.z;
                precise float _3419 = _3403 * _3418;
                _3424 = asuint(mad(_3314, _3263, _2123));
                _3425 = asuint(mad(_3313, _3263, _2118));
                _3426 = asuint(mad(_3315, _3263, _2128));
                _3427 = asuint((_3407 || (_3418 == 0.0f)) ? 0.0f : _3419);
                _3428 = asuint(_3403);
                _3429 = asuint((_3407 || (_3412 == 0.0f)) ? 0.0f : _3413);
                _3430 = asuint((_3407 || (_3405 == 0.0f)) ? 0.0f : _3406);
                _3431 = _3348;
                _3432 = _3343;
                _3433 = _3338;
                _3434 = asuint(_3399);
                _3435 = asuint(((_3281 == 0.0f) || _3372) ? 0.0f : _3394);
                _3436 = asuint(((_3279 == 0.0f) || _3372) ? 0.0f : _3383);
                _3437 = asuint(((_3280 == 0.0f) || _3372) ? 0.0f : _3388);
                _3438 = asuint(_3263);
            }
            uint _3439 = 1756u + _266;
            uint _3769;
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
            if (asfloat(march_k[143]) > _1683)
            {
                float4 _3456 = asfloat(uint4(_787, _787, _787, march_k[144]));
                float _3457 = _3456.w;
                uint _3460 = min((_118 + 2624u), 2147483584u) >> 2u;
                float2 _3467 = asfloat(uint2(march_k[145], march_k[146]));
                float _3471 = clamp(mad(_1680, _3467.x, _3467.y), 0.0f, 1.0f);
                precise float _3472 = _3457 * _3471;
                float _3476 = ((_3457 == 0.0f) || (_3471 == 0.0f)) ? 0.0f : _3472;
                uint _3538;
                uint _3539;
                if (0.0f < _3476)
                {
                    uint _3481 = min((_118 + 2032u), 2147483584u) >> 2u;
                    float3 _3491 = asfloat(uint3(march_k[147], march_k[148], march_k[149]));
                    float3 _3503 = asfloat(uint3(_787, _787, march_k[150]));
                    float _3504 = _3503.z;
                    float4 _3521 = heap_tex3d(min((asuint(asfloat(march_k[25]))), NULL_SLOT)).SampleLevel(samp3, float3(mad(_3504, _1682, _3491.x), mad(_3504, _1681, _3491.y), mad(_3504, _1683, _3491.z)), 0.0f);
                    precise float _3525 = (-0.5f) + _3521.x;
                    precise float _3526 = (-0.5f) + _3521.y;
                    precise float _3527 = _3525 * _3476;
                    bool _3529 = _3476 == 0.0f;
                    precise float _3533 = _3526 * _3476;
                    _3538 = asuint(((_3525 == 0.0f) || _3529) ? 0.0f : _3527);
                    _3539 = asuint(((_3526 == 0.0f) || _3529) ? 0.0f : _3533);
                }
                else
                {
                    _3538 = 0u;
                    _3539 = 0u;
                }
                float _3540 = asfloat(_3538);
                precise float _3541 = _3540 + _1682;
                precise float _3543 = asfloat(_3539) + _1681;
                precise float _3544 = _3540 + _1683;
                uint _3548 = min((_118 + 528u), 2147483584u) >> 2u;
                float2 _3555 = asfloat(uint2(march_k[151], march_k[152]));
                uint _3561 = min((_118 + 544u), 2147483584u) >> 2u;
                float2 _3568 = asfloat(uint2(march_k[153], march_k[154]));
                uint _3588 = 56u + _196;
                precise float _3596 = 1.0f - _3568.y;
                precise float _3598 = 1.0000000116860974230803549289703e-07f + asfloat(uint4(_787, _787, _787, march_k[155])).w;
                precise float _3600 = (-0.0f) - _3555.y;
                precise float _3602 = 1.0f / _3598;
                float4 _3617 = heap_tex2d(min((asuint(asfloat(march_k[156]))), NULL_SLOT)).SampleLevel(samp5, float2(mad(_3555.x, _3541, _3568.x), mad(_3543, _3600, _3596)), 0.0f);
                float _3620 = _3617.y;
                float _3621 = _3617.z;
                precise float _3624 = _3620 - asfloat(march_k[157]);
                precise float _3625 = _3617.x - _3544;
                precise float _3627 = _3625 * _3602;
                float _3632 = clamp(((_3625 == 0.0f) || (_3602 == 0.0f)) ? 0.0f : _3627, 0.0f, 1.0f);
                uint _3635 = (_1683 < _3624) ? 0u : 1065353216u;
                precise float _3637 = _3632 * _3621;
                float _3641 = ((_3632 == 0.0f) || (_3621 == 0.0f)) ? 0.0f : _3637;
                uint _3642 = (asfloat(march_k[158]) < _1650) ? (((_3544 < _3620) && (0.0f < _3620)) ? 1065353216u : 0u) : _1633;
                uint _10340;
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
                if (0.0f < _3641)
                {
                    uint _3647 = min((_118 + 624u), 2147483584u) >> 2u;
                    float3 _3657 = asfloat(uint3(march_k[159], march_k[160], march_k[161]));
                    uint _3664 = min((_118 + 720u), 2147483584u) >> 2u;
                    float2 _3671 = asfloat(uint2(march_k[162], march_k[163]));
                    float _3672 = _3671.x;
                    float _3673 = _3671.y;
                    uint _3677 = min((_118 + 816u), 2147483584u) >> 2u;
                    float3 _3687 = asfloat(uint3(march_k[164], march_k[165], march_k[166]));
                    float _3688 = _3687.x;
                    float _3689 = _3687.y;
                    float _3690 = _3687.z;
                    uint _3694 = min((_118 + 912u), 2147483584u) >> 2u;
                    float3 _3704 = asfloat(uint3(march_k[167], march_k[168], march_k[169]));
                    precise float _3708 = _3688 * _3641;
                    bool _3710 = _3641 == 0.0f;
                    float _3712 = ((_3688 == 0.0f) || _3710) ? 0.0f : _3708;
                    uint _3713 = asuint(_3712);
                    precise float _3714 = _3689 * _3641;
                    float _3717 = ((_3689 == 0.0f) || _3710) ? 0.0f : _3714;
                    uint _3718 = asuint(_3717);
                    precise float _3719 = _3690 * _3641;
                    float _3722 = ((_3690 == 0.0f) || _3710) ? 0.0f : _3719;
                    uint _3723 = asuint(_3722);
                    float _3739 = (((_3713 | _3718) & 2147483647u) == 0u) ? asfloat(_3713 & _3718) : max(_3712, _3717);
                    uint _3741 = asuint(_3739);
                    float _3747 = (((_3741 | _3723) & 2147483647u) == 0u) ? asfloat(_3741 & _3723) : max(_3739, _3722);
                    precise float _3758 = _3672 * _3747;
                    bool _3760 = _3747 == 0.0f;
                    precise float _3764 = _3673 * _3747;
                    _10340 = _3642;
                    _10341 = asuint(mad(_3704.y, _3641, asfloat(_3424)));
                    _10342 = asuint(mad(_3704.x, _3641, asfloat(_3425)));
                    _10343 = asuint(mad(_3704.z, _3641, asfloat(_3426)));
                    _10344 = _3723;
                    _10345 = _3635;
                    _10346 = _3718;
                    _10347 = _3713;
                    _10348 = asuint(((_3673 == 0.0f) || _3760) ? 0.0f : _3764);
                    _10349 = asuint(((_3672 == 0.0f) || _3760) ? 0.0f : _3758);
                    _10350 = asuint(_3747);
                    _10351 = asuint(mad(_3657.z, _3747, asfloat(_3435)));
                    _10352 = asuint(mad(_3657.x, _3747, asfloat(_3436)));
                    _10353 = asuint(mad(_3657.y, _3747, asfloat(_3437)));
                }
                else
                {
                    _10340 = _3642;
                    _10341 = _3424;
                    _10342 = _3425;
                    _10343 = _3426;
                    _10344 = 0u;
                    _10345 = _3635;
                    _10346 = 0u;
                    _10347 = 0u;
                    _10348 = 0u;
                    _10349 = 0u;
                    _10350 = 0u;
                    _10351 = _3435;
                    _10352 = _3436;
                    _10353 = _3437;
                }
                _1634 = _10340;
                _3769 = _10341;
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
            }
            else
            {
                _1634 = _1633;
                _3769 = _3424;
                _3770 = _3425;
                _3771 = _3426;
                _3772 = 0u;
                _3773 = 1065353216u;
                _3774 = 0u;
                _3775 = 0u;
                _3776 = 0u;
                _3777 = 0u;
                _3778 = 0u;
                _3779 = _3435;
                _3780 = _3436;
                _3781 = _3437;
            }
            float _3782 = asfloat(_3778);
            precise float _3784 = _3782 + asfloat(_3434);
            float _3785 = mad(_2074.y, _3782, ((_2075 == 0.0f) || (_2148 == 0.0f)) ? 0.0f : _2158);
            uint _3789 = min((_118 + 496u), 2147483584u) >> 2u;
            float4 _3802 = asfloat(uint4(march_k[170], march_k[171], march_k[172], march_k[173]));
            float _3807 = _3802.w;
            uint _3810 = min((_118 + 512u), 2147483584u) >> 2u;
            float4 _3823 = asfloat(uint4(march_k[174], march_k[175], march_k[176], march_k[177]));
            float _3824 = _3823.x;
            float _3825 = _3823.y;
            float _3826 = _3823.z;
            float _3827 = _3823.w;
            precise float _3828 = _3827 * _3782;
            float _3832 = ((_3827 == 0.0f) || (_3782 == 0.0f)) ? 0.0f : _3828;
            bool _3833 = 0.0f < _3784;
            precise float _3834 = 1.0f / _3784;
            float _3835 = _3833 ? _3834 : _3782;
            precise float _3836 = _3835 * _3785;
            bool _3837 = _3835 == 0.0f;
            float _3841 = _3833 ? ((_3837 || (_3785 == 0.0f)) ? 0.0f : _3836) : _3785;
            precise float _3842 = _3835 * _3784;
            float _3846 = _3833 ? ((_3837 || (_3784 == 0.0f)) ? 0.0f : _3842) : 1.0f;
            uint _3847 = asuint(_3846);
            precise float _3848 = _3835 * _3832;
            float _3852 = _3833 ? ((_3837 || (_3832 == 0.0f)) ? 0.0f : _3848) : _3832;
            float _3853 = asfloat(_3777);
            precise float _3854 = _3835 * _3853;
            float _3858 = _3833 ? ((_3837 || (_3853 == 0.0f)) ? 0.0f : _3854) : _3853;
            float _3859 = asfloat(_3776);
            precise float _3860 = _3835 * _3859;
            float _3864 = _3833 ? ((_3837 || (_3859 == 0.0f)) ? 0.0f : _3860) : _3859;
            float _3865 = asfloat(_3780);
            precise float _3866 = _3835 * _3865;
            float _3870 = _3833 ? ((_3837 || (_3865 == 0.0f)) ? 0.0f : _3866) : _3865;
            float _3871 = asfloat(_3781);
            precise float _3872 = _3835 * _3871;
            float _3876 = _3833 ? ((_3837 || (_3871 == 0.0f)) ? 0.0f : _3872) : _3871;
            float _3877 = asfloat(_3779);
            precise float _3878 = _3835 * _3877;
            float _3882 = _3833 ? ((_3837 || (_3877 == 0.0f)) ? 0.0f : _3878) : _3877;
            float _3884 = clamp(mad(_3802.x, _1650, _3802.y), 0.0f, 1.0f);
            uint _4151;
            uint _4152;
            uint _4153;
            uint _4154;
            uint _4155;
            if (1.0f > _3884)
            {
                uint _10334;
                uint _10335;
                uint _10336;
                uint _10337;
                uint _10338;
                uint _10339;
                if (((0.0f < _3864) || (0.0f > _3864)) ? (!((0.0f < _3858) || (0.0f > _3858))) : true)
                {
                    _10334 = _3769;
                    _10335 = _3770;
                    _10336 = _3771;
                    _10337 = _3772;
                    _10338 = _3774;
                    _10339 = _3775;
                }
                else
                {
                    precise float _3894 = 1.0f / _3864;
                    uint _3898 = min((_118 + 480u), 2147483584u) >> 2u;
                    float4 _3906 = asfloat(uint4(_787, _787, march_k[178], march_k[179]));
                    float _3907 = _3906.z;
                    float _3908 = _3906.w;
                    precise float _3909 = _3907 * _1682;
                    bool _3910 = _3907 == 0.0f;
                    float _3912 = (_3910 || _1692) ? 0.0f : _3909;
                    uint _3913 = asuint(_3802.z) * 3u;
                    precise float _3914 = _3907 * _1681;
                    float _3916 = (_3910 || _1688) ? 0.0f : _3914;
                    precise float _3918 = _3908 * _1683;
                    float _3922 = ((_3908 == 0.0f) || (_1683 == 0.0f)) ? 0.0f : _3918;
                    precise float _3931 = _3824 * _3852;
                    bool _3933 = _3852 == 0.0f;
                    float _3935 = ((_3824 == 0.0f) || _3933) ? 0.0f : _3931;
                    uint _3937 = ((uint((uint64_t(_3913) | (uint64_t(uint(int(_3913) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _3942 = _3913 + 1u;
                    precise float _3943 = _3807 + (-1.0f);
                    precise float _3945 = _3825 * _3852;
                    float _3948 = ((_3825 == 0.0f) || _3933) ? 0.0f : _3945;
                    precise float _3955 = _3826 * _3852;
                    float _3958 = ((_3826 == 0.0f) || _3933) ? 0.0f : _3955;
                    precise float _3960 = _3943 * _3935;
                    bool _3961 = _3943 == 0.0f;
                    bool _3962 = _3935 == 0.0f;
                    uint _3966 = ((uint((uint64_t(_3942) | (uint64_t(uint(int(_3942) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _3971 = _3913 + 2u;
                    precise float _3972 = _3943 * _3948;
                    bool _3973 = _3948 == 0.0f;
                    precise float _3977 = (-0.0f) - ((_3961 || _3962) ? 0.0f : _3960);
                    precise float _3985 = _3943 * _3958;
                    bool _3986 = _3958 == 0.0f;
                    precise float _3990 = _3807 * _3935;
                    bool _3991 = _3807 == 0.0f;
                    uint _3995 = ((uint((uint64_t(_3971) | (uint64_t(uint(int(_3971) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _4000 = _3913 + 3u;
                    precise float _4001 = _3807 * _3948;
                    precise float _4005 = _3807 * _3958;
                    precise float _4014 = (-0.0f) - ((_3991 || _3962) ? 0.0f : _3990);
                    precise float _4017 = (-0.0f) - ((_3961 || _3973) ? 0.0f : _3972);
                    uint _4020 = ((uint((uint64_t(_4000) | (uint64_t(uint(int(_4000) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _4025 = _3913 + 4u;
                    precise float _4026 = (-0.0f) - ((_3991 || _3973) ? 0.0f : _4001);
                    precise float _4029 = (-0.0f) - ((_3961 || _3986) ? 0.0f : _3985);
                    precise float _4037 = (-0.0f) - ((_3991 || _3986) ? 0.0f : _4005);
                    uint _4040 = _3913 + 5u;
                    uint _4042 = ((uint((uint64_t(_4025) | (uint64_t(uint(int(_4025) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _4062 = ((uint((uint64_t(_4040) | (uint64_t(uint(int(_4040) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _4082 = asuint(asfloat(march_k[180]));
                    float4 _4087 = heap_tex3d(min((_4082), NULL_SLOT)).SampleLevel(samp4, float3(mad(asfloat(_74[(_3937 > 69u) ? 69u : _3937]), _3852, mad(_3912, 4.0f, _4014)), mad(asfloat(_74[(_3966 > 69u) ? 69u : _3966]), _3852, mad(_3916, 4.0f, _4026)), mad(asfloat(_74[(_3995 > 69u) ? 69u : _3995]), _3852, mad(_3922, 4.0f, _4037))), 0.0f);
                    float _4089 = _4087.x;
                    precise float _4093 = heap_tex3d(min((_4082), NULL_SLOT)).SampleLevel(samp4, float3(mad(asfloat(_74[(_4020 > 69u) ? 69u : _4020]), _3852, mad(_3912, 4.0f, _3977)), mad(asfloat(_74[(_4042 > 69u) ? 69u : _4042]), _3852, mad(_3916, 4.0f, _4017)), mad(asfloat(_74[(_4062 > 69u) ? 69u : _4062]), _3852, mad(_3922, 4.0f, _4029))), 0.0f).x - _4089;
                    precise float _4094 = _4089 - _3858;
                    float _4095 = mad(_3807, _4093, _4094);
                    precise float _4096 = _4095 * _3894;
                    float _4101 = clamp(((_4095 == 0.0f) || (_3894 == 0.0f)) ? 0.0f : _4096, 0.0f, 1.0f);
                    precise float _4102 = _4101 * _4101;
                    precise float _4103 = (-2.0f) * _4101;
                    precise float _4104 = _4103 + 3.0f;
                    precise float _4106 = _4102 * _4104;
                    precise float _4111 = (-0.0f) - _4102;
                    float _4113 = mad(mad(_4111, _4104, 1.0f), _3884, ((_4102 == 0.0f) || (_4104 == 0.0f)) ? 0.0f : _4106);
                    float _4114 = asfloat(_3775);
                    precise float _4115 = _4113 * _4114;
                    bool _4116 = _4113 == 0.0f;
                    float _4121 = asfloat(_3774);
                    precise float _4122 = _4113 * _4121;
                    float _4127 = asfloat(_3772);
                    precise float _4128 = _4113 * _4127;
                    float _4133 = asfloat(_3770);
                    precise float _4134 = _4113 * _4133;
                    float _4139 = asfloat(_3769);
                    precise float _4140 = _4113 * _4139;
                    float _4145 = asfloat(_3771);
                    precise float _4146 = _4113 * _4145;
                    _10334 = asuint((_4116 || (_4139 == 0.0f)) ? 0.0f : _4140);
                    _10335 = asuint((_4116 || (_4133 == 0.0f)) ? 0.0f : _4134);
                    _10336 = asuint((_4116 || (_4145 == 0.0f)) ? 0.0f : _4146);
                    _10337 = asuint((_4116 || (_4127 == 0.0f)) ? 0.0f : _4128);
                    _10338 = asuint((_4116 || (_4121 == 0.0f)) ? 0.0f : _4122);
                    _10339 = asuint((_4116 || (_4114 == 0.0f)) ? 0.0f : _4115);
                }
                _4151 = _10334;
                _4152 = _10335;
                _4153 = _10336;
                _4154 = _10337;
                _4155 = _10338;
                _1647 = _10339;
            }
            else
            {
                _4151 = _3769;
                _4152 = _3770;
                _4153 = _3771;
                _4154 = _3772;
                _4155 = _3774;
                _1647 = _3775;
            }
            precise float _4156 = _702 + _1682;
            precise float _4157 = _703 + _1681;
            precise float _4158 = _704 + _1683;
            uint _4168 = asuint(asfloat(march_k[181]));
            bool _4170 = (_4168 >> 31u) != 0u;
            uint _4171 = min(_4170 ? HEAP_VIEW_SLOT : _4168, NULL_SLOT);
            uint _4173 = _4170 ? (_4168 << 4u) : 0u;
            uint _4178 = min((_4173 + 528u), 2147483584u) >> 2u;
            float4 _4191 = asfloat(uint4(march_k[182], march_k[183], march_k[184], march_k[185]));
            float _4192 = _4191.x;
            uint _4198 = min((_4173 + 544u), 2147483584u) >> 2u;
            float4 _4211 = asfloat(uint4(march_k[186], march_k[187], march_k[188], march_k[189]));
            float _4212 = _4211.x;
            uint _4219 = min((_4173 + 560u), 2147483584u) >> 2u;
            float4 _4232 = asfloat(uint4(march_k[190], march_k[191], march_k[192], march_k[193]));
            float _4233 = _4232.x;
            precise float _4237 = _4192 * _4156;
            bool _4239 = _4156 == 0.0f;
            precise float _4242 = _4212 * _4156;
            precise float _4246 = _4233 * _4156;
            precise float _4256 = _4191.w + mad(_4191.z, _4158, mad(_4191.y, _4157, ((_4192 == 0.0f) || _4239) ? 0.0f : _4237));
            precise float _4257 = _4211.w + mad(_4211.z, _4158, mad(_4211.y, _4157, ((_4212 == 0.0f) || _4239) ? 0.0f : _4242));
            precise float _4258 = _4232.w + mad(_4232.z, _4158, mad(_4232.y, _4157, ((_4233 == 0.0f) || _4239) ? 0.0f : _4246));
            float _4259 = mad(_4256, 2.0f, -1.0f);
            float _4261 = mad(_4257, 2.0f, -1.0f);
            uint _4267 = 2147483647u & asuint(_4261);
            uint _4268 = 2147483647u & asuint(_4259);
            uint _4307;
            uint _4308;
            uint _4309;
            uint _4310;
            if ((abs(_4261) > 1.0f) || (abs(_4259) > 1.0f))
            {
                _4307 = 1065353216u;
                _4308 = 0u;
                _4309 = 0u;
                _4310 = 0u;
            }
            else
            {
                float4 _4282 = heap_tex2d(min((asuint(asfloat(march_k[194]))), NULL_SLOT)).SampleLevel(samp0, float2(_4256, _4257), 1.0f);
                precise float _4299 = (-0.89999997615814208984375f) + ((((_4268 | _4267) & 2147483647u) == 0u) ? asfloat(_4268 & _4267) : max(asfloat(_4268), asfloat(_4267)));
                precise float _4301 = 10.0f * _4299;
                _4307 = asuint(clamp((_4299 == 0.0f) ? 0.0f : _4301, 0.0f, 1.0f));
                _4308 = asuint(_4282.x);
                _4309 = asuint(_4282.y);
                _4310 = asuint(_4282.z);
            }
            precise float _4313 = (-0.0f) - asfloat(_4308);
            float _4314 = mad(asfloat(_4309), _4258, _4313);
            float _4319 = ((asuint(_4314) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4314);
            uint _4323 = _4310 | asuint(_4319);
            float _4327 = ((_4323 & 2147483647u) == 0u) ? asfloat(_4323) : min(asfloat(_4310), _4319);
            precise float _4328 = (-1.44269502162933349609375f) * _4327;
            uint _4334 = min((_118 + 1088u), 2147483584u) >> 2u;
            float3 _4342 = asfloat(uint3(_787, march_k[195], march_k[196]));
            uint _4348 = min((_118 + 2960u), 2147483584u) >> 2u;
            float4 _4356 = asfloat(uint4(_787, _787, march_k[197], march_k[198]));
            precise float _4370 = _4342.y + exp2((_4327 == 0.0f) ? 0.0f : _4328);
            float _4373 = clamp(mad(_1650, _4356.z, _4356.w), 0.0f, 1.0f);
            bool _4374 = asuint(asfloat(uint4(_787, _787, _787, march_k[199])).w) == 0u;
            float _4379 = clamp(((asuint(_4370) & 2147483647u) == 0u) ? _4370 : max(_4370, _4370), 0.0f, 1.0f);
            precise float _4380 = 1.0f - _4370;
            float _4381 = clamp(_4380, 0.0f, 1.0f);
            precise float _4382 = _4373 * _3846;
            bool _4384 = _3846 == 0.0f;
            float _4386 = ((_4373 == 0.0f) || _4384) ? 0.0f : _4382;
            uint _4387 = asuint(_4386);
            precise float _4388 = _4342.z - _4379;
            float _4389 = asfloat(_4307);
            precise float _4390 = _4381 * _4389;
            float _4395 = mad(_4388, _4389, _4379);
            uint _5906;
            uint _5907;
            uint _5908;
            uint _5909;
            uint _5910;
            uint _5911;
            if (_4374)
            {
                _5906 = 1065353216u;
                _5907 = 1065353216u;
                _5908 = 1065353216u;
                _5909 = _4387;
                _5910 = _4387;
                _5911 = _4387;
            }
            else
            {
                uint _10303;
                uint _10306;
                uint _10309;
                uint _10312;
                uint _10315;
                uint _10318;
                if (_1311 > _1673)
                {
                    precise float _4397 = (-16.0f) + _1650;
                    precise float _4399 = 0.071428574621677398681640625f * _4397;
                    uint _4411 = asuint(asfloat(march_k[200]));
                    bool _4413 = (_4411 >> 31u) != 0u;
                    uint _4414 = min(_4413 ? HEAP_VIEW_SLOT : _4411, NULL_SLOT);
                    uint _4426 = _4413 ? (_4411 << 4u) : asuint(asfloat(march_k[201]));
                    uint _4427 = 272u + _4426;
                    uint _4436 = 276u + _4426;
                    uint _4445 = 280u + _4426;
                    uint _4464 = asuint(asfloat(uint2(_787, march_k[202])).y);
                    float3 _4473 = asfloat(uint3(_787, _787, march_k[203]));
                    float _4474 = _4473.z;
                    precise float _4475 = (-0.0f) - asfloat(march_k[204]);
                    precise float _4476 = _1213 * _4475;
                    bool _4480 = _4464 != 0u;
                    precise float _4481 = _4474 + _4474;
                    precise float _4482 = (-0.0f) - asfloat(march_k[205]);
                    precise float _4485 = 0.5f - _4481;
                    precise float _4486 = (-0.0f) - asfloat(march_k[206]);
                    float _4487 = mad(_1221, _4486, mad(_1217, _4482, (_1338 || (_4475 == 0.0f)) ? 0.0f : _4476));
                    uint _4489 = min(_4173, 2147483584u) >> 2u;
                    float3 _4499 = asfloat(uint3(march_k[207], march_k[208], march_k[209]));
                    float _4500 = _4499.x;
                    float _4501 = _4499.y;
                    float _4502 = _4499.z;
                    uint _4505 = min((_4173 + 16u), 2147483584u) >> 2u;
                    float3 _4515 = asfloat(uint3(march_k[210], march_k[211], march_k[212]));
                    float _4516 = _4515.x;
                    float _4517 = _4515.y;
                    float _4518 = _4515.z;
                    uint _4521 = min((_4173 + 32u), 2147483584u) >> 2u;
                    float3 _4531 = asfloat(uint3(march_k[213], march_k[214], march_k[215]));
                    float _4532 = _4531.x;
                    float _4533 = _4531.y;
                    float _4534 = _4531.z;
                    precise float _4535 = _4487 * _4487;
                    precise float _4541 = _1325 + (-2.0f);
                    precise float _4542 = (-0.0f) - mad(mad(_4535, -0.698131024837493896484375f, -0.872663974761962890625f), _4487, 1.57079637050628662109375f);
                    precise float _4543 = 0.3183098733425140380859375f * _4542;
                    precise float _4547 = ((_4542 == 0.0f) ? 0.0f : _4543) + 1.0f;
                    float _4548 = clamp(_4547, 0.0f, 1.0f);
                    precise float _4549 = _4500 * _4156;
                    bool _4550 = _4500 == 0.0f;
                    precise float _4553 = _4501 * _4156;
                    bool _4554 = _4501 == 0.0f;
                    precise float _4557 = _4502 * _4156;
                    bool _4558 = _4502 == 0.0f;
                    uint _4568 = min((_4173 + 144u), 2147483584u) >> 2u;
                    float3 _4578 = asfloat(uint3(march_k[216], march_k[217], march_k[218]));
                    float _4579 = _4578.x;
                    float _4580 = _4578.y;
                    float _4581 = _4578.z;
                    uint _4584 = min((_4173 + 160u), 2147483584u) >> 2u;
                    float3 _4594 = asfloat(uint3(march_k[219], march_k[220], march_k[221]));
                    float _4595 = _4594.x;
                    float _4596 = _4594.y;
                    float _4597 = _4594.z;
                    uint _4600 = min((_4173 + 176u), 2147483584u) >> 2u;
                    float3 _4610 = asfloat(uint3(march_k[222], march_k[223], march_k[224]));
                    float _4611 = _4610.x;
                    float _4612 = _4610.y;
                    float _4613 = _4610.z;
                    uint _4616 = min((_4173 + 192u), 2147483584u) >> 2u;
                    float3 _4626 = asfloat(uint3(march_k[225], march_k[226], march_k[227]));
                    float _4627 = _4626.x;
                    float _4628 = _4626.y;
                    float _4629 = _4626.z;
                    uint _4633 = min((_4173 + 208u), 2147483584u) >> 2u;
                    float3 _4643 = asfloat(uint3(march_k[228], march_k[229], march_k[230]));
                    float _4644 = _4643.x;
                    uint _4645 = asuint(_4644);
                    float _4646 = _4643.y;
                    uint _4647 = asuint(_4646);
                    float _4648 = _4643.z;
                    uint _4649 = asuint(_4648);
                    uint _4652 = min((_4173 + 224u), 2147483584u) >> 2u;
                    float3 _4662 = asfloat(uint3(march_k[231], march_k[232], march_k[233]));
                    float _4663 = _4662.x;
                    float _4664 = _4662.y;
                    float _4665 = _4662.z;
                    uint _4669 = min((_4173 + 240u), 2147483584u) >> 2u;
                    float3 _4679 = asfloat(uint3(march_k[234], march_k[235], march_k[236]));
                    float _4680 = _4679.x;
                    float _4681 = _4679.y;
                    float _4682 = _4679.z;
                    uint _4685 = min((_4173 + 256u), 2147483584u) >> 2u;
                    float3 _4695 = asfloat(uint3(march_k[237], march_k[238], march_k[239]));
                    float _4696 = _4695.x;
                    float _4697 = _4695.y;
                    float _4698 = _4695.z;
                    precise float _4699 = (-0.0f) - _4548;
                    float _4701 = mad(_4532, _4158, mad(_4516, _4157, (_4550 || _4239) ? 0.0f : _4549));
                    float _4702 = mad(_4533, _4158, mad(_4517, _4157, (_4554 || _4239) ? 0.0f : _4553));
                    float _4703 = mad(_4534, _4158, mad(_4518, _4157, (_4558 || _4239) ? 0.0f : _4557));
                    float _4705 = round(mad(mad(_4699, _4541, -1.0f), clamp((_4397 == 0.0f) ? 0.0f : _4399, 0.0f, 1.0f), mad(_4548, _4541, 2.0f)));
                    uint _4706 = asuint(_4705);
                    float _4713 = (((1065353216u | _4706) & 2147483647u) == 0u) ? asfloat(1065353216u & _4706) : max(1.0f, _4705);
                    float _4715 = mad(_4579, _4701, _4644);
                    float _4717 = mad(_4580, _4702, _4646);
                    float _4719 = mad(_4581, _4703, _4648);
                    float _4721 = abs(_4715);
                    float _4722 = abs(_4717);
                    uint _4724 = asuint(_4721);
                    uint _4725 = asuint(_4722);
                    float _4731 = (((_4724 | _4725) & 2147483647u) == 0u) ? asfloat(_4724 & _4725) : max(_4721, _4722);
                    uint _4732 = asuint(_4731);
                    uint _4755;
                    if (_4464 == 0u)
                    {
                        _4755 = _4732;
                    }
                    else
                    {
                        precise float _4733 = (-0.5f) + _4719;
                        precise float _4735 = (-0.4000000059604644775390625f) + abs(_4733);
                        float _4741 = ((asuint(_4735) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4735);
                        precise float _4742 = 5.000000476837158203125f * _4741;
                        float _4745 = (_4741 == 0.0f) ? 0.0f : _4742;
                        uint _4746 = asuint(_4745);
                        _4755 = asuint((((_4746 | _4732) & 2147483647u) == 0u) ? asfloat(_4746 & _4732) : max(_4745, _4731));
                    }
                    uint _4770;
                    if (_4485 > asfloat(_4755))
                    {
                        uint _4758 = 1324u + _266;
                        _4770 = (asuint(asfloat(march_k[240])) == 1065353216u) ? 9u : 8u;
                    }
                    else
                    {
                        _4770 = 8u;
                    }
                    float _4771 = mad(_4595, _4701, _4663);
                    float _4773 = mad(_4596, _4702, _4664);
                    float _4775 = mad(_4597, _4703, _4665);
                    float _4777 = abs(_4771);
                    float _4778 = abs(_4773);
                    uint _4780 = asuint(_4777);
                    uint _4781 = asuint(_4778);
                    float _4787 = (((_4780 | _4781) & 2147483647u) == 0u) ? asfloat(_4780 & _4781) : max(_4777, _4778);
                    uint _4788 = asuint(_4787);
                    uint _4809;
                    if (_4480)
                    {
                        precise float _4789 = (-0.5f) + _4775;
                        precise float _4791 = (-0.4000000059604644775390625f) + abs(_4789);
                        float _4796 = ((asuint(_4791) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4791);
                        precise float _4797 = 5.000000476837158203125f * _4796;
                        float _4799 = (_4796 == 0.0f) ? 0.0f : _4797;
                        uint _4800 = asuint(_4799);
                        _4809 = asuint((((_4800 | _4788) & 2147483647u) == 0u) ? asfloat(_4800 & _4788) : max(_4799, _4787));
                    }
                    else
                    {
                        _4809 = _4788;
                    }
                    uint _4813 = (_4485 > asfloat(_4809)) ? (2u | _4770) : _4770;
                    float _4814 = mad(_4611, _4701, _4680);
                    float _4816 = mad(_4612, _4702, _4681);
                    float _4818 = mad(_4613, _4703, _4682);
                    float _4820 = abs(_4814);
                    float _4821 = abs(_4816);
                    uint _4823 = asuint(_4820);
                    uint _4824 = asuint(_4821);
                    float _4830 = (((_4823 | _4824) & 2147483647u) == 0u) ? asfloat(_4823 & _4824) : max(_4820, _4821);
                    uint _4831 = asuint(_4830);
                    uint _4852;
                    if (_4480)
                    {
                        precise float _4832 = (-0.5f) + _4818;
                        precise float _4834 = (-0.4000000059604644775390625f) + abs(_4832);
                        float _4839 = ((asuint(_4834) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4834);
                        precise float _4840 = 5.000000476837158203125f * _4839;
                        float _4842 = (_4839 == 0.0f) ? 0.0f : _4840;
                        uint _4843 = asuint(_4842);
                        _4852 = asuint((((_4843 | _4831) & 2147483647u) == 0u) ? asfloat(_4843 & _4831) : max(_4842, _4830));
                    }
                    else
                    {
                        _4852 = _4831;
                    }
                    float _4857 = mad(_4628, _4702, _4697);
                    float _4859 = mad(_4627, _4701, _4696);
                    float _4861 = mad(_4629, _4703, _4698);
                    float _4863 = abs(_4859);
                    float _4864 = abs(_4857);
                    uint _4866 = asuint(_4863);
                    uint _4867 = asuint(_4864);
                    float _4873 = (((_4866 | _4867) & 2147483647u) == 0u) ? asfloat(_4866 & _4867) : max(_4863, _4864);
                    uint _4874 = asuint(_4873);
                    uint _4895;
                    if (_4480)
                    {
                        precise float _4875 = (-0.5f) + _4861;
                        precise float _4877 = (-0.4000000059604644775390625f) + abs(_4875);
                        float _4882 = ((asuint(_4877) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4877);
                        precise float _4883 = 5.000000476837158203125f * _4882;
                        float _4885 = (_4882 == 0.0f) ? 0.0f : _4883;
                        uint _4886 = asuint(_4885);
                        _4895 = asuint((((_4886 | _4874) & 2147483647u) == 0u) ? asfloat(_4886 & _4874) : max(_4885, _4873));
                    }
                    else
                    {
                        _4895 = _4874;
                    }
                    uint _4896 = firstbitlow((_4485 > asfloat(_4852)) ? (4u | _4813) : _4813);
                    bool _4897 = 1u == _4896;
                    bool _4898 = 2u == _4896;
                    bool _4899 = 3u == _4896;
                    precise float _4904 = 0.5f + float(int(_4896));
                    uint _4907 = _4898 ? asuint(_4818) : (_4897 ? asuint(_4775) : asuint(_4719));
                    uint _4909 = _4899 ? asuint(_4859) : (_4898 ? asuint(_4814) : (_4897 ? asuint(_4771) : asuint(_4715)));
                    uint _4910 = _4899 ? asuint(_4861) : _4907;
                    precise float _4912 = _4904 + asfloat(_4899 ? asuint(_4857) : (_4898 ? asuint(_4816) : (_4897 ? asuint(_4773) : asuint(_4717))));
                    precise float _4914 = 0.5f + asfloat(_4909);
                    uint _4915 = asuint(_4914);
                    precise float _4916 = 0.25f * _4912;
                    float _4918 = (_4912 == 0.0f) ? 0.0f : _4916;
                    uint _4919 = asuint(_4918);
                    bool _4920 = 1.0f < _4713;
                    uint _5765;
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
                    if (_4920)
                    {
                        precise float _4921 = _1671 + _1650;
                        precise float _4925 = 1.0f / _4713;
                        precise float _4928 = _702 + mad(_1650, _579, _803);
                        precise float _4930 = _703 + mad(_1650, _580, _812);
                        precise float _4931 = _702 + mad(_4921, _579, _803);
                        precise float _4932 = _703 + mad(_4921, _580, _812);
                        precise float _4933 = _704 + mad(_4921, _581, _822);
                        precise float _4934 = _704 + mad(_1650, _581, _822);
                        precise float _4935 = _1168 * _4925;
                        bool _4937 = _4925 == 0.0f;
                        float _4939 = ((_1168 == 0.0f) || _4937) ? 0.0f : _4935;
                        precise float _4940 = _4500 * _4928;
                        bool _4941 = _4928 == 0.0f;
                        precise float _4944 = _4501 * _4928;
                        precise float _4947 = _4502 * _4928;
                        precise float _4950 = _4500 * _4931;
                        bool _4951 = _4931 == 0.0f;
                        precise float _4954 = _4501 * _4931;
                        precise float _4957 = _4502 * _4931;
                        float _4966 = mad(_4532, _4934, mad(_4516, _4930, (_4550 || _4941) ? 0.0f : _4940));
                        float _4967 = mad(_4533, _4934, mad(_4517, _4930, (_4554 || _4941) ? 0.0f : _4944));
                        float _4970 = mad(_4534, _4934, mad(_4518, _4930, (_4558 || _4941) ? 0.0f : _4947));
                        precise float _4972 = (-1.0f) + _1168;
                        precise float _4973 = mad(_4533, _4933, mad(_4517, _4932, (_4554 || _4951) ? 0.0f : _4954)) - _4967;
                        uint _4974 = asuint(_4973);
                        precise float _4975 = mad(_4532, _4933, mad(_4516, _4932, (_4550 || _4951) ? 0.0f : _4950)) - _4966;
                        uint _4976 = asuint(_4975);
                        precise float _4977 = mad(_4534, _4933, mad(_4518, _4932, (_4558 || _4951) ? 0.0f : _4957)) - _4970;
                        uint _4978 = asuint(_4977);
                        precise float _4979 = _4972 + _4713;
                        float _4980 = mad(_4939, _4973, _4967);
                        uint _4981 = asuint(_4980);
                        float _4982 = mad(_4939, _4975, _4966);
                        precise float _4983 = _4979 * _4925;
                        float _4986 = ((_4979 == 0.0f) || _4937) ? 0.0f : _4983;
                        float _4987 = mad(_4939, _4977, _4970);
                        float _4988 = mad(_4579, _4982, _4644);
                        float _4990 = mad(_4580, _4980, _4646);
                        float _4992 = mad(_4986, _4975, _4966);
                        float _4993 = mad(_4986, _4973, _4967);
                        float _4994 = mad(_4986, _4977, _4970);
                        float _4995 = mad(_4581, _4987, _4648);
                        float _4997 = abs(_4988);
                        float _4998 = abs(_4990);
                        uint _5000 = asuint(_4997);
                        uint _5001 = asuint(_4998);
                        float _5007 = (((_5000 | _5001) & 2147483647u) == 0u) ? asfloat(_5000 & _5001) : max(_4997, _4998);
                        uint _5008 = asuint(_5007);
                        uint _5029;
                        if (_4480)
                        {
                            precise float _5009 = (-0.5f) + _4995;
                            precise float _5011 = (-0.4000000059604644775390625f) + abs(_5009);
                            float _5016 = ((asuint(_5011) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5011);
                            precise float _5017 = 5.000000476837158203125f * _5016;
                            float _5019 = (_5016 == 0.0f) ? 0.0f : _5017;
                            uint _5020 = asuint(_5019);
                            _5029 = asuint((((_5020 | _5008) & 2147483647u) == 0u) ? asfloat(_5020 & _5008) : max(_5019, _5007));
                        }
                        else
                        {
                            _5029 = _5008;
                        }
                        uint _5043;
                        if (_4485 > asfloat(_5029))
                        {
                            uint _5032 = 1324u + _266;
                            _5043 = (asuint(asfloat(march_k[241])) == 1065353216u) ? 9u : 8u;
                        }
                        else
                        {
                            _5043 = 8u;
                        }
                        float _5044 = mad(_4595, _4982, _4663);
                        float _5046 = mad(_4596, _4980, _4664);
                        float _5048 = mad(_4597, _4987, _4665);
                        float _5050 = abs(_5044);
                        float _5051 = abs(_5046);
                        uint _5053 = asuint(_5050);
                        uint _5054 = asuint(_5051);
                        float _5060 = (((_5053 | _5054) & 2147483647u) == 0u) ? asfloat(_5053 & _5054) : max(_5050, _5051);
                        uint _5061 = asuint(_5060);
                        uint _5082;
                        if (_4480)
                        {
                            precise float _5062 = (-0.5f) + _5048;
                            precise float _5064 = (-0.4000000059604644775390625f) + abs(_5062);
                            float _5069 = ((asuint(_5064) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5064);
                            precise float _5070 = 5.000000476837158203125f * _5069;
                            float _5072 = (_5069 == 0.0f) ? 0.0f : _5070;
                            uint _5073 = asuint(_5072);
                            _5082 = asuint((((_5073 | _5061) & 2147483647u) == 0u) ? asfloat(_5073 & _5061) : max(_5072, _5060));
                        }
                        else
                        {
                            _5082 = _5061;
                        }
                        uint _5086 = (_4485 > asfloat(_5082)) ? (2u | _5043) : _5043;
                        float _5087 = mad(_4611, _4982, _4680);
                        float _5089 = mad(_4612, _4980, _4681);
                        float _5091 = mad(_4613, _4987, _4682);
                        float _5093 = abs(_5087);
                        float _5094 = abs(_5089);
                        uint _5096 = asuint(_5093);
                        uint _5097 = asuint(_5094);
                        float _5103 = (((_5096 | _5097) & 2147483647u) == 0u) ? asfloat(_5096 & _5097) : max(_5093, _5094);
                        uint _5104 = asuint(_5103);
                        uint _5125;
                        if (_4480)
                        {
                            precise float _5105 = (-0.5f) + _5091;
                            precise float _5107 = (-0.4000000059604644775390625f) + abs(_5105);
                            float _5112 = ((asuint(_5107) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5107);
                            precise float _5113 = 5.000000476837158203125f * _5112;
                            float _5115 = (_5112 == 0.0f) ? 0.0f : _5113;
                            uint _5116 = asuint(_5115);
                            _5125 = asuint((((_5116 | _5104) & 2147483647u) == 0u) ? asfloat(_5116 & _5104) : max(_5115, _5103));
                        }
                        else
                        {
                            _5125 = _5104;
                        }
                        float _5130 = mad(_4627, _4982, _4696);
                        float _5132 = mad(_4628, _4980, _4697);
                        float _5134 = mad(_4629, _4987, _4698);
                        float _5136 = abs(_5130);
                        float _5137 = abs(_5132);
                        uint _5139 = asuint(_5136);
                        uint _5140 = asuint(_5137);
                        float _5146 = (((_5139 | _5140) & 2147483647u) == 0u) ? asfloat(_5139 & _5140) : max(_5136, _5137);
                        uint _5147 = asuint(_5146);
                        uint _5168;
                        if (_4480)
                        {
                            precise float _5148 = (-0.5f) + _5134;
                            precise float _5150 = (-0.4000000059604644775390625f) + abs(_5148);
                            float _5155 = ((asuint(_5150) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5150);
                            precise float _5156 = 5.000000476837158203125f * _5155;
                            float _5158 = (_5155 == 0.0f) ? 0.0f : _5156;
                            uint _5159 = asuint(_5158);
                            _5168 = asuint((((_5159 | _5147) & 2147483647u) == 0u) ? asfloat(_5159 & _5147) : max(_5158, _5146));
                        }
                        else
                        {
                            _5168 = _5147;
                        }
                        uint _5169 = firstbitlow((_4485 > asfloat(_5125)) ? (4u | _5086) : _5086);
                        bool _5170 = 1u == _5169;
                        bool _5171 = 2u == _5169;
                        bool _5172 = 3u == _5169;
                        precise float _5179 = 0.5f + float(int(_5169));
                        float _5183 = mad(_4579, _4992, _4644);
                        float _5185 = mad(_4580, _4993, _4646);
                        precise float _5188 = _5179 + asfloat(_5172 ? asuint(_5132) : (_5171 ? asuint(_5089) : (_5170 ? asuint(_5046) : asuint(_4990))));
                        float _5190 = mad(_4581, _4994, _4648);
                        precise float _5193 = 0.5f + asfloat(_5172 ? asuint(_5130) : (_5171 ? asuint(_5087) : (_5170 ? asuint(_5044) : asuint(_4988))));
                        float _5194 = abs(_5183);
                        float _5195 = abs(_5185);
                        uint _5197 = asuint(_5194);
                        uint _5198 = asuint(_5195);
                        float _5204 = (((_5197 | _5198) & 2147483647u) == 0u) ? asfloat(_5197 & _5198) : max(_5194, _5195);
                        uint _5205 = asuint(_5204);
                        precise float _5206 = 0.25f * _5188;
                        float _5208 = (_5188 == 0.0f) ? 0.0f : _5206;
                        uint _5229;
                        if (_4480)
                        {
                            precise float _5209 = (-0.5f) + _5190;
                            precise float _5211 = (-0.4000000059604644775390625f) + abs(_5209);
                            float _5216 = ((asuint(_5211) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5211);
                            precise float _5217 = 5.000000476837158203125f * _5216;
                            float _5219 = (_5216 == 0.0f) ? 0.0f : _5217;
                            uint _5220 = asuint(_5219);
                            _5229 = asuint((((_5220 | _5205) & 2147483647u) == 0u) ? asfloat(_5220 & _5205) : max(_5219, _5204));
                        }
                        else
                        {
                            _5229 = _5205;
                        }
                        uint _5243;
                        if (_4485 > asfloat(_5229))
                        {
                            uint _5232 = 1324u + _266;
                            _5243 = (asuint(asfloat(march_k[242])) == 1065353216u) ? 9u : 8u;
                        }
                        else
                        {
                            _5243 = 8u;
                        }
                        float _5244 = mad(_4595, _4992, _4663);
                        float _5246 = mad(_4596, _4993, _4664);
                        float _5248 = mad(_4597, _4994, _4665);
                        float _5250 = abs(_5244);
                        float _5251 = abs(_5246);
                        uint _5253 = asuint(_5250);
                        uint _5254 = asuint(_5251);
                        float _5260 = (((_5253 | _5254) & 2147483647u) == 0u) ? asfloat(_5253 & _5254) : max(_5250, _5251);
                        uint _5261 = asuint(_5260);
                        uint _5282;
                        if (_4480)
                        {
                            precise float _5262 = (-0.5f) + _5248;
                            precise float _5264 = (-0.4000000059604644775390625f) + abs(_5262);
                            float _5269 = ((asuint(_5264) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5264);
                            precise float _5270 = 5.000000476837158203125f * _5269;
                            float _5272 = (_5269 == 0.0f) ? 0.0f : _5270;
                            uint _5273 = asuint(_5272);
                            _5282 = asuint((((_5273 | _5261) & 2147483647u) == 0u) ? asfloat(_5273 & _5261) : max(_5272, _5260));
                        }
                        else
                        {
                            _5282 = _5261;
                        }
                        uint _5286 = (_4485 > asfloat(_5282)) ? (2u | _5243) : _5243;
                        float _5287 = mad(_4611, _4992, _4680);
                        float _5289 = mad(_4612, _4993, _4681);
                        float _5291 = mad(_4613, _4994, _4682);
                        float _5293 = abs(_5287);
                        float _5294 = abs(_5289);
                        uint _5296 = asuint(_5293);
                        uint _5297 = asuint(_5294);
                        float _5303 = (((_5296 | _5297) & 2147483647u) == 0u) ? asfloat(_5296 & _5297) : max(_5293, _5294);
                        uint _5304 = asuint(_5303);
                        uint _5325;
                        if (_4480)
                        {
                            precise float _5305 = (-0.5f) + _5291;
                            precise float _5307 = (-0.4000000059604644775390625f) + abs(_5305);
                            float _5312 = ((asuint(_5307) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5307);
                            precise float _5313 = 5.000000476837158203125f * _5312;
                            float _5315 = (_5312 == 0.0f) ? 0.0f : _5313;
                            uint _5316 = asuint(_5315);
                            _5325 = asuint((((_5316 | _5304) & 2147483647u) == 0u) ? asfloat(_5316 & _5304) : max(_5315, _5303));
                        }
                        else
                        {
                            _5325 = _5304;
                        }
                        float _5329 = asfloat(_5172 ? asuint(_5134) : (_5171 ? asuint(_5091) : (_5170 ? asuint(_5048) : asuint(_4995))));
                        bool _5330 = 1.0f < _5329;
                        bool _5332 = 0.0f > _5329;
                        uint _5333 = firstbitlow((_4485 > asfloat(_5325)) ? (4u | _5286) : _5286);
                        bool _5334 = 1u == _5333;
                        bool _5335 = 2u == _5333;
                        bool _5336 = 3u == _5333;
                        precise float _5347 = 0.5f + float(int(_5333));
                        uint _5352 = _5336 ? asuint(mad(_4627, _4992, _4696)) : (_5335 ? asuint(_5287) : (_5334 ? asuint(_5244) : asuint(_5183)));
                        precise float _5354 = _5347 + asfloat(_5336 ? asuint(mad(_4628, _4993, _4697)) : (_5335 ? asuint(_5289) : (_5334 ? asuint(_5246) : asuint(_5185))));
                        uint _5355 = _5336 ? asuint(mad(_4629, _4994, _4698)) : (_5335 ? asuint(_5291) : (_5334 ? asuint(_5248) : asuint(_5190)));
                        precise float _5357 = 0.5f + asfloat(_5352);
                        precise float _5358 = 0.25f * _5354;
                        float _5360 = (_5354 == 0.0f) ? 0.0f : _5358;
                        bool _5362 = _5332 ? false : (!_5330);
                        uint _10322;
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
                        if (4294967295u == (_5362 ? (((abs(asfloat(_5362 ? (_5172 ? _5168 : (_5362 ? (_5171 ? _5125 : (_5362 ? (_5170 ? _5082 : _5029) : _5352)) : _5352)) : _5352)) <= 0.5f) && (_5332 ? false : (_5330 ? false : true))) ? 4294967295u : 0u) : 0u))
                        {
                            uint _5418;
                            uint _5419;
                            uint _5420;
                            if (heap_tex2d(min((asuint(asfloat(march_k[243]))), NULL_SLOT)).SampleLevel(samp6, float2(_4914, _4918), 0.0f).x < asfloat(_4910))
                            {
                                float4 _5410 = heap_tex2d(min((asuint(asfloat(march_k[244]))), NULL_SLOT)).SampleLevel(samp0, float2(_4914, _4918), 0.0f);
                                _5418 = asuint(_5410.x);
                                _5419 = asuint(_5410.y);
                                _5420 = asuint(_5410.z);
                            }
                            else
                            {
                                _5418 = 1065353216u;
                                _5419 = 1065353216u;
                                _5420 = 1065353216u;
                            }
                            precise float _5421 = (-1.0f) + _4713;
                            bool _5423 = 1.0f < _5421;
                            uint _5432 = asuint(asfloat(march_k[245]));
                            uint _5443 = asuint(heap_tex2d(min((_5432), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_5193, _5208), _5329).xxxx.x);
                            bool _5444 = _5169 == _5333;
                            uint _5496;
                            uint _5497;
                            uint _5498;
                            uint _5499;
                            uint _5500;
                            uint _5501;
                            if (_5444)
                            {
                                uint _5482;
                                uint _5483;
                                uint _5484;
                                uint _5485;
                                uint _5486;
                                if (_5423)
                                {
                                    bool _10213;
                                    uint _5445 = 0u;
                                    uint _5447 = 1065353216u;
                                    uint _5449 = _5443;
                                    uint _5448;
                                    uint _5450;
                                    uint _5456;
                                    uint _5468;
                                    uint _5470;
                                    bool _5479;
                                    for (;;)
                                    {
                                        precise float _5451 = 1.0f / _5421;
                                        precise float _5452 = _5354 - _5188;
                                        precise float _5453 = _5357 - _5193;
                                        precise float _5455 = asfloat(_5355) - _5329;
                                        _5456 = asuint(_5455);
                                        precise float _5457 = 0.25f * _5452;
                                        float _5460 = asfloat(_5447);
                                        precise float _5461 = _5460 * _5451;
                                        float _5465 = ((_5460 == 0.0f) || (_5451 == 0.0f)) ? 0.0f : _5461;
                                        precise float _5466 = 1.0f + _5460;
                                        _5448 = asuint(_5466);
                                        float _5467 = mad(_5465, _5453, _5193);
                                        _5468 = asuint(_5467);
                                        float _5469 = mad((_5452 == 0.0f) ? 0.0f : _5457, _5465, _5208);
                                        _5470 = asuint(_5469);
                                        precise float _5478 = heap_tex2d(min((_5432), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_5467, _5469), mad(_5465, _5455, _5329)).xxxx.x + asfloat(_5449);
                                        _5450 = asuint(_5478);
                                        _5479 = _5466 >= _5421;
                                        if (_5479)
                                        {
                                            _10213 = false;
                                            break;
                                        }
                                        else
                                        {
                                            uint _5446 = _5445 + 1u;
                                            if (_5446 < 4096u)
                                            {
                                                _5445 = _5446;
                                                _5447 = _5448;
                                                _5449 = _5450;
                                                continue;
                                            }
                                            else
                                            {
                                                _10213 = true;
                                                break;
                                            }
                                        }
                                    }
                                    if (_10213)
                                    {
                                        _10211 = false;
                                        _10227 = _787;
                                        _10229 = _787;
                                        _10231 = _787;
                                        _10233 = _787;
                                        _10235 = _787;
                                        _10237 = _787;
                                        _10239 = _787;
                                        _10241 = _787;
                                        _10243 = _787;
                                        _10245 = _787;
                                        _10247 = _787;
                                        _10249 = _787;
                                        _10251 = _787;
                                        _10253 = _787;
                                        _10255 = _787;
                                        _10257 = _787;
                                        _10259 = _787;
                                        _10261 = _787;
                                        _10263 = _787;
                                        _10265 = _787;
                                        _10267 = _787;
                                        _10269 = _787;
                                        _10271 = _787;
                                        break;
                                    }
                                    _5482 = _5470;
                                    _5483 = _5468;
                                    _5484 = _5456;
                                    _5485 = _5448;
                                    _5486 = _5450;
                                }
                                else
                                {
                                    _5482 = _4647;
                                    _5483 = _4649;
                                    _5484 = _4976;
                                    _5485 = _4974;
                                    _5486 = _5443;
                                }
                                precise float _5494 = heap_tex2d(min((_5432), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_5357, _5360), asfloat(_5355)).xxxx.x + asfloat(_5486);
                                _5496 = asuint(_5494);
                                _5497 = _5482;
                                _5498 = _5483;
                                _5499 = _5484;
                                _5500 = _5485;
                                _5501 = _5486;
                            }
                            else
                            {
                                _5496 = _4645;
                                _5497 = _4647;
                                _5498 = _4649;
                                _5499 = _4976;
                                _5500 = _4974;
                                _5501 = _5443;
                            }
                            uint _5731;
                            uint _5732;
                            uint _5733;
                            if (_5444)
                            {
                                _5731 = _5496;
                                _5732 = _5501;
                                _5733 = _4910;
                            }
                            else
                            {
                                uint _5720;
                                uint _5721;
                                if (_5423)
                                {
                                    uint _5505;
                                    uint _5507;
                                    uint _5715;
                                    bool _10215;
                                    uint _5502 = 0u;
                                    uint _5504 = _5501;
                                    uint _5506 = 1065353216u;
                                    float _5514;
                                    float _5535;
                                    float _5536;
                                    float _5537;
                                    uint _5540;
                                    uint _5543;
                                    float _5545;
                                    uint _5546;
                                    float _5557;
                                    uint _5558;
                                    for (;;)
                                    {
                                        precise float _5508 = _4979 - _1168;
                                        precise float _5509 = 1.0f / _5421;
                                        precise float _5510 = _5508 * _4925;
                                        float _5513 = ((_5508 == 0.0f) || _4937) ? 0.0f : _5510;
                                        _5514 = asfloat(_5506);
                                        precise float _5515 = _5514 * _5509;
                                        float _5519 = ((_5514 == 0.0f) || (_5509 == 0.0f)) ? 0.0f : _5515;
                                        float _5520 = asfloat(_5499);
                                        precise float _5521 = _5520 * _5513;
                                        bool _5523 = _5513 == 0.0f;
                                        float _5526 = asfloat(_5500);
                                        precise float _5527 = _5526 * _5513;
                                        precise float _5531 = _4977 * _5513;
                                        _5535 = mad(_5519, ((_5520 == 0.0f) || _5523) ? 0.0f : _5521, _4982);
                                        _5536 = mad(_5519, ((_5526 == 0.0f) || _5523) ? 0.0f : _5527, _4980);
                                        _5537 = mad(_5519, ((_4977 == 0.0f) || _5523) ? 0.0f : _5531, _4987);
                                        float _5539 = mad(_4579, _5535, asfloat(_5496));
                                        _5540 = asuint(_5539);
                                        float _5542 = mad(_4580, _5536, asfloat(_5497));
                                        _5543 = asuint(_5542);
                                        _5545 = mad(_4581, _5537, asfloat(_5498));
                                        _5546 = asuint(_5545);
                                        float _5547 = abs(_5539);
                                        float _5548 = abs(_5542);
                                        uint _5550 = asuint(_5547);
                                        uint _5551 = asuint(_5548);
                                        _5557 = (((_5550 | _5551) & 2147483647u) == 0u) ? asfloat(_5550 & _5551) : max(_5547, _5548);
                                        _5558 = asuint(_5557);
                                        uint _5579;
                                        if (_4480)
                                        {
                                            precise float _5559 = (-0.5f) + _5545;
                                            precise float _5561 = (-0.4000000059604644775390625f) + abs(_5559);
                                            float _5566 = ((asuint(_5561) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5561);
                                            precise float _5567 = 5.000000476837158203125f * _5566;
                                            float _5569 = (_5566 == 0.0f) ? 0.0f : _5567;
                                            uint _5570 = asuint(_5569);
                                            _5579 = asuint((((_5570 | _5558) & 2147483647u) == 0u) ? asfloat(_5570 & _5558) : max(_5569, _5557));
                                        }
                                        else
                                        {
                                            _5579 = _5558;
                                        }
                                        uint _5593;
                                        if (_4485 > asfloat(_5579))
                                        {
                                            uint _5582 = 1324u + _266;
                                            _5593 = (asuint(asfloat(march_k[246])) == 1065353216u) ? 9u : 8u;
                                        }
                                        else
                                        {
                                            _5593 = 8u;
                                        }
                                        float _5594 = mad(_4595, _5535, _4663);
                                        float _5596 = mad(_4596, _5536, _4664);
                                        float _5598 = mad(_4597, _5537, _4665);
                                        float _5600 = abs(_5594);
                                        float _5601 = abs(_5596);
                                        uint _5603 = asuint(_5600);
                                        uint _5604 = asuint(_5601);
                                        float _5610 = (((_5603 | _5604) & 2147483647u) == 0u) ? asfloat(_5603 & _5604) : max(_5600, _5601);
                                        uint _5611 = asuint(_5610);
                                        uint _5632;
                                        if (_4480)
                                        {
                                            precise float _5612 = (-0.5f) + _5598;
                                            precise float _5614 = (-0.4000000059604644775390625f) + abs(_5612);
                                            float _5619 = ((asuint(_5614) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5614);
                                            precise float _5620 = 5.000000476837158203125f * _5619;
                                            float _5622 = (_5619 == 0.0f) ? 0.0f : _5620;
                                            uint _5623 = asuint(_5622);
                                            _5632 = asuint((((_5623 | _5611) & 2147483647u) == 0u) ? asfloat(_5623 & _5611) : max(_5622, _5610));
                                        }
                                        else
                                        {
                                            _5632 = _5611;
                                        }
                                        uint _5636 = (_4485 > asfloat(_5632)) ? (2u | _5593) : _5593;
                                        float _5637 = mad(_4611, _5535, _4680);
                                        float _5639 = mad(_4612, _5536, _4681);
                                        float _5641 = mad(_4613, _5537, _4682);
                                        float _5643 = abs(_5637);
                                        float _5644 = abs(_5639);
                                        uint _5646 = asuint(_5643);
                                        uint _5647 = asuint(_5644);
                                        float _5653 = (((_5646 | _5647) & 2147483647u) == 0u) ? asfloat(_5646 & _5647) : max(_5643, _5644);
                                        uint _5654 = asuint(_5653);
                                        uint _5675;
                                        if (_4480)
                                        {
                                            precise float _5655 = (-0.5f) + _5641;
                                            precise float _5657 = (-0.4000000059604644775390625f) + abs(_5655);
                                            float _5662 = ((asuint(_5657) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5657);
                                            precise float _5663 = 5.000000476837158203125f * _5662;
                                            float _5665 = (_5662 == 0.0f) ? 0.0f : _5663;
                                            uint _5666 = asuint(_5665);
                                            _5675 = asuint((((_5666 | _5654) & 2147483647u) == 0u) ? asfloat(_5666 & _5654) : max(_5665, _5653));
                                        }
                                        else
                                        {
                                            _5675 = _5654;
                                        }
                                        precise float _5680 = 1.0f + _5514;
                                        _5507 = asuint(_5680);
                                        uint _5681 = firstbitlow((_4485 > asfloat(_5675)) ? (4u | _5636) : _5636);
                                        bool _5682 = 1u == _5681;
                                        bool _5683 = 2u == _5681;
                                        bool _5684 = 3u == _5681;
                                        precise float _5695 = 0.5f + float(int(_5681));
                                        precise float _5702 = _5695 + asfloat(_5684 ? asuint(mad(_4628, _5536, _4697)) : (_5683 ? asuint(_5639) : (_5682 ? asuint(_5596) : _5543)));
                                        precise float _5705 = 0.5f + asfloat(_5684 ? asuint(mad(_4627, _5535, _4696)) : (_5683 ? asuint(_5637) : (_5682 ? asuint(_5594) : _5540)));
                                        precise float _5706 = 0.25f * _5702;
                                        float4 _5713 = heap_tex2d(min((_5432), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_5705, (_5702 == 0.0f) ? 0.0f : _5706), asfloat(_5684 ? asuint(mad(_4629, _5537, _4698)) : (_5683 ? asuint(_5641) : (_5682 ? asuint(_5598) : _5546)))).xxxx;
                                        float _5714 = _5713.x;
                                        _5715 = asuint(_5714);
                                        precise float _5717 = _5714 + asfloat(_5504);
                                        _5505 = asuint(_5717);
                                        if (_5680 >= _5421)
                                        {
                                            _10215 = false;
                                            break;
                                        }
                                        else
                                        {
                                            uint _5503 = _5502 + 1u;
                                            if (_5503 < 4096u)
                                            {
                                                _5502 = _5503;
                                                _5504 = _5505;
                                                _5506 = _5507;
                                                continue;
                                            }
                                            else
                                            {
                                                _10215 = true;
                                                break;
                                            }
                                        }
                                    }
                                    if (_10215)
                                    {
                                        _10211 = false;
                                        _10227 = _787;
                                        _10229 = _787;
                                        _10231 = _787;
                                        _10233 = _787;
                                        _10235 = _787;
                                        _10237 = _787;
                                        _10239 = _787;
                                        _10241 = _787;
                                        _10243 = _787;
                                        _10245 = _787;
                                        _10247 = _787;
                                        _10249 = _787;
                                        _10251 = _787;
                                        _10253 = _787;
                                        _10255 = _787;
                                        _10257 = _787;
                                        _10259 = _787;
                                        _10261 = _787;
                                        _10263 = _787;
                                        _10265 = _787;
                                        _10267 = _787;
                                        _10269 = _787;
                                        _10271 = _787;
                                        break;
                                    }
                                    _5720 = _5505;
                                    _5721 = _5715;
                                }
                                else
                                {
                                    _5720 = _5501;
                                    _5721 = _4910;
                                }
                                precise float _5729 = heap_tex2d(min((_5432), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_5357, _5360), asfloat(_5355)).xxxx.x + asfloat(_5720);
                                _5731 = asuint(_5729);
                                _5732 = _5720;
                                _5733 = _5721;
                            }
                            float _5734 = asfloat(_5731);
                            precise float _5735 = _5734 * _4925;
                            float _5738 = ((_5734 == 0.0f) || _4937) ? 0.0f : _5735;
                            float _5739 = asfloat(_5418);
                            precise float _5740 = _5738 * _5739;
                            bool _5741 = _5738 == 0.0f;
                            uint _5745 = asuint((_5741 || (_5739 == 0.0f)) ? 0.0f : _5740);
                            float _5746 = asfloat(_5419);
                            precise float _5747 = _5738 * _5746;
                            uint _5751 = asuint((_5741 || (_5746 == 0.0f)) ? 0.0f : _5747);
                            float _5752 = asfloat(_5420);
                            precise float _5753 = _5738 * _5752;
                            uint _5757 = asuint((_5741 || (_5752 == 0.0f)) ? 0.0f : _5753);
                            _10322 = _5745;
                            _10323 = _5751;
                            _10324 = _5757;
                            _10325 = _5751;
                            _10326 = _5745;
                            _10327 = _5757;
                            _10328 = _5500;
                            _10329 = _4978;
                            _10330 = _4981;
                            _10331 = _5732;
                            _10332 = asuint(_5421);
                            _10333 = _5733;
                        }
                        else
                        {
                            _10322 = _3847;
                            _10323 = _3847;
                            _10324 = _3847;
                            _10325 = _3847;
                            _10326 = _3847;
                            _10327 = _3847;
                            _10328 = _4974;
                            _10329 = _4978;
                            _10330 = _4981;
                            _10331 = _4915;
                            _10332 = _4919;
                            _10333 = _4910;
                        }
                        _5765 = _10322;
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
                    }
                    else
                    {
                        _5765 = _4755;
                        _5766 = _4907;
                        _5767 = _4909;
                        _5768 = asuint(_4713);
                        _5769 = _4645;
                        _5770 = _4647;
                        _5771 = _4809;
                        _5772 = _4895;
                        _5773 = _4852;
                        _5774 = _4915;
                        _5775 = _4919;
                        _5776 = _4910;
                    }
                    uint _10302;
                    uint _10305;
                    uint _10308;
                    uint _10311;
                    uint _10314;
                    uint _10317;
                    if (_4920)
                    {
                        _10302 = _5765;
                        _10305 = _5766;
                        _10308 = _5767;
                        _10311 = _5768;
                        _10314 = _5769;
                        _10317 = _5770;
                    }
                    else
                    {
                        float _5777 = asfloat(_5776);
                        bool _5778 = 0.0f > _5777;
                        bool _5779 = 1.0f < _5777;
                        bool _5781 = _5779 ? false : (!_5778);
                        uint _10301;
                        uint _10304;
                        uint _10307;
                        uint _10310;
                        uint _10313;
                        uint _10316;
                        if (4294967295u == (_5781 ? (((abs(asfloat(_5781 ? (_4899 ? _5772 : (_5781 ? (_4898 ? _5773 : (_5781 ? (_4897 ? _5771 : _5765) : _5765)) : _5765)) : _5765)) <= 0.5f) && (_5779 ? false : (_5778 ? false : true))) ? 4294967295u : 0u) : 0u))
                        {
                            float _5810 = asfloat(_5774);
                            float _5811 = asfloat(_5775);
                            float4 _5813 = heap_tex2d(min((asuint(asfloat(march_k[247]))), NULL_SLOT)).SampleLevel(samp6, float2(_5810, _5811), 0.0f);
                            uint _5897;
                            uint _5898;
                            uint _5899;
                            if (_5777 <= _5813.y)
                            {
                                uint _5854;
                                uint _5855;
                                uint _5856;
                                if (heap_tex2d(min((asuint(asfloat(march_k[243]))), NULL_SLOT)).SampleLevel(samp6, float2(_5810, _5811), 0.0f).x < _5777)
                                {
                                    float4 _5846 = heap_tex2d(min((asuint(asfloat(march_k[244]))), NULL_SLOT)).SampleLevel(samp0, float2(_5810, _5811), 0.0f);
                                    _5854 = asuint(_5846.x);
                                    _5855 = asuint(_5846.y);
                                    _5856 = asuint(_5846.z);
                                }
                                else
                                {
                                    _5854 = 1065353216u;
                                    _5855 = 1065353216u;
                                    _5856 = 1065353216u;
                                }
                                uint _10319;
                                uint _10320;
                                uint _10321;
                                if (_5777 >= _5813.x)
                                {
                                    float4 _5873 = heap_tex2d(min((asuint(asfloat(march_k[245]))), NULL_SLOT)).SampleCmpLevelZero(samp7, float2(_5810, _5811), _5777).xxxx;
                                    float _5874 = _5873.x;
                                    float _5875 = asfloat(_5854);
                                    precise float _5876 = _5874 * _5875;
                                    bool _5877 = _5874 == 0.0f;
                                    float _5882 = asfloat(_5855);
                                    precise float _5883 = _5874 * _5882;
                                    float _5888 = asfloat(_5856);
                                    precise float _5889 = _5874 * _5888;
                                    _10319 = asuint((_5877 || (_5875 == 0.0f)) ? 0.0f : _5876);
                                    _10320 = asuint((_5877 || (_5882 == 0.0f)) ? 0.0f : _5883);
                                    _10321 = asuint((_5877 || (_5888 == 0.0f)) ? 0.0f : _5889);
                                }
                                else
                                {
                                    _10319 = _5854;
                                    _10320 = _5855;
                                    _10321 = _5856;
                                }
                                _5897 = _10319;
                                _5898 = _10320;
                                _5899 = _10321;
                            }
                            else
                            {
                                _5897 = 0u;
                                _5898 = 0u;
                                _5899 = 0u;
                            }
                            _10301 = _5897;
                            _10304 = _5898;
                            _10307 = _5899;
                            _10310 = _5898;
                            _10313 = _5897;
                            _10316 = _5899;
                        }
                        else
                        {
                            _10301 = _3847;
                            _10304 = _3847;
                            _10307 = _3847;
                            _10310 = _3847;
                            _10313 = _3847;
                            _10316 = _3847;
                        }
                        _10302 = _10301;
                        _10305 = _10304;
                        _10308 = _10307;
                        _10311 = _10310;
                        _10314 = _10313;
                        _10317 = _10316;
                    }
                    _10303 = _10302;
                    _10306 = _10305;
                    _10309 = _10308;
                    _10312 = _10311;
                    _10315 = _10314;
                    _10318 = _10317;
                }
                else
                {
                    _10303 = 1065353216u;
                    _10306 = 1065353216u;
                    _10309 = 1065353216u;
                    _10312 = _3847;
                    _10315 = _3847;
                    _10318 = _3847;
                }
                _5906 = _10303;
                _5907 = _10306;
                _5908 = _10309;
                _5909 = _10312;
                _5910 = _10315;
                _5911 = _10318;
            }
            precise float _5912 = 0.00012500000593718141317367553710938f * _1683;
            bool _5914 = _1683 == 0.0f;
            float _5916 = log2(_5914 ? 0.0f : _5912);
            uint _5917 = 1024u + _729;
            float _5925 = asfloat(march_k[248]);
            uint _5926 = 1028u + _729;
            uint _5943 = asuint(asfloat(march_k[249]));
            bool _5945 = (_5943 >> 31u) != 0u;
            uint _5946 = min(_5945 ? HEAP_VIEW_SLOT : _5943, NULL_SLOT);
            uint _5958 = _5945 ? (_5943 << 4u) : asuint(asfloat(march_k[250]));
            uint _5959 = 8u + _5958;
            float _5966 = asfloat(march_k[251]);
            uint _5967 = 1996u + _729;
            uint _5976 = 2000u + _729;
            uint _5984 = 2004u + _729;
            float _5992 = asfloat(march_k[252]);
            precise float _5993 = 0.25f * _5916;
            float _5997 = mad(_5992, _4156, asfloat(march_k[253]));
            float _5998 = mad(_5992, _4157, asfloat(march_k[254]));
            float4 _6012 = heap_tex2darr(min((asuint(asfloat(march_k[255]))), NULL_SLOT)).SampleLevel(samp0, float3(_5997, _5998, 0.0f), 0.0f);
            float4 _6029 = heap_tex2darr(min((asuint(asfloat(march_k[256]))), NULL_SLOT)).SampleLevel(samp0, float3(_5997, _5998, 0.0f), 0.0f);
            float _6031 = _6029.x;
            float _6032 = _6029.y;
            float _6033 = _6029.z;
            uint _6043 = asuint(asfloat(march_k[257]));
            bool _6045 = (_6043 >> 31u) != 0u;
            uint _6046 = min(_6045 ? HEAP_VIEW_SLOT : _6043, NULL_SLOT);
            uint _6058 = _6045 ? (_6043 << 4u) : asuint(asfloat(march_k[258]));
            uint _6059 = 144u + _6058;
            float _6066 = asfloat(march_k[259]);
            uint _6067 = 148u + _6058;
            float _6075 = asfloat(march_k[260]);
            uint _6076 = 152u + _6058;
            float _6084 = asfloat(march_k[261]);
            uint _6085 = 156u + _6058;
            float _6093 = asfloat(march_k[262]);
            float4 _6108 = heap_tex1d(min((asuint(asfloat(march_k[263]))), NULL_SLOT)).SampleLevel(samp0, exp2((_5916 == 0.0f) ? 0.0f : _5993), 0.0f);
            float _6109 = _6108.x;
            float _6110 = _6108.y;
            float _6111 = _6108.z;
            uint _6115 = min((_118 + 1104u), 2147483584u) >> 2u;
            float4 _6128 = asfloat(uint4(march_k[264], march_k[265], march_k[266], march_k[267]));
            float _6129 = _6128.x;
            float _6130 = _6128.y;
            float _6131 = _6128.z;
            float4 _6140 = asfloat(uint4(_787, _787, _787, march_k[268]));
            float _6141 = _6140.w;
            precise float _6142 = _6012.y - _6032;
            precise float _6143 = _6012.x - _6031;
            precise float _6144 = 0.886227548122406005859375f * _6032;
            float _6147 = (_6032 == 0.0f) ? 0.0f : _6144;
            precise float _6148 = _6012.z - _6033;
            precise float _6149 = _6141 * _1683;
            float _6153 = clamp(((_6141 == 0.0f) || _5914) ? 0.0f : _6149, 0.0f, 1.0f);
            precise float _6154 = 0.886227548122406005859375f * _6142;
            float _6156 = (_6142 == 0.0f) ? 0.0f : _6154;
            precise float _6157 = 0.886227548122406005859375f * _6031;
            float _6159 = (_6031 == 0.0f) ? 0.0f : _6157;
            precise float _6160 = _5966 * _6147;
            bool _6161 = _5966 == 0.0f;
            precise float _6165 = 0.886227548122406005859375f * _6143;
            float _6167 = (_6143 == 0.0f) ? 0.0f : _6165;
            precise float _6168 = 0.886227548122406005859375f * _6148;
            float _6170 = (_6148 == 0.0f) ? 0.0f : _6168;
            precise float _6171 = _5966 * _6156;
            precise float _6175 = _5966 * _6159;
            precise float _6179 = 0.886227548122406005859375f * _6033;
            float _6181 = (_6033 == 0.0f) ? 0.0f : _6179;
            precise float _6182 = _5966 * _6167;
            precise float _6186 = _5966 * _6170;
            float _6190 = mad((_6161 || (_6156 == 0.0f)) ? 0.0f : _6171, _6153, (_6161 || (_6147 == 0.0f)) ? 0.0f : _6160);
            uint _6191 = 240u + _6058;
            float _6198 = asfloat(march_k[269]);
            precise float _6199 = _5966 * _6181;
            float _6203 = mad((_6161 || (_6167 == 0.0f)) ? 0.0f : _6182, _6153, (_6161 || (_6159 == 0.0f)) ? 0.0f : _6175);
            precise float _6205 = asfloat(_5910) - _4386;
            precise float _6206 = _6190 * _3846;
            float _6209 = ((_6190 == 0.0f) || _4384) ? 0.0f : _6206;
            precise float _6212 = asfloat(_5909) - _4386;
            float _6213 = mad((_6161 || (_6170 == 0.0f)) ? 0.0f : _6186, _6153, (_6161 || (_6181 == 0.0f)) ? 0.0f : _6199);
            precise float _6214 = _6203 * _3846;
            float _6217 = ((_6203 == 0.0f) || _4384) ? 0.0f : _6214;
            precise float _6220 = _6209 * _6209;
            precise float _6222 = asfloat(_5911) - _4386;
            precise float _6223 = _6213 * _3846;
            float _6226 = ((_6213 == 0.0f) || _4384) ? 0.0f : _6223;
            precise float _6228 = _6129 * _6109;
            float _6232 = ((_6129 == 0.0f) || (_6109 == 0.0f)) ? 0.0f : _6228;
            float _6233 = log2(mad(asfloat(march_k[270]), _1673, 1.0f));
            precise float _6235 = _6130 * _6110;
            float _6239 = ((_6130 == 0.0f) || (_6110 == 0.0f)) ? 0.0f : _6235;
            precise float _6240 = _6131 * _6111;
            float _6244 = ((_6131 == 0.0f) || (_6111 == 0.0f)) ? 0.0f : _6240;
            float _6245 = mad(_1312, _6222, _4386);
            float _6246 = mad(_1312, _6212, _4386);
            float _6248 = mad(_1312, _6205, _4386);
            precise float _6249 = _6093 * _6239;
            bool _6250 = _6093 == 0.0f;
            bool _6251 = _6239 == 0.0f;
            float _6253 = (_6250 || _6251) ? 0.0f : _6249;
            precise float _6254 = _6093 * _6232;
            bool _6255 = _6232 == 0.0f;
            float _6257 = (_6250 || _6255) ? 0.0f : _6254;
            precise float _6258 = _5925 * _6233;
            float _6262 = ((_5925 == 0.0f) || (_6233 == 0.0f)) ? 0.0f : _6258;
            float _6263 = sqrt(mad(_6226, _6226, mad(_6217, _6217, _6220)));
            precise float _6264 = _6093 * _6244;
            bool _6265 = _6244 == 0.0f;
            float _6267 = (_6250 || _6265) ? 0.0f : _6264;
            uint _6376;
            uint _6377;
            uint _6378;
            if (1.0f > _6262)
            {
                float _6273 = asfloat(march_k[271]);
                uint _6274 = 1012u + _729;
                precise float _6285 = 1.0f / float(asuint(asfloat(march_k[272])));
                precise float _6286 = _6262 - _6285;
                precise float _6288 = (-0.949999988079071044921875f) + _6262;
                precise float _6294 = 19.999996185302734375f * _6288;
                float _6298 = clamp((_6288 == 0.0f) ? 0.0f : _6294, 0.0f, 1.0f);
                float4 _6312 = heap_tex3d(min((asuint(asfloat(march_k[273]))), NULL_SLOT)).SampleLevel(samp0, float3(_508, _491, ((asuint(_6286) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6286)), 0.0f);
                float _6314 = _6312.x;
                float _6315 = _6312.y;
                float _6316 = _6312.z;
                precise float _6317 = 0.886227548122406005859375f * _6316;
                float _6319 = (_6316 == 0.0f) ? 0.0f : _6317;
                precise float _6321 = 0.886227548122406005859375f * _6315;
                float _6323 = (_6315 == 0.0f) ? 0.0f : _6321;
                precise float _6325 = 0.886227548122406005859375f * _6314;
                float _6327 = (_6314 == 0.0f) ? 0.0f : _6325;
                float _6332 = ((asuint(_6319) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6319);
                float _6336 = ((asuint(_6323) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6323);
                float _6340 = ((asuint(_6327) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6327);
                precise float _6341 = (-0.0f) - _6273;
                precise float _6343 = _6273 * _6332;
                bool _6344 = _6273 == 0.0f;
                precise float _6349 = _6273 * _6340;
                precise float _6354 = _6273 * _6336;
                float _6358 = mad(mad(_6341, _6332, _6213), _6298, (_6344 || (_6332 == 0.0f)) ? 0.0f : _6343);
                float _6359 = mad(mad(_6341, _6340, _6203), _6298, (_6344 || (_6340 == 0.0f)) ? 0.0f : _6349);
                float _6360 = mad(mad(_6341, _6336, _6190), _6298, (_6344 || (_6336 == 0.0f)) ? 0.0f : _6354);
                precise float _6361 = _6358 * _3846;
                precise float _6366 = _6359 * _3846;
                precise float _6371 = _6360 * _3846;
                _6376 = asuint(((_6360 == 0.0f) || _4384) ? 0.0f : _6371);
                _6377 = asuint(((_6358 == 0.0f) || _4384) ? 0.0f : _6361);
                _6378 = asuint(((_6359 == 0.0f) || _4384) ? 0.0f : _6366);
            }
            else
            {
                _6376 = asuint(_6209);
                _6377 = asuint(_6226);
                _6378 = asuint(_6217);
            }
            bool _6380 = 0.0f < asfloat(_3438);
            float3 _6389 = asfloat(uint3(_787, _787, march_k[274]));
            float _6390 = _6389.z;
            float _6391 = asfloat(_3773);
            precise float _6392 = _6390 * _6391;
            bool _6394 = _6391 == 0.0f;
            float _6396 = ((_6390 == 0.0f) || _6394) ? 0.0f : _6392;
            float _6397 = asfloat(_6378);
            precise float _6398 = _6396 * _6397;
            bool _6399 = _6396 == 0.0f;
            float _6402 = (_6399 || (_6397 == 0.0f)) ? 0.0f : _6398;
            float _6403 = asfloat(_6376);
            precise float _6404 = _6396 * _6403;
            float _6407 = (_6399 || (_6403 == 0.0f)) ? 0.0f : _6404;
            float _6408 = asfloat(_6377);
            precise float _6409 = _6396 * _6408;
            float _6412 = (_6399 || (_6408 == 0.0f)) ? 0.0f : _6409;
            precise float _6413 = _2063 * _6402;
            bool _6414 = _2063 == 0.0f;
            precise float _6418 = _2063 * _6407;
            precise float _6422 = _2063 * _6412;
            uint _6467;
            uint _6468;
            uint _6469;
            if (_6380)
            {
                float _6431 = asfloat(march_k[20]);
                float4 _6447 = heap_tex3d(min((asuint(asfloat(march_k[275]))), NULL_SLOT)).SampleLevel(samp2, float3(mad(_6431, _1682, 0.5f), mad(_6431, _1681, 0.5f), _1712), 0.0f);
                float _6449 = _6447.x;
                float _6450 = _6447.y;
                float _6451 = _6447.z;
                precise float _6452 = _5966 * _6449;
                precise float _6457 = _5966 * _6450;
                precise float _6462 = _5966 * _6451;
                _6467 = asuint((_6161 || (_6451 == 0.0f)) ? 0.0f : _6462);
                _6468 = asuint((_6161 || (_6450 == 0.0f)) ? 0.0f : _6457);
                _6469 = asuint((_6161 || (_6449 == 0.0f)) ? 0.0f : _6452);
            }
            else
            {
                _6467 = 0u;
                _6468 = 0u;
                _6469 = 0u;
            }
            float _6470 = asfloat(_1647);
            float _6471 = asfloat(_4155);
            float _6472 = asfloat(_4154);
            float _6479 = (((_1647 | _4155) & 2147483647u) == 0u) ? asfloat(_1647 & _4155) : max(_6470, _6471);
            uint _6481 = asuint(_6479);
            uint _6491 = min((_118 + 2368u), 2147483584u) >> 2u;
            float4 _6499 = asfloat(uint4(_787, _787, march_k[276], march_k[277]));
            float _6502 = mad(_6499.z, (((_6481 | _4154) & 2147483647u) == 0u) ? asfloat(_6481 & _4154) : max(_6479, _6472), -1.0f);
            precise float _6503 = _6502 * (-2.0f);
            float _6506 = clamp((_6502 == 0.0f) ? 0.0f : _6503, 0.0f, 1.0f);
            precise float _6507 = _6506 * _3841;
            float _6511 = ((_6506 == 0.0f) || (_3841 == 0.0f)) ? 0.0f : _6507;
            precise float _6514 = (-0.0f) - _6511;
            float _6515 = mad(_6514, _6511, 1.0f);
            float _6516 = log2(mad(_1476, _6511, mad(_6511, _6511, 1.0f)));
            precise float _6517 = 1.5f * _6516;
            precise float _6521 = 1.0f / exp2((_6516 == 0.0f) ? 0.0f : _6517);
            precise float _6522 = _6515 * _6521;
            float _6526 = ((_6515 == 0.0f) || (_6521 == 0.0f)) ? 0.0f : _6522;
            precise float _6527 = 0.079577468335628509521484375f * _6526;
            float _6529 = (_6526 == 0.0f) ? 0.0f : _6527;
            uint _6557;
            uint _6558;
            uint _6559;
            if (0.0f < _3870)
            {
                precise float _6531 = 0.3125f * _3876;
                float4 _6536 = heap_tex2d(min((_1451), NULL_SLOT)).SampleLevel(samp0, float2((_3876 == 0.0f) ? 0.0f : _6531, _1560), 0.0f);
                float _6538 = _6536.x;
                float _6539 = _6536.y;
                float _6540 = _6536.z;
                precise float _6541 = _6538 * _3870;
                bool _6543 = _3870 == 0.0f;
                precise float _6547 = _6539 * _3870;
                precise float _6552 = _6540 * _3870;
                _6557 = asuint(((_6540 == 0.0f) || _6543) ? 0.0f : _6552);
                _6558 = asuint(((_6539 == 0.0f) || _6543) ? 0.0f : _6547);
                _6559 = asuint(((_6538 == 0.0f) || _6543) ? 0.0f : _6541);
            }
            else
            {
                _6557 = 0u;
                _6558 = 0u;
                _6559 = 0u;
            }
            bool _6560 = 0.0f < _3882;
            precise float _6561 = 1.25f * _1712;
            float _6566 = _6560 ? clamp((_1712 == 0.0f) ? 0.0f : _6561, 0.0f, 1.0f) : _1712;
            precise float _6567 = _1580 * _3882;
            bool _6569 = _3882 == 0.0f;
            precise float _6573 = _1584 * _3882;
            precise float _6578 = _1588 * _3882;
            float _6583 = asfloat(_6559);
            float _6585 = _6560 ? mad(_6560 ? (((_1580 == 0.0f) || _6569) ? 0.0f : _6567) : _3870, _6566, _6583) : _6583;
            float _6586 = asfloat(_6558);
            float _6588 = _6560 ? mad(_6560 ? (((_1584 == 0.0f) || _6569) ? 0.0f : _6573) : _3876, _6566, _6586) : _6586;
            float _6589 = asfloat(_6557);
            float _6591 = _6560 ? mad(_6560 ? (((_1588 == 0.0f) || _6569) ? 0.0f : _6578) : _3882, _6566, _6589) : _6589;
            precise float _6592 = _6248 * _4395;
            bool _6593 = _6248 == 0.0f;
            bool _6594 = _4395 == 0.0f;
            float _6596 = (_6593 || _6594) ? 0.0f : _6592;
            precise float _6597 = _6246 * _4395;
            bool _6598 = _6246 == 0.0f;
            float _6600 = (_6598 || _6594) ? 0.0f : _6597;
            precise float _6601 = _4395 + (-0.5f);
            precise float _6602 = _6601 * 2.0f;
            float _6603 = clamp(_6602, 0.0f, 1.0f);
            precise float _6604 = _6391 * _1568;
            float _6607 = (_6394 || (_1568 == 0.0f)) ? 0.0f : _6604;
            precise float _6608 = _6245 * _4395;
            bool _6609 = _6245 == 0.0f;
            float _6611 = (_6609 || _6594) ? 0.0f : _6608;
            precise float _6612 = _6596 * _6232;
            float _6615 = ((_6596 == 0.0f) || _6255) ? 0.0f : _6612;
            precise float _6616 = _6600 * _6239;
            float _6619 = ((_6600 == 0.0f) || _6251) ? 0.0f : _6616;
            precise float _6620 = _6603 * _6585;
            bool _6621 = _6603 == 0.0f;
            float _6625 = mad(_6603, _6585, _6529);
            float _6626 = mad(_6603, _6588, _6529);
            precise float _6627 = _6198 * _6615;
            bool _6628 = _6198 == 0.0f;
            float _6631 = (_6628 || (_6615 == 0.0f)) ? 0.0f : _6627;
            precise float _6632 = _6198 * _6619;
            float _6635 = (_6628 || (_6619 == 0.0f)) ? 0.0f : _6632;
            precise float _6636 = _6603 * _6588;
            precise float _6640 = _6603 * _6591;
            float _6644 = mad(_6603, _6591, _6529);
            precise float _6645 = _6607 * _6248;
            bool _6646 = _6607 == 0.0f;
            float _6648 = (_6646 || _6593) ? 0.0f : _6645;
            precise float _6649 = _6631 * _6625;
            precise float _6654 = _6635 * _6626;
            precise float _6659 = _6607 * _6246;
            float _6661 = (_6646 || _6598) ? 0.0f : _6659;
            precise float _6662 = _6607 * _6245;
            float _6664 = (_6646 || _6609) ? 0.0f : _6662;
            precise float _6665 = _6611 * _6244;
            float _6668 = ((_6611 == 0.0f) || _6265) ? 0.0f : _6665;
            precise float _6669 = _6648 * _6263;
            bool _6671 = _6263 == 0.0f;
            float _6673 = ((_6648 == 0.0f) || _6671) ? 0.0f : _6669;
            precise float _6674 = 1.0f - _4395;
            precise float _6675 = _6661 * _6263;
            float _6678 = ((_6661 == 0.0f) || _6671) ? 0.0f : _6675;
            precise float _6679 = _6664 * _6263;
            float _6682 = ((_6664 == 0.0f) || _6671) ? 0.0f : _6679;
            precise float _6683 = _6198 * _6668;
            float _6686 = (_6628 || (_6668 == 0.0f)) ? 0.0f : _6683;
            precise float _6687 = _6066 * _6673;
            float _6691 = ((_6066 == 0.0f) || (_6673 == 0.0f)) ? 0.0f : _6687;
            float _6692 = mad(0.5f, _6674, _4395);
            precise float _6693 = _6075 * _6678;
            float _6697 = ((_6075 == 0.0f) || (_6678 == 0.0f)) ? 0.0f : _6693;
            precise float _6698 = _6084 * _6682;
            float _6702 = ((_6084 == 0.0f) || (_6682 == 0.0f)) ? 0.0f : _6698;
            precise float _6703 = _6686 * _6644;
            precise float _6708 = _6691 * _6692;
            bool _6709 = _6691 == 0.0f;
            bool _6710 = _6692 == 0.0f;
            precise float _6713 = _6697 * _6692;
            bool _6714 = _6697 == 0.0f;
            precise float _6717 = _6702 * _6692;
            bool _6718 = _6702 == 0.0f;
            uint _8054;
            uint _8055;
            uint _8056;
            if (_6380)
            {
                float _6730 = (((_1623 | _1626) & 2147483647u) == 0u) ? asfloat(_1623 & _1626) : max(asfloat(_1623), asfloat(_1626));
                uint _6732 = asuint(_6730);
                precise float _6739 = (-0.0f) - _1673;
                precise float _6740 = 0.00019999999494757503271102905273438f * _6739;
                precise float _6744 = ((_6739 == 0.0f) ? 0.0f : _6740) + 1.0f;
                float _6745 = clamp(_6744, 0.0f, 1.0f);
                float _6746 = sqrt((((_6732 | _1628) & 2147483647u) == 0u) ? asfloat(_6732 & _1628) : max(_6730, asfloat(_1628)));
                precise float _6747 = 8.0f * _6745;
                float _6750 = (_6745 == 0.0f) ? 0.0f : _6747;
                precise float _6751 = _6750 * _6746;
                float _6755 = ((_6750 == 0.0f) || (_6746 == 0.0f)) ? 0.0f : _6751;
                uint _6756 = asuint(_6755);
                uint _6765 = uint(int((((1082130432u | _6756) & 2147483647u) == 0u) ? asfloat(1082130432u & _6756) : max(4.0f, _6755)));
                uint _7823;
                uint _7824;
                uint _7825;
                if (int(0u) < int(_6765))
                {
                    uint _6770 = min((_118 + 1184u), 2147483584u) >> 2u;
                    float3 _6780 = asfloat(uint3(march_k[278], march_k[279], march_k[280]));
                    float _6781 = _6780.x;
                    float _6782 = _6780.y;
                    float _6783 = _6780.z;
                    float _6790 = asfloat(march_k[281]);
                    float _6797 = asfloat(march_k[282]);
                    float _6804 = asfloat(march_k[283]);
                    float _6811 = asfloat(march_k[284]);
                    uint _6815;
                    uint _6817;
                    uint _6819;
                    uint _6821;
                    bool _10217;
                    bool _10219;
                    uint _6812 = 0u;
                    uint _6814 = 0u;
                    uint _6816 = 1065353216u;
                    uint _6818 = 1065353216u;
                    uint _6820 = 1065353216u;
                    uint _6822 = 0u;
                    uint _6823;
                    float _6837;
                    float _6838;
                    float _6839;
                    float _6843;
                    float _6854;
                    bool _6858;
                    for (;;)
                    {
                        precise float _6825 = 0.5f + float(int(_6814));
                        precise float _6827 = 1.0f / float(int(_6765));
                        precise float _6828 = _6825 * _6827;
                        float _6832 = ((_6825 == 0.0f) || (_6827 == 0.0f)) ? 0.0f : _6828;
                        precise float _6833 = _6832 * _6832;
                        precise float _6834 = 500.0f * _6833;
                        _6837 = (_6833 == 0.0f) ? 0.0f : _6834;
                        _6823 = asuint(_6837);
                        _6838 = mad(_6782, _6837, _1681);
                        _6839 = mad(_6781, _6837, _1682);
                        precise float _6840 = _6838 - _765;
                        precise float _6841 = _6839 - _756;
                        precise float _6842 = _6840 * _6840;
                        _6843 = mad(_6783, _6837, _1683);
                        precise float _6845 = _801 + _6843;
                        precise float _6848 = sqrt(mad(_6845, _6845, mad(_6841, _6841, _6842))) - _801;
                        precise float _6849 = _6848 - _780;
                        precise float _6850 = _6849 * _782;
                        _6854 = clamp(((_6849 == 0.0f) || _1709) ? 0.0f : _6850, 0.0f, 1.0f);
                        _6858 = (1.0f > _6854) ? (!(0.0f < _6854)) : true;
                        uint _7771;
                        uint _7772;
                        uint _7773;
                        if (_6858)
                        {
                            _7771 = 0u;
                            _7772 = 0u;
                            _7773 = 0u;
                        }
                        else
                        {
                            float _6864 = asfloat(march_k[20]);
                            float4 _6880 = heap_tex3d(min((asuint(asfloat(march_k[21]))), NULL_SLOT)).SampleLevel(samp2, float3(mad(_6864, _6839, 0.5f), mad(_6864, _6838, 0.5f), _6854), 0.0f);
                            float _6882 = _6880.x;
                            float _6883 = _6880.y;
                            float _6884 = _6880.z;
                            float _6885 = _6880.w;
                            uint _7732;
                            if ((0.0f < _6885) ? false : ((0.0f < _6884) ? false : ((0.0f < _6882) ? false : (!(0.0f < _6883)))))
                            {
                                _7732 = 0u;
                            }
                            else
                            {
                                uint _6896 = min((_118 + 1968u), 2147483584u) >> 2u;
                                float3 _6906 = asfloat(uint3(march_k[285], march_k[286], march_k[287]));
                                float _6910 = _152.x;
                                float _6911 = _152.y;
                                uint _6914 = min((_118 + 1984u), 2147483584u) >> 2u;
                                float3 _6924 = asfloat(uint3(march_k[288], march_k[289], march_k[290]));
                                uint _6942 = asuint(asfloat(march_k[25]));
                                float4 _6947 = heap_tex3d(min((_6942), NULL_SLOT)).SampleLevel(samp4, float3(mad(_6910, _6839, _6906.x), mad(_6910, _6838, _6906.y), mad(_6910, _6843, _6906.z)), 2.0f);
                                float4 _6951 = heap_tex3d(min((_6942), NULL_SLOT)).SampleLevel(samp4, float3(mad(_6911, _6839, _6924.x), mad(_6911, _6838, _6924.y), mad(_6911, _6843, _6924.z)), 2.0f);
                                precise float _6955 = 32.0f * _6854;
                                float _6958 = clamp((_6854 == 0.0f) ? 0.0f : _6955, 0.0f, 1.0f);
                                precise float _6959 = _6958 * _6882;
                                bool _6960 = _6958 == 0.0f;
                                float _6963 = (_6960 || (_6882 == 0.0f)) ? 0.0f : _6959;
                                precise float _6964 = _6958 * _6883;
                                float _6967 = (_6960 || (_6883 == 0.0f)) ? 0.0f : _6964;
                                precise float _6968 = _6958 * _6884;
                                float _6971 = (_6960 || (_6884 == 0.0f)) ? 0.0f : _6968;
                                precise float _6972 = _6958 * _6885;
                                float _6975 = (_6960 || (_6885 == 0.0f)) ? 0.0f : _6972;
                                float _6976 = mad(_6947.x, 2.0f, -1.0f);
                                float _6977 = mad(_6947.y, 2.0f, -1.0f);
                                float _6978 = mad(_6951.y, 2.0f, -1.0f);
                                float _6979 = mad(_6951.x, 2.0f, -1.0f);
                                uint _7165;
                                if ((0.0f < _6963) ? false : true)
                                {
                                    _7165 = 0u;
                                }
                                else
                                {
                                    uint _6984 = min((_118 + 2384u), 2147483584u) >> 2u;
                                    float4 _6997 = asfloat(uint4(march_k[291], march_k[292], march_k[293], march_k[294]));
                                    float _7000 = _6997.z;
                                    uint _7004 = min((_118 + 2976u), 2147483584u) >> 2u;
                                    float4 _7014 = asfloat(uint4(march_k[295], march_k[296], _787, march_k[297]));
                                    float _7015 = _7014.x;
                                    float _7016 = _7014.y;
                                    float _7017 = _7014.w;
                                    uint _7020 = min((_118 + 2992u), 2147483584u) >> 2u;
                                    float4 _7030 = asfloat(uint4(march_k[298], march_k[299], _787, march_k[300]));
                                    uint _7036 = min((_118 + 3008u), 2147483584u) >> 2u;
                                    float4 _7046 = asfloat(uint4(march_k[301], _787, march_k[302], march_k[303]));
                                    float _7047 = _7046.x;
                                    uint _7052 = min((_118 + 3024u), 2147483584u) >> 2u;
                                    float4 _7062 = asfloat(uint4(march_k[304], march_k[305], _787, march_k[306]));
                                    float _7063 = _7062.x;
                                    float _7064 = _7062.y;
                                    float _7065 = _7062.w;
                                    uint _7068 = min((_118 + 3040u), 2147483584u) >> 2u;
                                    float4 _7078 = asfloat(uint4(march_k[307], march_k[308], _787, march_k[309]));
                                    precise float _7082 = _7030.y - _7016;
                                    precise float _7084 = _7078.w - _7065;
                                    precise float _7086 = _7030.x - _7015;
                                    precise float _7088 = _7030.w - _7017;
                                    precise float _7090 = _7064 * _6979;
                                    float _7096 = clamp(mad(_6854, _7046.w, _7046.z), 0.0f, 1.0f);
                                    uint _7097 = (asuint(_7084));
                                    uint _7098 = (asuint(_7082));
                                    uint _7099 = (asuint(_7088));
                                    uint _7100 = (asuint(_7086));
                                    precise float _7101 = _7063 * _6976;
                                    float _7112 = mad(asfloat(_7099), _7096, _7017);
                                    precise float _7113 = _7047 * _6963;
                                    float _7118 = clamp(((_7047 == 0.0f) || (_6963 == 0.0f)) ? 0.0f : _7113, 0.0f, 1.0f);
                                    precise float _7123 = _7112 * _7118;
                                    float _7127 = ((_7112 == 0.0f) || (_7118 == 0.0f)) ? 0.0f : _7123;
                                    float _7128 = mad(mad(_7078.x, _6977, ((_7063 == 0.0f) || (_6976 == 0.0f)) ? 0.0f : _7101), mad(asfloat(_7100), _7096, _7015), mad(mad(_7078.y, _6978, ((_7064 == 0.0f) || (_6979 == 0.0f)) ? 0.0f : _7090), mad(asfloat(_7098), _7096, _7016), mad(asfloat(_7097), _6963, _7065)));
                                    precise float _7129 = _6997.w - _7000;
                                    precise float _7131 = _7127 * _7128;
                                    float _7135 = ((_7127 == 0.0f) || (_7128 == 0.0f)) ? 0.0f : _7131;
                                    uint _7137 = (asuint(_7129));
                                    float _7141 = ((asuint(_7135) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7135);
                                    precise float _7142 = (-0.0f) - _7141;
                                    precise float _7144 = _6790 * _7141;
                                    float _7148 = ((_6790 == 0.0f) || (_7141 == 0.0f)) ? 0.0f : _7144;
                                    float _7153 = mad(asfloat(_7137), clamp(mad(abs(mad(_7142, _6790, _6963)), _6997.y, _6997.x), 0.0f, 1.0f), _7000);
                                    precise float _7154 = _7153 * _7148;
                                    float _7158 = ((_7153 == 0.0f) || (_7148 == 0.0f)) ? 0.0f : _7154;
                                    _7165 = asuint(((asuint(_7158) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7158));
                                }
                                uint _7355;
                                if ((0.0f < _6967) ? false : true)
                                {
                                    _7355 = _7165;
                                }
                                else
                                {
                                    uint _7170 = min((_118 + 2384u), 2147483584u) >> 2u;
                                    float4 _7183 = asfloat(uint4(march_k[310], march_k[311], march_k[312], march_k[313]));
                                    float _7186 = _7183.z;
                                    uint _7190 = min((_118 + 3088u), 2147483584u) >> 2u;
                                    float4 _7200 = asfloat(uint4(march_k[314], march_k[315], _787, march_k[316]));
                                    float _7201 = _7200.x;
                                    float _7202 = _7200.y;
                                    float _7203 = _7200.w;
                                    uint _7206 = min((_118 + 3104u), 2147483584u) >> 2u;
                                    float4 _7216 = asfloat(uint4(march_k[317], march_k[318], _787, march_k[319]));
                                    uint _7222 = min((_118 + 3120u), 2147483584u) >> 2u;
                                    float4 _7232 = asfloat(uint4(march_k[320], _787, march_k[321], march_k[322]));
                                    float _7233 = _7232.x;
                                    uint _7238 = min((_118 + 3136u), 2147483584u) >> 2u;
                                    float4 _7248 = asfloat(uint4(march_k[323], march_k[324], _787, march_k[325]));
                                    float _7249 = _7248.x;
                                    float _7250 = _7248.y;
                                    float _7251 = _7248.w;
                                    uint _7254 = min((_118 + 3152u), 2147483584u) >> 2u;
                                    float4 _7264 = asfloat(uint4(march_k[326], march_k[327], _787, march_k[328]));
                                    precise float _7268 = _7216.y - _7202;
                                    precise float _7270 = _7264.w - _7251;
                                    precise float _7272 = _7216.x - _7201;
                                    precise float _7274 = _7216.w - _7203;
                                    precise float _7276 = _7250 * _6979;
                                    float _7282 = clamp(mad(_6854, _7232.w, _7232.z), 0.0f, 1.0f);
                                    uint _7283 = (asuint(_7270));
                                    uint _7284 = (asuint(_7268));
                                    uint _7285 = (asuint(_7274));
                                    uint _7286 = (asuint(_7272));
                                    precise float _7287 = _7249 * _6976;
                                    float _7298 = mad(asfloat(_7285), _7282, _7203);
                                    precise float _7299 = _7233 * _6967;
                                    float _7304 = clamp(((_7233 == 0.0f) || (_6967 == 0.0f)) ? 0.0f : _7299, 0.0f, 1.0f);
                                    precise float _7309 = _7298 * _7304;
                                    float _7313 = ((_7298 == 0.0f) || (_7304 == 0.0f)) ? 0.0f : _7309;
                                    float _7314 = mad(mad(_7264.x, _6977, ((_7249 == 0.0f) || (_6976 == 0.0f)) ? 0.0f : _7287), mad(asfloat(_7286), _7282, _7201), mad(mad(_7264.y, _6978, ((_7250 == 0.0f) || (_6979 == 0.0f)) ? 0.0f : _7276), mad(asfloat(_7284), _7282, _7202), mad(asfloat(_7283), _6967, _7251)));
                                    precise float _7315 = _7183.w - _7186;
                                    precise float _7317 = _7313 * _7314;
                                    float _7321 = ((_7313 == 0.0f) || (_7314 == 0.0f)) ? 0.0f : _7317;
                                    uint _7323 = (asuint(_7315));
                                    float _7327 = ((asuint(_7321) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7321);
                                    precise float _7328 = (-0.0f) - _7327;
                                    precise float _7330 = _6797 * _7327;
                                    float _7334 = ((_6797 == 0.0f) || (_7327 == 0.0f)) ? 0.0f : _7330;
                                    float _7339 = mad(asfloat(_7323), clamp(mad(abs(mad(_7328, _6797, _6967)), _7183.y, _7183.x), 0.0f, 1.0f), _7186);
                                    precise float _7340 = _7339 * _7334;
                                    float _7344 = ((_7339 == 0.0f) || (_7334 == 0.0f)) ? 0.0f : _7340;
                                    uint _7345 = asuint(_7344);
                                    _7355 = asuint((((_7165 | _7345) & 2147483647u) == 0u) ? asfloat(_7165 & _7345) : max(asfloat(_7165), _7344));
                                }
                                uint _7545;
                                if ((0.0f < _6971) ? false : true)
                                {
                                    _7545 = _7355;
                                }
                                else
                                {
                                    uint _7360 = min((_118 + 2384u), 2147483584u) >> 2u;
                                    float4 _7373 = asfloat(uint4(march_k[329], march_k[330], march_k[331], march_k[332]));
                                    float _7376 = _7373.z;
                                    uint _7380 = min((_118 + 3200u), 2147483584u) >> 2u;
                                    float4 _7390 = asfloat(uint4(march_k[333], march_k[334], _787, march_k[335]));
                                    float _7391 = _7390.x;
                                    float _7392 = _7390.y;
                                    float _7393 = _7390.w;
                                    uint _7396 = min((_118 + 3216u), 2147483584u) >> 2u;
                                    float4 _7406 = asfloat(uint4(march_k[336], march_k[337], _787, march_k[338]));
                                    uint _7412 = min((_118 + 3232u), 2147483584u) >> 2u;
                                    float4 _7422 = asfloat(uint4(march_k[339], _787, march_k[340], march_k[341]));
                                    float _7423 = _7422.x;
                                    uint _7428 = min((_118 + 3248u), 2147483584u) >> 2u;
                                    float4 _7438 = asfloat(uint4(march_k[342], march_k[343], _787, march_k[344]));
                                    float _7439 = _7438.x;
                                    float _7440 = _7438.y;
                                    float _7441 = _7438.w;
                                    uint _7444 = min((_118 + 3264u), 2147483584u) >> 2u;
                                    float4 _7454 = asfloat(uint4(march_k[345], march_k[346], _787, march_k[347]));
                                    precise float _7458 = _7406.y - _7392;
                                    precise float _7460 = _7454.w - _7441;
                                    precise float _7462 = _7406.x - _7391;
                                    precise float _7464 = _7406.w - _7393;
                                    precise float _7466 = _7440 * _6979;
                                    float _7472 = clamp(mad(_6854, _7422.w, _7422.z), 0.0f, 1.0f);
                                    uint _7473 = (asuint(_7460));
                                    uint _7474 = (asuint(_7458));
                                    uint _7475 = (asuint(_7464));
                                    uint _7476 = (asuint(_7462));
                                    precise float _7477 = _7439 * _6976;
                                    float _7488 = mad(asfloat(_7475), _7472, _7393);
                                    precise float _7489 = _7423 * _6971;
                                    float _7494 = clamp(((_7423 == 0.0f) || (_6971 == 0.0f)) ? 0.0f : _7489, 0.0f, 1.0f);
                                    precise float _7499 = _7488 * _7494;
                                    float _7503 = ((_7488 == 0.0f) || (_7494 == 0.0f)) ? 0.0f : _7499;
                                    float _7504 = mad(mad(_7454.x, _6977, ((_7439 == 0.0f) || (_6976 == 0.0f)) ? 0.0f : _7477), mad(asfloat(_7476), _7472, _7391), mad(mad(_7454.y, _6978, ((_7440 == 0.0f) || (_6979 == 0.0f)) ? 0.0f : _7466), mad(asfloat(_7474), _7472, _7392), mad(asfloat(_7473), _6971, _7441)));
                                    precise float _7505 = _7373.w - _7376;
                                    precise float _7507 = _7503 * _7504;
                                    float _7511 = ((_7503 == 0.0f) || (_7504 == 0.0f)) ? 0.0f : _7507;
                                    uint _7513 = (asuint(_7505));
                                    float _7517 = ((asuint(_7511) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7511);
                                    precise float _7518 = (-0.0f) - _7517;
                                    precise float _7520 = _6804 * _7517;
                                    float _7524 = ((_6804 == 0.0f) || (_7517 == 0.0f)) ? 0.0f : _7520;
                                    float _7529 = mad(asfloat(_7513), clamp(mad(abs(mad(_7518, _6804, _6971)), _7373.y, _7373.x), 0.0f, 1.0f), _7376);
                                    precise float _7530 = _7529 * _7524;
                                    float _7534 = ((_7529 == 0.0f) || (_7524 == 0.0f)) ? 0.0f : _7530;
                                    uint _7535 = asuint(_7534);
                                    _7545 = asuint((((_7355 | _7535) & 2147483647u) == 0u) ? asfloat(_7355 & _7535) : max(asfloat(_7355), _7534));
                                }
                                uint _10300;
                                if ((0.0f < _6975) ? false : true)
                                {
                                    _10300 = _7545;
                                }
                                else
                                {
                                    uint _7550 = min((_118 + 2384u), 2147483584u) >> 2u;
                                    float4 _7563 = asfloat(uint4(march_k[348], march_k[349], march_k[350], march_k[351]));
                                    float _7566 = _7563.z;
                                    uint _7570 = min((_118 + 3312u), 2147483584u) >> 2u;
                                    float4 _7580 = asfloat(uint4(march_k[352], march_k[353], _787, march_k[354]));
                                    float _7581 = _7580.x;
                                    float _7582 = _7580.y;
                                    float _7583 = _7580.w;
                                    uint _7586 = min((_118 + 3328u), 2147483584u) >> 2u;
                                    float4 _7596 = asfloat(uint4(march_k[355], march_k[356], _787, march_k[357]));
                                    uint _7602 = min((_118 + 3344u), 2147483584u) >> 2u;
                                    float4 _7612 = asfloat(uint4(march_k[358], _787, march_k[359], march_k[360]));
                                    float _7613 = _7612.x;
                                    uint _7618 = min((_118 + 3360u), 2147483584u) >> 2u;
                                    float4 _7628 = asfloat(uint4(march_k[361], march_k[362], _787, march_k[363]));
                                    float _7629 = _7628.x;
                                    float _7630 = _7628.y;
                                    float _7631 = _7628.w;
                                    uint _7634 = min((_118 + 3376u), 2147483584u) >> 2u;
                                    float4 _7644 = asfloat(uint4(march_k[364], march_k[365], _787, march_k[366]));
                                    precise float _7648 = _7563.w - _7566;
                                    precise float _7649 = _7596.y - _7582;
                                    precise float _7651 = _7644.w - _7631;
                                    precise float _7653 = _7596.x - _7581;
                                    precise float _7655 = _7596.w - _7583;
                                    precise float _7657 = _7630 * _6979;
                                    float _7663 = clamp(mad(_6854, _7612.w, _7612.z), 0.0f, 1.0f);
                                    uint _7664 = (asuint(_7649));
                                    uint _7665 = (asuint(_7651));
                                    uint _7666 = (asuint(_7655));
                                    uint _7667 = (asuint(_7653));
                                    precise float _7668 = _7629 * _6976;
                                    float _7680 = mad(asfloat(_7666), _7663, _7583);
                                    precise float _7681 = _7613 * _6975;
                                    float _7686 = clamp(((_7613 == 0.0f) || (_6975 == 0.0f)) ? 0.0f : _7681, 0.0f, 1.0f);
                                    precise float _7690 = _7680 * _7686;
                                    float _7694 = ((_7680 == 0.0f) || (_7686 == 0.0f)) ? 0.0f : _7690;
                                    float _7695 = mad(mad(_7644.x, _6977, ((_7629 == 0.0f) || (_6976 == 0.0f)) ? 0.0f : _7668), mad(asfloat(_7667), _7663, _7581), mad(mad(_7644.y, _6978, ((_7630 == 0.0f) || (_6979 == 0.0f)) ? 0.0f : _7657), mad(asfloat(_7664), _7663, _7582), mad(asfloat(_7665), _6975, _7631)));
                                    precise float _7696 = _7694 * _7695;
                                    float _7700 = ((_7694 == 0.0f) || (_7695 == 0.0f)) ? 0.0f : _7696;
                                    float _7705 = ((asuint(_7700) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7700);
                                    precise float _7706 = (-0.0f) - _7705;
                                    precise float _7708 = _6811 * _7705;
                                    float _7712 = ((_6811 == 0.0f) || (_7705 == 0.0f)) ? 0.0f : _7708;
                                    float _7716 = mad(_7648, clamp(mad(abs(mad(_7706, _6811, _6975)), _7563.y, _7563.x), 0.0f, 1.0f), _7566);
                                    precise float _7717 = _7716 * _7712;
                                    float _7721 = ((_7716 == 0.0f) || (_7712 == 0.0f)) ? 0.0f : _7717;
                                    uint _7722 = asuint(_7721);
                                    _10300 = asuint((((_7545 | _7722) & 2147483647u) == 0u) ? asfloat(_7545 & _7722) : max(asfloat(_7545), _7721));
                                }
                                _7732 = _10300;
                            }
                            float _7733 = asfloat(_7732);
                            float _7738 = clamp(((_7732 & 2147483647u) == 0u) ? _7733 : max(_7733, _7733), 0.0f, 1.0f);
                            uint _7741 = min((_118 + 944u), 2147483584u) >> 2u;
                            float3 _7751 = asfloat(uint3(march_k[367], march_k[368], march_k[369]));
                            float _7752 = _7751.x;
                            float _7753 = _7751.y;
                            float _7754 = _7751.z;
                            precise float _7755 = _7752 * _7738;
                            bool _7757 = _7738 == 0.0f;
                            precise float _7761 = _7753 * _7738;
                            precise float _7766 = _7754 * _7738;
                            _7771 = asuint(((_7754 == 0.0f) || _7757) ? 0.0f : _7766);
                            _7772 = asuint(((_7753 == 0.0f) || _7757) ? 0.0f : _7761);
                            _7773 = asuint(((_7752 == 0.0f) || _7757) ? 0.0f : _7755);
                        }
                        precise float _7775 = _6837 - asfloat(_6822);
                        precise float _7776 = (-1.44269502162933349609375f) * _7775;
                        float _7778 = (_7775 == 0.0f) ? 0.0f : _7776;
                        float _7779 = asfloat(_7773);
                        precise float _7780 = _7778 * _7779;
                        bool _7781 = _7778 == 0.0f;
                        float _7785 = asfloat(_7772);
                        precise float _7786 = _7778 * _7785;
                        float _7790 = asfloat(_7771);
                        precise float _7791 = _7778 * _7790;
                        float _7795 = exp2((_7781 || (_7779 == 0.0f)) ? 0.0f : _7780);
                        float _7796 = exp2((_7781 || (_7785 == 0.0f)) ? 0.0f : _7786);
                        float _7797 = exp2((_7781 || (_7790 == 0.0f)) ? 0.0f : _7791);
                        float _7798 = asfloat(_6820);
                        precise float _7799 = _7795 * _7798;
                        float _7803 = ((_7795 == 0.0f) || (_7798 == 0.0f)) ? 0.0f : _7799;
                        _6821 = asuint(_7803);
                        float _7804 = asfloat(_6818);
                        precise float _7805 = _7796 * _7804;
                        float _7809 = ((_7796 == 0.0f) || (_7804 == 0.0f)) ? 0.0f : _7805;
                        _6819 = asuint(_7809);
                        float _7811 = asfloat(_6816);
                        precise float _7812 = _7797 * _7811;
                        float _7816 = ((_7797 == 0.0f) || (_7811 == 0.0f)) ? 0.0f : _7812;
                        _6817 = asuint(_7816);
                        if ((0.0f == _7816) || ((0.0f == _7809) || (0.0f == _7803)))
                        {
                            _10217 = false;
                            _10219 = false;
                            break;
                        }
                        _6815 = _6814 + 1u;
                        if (int(_6815) >= int(_6765))
                        {
                            _10217 = true;
                            _10219 = false;
                            break;
                        }
                        else
                        {
                            uint _6813 = _6812 + 1u;
                            if (_6813 < 4096u)
                            {
                                _6812 = _6813;
                                _6814 = _6815;
                                _6816 = _6817;
                                _6818 = _6819;
                                _6820 = _6821;
                                _6822 = _6823;
                                continue;
                            }
                            else
                            {
                                _10217 = _10357;
                                _10219 = true;
                                break;
                            }
                        }
                    }
                    if (_10219)
                    {
                        _10211 = false;
                        _10227 = _787;
                        _10229 = _787;
                        _10231 = _787;
                        _10233 = _787;
                        _10235 = _787;
                        _10237 = _787;
                        _10239 = _787;
                        _10241 = _787;
                        _10243 = _787;
                        _10245 = _787;
                        _10247 = _787;
                        _10249 = _787;
                        _10251 = _787;
                        _10253 = _787;
                        _10255 = _787;
                        _10257 = _787;
                        _10259 = _787;
                        _10261 = _787;
                        _10263 = _787;
                        _10265 = _787;
                        _10267 = _787;
                        _10269 = _787;
                        _10271 = _787;
                        break;
                    }
                    uint _10297;
                    uint _10298;
                    uint _10299;
                    if (_10217)
                    {
                        _10297 = _6817;
                        _10298 = _6819;
                        _10299 = _6821;
                    }
                    else
                    {
                        _10297 = _6817;
                        _10298 = _6819;
                        _10299 = _6821;
                    }
                    _7823 = _10297;
                    _7824 = _10298;
                    _7825 = _10299;
                }
                else
                {
                    _7823 = 1065353216u;
                    _7824 = 1065353216u;
                    _7825 = 1065353216u;
                }
                precise float _7826 = (-0.100000001490116119384765625f) + _4379;
                precise float _7829 = (-0.00999999977648258209228515625f) + asfloat(_7825);
                precise float _7832 = (-0.00999999977648258209228515625f) + asfloat(_7824);
                precise float _7834 = (-0.00999999977648258209228515625f) + asfloat(_7823);
                precise float _7835 = _7826 + (((_4381 == 0.0f) || (_4389 == 0.0f)) ? 0.0f : _4390);
                precise float _7836 = 1.01010096073150634765625f * _7829;
                float _7840 = clamp((_7829 == 0.0f) ? 0.0f : _7836, 0.0f, 1.0f);
                precise float _7841 = (-0.0f) - _7829;
                precise float _7842 = _7841 * 1.01010096073150634765625f;
                precise float _7845 = ((_7841 == 0.0f) ? 0.0f : _7842) + 1.0f;
                precise float _7847 = 1.01010096073150634765625f * _7834;
                float _7850 = clamp((_7834 == 0.0f) ? 0.0f : _7847, 0.0f, 1.0f);
                precise float _7851 = (-0.0f) - _7834;
                precise float _7852 = _7851 * 1.01010096073150634765625f;
                precise float _7855 = ((_7851 == 0.0f) ? 0.0f : _7852) + 1.0f;
                precise float _7857 = 1.01010096073150634765625f * _7832;
                float _7860 = clamp((_7832 == 0.0f) ? 0.0f : _7857, 0.0f, 1.0f);
                precise float _7861 = (-0.0f) - _7832;
                precise float _7862 = _7861 * 1.01010096073150634765625f;
                precise float _7865 = ((_7861 == 0.0f) ? 0.0f : _7862) + 1.0f;
                precise float _7867 = 1.111111164093017578125f * _7835;
                float _7871 = clamp((_7835 == 0.0f) ? 0.0f : _7867, 0.0f, 1.0f);
                float _7881 = (((_3433 | _3432) & 2147483647u) == 0u) ? asfloat(_3433 & _3432) : max(asfloat(_3433), asfloat(_3432));
                uint _7883 = asuint(_7881);
                float _7889 = (((_7883 | _3431) & 2147483647u) == 0u) ? asfloat(_7883 & _3431) : max(_7881, asfloat(_3431));
                float _7890 = mad(0.5f, clamp(_7855, 0.0f, 1.0f), _7850);
                float _7891 = mad(0.5f, clamp(_7845, 0.0f, 1.0f), _7840);
                float _7892 = mad(0.5f, clamp(_7865, 0.0f, 1.0f), _7860);
                float _7893 = asfloat(_5906);
                precise float _7894 = _7871 * _7893;
                bool _7895 = _7871 == 0.0f;
                uint _7903 = min((_118 + 2080u), 2147483584u) >> 2u;
                float3 _7913 = asfloat(uint3(march_k[370], march_k[371], march_k[372]));
                uint _7920 = min((_118 + 2096u), 2147483584u) >> 2u;
                float3 _7930 = asfloat(uint3(march_k[373], march_k[374], march_k[375]));
                precise float _7934 = _7891 * _6691;
                precise float _7938 = _7892 * _6697;
                precise float _7942 = _7890 * _6702;
                float _7946 = asfloat(_5907);
                precise float _7948 = _7871 * _7946;
                float _7952 = asfloat(_5908);
                precise float _7953 = _7871 * _7952;
                float _7958 = abs(_6128.w);
                float _7959 = mad(_7958, mad(_7871, _7893, -1.0f), 1.0f);
                float _7960 = mad(_7958, mad(_7871, _7946, -1.0f), 1.0f);
                precise float _7961 = _6257 * _7840;
                bool _7963 = _7840 == 0.0f;
                float _7965 = ((_6257 == 0.0f) || _7963) ? 0.0f : _7961;
                precise float _7966 = _6253 * _7860;
                bool _7968 = _7860 == 0.0f;
                float _7970 = ((_6253 == 0.0f) || _7968) ? 0.0f : _7966;
                float _7971 = mad(_7958, mad(_7871, _7952, -1.0f), 1.0f);
                precise float _7972 = _7959 * _7840;
                precise float _7976 = (-0.0f) - _7959;
                precise float _7978 = _7960 * _7860;
                precise float _7982 = (-0.0f) - _7960;
                precise float _7984 = _6267 * _7850;
                bool _7986 = _7850 == 0.0f;
                float _7988 = ((_6267 == 0.0f) || _7986) ? 0.0f : _7984;
                precise float _7989 = _7971 * _7850;
                float _7996 = clamp(mad(_7889, _7913.x, _7930.x), 0.0f, 1.0f);
                precise float _7999 = (-0.0f) - _7971;
                float _8003 = clamp(mad(_7889, _7913.z, _7930.z), 0.0f, 1.0f);
                precise float _8004 = _7996 * _1574;
                float _8010 = asfloat(_6469);
                precise float _8011 = _8003 * _8010;
                bool _8012 = _8003 == 0.0f;
                float _8016 = mad(0.3183098733425140380859375f, clamp(mad(_7889, _7913.y, _7930.y), 0.0f, 1.0f), ((_7996 == 0.0f) || (_1574 == 0.0f)) ? 0.0f : _8004);
                precise float _8017 = _8016 + ((_6621 || (_6585 == 0.0f)) ? 0.0f : _6620);
                precise float _8018 = _8016 + ((_6621 || (_6588 == 0.0f)) ? 0.0f : _6636);
                precise float _8019 = _8016 + ((_6621 || (_6591 == 0.0f)) ? 0.0f : _6640);
                precise float _8020 = _7965 * _8017;
                precise float _8025 = _7970 * _8018;
                precise float _8030 = _7988 * _8019;
                float _8035 = asfloat(_6468);
                precise float _8036 = _8003 * _8035;
                float _8040 = asfloat(_6467);
                precise float _8041 = _8003 * _8040;
                _8054 = asuint(mad((_8012 || (_8040 == 0.0f)) ? 0.0f : _8041, mad(0.75f, mad(_7999, _7850, 1.0f), ((_7971 == 0.0f) || _7986) ? 0.0f : _7989), mad(((_7988 == 0.0f) || (_8019 == 0.0f)) ? 0.0f : _8030, (_7895 || (_7952 == 0.0f)) ? 0.0f : _7953, ((_7890 == 0.0f) || _6718) ? 0.0f : _7942)));
                _8055 = asuint(mad((_8012 || (_8035 == 0.0f)) ? 0.0f : _8036, mad(0.75f, mad(_7982, _7860, 1.0f), ((_7960 == 0.0f) || _7968) ? 0.0f : _7978), mad(((_7970 == 0.0f) || (_8018 == 0.0f)) ? 0.0f : _8025, (_7895 || (_7946 == 0.0f)) ? 0.0f : _7948, ((_7892 == 0.0f) || _6714) ? 0.0f : _7938)));
                _8056 = asuint(mad((_8012 || (_8010 == 0.0f)) ? 0.0f : _8011, mad(0.75f, mad(_7976, _7840, 1.0f), ((_7959 == 0.0f) || _7963) ? 0.0f : _7972), mad(((_7965 == 0.0f) || (_8017 == 0.0f)) ? 0.0f : _8020, (_7895 || (_7893 == 0.0f)) ? 0.0f : _7894, ((_7891 == 0.0f) || _6709) ? 0.0f : _7934)));
            }
            else
            {
                _8054 = 0u;
                _8055 = 0u;
                _8056 = 0u;
            }
            uint _8060 = min((_118 + 2176u), 2147483584u) >> 2u;
            float3 _8070 = asfloat(uint3(march_k[376], march_k[377], march_k[378]));
            uint _8087 = min((_118 + 2224u), 2147483584u) >> 2u;
            float4 _8100 = asfloat(uint4(march_k[379], march_k[380], march_k[381], march_k[382]));
            uint _8108 = min((_118 + 2240u), 2147483584u) >> 2u;
            float4 _8121 = asfloat(uint4(march_k[383], march_k[384], march_k[385], march_k[386]));
            float _8124 = _8121.z;
            precise float _8126 = 1.0f / asfloat(uint3(_787, _787, march_k[387])).z;
            uint _8132 = min((_118 + 2256u), 2147483584u) >> 2u;
            float4 _8145 = asfloat(uint4(march_k[388], march_k[389], march_k[390], march_k[391]));
            float _8148 = _8145.z;
            float _8149 = _8145.w;
            precise float _8150 = _1683 * _8126;
            precise float _8156 = 1.0f + log2((_5914 || (_8126 == 0.0f)) ? 0.0f : _8150);
            precise float _8157 = _6499.w + _8156;
            float4 _8177 = heap_tex2d(min((asuint(asfloat(march_k[392]))), NULL_SLOT)).SampleLevel(samp5, float2(mad(_8100.z, _1682, _8100.x), mad(_8100.w, _1681, _8100.y)), ((asuint(_8157) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _8157));
            uint _8185 = min((_118 + 2192u), 2147483584u) >> 2u;
            float4 _8196 = asfloat(uint4(_787, march_k[393], march_k[394], march_k[395]));
            float _8199 = _8196.w;
            precise float _8200 = _4157 * _4157;
            uint _8204 = min((_118 + 2880u), 2147483584u) >> 2u;
            float4 _8215 = asfloat(uint4(_787, march_k[396], march_k[397], march_k[398]));
            precise float _8220 = _8121.w - _8124;
            precise float _8224 = 1.0f - mad(_8196.z, _1683, _8196.y);
            float _8228 = log2(clamp(_8224, 0.0f, 1.0f));
            float _8229 = mad(_8220, clamp(mad(sqrt(mad(_4158, _4158, mad(_4156, _4156, _8200))), _8121.x, _8121.y), 0.0f, 1.0f), _8124);
            precise float _8230 = _8199 * _8228;
            float _8235 = exp2(((_8199 == 0.0f) || (_8228 == 0.0f)) ? 0.0f : _8230);
            float _8236 = mad(_8070.x, _8177.x, _8215.y);
            float _8237 = mad(_8070.y, _8177.y, _8215.z);
            float _8238 = mad(_8070.z, _8177.z, _8215.w);
            precise float _8239 = _8235 * _8236;
            bool _8240 = _8235 == 0.0f;
            float _8243 = (_8240 || (_8236 == 0.0f)) ? 0.0f : _8239;
            precise float _8244 = _8235 * _8237;
            float _8247 = (_8240 || (_8237 == 0.0f)) ? 0.0f : _8244;
            precise float _8248 = _8235 * _8238;
            float _8251 = (_8240 || (_8238 == 0.0f)) ? 0.0f : _8248;
            precise float _8252 = _8243 * _8229;
            bool _8254 = _8229 == 0.0f;
            float _8256 = ((_8243 == 0.0f) || _8254) ? 0.0f : _8252;
            precise float _8257 = _8247 * _8229;
            float _8260 = ((_8247 == 0.0f) || _8254) ? 0.0f : _8257;
            precise float _8261 = _8251 * _8229;
            float _8264 = ((_8251 == 0.0f) || _8254) ? 0.0f : _8261;
            uint _8285;
            if (_8148 == (-1.0f))
            {
                _8285 = 1065353216u;
            }
            else
            {
                precise float _8265 = _1681 - _8145.y;
                precise float _8266 = _1682 - _8145.x;
                precise float _8267 = 1.0f - _8149;
                precise float _8268 = _8265 * _8265;
                precise float _8271 = 1.0f / _8267;
                precise float _8272 = (-0.0f) - _8149;
                float _8273 = mad(_8148, sqrt(mad(_8266, _8266, _8268)), _8272);
                precise float _8274 = _8273 * _8271;
                float _8279 = clamp(((_8273 == 0.0f) || (_8271 == 0.0f)) ? 0.0f : _8274, 0.0f, 1.0f);
                precise float _8280 = (-2.0f) * _8279;
                precise float _8281 = _8280 + 3.0f;
                precise float _8282 = _8279 * _8279;
                _8285 = asuint(mad(_8282, _8281, 9.9999997473787516355514526367188e-05f));
            }
            precise float _8286 = (-0.25f) + _4395;
            float _8288 = asfloat(_8285);
            precise float _8289 = _8260 * _8288;
            bool _8291 = _8288 == 0.0f;
            float _8293 = ((_8260 == 0.0f) || _8291) ? 0.0f : _8289;
            precise float _8295 = _8256 * _8288;
            float _8298 = ((_8256 == 0.0f) || _8291) ? 0.0f : _8295;
            precise float _8299 = _8264 * _8288;
            float _8302 = ((_8264 == 0.0f) || _8291) ? 0.0f : _8299;
            precise float _8303 = _2157 * _6246;
            float _8306 = ((_2157 == 0.0f) || _6598) ? 0.0f : _8303;
            precise float _8307 = 1.33333337306976318359375f * _8286;
            float _8311 = clamp((_8286 == 0.0f) ? 0.0f : _8307, 0.0f, 1.0f);
            float _8312 = asfloat(_4374 ? _3847 : 1065353216u);
            precise float _8314 = _8293 * _6391;
            precise float _8318 = _2153 * _6248;
            float _8321 = ((_2153 == 0.0f) || _6593) ? 0.0f : _8318;
            precise float _8322 = _2133 * _6245;
            float _8325 = ((_2133 == 0.0f) || _6609) ? 0.0f : _8322;
            precise float _8328 = _8298 * _6391;
            precise float _8332 = _8302 * _6391;
            precise float _8337 = _8306 * _8311;
            bool _8339 = _8311 == 0.0f;
            float _8341 = ((_8306 == 0.0f) || _8339) ? 0.0f : _8337;
            float _8343 = asfloat(_8055);
            float _8344 = asfloat(_3432);
            precise float _8345 = _8343 * _8344;
            precise float _8350 = _6402 + ((_6709 || _6710) ? 0.0f : _6708);
            uint _8351 = 1224u + _266;
            float _8359 = asfloat(march_k[399]);
            precise float _8361 = _6407 + ((_6714 || _6710) ? 0.0f : _6713);
            precise float _8362 = _6412 + ((_6718 || _6710) ? 0.0f : _6717);
            float _8363 = asfloat(_8056);
            float _8364 = asfloat(_3433);
            precise float _8365 = _8363 * _8364;
            precise float _8371 = _8321 * _8311;
            float _8374 = ((_8321 == 0.0f) || _8339) ? 0.0f : _8371;
            float _8376 = asfloat(_8054);
            float _8377 = asfloat(_3431);
            precise float _8378 = _8376 * _8377;
            precise float _8384 = _8325 * _8311;
            float _8387 = ((_8325 == 0.0f) || _8339) ? 0.0f : _8384;
            precise float _8389 = _8364 + _2103;
            precise float _8390 = _8344 + _2108;
            precise float _8391 = _8377 + _2113;
            precise float _8398 = _8389 + _6470;
            uint _8399 = asuint(_8398);
            precise float _8400 = _8390 + _6471;
            uint _8401 = asuint(_8400);
            float _8402 = min(_8341, 0.0f);
            bool _8410 = (asuint(_8359) & 2147483647u) > 2139095040u;
            float _8412 = (((asuint(_8341) & 2147483647u) > 2139095040u) || _8410) ? min(_8402, _8359) : max(_8402, min(max(_8341, 0.0f), _8359));
            float _8413 = min(_8374, 0.0f);
            float _8421 = (((asuint(_8374) & 2147483647u) > 2139095040u) || _8410) ? min(_8413, _8359) : max(_8413, min(max(_8374, 0.0f), _8359));
            float _8422 = min(_8387, 0.0f);
            float _8430 = (((asuint(_8387) & 2147483647u) > 2139095040u) || _8410) ? min(_8422, _8359) : max(_8422, min(max(_8387, 0.0f), _8359));
            precise float _8433 = _8412 * _6391;
            precise float _8437 = _1671 + _1650;
            _1600 = asuint(_8437);
            precise float _8438 = _8421 * _6391;
            precise float _8443 = _8430 * _6391;
            precise float _8447 = _8391 + _6472;
            uint _8448 = asuint(_8447);
            float _8449 = asfloat(_1188);
            float _8452 = mad(((_8421 == 0.0f) || _6394) ? 0.0f : _8438, _8312, mad(mad(mad(_8312, _8298, ((_6631 == 0.0f) || (_6625 == 0.0f)) ? 0.0f : _6649), _6391, _8350), _6470, mad(mad(((_8298 == 0.0f) || _6394) ? 0.0f : _8328, _8312, (_6414 || (_6402 == 0.0f)) ? 0.0f : _6413), _2103, ((_8363 == 0.0f) || (_8364 == 0.0f)) ? 0.0f : _8365)));
            float _8453 = mad(((_8412 == 0.0f) || _6394) ? 0.0f : _8433, _8312, mad(mad(mad(_8312, _8293, ((_6635 == 0.0f) || (_6626 == 0.0f)) ? 0.0f : _6654), _6391, _8361), _6471, mad(mad(((_8293 == 0.0f) || _6394) ? 0.0f : _8314, _8312, (_6414 || (_6407 == 0.0f)) ? 0.0f : _6418), _2108, ((_8343 == 0.0f) || (_8344 == 0.0f)) ? 0.0f : _8345)));
            float _8454 = mad(((_8430 == 0.0f) || _6394) ? 0.0f : _8443, _8312, mad(mad(mad(_8312, _8302, ((_6686 == 0.0f) || (_6644 == 0.0f)) ? 0.0f : _6703), _6391, _8362), _6472, mad(mad(((_8302 == 0.0f) || _6394) ? 0.0f : _8332, _8312, (_6414 || (_6412 == 0.0f)) ? 0.0f : _6422), _2113, ((_8376 == 0.0f) || (_8377 == 0.0f)) ? 0.0f : _8378)));
            float _8461 = (((_8399 | _8401) & 2147483647u) == 0u) ? asfloat(_8399 & _8401) : max(_8398, _8400);
            uint _8463 = asuint(_8461);
            float _8469 = (((_8463 | _8448) & 2147483647u) == 0u) ? asfloat(_8463 & _8448) : max(_8461, _8447);
            uint _8470 = asuint(_8469);
            float _8471 = asfloat(_4152);
            float _8480 = (((897988541u | _4152) & 2147483647u) == 0u) ? asfloat(897988541u & _4152) : max(9.9999999747524270787835121154785e-07f, _8471);
            float _8481 = asfloat(_4151);
            float _8488 = (((897988541u | _4151) & 2147483647u) == 0u) ? asfloat(897988541u & _4151) : max(9.9999999747524270787835121154785e-07f, _8481);
            float _8489 = asfloat(_4153);
            float _8496 = (((897988541u | _4153) & 2147483647u) == 0u) ? asfloat(897988541u & _4153) : max(9.9999999747524270787835121154785e-07f, _8489);
            if ((_8449 < _8437) ? (!(_1650 < _8449)) : true)
            {
                _1618 = _1617;
                _1620 = _1619;
                _1622 = _1621;
                _1632 = _1631;
                _1636 = _1635;
                _1638 = _1637;
                _1640 = _1639;
            }
            else
            {
                precise float _8499 = _8449 - _1650;
                precise float _8500 = 1.0f / _8480;
                precise float _8501 = (-1.44269502162933349609375f) * _8499;
                float _8503 = (_8499 == 0.0f) ? 0.0f : _8501;
                precise float _8504 = 1.0f / _8488;
                precise float _8505 = _8503 * _8471;
                bool _8506 = _8503 == 0.0f;
                precise float _8510 = _8503 * _8481;
                precise float _8514 = _8503 * _8489;
                precise float _8518 = 1.0f / _8496;
                float _8519 = exp2((_8506 || (_8471 == 0.0f)) ? 0.0f : _8505);
                float _8520 = exp2((_8506 || (_8481 == 0.0f)) ? 0.0f : _8510);
                float _8521 = exp2((_8506 || (_8489 == 0.0f)) ? 0.0f : _8514);
                precise float _8522 = 1.0f - _8519;
                precise float _8523 = 1.0f - _8520;
                precise float _8524 = _8522 * _8452;
                float _8528 = ((_8522 == 0.0f) || (_8452 == 0.0f)) ? 0.0f : _8524;
                float _8529 = asfloat(_1623);
                precise float _8530 = _8519 * _8529;
                precise float _8536 = 1.0f - _8521;
                precise float _8537 = _8523 * _8453;
                float _8541 = ((_8523 == 0.0f) || (_8453 == 0.0f)) ? 0.0f : _8537;
                precise float _8542 = _8528 * _8500;
                precise float _8547 = _8536 * _8454;
                float _8551 = ((_8536 == 0.0f) || (_8454 == 0.0f)) ? 0.0f : _8547;
                precise float _8552 = _8541 * _8504;
                float _8557 = asfloat(_1628);
                precise float _8558 = _8521 * _8557;
                precise float _8567 = _8551 * _8518;
                float _8572 = asfloat(_1626);
                precise float _8573 = _8520 * _8572;
                _1618 = 1u;
                _1620 = asuint(mad(((_8551 == 0.0f) || (_8518 == 0.0f)) ? 0.0f : _8567, _8557, asfloat(_1597)));
                _1622 = asuint(mad(((_8541 == 0.0f) || (_8504 == 0.0f)) ? 0.0f : _8552, _8572, asfloat(_1595)));
                _1632 = asuint(mad(((_8528 == 0.0f) || (_8500 == 0.0f)) ? 0.0f : _8542, _8529, asfloat(_1593)));
                _1636 = asuint(((_8521 == 0.0f) || (_8557 == 0.0f)) ? 0.0f : _8558);
                _1638 = asuint(((_8519 == 0.0f) || (_8529 == 0.0f)) ? 0.0f : _8530);
                _1640 = asuint(((_8520 == 0.0f) || (_8572 == 0.0f)) ? 0.0f : _8573);
            }
            precise float _8585 = (-1.44269502162933349609375f) * _1671;
            float _8587 = (_1671 == 0.0f) ? 0.0f : _8585;
            float _8588 = asfloat(_3428);
            precise float _8589 = 1.0f / _8588;
            bool _8590 = 0.0f < _8588;
            float _8591 = asfloat(_1615);
            precise float _8592 = _1650 - _8591;
            precise float _8594 = 1.0f + asfloat(_1648);
            _1649 = asuint(_8594);
            precise float _8595 = _8587 * _8471;
            bool _8596 = _8587 == 0.0f;
            precise float _8600 = _8587 * _8489;
            precise float _8604 = _8587 * _8481;
            precise float _8608 = 1.0f / _8480;
            float _8609 = asfloat(_3430);
            precise float _8610 = _8609 * _8589;
            bool _8612 = _8589 == 0.0f;
            float _8616 = asfloat(_3427);
            precise float _8617 = _8616 * _8589;
            float _8622 = exp2((_8596 || (_8471 == 0.0f)) ? 0.0f : _8595);
            float _8623 = exp2((_8596 || (_8481 == 0.0f)) ? 0.0f : _8604);
            float _8624 = exp2((_8596 || (_8489 == 0.0f)) ? 0.0f : _8600);
            precise float _8625 = 1.0f - _8622;
            precise float _8626 = 1.0f / _8496;
            precise float _8627 = _8625 * _8452;
            float _8631 = ((_8625 == 0.0f) || (_8452 == 0.0f)) ? 0.0f : _8627;
            precise float _8632 = 1.0f - _8623;
            float _8633 = asfloat(_3429);
            precise float _8634 = _8633 * _8589;
            precise float _8639 = 1.0f - _8624;
            precise float _8640 = 1.0f / _8488;
            precise float _8641 = _8632 * _8453;
            float _8645 = ((_8632 == 0.0f) || (_8453 == 0.0f)) ? 0.0f : _8641;
            precise float _8646 = _8631 * _8608;
            float _8650 = ((_8631 == 0.0f) || (_8608 == 0.0f)) ? 0.0f : _8646;
            uint _8651 = asuint(_8650);
            precise float _8652 = _8639 * _8454;
            float _8656 = ((_8639 == 0.0f) || (_8454 == 0.0f)) ? 0.0f : _8652;
            precise float _8657 = 1.0f / _1205;
            float _8658 = asfloat(_1623);
            float _8660 = mad(_8650, _8658, asfloat(_1593));
            _1594 = asuint(_8660);
            precise float _8661 = _8622 * _8658;
            float _8665 = ((_8622 == 0.0f) || (_8658 == 0.0f)) ? 0.0f : _8661;
            _1625 = asuint(_8665);
            precise float _8666 = _8656 * _8626;
            float _8670 = ((_8656 == 0.0f) || (_8626 == 0.0f)) ? 0.0f : _8666;
            uint _8671 = asuint(_8670);
            precise float _8672 = _8645 * _8640;
            float _8676 = ((_8645 == 0.0f) || (_8640 == 0.0f)) ? 0.0f : _8672;
            uint _8677 = asuint(_8676);
            float _8680 = asfloat(_1628);
            float _8682 = mad(_8670, _8680, asfloat(_1597));
            _1598 = asuint(_8682);
            float _8689 = (((_8651 | _8677) & 2147483647u) == 0u) ? asfloat(_8651 & _8677) : max(_8650, _8676);
            uint _8691 = asuint(_8689);
            float _8697 = (((_8691 | _8671) & 2147483647u) == 0u) ? asfloat(_8691 & _8671) : max(_8689, _8670);
            uint _8698 = asuint(_8697);
            float _8699 = asfloat(_1626);
            float _8701 = mad(_8676, _8699, asfloat(_1595));
            _1596 = asuint(_8701);
            precise float _8702 = _8665 * _8665;
            precise float _8703 = _8624 * _8680;
            float _8707 = ((_8624 == 0.0f) || (_8680 == 0.0f)) ? 0.0f : _8703;
            _1629 = asuint(_8707);
            float _8717 = (((730643660u | _8698) & 2147483647u) == 0u) ? asfloat(730643660u & _8698) : max(9.9999999600419720025001879548654e-13f, _8697);
            precise float _8718 = _8437 * _8657;
            bool _8719 = _8437 == 0.0f;
            float _8723 = clamp((_8719 || (_8657 == 0.0f)) ? 0.0f : _8718, 0.0f, 1.0f);
            precise float _8724 = _8702 * _8702;
            precise float _8725 = _8623 * _8699;
            float _8729 = ((_8623 == 0.0f) || (_8699 == 0.0f)) ? 0.0f : _8725;
            _1627 = asuint(_8729);
            _1606 = asuint(mad(_8717, _1650, asfloat(_1605)));
            precise float _8733 = _8717 + asfloat(_1603);
            _1604 = asuint(_8733);
            _1612 = asuint(mad(asfloat(_8590 ? asuint(((_8609 == 0.0f) || _8612) ? 0.0f : _8610) : 0u), _8717, asfloat(_1611)));
            _1610 = asuint(mad(asfloat(_8590 ? asuint(((_8633 == 0.0f) || _8612) ? 0.0f : _8634) : 0u), _8717, asfloat(_1609)));
            _1608 = asuint(mad(asfloat(_8590 ? asuint(((_8616 == 0.0f) || _8612) ? 0.0f : _8617) : 0u), _8717, asfloat(_1607)));
            _1616 = asuint(mad(_8724, _8592, _8591));
            precise float _8745 = _8717 + asfloat(_1613);
            _1614 = asuint(_8745);
            uint _8985;
            if (1.0f > _8723)
            {
                precise float _8747 = _1291 + (-1.0f);
                uint _8751 = min((_118 + 2464u), 2147483584u) >> 2u;
                float4 _8764 = asfloat(uint4(march_k[400], march_k[401], march_k[402], march_k[403]));
                float _8765 = _8764.x;
                float _8766 = _8764.y;
                float _8768 = _8764.w;
                uint _8772 = min((_118 + 2480u), 2147483584u) >> 2u;
                float4 _8785 = asfloat(uint4(march_k[404], march_k[405], march_k[406], march_k[407]));
                float _8792 = _8785.w;
                float3 _8801 = asfloat(uint3(_787, _787, march_k[408]));
                float _8802 = _8801.z;
                float _8811 = float(asuint(_8785.y));
                float _8812 = float(asuint(_8785.x));
                float _8813 = float(asuint(_8785.z));
                float _8814 = log2(mad(_8764.z, _8437, 1.0f));
                precise float _8815 = (-1.0f) + _8811;
                precise float _8817 = _8811 * _491;
                precise float _8821 = (-1.0f) + _8812;
                precise float _8823 = _8812 * _508;
                precise float _8827 = (-1.0f) + _8813;
                float _8829 = floor(((_8811 == 0.0f) || _1118) ? 0.0f : _8817);
                float _8831 = floor(((_8812 == 0.0f) || _1113) ? 0.0f : _8823);
                precise float _8833 = _8768 * _8814;
                float _8837 = ((_8768 == 0.0f) || (_8814 == 0.0f)) ? 0.0f : _8833;
                uint _8839 = asuint(_8815) | asuint(_8829);
                precise float _8844 = _1290 + (-1.0f);
                uint _8846 = asuint(_8821) | asuint(_8831);
                precise float _8851 = _8813 * _8837;
                float _8875 = floor(((_8813 == 0.0f) || (_8837 == 0.0f)) ? 0.0f : _8851);
                float _8877 = asfloat(_1641);
                precise float _8878 = 1.0f - _8877;
                uint _8882 = asuint(_8827) | asuint(_8875);
                float _8893 = (((_1625 | _1627) & 2147483647u) == 0u) ? asfloat(_1625 & _1627) : max(_8665, _8729);
                uint _8895 = asuint(_8893);
                uint _8902 = uint(int(((_8882 & 2147483647u) == 0u) ? asfloat(_8882) : min(_8827, _8875)));
                precise float _8903 = 1.0f - ((((_8895 | _1629) & 2147483647u) == 0u) ? asfloat(_8895 & _1629) : max(_8893, _8707));
                float _8919 = float(int(_8902));
                precise float _8920 = _8765 * _8437;
                precise float _8924 = _8802 * _8919;
                float _8928 = ((_8802 == 0.0f) || (_8919 == 0.0f)) ? 0.0f : _8924;
                precise float _8930 = _8792 * _8928;
                precise float _8936 = (-1.0f) + exp2(((_8765 == 0.0f) || _8719) ? 0.0f : _8920);
                precise float _8937 = _8766 * _8936;
                precise float _8943 = (-1.0f) + exp2(((_8792 == 0.0f) || (_8928 == 0.0f)) ? 0.0f : _8930);
                float _8944 = mad(clamp(((_8766 == 0.0f) || (_8936 == 0.0f)) ? 0.0f : _8937, 0.0f, 1.0f), mad(mad(_8723, _8844, 1.0f), _1289, -0.100000001490116119384765625f), 0.100000001490116119384765625f);
                precise float _8946 = (-0.0f) - asfloat(march_k[409]);
                float _8947 = mad(_8943, _8946, _8437);
                precise float _8953 = (-0.0f) - clamp(_8878, 0.0f, 1.0f);
                float _8955 = clamp(mad(_8953, _8723, heap_tex3d(min((asuint(asfloat(march_k[410]))), NULL_SLOT)).SampleLevel(samp0, float3(_508, _491, _8837), 0.0f).x), 0.0f, 1.0f);
                float _8956 = mad(0.100000001490116119384765625f, _8903, 1.0f);
                float _8957 = mad(_8747, _8955, 1.0f);
                precise float _8958 = _8877 - _8955;
                precise float _8965 = heap_tex3d(min((asuint(asfloat(march_k[411]))), NULL_SLOT)).Load(int4(uint3(uint(int(((_8846 & 2147483647u) == 0u) ? asfloat(_8846) : min(_8821, _8831))), uint(int(((_8839 & 2147483647u) == 0u) ? asfloat(_8839) : min(_8815, _8829))), _8902), 0u)).x - (((asuint(_8947) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _8947));
                precise float _8966 = _8957 * _8944;
                float _8970 = ((_8957 == 0.0f) || (_8944 == 0.0f)) ? 0.0f : _8966;
                precise float _8972 = _8956 * _8965;
                float _8976 = ((_8956 == 0.0f) || (_8965 == 0.0f)) ? 0.0f : _8972;
                uint _8979 = asuint(_8970) | asuint(_8976);
                _1642 = asuint(((asuint(_8958) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _8958));
                _8985 = asuint(((_8979 & 2147483647u) == 0u) ? asfloat(_8979) : min(_8970, _8976));
            }
            else
            {
                _1642 = _1641;
                _8985 = _1672;
            }
            _1645 = asuint((((1036831949u | _8985) & 2147483647u) == 0u) ? asfloat(1036831949u & _8985) : max(0.100000001490116119384765625f, asfloat(_8985)));
            if (_578)
            {
                precise float _8994 = 68.0f * _738;
                float _8997 = (_738 == 0.0f) ? 0.0f : _8994;
                uint _8998 = 576u + _729;
                precise float _9007 = 1.0f / asfloat(march_k[412]);
                float _9008 = asfloat(_1630);
                precise float _9009 = _9008 * _9007;
                bool _9011 = _9007 == 0.0f;
                precise float _9015 = _8437 * _9007;
                float _9021 = log2(mad(clamp(((_9008 == 0.0f) || _9011) ? 0.0f : _9009, 0.0f, 1.0f), _747, 1.0f));
                float _9022 = log2(mad(clamp((_8719 || _9011) ? 0.0f : _9015, 0.0f, 1.0f), _747, 1.0f));
                precise float _9023 = _8997 * _9021;
                bool _9024 = _8997 == 0.0f;
                precise float _9028 = _8997 * _9022;
                uint _9032 = uint(int((_9024 || (_9021 == 0.0f)) ? 0.0f : _9023));
                uint _9033 = uint(int((_9024 || (_9022 == 0.0f)) ? 0.0f : _9028));
                if (int(_9032) < int(_9033))
                {
                    bool _10221;
                    uint _9035 = 0u;
                    uint _9037 = _9032;
                    uint _9038;
                    bool _9067;
                    for (;;)
                    {
                        heap_rwtex3d(min((asuint(asfloat(march_k[413]))), NULL_SLOT))[uint3(_408, _409, _9037)] = float4(_8660, _8701, _8682, 0.0f);
                        heap_rwtex3d(min((asuint(asfloat(march_k[414]))), NULL_SLOT))[uint3(_408, _409, _9037)] = float4(_8665, _8729, _8707, 1.0f);
                        _9038 = 1u + _9037;
                        _9067 = _9038 == _9033;
                        if (_9067)
                        {
                            _10221 = false;
                            break;
                        }
                        else
                        {
                            uint _9036 = _9035 + 1u;
                            if (_9036 < 4096u)
                            {
                                _9035 = _9036;
                                _9037 = _9038;
                                continue;
                            }
                            else
                            {
                                _10221 = true;
                                break;
                            }
                        }
                    }
                    if (_10221)
                    {
                        _10211 = false;
                        _10227 = _1594;
                        _10229 = _1596;
                        _10231 = _1598;
                        _10233 = _1600;
                        _10235 = _787;
                        _10237 = _1604;
                        _10239 = _1606;
                        _10241 = _1608;
                        _10243 = _1610;
                        _10245 = _1612;
                        _10247 = _1614;
                        _10249 = _1616;
                        _10251 = _1618;
                        _10253 = _1620;
                        _10255 = _1622;
                        _10257 = _1625;
                        _10259 = _1627;
                        _10261 = _1629;
                        _10263 = _1632;
                        _10265 = _1636;
                        _10267 = _1638;
                        _10269 = _1640;
                        _10271 = _1649;
                        break;
                    }
                }
            }
            _1592 = _1591 + 1u;
            float _9082 = asfloat(_1634);
            _1602 = (_8437 > _1155) ? _1601 : asuint((((_1601 | _8470) & 2147483647u) == 0u) ? asfloat(_1601 & _8470) : max(asfloat(_1601), _8469));
            if ((int(_1592) > int(9999u)) ? false : (((0.0f < _9082) || (0.0f > _9082)) ? false : ((_8437 > _1091) ? false : ((_1204 >= _8707) ? ((_1204 >= _8729) ? (!(_1204 >= _8665)) : true) : true))))
            {
                uint _1590 = _1589 + 1u;
                if (_1590 < 4096u)
                {
                    _1589 = _1590;
                    _1591 = _1592;
                    _1593 = _1594;
                    _1595 = _1596;
                    _1597 = _1598;
                    _1599 = _1600;
                    _1601 = _1602;
                    _1603 = _1604;
                    _1605 = _1606;
                    _1607 = _1608;
                    _1609 = _1610;
                    _1611 = _1612;
                    _1613 = _1614;
                    _1615 = _1616;
                    _1617 = _1618;
                    _1619 = _1620;
                    _1621 = _1622;
                    _1623 = _1625;
                    _1626 = _1627;
                    _1628 = _1629;
                    _1630 = _1600;
                    _1631 = _1632;
                    _1633 = _1634;
                    _1635 = _1636;
                    _1637 = _1638;
                    _1639 = _1640;
                    _1641 = _1642;
                    _1643 = _1645;
                    _1646 = _1647;
                    _1648 = _1649;
                    continue;
                }
                else
                {
                    _10211 = false;
                    _10227 = _1594;
                    _10229 = _1596;
                    _10231 = _1598;
                    _10233 = _1600;
                    _10235 = _1602;
                    _10237 = _1604;
                    _10239 = _1606;
                    _10241 = _1608;
                    _10243 = _1610;
                    _10245 = _1612;
                    _10247 = _1614;
                    _10249 = _1616;
                    _10251 = _1618;
                    _10253 = _1620;
                    _10255 = _1622;
                    _10257 = _1625;
                    _10259 = _1627;
                    _10261 = _1629;
                    _10263 = _1632;
                    _10265 = _1636;
                    _10267 = _1638;
                    _10269 = _1640;
                    _10271 = _1649;
                    break;
                }
            }
            else
            {
                _10211 = true;
                _10227 = _1594;
                _10229 = _1596;
                _10231 = _1598;
                _10233 = _1600;
                _10235 = _1602;
                _10237 = _1604;
                _10239 = _1606;
                _10241 = _1608;
                _10243 = _1610;
                _10245 = _1612;
                _10247 = _1614;
                _10249 = _1616;
                _10251 = _1618;
                _10253 = _1620;
                _10255 = _1622;
                _10257 = _1625;
                _10259 = _1627;
                _10261 = _1629;
                _10263 = _1632;
                _10265 = _1636;
                _10267 = _1638;
                _10269 = _1640;
                _10271 = _1649;
                break;
            }
        }
        uint _10272;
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
        bool _10356;
        if (_10211)
        {
            _10272 = _10227;
            _10273 = _10229;
            _10274 = _10231;
            _10275 = _10235;
            _10276 = _10237;
            _10277 = _10239;
            _10278 = _10241;
            _10279 = _10243;
            _10280 = _10245;
            _10281 = _10247;
            _10282 = _10249;
            _10283 = _10251;
            _10284 = _10253;
            _10285 = _10255;
            _10286 = _10257;
            _10287 = _10259;
            _10288 = _10261;
            _10289 = _10263;
            _10290 = _1634;
            _10291 = _10265;
            _10292 = _10267;
            _10293 = _10269;
            _10294 = _10233;
            _10295 = _10271;
            _10296 = _10233;
            _10356 = true;
        }
        else
        {
            _10272 = _787;
            _10273 = _787;
            _10274 = _787;
            _10275 = _787;
            _10276 = _787;
            _10277 = _787;
            _10278 = _787;
            _10279 = _787;
            _10280 = _787;
            _10281 = _787;
            _10282 = _787;
            _10283 = _787;
            _10284 = _787;
            _10285 = _787;
            _10286 = _787;
            _10287 = _787;
            _10288 = _787;
            _10289 = _787;
            _10290 = _787;
            _10291 = _787;
            _10292 = _787;
            _10293 = _787;
            _10294 = _787;
            _10295 = _787;
            _10296 = _787;
            _10356 = false;
        }
        _9096 = _10272;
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
        _10209 = _10356;
    }
    if (_10209)
    {
        bool _10223;
        if (_578)
        {
            uint _9121 = 576u + _729;
            precise float _9129 = 1.0f / asfloat(heap_bab(min((_717), NULL_SLOT)).Load<uint>((min(((_9121 < _729) ? 576u : _9121), 2147483584u) >> 2u) * 4 + 0));
            float _9130 = asfloat(_9120);
            precise float _9131 = _9130 * _9129;
            bool _9133 = _9129 == 0.0f;
            precise float _9138 = 68.0f * _738;
            float _9140 = (_738 == 0.0f) ? 0.0f : _9138;
            float _9141 = log2(mad(clamp(((_9130 == 0.0f) || _9133) ? 0.0f : _9131, 0.0f, 1.0f), _747, 1.0f));
            precise float _9142 = _9140 * _9141;
            bool _9143 = _9140 == 0.0f;
            uint _9147 = uint(int((_9143 || (_9141 == 0.0f)) ? 0.0f : _9142));
            bool _10359;
            if (int(68u) > int(_9147))
            {
                precise float _9149 = _1091 * _9129;
                float _9155 = log2(mad(clamp(((_1091 == 0.0f) || _9133) ? 0.0f : _9149, 0.0f, 1.0f), _747, 1.0f));
                precise float _9156 = _9140 * _9155;
                uint _9160 = uint(int((_9143 || (_9155 == 0.0f)) ? 0.0f : _9156));
                bool _10225;
                uint _9161 = 0u;
                uint _9163 = _9147;
                uint _9164;
                bool _9200;
                for (;;)
                {
                    heap_rwtex3d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 384u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint3(_408, _409, _9163)] = float4(asfloat(_9096), asfloat(_9097), asfloat(_9098), 0.0f);
                    heap_rwtex3d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 352u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint3(_408, _409, _9163)] = float4(asfloat(_9110), asfloat(_9111), asfloat(_9112), asfloat((int(_9163) > int(_9160)) ? 0u : 1065353216u));
                    _9164 = 1u + _9163;
                    _9200 = 68u == _9164;
                    if (_9200)
                    {
                        _10225 = true;
                        break;
                    }
                    else
                    {
                        uint _9162 = _9161 + 1u;
                        if (_9162 < 4096u)
                        {
                            _9161 = _9162;
                            _9163 = _9164;
                            continue;
                        }
                        else
                        {
                            _10225 = false;
                            break;
                        }
                    }
                }
                bool _10358;
                if (_10225)
                {
                    _10358 = true;
                }
                else
                {
                    _10358 = false;
                }
                _10359 = _10358;
            }
            else
            {
                _10359 = true;
            }
            _10223 = _10359;
        }
        else
        {
            _10223 = true;
        }
        if (_10223)
        {
            precise float _9202 = 1.0f - _1204;
            precise float _9204 = asfloat(_9111) - _1204;
            precise float _9206 = asfloat(_9112) - _1204;
            precise float _9208 = asfloat(_9117) - _1204;
            precise float _9210 = asfloat(_9115) - _1204;
            precise float _9211 = 1.0f / _9202;
            uint _9213 = (asuint(_9211));
            uint _9214 = 56u + _196;
            uint _9225 = (_9213 >> 23u) & 255u;
            bool _9230 = _9225 == 255u;
            bool _9231 = (_9213 & 8388607u) == 0u;
            uint _9239 = _9230 ? 9u : ((_9225 == 0u) ? (_9231 ? 6u : 7u) : 8u);
            precise float _9254 = asfloat(_9110) - _1204;
            precise float _9256 = asfloat(_9116) - _1204;
            float _9259 = asfloat((((516u >> (((!_9231) && _9230) ? uint((_9213 & 4194304u) != 0u) : (((_9213 >> 31u) != 0u) ? (11u - _9239) : _9239))) & 1u) != 0u) ? (_9213 & 2147483647u) : _9213);
            precise float _9260 = _9259 * _9204;
            bool _9261 = _9259 == 0.0f;
            float _9265 = clamp((_9261 || (_9204 == 0.0f)) ? 0.0f : _9260, 0.0f, 1.0f);
            precise float _9267 = _9259 * _9254;
            float _9271 = clamp((_9261 || (_9254 == 0.0f)) ? 0.0f : _9267, 0.0f, 1.0f);
            precise float _9273 = _9259 * _9206;
            float _9277 = clamp((_9261 || (_9206 == 0.0f)) ? 0.0f : _9273, 0.0f, 1.0f);
            precise float _9279 = _9259 * _9256;
            precise float _9285 = _9259 * _9208;
            precise float _9291 = _9259 * _9210;
            float _9297 = asfloat(_9118);
            uint _9475;
            uint _9476;
            uint _9477;
            uint _9478;
            uint _9479;
            uint _9480;
            uint _9481;
            uint _9482;
            uint _9483;
            if ((asfloat(heap_bab(min((_182), NULL_SLOT)).Load<uint>((min(((_9214 < _196) ? 56u : _9214), 2147483584u) >> 2u) * 4 + 0)) < _9297) ? (!(0.0f < asfloat(_9114))) : true)
            {
                _9475 = asuint(_9277);
                _9476 = _9096;
                _9477 = _9097;
                _9478 = _9098;
                _9479 = _9100;
                _9480 = _9101;
                _9481 = _9106;
                _9482 = asuint(_9271);
                _9483 = asuint(_9265);
            }
            else
            {
                uint _9303 = 1772u + _266;
                uint _9312 = 1776u + _266;
                uint _9321 = 1760u + _266;
                uint _9330 = 1764u + _266;
                float4 _9354 = heap_tex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_96 + 608u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT)).SampleLevel(samp0, float2(mad(asfloat(heap_bab(min((_254), NULL_SLOT)).Load<uint>((min(((_9321 < _266) ? 1760u : _9321), 2147483584u) >> 2u) * 4 + 0)), mad(_9297, _579, _803), asfloat(heap_bab(min((_254), NULL_SLOT)).Load<uint>((min(((_9303 < _266) ? 1772u : _9303), 2147483584u) >> 2u) * 4 + 0))), mad(asfloat(heap_bab(min((_254), NULL_SLOT)).Load<uint>((min(((_9330 < _266) ? 1764u : _9330), 2147483584u) >> 2u) * 4 + 0)), mad(_9297, _580, _812), asfloat(heap_bab(min((_254), NULL_SLOT)).Load<uint>((min(((_9312 < _266) ? 1776u : _9312), 2147483584u) >> 2u) * 4 + 0)))), 0.0f);
                float _9356 = _9354.x;
                float _9357 = _9354.y;
                float _9358 = _9354.z;
                uint _9361 = min((_118 + 2576u), 2147483584u) >> 2u;
                float2 _9368 = asfloat(uint2(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_9361) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_9361 + 1u) * 4 + 0)));
                uint _9379 = asuint(asfloat(table_lists.Load<uint>((min((((_96 + 192u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
                bool _9381 = (_9379 >> 31u) != 0u;
                uint _9394 = _9381 ? (_9379 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(_9379, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
                uint _9395 = 8u + _9394;
                float _9402 = asfloat(heap_bab(min((_9381 ? HEAP_VIEW_SLOT : _9379), NULL_SLOT)).Load<uint>((min(((_9395 < _9394) ? 8u : _9395), 2147483584u) >> 2u) * 4 + 0));
                float _9404 = clamp(mad(_9297, _9368.x, _9368.y), 0.0f, 1.0f);
                uint _9405 = asuint(_9404);
                float _9413 = (((1028443341u | _9405) & 2147483647u) == 0u) ? asfloat(1028443341u & _9405) : max(0.0500000007450580596923828125f, _9404);
                precise float _9414 = _9402 * _9357;
                bool _9415 = _9402 == 0.0f;
                float _9418 = (_9415 || (_9357 == 0.0f)) ? 0.0f : _9414;
                uint _9419 = asuint(_9418);
                precise float _9420 = _9402 * _9358;
                float _9423 = (_9415 || (_9358 == 0.0f)) ? 0.0f : _9420;
                uint _9424 = asuint(_9423);
                precise float _9425 = _9402 * _9356;
                float _9428 = (_9415 || (_9356 == 0.0f)) ? 0.0f : _9425;
                uint _9429 = asuint(_9428);
                precise float _9430 = _9418 * _9265;
                precise float _9435 = _9423 * _9277;
                precise float _9440 = _9428 * _9271;
                float _9451 = (((_9429 | _9419) & 2147483647u) == 0u) ? asfloat(_9429 & _9419) : max(_9428, _9418);
                uint _9453 = asuint(_9451);
                float _9459 = (((_9453 | _9424) & 2147483647u) == 0u) ? asfloat(_9453 & _9424) : max(_9451, _9423);
                precise float _9473 = _9459 + asfloat(_9100);
                _9475 = 0u;
                _9476 = asuint(mad(((_9428 == 0.0f) || (_9271 == 0.0f)) ? 0.0f : _9440, _9413, asfloat(_9096)));
                _9477 = asuint(mad(((_9418 == 0.0f) || (_9265 == 0.0f)) ? 0.0f : _9430, _9413, asfloat(_9097)));
                _9478 = asuint(mad(((_9423 == 0.0f) || (_9277 == 0.0f)) ? 0.0f : _9435, _9413, asfloat(_9098)));
                _9479 = asuint(_9473);
                _9480 = asuint(mad(_9459, _9297, asfloat(_9101)));
                _9481 = _9118;
                _9482 = 0u;
                _9483 = 0u;
            }
            precise float _9486 = _802 + _802;
            bool _9487 = (0u != _9107) || (0u == _1189);
            float _9492 = asfloat(_9481);
            uint _9494 = _9481 | _393;
            uint _9546;
            uint _9547;
            uint _9548;
            if (_9486 > _392)
            {
                uint _9507 = min((_118 + 2576u), 2147483584u) >> 2u;
                float2 _9514 = asfloat(uint2(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_9507) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_9507 + 1u) * 4 + 0)));
                float _9518 = clamp(mad(_392, _9514.x, _9514.y), 0.0f, 1.0f);
                uint _9519 = asuint(_9518);
                float _9526 = (((1028443341u | _9519) & 2147483647u) == 0u) ? asfloat(1028443341u & _9519) : max(0.0500000007450580596923828125f, _9518);
                float _9527 = asfloat(_9482);
                precise float _9528 = _9526 * _9527;
                bool _9529 = _9526 == 0.0f;
                float _9534 = asfloat(_9483);
                precise float _9535 = _9526 * _9534;
                float _9540 = asfloat(_9475);
                precise float _9541 = _9526 * _9540;
                _9546 = asuint((_9529 || (_9540 == 0.0f)) ? 0.0f : _9541);
                _9547 = asuint((_9529 || (_9527 == 0.0f)) ? 0.0f : _9528);
                _9548 = asuint((_9529 || (_9534 == 0.0f)) ? 0.0f : _9535);
            }
            else
            {
                _9546 = _9475;
                _9547 = _9482;
                _9548 = _9483;
            }
            float _9549 = asfloat(_9479);
            precise float _9550 = 1.0f / _9549;
            bool _9551 = 0.0f < _9549;
            float _9552 = asfloat(_9105);
            precise float _9553 = 1.0f / _9552;
            bool _9554 = 0.0f < _9552;
            float _9563 = asfloat(_9480);
            precise float _9564 = _9563 * _9550;
            float _9570 = asfloat(_9104);
            precise float _9571 = _9570 * _9553;
            bool _9573 = _9553 == 0.0f;
            uint _9577 = _9551 ? asuint(((_9563 == 0.0f) || (_9550 == 0.0f)) ? 0.0f : _9564) : _9480;
            float _9580 = asfloat(_9103);
            precise float _9581 = _9580 * _9553;
            float _9586 = asfloat(_9102);
            precise float _9587 = _9586 * _9553;
            precise float _9593 = 0.5f - _491;
            uint _9597 = min((_118 + 2576u), 2147483584u) >> 2u;
            float2 _9604 = asfloat(uint2(heap_bab(min((_115), NULL_SLOT)).Load<uint>((_9597) * 4 + 0), heap_bab(min((_115), NULL_SLOT)).Load<uint>((_9597 + 1u) * 4 + 0)));
            uint _9610 = min((_684 + 416u), 2147483584u) >> 2u;
            float4 _9620 = asfloat(uint4(heap_bab(min((_682), NULL_SLOT)).Load<uint>((_9610) * 4 + 0), heap_bab(min((_682), NULL_SLOT)).Load<uint>((_9610 + 1u) * 4 + 0), _787, heap_bab(min((_682), NULL_SLOT)).Load<uint>((_9610 + 3u) * 4 + 0)));
            float _9621 = _9620.x;
            float _9622 = _9620.y;
            float _9623 = _9620.w;
            uint _9626 = min((_684 + 432u), 2147483584u) >> 2u;
            float4 _9636 = asfloat(uint4(heap_bab(min((_682), NULL_SLOT)).Load<uint>((_9626) * 4 + 0), heap_bab(min((_682), NULL_SLOT)).Load<uint>((_9626 + 1u) * 4 + 0), _787, heap_bab(min((_682), NULL_SLOT)).Load<uint>((_9626 + 3u) * 4 + 0)));
            uint _9642 = min((_684 + 448u), 2147483584u) >> 2u;
            float4 _9652 = asfloat(uint4(heap_bab(min((_682), NULL_SLOT)).Load<uint>((_9642) * 4 + 0), heap_bab(min((_682), NULL_SLOT)).Load<uint>((_9642 + 1u) * 4 + 0), _787, heap_bab(min((_682), NULL_SLOT)).Load<uint>((_9642 + 3u) * 4 + 0)));
            uint _9659 = min((_684 + 464u), 2147483584u) >> 2u;
            float4 _9669 = asfloat(uint4(heap_bab(min((_682), NULL_SLOT)).Load<uint>((_9659) * 4 + 0), heap_bab(min((_682), NULL_SLOT)).Load<uint>((_9659 + 1u) * 4 + 0), _787, heap_bab(min((_682), NULL_SLOT)).Load<uint>((_9659 + 3u) * 4 + 0)));
            float _9675 = asfloat((_9551 || (0.0f > _9549)) ? _9577 : ((_9492 > _1190) ? asuint(((_9494 & 2147483647u) == 0u) ? asfloat(_9494) : min(_9492, _392)) : _393));
            uint _9687 = asuint(asfloat(table_lists.Load<uint>((min((((_96 + 192u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
            bool _9689 = (_9687 >> 31u) != 0u;
            uint _9702 = _9689 ? (_9687 << 4u) : asuint(asfloat(view_shifts.Load<uint>((min((min(_9687, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
            uint _9703 = 4u + _9702;
            float _9710 = asfloat(heap_bab(min((_9689 ? HEAP_VIEW_SLOT : _9687), NULL_SLOT)).Load<uint>((min(((_9703 < _9702) ? 4u : _9703), 2147483584u) >> 2u) * 4 + 0));
            precise float _9712 = mad(_9675, _579, _803) + asfloat(_9554 ? asuint(((_9570 == 0.0f) || _9573) ? 0.0f : _9571) : 0u);
            precise float _9714 = mad(_9675, _580, _812) + asfloat(_9554 ? asuint(((_9580 == 0.0f) || _9573) ? 0.0f : _9581) : 0u);
            precise float _9715 = 1.0f / ((((1065353216u | _9119) & 2147483647u) == 0u) ? asfloat(1065353216u & _9119) : max(1.0f, asfloat(_9119)));
            precise float _9716 = 0.5f - _508;
            precise float _9718 = mad(_9675, _581, _822) + asfloat(_9554 ? asuint(((_9586 == 0.0f) || _9573) ? 0.0f : _9587) : 0u);
            precise float _9719 = _702 + _9712;
            precise float _9720 = _703 + _9714;
            precise float _9721 = _704 + _9718;
            float _9724 = clamp(mad(asfloat(_1188), _9604.x, _9604.y), 0.0f, 1.0f);
            uint _9725 = asuint(_9724);
            precise float _9726 = _9549 * _9715;
            precise float _9731 = _9623 * _9719;
            bool _9733 = _9719 == 0.0f;
            precise float _9736 = _9621 * _9719;
            precise float _9740 = _9622 * _9719;
            float _9750 = (((1028443341u | _9725) & 2147483647u) == 0u) ? asfloat(1028443341u & _9725) : max(0.0500000007450580596923828125f, _9724);
            float _9754 = asfloat(_9476);
            precise float _9755 = _9710 * _9754;
            bool _9756 = _9710 == 0.0f;
            float _9759 = (_9756 || (_9754 == 0.0f)) ? 0.0f : _9755;
            float _9760 = asfloat(_9487 ? asuint(clamp((_9261 || (_9256 == 0.0f)) ? 0.0f : _9279, 0.0f, 1.0f)) : _9482);
            precise float _9761 = _9750 * _9760;
            bool _9762 = _9750 == 0.0f;
            float _9769 = asfloat(_9487 ? asuint(clamp((_9261 || (_9208 == 0.0f)) ? 0.0f : _9285, 0.0f, 1.0f)) : _9483);
            precise float _9770 = _9750 * _9769;
            float _9774 = asfloat(_9487 ? asuint(clamp((_9261 || (_9210 == 0.0f)) ? 0.0f : _9291, 0.0f, 1.0f)) : _9475);
            precise float _9775 = _9750 * _9774;
            precise float _9779 = _9669.w + mad(_9652.w, _9721, mad(_9636.w, _9720, ((_9623 == 0.0f) || _9733) ? 0.0f : _9731));
            precise float _9780 = _9669.x + mad(_9652.x, _9721, mad(_9636.x, _9720, ((_9621 == 0.0f) || _9733) ? 0.0f : _9736));
            precise float _9781 = _9669.y + mad(_9652.y, _9721, mad(_9636.y, _9720, ((_9622 == 0.0f) || _9733) ? 0.0f : _9740));
            float _9782 = asfloat(_9478);
            precise float _9783 = _9710 * _9782;
            float _9786 = (_9756 || (_9782 == 0.0f)) ? 0.0f : _9783;
            float _9787 = asfloat(_9477);
            precise float _9788 = _9710 * _9787;
            float _9791 = (_9756 || (_9787 == 0.0f)) ? 0.0f : _9788;
            precise float _9792 = 1.0f / _9779;
            float _9793 = asfloat(_9487 ? _9113 : _9476);
            precise float _9794 = _9710 * _9793;
            float _9798 = asfloat(_9487 ? _9109 : _9477);
            precise float _9799 = _9710 * _9798;
            float _9803 = asfloat(_9487 ? _9108 : _9478);
            precise float _9804 = _9710 * _9803;
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 512u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_374, _373)] = float4(_9759, _9791, _9786, 0.0f);
            precise float _9822 = 0.7153999805450439453125f * _9791;
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 448u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_374, _373)] = float4((_9756 || (_9793 == 0.0f)) ? 0.0f : _9794, (_9756 || (_9798 == 0.0f)) ? 0.0f : _9799, (_9756 || (_9803 == 0.0f)) ? 0.0f : _9804, 0.0f);
            float _9839 = asfloat(_9547);
            float _9840 = asfloat(_9548);
            float _9841 = asfloat(_9546);
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 320u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_374, _373)] = float4(_9839, _9840, _9841, 0.0f);
            precise float _9856 = _9780 * _9792;
            bool _9858 = _9792 == 0.0f;
            precise float _9861 = _9781 * _9792;
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 288u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_374, _373)] = float4((_9762 || (_9760 == 0.0f)) ? 0.0f : _9761, (_9762 || (_9769 == 0.0f)) ? 0.0f : _9770, (_9762 || (_9774 == 0.0f)) ? 0.0f : _9775, 0.0f);
            float _9898 = (((_9547 | _9548) & 2147483647u) == 0u) ? asfloat(_9547 & _9548) : max(_9839, _9840);
            uint _9900 = asuint(_9898);
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 480u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_374, _373)] = float4(mad(0.5f, ((_9780 == 0.0f) || _9858) ? 0.0f : _9856, _9716), mad(-0.5f, ((_9781 == 0.0f) || _9858) ? 0.0f : _9861, _9593), asfloat(_9577), ((_9549 == 0.0f) || (_9715 == 0.0f)) ? 0.0f : _9726);
            uint _9929 = asuint(asfloat(table_lists.Load<uint>((min((((_95 + 576u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
            float4 rmw0 = heap_rwtex2d(min((_9929), NULL_SLOT))[uint2(_374, _373)];
            heap_rwtex2d(min((_9929), NULL_SLOT))[uint2(_374, _373)] = float4((((897988541u | _9099) & 2147483647u) == 0u) ? asfloat(897988541u & _9099) : max(9.9999999747524270787835121154785e-07f, asfloat(_9099)), rmw0.yzw);
            uint _9948 = asuint(asfloat(table_lists.Load<uint>((min((((_95 + 416u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
            float4 _9951 = heap_rwtex2d(min((_9948), NULL_SLOT))[uint2(_374, _373)];
            heap_rwtex2d(min((_9948), NULL_SLOT))[uint2(_374, _373)] = float4(mad(_9951.x, (((_9900 | _9546) & 2147483647u) == 0u) ? asfloat(_9900 & _9546) : max(_9898, _9841), mad(0.07209999859333038330078125f, _9786, mad(0.2125000059604644775390625f, _9759, (_9791 == 0.0f) ? 0.0f : _9822))), _9951.yzw);
            heap_rwtex2d(min((asuint(asfloat(table_lists.Load<uint>((min((((_95 + 544u) >> 5u) << 2u), 2147483584u) >> 2u) * 4 + 0)))), NULL_SLOT))[uint2(_374, _373)] = 0.0f.xxxx;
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
