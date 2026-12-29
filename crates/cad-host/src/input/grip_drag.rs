//! Host-side grip dragging: arming a press on a handle, tracking the drag,
//! committing one `GripStretch` on release, and the marker preview.
//!
//! This is the pointer half of the grip model in `cad_app::grips`. It owns **no**
//! geometry rule: which handles an entity exposes
//! (`grips_for_entity`), which one a plan-view point hits (`grip_hit_planar`)
//! and what a drag writes (`apply_grip`, through the `GRIPSTRETCH` command) all
//! stay in `cad_app`. Similarly there is no second grip enumeration and no
//! second hit authority here.
//!
//! ## One arbiter, at press time
//!
//! [`HostCore::pointer_down`] is the only place that holds the drawing, the
//! selection, the camera and the pickbox policy at the moment the gesture
//! starts, and it is already the single gesture arbiter (box / pan / orbit). A
//! press that lands on a grip of the selection therefore arms the drag **there**,
//! before any box/pan decision can claim the pointer, and every later phase
//! simply asks "is a drag armed?":
//!
//! * `pointer_move` services [`HostCore::track_grip_drag`] first, before its
//!   capture / modal-pan / box-gesture early returns and before the drag
//!   threshold gate — otherwise the drag stream would die on the first move;
//! * `pointer_up` resolves the gesture **before** the box branch (a release that
//!   ends a grip gesture is not a rubber band) and sets the click-suppression
//!   latch. The release is the first place the gesture is classified: **no
//!   movement at all is a click**, which makes the handle *hot* and writes
//!   nothing (see `input/grip_session.rs`), while any movement is the drag this
//!   module always committed;
//! * `pointer_cancel`, the stale `Up`/`Cancel` queue path and `clear_gestures`
//!   drop the drag and the hot session, which is a pure state drop because
//!   nothing was written yet.
//!
//! With no grip under the press nothing here is armed and pan/orbit/box-select
//! behave exactly as before.
//!
//! ## Arming gates
//!
//! A press arms only when **all** of these hold:
//!
//! * the view is 2D (`mode_is_3d` is false) — grip markers are not drawn in 3D
//!   and 3D grip editing is NOT IMPLEMENTED;
//! * no draw/measurement capture owns the pointer (`capturing`);
//! * the tool state is `Idle` or `Selecting` (the states a selection can be
//!   pointed at in; a modal pan or capture owns the pointer instead);
//! * the press button is the **primary** one, the same button the session
//!   requires for a click (`PointerPress::is_click`): a middle-button press on a
//!   grip must stay a pan, never a geometry edit;
//! * the selection yields at least one **visible**, directly addressable entity
//!   (no instance path, no sub-element) exposing a grip within the pick
//!   tolerance of the pointer.
//!
//! A selected **paper-space** entity still exposes its handles (the marker comes
//! from the selection, exactly like the highlight) but the commit is refused by
//! the command with `property.not_addressable`, which is an explicit refusal —
//! no write, no revision bump, no undo entry. Addressability is the command's
//! single authority; this module deliberately does not grow a second one.
//!
//! ## The grip square: one size for the marker and the press
//!
//! A press grabs a handle within the **grip square** the marker draws, not within
//! the pickbox: the radius is `cad_app::grips::grip_hit_half_extent_world`, i.e.
//! half the persisted `GRIPSIZE` (`view.grip.size`, default `5` logical pixels)
//! converted to world units through the same `world_per_px` the marker uses,
//! floored at one logical pixel half-side so the smallest square stays clickable.
//! The marker overlay calls the same derivation for the same inputs, so a drawn
//! square and a grabbable square can never disagree — the hand-off this module
//! used to make to `pick_tolerance` (an unrelated number sized by the pickbox)
//! is gone. Hit-testing still uses `grip_hit_planar` (x/y distance) and the
//! **same** selection/visibility predicates the click and hover picks use,
//! because a pointer resolves through `Viewport::screen_to_world`, which always
//! lands on the work plane. The drag **target** keeps the dragged handle's own
//! `z`, so a plan-view drag never changes an elevation (3D grip editing is NOT
//! IMPLEMENTED). Only a finite target is ever stored.
//!
//! ## Drafting switches: the capture path's own pipeline
//!
//! A dragged handle is another point entry, so the point-entry pipeline the
//! capture path obeys applies to it, in **the capture path's own order** and
//! through **the capture path's own functions** — nothing here re-implements an
//! object-snap, grid or ortho rule:
//!
//! 1. **object snap** (`OSNAP`) — `cad_app`'s `HostController::resolve_snap`,
//!    the one acquisition entry point the two tool boundaries
//!    (`move_tool_cursor`, `capture_tool_point`) also use: the same candidate
//!    generator
//!    (`cad_app::host::databases::snap_candidates_near_with_policy` over the
//!    transform-baked target set and the session's active space), the same gate
//!    (`SessionState::snap_enabled`), the same aperture (the controller's
//!    `TolerancePolicy::interaction_logical_pixels` × the viewport's
//!    `world_per_px`) and the same "best candidate" rule
//!    (`MeasurementEngine::snap_targets` ordering: smallest logical-pixel
//!    distance, then `SnapKind` priority, then x, then y).
//!
//!    A candidate inside the aperture **replaces** the raw pointer point on x/y;
//!    the dragged handle's own `z` is kept, so a plan-view drag still never
//!    changes an elevation (`z` is the handle's, and the plan position of the
//!    candidate is all the drag can adopt). `OSNAP` off, or no candidate inside
//!    the aperture, leaves the raw point untouched.
//! 2. **grid snap** (`SNAP`, F9, session `SNAPUNIT` spacing) —
//!    `cad_app::snap_point`: x and y are quantised to the nearest multiple of the
//!    spacing **about the world origin**, half away from zero, `z` untouched. An
//!    invalid spacing (non-finite or `<= 0`) passes the point through unchanged,
//!    so the switch simply has no effect; the session refuses such a value on
//!    write, so no spacing is ever fabricated here.
//! 3. **ORTHO** (`ORTHO`, F8) — `cad_app::ortho_constrain_point`: the already
//!    snapped target is constrained to the horizontal or vertical axis through
//!    the **grip's original position** (`GripDrag::from`), whichever axis the
//!    unconstrained target is closer to (`|dx| >= |dy|` → horizontal; an exact
//!    tie is horizontal). `x`/`y` therefore take the snapped coordinate on the
//!    chosen axis and the original coordinate on the other, bit for bit.
//!
//! Steps 2 and 3 are [`SessionState::constrained_point`], applied **to the
//! object-snapped point** exactly as a captured point is: the capture path
//! resolves OSNAP first (in the host) and then hands the result to the session,
//! whose documented order is object snap, grid snap, ORTHO. The consequence is
//! stated rather than left to be discovered: with `OSNAP` **and** `SNAP` both
//! on, grid snap re-quantises the object-snapped target, so the handle lands on
//! the grid rather than on the candidate unless the two agree. That is the
//! capture path's behaviour too, and a grip-only order (grid, then OSNAP) would
//! be a second rule; if OSNAP is ever to override the grid it must change for
//! every point entry, not here.
//!
//! **Self-snapping** gets no special case, because the capture path has none:
//! the candidate generator walks every model-space entity, so a candidate on the
//! dragged handle's own entity — including the handle's own position — is a
//! normal candidate. A drag whose pointer stays inside its own handle's aperture
//! therefore resolves to the handle's own position, `GripDrag::to ==
//! GripDrag::from`, which the release turns into the model's zero-displacement
//! no-op. Excluding self here would diverge from a click's snap resolution for
//! the same pointer position.
//!
//! With every switch off the target is the raw `screen_to_world` x/y with the
//! handle's own `z` — byte-identical to the unconstrained behaviour (a
//! disabled `OSNAP` returns `Ok(None)` without even resolving a candidate). The
//! preview marker and the release commit read the **one** stored `to`, so a drag
//! can never preview one point and commit another.
//!
//! ## The preview
//!
//! `OverlayInputs::grip_markers` is fed by
//! [`HostCore::grip_marker_positions`]: one entry per grip of the visible
//! selected entities, with the dragged entry replaced by `to` for `Stretch`/
//! `Move`. The moved marker **is** the drag-target preview for those modes.
//! `Rotate`/`Scale`/`Mirror` keep their marker on the real handle and publish
//! the transformed geometry through `OverlayInputs::grip_ghost` instead (see
//! `input/grip_session.rs`), so the two preview channels never fight.
//!
//! ## Display limits: `GRIPOBJLIMIT` and locked layers
//!
//! Two rules decide whether the selection exposes handles at all, and both live
//! in `cad_app::grips`' pure `limit` module (`selection_exceeds_grip_limit` /
//! `grip_suppression`). This module only derives the counts and applies the
//! answer:
//!
//! * **object limit** — the persisted `view.grip.objLimit` preference (the
//!   AutoCAD `GRIPOBJLIMIT` system variable, default `100`, valid `0..=32767`,
//!   `0` = no limit). When the grip-eligible selection holds **more than** the
//!   limit, [`HostCore::grip_candidates`] returns nothing: no marker is drawn
//!   and no press can arm a drag. The limit counts the same selection the
//!   markers come from (current document, directly addressable, visible), so
//!   hidden or instance-path refs cannot suppress handles that would not exist.
//! * **locked layers** — a selected entity on a locked layer never exposes a
//!   grip: every grip write is refused by `cad-db` (`layer.locked`), so a marker
//!   for it could only promise an edit that must fail. In a **mixed** selection
//!   only the locked entities lose their handles; the others keep theirs, and
//!   unlocking the layer makes the handles reappear without touching the
//!   selection.
//!
//! Both rules are read-only: they filter the marker list and the arming path,
//! and they never change the selection, the drag rules, or a transaction/undo
//! entry. Nothing is written when a press lands on a suppressed selection — the
//! press simply stays available to the other gestures (box select/pan) exactly
//! as if the handle did not exist.

use super::*;
use crate::core::GripDrag;
use cad_app::grips::{
    grip_hit_planar, grips_for_entity, selection_exceeds_grip_limit, Grip, GripMode,
    GripSuppression, REASON_ZERO_DISPLACEMENT,
};
use cad_db::DbEntity;
include!("arm_grip.rs");
