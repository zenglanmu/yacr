//! Parametric rebuild of one applied EXTRUDE or REVOLVE feature.
//!
//! The applied history row keeps the profile inputs and the signed distance. A
//! `FEATUREEDIT <order> <distance>` re-runs the kernel extrusion over those same
//! profile rows at the new distance, replaces the target body's geometry in one
//! transaction, and updates the history row's value. The geometry and the record
//! therefore move together.
//!
//! A base `revolve` row keeps the profile inputs (plus an optional construction
//! axis LINE) and the angle in degrees. `FEATUREEDIT <order> <angle>` re-runs
//! the revolution over the recorded inputs at the new angle using the same
//! `(0, 360]` finite rule as `REVOLVE` (`revolve.angle_invalid` otherwise),
//! before any kernel work or write.
//!
//! `extrude`, `boolean_subtract` (cut) and `shell` rows are rebuilt: the base
//! extrusion re-runs at the edited distance and downstream cuts/shells replay
//! (a blind cut keeps its recorded depth, a through-all cut recomputes its
//! reach, a symmetric cut keeps its mid-plane width, and the shell wall comes
//! from its row). Other operations are refused with `feature.edit_unsupported`
//! instead of inventing a rebuild. A feature whose row or target body is gone
//! is refused (`feature.edit_missing`) rather than silently skipped.
//!
//! A `loft` row has no distance or angle: the chain edit commands replay it
//! from its recorded profiles and `loft_closed` flag, but `FEATUREEDIT` refuses
//! it with `feature.edit_unsupported` (and a legacy row missing `loft_closed`
//! refuses rebuild with `feature.loft_closed_missing`) with zero writes.
//!
//! A `sweep` row also has no distance or angle: the chain edit commands replay
//! it from its recorded profile/path/guide inputs and `sweep_twist`/
//! `sweep_twist_law` settings, but `FEATUREEDIT` refuses it with
//! `feature.edit_unsupported: sweep has no editable distance or angle` (and a
//! legacy row missing the twist settings refuses rebuild with
//! `feature.sweep_settings_missing`) with zero writes.
//!
//! An edited `extrude` value uses the `EXTRUDE` distance rule. An edited
//! `boolean_subtract` value is the blind depth (or the mid-plane total width
//! for a symmetric row) and must be finite, positive and at most the same
//! upper bound `EXTRUDECUT` enforces (`feature.edit_value` otherwise, before
//! any kernel work or write). An edited `shell` wall is a length with the same
//! finite, positive and upper-bound rule (`feature.edit_value` otherwise,
//! before any kernel work or write).

/// The payload of one `FEATUREEDIT` rebuild.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FeatureEditInput {
    /// The applied history row's evaluation order.
    pub order: u32,
    /// The new signed extrusion distance.
    pub value: f64,
}
