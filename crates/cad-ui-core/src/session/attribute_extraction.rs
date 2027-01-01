//! `ATTEXT` / `-EATTEXT` / `EATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]`:
//! classic block-attribute extraction to a user-named file (ADR-0055 M3
//! follow-up).
//!
//! The split is the same one `ATTOUT`/`ATTIN` use: the session owns the typed
//! line, the selection and the file channel; the pure grammar, the template
//! parser and the CDF/SDF writers live in
//! [`super::commands::attribute_extract`]. The host strategy owns the files
//! (`read_named_file` for a template, `write_named_file` for the extraction
//! file), so a native carrier reads/writes through `cad_platform` and a runtime
//! without a filesystem answers the stable `unsupported-runtime: attext`
//! marker instead of pretending.
//!
//! ## What is extracted
//!
//! The object input is the current selection: one or more directly addressable
//! top-level `INSERT`s in the command's document (the same contract as
//! `ATTOUT`). Nested members, sub-elements and non-`INSERT` entities are
//! refused by name (`attext.not_insert`), as are an empty selection
//! (`attext.no_selection`) and a block without a registered name. Values come
//! from the `INSERT`'s stored attribute values; `constant` is not special-cased
//! (same as `ATTOUT`).
//!
//! * **CDF without `TEMPLATE`** (bounded extension): the exact `ATTOUT` value
//!   CSV (`block,entity,tag,value`, one row per stored value, RFC 4180 + CRLF).
//!   A selection with no stored values is `attext.empty` (an empty file is
//!   never success).
//! * **CDF/SDF with `TEMPLATE`**: one record per selected `INSERT`, columns in
//!   template order; missing tags are spaces / zeros per the template field
//!   kind. See [`super::commands::attribute_extract`] for the exact bytes and
//!   the template grammar.
//! * **`DXF`**: recognised and refused by name (`attext.dxf_unsupported`).
//!
//! ## Read-only and Viewer-legal
//!
//! The drawing is **not** modified: no transaction, no revision bump, no undo
//! history entry. Like `ATTOUT`, the command is Viewer-legal. The only writes
//! are the host file write and the session error/status/command-echo state.
//!
//! ## Stable refusals
//!
//! See the module docs of [`super::commands::attribute_extract`] for the full
//! `attext.*` code list, plus:
//!
//! * `attext.no_selection` / `attext.not_insert` / `attext.empty` — the
//!   selection rule;
//! * `unsupported-runtime: attext` — this host has no user-named filesystem
//!   ([`NamedFileError::Unavailable`], template read or file write);
//! * `attext.template_read_failed: <path>: <reason>` — the platform could not
//!   read the template;
//! * `attext.write_failed: <path>: <reason>` — the platform refused the write.
//!
//! Every refusal is zero-write: no drawing state, no revision, no undo entry,
//! no file created or overwritten.

use std::collections::BTreeMap;
use std::path::Path;

use cad_app::{CommandId, ExtendedCommandId};
use cad_domain::SemanticGeometry;
use cad_platform::NamedFileError;

use super::commands::{
    parse_attribute_extract_template, parse_attribute_extraction_argument,
    write_attribute_cdf_default, write_attribute_extraction, AttributeExtractInsert,
    ATTEXT_SELECTOR, DASH_EATTEXT_SELECTOR,
};
use super::diagnostics::cad_error_text;
use super::CadSession;

