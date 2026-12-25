//! `WELDCUTLISTEXPORT <path.csv>`: write the document's weldment cut list to a
//! CSV file.
//!
//! The destination is a typed argument (this build has no dialog), exactly like
//! `BOMEXPORT`. The session owns the grammar and the CSV derivation; the host
//! strategy owns the file (`HostResources::write_named_file`), so a native
//! carrier writes through `cad_platform::write_named_file` and a runtime without
//! a filesystem answers the stable `unsupported-runtime:
//! weld-cutlist-export` marker instead of claiming a write.
//!
//! The rows are the **same** derived rows the paper `WELDCUTLIST` table prints:
//! [`cad_app::weldment_cut_rows`] grouped by catalog profile (or `SQUARE
//! <size>`), with each group's source-line lengths summed and the member count
//! as its quantity. The CSV columns match that table (`ITEM`, `SECTION`,
//! `LENGTH`, `QTY`) and the length keeps its three-decimal formatting; RFC 4180
//! quoting is applied to every field through the shared `push_record` helper.
//!
//! Stable refusals (all before the write): `weldcutlistexport.path` (missing or
//! not `.csv`), `weldcutlistexport.no_cutlist` (no drawing, no weldment member
//! or no derivable row), `unsupported-runtime: weld-cutlist-export`, and
//! `weldcutlistexport.write_failed: <reason>`. A successful export writes one
//! file, reports the byte count on the status line, records the command and
//! never modifies the drawing. The command is Work-only.

use std::path::Path;

use cad_app::{CommandId, ExtendedCommandId};
use cad_platform::NamedFileError;

use super::bom_export::push_record;
use super::diagnostics::cad_error_text;
use super::CadSession;

/// Parse `WELDCUTLISTEXPORT <path.csv>`: the whole trimmed remainder is the path.
pub fn parse_weldcutlistexport_argument(argument: &str) -> Option<String> {
    let path = argument.trim();
    if path.is_empty() || path.contains('\0') {
        return None;
    }
    let extension = Path::new(path).extension()?.to_str()?;
    extension
        .eq_ignore_ascii_case("csv")
        .then(|| path.to_string())
}

/// The stable refusal for an argument outside the `WELDCUTLISTEXPORT` grammar.
pub fn weldcutlistexport_path_reason(text: &str) -> String {
    format!(
        "weldcutlistexport.path: `{}` has no destination path; WELDCUTLISTEXPORT needs one path ending in `.csv`",
        text.trim()
    )
}

impl CadSession {
    /// Apply one typed `WELDCUTLISTEXPORT <path.csv>` line.
    pub(super) fn weldcutlist_export_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let Some(path) = parse_weldcutlistexport_argument(argument) else {
            return self.refuse_argument(weldcutlistexport_path_reason(text));
        };
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::Extended(ExtendedCommandId::WeldCutListExport))
        {
            return Err(cad_error_text(&error));
        }
        let csv = match self.weldcutlist_export_csv() {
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
        self.core.record_command("WELDCUTLISTEXPORT");
        *self.error.borrow_mut() = None;
        let line = format!(
            "WELDCUTLISTEXPORT: wrote {} bytes of CSV to {path}; the drawing was not modified",
            csv.len()
        );
        let _ = self.core.set_external_status(line);
        Ok(())
    }

    /// The document's weldment cut list as CSV: the paper table's rows.
    fn weldcutlist_export_csv(&self) -> Result<String, String> {
        let controller = self.core.controller.borrow();
        let Some(drawing) = controller.drawing() else {
            return Err(
                "weldcutlistexport.no_cutlist: no drawing is open; run WELDCUTLISTEXPORT \
                 with a document that has weldment members"
                    .to_string(),
            );
        };
        let rows =
            cad_app::weldment_cut_rows(&controller.session.weldment_members, drawing.as_ref());
        if rows.is_empty() {
            return Err(
                "weldcutlistexport.no_cutlist: the document has no weldment cut list; create \
                 weldment members with STRUCTURALMEMBER first"
                    .to_string(),
            );
        }
        let mut out = String::new();
        push_record(
            &mut out,
            &[
                "ITEM".to_string(),
                "SECTION".to_string(),
                "LENGTH".to_string(),
                "QTY".to_string(),
            ],
        );
        for (index, row) in rows.iter().enumerate() {
            push_record(
                &mut out,
                &[
                    (index + 1).to_string(),
                    row.section.clone(),
                    format!("{:.3}", row.length),
                    row.quantity.to_string(),
                ],
            );
        }
        Ok(out)
    }
}

fn write_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => {
            "unsupported-runtime: weld-cutlist-export (this carrier has no writable filesystem)"
                .to_string()
        }
        other => format!("weldcutlistexport.write_failed: {path}: {other}"),
    }
}
