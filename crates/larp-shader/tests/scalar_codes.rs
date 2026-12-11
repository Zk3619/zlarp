//! Scalar operand codes above the machine's 0..=127 register range.

use larp_shader::ShaderError;
use larp_shader::ir::{self, PARKED, Reg};

const S_ENDPGM: u32 = 0xBF81_0000;
const V_READLANE_B32: u32 = 0x360;
const V_WRITELANE_B32: u32 = 0x361;
const S_MOV_B64: u32 = 4;
const S_LOAD_DWORDX4: u32 = 2;
const S_LOAD_DWORDX8: u32 = 3;
const S_LOAD_DWORDX16: u32 = 4;
const NULL: u32 = 125;
const ZERO: u32 = 128;

const fn v(n: u32) -> u32 {
    256 + n
}

fn vop3(opcode: u32, vdst: u32, src0: u32, src1: u32) -> [u32; 2] {
    [0xD400_0000 | opcode << 16 | vdst, src1 << 9 | src0]
}

fn readlane(vdst: u32, src0: u32, lane: u32) -> [u32; 2] {
    vop3(V_READLANE_B32, vdst, src0, ZERO + lane)
}

fn writelane(vdst: u32, src0: u32, lane: u32) -> [u32; 2] {
    vop3(V_WRITELANE_B32, vdst, src0, ZERO + lane)
}

fn s_mov_b64(sdst: u32) -> u32 {
    0xBE80_0000 | sdst << 16 | S_MOV_B64 << 8
}

fn s_load(opcode: u32, sdata: u32) -> [u32; 2] {
    [0xF400_0000 | opcode << 18 | sdata << 6, NULL << 25]
}

fn build(words: &[u32], wave64: bool) -> Result<ir::Program, ShaderError> {
    let code: Vec<u8> = words
        .iter()
        .chain(&[S_ENDPGM])
        .flat_map(|word| word.to_le_bytes())
        .collect();
    ir::build(&code, wave64, 8)
}

fn refused_at(at: usize, result: Result<ir::Program, ShaderError>) {
    match result {
        Err(ShaderError::Isa { offset, reason }) if offset == at => {
            assert_eq!(reason, "register range out of bounds");
        }
        other => panic!("expected instruction at {at} to be refused, got {other:?}"),
    }
}

fn scalars(p: &ir::Program) -> Vec<u8> {
    let mut codes: Vec<u8> = p
        .blocks
        .iter()
        .flat_map(|block| &block.insts)
        .flat_map(|inst| inst.reads.iter().chain(&inst.writes))
        .filter_map(|reg| match reg.0 {
            Reg::S(code) => Some(code),
            _ => None,
        })
        .collect();
    codes.sort_unstable();
    codes.dedup();
    codes
}

#[test]
fn readlane_rejects_scalar_destinations_past_the_hardware_range() {
    refused_at(0, build(&readlane(200, v(0), 0), true));
    refused_at(0, build(&readlane(255, v(0), 0), true));
    assert!(scalars(&build(&readlane(127, v(0), 0), true).unwrap()).contains(&127));
}

#[test]
fn scalar_alu_preserves_parked_codes_but_validates_machine_ranges() {
    let valid = build(&[s_mov_b64(126)], false).unwrap();
    assert!(scalars(&valid).contains(&127));
    refused_at(0, build(&[s_mov_b64(127)], false));
}

fn every_machine_code() -> Vec<u32> {
    let mut words = Vec::new();
    for sdata in (0..112).step_by(16) {
        words.extend(s_load(S_LOAD_DWORDX16, sdata));
    }
    words.extend(s_load(S_LOAD_DWORDX8, 112));
    words.extend(s_load(S_LOAD_DWORDX4, 120));
    words
}

#[test]
fn lane_spills_still_use_parked_scalar_codes() {
    let mut words = every_machine_code();
    words.extend(writelane(1, 0, 0));
    words.extend(readlane(0, v(1), 0));
    let program = build(&words, false).unwrap();
    assert_eq!(scalars(&program).last(), Some(&PARKED));
}

#[test]
fn a_lane_spill_does_not_make_an_invalid_valu_destination_valid() {
    // Readlane is a VOP3 with an 8-bit scalar destination. The preceding
    // write lane triggers spill analysis, but must not permit destination 200.
    let mut words = writelane(1, 0, 0).to_vec();
    words.extend(readlane(200, v(1), 0));
    refused_at(8, build(&words, true));
}
