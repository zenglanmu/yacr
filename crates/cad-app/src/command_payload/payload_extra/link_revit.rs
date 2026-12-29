//! Typed payload of `LINKREVIT` / `LINKREVITMODEL`: link one Revit model
//! (`.rvt`/`.rte`) into the current drawing as a **real external reference**.
//!
//! The host reads the file bytes (this command never touches the filesystem,
//! so a browser/wasm carrier can refuse before sending anything); both the
//! source path and its bytes travel in this payload so the link keeps the
//! caller's spelling as its raw/resolved path and the importer can decode the
//! exact bytes the user selected.

/// Input of `LINKREVIT` / `LINKREVITMODEL`.
#[derive(Debug, Clone, PartialEq)]
pub struct LinkRevitCommand {
    /// The source path shown on the xref row and used to derive the unique
    /// `LINK_<stem>` reference name. The path is validated only (trimmed,
    /// non-empty, no control characters, `.rvt`/`.rte` extension); it is never
    /// opened or read here.
    pub path: String,
    /// The RVT/RTE file bytes read by the host. Empty bytes are refused; the
    /// bytes are fed to `cad_connector_rvt::RvtImporter` and an import result
    /// without drawable geometry is a refusal, never a linked empty model.
    pub bytes: Vec<u8>,
}
