//! `DESIGNTABLEIMPORT <path.csv>`: import a parameter × configuration design
//! table from a CSV file (the inverse of `DESIGNTABLEEXPORT`).
//!
//! The split mirrors the other user-named-file commands:
//!
//! * the **session** owns the typed path grammar (one trimmed path ending in
//!   `.csv`, no control characters), the authorization gate, the host file read
//!   and the RFC 4180 syntax parse ([`super::design_table_csv`]); it stays
//!   filesystem-free and asks `HostResources::read_named_file`;
//! * the **command layer** validates every parsed row against the open document
//!   and applies the configuration table/overrides atomically
//!   (`cad_app::Application::design_table_import`).
//!
//! The base parameter table is never modified: every row's `BASE` cell must
//! equal the document's current base value (`|csv - current| <= 1e-9`), and a
//! configuration cell equal to the base clears that `(configuration, parameter)`
//! override while any other value stores a numeric override. A header
//! configuration that already exists is reused in place (position, parent,
//! description and suppression untouched); an unknown name creates one empty
//! configuration in the table. A successful import records its command, sets
//! the status line and applies one atomic configuration-table write with no
//! undo step (the same policy as `CONFIGNEW`/`CONFIGSET`). A refused import
//! changes nothing and records no revision, transaction or history.
//!
//! Stable refusals: `design-table-import.path` (not one non-empty `.csv` path
//! without control characters), `unsupported-runtime: design-table-import` (no
//! filesystem), `design-table-import.read: cannot read <path>: <reason>`,
//! `design-table-import.csv`, `design-table-import.header`,
//! `design-table-import.unknown_parameter`, `design-table-import.duplicate_parameter`,
//! `design-table-import.base`, `design-table-import.config_name` and
//! `design-table-import.config_cap`.

use std::path::Path;

use cad_app::{CommandId, CommandPayload, ExtendedCommandId};
use cad_platform::NamedFileError;

use super::design_table_csv::parse_design_table_csv;
use super::diagnostics::cad_error_text;
use super::CadSession;

/// Stable selector for the typed import line (also the command-log name).
pub const DESIGNTABLEIMPORT_SELECTOR: &str = "DESIGNTABLEIMPORT";

/// Parse `DESIGNTABLEIMPORT <path.csv>`: the whole trimmed remainder is the
/// path (it may contain spaces, like `DESIGNTABLEEXPORT`).
pub fn parse_design_table_import_argument(argument: &str) -> Option<String> {
    let path = argument.trim();
    if path.is_empty() || path.chars().any(char::is_control) {
        return None;
    }
    let extension = Path::new(path).extension()?.to_str()?;
    extension
        .eq_ignore_ascii_case("csv")
        .then(|| path.to_string())
}

/// The stable refusal for an argument outside the `DESIGNTABLEIMPORT` grammar.
pub fn design_table_import_path_reason(text: &str) -> String {
    format!(
        "design-table-import.path: `{}` has no source path; DESIGNTABLEIMPORT needs one path \
         ending in `.csv`",
        text.trim()
    )
}

fn import_read_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => "\
unsupported-runtime: design-table-import (this host has no filesystem for a user-named file; \
DESIGNTABLEIMPORT imports nothing)"
            .to_string(),
        NamedFileError::Missing(reason) | NamedFileError::Unreadable(reason) => {
            format!("design-table-import.read: cannot read {path}: {reason}")
        }
    }
}

impl CadSession {
    /// Apply one typed `DESIGNTABLEIMPORT <path.csv>` line.
    pub(super) fn design_table_import_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let Some(path) = parse_design_table_import_argument(argument) else {
            return self.refuse_import(design_table_import_path_reason(text));
        };
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::Extended(ExtendedCommandId::DesignTableImport))
        {
            return self.refuse_import(cad_error_text(&error));
        }
        let bytes = match self.core.resources.read_named_file(Path::new(&path)) {
            Ok(bytes) => bytes,
            Err(error) => return self.refuse_import(import_read_reason(&path, &error)),
        };
        let table = match parse_design_table_csv(&bytes) {
            Ok(table) => table,
            Err(reason) => return self.refuse_import(reason),
        };
        let rows = table.rows.len();
        let configs = table.configs.len();
        let known: Vec<String> = self
            .param_list()
            .map(|list| {
                list.configurations
                    .into_iter()
                    .map(|configuration| configuration.name)
                    .collect()
            })
            .unwrap_or_default();
        let created = table
            .configs
            .iter()
            .filter(|name| !known.iter().any(|existing| existing == *name))
            .count();
        self.core.record_command(DESIGNTABLEIMPORT_SELECTOR);
        match self.core.command(
            CommandId::Extended(ExtendedCommandId::DesignTableImport),
            CommandPayload::DesignTableImport(table),
        ) {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                let line = format!(
                    "DESIGNTABLEIMPORT: imported {rows} parameter row(s), {created} new \
                     configuration(s), across {configs} configuration column(s) from {path}"
                );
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

    /// Refuse an import and surface the reason on the shared status channel so a
    /// stale success notice cannot mask it.
    fn refuse_import(&self, reason: String) -> Result<(), String> {
        let _ = self.core.set_external_status(reason.clone());
        self.refuse_argument(reason)
    }
}
