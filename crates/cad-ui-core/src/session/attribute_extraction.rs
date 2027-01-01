//! `ATTEXT` / `-EATTEXT` / `EATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]`:
//! classic block-attribute extraction to a user-named file (ADR-0055 M3
//! follow-up).
//!
//! The split is the same one `ATTOUT`/`ATTIN` use: the session owns the typed
//! line, the selection and the file channel; the pure grammar, the template
//! parser and the CDF/SDF/DXF writers live in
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
//!   kind. The `C:QUOTE <char>` / `C:DELIM <char>` template directives override
//!   the CDF character-field quote character and field delimiter (defaults
//!   `'` and `, `); SDF and DXF validate the directives and ignore them. See
//!   [`super::commands::attribute_extract`] for the exact bytes and the
//!   template grammar.
//! * **DXF** (no template or with `TEMPLATE`): the bounded ASCII DXF
//!   extraction subset — one `INSERT` record per selected `INSERT` with its
//!   handle, layer, block name, insertion point, scale factors and rotation,
//!   then the `ATTRIB` records (stored order without a template; the
//!   attribute-tag template fields in template order with the fill rule for a
//!   missing tag, and `BL:` fields adding no `ATTRIB`), then `SEQEND`, inside
//!   `AC1015` `HEADER` + `ENTITIES` sections. A template-free DXF selection
//!   whose `INSERT`s store no attribute value is `attext.empty`. See
//!   [`super::commands::attribute_extract`] for the exact record bytes and the
//!   boundary against AutoCAD's `.dxx` stream.
//!
//! Template field values also cover the 15 bounded `BL:` block-property fields
//! (`BL:NAME`, `BL:LEVEL`, `BL:X`/`Y`/`Z`, `BL:NUMBER`, `BL:HANDLE`,
//! `BL:LAYER`, `BL:ORIENT`, `BL:XSCALE`/`YSCALE`/`ZSCALE`,
//! `BL:XEXTRUDE`/`YEXTRUDE`/`ZEXTRUDE`) derived from the INSERT placement
//! transform, layer table and stored source handle.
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
    attribute_extract_block_properties, parse_attribute_extract_template,
    parse_attribute_extraction_argument, write_attribute_cdf_default, write_attribute_dxf_default,
    write_attribute_extraction, AttributeExtractFormat, AttributeExtractInsert, ATTEXT_SELECTOR,
    DASH_EATTEXT_SELECTOR,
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
                // The parser accepts a template-free line only as CDF or DXF.
                let row_count: usize = inserts.iter().map(|insert| insert.attributes.len()).sum();
                if row_count == 0 {
                    return self.refuse_argument(
                        "attext.empty: the selected INSERTs store no attribute values to extract"
                            .to_string(),
                    );
                }
                if request.format == AttributeExtractFormat::Dxf {
                    let output = match write_attribute_dxf_default(&inserts) {
                        Ok(output) => output,
                        Err(reason) => return self.refuse_argument(reason),
                    };
                    (output, inserts.len(), String::new())
                } else {
                    (
                        write_attribute_cdf_default(&inserts),
                        row_count,
                        String::new(),
                    )
                }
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
        let label = if request.template.is_some() || request.format == AttributeExtractFormat::Dxf {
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
                block,
                transform,
                attributes,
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
            // Bounded block handle token: the stored DXF source handle when
            // the drawing carries one, otherwise the decimal stable entity id.
            let handle = entity
                .object
                .source_handle
                .clone()
                .filter(|handle| !handle.is_empty())
                .unwrap_or_else(|| entity.id.0.to_string());
            let layer = document
                .layer(entity.layer)
                .map(|layer| layer.name.clone())
                .unwrap_or_else(|| "0".to_string());
            let properties = attribute_extract_block_properties(transform);
            inserts.insert(
                entity.id.0,
                AttributeExtractInsert {
                    block: name.to_string(),
                    entity: entity.id.0,
                    handle,
                    layer,
                    level: 1,
                    insertion: properties.insertion,
                    rotation: properties.rotation,
                    scale: properties.scale,
                    extrusion: properties.extrusion,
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
