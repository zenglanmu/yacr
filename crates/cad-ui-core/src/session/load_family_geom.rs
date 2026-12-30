//! `LOADFAMILYGEOM <path.rfa|.rvt>`: load one Revit family or model file's
//! **real geometry** into the open document as a local block definition plus
//! one model-space placement `INSERT`.
//!
//! The split mirrors the other user-named-file commands (`LOADFAMILY`,
//! `LINKREVIT`):
//!
//! * the **session** owns the typed path grammar (one trimmed `.rfa`/`.rvt`
//!   path with no control characters, case-insensitive extension), the
//!   Work-mode authorization gate, the host read through
//!   `HostResources::read_named_file` and the status/error channel; the session
//!   stays filesystem-free;
//! * the **command layer** feeds the host-read bytes to
//!   `cad_connector_rvt::RvtImporter` (when the `formats-rvt` feature is
//!   compiled) and merges the resulting `ImportedDrawing` into one local block
//!   definition plus one model-space `INSERT` in one revision and one undo step
//!   (`cad_app::Application::load_family_geom`). A metadata-only PartAtom or a
//!   geometry-less scaffold result is refused by name; no empty block is made.
//!
//! Stable refusals: `loadfamilygeom.path` (argument outside the grammar),
//! `unsupported-runtime: loadfamilygeom` (no filesystem), `loadfamilygeom.read:
//! cannot read <path>: <reason>`. Command-layer refusals surface on the shared
//! status channel verbatim (`loadfamilygeom.payload`, `loadfamilygeom.import`,
//! `loadfamilygeom.no_geometry`, ...). Success reports the app diagnostic
//! `loadfamilygeom.applied` and sets
//! `LOADFAMILYGEOM: loaded family geometry from <path>` on the shared status
//! line.

use std::path::Path;

use cad_app::{CommandId, CommandPayload, ExtendedCommandId};
use cad_platform::NamedFileError;

use super::diagnostics::cad_error_text;
use super::CadSession;

/// Stable selector for the family-geometry typed line (also the command-log name).
pub const LOADFAMILYGEOM_SELECTOR: &str = "LOADFAMILYGEOM";

fn has_family_geom_extension(path: &str) -> bool {
    let Some(extension) = Path::new(path).extension().and_then(|ext| ext.to_str()) else {
        return false;
    };
    extension.eq_ignore_ascii_case("rfa") || extension.eq_ignore_ascii_case("rvt")
}

/// Parse `LOADFAMILYGEOM <path.rfa|.rvt>`: the whole trimmed remainder is the
/// path (it may contain spaces, like `LOADFAMILY` and `LINKREVIT`).
pub fn parse_load_family_geom_argument(argument: &str) -> Option<String> {
    let path = argument.trim();
    if path.is_empty() || path.chars().any(char::is_control) || !has_family_geom_extension(path) {
        return None;
    }
    Some(path.to_string())
}

/// The stable refusal for an argument outside the `LOADFAMILYGEOM` grammar.
pub fn load_family_geom_path_reason(text: &str, selector: &str) -> String {
    format!(
        "loadfamilygeom.path: `{}` has no source path; {selector} needs one path ending in \
         `.rfa` or `.rvt` with no control characters",
        text.trim()
    )
}

fn load_family_geom_read_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => "\
unsupported-runtime: loadfamilygeom (this host has no filesystem for a user-named file; \
LOADFAMILYGEOM loads nothing)"
            .to_string(),
        NamedFileError::Missing(reason) | NamedFileError::Unreadable(reason) => {
            format!("loadfamilygeom.read: cannot read {path}: {reason}")
        }
    }
}

impl CadSession {
    /// Apply one typed `LOADFAMILYGEOM <path.rfa|.rvt>` line.
    pub(super) fn load_family_geom_argument(
        &self,
        selector: &str,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        if selector != LOADFAMILYGEOM_SELECTOR {
            return self.refuse_load_family_geom(load_family_geom_path_reason(text, selector));
        }
        let Some(path) = parse_load_family_geom_argument(argument) else {
            return self.refuse_load_family_geom(load_family_geom_path_reason(text, selector));
        };
        let command_id = CommandId::Extended(ExtendedCommandId::LoadFamilyGeom);
        if let Err(error) = self.core.controller.borrow().session.authorize(command_id) {
            return self.refuse_load_family_geom(cad_error_text(&error));
        }
        let bytes = match self.core.resources.read_named_file(Path::new(&path)) {
            Ok(bytes) => bytes.to_vec(),
            Err(error) => {
                return self.refuse_load_family_geom(load_family_geom_read_reason(&path, &error))
            }
        };
        self.core.record_command(selector);
        match self.core.command(
            command_id,
            CommandPayload::LoadFamilyGeom(cad_app::LoadFamilyGeomCommand {
                path: path.clone(),
                bytes,
            }),
        ) {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                let line = format!("{selector}: loaded family geometry from {path}");
                let _ = self.core.set_external_status(line);
                Ok(())
            }
            Err(error) => {
                let text = cad_error_text(&error);
                let _ = self.core.set_external_status(text.clone());
                *self.error.borrow_mut() = Some(text.clone());
                Err(text)
            }
        }
    }

    /// Refuse a family-geometry load and surface the reason on the shared
    /// status channel so a stale success notice cannot mask it.
    fn refuse_load_family_geom(&self, reason: String) -> Result<(), String> {
        let _ = self.core.set_external_status(reason.clone());
        self.refuse_argument(reason)
    }
}
