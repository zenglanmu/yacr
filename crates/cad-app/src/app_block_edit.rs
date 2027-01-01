//! `BEDIT` / `-BEDIT` / `BCLOSE`: the bounded block-definition editor.
//!
//! # What a session is
//!
//! `BEDIT <block-name>` opens one named block definition for editing. The
//! definition's member entities are copied into model space with fresh entity
//! ids (their geometry, layer and render attributes preserved) in **one
//! transaction / one undo step**; the copies live at their block-definition
//! coordinates (the placement is the identity, so no transform is applied) and
//! the selection becomes the copies. The session records the block id/name, the
//! definition snapshot, the copy → member map and the set of entity ids that
//! existed when the editor opened.
//!
//! While the session is active the user edits the working copies with the
//! ordinary commands: moving/editing a copy is written back to that member,
//! deleting a copy deletes the member, and every model-space entity newly
//! created during the session (its id is at or above the allocator watermark
//! recorded at begin time) is adopted as a new block member. A row restored by
//! UNDO/REDO during the session does not qualify (its id predates the
//! watermark), so an undo of an unrelated earlier erase never turns an old
//! object into a block member.
//!
//! `BCLOSE SAVE|DISCARD` closes the session:
//!
//! * `SAVE` writes the member rows, the adopted entities and the updated block
//!   row (member list, pruned dynamic-visibility descriptor) through
//!   [`cad_db::DrawingDatabase::apply_drawing_changes_with_blocks_and_display`]
//!   — the single block-table authority — deletes the working copies and clears
//!   the session, as one transaction / one undo step. Every `INSERT` of the block
//!   then draws the new definition (the entity rows are in the same `ChangeSet`,
//!   so the existing representation invalidation rebuilds the instances).
//! * `DISCARD` deletes the working copies (one transaction when there is
//!   anything to delete), leaves the block definition untouched and clears the
//!   session. Entities created during the session stay in model space; a
//!   working copy that is no longer a model-space row (for example moved into
//!   another block) is left alone.
//!
//! # Boundaries (v1, declared)
//!
//! * One block definition per session. A second `BEDIT` while active is
//!   `bedit.already_editing`; an active `REFEDIT` also blocks `BEDIT`
//!   (`bedit.refedit_active`) and vice versa (`refedit.block_edit_active`).
//! * The block is addressed **by name**: exact match first, then a
//!   case-insensitive match. No match is `bedit.unknown_block`, more than one
//!   match in the same phase is `bedit.ambiguous_block`. A bare `BEDIT` has no
//!   dialog in this build and is `bedit.needs_block` (it never guesses the first
//!   `INSERT` in the selection or the drawing).
//! * A block whose member is an `INSERT` of the block itself is refused
//!   (`bedit.self_reference`), as is a newly drawn self-reference on save
//!   (`bclose.self_reference`). A nested `INSERT` member is copied unchanged as
//!   a reference and moves back into the block as the same nested reference
//!   (one nesting level is preserved, never opened).
//! * Xref blocks are refused (`bedit.xref_block_unsupported`): editing the local
//!   merged copy would silently diverge from the referenced drawing.
//! * **Every** member of the definition is copied, including a member hidden by
//!   an active dynamic-visibility state; on save the member id keeps its
//!   descriptor membership, a removed member is pruned from the descriptor and
//!   an adopted entity is ungoverned (always visible). The read-only dynamic
//!   parameter descriptors are side-table data and stay attached to the block.
//! * There is no reference fade/lock or separate editor space: block instances
//!   and other host objects stay visible and selectable, and the instances keep
//!   drawing the previous definition until `SAVE`. A copy overlays model-space
//!   geometry at the definition's coordinates.
//! * A member's inverse-free geometry is written back unchanged in block
//!   coordinates; its layer, draw order (planned per scope, exactly as
//!   `REFCLOSE SAVE` does) and changed render attributes are written back. The
//!   member's block/visibility membership always stays the block's.
//! * The block row is compared with the definition snapshot on `SAVE`; a block
//!   redefined by another command while the editor was open is
//!   `bclose.block_changed` (nothing written; close with `DISCARD`).
//! * Closing the document (a host session rebuild) drops the session; the
//!   working copies are not deleted by this module in that case.
//! * Undo/redo reconciles a session whose working copies all vanished (for
//!   example undoing the `BEDIT` extraction): the stale session is dropped. The
//!   session itself is not undoable state, so undoing a `BCLOSE SAVE` restores
//!   the pre-save block row and the working copies in model space but never
//!   restores the active session.
//! * `BSAVE`/`BSAVEAS` keep their stable named refusals (`bsave.unsupported` /
//!   `bsaveas.unsupported`): saving a block without closing needs a second write
//!   path this build does not have.
//!
//! # Refusals (all before any write; no revision, no history)
//!
//! | code | meaning |
//! | --- | --- |
//! | `bedit.needs_block` | bare `BEDIT` / `-BEDIT`, or an empty name |
//! | `bedit.invalid_option` | a payload other than `BEdit(name)` |
//! | `bedit.invalid_name` | the name is multi-line or longer than the text limit |
//! | `bedit.already_editing` | a block edit is already active |
//! | `bedit.refedit_active` | a `REFEDIT` session is active |
//! | `bedit.unknown_block` | no block of that name |
//! | `bedit.ambiguous_block` | several blocks match the name in the same phase |
//! | `bedit.xref_block_unsupported` | the block belongs to an external reference |
//! | `bedit.self_reference` | the block already contains a reference to itself |
//! | `bedit.clone_failed` | a member is missing or cannot be copied |
//! | `bedit.order_exhausted` | the planned model draw order would overflow `i64` |
//! | `bclose.needs_option` | bare `BCLOSE` |
//! | `bclose.invalid_option` | a payload other than `BClose(option)` |
//! | `bclose.no_session` | no active block edit (or one for another document) |
//! | `bclose.block_missing` | the edited block no longer exists |
//! | `bclose.block_changed` | the definition changed while the editor was open |
//! | `bclose.clone_failed` | a working copy or member is not in the expected space |
//! | `bclose.self_reference` | an adopted entity is a reference to the edited block |
//! | `bclose.order_exhausted` | the planned block draw order would overflow `i64` |
//! | `bedit.save_blocked` | `SAVE` requested while a block edit is active |
//!
//! `BCLOSE SAVE|DISCARD` is a typed argument form of the selector; an option
//! outside that grammar is refused by the session argument layer
//! (`bclose.invalid_option`).

