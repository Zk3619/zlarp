//! Identity amplification shader for mesh pipelines: one thread group
//! issues `DispatchMesh(1, 1, 1)` with a zero-byte payload so the host can
//! attach AS/MS plumbing before an empty-cull predicate (df4b/adc5) lands.

use super::bitcode::{Attr, Term};
use super::shader::Shader;
use crate::ShaderError;

/// A DXIL amplification shader (`as_6_6`) with `numthreads(1,1,1)` that
/// only dispatches one mesh thread group and returns. Picture-neutral 1:1
/// plumbing; real empty skips use `DispatchMesh(0, …)` later.
pub fn identity_amp() -> Result<Vec<u8>, ShaderError> {
    let mut s = Shader::new(false);
    s.amplification = true;
    s.threads = Some([1, 1, 1]);
    let b = s.entry;
    let one = s.m.i32(1);
    let zero = s.m.i32(0);
    // Groupshared stand-in for a zero-byte mesh payload (validator wants a type).
    let payload_ty = s.m.named_struct("struct.DispatchMeshPayload", vec![]);
    let arr_ty = s.m.array(1, payload_ty);
    let gs = s.m.global("dispatchMesh.payload", arr_ty, 3);
    let payload = s.m.element(b, gs, zero);
    s.op(
        b,
        "dispatchMesh",
        Attr::NoUnwind,
        s.t.void,
        173,
        &[payload, one, one, one, zero],
    );
    s.m.terminate(b, Term::Ret);
    Ok(s.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dxbc::Container;
    use crate::dxil::{DxilProgram, ShaderKind};

    #[test]
    fn identity_amp_is_amplification_sm66() {
        let bytes = identity_amp().expect("identity AS");
        let c = Container::parse(&bytes).expect("container");
        let dxil = c.part(crate::dxbc::FourCC::DXIL).expect("DXIL part");
        let prog = DxilProgram::parse(dxil.data).expect("DXIL program");
        assert_eq!(prog.kind, ShaderKind::Amplification);
        assert!(prog.shader_model >= (6, 5));
    }
}
