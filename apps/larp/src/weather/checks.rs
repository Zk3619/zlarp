//! Preflight the complete local bundle before writing a site. Native operand
//! checks adapted from LarpCity rc.3's weather implementation (lowbit/VI-Patch).

use larp_game::hooks::Weather;

type Use = (usize, usize, usize, &'static [u8], usize);

fn uses(w: Weather) -> [Use; 19] {
    let g = w.globals;
    let c = w.calls;
    [
        (0x237_0f62, 7, 2, &[0x80, 0x3d], g.freeze_weather),
        (0x237_0f9b, 7, 2, &[0x83, 0x3d], g.force_type_idx),
        (0x237_0976, 6, 2, &[0x8b, 0x05], g.script_trans_prev),
        (0x237_0fa8, 6, 2, &[0x8b, 0x05], g.active_cycle_idx),
        (0x237_0fae, 7, 3, &[0x48, 0x8b, 0x0d], g.weather_sets_ptr),
        (0x237_0fb5, 6, 2, &[0x8b, 0x15], g.active_season_idx),
        (0x236_fb3c, 7, 3, &[0x0f, 0xb7, 0x15], g.weather_set_count),
        (
            0x237_0891,
            8,
            4,
            &[0x44, 0x0f, 0xb7, 0x0d],
            g.weather_set_count,
        ),
        (0x237_089e, 7, 3, &[0x4c, 0x8b, 0x15], g.weather_sets_ptr),
        (0x237_1038, 8, 4, &[0xc5, 0xfc, 0x10, 0x05], g.clock),
        (0x237_104c, 5, 1, &[0xe8], c.hold_expired),
        (0x237_1055, 10, 2, &[0xc7, 0x05], g.hold_until_epoch_sec),
        (0x237_10df, 6, 2, &[0x8b, 0x35], g.hold_until_epoch_sec),
        (0x237_0e80, 10, 2, &[0xc7, 0x05], g.force_type_idx),
        (0x237_0e8f, 7, 2, &[0xc6, 0x05], g.freeze_weather),
        (0x237_1b69, 6, 2, &[0x8b, 0x0d], g.over_type_idx),
        (0x4c3_9b00, 7, 3, &[0x48, 0x8d, 0x0d], g.weather_mutex),
        (0x4c3_9b07, 5, 1, &[0xe8], c.lock_mutex),
        (0x4c3_9b46, 5, 1, &[0xe8], c.set_weather_cycle_season),
    ]
}

fn functions(w: Weather) -> [larp_game::hooks::Function; 10] {
    [
        w.clear_weather_persist,
        w.reset_weather_overrides,
        w.find_weather_in_season,
        w.handoff_to_dynamic,
        w.eval_offset_hours,
        w.get_prev_day_pattern,
        w.update_dynamic,
        w.update_overtime,
        w.weather_clock_save,
        w.weather_clock_load,
    ]
}

fn natives(w: Weather) -> [(usize, &'static [u8]); 5] {
    [
        (
            w.calls.hold_expired,
            &[0x56, 0x48, 0x83, 0xec, 0x40, 0xc5, 0xfc, 0x10, 0x01][..],
        ),
        (
            w.calls.clear_forced_weather,
            &[
                0x48, 0x83, 0xec, 0x28, 0xc5, 0xf0, 0x57, 0xc9, 0xb9, 0xff, 0xff, 0xff, 0xff, 0x41,
                0xb0, 0x01, 0xc7, 0x05,
            ][..],
        ),
        (
            w.calls.set_weather_cycle_season,
            &[0x56, 0x44, 0x0f, 0xb7, 0x0d][..],
        ),
        (0x237_0e86, &[0xff; 4][..]),
        (0x237_0e95, &[0][..]),
    ]
}

fn globals(w: Weather) -> [(usize, usize); 30] {
    let g = w.globals;
    [
        (g.story_cond_slots, 4),
        (g.story_cond_table_ptr, 8),
        (g.weather_mutex, 40),
        (g.atmos_preset_mgr_ptr, 8),
        (g.on_mission_flag, 1),
        (g.clock_paused_flag, 1),
        (g.clock, 32),
        (g.frame_dt, 4),
        (g.clock_time_scale, 4),
        (g.day_offset, 4),
        (g.time_offset, 4),
        (g.over_type_idx, 4),
        (g.over_dur_ms, 4),
        (g.over_rem_ms, 4),
        (g.release_dur, 4),
        (g.persist_after_over, 1),
        (g.release_pending, 1),
        (g.hold_until_epoch_sec, 4),
        (g.force_type_idx, 4),
        (g.freeze_weather, 1),
        (g.script_trans_prev, 4),
        (g.script_trans_next, 4),
        (g.override_type_idx, 4),
        (g.transition_frac, 4),
        (g.day_patterns_ptr, 8),
        (g.day_patterns_count, 2),
        (g.weather_sets_ptr, 8),
        (g.weather_set_count, 2),
        (g.active_cycle_idx, 4),
        (g.active_season_idx, 4),
    ]
}

pub(super) fn verify<'a>(
    w: Weather,
    mut read: impl FnMut(usize, usize) -> Option<&'a [u8]>,
) -> Result<(), String> {
    for (rva, size) in globals(w) {
        if read(rva, size).is_none_or(|b| b.len() != size) {
            return Err(format!(
                "weather: global at title+{rva:#x} is outside the image; nothing installed"
            ));
        }
    }
    for f in functions(w) {
        if read(f.rva, f.entry.len()) != Some(f.entry) {
            return Err(format!(
                "weather: entry at title+{:#x} differs; nothing installed",
                f.rva
            ));
        }
    }
    let p = w.overtime_persist_patch;
    if read(p.rva, p.old.len()) != Some(p.old) {
        return Err("weather: persist patch differs; nothing installed".to_owned());
    }
    for (rva, entry) in natives(w) {
        if read(rva, entry.len()) != Some(entry) {
            return Err(format!(
                "weather: native bytes at title+{rva:#x} differ; nothing installed"
            ));
        }
    }
    for (rva, len, disp, opcode, target) in
        uses(w)
            .into_iter()
            .chain([(0x4c3_9b59, 5, 1, &[0xe9][..], w.calls.unlock_mutex)])
    {
        let reached = read(rva, len)
            .filter(|b| b.len() == len && b.starts_with(opcode))
            .map(|b| {
                let offset = i32::from_le_bytes(b[disp..disp + 4].try_into().unwrap());
                rva as i64 + len as i64 + i64::from(offset)
            });
        if reached != Some(target as i64) {
            return Err(format!(
                "weather: instruction at title+{rva:#x} does not reach title+{target:#x}; nothing installed"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_or_changed_sites_fail_before_mutation() {
        let w = larp_game::hooks::hooks(
            "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93",
        )
        .unwrap()
        .weather
        .unwrap();
        assert!(verify(w, |_, _| None).is_err());
        let zeros = [0; 64];
        assert!(verify(w, |_, n| zeros.get(..n)).is_err());
    }

    // Synthesized instruction fixture tests validation/ordering, not title authenticity.
    fn fixture(w: Weather) -> std::collections::BTreeMap<(usize, usize), Vec<u8>> {
        let mut parts = std::collections::BTreeMap::new();
        for (rva, size) in globals(w) {
            parts.insert((rva, size), vec![0; size]);
        }
        for f in functions(w) {
            parts.insert((f.rva, f.entry.len()), f.entry.to_vec());
        }
        let p = w.overtime_persist_patch;
        parts.insert((p.rva, p.old.len()), p.old.to_vec());
        for (rva, bytes) in natives(w) {
            parts.insert((rva, bytes.len()), bytes.to_vec());
        }
        for (rva, len, disp, opcode, target) in
            uses(w)
                .into_iter()
                .chain([(0x4c3_9b59, 5, 1, &[0xe9][..], w.calls.unlock_mutex)])
        {
            let mut bytes = vec![0; len];
            bytes[..opcode.len()].copy_from_slice(opcode);
            let offset = i32::try_from(target as i64 - rva as i64 - len as i64).unwrap();
            bytes[disp..disp + 4].copy_from_slice(&offset.to_le_bytes());
            parts.insert((rva, len), bytes);
        }
        parts
    }

    #[test]
    fn complete_preflight_rejects_each_corrupt_or_unmapped_site() {
        let w = larp_game::hooks::hooks(
            "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93",
        )
        .unwrap()
        .weather
        .unwrap();
        let valid = fixture(w);
        assert!(verify(w, |rva, len| valid.get(&(rva, len)).map(Vec::as_slice)).is_ok());
        for key in valid.keys() {
            assert!(
                verify(w, |rva, len| {
                    if (rva, len) == *key {
                        None
                    } else {
                        valid.get(&(rva, len)).map(Vec::as_slice)
                    }
                })
                .is_err(),
                "missing {key:?}"
            );
        }
        let mut corrupt = valid.clone();
        for (key, bytes) in &valid {
            // Globals are bounded, not compared to initial values.
            if globals(w).contains(key) {
                continue;
            }
            for index in 0..bytes.len() {
                let mut changed = bytes.clone();
                changed[index] ^= 1;
                corrupt.insert(*key, changed);
                // Trailing immediate bytes on operand checks are validated separately
                // only for the native writes; displacement/opcode changes must fail.
                let operand = uses(w).into_iter().find(|u| (u.0, u.1) == *key);
                let checked =
                    operand.is_none_or(|u| index < u.3.len() || (u.2..u.2 + 4).contains(&index));
                if checked {
                    assert!(
                        verify(w, |rva, len| corrupt.get(&(rva, len)).map(Vec::as_slice)).is_err(),
                        "corrupt {key:?} byte {index}"
                    );
                }
                corrupt.insert(*key, bytes.clone());
            }
        }
    }

    #[test]
    fn weather_operations_use_weather_mutex_not_script_mutex() {
        let w = larp_game::hooks::hooks(
            "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93",
        )
        .unwrap()
        .weather
        .unwrap();
        assert_eq!(w.globals.weather_mutex, 0xab4_5e60);
        assert!(uses(w).iter().any(|u| u.4 == w.globals.weather_mutex));
        assert!(uses(w).iter().any(|u| u.4 == w.calls.hold_expired));
    }
}
