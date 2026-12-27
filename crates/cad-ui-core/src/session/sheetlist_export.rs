//! `SHEETLISTEXPORT <path.csv>`: write the document's sheet index to a CSV file.
//!
//! The destination is a typed argument (this build has no dialog), exactly like
//! `WELDCUTLISTEXPORT`. The session owns the grammar and the CSV derivation;
//! the host strategy owns the file (`HostResources::write_named_file`), so a
//! native carrier writes through `cad_platform::write_named_file` and a runtime
//! without a filesystem answers the stable `unsupported-runtime:
//! sheetlist-export` marker instead of claiming a write.
//!
//! The rows are the **same** derived rows the paper `SHEETLIST` table prints:
//! [`cad_app::sheet_list_rows`] over `drawing.layouts()` (1-based index, layout
//! name, paper entity count, sheet format token or empty). The CSV columns match
//! that table (`SHEET`, `NAME`, `ENTITIES`, `FORMAT`); RFC 4180 quoting is
//! applied to every field through the shared `push_record` helper.
//!
//! Stable refusals (all before the write): `sheetlistexport.path` (missing or
//! not `.csv`), `sheetlistexport.no_sheets` (no drawing or no paper layout),
//! `unsupported-runtime: sheetlist-export`, and `sheetlistexport.write_failed:
//! <reason>`. A successful export writes one file, reports the byte count on
//! the status line, records the command and never modifies the drawing. The
//! command is Work-only.

use std::path::Path;

use cad_app::{CommandId, ExtendedCommandId};
use cad_platform::NamedFileError;

use super::bom_export::push_record;
use super::diagnostics::cad_error_text;
use super::CadSession;

/// Parse `SHEETLISTEXPORT <path.csv>`: the whole trimmed remainder is the path.
pub fn parse_sheetlistexport_argument(argument: &str) -> Option<String> {
    let path = argument.trim();
    if path.is_empty() || path.contains('\0') {
        return None;
    }
    let extension = Path::new(path).extension()?.to_str()?;
    extension
        .eq_ignore_ascii_case("csv")
        .then(|| path.to_string())
}

/// The stable refusal for an argument outside the `SHEETLISTEXPORT` grammar.
pub fn sheetlistexport_path_reason(text: &str) -> String {
    format!(
        "sheetlistexport.path: `{}` has no destination path; SHEETLISTEXPORT needs one path ending in `.csv`",
        text.trim()
    )
}

impl CadSession {
    /// Apply one typed `SHEETLISTEXPORT <path.csv>` line.
    pub(super) fn sheetlist_export_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let Some(path) = parse_sheetlistexport_argument(argument) else {
            return self.refuse_argument(sheetlistexport_path_reason(text));
        };
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::Extended(ExtendedCommandId::SheetListExport))
        {
            return Err(cad_error_text(&error));
        }
        let csv = match self.sheetlist_export_csv() {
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
        self.core.record_command("SHEETLISTEXPORT");
        *self.error.borrow_mut() = None;
        let line = format!(
            "SHEETLISTEXPORT: wrote {} bytes of CSV to {path}; the drawing was not modified",
            csv.len()
        );
        let _ = self.core.set_external_status(line);
        Ok(())
    }

    /// The document's sheet index as CSV: the paper table's rows.
    fn sheetlist_export_csv(&self) -> Result<String, String> {
        let controller = self.core.controller.borrow();
        let Some(drawing) = controller.drawing() else {
            return Err(
                "sheetlistexport.no_sheets: no drawing is open; run SHEETLISTEXPORT with a \
                 document that has paper layouts"
                    .to_string(),
            );
        };
        let rows = cad_app::sheet_list_rows(drawing.as_ref());
        if rows.is_empty() {
            return Err(
                "sheetlistexport.no_sheets: the document has no paper layout to list".to_string(),
            );
        }
        let mut out = String::new();
        push_record(
            &mut out,
            &[
                "SHEET".to_string(),
                "NAME".to_string(),
                "ENTITIES".to_string(),
                "FORMAT".to_string(),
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
            "unsupported-runtime: sheetlist-export (this carrier has no writable filesystem)"
                .to_string()
        }
        other => format!("sheetlistexport.write_failed: {path}: {other}"),
    }
}
