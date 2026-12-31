#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawingDatabaseBuilder {
    /// Install one field host row (import path). A later row for the same
    /// entity and host location replaces the earlier one; the entity itself
    /// must exist by the time [`Self::finish`] runs or the import already
    /// failed elsewhere.
    pub fn push_field_row(&mut self, row: cad_domain::FieldRow) {
        self.database.fields.insert((row.entity, row.host), row);
    }

    /// Replace the whole field row table (tests and programmatic construction).
    pub fn set_field_rows(&mut self, rows: Vec<cad_domain::FieldRow>) {
        self.database.fields = rows
            .into_iter()
            .map(|row| ((row.entity, row.host), row))
            .collect();
    }
}
