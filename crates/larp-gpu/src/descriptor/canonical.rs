//! Only normalize padding and inactive fields of a known D3D12 union arm.
//! Console extension words (10..16) and unknown dimensions are preserved.
pub(super) fn placed(
    unordered: bool,
    resource: [u32; 14],
    mut desc: [u32; 16],
) -> ([u32; 14], [u32; 16]) {
    let used = if unordered {
        match desc[1] {
            1 => 9,
            2 => 3,
            3 => 5,
            4 => 4,
            5 => 6,
            8 => 5,
            _ => return (resource, desc),
        }
    } else {
        match desc[1] {
            1 => 9,
            2 => 7,
            3 => 9,
            4 => 8,
            5 => 10,
            6 => 4,
            7 => 6,
            8 | 9 => 7,
            10 => 9,
            11 => 6,
            _ => return (resource, desc),
        }
    };
    if !unordered {
        desc[3] = 0;
    }
    desc[used..10].fill(0);
    (crate::resource::placed_desc_key(&resource), desc)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canonical_keys_preserve_active_union_and_console_fields() {
        for (unordered, cases) in [
            (
                false,
                &[
                    (1, 9),
                    (2, 7),
                    (3, 9),
                    (4, 8),
                    (5, 10),
                    (6, 4),
                    (7, 6),
                    (8, 7),
                    (9, 7),
                    (10, 9),
                    (11, 6),
                ][..],
            ),
            (true, &[(1, 9), (2, 3), (3, 5), (4, 4), (5, 6), (8, 5)][..]),
        ] {
            for &(dimension, used) in cases {
                let mut desc = std::array::from_fn(|i| i as u32 + 100);
                desc[1] = dimension;
                let resource = [77; 14];
                let (r, d) = placed(unordered, resource, desc);
                for i in 0..16 {
                    assert_eq!(
                        d[i],
                        if (!unordered && i == 3) || (used..10).contains(&i) {
                            0
                        } else {
                            desc[i]
                        }
                    );
                }
                assert_eq!(r[1], 0);
                assert_eq!(r[13], 0);
                assert_eq!(placed(unordered, r, d), (r, d));
                let mut dirty = desc;
                dirty[used..10].fill(0xdeadbeef);
                if !unordered {
                    dirty[3] = 0xdeadbeef;
                }
                assert_eq!(placed(unordered, resource, dirty), (r, d));
            }
        }
    }
    #[test]
    fn unknown_union_arm_is_never_guessed() {
        let desc = [123; 16];
        for unordered in [false, true] {
            assert_eq!(placed(unordered, [456; 14], desc), ([456; 14], desc));
        }
    }
}
