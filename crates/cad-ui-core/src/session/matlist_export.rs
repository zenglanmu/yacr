//! `MATLISTEXPORT <path.csv>`: write the document's material list to a CSV file.
//!
//! The destination is a typed argument (this build has no dialog), exactly like
//! `WELDCUTLISTEXPORT`. The session owns the grammar and the CSV derivation;
//! the host strategy owns the file (`HostResources::write_named_file`), so a
//! native carrier writes through `cad_platform::write_named_file` and a runtime
//! without a filesystem answers the stable `unsupported-runtime:
//! matlist-export` marker instead of claiming a write.
//!
//! The rows are the **same** derived rows the paper `MATLIST` table prints:
//! [`cad_app::material_list_rows`] over `drawing.materials()` (name, hex
//! colour, transparency percent, texture key). The CSV columns match that table
//! (`MATERIAL`, `COLOR`, `TRANSPARENCY`, `TEXTURE`); RFC 4180 quoting is applied
//! to every field through the shared `push_record` helper.
//!
//! Stable refusals (all before the write): `matlistexport.path` (missing or
//! not `.csv`), `matlistexport.no_materials` (no drawing or empty table),
//! `unsupported-runtime: matlist-export`, and `matlistexport.write_failed:
//! <reason>`. A successful export writes one file, reports the byte count on
//! the status line, records the command and never modifies the drawing. The
//! command is Work-only.

use std::path::Path;

use cad_app::{CommandId, ExtendedCommandId};
use cad_platform::NamedFileError;

use super::bom_export::push_record;
use super::diagnostics::cad_error_text;
use super::CadSession;

/// Parse `MATLISTEXPORT <path.csv>`: the whole trimmed remainder is the path.
pub fn parse_matlistexport_argument(argument: &str) -> Option<String> {
    let path = argument.trim();
    if path.is_empty() || path.contains('\0') {
        return None;
    }
    let extension = Path::new(path).extension()?.to_str()?;
    extension
        .eq_ignore_ascii_case("csv")
        .then(|| path.to_string())
}

/// The stable refusal for an argument outside the `MATLISTEXPORT` grammar.
pub fn matlistexport_path_reason(text: &str) -> String {
    format!(
        "matlistexport.path: `{}` has no destination path; MATLISTEXPORT needs one path ending in `.csv`",
        text.trim()
    )
}

impl CadSession {
    /// Apply one typed `MATLISTEXPORT <path.csv>` line.
    pub(super) fn matlist_export_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(path) = parse_matlistexport_argument(argument) else {
            return self.refuse_argument(matlistexport_path_reason(text));
        };
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::Extended(ExtendedCommandId::MatListExport))
        {
            return Err(cad_error_text(&error));
        }
        let csv = match self.matlist_export_csv() {
            Ok(csv) => csv,
            Err(reason) => return self.refuse_argument(reason),
        };
        if let Err(error) = self
            .core
            .resources
            .write_named_file(Path::new(&path), csv.as_bytes())
        {
            return self.refuse_argument(write_reason(&path, &error));
        }
        self.core.record_command("MATLISTEXPORT");
        *self.error.borrow_mut() = None;
        let line = format!(
            "MATLISTEXPORT: wrote {} bytes of CSV to {path}; the drawing was not modified",
            csv.len()
        );
        let _ = self.core.set_external_status(line);
        Ok(())
    }

    /// The document's material list as CSV: the paper table's rows.
    fn matlist_export_csv(&self) -> Result<String, String> {
        let controller = self.core.controller.borrow();
        let Some(drawing) = controller.drawing() else {
            return Err(
                "matlistexport.no_materials: no drawing is open; run MATLISTEXPORT with a \
                 document that has materials"
                    .to_string(),
            );
        };
        let rows = cad_app::material_list_rows(drawing.as_ref());
        if rows.is_empty() {
            return Err(
                "matlistexport.no_materials: the document has no material list; create materials \
                 with PAINT first"
                    .to_string(),
            );
        }
        let mut out = String::new();
        push_record(
            &mut out,
            &[
                "MATERIAL".to_string(),
                "COLOR".to_string(),
                "TRANSPARENCY".to_string(),
                "TEXTURE".to_string(),
            ],
        );
        for row in &rows {
            push_record(&mut out, row);
        }
        Ok(out)
    }
}

fn write_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => {
            "unsupported-runtime: matlist-export (this carrier has no writable filesystem)"
                .to_string()
        }
        other => format!("matlistexport.write_failed: {path}: {other}"),
    }
}
