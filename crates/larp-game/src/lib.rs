//! Everything specific to the title: its container formats, build
//! identities, and the hooks we place in its code (located by per-build
//! offsets or byte-pattern signatures).

pub mod hooks;
pub mod controls;
pub mod mips;
pub mod prompts;
pub mod settings;
pub mod sgd5;
pub mod subrender;

/// A specific build of the title executable we know how to run.
#[derive(Debug, Clone, Copy)]
pub struct KnownBuild {
    /// Our own label, e.g. "1.0.0 retail".
    pub label: &'static str,
    /// BLAKE3 of the original executable, hex.
    pub blake3: &'static str,
    /// Checked offsets for the button prompt hook.
    pub key_prompts: prompts::HookOffsets,
}

/// Builds we support.
pub const KNOWN_BUILDS: &[KnownBuild] = &[KnownBuild {
    label: "Xbox Series master",
    blake3: "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93",
    key_prompts: prompts::HookOffsets {
        token_render_calls: &[
            prompts::CodeOffset(0x022b_908a),
            prompts::CodeOffset(0x058c_96d7),
        ],
        token_render_target: prompts::CodeOffset(0x01be_3da0),
        movie_address_builder: prompts::PointerOffset(0x62f_3388),
        string_assign: prompts::CodeOffset(0xeb_ba60),
        button_format_call: prompts::CodeOffset(0x02a5_2f7d),
        button_format_target: prompts::CodeOffset(0x00bb_7840),
        animated_icon_calls: &[
            prompts::CodeOffset(0x05cd_ec3d), // press / press with gutter
            prompts::CodeOffset(0x05cd_ecec), // hold
            prompts::CodeOffset(0x05cd_ed4f), // rotate
            prompts::CodeOffset(0x05cd_edaa), // mash
            prompts::CodeOffset(0x05cd_ee22), // target with angular range
        ],
        animated_icon_target: prompts::CodeOffset(0x009e_43a0),
        integer_property_setter: prompts::PointerOffset(0x061a_bf18),
        integer_property_target: prompts::CodeOffset(0x0059_44f0),
        controller_preview_instance: prompts::PointerOffset(0x0752_8450),
        controller_preview_metadata: prompts::PointerOffset(0x0619_81b8),
        footer: prompts::FooterOffsets {
            construct: prompts::CodeOffset(0x0225_42c0),
            query: prompts::CodeOffset(0x0225_4a00),
            destroy: prompts::CodeOffset(0x016a_5380),
            rebind: prompts::CodeOffset(0x0225_4400),
            format: prompts::CodeOffset(0x0226_0630),
            icon_string_call: prompts::CodeOffset(0x0226_0a1c),
            string_parameter: prompts::CodeOffset(0x0375_df10),
            canonical_result: prompts::CodeOffset(0x0225_4a8c),
            record_vtable: prompts::PointerOffset(0x0619_8060),
        },
    },
}];

/// Looks up a build by the BLAKE3 hash of its executable.
pub fn identify(blake3_hex: &str) -> Option<&'static KnownBuild> {
    KNOWN_BUILDS
        .iter()
        .find(|b| b.blake3.eq_ignore_ascii_case(blake3_hex))
}
