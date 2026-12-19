//! The grip **display limit** (`GRIPOBJLIMIT`) and the suppression rules that
//! keep grips off objects this build cannot edit.
//!
//! Two independent rules decide whether a selection draws grips at all:
//!
//! * the **object limit** — when the selection set holds **more than** `limit`
//!   objects, no grip is drawn for that selection (AutoCAD's `GRIPOBJLIMIT`:
//!   initial value `100`, valid `0..=32_767`, and `0` means "grips are always
//!   displayed", i.e. no limit);
//! * the **editable-object** rule — a selected entity on a **locked** layer
//!   never exposes a grip, because every grip write is refused before it happens
//!   (`cad-db`'s `layer.locked`, the single write choke point). In a **mixed**
//!   selection only the locked objects lose their handles; the unlocked ones keep
//!   them, and unlocking the layer restores them without touching the selection.
//!
//! This module is the whole decision surface, and it is pure: the host derives
//! the counts (selected grip-eligible objects, how many of them sit on locked
//! layers) and the effective limit, and then asks here. The marker list and the
//! arming path both consult the same answer, so a marker can never appear for
//! something that cannot be dragged, and a suppressed handle can never be armed.
//! No entity geometry, drawing, session or GPU is involved.
//!
//! ## Why the count is the grip-eligible selection
//!
//! `GRIPOBJLIMIT` compares against "the selection set". This build counts the
//! selection refs that can possibly expose a grip: the current document's
//! directly addressable entities that are visible under the session's layer
//! overrides and hidden set — the very set the marker comes from. A hidden
//! entity, a block-member instance path and a sub-element reference can never
//! produce a handle (a [`super::GripId`] cannot even express them), so counting
//! them would suppress the grips of a selection that draws nothing anyway.
//!
//! ## What is deliberately not here
//!
//! * No transaction, history entry, renderer marker or host state: this module
//!   answers a question and owns no side effect.
//! * No second `layer.locked` interpretation: the locked flag is read from the
//!   database's own attribute row by the caller, never re-derived from names or
//!   colours.
//! * No session state for the limit: it is the persisted
//!   `view.grip.objLimit` preference (`GRIPOBJLIMIT`), read per gesture, so a
//!   write is live on the next marker build and survives a restart.

/// AutoCAD's initial `GRIPOBJLIMIT` value.
pub const GRIP_OBJ_LIMIT_DEFAULT: u32 = 100;
/// The system variable's documented upper bound.
pub const GRIP_OBJ_LIMIT_MAX: u32 = 32_767;
/// Stable refusal/diagnostic code: the object limit suppressed the grips.
pub const REASON_GRIP_OBJ_LIMIT: &str = "grip.obj_limit";
/// Stable refusal/diagnostic code: locked-layer objects lost their grips.
pub const REASON_GRIP_LOCKED_LAYER: &str = "grip.locked_layer";

/// Whether `limit` is a legal `GRIPOBJLIMIT` value (`0..=32_767`).
///
/// The schema validator is the authority for the persisted preference; this is
/// the same predicate for the model-level callers and its tests.
#[must_use]
pub fn grip_obj_limit_is_valid(limit: u32) -> bool {
    limit <= GRIP_OBJ_LIMIT_MAX
}

/// Whether a selection of `selected` grip-eligible objects exceeds `limit`.
///
/// The comparison is **strictly greater**, matching the system variable's own
/// wording ("more than the specified number of objects"): a limit of `1`
/// suppresses grips when more than one object is selected, and `limit == 0` is
/// "no limit" — grips are always displayed.
#[must_use]
pub fn selection_exceeds_grip_limit(selected: usize, limit: u32) -> bool {
    limit != 0 && selected > limit as usize
}

/// The readable suppression facts of one selection.
///
/// `over_limit` is the selection-wide rule (every grip is hidden); `locked`
/// is the per-object rule (only those objects lose their handles). Both can be
/// true at once: the object limit still hides everything, and the locked count
/// stays reported so a status viewer can say why the remaining grips are absent
/// too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GripSuppression {
    /// The effective `GRIPOBJLIMIT` the decision used (`0` = no limit).
    pub limit: u32,
    /// The number of grip-eligible selected objects the decision counted.
    pub selected: u32,
    /// `true` when the object limit suppressed **every** grip.
    pub over_limit: bool,
    /// How many of the counted objects sit on locked layers.
    pub locked: u32,
}

impl GripSuppression {
    /// Whether at least one grip of the selection is suppressed.
    #[must_use]
    pub fn is_suppressing(&self) -> bool {
        self.over_limit || self.locked > 0
    }

    /// The stable reason grips are suppressed, the selection-wide rule first.
    ///
    /// `None` means nothing is suppressed, which is also the state
    /// [`grip_suppression`] reports as "no facts to publish".
    #[must_use]
    pub fn reason(&self) -> Option<&'static str> {
        if self.over_limit {
            Some(REASON_GRIP_OBJ_LIMIT)
        } else if self.locked > 0 {
            Some(REASON_GRIP_LOCKED_LAYER)
        } else {
            None
        }
    }
}

/// The suppression facts for one selection, or `None` when every selected
/// object draws its grips.
///
/// `selected` is the grip-eligible count, `locked` how many of those entities
/// are on locked layers. A `locked` larger than `selected` cannot happen from
/// the host's own derivation; it is clamped rather than reported as a shape the
/// caller could not have produced.
#[must_use]
pub fn grip_suppression(selected: usize, locked: usize, limit: u32) -> Option<GripSuppression> {
    let over_limit = selection_exceeds_grip_limit(selected, limit);
    let locked = locked.min(selected);
    if !over_limit && locked == 0 {
        return None;
    }
    Some(GripSuppression {
        limit,
        selected: u32::try_from(selected).unwrap_or(u32::MAX),
        over_limit,
        locked: u32::try_from(locked).unwrap_or(u32::MAX),
    })
}
