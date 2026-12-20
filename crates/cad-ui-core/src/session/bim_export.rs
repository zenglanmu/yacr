//! `BIMEXPORT <path.csv>`: write the open document's BIM component rows to a
//! CSV file.
//!
//! The destination is a typed argument (this build has no dialog), exactly like
//! `BOMEXPORT`/`TABLEEXPORT`. The session owns the grammar and the CSV
//! derivation; the host strategy owns the file
//! (`HostResources::write_named_file`), so a native carrier writes through
//! `cad_platform::write_named_file` (temp file + rename) and a runtime without a
//! filesystem answers the stable `unsupported-runtime: bim-export` marker
//! instead of claiming a write.
//!
//! # The rows
//!
//! Every BIM component of the open document, read through the same
//! `CadSession::bim_query` the `cad_bim_query` wire serves (empty filter): the
//! export pages with `BIM_DEFAULT_LIMIT` until `total` rows were collected, so a
//! document larger than one page is never truncated. The query index, filter
//! semantics, ordering and paging stay `cad_query::bim`'s; nothing is re-counted
//! or re-sorted here.
//!
//! The columns are fixed: `Category`, `Name`, `Level`, `Type`, `Material`,
//! `EntityIds`. A field the host row carries as `None` is written as an empty
//! field (never `null`/`unknown`); `EntityIds` is every geometry row id of the
//! component joined with `;`. RFC 4180 quoting is applied to every field (the
//! same helper `BOMEXPORT` uses), records end with CRLF, and the file is UTF-8
//! without a byte-order mark.
//!
//! An open document with no BIM components writes the header row only (the CSV
//! of an empty table is still a valid CSV; this is not a fabricated row). The
//! export is document-wide: it does not filter by the Schedules panel's current
//! grouping.
//!
//! Stable refusals (all before the write): `bimexport.path` (missing or not
//! `.csv`), `bimexport.no_document` (no drawing is open), `bimexport.read_failed`
//! (the query refused or its identity changed mid-read), `unsupported-runtime:
//! bim-export`, and `bimexport.write_failed: <reason>`. A successful export
//! writes one file, reports the byte count on the status line, and never
//! modifies the drawing (no transaction, no revision bump, no undo entry).

use std::path::Path;

use cad_app::{CommandId, ExtendedCommandId};
use cad_platform::NamedFileError;

use crate::bim::{BimFilterWire, BimQueryRequest, BimRowWire, BIM_DEFAULT_LIMIT, BIM_STALE};

use super::bom_export::push_record;
use super::diagnostics::cad_error_text;
use super::CadSession;

/// The fixed CSV header of a BIM export, in order.
pub const BIM_EXPORT_HEADER: [&str; 6] =
    ["Category", "Name", "Level", "Type", "Material", "EntityIds"];

/// Parse `BIMEXPORT <path.csv>`: the whole trimmed remainder is the path.
pub fn parse_bimexport_argument(argument: &str) -> Option<String> {
    let path = argument.trim();
    if path.is_empty() || path.contains('\0') {
        return None;
    }
    let extension = Path::new(path).extension()?.to_str()?;
    extension
        .eq_ignore_ascii_case("csv")
        .then(|| path.to_string())
}

/// The stable refusal for an argument outside the `BIMEXPORT` grammar.
pub fn bimexport_path_reason(text: &str) -> String {
    format!(
        "bimexport.path: `{}` has no destination path; BIMEXPORT needs one path ending in `.csv`",
        text.trim()
    )
}

impl CadSession {
    /// Apply one typed `BIMEXPORT <path.csv>` line.
    pub(super) fn bim_export_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(path) = parse_bimexport_argument(argument) else {
            return self.refuse_argument(bimexport_path_reason(text));
        };
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::Extended(ExtendedCommandId::BimExport))
        {
            return Err(cad_error_text(&error));
        }
        let csv = match self.bim_export_csv() {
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
        self.core.record_command("BIMEXPORT");
        *self.error.borrow_mut() = None;
        let line = format!(
            "BIMEXPORT: wrote {} bytes of CSV to {path}; the drawing was not modified",
            csv.len()
        );
        let _ = self.core.set_external_status(line);
        Ok(())
    }

    /// Every BIM component of the open document as CSV: header plus one record
    /// per component.
    fn bim_export_csv(&self) -> Result<String, String> {
        let no_document = {
            let controller = self.core.controller.borrow();
            controller.drawing().is_none()
        };
        if no_document {
            return Err(
                "bimexport.no_document: BIMEXPORT exports the open document's BIM components; \
no drawing is open"
                    .to_string(),
            );
        }
        let filter = BimFilterWire::default();
        let mut rows: Vec<BimRowWire> = Vec::new();
        let mut total = 0usize;
        let mut identity: Option<(u64, u64)> = None;
        loop {
            let page = self
                .bim_query(&BimQueryRequest::new(
                    filter.clone(),
                    rows.len(),
                    BIM_DEFAULT_LIMIT,
                ))
                .map_err(|reason| format!("bimexport.read_failed: {reason}"))?;
            if page.stale {
                return Err(format!("bimexport.read_failed: {BIM_STALE}"));
            }
            let bound = (page.database_id, page.revision);
            if let Some(expected) = identity {
                if expected != bound {
                    return Err(
                        "bimexport.read_failed: the document changed while the export was \
reading"
                            .to_string(),
                    );
                }
                if page.total != total {
                    return Err(
                        "bimexport.read_failed: the BIM index changed while the export was \
reading"
                            .to_string(),
                    );
                }
            } else {
                identity = Some(bound);
                total = page.total;
            }
            if page.rows.is_empty() {
                break;
            }
            rows.extend(page.rows);
            if rows.len() >= total {
                break;
            }
        }
        if rows.len() != total {
            return Err(format!(
                "bimexport.read_failed: the BIM query returned {} of {} rows",
                rows.len(),
                total
            ));
        }
        let mut out = String::new();
        let header: Vec<String> = BIM_EXPORT_HEADER
            .iter()
            .map(|field| field.to_string())
            .collect();
        push_record(&mut out, &header);
        for row in &rows {
            push_record(
                &mut out,
                &[
                    row.category.clone().unwrap_or_default(),
                    row.name.clone().unwrap_or_default(),
                    row.level_name.clone().unwrap_or_default(),
                    row.type_name.clone().unwrap_or_default(),
                    row.material_name.clone().unwrap_or_default(),
                    row.entity_ids
                        .iter()
                        .map(|id| id.to_string())
                        .collect::<Vec<_>>()
                        .join(";"),
                ],
            );
        }
        Ok(out)
    }
}

fn write_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => {
            "unsupported-runtime: bim-export (this carrier has no writable filesystem)".to_string()
        }
        other => format!("bimexport.write_failed: {path}: {other}"),
    }
}
