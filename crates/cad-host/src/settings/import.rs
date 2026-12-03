//! The import edge-segment budget (`import.maxMeshEdges`, ADR-0049 D5).
//!
//! The connector's reader has its own finite default; this preference is the
//! host-writable override for larger real models. It is **read-side policy**:
//! the format dispatch consults it before a document exists, so nothing here
//! writes `cad-db` or a document revision.
use super::*;

impl HostCore {
    /// The effective import limits every open uses.
    ///
    /// Only `max_mesh_edges` is host-configurable today; every other connector
    /// budget keeps its own reader default (`ImportLimits::default`), so this
    /// cannot silently tighten formats the preference does not describe.
    pub fn import_limits(&self) -> cad_app::import::ImportLimits {
        let max = self
            .viewer_config
            .borrow()
            .effective()
            .import
            .max_mesh_edges;
        cad_app::import::ImportLimits {
            max_mesh_edges: Some(max as usize),
            ..cad_app::import::ImportLimits::default()
        }
    }

    /// Install the effective limits on the controller the open funnel uses.
    pub(crate) fn install_import_limits(&self) {
        self.controller.borrow_mut().import_limits = self.import_limits();
    }

    /// Persist `import.maxMeshEdges`.
    ///
    /// The key table has already refused a value outside
    /// `cad_app::viewer_config::ImportConfig::RANGE`,
    /// so the number written is exactly what the schema validates back. A
    /// write applies to the **next** open (including one already in flight,
    /// because its request captured the limits at start); it never re-reads an
    /// open document.
    pub(super) fn apply_import_max_mesh_edges(&self, value: &CadSettingValue) -> CadResult<()> {
        let CadSettingValue::Number(segments) = value else {
            return Err(CadError::InvalidInput(SETTINGS_INVALID_VALUE.into()));
        };
        self.apply_user_preference_json(&format!(r#"{{"import":{{"maxMeshEdges":{segments}}}}}"#))?;
        self.install_import_limits();
        Ok(())
    }
}
