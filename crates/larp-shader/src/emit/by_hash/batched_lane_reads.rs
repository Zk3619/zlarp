// Historical entries of `by_hash::BATCHED_LANE_READS` (data only). Split wave64 now batches
// lane reads by default in `lower` when LDS fits; this list remains for `rules_for` digest
// stability and as the original proof case. Not part of `crate::sources`.
&[
    // CS_IrradianceCache_IntegrateIrradianceSH: 27 x `v_readlane_b32 s, v, 0` at 0x2878-0x2a3c,
    // lane 0's sums of the SH terms for every lane: 2 barriers instead of 54.
    0x0a5d_4f90_47b3_dce4,
]
