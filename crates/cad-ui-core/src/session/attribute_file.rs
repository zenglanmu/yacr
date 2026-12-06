//! `ATTOUT <path.csv>` and `ATTIN <path.csv>`: the file half of the
//! block-attribute family (ADR-0055).
//!
//! AutoCAD opens a dialog for these names; this build has no dialog, so the
//! destination/source is a typed argument. The split is the same one
//! `TABLEEXPORT` and `HATCHEDIT PATTERNFILE` use:
//!
//! * the **session** owns the grammar and the CSV bytes, and stays
//!   filesystem-free (it is also compiled to wasm);
//! * the **host strategy** owns the file
//!   ([`cad_host::HostResources::read_named_file`] / `write_named_file`), so a
//!   native carrier reads/writes through `cad_platform` and a runtime without a
//!   filesystem refuses instead of pretending;
//! * the **command layer** validates every row against the authoritative
//!   drawing and applies the whole file as one transaction.
//!
//! ## `ATTOUT <path.csv>` (read-only export)
//!
//! The object input is the current selection: one or more directly addressable
//! top-level `INSERT`s in the command's document. Nested members, sub-elements
//! and non-`INSERT` entities are refused by name. Every stored attribute value
//! of every selected `INSERT` becomes one row; a selection whose `INSERT`s
//! carry no values is `attout.empty` (an empty file is never success). The
//! drawing is **not** modified: no transaction, no revision bump, no history,
//! so the command is Viewer-legal exactly like `SAVE`/`PLOT`/`TABLEEXPORT`.
//!
//! ## `ATTIN <path.csv>` (atomic import)
//!
//! The session reads the file, parses the whole CSV and hands the rows to the
//! command layer, which validates every row (entity exists, is an `INSERT`, the
//! block name matches, the tag exists on that `INSERT`) **before** writing any
//! row. A successful import is one drawing transaction, one revision and one
//! undo step, even when it changes several `INSERT`s.
//!
//! ## Stable refusals
//!
//! * `attout.path` / `attin.path` — no argument, NUL, or a path without the
//!   `.csv` extension;
//! * `attout.no_selection` / `attout.not_insert` / `attout.empty` — the export
//!   selection rule;
//! * `unsupported-runtime: attout` / `unsupported-runtime: attin` — this host
//!   has no user-named filesystem ([`NamedFileError::Unavailable`]);
//! * `attout.write_failed: <reason>` — the platform refused the write;
//! * `attin.read_failed: <reason>` — the platform could not read the path;
//! * `attin.empty` / `attin.header` / `attin.row` / `attin.duplicate` — the CSV
//!   grammar (see [`super::commands::attribute_csv`]);
//! * `attin.unknown_entity` / `attin.not_insert` / `attin.block_mismatch` /
//!   `attin.unknown_tag` — the drawing-level validation in the command layer.
//!
//! ## Documented deviation from the brief
//!
//! The brief grouped "missing `.csv` / NUL" with `NamedFileError::Unavailable`
//! under `unsupported-runtime: attout`. This implementation keeps them distinct:
//! a malformed path is a property of what the user typed, so it answers the
//! named `attout.path` / `attin.path` refusal (the same shape as
//! `TABLEEXPORT`'s `tableexport.path`), and only a runtime with **no
//! filesystem at all** answers `unsupported-runtime: …`. The stable
//! `unsupported-runtime:` marker is therefore reserved for the missing
//! capability, never for a bad argument.

use std::collections::BTreeMap;
use std::path::Path;

use cad_app::{
    AttributeCommand, AttributeImportCommand, AttributeImportRow, CommandId, CommandPayload,
    ExtendedCommandId,
};
use cad_domain::SemanticGeometry;
use cad_platform::NamedFileError;

use super::commands::{
    attribute_file_path_reason, parse_attribute_csv, parse_attribute_file_argument,
    write_attribute_csv, AttributeCsvRow, ATTIN_SELECTOR, ATTOUT_SELECTOR,
};
use super::diagnostics::cad_error_text;
use super::CadSession;

