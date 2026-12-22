#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawingDatabase {
    /// Every field host row whose owning entity still exists, keyed by that entity.
    ///
    /// The rows are the persisted `tables/fields.json` model. A row whose host
    /// text was later edited or undone can be stale: callers that render or
    /// evaluate it reconcile it with the host's current text first
    /// ([`cad_domain::FieldRow::reconcile_with_text`]).
    ///
    /// A row whose host entity was removed (for example by undoing a `FIELD`
    /// creation) stays in the database so a redo restores the host together
    /// with its row, but it is not reported here and is never persisted:
    /// `crate::snapshot::field` skips host-less rows.
    pub fn fields(&self) -> BTreeMap<EntityId, cad_domain::FieldRow> {
        self.fields
            .iter()
            .filter(|(entity, _)| self.entities.contains_key(*entity))
            .map(|(entity, row)| (*entity, row.clone()))
            .collect()
    }

    /// One field host row, when the entity carries one.
    pub fn field_row(&self, entity: EntityId) -> Option<&cad_domain::FieldRow> {
        if !self.entities.contains_key(&entity) {
            return None;
        }
        self.fields.get(&entity)
    }

    /// Install or replace one field host row.
    pub fn set_field_row(&mut self, row: cad_domain::FieldRow) {
        self.fields.insert(row.entity, row);
    }

    /// Drop one field host row (the host was deleted or its field structure was
    /// removed by a text edit).
    pub fn remove_field_row(&mut self, entity: EntityId) -> Option<cad_domain::FieldRow> {
        self.fields.remove(&entity)
    }
}
