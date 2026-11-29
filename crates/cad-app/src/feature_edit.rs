//! Parametric rebuild of one applied EXTRUDE feature.
//!
//! The applied history row keeps the profile inputs and the signed distance. A
//! `FEATUREEDIT <order> <distance>` re-runs the kernel extrusion over those same
//! profile rows at the new distance, replaces the target body's geometry in one
//! transaction, and updates the history row's value. The geometry and the record
//! therefore move together.
//!
//! Only `extrude` is rebuilt: an `EXTRUDECUT` distance is the command's computed
//! through-all reach, not a user parameter, and `shell` has no distance input, so
//! both are refused with `feature.edit_unsupported` instead of inventing a
//! rebuild. A feature whose target body or profile inputs are gone is refused
//! (`feature.edit_missing`) rather than silently skipped.

/// The payload of one `FEATUREEDIT` rebuild.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FeatureEditInput {
    /// The applied history row's evaluation order.
    pub order: u32,
    /// The new signed extrusion distance.
    pub value: f64,
}