impl CadSession {
    /// Apply one typed `ATTOUT <path.csv>` line.
    pub(super) fn attout_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(path) = parse_attribute_file_argument(argument) else {
            return self.refuse_argument(attribute_file_path_reason(ATTOUT_SELECTOR, text));
        };
        // Authorize first, through the same gate the command layer uses. The
        // export writes no drawing state, so Viewer mode allows it.
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::Extended(ExtendedCommandId::AttOut))
        {
            return Err(cad_error_text(&error));
        }
        let rows = match self.attout_rows() {
            Ok(rows) => rows,
            Err(reason) => return self.refuse_argument(reason),
        };
        let csv = write_attribute_csv(&rows);
        if let Err(error) = self
            .core
            .resources
            .write_named_file(Path::new(&path), csv.as_bytes())
        {
            return self.refuse_argument(attout_write_reason(&path, &error));
        }
        self.core.record_command(ATTOUT_SELECTOR);
        *self.error.borrow_mut() = None;
        let line = format!(
            "ATTOUT: wrote {} attribute value(s) as CSV to {path}; the drawing was not modified",
            rows.len()
        );
        let _ = self.core.set_external_status(line);
        Ok(())
    }

    /// Apply one typed `ATTIN <path.csv>` line.
    pub(super) fn attin_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(path) = parse_attribute_file_argument(argument) else {
            return self.refuse_argument(attribute_file_path_reason(ATTIN_SELECTOR, text));
        };
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::Extended(ExtendedCommandId::AttIn))
        {
            return Err(cad_error_text(&error));
        }
        let bytes = match self.core.resources.read_named_file(Path::new(&path)) {
            Ok(bytes) => bytes,
            Err(NamedFileError::Unavailable) => {
                return self.refuse_argument(
                    "unsupported-runtime: attin (this host has no filesystem for a user-named \
                     file; ATTIN imports nothing)"
                        .to_string(),
                )
            }
            Err(NamedFileError::Missing(reason) | NamedFileError::Unreadable(reason)) => {
                return self.refuse_argument(format!("attin.read_failed: {path}: {reason}"))
            }
        };
        let text = match std::str::from_utf8(&bytes) {
            Ok(text) => text,
            Err(_) => return self.refuse_argument(format!("attin.row: {path} is not UTF-8 text")),
        };
        let rows = match parse_attribute_csv(text) {
            Ok(rows) => rows,
            Err(error) => return self.refuse_argument(error.reason(&path)),
        };
        let rows = rows
            .into_iter()
            .map(|row| AttributeImportRow {
                block: row.block,
                entity: row.entity,
                tag: row.tag,
                value: row.value,
            })
            .collect();
        let payload =
            CommandPayload::Attribute(AttributeCommand::Import(AttributeImportCommand { rows }));
        // Echo the admitted selector name, never the typed path.
        self.core.record_command(ATTIN_SELECTOR);
        match self
            .core
            .command(CommandId::Extended(ExtendedCommandId::AttIn), payload)
        {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                Ok(())
            }
            Err(error) => {
                let text = cad_error_text(&error);
                *self.error.borrow_mut() = Some(text.clone());
                Err(text)
            }
        }
    }

    /// Every attribute value of every selected top-level `INSERT`, or a stable
    /// export refusal.
    fn attout_rows(&self) -> Result<Vec<AttributeCsvRow>, String> {
        let controller = self.core.controller.borrow();
        let references = controller.session.selection.refs();
        if references.is_empty() {
            return Err(
                "attout.no_selection: ATTOUT needs one or more selected INSERTs; nothing is \
                 selected"
                    .to_string(),
            );
        }
        let document = controller
            .drawing()
            .ok_or_else(|| "attout.not_insert: no document is open".to_string())?;
        // One entry per INSERT, keyed by the stable id so a repeated selection
        // is exported once and the order is deterministic. The value vector keeps
        // the stored attribute order.
        let mut inserts: BTreeMap<u128, (String, Vec<AttributeCsvRow>)> = BTreeMap::new();
        for reference in references {
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(format!(
                    "attout.not_insert: entity {} is a block-instance member or sub-element, not \
                     a top-level INSERT",
                    reference.entity.0
                ));
            }
            let entity = document.entity(reference.entity).ok_or_else(|| {
                format!(
                    "attout.not_insert: entity {} does not exist in this drawing",
                    reference.entity.0
                )
            })?;
            let SemanticGeometry::Insert {
                block, attributes, ..
            } = &entity.geometry
            else {
                return Err(format!(
                    "attout.not_insert: entity {} is not an INSERT",
                    entity.id.0
                ));
            };
            let Some(name) = document.block_name(*block) else {
                return Err(format!(
                    "attout.not_insert: entity {} references block {} which has no registered \
                     name, so its rows cannot be addressed by the CSV contract",
                    entity.id.0, block.0
                ));
            };
            let rows = attributes
                .iter()
                .map(|value| AttributeCsvRow {
                    block: name.to_string(),
                    entity: entity.id.0,
                    tag: value.tag.clone(),
                    value: value.value.clone(),
                })
                .collect();
            inserts.insert(entity.id.0, (name.to_string(), rows));
        }
        let mut rows = Vec::new();
        for (_, (_, insert_rows)) in inserts {
            rows.extend(insert_rows);
        }
        if rows.is_empty() {
            return Err(
                "attout.empty: the selected INSERTs store no attribute values to export"
                    .to_string(),
            );
        }
        Ok(rows)
    }
}

/// The stable refusal for a failed export write, or the host-less marker.
fn attout_write_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => {
            "unsupported-runtime: attout (this host has no filesystem for a user-named file; \
             ATTOUT writes nothing)"
                .to_string()
        }
        NamedFileError::Missing(reason) | NamedFileError::Unreadable(reason) => {
            format!("attout.write_failed: {path}: {reason}")
        }
    }
}
