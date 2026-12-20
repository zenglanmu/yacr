//! The dynamic-input field projection (`cad_status.dynamicInput`).
//!
//! The near-cursor dynamic input shows value fields next to the crosshair. This
//! block is the **read-only** projection the chrome reads to know which fields the
//! pending step really offers, where their relative base point is and how far the
//! cursor currently is from it — the chrome owns no geometry and re-derives
//! nothing.
//!
//! Every value comes from `cad-app`'s single authority
//! ([`cad_app::SessionState::dyn_input_hint`]):
//!
//! * `fields` are the fields the pending capture step accepts
//!   ([`cad_app::DrawTool::dyn_fields`]) — never a chrome guess. Pointer input
//!   projects `[x, y]`; dimensional input projects `[distance, angle]` for a free
//!   point entered from a base point, and `[distance]` for CIRCLE's radius. An
//!   entity-pick step reports `pickOnly: true` and no field; a ready capture
//!   reports no field and `pickOnly: false` (it is not a pick).
//! * `base` is the same `ortho_previous_point` the polar/`ORTHO` constraint starts
//!   from, so the readout and the committed point share one origin. It is `null`
//!   for the first point entry of a capture and for a pending entity pick.
//! * `delta` is the **constraint-free** live offset from `base` to the input
//!   cursor (distance + angle in `[0, 360)`). The active polar/`ORTHO` direction is
//!   what the committed point additionally obeys, so it is deliberately absent
//!   here; a zero-length offset reports `null` rather than an invented angle.
//!
//! The whole block is additive and optional: it is omitted while no drawing
//! capture is active, so an idle document's wire is unchanged and a host that
//! predates it simply reports nothing.

use super::*;

/// One editable value field (`cad_status.dynamicInput.fields[]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CadDynFieldKind {
    /// The first coordinate of a free-point entry.
    X,
    /// The second coordinate of a free-point entry.
    Y,
    /// A single distance field (CIRCLE's radius prompt).
    Distance,
    /// The direction of a dimensional-input point entry, in degrees from the
    /// relative base point (paired with [`Self::Distance`]).
    Angle,
}

impl CadDynFieldKind {
    /// The stable wire key, identical to [`cad_app::dyn_input::DynFieldKind::key`].
    pub const fn key(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
            Self::Distance => "distance",
            Self::Angle => "angle",
        }
    }
}

/// The constraint-free live offset from the projection's base point.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadDynDelta {
    /// Planar distance in drawing units (always finite and strictly positive).
    pub distance: f64,
    /// Direction in degrees, `[0, 360)`.
    pub angle_degrees: f64,
}

/// One field value locked by `Tab` for the pending step
/// (`cad_status.dynamicInput.locked[]`).
///
/// Additive: an unlocked step omits the whole `locked` array (an older host
/// simply reports no lock), and the chrome shows a padlock only for an entry
/// the host really returned. `field` is the same stable key `fields[]` uses;
/// the value is the host-side constraint the preview and commit obey.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadDynLock {
    /// The locked field (`x`/`y`/`distance`/`angle`).
    pub field: CadDynFieldKind,
    /// The locked value (finite; strictly positive for `distance`).
    pub value: f64,
}

/// The dynamic-input fields, base point and live delta (`cad_status.dynamicInput`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadDynamicInput {
    /// The fields the pending step accepts, in cycle order (possibly empty).
    pub fields: Vec<CadDynFieldKind>,
    /// The relative base point `[x, y, z]`, or `null` for a first entry / a pick.
    pub base: Option<[f64; 3]>,
    /// The live constraint-free delta, or `null` without a base or a live cursor.
    pub delta: Option<CadDynDelta>,
    /// Whether the pending step takes an entity pick only (no value field).
    pub pick_only: bool,
    /// The locked field values the host constrains the pointer by, in a fixed
    /// canonical order. Omitted when nothing is locked, so the unlocked wire
    /// shape is unchanged.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub locked: Vec<CadDynLock>,
}

impl CadDynamicInput {
    /// Project one `cad-app` hint onto the frozen wire shape (verbatim values).
    pub fn from_hint(hint: &cad_app::dyn_input::DynInputHint) -> Self {
        Self {
            fields: hint
                .fields
                .iter()
                .map(|kind| match kind {
                    cad_app::dyn_input::DynFieldKind::X => CadDynFieldKind::X,
                    cad_app::dyn_input::DynFieldKind::Y => CadDynFieldKind::Y,
                    cad_app::dyn_input::DynFieldKind::Distance => CadDynFieldKind::Distance,
                    cad_app::dyn_input::DynFieldKind::Angle => CadDynFieldKind::Angle,
                })
                .collect(),
            base: hint.base.map(|point| [point.x, point.y, point.z]),
            delta: hint.delta.map(|delta| CadDynDelta {
                distance: delta.distance,
                angle_degrees: delta.angle_degrees,
            }),
            pick_only: hint.pick_only,
            locked: hint
                .locked
                .iter()
                .map(|entry| CadDynLock {
                    field: match entry.field {
                        cad_app::dyn_input::DynFieldKind::X => CadDynFieldKind::X,
                        cad_app::dyn_input::DynFieldKind::Y => CadDynFieldKind::Y,
                        cad_app::dyn_input::DynFieldKind::Distance => CadDynFieldKind::Distance,
                        cad_app::dyn_input::DynFieldKind::Angle => CadDynFieldKind::Angle,
                    },
                    value: entry.value,
                })
                .collect(),
        }
    }
}
