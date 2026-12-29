//! The live **grip session**: the hot grip set (one handle, or several added by
//! the host's `Shift`-click toggle) plus the mode state the five
//! `Stretch → Move → Rotate → Scale → Mirror` modes and their options live in.
//!
//! ## What a session is, and what it is not
//!
//! A **hot** grip is a handle the user has *selected* but not yet dragged. The
//! reference interaction is explicit that a click on a handle does not edit
//! anything: it makes the handle hot (it is then drawn in the hot colour), and
//! the pointer — or the keyboard — decides what happens next. Copying that split
//! is the whole point of this type: [`GripSession`] holds *session* state (which
//! handles are hot, which mode is active, whether Copy is on, where the base
//! point is) and **no geometry at all**. Nothing here opens a transaction, writes
//! an entity, bumps a revision or records an undo entry; a commit is the host's
//! job, through the ordinary command funnel (one command = one transaction = one
//! undo step).
//!
//! ## Multiple hot handles (`P1`)
//!
//! [`GripSet`] holds **every** hot handle (same entity or several entities), in
//! the order they became hot. A plain click opens a single-member set
//! ([`GripSession::new`]); the host's `Shift`-click policy adds or removes one
//! member through [`GripSession::add_hot`] / [`GripSession::remove_hot`] /
//! [`GripSession::toggle_hot`], and never through a second set rule. The first
//! member ([`GripSet::primary`]) is the **base** handle (`base_point` defaults to
//! it); removing the primary promotes the next member, and an empty set is the
//! host's signal to dismiss the session (this model itself never panics on an
//! empty set). A coincident vertex at another index is a distinct [`GripId`], so
//! it is a distinct member: the set is keyed by id, never by position.
//!
//! Window-selecting grips is **not** implemented (the reference interaction does
//! not offer it either); the only way to add a second hot member is the host's
//! explicit `Shift`-click toggle.
//!
//! ## Which modes can actually be committed
//!
//! The five modes are all *model* modes (the cycle, the options and the base
//! point are complete). Committing them is a different claim, and this module
//! states it once instead of letting the host, the status projection and the
//! menu each guess:
//!
//! * [`GripMode::Stretch`] — wired: the existing single-handle drag
//!   (`GripStretch`) already commits it. With **more than one** hot handle the
//!   same `GripStretch` command carries the extra hot ids (`others`) and moves
//!   every hot handle by the same displacement, addressed by its own
//!   `kind`/`index` (never by a position predicate), in one transaction / one
//!   undo step; a failed preflight writes nothing.
//! * [`GripMode::Move`] — wired: a real translation of the selection, through
//!   the existing `Move` command (one transaction for the whole selection); with
//!   `Copy` on, the same commit goes through the existing `Copy` command instead
//!   (the source is kept and one translated copy is added, still one
//!   transaction/undo step). It applies to the whole selection for any number of
//!   hot handles (the base defaults to the primary hot handle).
//! * [`GripMode::Rotate`] — wired: the whole selection rotates about the session
//!   base (`base → from` is the reference arm, see `grips::transform::rotate_angle`)
//!   through the existing `RotateEntities` command, whose `transform_selection`
//!   preflight refuses the whole selection before any transaction.
//! * [`GripMode::Scale`] — wired: the whole selection scales about the session
//!   base by the base→target XY distance in drawing units (see
//!   `grips::transform::scale_factor`) through `ScaleEntities`, with the same
//!   whole-selection preflight.
//! * [`GripMode::Mirror`] — wired: the axis is session base → drag target; the
//!   default **replaces** the sources (`erase_source = !copy`) and `Copy` keeps
//!   them, through `MirrorEntities` with the full `MirrorOptions` and the
//!   existing `mirror_geometry_with_options` preflight. The host writes the new
//!   entity ids back into the selection so no dead reference survives.
//!
//! Single-hot-only modes (`Rotate`/`Scale`/`Mirror`) are **not** wired for more
//! than one hot handle: a multi-hot commit in one of them refuses by name
//! ([`REASON_GRIP_MULTI_MODE_PENDING`]) rather than rotating/scaling/mirroring
//! only one handle's meaning. [`grip_mode_multi_is_wired`] /
//! [`GRIP_MODE_MULTI_WIRED`] is that answer next to the single-hot one.
//!
//! All five modes are wired for a single hot handle ([`GRIP_MODE_WIRED`] is all
//! `true`); the
//! pending answer ([`REASON_GRIP_MODE_PENDING`]) remains the capability answer
//! for a mode a host does not wire. A live ghost preview of the transformed
//! geometry is supplied separately by the host (`OverlayInputs::grip_ghost`) and
//! built read-only by `render_scene::grip_ghost_overlay`; the Rotate/Scale/Mirror
//! grip markers still stay on the real handle while the drag is armed, and the
//! ghost never replaces the release command's preflight or transaction.
//!
//! [`grip_mode_is_wired`] / [`GRIP_MODE_WIRED`] are that single answer, and every
//! consumer (the host commit path, `cad_status.gripSession`, the shortcut menu)
//! reads them.
//!
//! ## Copy and the base point
//!
//! `Copy` is a real option inside the mode state: the host toggles it. It is
//! wired for `Move` (the existing `Copy` command) and for `Mirror` (keep the
//! source: `erase_source = false`); `Mirror` with Copy off replaces the source.
//! Stretch's per-handle copy (duplicate the entity and stretch the copy) and the
//! Rotate/Scale copy forms are not wired: a commit with Copy on in `Stretch`,
//! `Rotate` or `Scale` refuses by name ([`REASON_GRIP_COPY_PENDING`]) instead of
//! silently editing the source. The base point is a real session value for
//! non-stretch modes: it defaults to the hot grip, can be armed for a point pick
//! ([`GripSession::begin_base_pick`]) and restored to the hot grip
//! ([`GripSession::reset_base_point`]). `Move`/`Rotate`/`Scale`/`Mirror` use it;
//! `Stretch` ignores it, exactly as the model has always stated.
//!
//! ## The two-level `Esc`
//!
//! The first `Esc` **ends the session** (hot grips, mode, copy and a picked base
//! point are all dropped); it does not cancel a tool and it never touches what
//! was already committed (each commit was its own transaction, so the edits are
//! ordinary undo entries). The second `Esc` is the ordinary cancel. The rule
//! lives here as [`GripSession::dismiss`]'s contract — the *state* half — while
//! the host decides which key press reaches it.

use cad_domain::Point3;

use super::mode::{GripBasePoint, GripMode, GripModeState};
use super::reason_unsupported_kind::{Grip, GripId};
include!("reason_grip.rs");
include!("session_holds.rs");
