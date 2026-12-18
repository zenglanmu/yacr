//! Live-session overrides for the file-level header blocks.
//!
//! The session is the runtime owner of the named UCS table and the 13
//! file-level drawing settings; `DrawingDatabase` only carries the
//! archive/import seed. `HostController` therefore writes the session values
//! into the snapshot header after the database encode, through these two
//! methods, using the same codec the database snapshot uses.

use serde_json::{Map, Value};

use super::variables;
use super::SnapshotError;
use crate::{DocumentFileSettings, DocumentSnapshot, NamedUcsEntry};

impl DocumentSnapshot {
    /// Replace the header's `variables.file_settings` block with `settings`.
    ///
    /// A default settings value removes the key (the opt-in rule), and every
    /// non-default block is validated before it is written.
    pub fn set_file_settings(
        &mut self,
        settings: &DocumentFileSettings,
    ) -> Result<(), SnapshotError> {
        if settings.is_default() {
            let map = variables_map(&mut self.header.variables)?;
            map.remove("file_settings");
            return Ok(());
        }
        settings.validate().map_err(|error| {
            SnapshotError::invalid(format!("document.json variables.file_settings: {error}"))
        })?;
        let value = variables::encode_file_settings(settings);
        variables_map(&mut self.header.variables)?.insert("file_settings".to_string(), value);
        Ok(())
    }

    /// Replace the header's `variables.named_ucs` block with `rows`.
    ///
    /// An empty table removes the key, so a document with no named UCS keeps
    /// the pre-settings header bytes.
    pub fn set_named_ucs(&mut self, rows: &[NamedUcsEntry]) -> Result<(), SnapshotError> {
        if rows.is_empty() {
            let map = variables_map(&mut self.header.variables)?;
            map.remove("named_ucs");
            return Ok(());
        }
        crate::drawing::validate_named_ucs(rows).map_err(|error| {
            SnapshotError::invalid(format!("document.json variables.named_ucs: {error}"))
        })?;
        let value = variables::encode_named_ucs(rows)?;
        variables_map(&mut self.header.variables)?.insert("named_ucs".to_string(), value);
        Ok(())
    }
}

fn variables_map(variables: &mut Value) -> Result<&mut Map<String, Value>, SnapshotError> {
    variables
        .as_object_mut()
        .ok_or_else(|| SnapshotError::invalid("document.json variables: expected a JSON object"))
}
