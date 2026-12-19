//! The dynamic-input field projection (`cad_status.dynamicInput`).
//!
//! The near-cursor dynamic input has two halves: the **prompt** text (already
//! projected through `cad_status.tool`) and the **value fields** next to the
//! crosshair. The fields are not a chrome invention: whether a pending step wants
//! one coordinate pair, a single distance or nothing at all is a property of the
//! capture state machine, and the base point of a relative readout is the same
//! `ortho_previous_point` the polar/ortho constraint uses. This module is the
//! `cad-app` half of that projection: the wire shape lives in `cad-ui-core`
//! (`CadDynamicInput`) and the assembler only maps these values.
//!
//! Three rules make the block trustworthy:
//!
//! * **fields mirror what the host really accepts.** [`DynFieldKind::X`]/
//!   [`DynFieldKind::Y`] are the free-point forms, [`DynFieldKind::Distance`] is
//!   the one typed scalar this host applies today (CIRCLE's radius). A step that
//!   takes an entity pick reports no fields at all — a field there would promise
//!   an entry the capture refuses.
//! * **the base point is the constraint's own base** (no second geometry model).
//!   A pending entity pick reports no base, exactly like the polar hint.
//! * **the delta is constraint-free.** It is the live offset from that base to the
//!   *input* cursor (grid snap included, because a click would get the snapped
//!   point), but the polar/ortho direction is deliberately **not** applied: the
//!   field shows where the cursor is, and the constraint is what the committed
//!   point will additionally obey.
//!
//! The Z field (`OPTIONS ▸ 3D Modeling ▸ Show Z Field for Pointer Input`) is not
//! modelled; every projected form is planar.

use cad_domain::Point3;

/// One editable value field the pending step offers, in cycle order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DynFieldKind {
    /// The first coordinate of a free point entry.
    X,
    /// The second coordinate of a free point entry.
    Y,
    /// A single distance/radius field (CIRCLE's radius prompt).
    Distance,
}

impl DynFieldKind {
    /// The stable wire key (`cad_status.dynamicInput.fields[]`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
            Self::Distance => "distance",
        }
    }
}

/// The live offset from [`DynInputHint::base`] to the input cursor.
///
/// `distance` is the planar length in drawing units and `angle_degrees` is the
/// direction normalised to `[0, 360)`. Both are **unconstrained**: an active polar
/// or `ORTHO` switch is what the *committed* point additionally obeys, so folding
/// it in here would make the field disagree with the cursor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DynDelta {
    /// The planar distance from the base point to the input cursor.
    pub distance: f64,
    /// The direction from the base point to the input cursor, `[0, 360)`.
    pub angle_degrees: f64,
}

/// The read-only dynamic-input projection for the pending capture step.
#[derive(Debug, Clone, PartialEq)]
pub struct DynInputHint {
    /// The fields the pending step really accepts, in cycle order (possibly empty).
    pub fields: Vec<DynFieldKind>,
    /// The relative base point, or `None` for the first entry / a pending pick.
    pub base: Option<Point3>,
    /// The constraint-free live delta, or `None` without a base, without a cursor
    /// or at zero distance (an angle for a zero-length offset would be invented).
    pub delta: Option<DynDelta>,
    /// Whether the pending step takes an entity pick only (the fields are then
    /// suppressed and only the prompt is meaningful).
    pub pick_only: bool,
}

impl DynInputHint {
    /// The field keys as the wire reports them (stable, in cycle order).
    pub fn field_keys(&self) -> Vec<&'static str> {
        self.fields.iter().map(|kind| kind.key()).collect()
    }
}
