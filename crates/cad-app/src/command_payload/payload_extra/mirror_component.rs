//! `MIRRORCOMPONENT` payload: the world mirror plane and its optional offset.

use cad_domain::WorldAxis;

/// `MIRRORCOMPONENT <X|Y|Z> [<offset>]`: the world plane `axis = offset`
/// (offset default 0) selected components are reflected across, keeping the
/// originals and adding one mirrored copy of each selected component.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MirrorComponentInput {
    /// `X` = the plane `x = offset`, `Y` = `y = offset`, `Z` = `z = offset`.
    pub plane: WorldAxis,
    /// Signed finite distance of the plane from the origin along the axis;
    /// `None` means `0.0` (the plane through the origin).
    pub offset: Option<f64>,
}
