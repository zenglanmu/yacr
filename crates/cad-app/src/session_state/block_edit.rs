//! The bounded, session-only state of one block-definition edit (`BEDIT`).
//!
//! Split out of `session_state.rs` to keep that file inside the code-size
//! ceiling; the public path is `cad_app::session_state::BlockEditSession` (and
//! re-exported through `cad_app::BlockEditSession`).
//!
//! # What this is (and is not)
//!
//! A `BEDIT` session is **derived working state**, never a second drawing and
//! never a second block authority. The block definition, its member entities and
//! the model-space working copies all live in `cad-db`; this struct only
//! remembers *which* working copy belongs to which block member, which entity
//! ids existed when the edit began (so entities drawn during the session can be
//! told apart from pre-existing host objects) and the definition as it looked
//! when the editor opened. `BCLOSE SAVE` writes the block table through
//! [`cad_db::DrawingDatabase::apply_drawing_changes_with_blocks_and_display`],
//! the single block write path; `BCLOSE DISCARD` deletes the working copies.
//!
//! # Boundaries (v1)
//!
//! * One block definition per session; a second `BEDIT` while active is the
//!   named `bedit.already_editing` refusal.
//! * Every member of the definition is copied (a member hidden by an active
//!   dynamic-visibility state is copied and remains governed by the descriptor
//!   on save). There is no reference fade/lock in this build, so host objects
//!   and block instances stay visible and pickable.
//! * The session dies with the document (the host rebuilds the session on new
//!   content), and it is cleared by `BCLOSE SAVE|DISCARD`.

use std::collections::{BTreeMap, BTreeSet};

use cad_db::{BlockDefinition, BlockMetadata, EntityDisplayState};
use cad_domain::{BlockId, DocumentId, EntityId};

/// One original block member captured at `BEDIT` time.
///
/// `display` is the member's full display state (render attributes and
/// block/visibility membership) before the edit; it is recorded so an undo of a
/// save can restore a removed member exactly.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockEditMember {
    /// The block-space entity id of the member.
    pub original: EntityId,
    /// The display state the member had when the session began.
    pub display: EntityDisplayState,
}

/// The data of one active block-definition edit.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockEditActive {
    /// The open document this edit belongs to.
    pub document: DocumentId,
    /// The block definition being edited.
    pub block: BlockId,
    /// The resolved table name of the block (diagnostics only).
    pub block_name: String,
    /// The definition row exactly as it looked when the editor opened.
    ///
    /// `BCLOSE SAVE` refuses when the stored row no longer matches this
    /// snapshot (another command redefined the block while the session was
    /// active) instead of silently clobbering that write.
    pub definition: BlockDefinition,
    /// The stored name/base-point metadata captured at begin time.
    pub metadata: Option<BlockMetadata>,
    /// Working copy id → the block member it was copied from.
    pub clone_of: BTreeMap<EntityId, EntityId>,
    /// Every entity id that existed in the drawing when the editor opened.
    ///
    /// An informational snapshot of the begin state (tests and diagnostics).
    /// Adoption uses [`Self::next_entity_id`] instead: the allocator is
    /// monotonic, so every entity created while the session is active has an id
    /// at or above that watermark, while a row restored by UNDO/REDO during the
    /// session does not (it was allocated before the editor opened).
    pub preexisting: BTreeSet<EntityId>,
    /// The entity-id allocator watermark when the editor opened (before the
    /// working copies were allocated).
    ///
    /// `BCLOSE SAVE` adopts exactly the model-space entities whose id is at or
    /// above this watermark that are not working copies.
    pub next_entity_id: EntityId,
    /// The original members and their pre-edit display states.
    pub members: Vec<BlockEditMember>,
}

/// The session's block-definition edit state: at most one active edit.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BlockEditSession {
    active: Option<BlockEditActive>,
}

impl BlockEditSession {
    /// Whether a block-definition edit is active.
    pub fn is_active(&self) -> bool {
        self.active.is_some()
    }

    /// The active edit's data, if any.
    pub fn active(&self) -> Option<&BlockEditActive> {
        self.active.as_ref()
    }

    /// Mutable access to the active edit's data, if any.
    pub fn active_mut(&mut self) -> Option<&mut BlockEditActive> {
        self.active.as_mut()
    }

    /// Start a session (the caller has already validated it).
    pub(crate) fn begin(&mut self, active: BlockEditActive) {
        self.active = Some(active);
    }

    /// Clear the session; a no-op when none is active.
    pub(crate) fn clear(&mut self) {
        self.active = None;
    }

    /// The block member a working copy was extracted from, if it is a copy.
    pub fn clone_of(&self, clone: EntityId) -> Option<EntityId> {
        self.active.as_ref()?.clone_of.get(&clone).copied()
    }
}
