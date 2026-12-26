#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether a sub-element `PARALLEL` mate accepts this pair: two planar faces,
/// two linear mesh edges, or two cylindrical/conical axis references. Any
/// other combination (sphere centre, axis + face/edge, face + edge, ...) is
/// refused by `apply_mate` under `assembly.mate.parallel_reference`.
pub(crate) fn require_parallel_pair(
    first: Option<MateRef>,
    second: Option<MateRef>,
) -> cad_domain::CadResult<()> {
    let valid = matches!(
        (first, second),
        (Some(MateRef::Face { .. }), Some(MateRef::Face { .. }))
            | (Some(MateRef::Edge { .. }), Some(MateRef::Edge { .. }))
            | (Some(MateRef::Axis { .. }), Some(MateRef::Axis { .. }))
    );
    if valid {
        return Ok(());
    }
    Err(cad_domain::CadError::InvalidInput(
        "assembly.mate.parallel_reference: a parallel mate needs two planar face references, two linear edge references, or two cylindrical/conical axis face references"
            .into(),
    ))
}