impl CadSession {
    /// Apply one typed `ATTEXT` / `-EATTEXT` / `EATTEXT` extraction line.
    pub(super) fn attext_argument(
        &self,
        selector: &'static str,
        argument: &str,
        _text: &str,
    ) -> Result<(), String> {
        let request = match parse_attribute_extraction_argument(argument) {
            Ok(request) => request,
            Err(reason) => return self.refuse_argument(reason),
        };
        let command = match selector {
            ATTEXT_SELECTOR => ExtendedCommandId::AttExt,
            DASH_EATTEXT_SELECTOR => ExtendedCommandId::DashEAttExt,
            _ => ExtendedCommandId::EAttExt,
        };
        // Authorize first, through the same gate the command layer uses. The
        // extraction writes no drawing state, so Viewer mode allows it.
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::Extended(command))
        {
            return Err(cad_error_text(&error));
        }
        let inserts = match self.attext_inserts() {
            Ok(inserts) => inserts,
            Err(reason) => return self.refuse_argument(reason),
        };
        let (text, records, template_note) = match &request.template {
            Some(template_path) => {
                let bytes = match self
                    .core
                    .resources
                    .read_named_file(Path::new(template_path))
                {
                    Ok(bytes) => bytes,
                    Err(NamedFileError::Unavailable) => {
                        return self.refuse_argument(
                            "unsupported-runtime: attext (this host has no filesystem for a \
                             user-named file; ATTEXT reads no template and writes nothing)"
                                .to_string(),
                        )
                    }
                    Err(NamedFileError::Missing(reason) | NamedFileError::Unreadable(reason)) => {
                        return self.refuse_argument(format!(
                            "attext.template_read_failed: {template_path}: {reason}"
                        ))
                    }
                };
                let template_text = match std::str::from_utf8(&bytes) {
                    Ok(text) => text,
                    Err(_) => {
                        return self.refuse_argument(format!(
                            "attext.template: {template_path} is not UTF-8 text"
                        ))
                    }
                };
                let template = match parse_attribute_extract_template(template_text, template_path)
                {
                    Ok(template) => template,
                    Err(reason) => return self.refuse_argument(reason),
                };
                let output = match write_attribute_extraction(request.format, &template, &inserts) {
                    Ok(output) => output,
                    Err(reason) => return self.refuse_argument(reason),
                };
                (
                    output,
                    inserts.len(),
                    format!(" (template {template_path})"),
                )
            }
            None => {
                // The parser accepts a template-free line only as CDF.
                let row_count: usize = inserts.iter().map(|insert| insert.attributes.len()).sum();
                if row_count == 0 {
                    return self.refuse_argument(
                        "attext.empty: the selected INSERTs store no attribute values to extract"
                            .to_string(),
                    );
                }
                (
                    write_attribute_cdf_default(&inserts),
                    row_count,
                    String::new(),
                )
            }
        };
        if let Err(error) = self
            .core
            .resources
            .write_named_file(Path::new(&request.path), text.as_bytes())
        {
            return self.refuse_argument(attext_write_reason(&request.path, &error));
        }
        self.core.record_command(selector);
        *self.error.borrow_mut() = None;
        let label = if request.template.is_some() {
            "block record(s)"
        } else {
            "attribute value row(s)"
        };
        let line = format!(
            "ATTEXT: wrote {records} {label} as {} to {}{template_note}; the drawing was not \
             modified",
            request.format.label(),
            request.path
        );
        let _ = self.core.set_external_status(line);
        Ok(())
    }

    /// Every selected top-level `INSERT`'s stored attribute values, keyed by
    /// the stable entity id (deduplicated, deterministic id order), or a stable
    /// extraction refusal.
    fn attext_inserts(&self) -> Result<Vec<AttributeExtractInsert>, String> {
        let controller = self.core.controller.borrow();
        let references = controller.session.selection.refs();
        if references.is_empty() {
            return Err(
                "attext.no_selection: ATTEXT needs one or more selected INSERTs; nothing is \
                 selected"
                    .to_string(),
            );
        }
        let document = controller
            .drawing()
            .ok_or_else(|| "attext.not_insert: no document is open".to_string())?;
        let mut inserts: BTreeMap<u128, AttributeExtractInsert> = BTreeMap::new();
        for reference in references {
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(format!(
                    "attext.not_insert: entity {} is a block-instance member or sub-element, not \
                     a top-level INSERT",
                    reference.entity.0
                ));
            }
            let entity = document.entity(reference.entity).ok_or_else(|| {
                format!(
                    "attext.not_insert: entity {} does not exist in this drawing",
                    reference.entity.0
                )
            })?;
            let SemanticGeometry::Insert {
                block, attributes, ..
            } = &entity.geometry
            else {
                return Err(format!(
                    "attext.not_insert: entity {} is not an INSERT",
                    entity.id.0
                ));
            };
            let Some(name) = document.block_name(*block) else {
                return Err(format!(
                    "attext.not_insert: entity {} references block {} which has no registered \
                     name, so its extraction record cannot be addressed",
                    entity.id.0, block.0
                ));
            };
            let values: Vec<(String, String)> = attributes
                .iter()
                .map(|value| (value.tag.clone(), value.value.clone()))
                .collect();
            inserts.insert(
                entity.id.0,
                AttributeExtractInsert {
                    block: name.to_string(),
                    entity: entity.id.0,
                    attributes: values,
                },
            );
        }
        Ok(inserts.into_values().collect())
    }
}

/// The stable refusal for a failed extraction write, or the host-less marker.
fn attext_write_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => {
            "unsupported-runtime: attext (this host has no filesystem for a user-named file; \
             ATTEXT writes nothing)"
                .to_string()
        }
        NamedFileError::Missing(reason) | NamedFileError::Unreadable(reason) => {
            format!("attext.write_failed: {path}: {reason}")
        }
    }
}
