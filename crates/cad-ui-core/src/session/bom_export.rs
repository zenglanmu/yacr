//! `BOMEXPORT <path.csv>`: write the active sheet's BOM rows to a CSV file.
//!
//! The destination is a typed argument (this build has no dialog), exactly like
//! `TABLEEXPORT`. The session owns the grammar and the CSV derivation; the host
//! strategy owns the file (`HostResources::write_named_file`), so a native
//! carrier writes through `cad_platform::write_named_file` (temp file + rename)
//! and a runtime without a filesystem answers the stable
//! `unsupported-runtime: bom-export` marker instead of claiming a write.
//!
//! The rows are the active sheet's stored BOM rows (`session.drawing_bom`), with
//! the document's extra columns and derived columns for ordinary tables and
//! cross-sheet roll-ups alike. A roll-up row only carries the extra values its
//! source rows agreed on, so a dropped cell exports empty, and derived cells
//! follow the same `QTY x source` rule the shared renderer prints. RFC 4180
//! quoting is applied to every field.
//!
//! Stable refusals (all before the write): `bomexport.path` (missing or not
//! `.csv`), `bomexport.no_sheet` (active space is model), `bomexport.no_bom`
//! (the active sheet has no BOM), `unsupported-runtime: bom-export`, and
//! `bomexport.write_failed: <reason>`. A successful export writes one file,
//! reports the byte count on the status line, and never modifies the drawing.

use std::path::Path;

use cad_app::{CommandId, ExtendedCommandId};
use cad_domain::SpaceId;
use cad_platform::NamedFileError;

use super::diagnostics::cad_error_text;
use super::CadSession;

/// Parse `BOMEXPORT <path.csv>`: the whole trimmed remainder is the path.
pub fn parse_bomexport_argument(argument: &str) -> Option<String> {
    let path = argument.trim();
    if path.is_empty() || path.contains('\0') {
        return None;
    }
    let extension = Path::new(path).extension()?.to_str()?;
    extension
        .eq_ignore_ascii_case("csv")
        .then(|| path.to_string())
}

/// The stable refusal for an argument outside the `BOMEXPORT` grammar.
pub fn bomexport_path_reason(text: &str) -> String {
    format!(
        "bomexport.path: `{}` has no destination path; BOMEXPORT needs one path ending in `.csv`",
        text.trim()
    )
}

/// One CSV record with RFC 4180 quoting.
pub(super) fn push_record(out: &mut String, fields: &[String]) {
    for (index, field) in fields.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        if field.contains([',', '"', '\n', '\r']) {
            out.push('"');
            out.push_str(&field.replace('"', "\"\""));
            out.push('"');
        } else {
            out.push_str(field);
        }
    }
    out.push_str("\r\n");
}

impl CadSession {
    /// Apply one typed `BOMEXPORT <path.csv>` line.
    pub(super) fn bom_export_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(path) = parse_bomexport_argument(argument) else {
            return self.refuse_argument(bomexport_path_reason(text));
        };
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::Extended(ExtendedCommandId::BomExport))
        {
            return Err(cad_error_text(&error));
        }
        let csv = match self.bom_export_csv() {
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
        self.core.record_command("BOMEXPORT");
        *self.error.borrow_mut() = None;
        let line = format!(
            "BOMEXPORT: wrote {} bytes of CSV to {path}; the drawing was not modified",
            csv.len()
        );
        let _ = self.core.set_external_status(line);
        Ok(())
    }

    /// The active sheet's BOM as CSV: header, rows, extra and derived columns.
    fn bom_export_csv(&self) -> Result<String, String> {
        let controller = self.core.controller.borrow();
        let SpaceId::Paper(layout) = controller.session.active_space else {
            return Err(
                "bomexport.no_sheet: BOMEXPORT exports the active sheet's BOM; switch to a sheet"
                    .to_string(),
            );
        };
        let table = controller
            .session
            .drawing_bom
            .iter()
            .find(|table| table.sheet == layout)
            .ok_or_else(|| {
                format!(
                    "bomexport.no_bom: sheet {} has no BOM; run DRAWBOM first",
                    layout.0
                )
            })?;
        let columns = &controller.session.bom_columns;
        let derived = &controller.session.bom_derived;
        let mut out = String::new();
        let mut header = vec![
            table.template.headers[0].clone(),
            table.template.headers[1].clone(),
            table.template.headers[2].clone(),
        ];
        header.extend(columns.iter().map(|column| column.header.clone()));
        header.extend(derived.iter().map(|column| column.header.clone()));
        push_record(&mut out, &header);
        for row in &table.rows {
            let mut fields = vec![
                row.item.to_string(),
                row.part.clone(),
                row.quantity.to_string(),
            ];
            for column in columns {
                fields.push(row.values.get(&column.key).cloned().unwrap_or_default());
            }
            for column in derived {
                fields.push(
                    column
                        .value(row)
                        .map(|value| format!("{value:.2}"))
                        .unwrap_or_default(),
                );
            }
            push_record(&mut out, &fields);
        }
        Ok(out)
    }
}

fn write_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => {
            "unsupported-runtime: bom-export (this carrier has no writable filesystem)".to_string()
        }
        other => format!("bomexport.write_failed: {path}: {other}"),
    }
}
