//! `REFEDIT` / `-REFEDIT` / `REFSET` / `REFCLOSE`: the bounded 2D in-place
//! block-reference edit session.
//!
//! # What a session is
//!
//! `REFEDIT` takes exactly one selected, directly addressable **model-space**
//! `INSERT` whose placement is a similarity (uniform scale `> 0`, rotation,
//! translation; positive determinant). Every visible member of that INSERT's
//! block definition is cloned into model space with the placement transform
//! baked in (fresh ids, the member's layer and render attributes preserved) in
//! **one transaction / one undo step**, and the source INSERT is hidden through
//! the existing session hidden set so it is not drawn twice. The selection
//! becomes the extracted clones and the session records the clone → member map.
//!
//! `REFSET ADD|REMOVE` (bare `REFSET` = `ADD`) only edits the session working
//! set: no drawing write, no revision, no history. `ADD` may add plain host
//! objects; on save they move into the block definition. `REMOVE` drops an entry
//! from the working set: its original member is deleted from the block on save
//! while the model-space copy stays as an ordinary host object.
//!
//! `REFCLOSE SAVE|DISCARD` closes the session:
//!
//! * `SAVE` inverse-transforms every working clone back into block coordinates
//!   and writes the **one** block row plus the member updates/inserts/deletes and
//!   the clone deletions through
//!   [`cad_db::DrawingDatabase::apply_drawing_changes_with_blocks`] — the single
//!   block-table authority — as one transaction / one undo step. The source
//!   INSERT is unhidden again.
//! * `DISCARD` deletes every extracted clone (one transaction) and leaves the
//!   block definition untouched.
//!
//! # Boundaries (v1, declared)
//!
//! * One source INSERT, one block definition. A second `REFEDIT` while active is
//!   `refedit.active`.
//! * Only **visible** members are extracted (the `NCOPY`/`EXPLODE` rule); a
//!   member hidden by an active dynamic-visibility state has no clone and is left
//!   untouched by a save, exactly as the descriptor names it. If a removed member
//!   leaves the block, it is pruned from the descriptor too (member-id keys never
//!   dangle); an added member is ungoverned and therefore always visible.
//! * **No reference fade / no reference lock**: this build has no such display
//!   concept, so other host objects stay visible and selectable during a session.
//!   `REFSET ADD` is the explicit way to pull one into the working set.
//! * `SAVE` writes each member's inverse-transformed **geometry**, its **layer**,
//!   its **draw order** and any changed **render attributes** (color / linetype /
//!   lineweight / transparency) back. Draw order is planned per scope: a clone's
//!   model-space order only permutes the member slots it already occupies, so an
//!   untouched member never moves and a hidden (governed) member keeps its slot.
//!   The member's block/visibility membership always stays the block's, never the
//!   clone's.
//! * A nested INSERT member keeps its own block reference: extraction composes
//!   the source placement onto its transform and save composes the exact inverse
//!   back, so one nested level is preserved as a reference (it is never opened).
//!   A *block-instance-member selection* (opening a nested reference) is the
//!   named `refedit.nested` refusal, never a silent top-level pick.
//! * Only the 2D geometry kinds `cad_db::transform_geometry` can represent under
//!   a similarity are extractable; anything else is `refedit.clone_failed`
//!   **before** any write (all-or-nothing).
//! * Closing the document (a host session rebuild) drops the session; the
//!   extracted clones are not deleted by this module in that case.
//! * Undo/redo reconciles a session whose extracted clones all vanished (for
//!   example undoing the `REFEDIT` extraction): the stale session is dropped and
//!   the source INSERT unhidden. The session itself is not undoable state, so an
//!   undo never *restores* an active session.
//!
//! # Refusals (all before any write; no revision, no history)
//!
//! | code | meaning |
//! | --- | --- |
//! | `refedit.active` | a session is already active |
//! | `refedit.selection` | not exactly one directly addressable model-space entity |
//! | `refedit.nested` | the selected object is a block-instance member (a nested reference) |
//! | `refedit.not_insert` | the selected entity is not an `INSERT` |
//! | `refedit.non_uniform` | the placement is mirrored, non-uniform, degenerate or non-finite |
//! | `refedit.block_missing` | the INSERT names a block this drawing does not have |
//! | `refedit.clone_failed` | a member cannot be represented under the similarity |
//! | `refedit.order_exhausted` | the planned block draw order would overflow `i64` |
//! | `refedit.no_session` | `REFSET`/`REFCLOSE` with no active session |
//! | `refedit.selection_empty` | `REFSET` with an empty selection |
//! | `refset.invalid_option` | `REFSET` with a non-option payload |
//! | `refclose.needs_option` | bare `REFCLOSE` |
//! | `refclose.invalid_option` | `REFCLOSE` with a non-option payload |
//! | `refedit.save_blocked` | `SAVE` requested while a session is active (session guard) |
//!
//! `REFSET ADD|REMOVE` / `REFCLOSE SAVE|DISCARD` are typed argument forms of the
//! two selectors; an option outside those grammars is refused by the session
//! argument layer (`refset.invalid_option` / `refclose.invalid_option`).

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::{class_name, next_transaction_id};
use cad_db::{
    transform_geometry, BlockDefinition, BlockPatch, BlockRow, DbEntity, EntityDisplayState,
    EntityRenderAttributes,
};
use cad_history::{DrawingPatch, DrawingUndoRecord};
use std::collections::{BTreeMap, BTreeSet};

/// `REFSET ADD|REMOVE` and `REFCLOSE SAVE|DISCARD` live in sibling modules so
/// this file stays inside the code-size ceiling.
mod close;
mod similarity_inverse;
mod similarity_tolerance;
mod working_set;
pub(crate) use close::planned_member_draw_orders;
pub(crate) use similarity_inverse::{
    capture_before, expected_block_members, patches_after, require_none, similarity_inverse,
    CapturedChange,
};
pub(crate) use similarity_tolerance::{
    invalid, is_finite_transform, place_in_block_space, place_in_model_space, SIMILARITY_TOLERANCE,
};
