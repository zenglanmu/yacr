#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether a sub-element `PARALLEL` mate accepts this pair: two planar faces,
/// or any two linear references (two linear mesh edges, two cylindrical/conical
/// axis references, or an axis and a linear mesh edge in either order). Any
/// other combination (sphere centre, axis + face, edge + face, ...) is
/// refused by `apply_mate` under `assembly.mate.parallel_reference`.
pub(crate) fn require_parallel_pair(
    first: Option<MateRef>,
    second: Option<MateRef>,
) -> cad_domain::CadResult<()> {
    let is_linear = |reference: Option<MateRef>| {
        matches!(
            reference,
            Some(MateRef::Edge { .. }) | Some(MateRef::Axis { .. })
        )
    };
    let valid = matches!(
        (first, second),
        (Some(MateRef::Face { .. }), Some(MateRef::Face { .. }))
    ) || (is_linear(first) && is_linear(second));
    if valid {
        return Ok(());
    }
    Err(cad_domain::CadError::InvalidInput(
        "assembly.mate.parallel_reference: a parallel mate needs two planar face references, two linear edge references, or two cylindrical/conical axis or linear edge references"
            .into(),
    ))
}
