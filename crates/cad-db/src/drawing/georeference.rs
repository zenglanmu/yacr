//! The per-document georeference (`tables/georeference.json`, `.ymodel` minor
//! 117).
//!
//! One optional record mirrors the model-space `GeoData` object of an imported
//! DWG/DXF. A write replaces the whole slot as **one** revision and one
//! `TableKind::Georeference` dirty mark; clearing is the same path with `None`.
//! Undo history has no lane for this document setting yet (like project info
//! and the other side tables), so `apply_georeference` does not record an undo
//! step by itself; save/reopen carries the record through the ordinary
//! snapshot path.

use cad_domain::georeference::markers;
use cad_domain::{CadError, CadResult, GeoReference, Revision, TransactionId};

use super::DrawingDatabase;
use crate::scope::TableKind;
use crate::{ChangeScope, ChangeSet};

impl DrawingDatabase {
    /// The document's georeference, or `None` when none is stored.
    pub fn georeference(&self) -> Option<GeoReference> {
        self.georeference.clone()
    }

    /// Validate and apply a whole georeference slot as one revision.
    pub fn apply_georeference(
        &mut self,
        next: Option<GeoReference>,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        if let Some(georeference) = &next {
            georeference.validate()?;
        }
        if next == self.georeference {
            return Err(CadError::InvalidInput(format!(
                "{}: the write would not change the georeference",
                markers::GEOREFERENCE_NO_CHANGE
            )));
        }
        let before = self.revision;
        self.georeference = next;
        let after = Revision(before.0 + 1);
        self.revision = after;
        let mut scope = ChangeScope::default();
        scope.table(TableKind::Georeference);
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

    /// Clear the stored georeference as one revision.
    pub fn clear_georeference(
        &mut self,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        self.apply_georeference(None, transaction, reason)
    }
}

impl crate::DrawingDatabaseBuilder {
    /// Install the decoded georeference (a load path). `None` clears the slot.
    pub fn set_georeference(&mut self, georeference: Option<GeoReference>) -> CadResult<()> {
        if let Some(georeference) = &georeference {
            georeference.validate()?;
        }
        self.database.georeference = georeference;
        Ok(())
    }
}
