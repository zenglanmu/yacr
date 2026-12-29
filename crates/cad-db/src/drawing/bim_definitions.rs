//! Whole-table write path for shared BIM definitions (`tables/bim-definitions.json`).
//!
//! `LOADFAMILY`/`LOADFAMILYTYPE` merge one family's type rows into the open
//! document's definition table. The table is small and keyed by its composite
//! id, so a before/after document patch ([`BimDefinitionsPatch`]) mirrors
//! [`super::MaterialPatch`]: undo/redo replays the whole table through the same
//! validated write path, and the command commits one revision/one undo step.

use cad_domain::{CadError, CadResult, Revision, TransactionId};

use super::DrawingDatabase;
use crate::bim::{validate, BimDefinitions};
use crate::scope::TableKind;
use crate::{ChangeScope, ChangeSet};

/// Stable refusal when a definitions write would not change the stored table.
pub const BIM_DEFINITIONS_NO_CHANGE: &str = "bim.definitions.no_change";

/// A reversible definition-table write: the whole table before and after.
#[derive(Debug, Clone, PartialEq)]
pub struct BimDefinitionsPatch {
    /// The table before the write.
    pub before: BimDefinitions,
    /// The table after the write.
    pub after: BimDefinitions,
}

impl BimDefinitionsPatch {
    /// The inverse patch (undo/redo replay).
    pub fn inverse(&self) -> BimDefinitionsPatch {
        BimDefinitionsPatch {
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

impl DrawingDatabase {
    /// Validate and apply a whole BIM definition table as one revision.
    ///
    /// The shape, row/string/pset budgets, encoded-size budget and every
    /// element's level/type/material reference are checked against the current
    /// element rows; nothing is truncated. A table equal to the stored one is
    /// refused with [`BIM_DEFINITIONS_NO_CHANGE`], so a no-op never bumps the
    /// revision. The returned [`ChangeSet`] has no object changes; its scope
    /// marks `tables/bim-definitions.json` dirty.
    pub fn apply_bim_definitions(
        &mut self,
        next: BimDefinitions,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        validate(&next, &self.bim_elements)
            .map_err(|error| CadError::InvalidInput(error.to_string()))?;
        if next == self.bim_definitions {
            return Err(CadError::InvalidInput(format!(
                "{BIM_DEFINITIONS_NO_CHANGE}: the write would not change the definition table"
            )));
        }
        let before = self.revision;
        self.bim_definitions = next;
        let after = Revision(before.0 + 1);
        self.revision = after;
        let mut scope = ChangeScope::default();
        scope.table(TableKind::BimDefinitions);
        Ok(ChangeSet {
            database: self.id,
            before,
            after,
            transaction,
            reason: reason.to_string(),
            changes: Vec::new(),
            scope,
        })
    }
}
