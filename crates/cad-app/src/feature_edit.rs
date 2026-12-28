//! Parametric rebuild of one applied feature row.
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
//! A `loft` row takes its open/closed mode from `FEATUREEDIT <order> LOFT
//! CLOSED` or `FEATUREEDIT <order> LOFT OPEN` (case-insensitive). The command
//! writes the row's `loft_closed` flag (also filling a legacy row that has
//! none) and replays the chain from its recorded profiles. A numeric
//! `FEATUREEDIT <order> <distance>` still refuses a loft row with
//! `feature.edit_unsupported: loft has no editable distance or angle` and zero
//! writes.
//!
//! A `sweep` row takes both twist settings from `FEATUREEDIT <order> SWEEP
//! TWIST <deg> LAW <0|1|2>` (`0` linear, `1` per segment, `2` eased). Both
//! keywords are required; the twist obeys the shared `SWEEP` range rule
//! (finite, `±SWEEP_TWIST_MAX_DEGREES`) and the law must be one of the three
//! `SWEEP` values. The command writes the row's `sweep_twist`/`sweep_twist_law`
//! (also filling a legacy row missing either) and replays the chain. A numeric
//! `FEATUREEDIT <order> <distance>` still refuses a sweep row with
//! `feature.edit_unsupported: sweep has no editable distance or angle` and zero
//! writes.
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
    /// The new signed extrusion distance (the historical numeric form). Ignored
    /// when [`FeatureEditInput::mode`] is `Some`.
    pub value: f64,
    /// The non-numeric edit mode: a loft's open/closed flag or a sweep's twist
    /// settings. `None` keeps the historical `<order> <distance>` scalar edit.
    pub mode: Option<FeatureEditMode>,
}

/// The non-numeric `FEATUREEDIT` forms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FeatureEditMode {
    /// `FEATUREEDIT <order> LOFT CLOSED|OPEN` for a loft base row.
    Loft { closed: bool },
    /// `FEATUREEDIT <order> SWEEP TWIST <deg> LAW <0|1|2>` for a sweep base
    /// row; `law` is the shared `SWEEP` twist law number.
    Sweep { twist: f64, law: u8 },
}
