//! Opt-in offline lowering audit of caller-supplied console containers.
//! It reports emitted forms, never GPU performance or behavioral equivalence.

use super::*;

#[test]
#[ignore = "requires LARP_LOWERING_PROBE_DIR containing local .dxbc fixtures"]
fn console_compute_forms() {
    let dir = std::env::var_os("LARP_LOWERING_PROBE_DIR").expect("fixture directory");
    struct HostWave(Option<bool>);
    impl Drop for HostWave {
        fn drop(&mut self) {
            lower::TEST_HOST_WAVE32.set(self.0);
        }
    }
    let _host = HostWave(lower::TEST_HOST_WAVE32.replace(Some(true)));
    let output = std::env::var_os("LARP_LOWERING_PROBE_OUT").map(std::path::PathBuf::from);
    if let Some(output) = &output {
        std::fs::create_dir_all(output).unwrap();
    }
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|f| f.unwrap().path())
        .filter(|p| p.extension().is_some_and(|s| s == "dxbc"))
        .collect();
    files.sort();
    for path in files {
        let raw = std::fs::read(&path).unwrap();
        let c = Container::parse(&raw).unwrap();
        let native = translated_program(&c).unwrap();
        if native.stage != HwStage::Cs {
            continue;
        }
        let result = (|| -> Result<(), ShaderError> {
            let p = crate::spill::build(&native)?;
            let st = structure::structure(&p)?;
            let io = io::raise(&p, &native)?;
            let res = resource::track(&p, &native.layout, native.stage, Some(&st))?;
            let _rules = by_hash::enter(by_hash::rules(&c));
            let _hash = by_hash::enter_hash(by_hash::hash(&c));
            let _lowering = by_hash::enter_lowering(by_hash::lowering(&c));
            let exact = lower::wave_local(&p, &st);
            println!(
                "PROBE {:016x} wave64={} rule={:?} idiom={:?}",
                by_hash::hash(&c),
                native.wave64,
                by_hash::rule(&c),
                exact
            );
            let mut ops = std::collections::BTreeMap::<_, usize>::new();
            for inst in p.blocks.iter().flat_map(|b| &b.insts) {
                *ops.entry(inst.name()).or_default() += 1;
            }
            println!(
                "NATIVE io={:?} vgprs={} code_bytes={} blocks={} ops={ops:?}",
                native.io,
                native.vgprs,
                native.code.len(),
                p.blocks.len()
            );
            let baseline = emit_forms(&c, &native, &p, &st, &io, &res);
            if let (Some(output), Ok(baseline)) = (&output, &baseline) {
                std::fs::write(
                    output.join(format!("{:016x}.dxil", by_hash::hash(&c))),
                    &baseline.dxil,
                )
                .unwrap();
            }
            let matched = std::cell::Cell::new(false);
            let form = |name: &str, p: &ir::Program, local: bool| -> Result<(), ShaderError> {
                let st = structure::structure(p)?;
                let io = io::raise(p, &native)?;
                let res = resource::track(p, &native.layout, native.stage, Some(&st))?;
                lower::take_needs();
                lower::take_live_quads();
                let r = if local {
                    lower::with_local_waves(|| emit_program(&c, &native, p, &st, &io, &res))
                } else {
                    emit_program(&c, &native, p, &st, &io, &res)
                };
                match r {
                    Ok((s, wave)) => {
                        let chosen = baseline.as_ref().is_ok_and(|b| b.dxil == s.dxil);
                        matched.set(matched.get() || chosen);
                        println!(
                            "FORM {name} local={local} wave={wave:?} bytes={} meetings={:?} baseline_match={chosen}",
                            s.dxil.len(),
                            s.lds_meetings
                        );
                    }
                    Err(e) => println!("FORM {name} local={local} error={e}"),
                }
                Ok(())
            };
            form("original", &p, false)?;
            if exact.is_ok() {
                form("original", &p, true)?;
            }
            if let Some(q) = ir::without_early_outs(&p) {
                form("without_early_outs", &q, false)?;
                if !matched.get() {
                    form("without_early_outs", &q, true)?;
                }
            }
            if let Some(q) = ir::without_skips(&p, false) {
                form("without_skips", &q, false)?;
                if !matched.get() {
                    form("without_skips", &q, true)?;
                }
            }
            if !matched.get() {
                if let Some(q) = ir::without_skips(&p, true) {
                    form("without_skips_deep", &q, false)?;
                }
            }
            if !matched.get() {
                let again =
                    lower::with_local_waves_any(|| emit_program(&c, &native, &p, &st, &io, &res));
                match again {
                    Ok((s, wave)) => println!(
                        "FORM original_any local=true wave={wave:?} bytes={} meetings={:?} baseline_match={}",
                        s.dxil.len(),
                        s.lds_meetings,
                        baseline.as_ref().is_ok_and(|b| b.dxil == s.dxil)
                    ),
                    Err(e) => println!("FORM original_any local=true error={e}"),
                }
            }
            if let Err(e) = baseline {
                println!("BASELINE error={e}");
            }
            Ok(())
        })();
        if let Err(e) = result {
            println!("PROBE {:016x} analysis_error={e}", by_hash::hash(&c));
        }
    }
}
