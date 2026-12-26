//! `DESIGNTABLEEXPORT <path.csv>`: write the parameter × configuration design
//! table to a CSV file.
//!
//! The destination is a typed argument (this build has no dialog), exactly like
//! `BOMEXPORT`. The session owns the grammar and the CSV derivation; the host
//! strategy owns the file (`HostResources::write_named_file`), so a native
//! carrier writes through `cad_platform::write_named_file` (temp file + rename)
//! and a runtime without a filesystem answers the stable
//! `unsupported-runtime: design-table-export` marker instead of claiming a
//! write.
//!
//! # The table
//!
//! The rows are [`CadSession::param_list`]'s projection — a read, never an edit.
//! The header is `PARAMETER`, then one column per named configuration in the
//! `configurations` order, then `BASE`. Every parameter row (in the list's
//! sequence order) writes its name, one effective cell per configuration and
//! its **base value** (`row.base`, the base table's evaluation, independent of
//! the active configuration and of every overlay). A configuration cell is
//! matched to the column by name and carries that configuration's own effective
//! value; a configuration absent from `row.configs` (an older host answer)
//! writes an empty field. With no named configurations the header is just
//! `PARAMETER,BASE` and each row writes `name,base` — the base table is still a
//! real design table.
//!
//! Values use the `f64` `Display` spelling (`format!("{value}")`): an integral
//! value writes without a fractional part (`12`, not `12.0`), a fractional one
//! keeps its shortest exact spelling (`12.5`). Units are not appended and no
//! status column is written: the export carries effective values and the base
//! value, not the `inherited`/`overridden`/`suppressed` status. A suppressed
//! row still writes the value the wire reports for it (the base value, or
//! `0.0` when the base cannot evaluate) in its configuration cells, and its
//! `BASE` column is always the base value — never a fabricated effective value.
//!
//! RFC 4180 quoting is applied to every field through the same shared
//! `push_record` helper `BOMEXPORT` uses (a field containing `,`, `"`, LF or CR
//! is quoted and its quotes doubled), records end with CRLF, and the file is
//! UTF-8 without a byte-order mark.
//!
//! Stable refusals (all before the write): `design-table-export.path` (missing
//! or not `.csv`), `design-table-export.no_parameters` (no parameter rows; a
//! closed document answers the empty list, so it takes the same refusal), the
//! parameter-list read error verbatim (for example a carrier's
//! `unsupported-runtime: paramList`), `unsupported-runtime:
//! design-table-export` (a runtime without a writable filesystem), and
//! `design-table-export.write_failed: <reason>`. A successful export writes one
//! file, reports the byte count on the status line, records the command and
//! never modifies the document (no transaction, no revision bump, no undo
//! entry).

use std::path::Path;

use cad_app::{CommandId, ExtendedCommandId};
use cad_platform::NamedFileError;

use super::bom_export::push_record;
use super::diagnostics::cad_error_text;
use super::CadSession;

/// Parse `DESIGNTABLEEXPORT <path.csv>`: the whole trimmed remainder is the path.
pub fn parse_design_table_export_argument(argument: &str) -> Option<String> {
    let path = argument.trim();
    if path.is_empty() || path.contains('\0') {
        return None;
    }
    let extension = Path::new(path).extension()?.to_str()?;
    extension
        .eq_ignore_ascii_case("csv")
        .then(|| path.to_string())
}

/// The stable refusal for an argument outside the `DESIGNTABLEEXPORT` grammar.
pub fn design_table_export_path_reason(text: &str) -> String {
    format!(
        "design-table-export.path: `{}` has no destination path; DESIGNTABLEEXPORT needs one path ending in `.csv`",
        text.trim()
    )
}

impl CadSession {
    /// Apply one typed `DESIGNTABLEEXPORT <path.csv>` line.
    pub(super) fn design_table_export_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let Some(path) = parse_design_table_export_argument(argument) else {
            return self.refuse_argument(design_table_export_path_reason(text));
        };
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::Extended(ExtendedCommandId::DesignTableExport))
        {
            return Err(cad_error_text(&error));
        }
        let csv = match self.design_table_export_csv() {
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
        self.core.record_command("DESIGNTABLEEXPORT");
        *self.error.borrow_mut() = None;
        let line = format!(
            "DESIGNTABLEEXPORT: wrote {} bytes of CSV to {path}; the document was not modified",
            csv.len()
        );
        let _ = self.core.set_external_status(line);
        Ok(())
    }

    /// The parameter × configuration design table as CSV.
    fn design_table_export_csv(&self) -> Result<String, String> {
        let list = self.param_list()?;
        if list.rows.is_empty() {
            return Err(
                "design-table-export.no_parameters: there are no parameters to export".to_string(),
            );
        }
        let mut out = String::new();
        let mut header = vec!["PARAMETER".to_string()];
        header.extend(
            list.configurations
                .iter()
                .map(|configuration| configuration.name.clone()),
        );
        header.push("BASE".to_string());
        push_record(&mut out, &header);
        for row in &list.rows {
            let mut fields = vec![row.name.clone()];
            for configuration in &list.configurations {
                let cell = row
                    .configs
                    .iter()
                    .find(|cell| cell.name == configuration.name);
                fields.push(
                    cell.map(|cell| format!("{}", cell.value))
                        .unwrap_or_default(),
                );
            }
            fields.push(format!("{}", row.base));
            push_record(&mut out, &fields);
        }
        Ok(out)
    }
}

fn write_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => {
            "unsupported-runtime: design-table-export (this carrier has no writable filesystem)"
                .to_string()
        }
        other => format!("design-table-export.write_failed: {path}: {other}"),
    }
}
