//! GFX10 signed-byte dot products, lowered without relying on a host dot4
//! instruction whose constant-weight behavior varies by GPU generation.

use super::super::bitcode::{Bin, Cast, V};
use super::{Lower, Why};
use crate::gfx10::{Fields, Operand};
use crate::ir::{Inst, Reg};

impl<'a> Lower<'a> {
    /// Four signed byte products, plus the VOP3P accumulator or the VOP2
    /// destination's previous value. The float products and sum are exact:
    /// their magnitudes stay below 2^16 before the final wrapping i32 add.
    pub(super) fn dot4_i8(&mut self, inst: &Inst) -> Result<V, Why> {
        let Fields::Valu(v) = &inst.fields else {
            unreachable!()
        };
        if v.clamp || v.neg != 0 || v.neg_hi != 0 || v.omod != 0 {
            return Err("modifiers on an integer dot product");
        }

        let c = self.cur;
        let (a, b, acc) = if inst.name() == "v_dot4_i32_i8" {
            // op_sel and op_sel_hi select the low and high 16-bit pairs.
            let mut packed = [None; 2];
            for (k, slot) in packed.iter_mut().enumerate() {
                let lo = self.packed_src(inst, k, false, false)?;
                let hi = self.packed_src(inst, k, true, false)?;
                let shift = self.s.m.i32(16);
                let hi = self.s.m.bin(c, Bin::Shl, hi, shift);
                *slot = Some(self.s.m.bin(c, Bin::Or, lo, hi));
            }
            let [Some(a), Some(b)] = packed else {
                unreachable!()
            };
            (a, b, self.src(inst, 2)?)
        } else {
            let Some(Operand::Vector { reg, .. }) = v.dst else {
                return Err("an accumulator");
            };
            let acc = self.i32_of(inst.read(Reg::V(reg)).ok_or("an accumulator")?)?;
            (self.src(inst, 0)?, self.src(inst, 1)?, acc)
        };

        let shift24 = self.s.m.i32(24);
        let mut sum = None;
        for byte_index in 0..4u32 {
            let signed_byte = |lower: &mut Self, value: V| {
                let shift = lower.s.m.i32(24 - 8 * byte_index);
                let shifted = lower.s.m.bin(c, Bin::Shl, value, shift);
                let signed = lower.s.m.bin(c, Bin::AShr, shifted, shift24);
                lower.s.m.cast(c, Cast::SiToFp, signed, lower.s.t.f32)
            };
            let (x, y) = (signed_byte(self, a), signed_byte(self, b));
            sum = Some(match sum {
                None => self.s.m.bin(c, Bin::Mul, x, y),
                Some(previous) => self.fmad(x, y, previous),
            });
        }
        let sum = self.s.m.cast(
            c,
            Cast::FpToSi,
            sum.expect("four byte products"),
            self.s.t.i32,
        );
        Ok(self.s.m.bin(c, Bin::Add, acc, sum))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn signed_byte_float_products_and_accumulator_are_exact() {
        for a in i8::MIN..=i8::MAX {
            for b in i8::MIN..=i8::MAX {
                let product = f32::from(a).mul_add(f32::from(b), 0.0);
                assert_eq!(product as i32, i32::from(a) * i32::from(b));
            }
        }

        for (a, b) in [
            ([i8::MIN; 4], [i8::MIN; 4]),
            ([i8::MIN; 4], [i8::MAX; 4]),
            ([i8::MAX; 4], [i8::MAX; 4]),
            ([i8::MIN, i8::MAX, -1, 0], [i8::MAX, i8::MIN, -1, 0]),
        ] {
            let sum = (0..4).fold(0.0f32, |sum, i| {
                f32::from(a[i]).mul_add(f32::from(b[i]), sum)
            });
            let expected = (0..4)
                .map(|i| i32::from(a[i]) * i32::from(b[i]))
                .sum::<i32>();
            assert_eq!(sum as i32, expected);
            assert_eq!(
                0x7fff_ffffi32.wrapping_add(sum as i32),
                0x7fff_ffffi32.wrapping_add(expected)
            );
        }
    }
}
