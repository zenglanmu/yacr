//! The one-revision BIM write paths that create *and* delete `bim` blocks.
//!
//! [`super::edit`] documents the historical replace-only `apply_bim_updates`
//! contract: a property edit overwrites an existing side-table row, and the
//! importer builder is the only way a row is born. Architecture commands
//! (`WALL`, `LEVEL`, `GRID`, `ROOM`, …) need the missing half — a command that
//! inserts an entity **and** its BIM identity in one revision, and whose undo
//! removes both. This module owns that path.
//!
//! Both entry points funnel into the database's shared combined apply path
//! ([`cad_db::DrawingDatabase::apply_drawing_changes_combined`]) so identity,
//! layer-lock, geometry, display-state and table validation cannot diverge:
//!
//! * [`super::DrawingDatabase::apply_bim_patches`] applies reversible BIM rows
//!   only (an insert, a replace, or a delete) as **one** revision;
//! * [`super::DrawingDatabase::apply_entity_changes_with_bim`] applies an entity
//!   batch and its BIM rows as **one** revision, which is what lets one undo
//!   step carry both sides of a create.
//!
//! Neither path invents a row: an insert must name an entity that exists after
//! the batch, a delete must name a stored `bim` block, and every element row is
//! validated with the same budget/shape rules the reader enforces.

use cad_domain::*;

use super::{BimPatch, DrawingDatabase};
use crate::bim::{validate_element, BimElement, BIM_DANGLING_REFERENCE, BIM_INVALID};
use crate::change::ChangeSet;
use crate::entity::DbEntity;

impl DrawingDatabase {
    /// Apply reversible BIM rows (insert / replace / delete) as one revision.
    ///
    /// `patch.before`/`patch.after` select the stored side; `None` means the
    /// element has no `bim` block on that side. Nothing is staged when every
    /// patch is a no-op, so a repeated write never bumps the revision.
    pub fn apply_bim_patches(
        &mut self,
        reason: &str,
        transaction: TransactionId,
        patches: &[BimPatch],
    ) -> CadResult<ChangeSet> {
        let changes: Vec<(EntityId, Option<BimElement>)> = patches
            .iter()
            .filter(|patch| patch.before != patch.after)
            .map(|patch| (patch.id, patch.after.clone()))
            .collect();
        if changes.is_empty() {
            let revision = self.revision;
            return Ok(ChangeSet {
                database: self.id,
                before: revision,
                after: revision,
                transaction,
                reason: reason.to_string(),
                changes: Vec::new(),
                scope: crate::scope::ChangeScope::default(),
            });
        }
        self.apply_drawing_changes_combined(
            reason,
            transaction,
            &[],
            Vec::new(),
            &[],
            &[],
            &[],
            super::style_edit::StyleTableChanges::default(),
            &[],
            &changes,
            &[],
            super::EntityGeometryCheck::NewWrite,
        )
    }

    /// Apply an entity batch together with its BIM rows as **one** revision.
    ///
    /// This is the create/delete companion of
    /// [`Self::apply_drawing_changes`]: a command that inserts a solid and its
    /// `bim` block (or removes both) records one [`ChangeSet`] and one history
    /// step. A `bim` row may only be written for an entity that exists after the
    /// batch, and a row may only be removed when it is stored — the same
    /// post-batch consistency the reader demands.
    pub fn apply_entity_changes_with_bim(
        &mut self,
        reason: &str,
        transaction: TransactionId,
        entity_changes: Vec<(EntityId, Option<DbEntity>)>,
        bim_changes: &[(EntityId, Option<BimElement>)],
    ) -> CadResult<ChangeSet> {
        self.apply_drawing_changes_combined(
            reason,
            transaction,
            &[],
            entity_changes,
            &[],
            &[],
            &[],
            super::style_edit::StyleTableChanges::default(),
            &[],
            bim_changes,
            &[],
            super::EntityGeometryCheck::NewWrite,
        )
    }

    /// The same combined write used by history replay (stored rows are restored
    /// byte for byte, so geometry is not re-validated).
    ///
    /// History replay lives in `cad-app`, outside this crate, so the method is
    /// public; it is not a command surface (its geometry rule is the
    /// restore-stored one).
    pub fn replay_entity_changes_with_bim(
        &mut self,
        reason: &str,
        transaction: TransactionId,
        entity_changes: Vec<(EntityId, Option<DbEntity>)>,
        bim_changes: &[(EntityId, Option<BimElement>)],
    ) -> CadResult<ChangeSet> {
        self.apply_drawing_changes_combined(
            reason,
            transaction,
            &[],
            entity_changes,
            &[],
            &[],
            &[],
            super::style_edit::StyleTableChanges::default(),
            &[],
            bim_changes,
            &[],
            super::EntityGeometryCheck::RestoreStored,
        )
    }

    /// Validate one element row against the document's BIM budgets.
    ///
    /// Exposed so a command can refuse a draft before it stages anything; the
    /// write path validates again, so a refusal can never be bypassed.
    pub fn validate_bim_element_row(element: &BimElement) -> CadResult<()> {
        validate_element(element)
            .map_err(|error| CadError::InvalidInput(format!("{BIM_INVALID}: {error}")))
    }

    /// The stable marker a command reports when it names an entity with no row.
    pub fn bim_missing_marker() -> &'static str {
        BIM_DANGLING_REFERENCE
    }
}
