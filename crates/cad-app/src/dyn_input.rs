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
//!   [`DynFieldKind::Y`] are the pointer-input coordinate pair,
//!   [`DynFieldKind::Distance`]/[`DynFieldKind::Angle`] are the dimensional-input
//!   pair of a free point entered from a base point, and [`DynFieldKind::Distance`]
//!   alone is the single scalar this host applies today (CIRCLE's radius). A step
//!   that takes an entity pick reports no fields at all — a field there would
//!   promise an entry the capture refuses.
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
    /// The direction of a dimensional-input point entry, in degrees from the
    /// relative base point (always paired with [`Self::Distance`]).
    Angle,
}

impl DynFieldKind {
    /// The stable wire key (`cad_status.dynamicInput.fields[]`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
            Self::Distance => "distance",
            Self::Angle => "angle",
        }
    }

    /// Resolve a stable field key back to its member, or `None` if unknown.
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "x" => Some(Self::X),
            "y" => Some(Self::Y),
            "distance" => Some(Self::Distance),
            "angle" => Some(Self::Angle),
            _ => None,
        }
    }
}

/// One field value locked by `Tab` for the pending dynamic-input step.
///
/// The frontend field machine owns the typed text; this is the **host-side**
/// lock: the value the pointer is constrained by until the step is cleared,
/// submitted or advanced. `field` is the same stable key `fields[]` uses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DynLockEntry {
    /// The locked field.
    pub field: DynFieldKind,
    /// The locked numeric value (finite; for `distance` strictly positive).
    pub value: f64,
}

/// The session's dynamic-input lock set for the live drawing step.
///
/// Exactly one coordinate family is active at a time (a step projects either
/// the pointer pair or the dimensional pair, and the field machine's `<` switch
/// replaces one with the other), so a set mixing X/Y with distance/angle is
/// refused on write rather than silently resolved. The values are session state:
/// they never touch the document, the revision or the undo stack, and every
/// tool/step transition clears them.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DynLock {
    /// Locked absolute/relative X (relative to the base when one exists).
    pub x: Option<f64>,
    /// Locked absolute/relative Y (relative to the base when one exists).
    pub y: Option<f64>,
    /// Locked planar distance from the base point (strictly positive).
    pub distance: Option<f64>,
    /// Locked direction from the base point, in degrees.
    pub angle_degrees: Option<f64>,
}

impl DynLock {
    /// Whether no field is locked.
    pub fn is_empty(&self) -> bool {
        self.x.is_none()
            && self.y.is_none()
            && self.distance.is_none()
            && self.angle_degrees.is_none()
    }

    /// Whether a pointer-family field (`x`/`y`) is locked.
    pub fn has_xy(&self) -> bool {
        self.x.is_some() || self.y.is_some()
    }

    /// Whether a dimensional-family field (`distance`/`angle`) is locked.
    pub fn has_polar(&self) -> bool {
        self.distance.is_some() || self.angle_degrees.is_some()
    }

    /// The value locked for `field`, or `None`.
    pub fn get(&self, field: DynFieldKind) -> Option<f64> {
        match field {
            DynFieldKind::X => self.x,
            DynFieldKind::Y => self.y,
            DynFieldKind::Distance => self.distance,
            DynFieldKind::Angle => self.angle_degrees,
        }
    }

    /// Set `field`'s locked value.
    pub fn set(&mut self, field: DynFieldKind, value: f64) {
        match field {
            DynFieldKind::X => self.x = Some(value),
            DynFieldKind::Y => self.y = Some(value),
            DynFieldKind::Distance => self.distance = Some(value),
            DynFieldKind::Angle => self.angle_degrees = Some(value),
        }
    }

    /// Drop every lock.
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// The locked entries in a fixed canonical order (`x`, `y`, `distance`,
    /// `angle`) for the wire projection.
    pub fn entries(&self) -> Vec<DynLockEntry> {
        const ORDER: [DynFieldKind; 4] = [
            DynFieldKind::X,
            DynFieldKind::Y,
            DynFieldKind::Distance,
            DynFieldKind::Angle,
        ];
        ORDER
            .iter()
            .filter_map(|field| {
                self.get(*field).map(|value| DynLockEntry {
                    field: *field,
                    value,
                })
            })
            .collect()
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
    /// The locked field values the pointer preview and commit obey. Empty on
    /// every unlocked step and on a pick/fieldless step (a lock is never
    /// reported where no field is offered).
    pub locked: Vec<DynLockEntry>,
}

impl DynInputHint {
    /// The field keys as the wire reports them (stable, in cycle order).
    pub fn field_keys(&self) -> Vec<&'static str> {
        self.fields.iter().map(|kind| kind.key()).collect()
    }

    /// Whether the pending step offers a **direct distance**: a free point with a
    /// base point, either as the pointer-input pair (`x`/`y`) or as the
    /// dimensional-input pair (`distance`/`angle`). A pick step, a ready capture,
    /// and the distance-only CIRCLE radius prompt all decline.
    pub fn accepts_direct_distance(&self) -> bool {
        if self.pick_only {
            return false;
        }
        self.fields.contains(&DynFieldKind::X)
            || (self.fields.contains(&DynFieldKind::Distance)
                && self.fields.contains(&DynFieldKind::Angle))
    }
}
