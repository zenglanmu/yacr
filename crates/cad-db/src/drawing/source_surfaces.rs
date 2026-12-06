//! The imported source-surface table (`tables/source-views.json`, minor 58).
//!
//! The rows are document content: they are held on [`DrawingDatabase`], written
//! only when the table holds a row, and never invent a camera. The importer
//! installs the table before the document is delivered to the session; there is
//! no editing command, so no revision/undo entry is recorded here.

use cad_domain::{CadResult, SourceSurfaceTable};

use super::DrawingDatabase;

impl DrawingDatabase {
    /// The document's imported source views/sheets/viewports.
    pub fn source_surfaces(&self) -> &SourceSurfaceTable {
        &self.source_surfaces
    }

    /// Install the imported source-surface table (a load/import path).
    ///
    /// Every row is validated once more so a hand-built table cannot bypass the
    /// codec's rules.
    pub fn set_source_surfaces(&mut self, table: SourceSurfaceTable) -> CadResult<()> {
        for row in table.rows() {
            row.validate()?;
        }
        self.source_surfaces = table;
        Ok(())
    }

    /// Clear one source row's restore link when the named view could not be
    /// created (a camera that failed validation).
    pub fn clear_source_restore(&mut self, id: u64) {
        self.source_surfaces.clear_restore(id);
    }
}

impl crate::DrawingDatabaseBuilder {
    /// Install the decoded source-surface table (a load path).
    pub fn set_source_surfaces(&mut self, table: SourceSurfaceTable) -> CadResult<()> {
        for row in table.rows() {
            row.validate()?;
        }
        self.database.source_surfaces = table;
        Ok(())
    }
}
