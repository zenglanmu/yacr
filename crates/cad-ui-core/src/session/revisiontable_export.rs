//! `REVISIONTABLEEXPORT <path.csv>`: write the document's revision rows to a
//! CSV file.
//!
//! The destination is a typed argument (this build has no dialog), exactly like
//! `MATLISTEXPORT`/`SHEETLISTEXPORT`. The session owns the grammar and the CSV
//! derivation; the host strategy owns the file (`HostResources::write_named_file`),
//! so a native carrier writes through `cad_platform::write_named_file` and a
//! runtime without a filesystem answers the stable `unsupported-runtime:
//! revision-table-export` marker instead of claiming a write.
//!
//! The header and rows are the **same** derivation the paper `REVISIONTABLE`
//! table prints: [`cad_app::revision_table_rows`] over `session.revisions`
//! (`REV`, `DESCRIPTION`, or the four-column `REV`/`DESCRIPTION`/`DATE`/
//! `APPROVED` form when any row carries a non-empty date or approver). RFC 4180
//! quoting is applied to every field through the shared `push_record` helper.
//!
//! Stable refusals (all before the write): `revisiontableexport.path` (missing
//! or not `.csv`), `revisiontableexport.no_revisions` (the document has no
//! revision row), `unsupported-runtime: revision-table-export`, and
//! `revisiontableexport.write_failed: <path>: <reason>`. A successful export
//! writes one file, reports the byte count on the status line, records the
//! command and never modifies the drawing. The command is Work-only.

use std::path::Path;

use cad_app::{CommandId, ExtendedCommandId};
use cad_platform::NamedFileError;

use super::bom_export::push_record;
use super::diagnostics::cad_error_text;
use super::CadSession;

/// Parse `REVISIONTABLEEXPORT <path.csv>`: the whole trimmed remainder is the
/// path.
pub fn parse_revisiontableexport_argument(argument: &str) -> Option<String> {
    let path = argument.trim();
    if path.is_empty() || path.contains('\0') {
        return None;
    }
    let extension = Path::new(path).extension()?.to_str()?;
    extension
        .eq_ignore_ascii_case("csv")
        .then(|| path.to_string())
}

/// The stable refusal for an argument outside the `REVISIONTABLEEXPORT`
/// grammar.
pub fn revisiontableexport_path_reason(text: &str) -> String {
    format!(
        "revisiontableexport.path: `{}` has no destination path; REVISIONTABLEEXPORT needs one path ending in `.csv`",
        text.trim()
    )
}

impl CadSession {
    /// Apply one typed `REVISIONTABLEEXPORT <path.csv>` line.
    pub(super) fn revisiontable_export_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let Some(path) = parse_revisiontableexport_argument(argument) else {
            return self.refuse_argument(revisiontableexport_path_reason(text));
        };
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::Extended(ExtendedCommandId::RevisionTableExport))
        {
            return Err(cad_error_text(&error));
        }
        let csv = match self.revisiontable_export_csv() {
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
        self.core.record_command("REVISIONTABLEEXPORT");
        *self.error.borrow_mut() = None;
        let line = format!(
            "REVISIONTABLEEXPORT: wrote {} bytes of CSV to {path}; the drawing was not modified",
            csv.len()
        );
        let _ = self.core.set_external_status(line);
        Ok(())
    }

    /// The document's revision rows as CSV: the paper table's rows.
    fn revisiontable_export_csv(&self) -> Result<String, String> {
        let controller = self.core.controller.borrow();
        let revisions = &controller.session.revisions;
        if revisions.is_empty() {
            return Err(
                "revisiontableexport.no_revisions: the document has no revision row to list; \
                 add one with REVISION ADD first"
                    .to_string(),
            );
        }
        let (headers, rows) = cad_app::revision_table_rows(revisions);
        let header_fields: Vec<String> = headers.iter().map(|h| h.to_string()).collect();
        let mut out = String::new();
        push_record(&mut out, &header_fields);
        for row in &rows {
            push_record(&mut out, row);
        }
        Ok(out)
    }
}

fn write_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => {
            "unsupported-runtime: revision-table-export (this carrier has no writable filesystem)"
                .to_string()
        }
        other => format!("revisiontableexport.write_failed: {path}: {other}"),
    }
}
