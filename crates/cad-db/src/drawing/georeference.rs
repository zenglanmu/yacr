//! The per-document georeference (`tables/georeference.json`, `.ymodel` minor
//! 117).
//!
//! One optional record mirrors the model-space `GeoData` object of an imported
//! DWG/DXF. A write replaces the whole slot as **one** revision and one
//! `TableKind::Georeference` dirty mark; clearing is the same path with `None`.
//! Undo/redo replays the whole-slot before/after patch through the same apply
//! path ([`GeoReferencePatch`] / [`DrawingDatabase::apply_georeference_patches`]),
//! so `GEOGRAPHICLOCATION SET`/`RESET` is one history step that carries no
//! layer or entity rows. `apply_georeference` itself still records no history
//! entry (the command layer does, like the other document-setting lanes);
//! save/reopen carries the record through the ordinary snapshot path.

use cad_domain::georeference::markers;
use cad_domain::{CadError, CadResult, GeoReference, Revision, TransactionId};

use super::DrawingDatabase;
use crate::scope::TableKind;
use crate::{ChangeScope, ChangeSet};

/// A reversible georeference write (the whole optional slot).
#[derive(Debug, Clone, PartialEq)]
pub struct GeoReferencePatch {
    /// The slot before the write (`None` = no stored georeference).
    pub before: Option<GeoReference>,
    /// The slot after the write (`None` = cleared).
    pub after: Option<GeoReference>,
}

impl GeoReferencePatch {
    /// The inverse patch (undo/redo replay).
    pub fn inverse(&self) -> GeoReferencePatch {
        GeoReferencePatch {
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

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

    /// Apply one whole-slot georeference patch (the undo/redo replay path).
    ///
    /// Exactly one patch is accepted, its `before` side must equal the current
    /// slot (otherwise the history step is stale) and the write is one
    /// revision, like [`Self::apply_georeference`].
    pub fn apply_georeference_patches(
        &mut self,
        patches: &[GeoReferencePatch],
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        let [patch] = patches else {
            return Err(CadError::InvalidInput(
                "georeference.invalid_patch: a georeference step carries exactly one \
                 whole-slot patch"
                    .into(),
            ));
        };
        if patch.before != self.georeference {
            return Err(CadError::InvalidInput(
                "georeference.stale_patch: the patch's before slot is not the current one".into(),
            ));
        }
        self.apply_georeference(patch.after.clone(), transaction, reason)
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
