#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawingDatabase {
    /// Every field host row, keyed by its owning entity.
    ///
    /// The rows are the persisted `tables/fields.json` model. A row whose host
    /// text was later edited or undone can be stale: callers that render or
    /// evaluate it reconcile it with the host's current text first
    /// ([`cad_domain::FieldRow::reconcile_with_text`]).
    pub fn fields(&self) -> &BTreeMap<EntityId, cad_domain::FieldRow> {
        &self.fields
    }

    /// One field host row, when the entity carries one.
    pub fn field_row(&self, entity: EntityId) -> Option<&cad_domain::FieldRow> {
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
