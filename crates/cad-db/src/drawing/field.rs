#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawingDatabase {
    /// The current text of one field host location, when the host still exists
    /// and has the shape the location names.
    ///
    /// * [`FieldHostKind::Entity`] — the `TEXT`/`MTEXT` body;
    /// * [`FieldHostKind::AttributeDefinition`] — an `ATTDEF`'s default value;
    /// * [`FieldHostKind::TableCell`] — the addressed `TABLE` cell's stored
    ///   text;
    /// * [`FieldHostKind::Attribute`] — the addressed `INSERT` attribute
    ///   value (the first instance of an MINSERT array carries the shared
    ///   values).
    pub(crate) fn current_field_host_text(
        &self,
        entity: EntityId,
        host: cad_domain::FieldHostKind,
    ) -> Option<String> {
        let stored = self.entity(entity)?;
        match host {
            cad_domain::FieldHostKind::Entity => match &stored.geometry {
                cad_domain::SemanticGeometry::Text { text, .. } => Some(text.clone()),
                _ => None,
            },
            cad_domain::FieldHostKind::AttributeDefinition => match &stored.geometry {
                cad_domain::SemanticGeometry::AttributeDefinition(definition) => {
                    Some(definition.default_value.clone())
                }
                _ => None,
            },
            cad_domain::FieldHostKind::TableCell { row, column } => match &stored.geometry {
                cad_domain::SemanticGeometry::Table(table) => {
                    table.cell(row, column).map(|cell| cell.text.clone())
                }
                _ => None,
            },
            cad_domain::FieldHostKind::Attribute { index } => match &stored.geometry {
                cad_domain::SemanticGeometry::Insert { attributes, .. } => {
                    attributes.get(index).map(|value| value.value.clone())
                }
                cad_domain::SemanticGeometry::Compound(parts) => {
                    parts.iter().find_map(|part| match part {
                        cad_domain::SemanticGeometry::Insert { attributes, .. } => {
                            attributes.get(index).map(|value| value.value.clone())
                        }
                        _ => None,
                    })
                }
                _ => None,
            },
        }
    }

    /// Every entity-host field row whose owning entity still exists, keyed by
    /// that entity.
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
            .filter(|((entity, host), _)| {
                *host == cad_domain::FieldHostKind::Entity && self.entities.contains_key(entity)
            })
            .map(|((entity, _), row)| (*entity, row.clone()))
            .collect()
    }

    /// Every field row at every host location (the entity's own text, an
    /// `ATTDEF` default value, a `TABLE` cell or an `INSERT` attribute value),
    /// keyed by `(entity, host)` and sorted by that key.
    ///
    /// Like [`Self::fields`], a row whose host entity no longer exists is not
    /// reported (it stays in the database so a redo can restore the host). A
    /// row whose host entity still exists but whose host text location changed
    /// shape (a removed cell, a removed attribute, an entity no longer a text
    /// host) is included: the export pass reconciles it against the current
    /// host text and reports a row it cannot write, never silently drops it.
    pub fn field_rows(
        &self,
    ) -> BTreeMap<(EntityId, cad_domain::FieldHostKind), cad_domain::FieldRow> {
        self.fields
            .iter()
            .filter(|((entity, _), _)| self.entities.contains_key(entity))
            .map(|(key, row)| (*key, row.clone()))
            .collect()
    }

    /// One entity-host field row, when the entity carries one.
    pub fn field_row(&self, entity: EntityId) -> Option<&cad_domain::FieldRow> {
        if !self.entities.contains_key(&entity) {
            return None;
        }
        self.field_row_at(entity, cad_domain::FieldHostKind::Entity)
    }

    /// One field row at an explicit host location on `entity`.
    pub fn field_row_at(
        &self,
        entity: EntityId,
        host: cad_domain::FieldHostKind,
    ) -> Option<&cad_domain::FieldRow> {
        if !self.entities.contains_key(&entity) {
            return None;
        }
        self.fields.get(&(entity, host))
    }

    /// The field rows of every `TABLE` cell on `table`, in `(row, column)` order.
    pub fn table_cell_field_rows(
        &self,
        table: EntityId,
    ) -> Vec<((usize, usize), cad_domain::FieldRow)> {
        let mut rows: Vec<((usize, usize), cad_domain::FieldRow)> = self
            .fields
            .iter()
            .filter_map(|((entity, host), row)| match host {
                cad_domain::FieldHostKind::TableCell { row: r, column: c }
                    if *entity == table && self.current_field_host_text(table, *host).is_some() =>
                {
                    Some(((*r, *c), row.clone()))
                }
                _ => None,
            })
            .collect();
        rows.sort_by_key(|((row, column), _)| (*row, *column));
        rows
    }

    /// The attribute-value field rows of `insert`, in attribute index order.
    pub fn insert_attribute_field_rows(
        &self,
        insert: EntityId,
    ) -> Vec<(usize, cad_domain::FieldRow)> {
        let mut rows: Vec<(usize, cad_domain::FieldRow)> = self
            .fields
            .iter()
            .filter_map(|((entity, host), row)| match host {
                cad_domain::FieldHostKind::Attribute { index }
                    if *entity == insert
                        && self.current_field_host_text(insert, *host).is_some() =>
                {
                    Some((*index, row.clone()))
                }
                _ => None,
            })
            .collect();
        rows.sort_by_key(|(index, _)| *index);
        rows
    }

    /// Install or replace one field host row at its host location.
    pub fn set_field_row(&mut self, row: cad_domain::FieldRow) {
        self.fields.insert((row.entity, row.host), row);
    }

    /// Drop one entity-host field row (the host was deleted or its field
    /// structure was removed by a text edit).
    pub fn remove_field_row(&mut self, entity: EntityId) -> Option<cad_domain::FieldRow> {
        self.remove_field_row_at(entity, cad_domain::FieldHostKind::Entity)
    }

    /// Drop one field row at an explicit host location.
    pub fn remove_field_row_at(
        &mut self,
        entity: EntityId,
        host: cad_domain::FieldHostKind,
    ) -> Option<cad_domain::FieldRow> {
        self.fields.remove(&(entity, host))
    }
}