#![allow(unused_imports, unused_macros)]
use super::*;

mod begin;
mod close;

/// A `bedit.*` / `bclose.*` refusal: `InvalidInput` carrying its stable code.
pub(crate) fn invalid(prefix: &str, code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{prefix}.{code}: {detail}"))
}

impl Application {
    /// Route one of the three block-definition editor selectors.
    pub(crate) fn block_edit_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        match command.id {
            CommandId::BlockEdit | CommandId::DashBlockEdit => self.bedit_begin(session, command),
            CommandId::BlockEditorClose => self.bclose(session, command),
            other => Err(CadError::Invariant(format!(
                "{other:?} is not a block-editor command"
            ))),
        }
    }

    /// Drop a block-edit session the drawing no longer backs (undo/redo removed
    /// every working copy).
    ///
    /// The session is derived state, so this is a reconciliation, not a write:
    /// no transaction, no revision, no history entry. A session with at least
    /// one surviving copy stays active — the user may still save or discard it.
    /// An empty block starts with no copies and is never reconciled away.
    pub(crate) fn reconcile_block_edit(&self, session: &mut SessionState) {
        let Some(active) = session.block_edit.active() else {
            return;
        };
        if active.clone_of.is_empty() {
            return;
        }
        let Some(document) = self.workspace.documents.get(&session.document) else {
            return;
        };
        let stale = active
            .clone_of
            .keys()
            .all(|id| document.drawing.entity(*id).is_none());
        if !stale {
            return;
        }
        session.block_edit.clear();
    }
}
