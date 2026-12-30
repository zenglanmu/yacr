//! Typed payload of `LOADFAMILYGEOM <path.rfa|rvt>`: import one Revit
//! family/model file's real geometry into the current drawing as a local block
//! definition plus one model-space placement `INSERT`.
//!
//! The host reads the file bytes (this command never touches the filesystem,
//! so a browser/wasm carrier can refuse before sending anything); both the
//! source path and its bytes travel in this payload so the importer decodes the
//! exact bytes the user selected and the diagnostic names the user's path.

/// Input of `LOADFAMILYGEOM`.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadFamilyGeomCommand {
    /// The source path shown in diagnostics and used to derive the unique local
    /// block name (`FAMILY_<stem>`). The path is validated only (trimmed,
    /// non-empty, no control characters, `.rfa`/`.rvt` extension); it is never
    /// opened or read here.
    pub path: String,
    /// The `.rfa`/`.rvt` file bytes read by the host. Empty bytes are refused;
    /// the bytes are fed to `cad_connector_rvt::RvtImporter` and an import
    /// result without drawable geometry is a refusal, never an empty block.
    pub bytes: Vec<u8>,
}
