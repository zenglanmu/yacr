//! Host-side **grip session**: the click that makes a handle hot, the
//! `Space`/`Enter` mode cycle, the `Copy`/`Base point` options, the two-level
//! `Esc`, and the five-mode commit (`Stretch`, `Move`, `Rotate`, `Scale`,
//! `Mirror`; Copy on `Move`/`Mirror`).
//!
//! This is the host half of `cad_app::grips::session`. The model owns what a
//! session *is* ([`GripSession`], the hot set, the mode state, which modes are
//! wired); this module owns the three things only a host can decide:
//!
//! ## 1. A click makes a handle hot instead of writing
//!
//! [`HostCore::arm_grip_at`] still arms a drag on the press (the press is the
//! one gesture arbiter, see `input/grip_drag.rs`). What changes is the **release**:
//! [`HostCore::commit_grip_drag`] compares the release with the press and, when
//! the pointer never crossed `DRAG_THRESHOLD_LOGICAL_PX`, it **writes nothing**
//! and opens a session on that handle instead ([`HostCore::begin_grip_session`]).
//! The handle is then hot: it is drawn in the hot colour by the same marker
//! overlay, `Space`/`Enter` cycle it, and a later drag of the same handle commits
//! in the active mode. A drag that did cross the threshold commits exactly as
//! before (one `GripStretch`), so the existing drag contract is untouched.
//!
//! Both paths still set the click-suppression latch: a click on a handle must not
//! also re-select the entity (which would clear the very selection the grips come
//! from).
//!
//! ## `Shift`-click toggles additional hot handles
//!
//! With a session **open**, a `Shift` + primary click on a handle of the
//! selection toggles that handle in the hot set: an absent handle is added
//! ([`HostCore::toggle_grip_session`]) and an already hot one is removed. The
//! toggle is keyed by `GripId` only, so several handles of the same entity (and
//! handles of different selected entities) can be hot at once; a coincident
//! vertex at another index is a different id. Removing the primary handle
//! promotes the next member as the base, and removing the last hot handle ends
//! the session. **With no session open**, `Shift` + click keeps its ordinary
//! selection semantics: the press does not arm a grip drag and no session is
//! opened, so the selection adjust or toggle the chrome sends runs unchanged.
//! Window-selecting handles is not implemented (the reference interaction does
//! not offer it either).
//!
//! ## 2. `Space`/`Enter` cycle the mode; the cycle is never blocked
//!
//! [`HostCore::cycle_grip_mode`] is what `InteractionRequest::Confirm` becomes
//! while a session is hot (the same request Enter already sends; the chrome maps
//! `Space` to it too). It advances `Stretch → Move → Rotate → Scale → Mirror →
//! Stretch …` and writes **nothing**: no transaction, no revision, no undo entry,
//! and no command trace. Copy and a picked base point survive the step, because
//! they are options beside the mode rather than modes.
//!
//! ## 3. Two levels of `Esc`
//!
//! The first `Esc` ([`HostCore::dismiss_grip_session`]) ends the session — hot
//! handles, mode, Copy and a picked base point are dropped — and **keeps every
//! committed edit**, because each commit was its own transaction and therefore its
//! own undo entry. It does not cancel a tool. The second `Esc` is the ordinary
//! cancel, which is `InteractionRequest::Cancel`'s existing behaviour. The host
//! applies that ordering in `input/interaction/arms.rs`.
//!
//! ## 4. `Copy` and the base point are real options
//!
//! [`HostCore::toggle_grip_copy`] flips the session's `Copy` option (key `C` /
//! the shortcut menu's `Copy` row, sent as the `GRIPCOPY` selector) and writes
//! nothing. On a `Move` commit it switches the one command: `CopyEntities` with
//! the same `Copy { refs, delta }` payload the `COPY` command already uses, so
//! the source selection stays, one translated copy is inserted, and the edit is
//! still one transaction / one undo step. On a `Mirror` commit it chooses the
//! source policy: `Copy` off **replaces** the source (`erase_source = true`),
//! `Copy` on keeps it (`erase_source = false`). `Copy` is wired for `Move` and
//! `Mirror`; a `Stretch`, `Rotate` or `Scale` commit with Copy on refuses by
//! name (`grip.copy_pending`) instead of silently editing the source.
//!
//! [`HostCore::grip_base_point_option`] is the `Base point` option (key `B` /
//! the shortcut menu's `Base point` row, sent as `GRIPBASE`). With the default
//! selected-grip base it arms a pick: the next primary click resolves the world
//! point through the capture path's own snap/constrained-point pipeline (the same
//! one the drag target uses, with no `ORTHO` previous point) and stores it as the
//! session base. With a picked base it restores the selected grip. `Stretch`
//! ignores the base point entirely (it is a per-handle edit), so a picked base
//! never changes what a stretch drag writes.
//!
//! ## Committing: all five modes are real; only their Copy forms differ
//!
//! * `Stretch` — the existing drag commit (`GripStretch`, one transaction).
//!   With more than one hot handle the same command moves every hot handle by
//!   the drag displacement, each addressed by its own `kind`/`index` (a
//!   coincident vertex at another index is untouched), still one transaction /
//!   one undo entry with the whole preflight before the transaction.
//! * `Move` — [`HostCore::commit_grip_session_move`] translates the **whole
//!   selection** by `target - base` through the ordinary `Move` command: one
//!   transaction, one undo entry, and `transform_selection`'s own preflight
//!   refuses the whole command (writing nothing) when a selected entity cannot be
//!   transformed exactly. With `Copy` on it sends the same `refs`/`delta` to the
//!   ordinary `Copy` command instead (one transaction, one undo entry, source
//!   retained).
//! * `Rotate` — the whole selection rotates about the session base by the pure
//!   `grips::transform::rotate_angle(base, from, target)` through `RotateEntities`
//!   (one transaction / one undo entry, whole-selection preflight). A zero angle
//!   is a no-op with no transaction; `Copy` is refused by name.
//! * `Scale` — the whole selection scales about the session base by the pure
//!   `grips::transform::scale_factor(base, target)` (base→target XY distance in
//!   drawing units) through `ScaleEntities` (one transaction / one undo entry,
//!   whole-selection preflight). A zero or identity factor is a no-op with no
//!   transaction; `Copy` is refused by name.
//! * `Mirror` — the axis is session base → drag target; `MirrorOptions` carries
//!   `erase_source = !copy`, `mirrortext` from the session's `MIRRORTEXT`, and
//!   `MirrorEntities` runs the existing `mirror_geometry_with_options` preflight
//!   **before** its transaction, so a `Shape`/`Opaque`/`Compound` selection is
//!   refused by name with nothing written. On success the new entity ids are
//!   written back into the selection (no dead refs when the source was erased).
//!   A zero-length axis is a no-op with no transaction.
//!
//! All five modes are wired (`GRIP_MODE_WIRED` is all `true`); the pending
//! refusal (`grip.mode_pending`) remains for a mode a host does not wire. A live
//! ghost preview of the geometry a hot-session drag would commit is fed through
//! [`HostCore::grip_ghost_preview`] into the transient overlay; the
//! Rotate/Scale/Mirror grip markers still do not move while the drag is armed
//! (see `grip_marker_positions`), and the ghost never writes the database.
//!
//! **Multi-hot scope**: `Stretch` and `Move` are wired for multiple hot handles;
//! `Rotate`, `Scale` and `Mirror` are single-hot only, so a multi-hot drag in one
//! of them refuses by name (`grip.multi_mode_pending`) with nothing written.
//! A multi-hot `Stretch` drag publishes no ghost (the single-handle ghost would
//! promise only one handle's move) and a multi-hot transform publishes none
//! either; `Move` keeps its whole-selection ghost.
//!
//! Nothing here re-derives geometry: the mode answer comes from `cad_app`, the
//! commit goes through the command funnel, and the selection is the session's own.

use super::*;
use crate::core::GripDrag;
use cad_app::grips::{
    grip_mode_is_wired, grips_for_entity, mirror_axis_is_degenerate, rotate_angle, rotate_is_noop,
    scale_factor, scale_is_noop, Grip, GripMode, GripSession, REASON_GRIP_COPY_PENDING,
    REASON_GRIP_MODE_PENDING, REASON_GRIP_MULTI_MODE_PENDING, REASON_NON_FINITE_TARGET,
    REASON_STALE_HANDLE,
};
use cad_app::render_scene::GripGhostPreview;
use cad_domain::EntityId;

impl HostCore {}
include!("grip_session_active.rs");
include!("commit_grip.rs");
include!("point_finite.rs");
