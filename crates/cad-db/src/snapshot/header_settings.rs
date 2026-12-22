//! Live-session overrides for the file-level header blocks.
//!
//! The session is the runtime owner of the named UCS table and the 17
//! file-level drawing settings (including the four stored-only Layer Settings),
//! and of the `MLSTYLE` multiline style table;
//! `DrawingDatabase` only carries the archive/import seed. `HostController`
//! therefore writes the session values into the snapshot header after the
//! database encode, through these methods, using the same codec the database
//! snapshot uses.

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

    /// Replace the header's `variables.multiline_styles` block with `styles`.
    ///
    /// The documented default table (`STANDARD` at spacing 1) removes the key
    /// (the opt-in rule), and every other table is validated before it is
    /// written, so a live session value can never produce an archive the
    /// decoder would refuse.
    pub fn set_multiline_styles(
        &mut self,
        styles: &crate::DocumentMultilineStyles,
    ) -> Result<(), SnapshotError> {
        if styles.is_default() {
            let map = variables_map(&mut self.header.variables)?;
            map.remove("multiline_styles");
            return Ok(());
        }
        styles.validate().map_err(|error| {
            SnapshotError::invalid(format!("document.json variables.multiline_styles: {error}"))
        })?;
        let value = variables::encode_multiline_styles(styles);
        variables_map(&mut self.header.variables)?.insert("multiline_styles".to_string(), value);
        Ok(())
    }

    /// Replace the header's `variables.layer_states` block with `states`.
    ///
    /// The empty store removes the key (the opt-in rule), and every non-empty
    /// block is validated before it is written, so a live session value can
    /// never produce an archive the decoder would refuse.
    pub fn set_layer_states(
        &mut self,
        states: &crate::DocumentLayerStates,
    ) -> Result<(), SnapshotError> {
        if states.is_default() {
            let map = variables_map(&mut self.header.variables)?;
            map.remove("layer_states");
            return Ok(());
        }
        states.validate().map_err(|error| {
            SnapshotError::invalid(format!("document.json variables.layer_states: {error}"))
        })?;
        let value = variables::encode_layer_states(states);
        variables_map(&mut self.header.variables)?.insert("layer_states".to_string(), value);
        Ok(())
    }

    /// Replace the header's `variables.page_setups` block with `setups`.
    ///
    /// The empty library removes the key (the opt-in rule), and every non-empty
    /// block is validated before it is written, so a live session value can
    /// never produce an archive the decoder would refuse.
    pub fn set_page_setups(
        &mut self,
        setups: &crate::DocumentPageSetups,
    ) -> Result<(), SnapshotError> {
        if setups.is_default() {
            let map = variables_map(&mut self.header.variables)?;
            map.remove("page_setups");
            return Ok(());
        }
        setups.validate().map_err(|error| {
            SnapshotError::invalid(format!("document.json variables.page_setups: {error}"))
        })?;
        let value = variables::encode_page_setups(setups);
        variables_map(&mut self.header.variables)?.insert("page_setups".to_string(), value);
        Ok(())
    }
}

fn variables_map(variables: &mut Value) -> Result<&mut Map<String, Value>, SnapshotError> {
    variables
        .as_object_mut()
        .ok_or_else(|| SnapshotError::invalid("document.json variables: expected a JSON object"))
}
