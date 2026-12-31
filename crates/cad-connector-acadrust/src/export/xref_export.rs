//! Native XREF export: attachment records, dependency tables and placements.
//!
//! A database external reference is written as what it is: an xref
//! `BLOCK_RECORD` carrying the saved path, the xref/overlay flags and the
//! unloaded bit, the `<xref>|<name>` dependent linetype and layer rows created
//! through acadrust's own [`CadDocument::add_xref_linetype`] and
//! [`CadDocument::add_xref_layer`], and the placement `INSERT` records that
//! name the xref block. The resolved xref content that import merged into the
//! block is **not** written: an xref block owns no entities of its own (both
//! acadrust writers skip an xref block's entity loop), and its content belongs
//! to the referenced drawing, not to this file.
//!
//! This replaces the old `export.xref_content_dropped` /
//! `export.xref_definition_not_written` refusal path. What is left are the
//! genuinely unrepresentable boundaries, each named and counted as dropped:
//!
//! * `export.xref_path_missing` — an attachment with no saved path would lose
//!   its target, so its definition is not written;
//! * `export.xref_block_unavailable` — no provenance block, no block metadata,
//!   an invalid block name, or a block another reference already wrote;
//! * `export.xref_block_name_conflict` — the output document already owns the
//!   block name;
//! * `export.xref_insert_not_written` — an `INSERT` reaches an xref block whose
//!   definition was not written (nested attachment or refused definition); its
//!   content is never flattened into ordinary geometry;
//! * `export.xref_insert_not_representable` — the placement is not an `INSERT`
//!   (mirrored, tilted, sheared, ...); the reference is not exploded;
//! * `export.xref_insert_missing` — a written xref definition has no placement
//!   `INSERT` at all.
//!
//! Nested attachments (depth > 0) belong to the referenced drawing; they are
//! recorded as a note, not written as host attachments. Block definitions owned
//! by an external reference (the importer's `<xref>$0$...` namespace and nested
//! xref blocks) are xref content, not unreferenced host blocks.

use std::collections::BTreeSet;

use acadrust::tables::{BlockRecord, Layer as DxfLayer};
use acadrust::CadDocument;
use cad_db::{DrawingDatabase, ExternalReference, ExternalReferenceStatus, Layer, LayerAttributes};
use cad_domain::BlockId;

use super::accumulator::{ExportAccumulator, WrittenBlock};
use super::common::v3;
use super::report::{ExportDiagnostic, ExportOutcome, ExportReport};
use super::tables;
use crate::style::is_continuous_linetype;

/// One xref block definition written as a real xref `BLOCK_RECORD`.
#[derive(Debug, Clone)]
pub(crate) struct WrittenXref {
    /// Provenance block id in the database.
    pub block: BlockId,
    /// The table name the `BLOCK_RECORD` was written with.
    pub name: String,
}

/// Outcome of the xref-definition pass: which host attachments were written,
/// which blocks belong to xref content, and the owner lookup for dependent
/// table rows.
#[derive(Debug, Clone, Default)]
pub(crate) struct XrefDefinitions {
    written: Vec<WrittenXref>,
    /// Every block that an external-reference row points at.
    xref_blocks: BTreeSet<BlockId>,
    /// Block definitions owned by an xref (its namespace and nested xrefs).
    content_blocks: BTreeSet<BlockId>,
    /// Lower-cased direct (depth 0) reference names, written or refused.
    direct_names: BTreeSet<String>,
}

impl XrefDefinitions {
    /// The xref block definitions actually written.
    pub(crate) fn written(&self) -> &[WrittenXref] {
        &self.written
    }

    /// Whether `block` is an xref block or xref-owned content rather than an
    /// ordinary host block definition.
    pub(crate) fn is_xref_related(&self, block: BlockId) -> bool {
        self.xref_blocks.contains(&block) || self.content_blocks.contains(&block)
    }

    /// Split a `<xref>|<name>` qualified layer/linetype name into the written
    /// xref that owns it and the local name, matching the longest xref name.
    /// Case-insensitive like every CAD table name; the returned local name
    /// keeps the source spelling.
    pub(crate) fn owner_of<'a>(&'a self, qualified: &'a str) -> Option<(&'a WrittenXref, &'a str)> {
        let qualified = qualified.trim();
        let mut best: Option<(&WrittenXref, &str)> = None;
        for xref in &self.written {
            let Some(head) = qualified.get(..xref.name.len()) else {
                continue;
            };
            let Some(rest) = qualified.get(xref.name.len()..) else {
                continue;
            };
            let Some(local) = rest.strip_prefix('|') else {
                continue;
            };
            if !head.eq_ignore_ascii_case(&xref.name) {
                continue;
            }
            if best.is_none_or(|(current, _)| xref.name.len() > current.name.len()) {
                best = Some((xref, local));
            }
        }
        best
    }

    /// Whether `qualified` names a direct reference that was not written.
    pub(crate) fn has_unwritten_owner(&self, qualified: &str) -> bool {
        let qualified = qualified.trim();
        self.direct_names.iter().any(|name| {
            let Some(head) = qualified.get(..name.len()) else {
                return false;
            };
            let Some(rest) = qualified.get(name.len()..) else {
                return false;
            };
            rest.starts_with('|') && head.eq_ignore_ascii_case(name)
        })
    }
}

/// Write every direct (depth 0) external reference as an xref `BLOCK_RECORD`
/// and register it with the accumulator so an `INSERT` naming the block is
/// written as one record. Returns the pass outcome for the table pass.
pub(crate) fn write_xref_definitions(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    acc: &mut ExportAccumulator,
) -> XrefDefinitions {
    let mut out = XrefDefinitions::default();
    let mut direct: Vec<&ExternalReference> = Vec::new();
    for reference in database.external_references() {
        if let Some(block) = reference.block {
            out.xref_blocks.insert(block);
        }
        if reference.depth == 0 {
            out.direct_names
                .insert(reference.name.trim().to_ascii_lowercase());
            direct.push(reference);
        } else {
            if let Some(block) = reference.block {
                out.content_blocks.insert(block);
                acc.refused_blocks.insert(
                    block,
                    format!(
                        "external reference '{}' is a nested attachment at depth {} of a \
                         referenced drawing, not a host attachment",
                        reference.name, reference.depth
                    ),
                );
            }
            acc.notes.push(ExportDiagnostic {
                object: None,
                code: "export.note.xref_nested_not_written".into(),
                outcome: ExportOutcome::Note,
                message: format!(
                    "external reference '{}' (raw path '{}', depth {}) is nested inside a \
                     referenced drawing; it is not written as a host xref BLOCK_RECORD because \
                     the attachment record belongs to the referenced file",
                    reference.name, reference.raw_path, reference.depth
                ),
            });
        }
    }
    // The importer namespaces a referenced drawing's own block definitions as
    // `<xref>$0$<name>`; those are xref content, not unreferenced host blocks.
    let prefixes: Vec<String> = direct
        .iter()
        .map(|reference| format!("{}$0$", reference.name.trim()))
        .collect();
    for block in database.blocks() {
        if let Some(metadata) = database.block_metadata(block.id) {
            if prefixes
                .iter()
                .any(|prefix| metadata.name.starts_with(prefix))
            {
                out.content_blocks.insert(block.id);
            }
        }
    }
    for reference in direct {
        write_one_xref(doc, database, acc, &mut out, reference);
    }
    if !out.written.is_empty() {
        acc.notes.push(ExportDiagnostic {
            object: None,
            code: "export.note.xref_attachments".into(),
            outcome: ExportOutcome::Note,
            message: format!(
                "{} external reference(s) written as xref BLOCK_RECORDs with their saved path \
                 and flags; resolved xref content is not expanded into host entities (the \
                 attachment record names the external drawing instead)",
                out.written.len()
            ),
        });
    }
    out
}

/// Whether `block_id` is an xref block or a block definition owned by an xref
/// (the `<xref>$0$...` content namespace).
///
/// Such a definition is an attachment record or another file's content, never
/// a normal `BLOCK_RECORD` that another host record (for example a
/// `MULTILEADER`'s block content) may name.
pub(crate) fn is_xref_or_xref_content_block(database: &DrawingDatabase, block_id: BlockId) -> bool {
    if database.external_reference_for_block(block_id).is_some() {
        return true;
    }
    let Some(metadata) = database.block_metadata(block_id) else {
        return false;
    };
    let name = metadata.name.trim();
    database
        .external_references()
        .filter(|reference| reference.depth == 0)
        .any(|reference| {
            let prefix = reference.name.trim();
            !prefix.is_empty() && name.starts_with(&format!("{prefix}$0$"))
        })
}

/// Write one direct external reference, or record a named refusal.
fn write_one_xref(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    acc: &mut ExportAccumulator,
    out: &mut XrefDefinitions,
    reference: &ExternalReference,
) {
    let Some(block) = reference.block else {
        acc.record_dropped_code(
            None,
            "export.xref_block_unavailable",
            vec![format!(
                "external reference '{}' (raw path '{}', status '{}') has no provenance block; \
                 no xref BLOCK_RECORD can be written",
                reference.name,
                reference.raw_path,
                reference.status.as_str()
            )],
        );
        return;
    };
    if acc.written_blocks.contains_key(&block) {
        acc.record_dropped_code(
            None,
            "export.xref_block_unavailable",
            vec![format!(
                "external reference '{}' names block {block:?}, which another external reference \
                 already wrote; a second xref definition is not written",
                reference.name
            )],
        );
        return;
    }
    if reference.raw_path.trim().is_empty() {
        refuse(
            acc,
            block,
            "export.xref_path_missing",
            format!(
                "external reference '{}' (block {block:?}, status '{}') has no saved path; an \
                 xref BLOCK_RECORD without a path would lose the attachment target, so the \
                 definition is not written",
                reference.name,
                reference.status.as_str()
            ),
        );
        return;
    }
    let Some(metadata) = database.block_metadata(block) else {
        refuse(
            acc,
            block,
            "export.xref_block_unavailable",
            format!(
                "external reference '{}' block {block:?} has no registered table name and base \
                 point, so no xref BLOCK_RECORD can name it",
                reference.name
            ),
        );
        return;
    };
    if database.block(block).is_none() {
        refuse(
            acc,
            block,
            "export.xref_block_unavailable",
            format!(
                "external reference '{}' block {block:?} is not in the database",
                reference.name
            ),
        );
        return;
    }
    let name = metadata.name.trim().to_string();
    if name.is_empty() || crate::support::is_space_block_name(&name) {
        refuse(
            acc,
            block,
            "export.xref_block_unavailable",
            format!(
                "external reference '{}' block {block:?} is named '{name}', which is not a \
                 valid block table name",
                reference.name
            ),
        );
        return;
    }
    if doc.block_records.get(&name).is_some() {
        refuse(
            acc,
            block,
            "export.xref_block_name_conflict",
            format!(
                "external reference '{}' block {block:?} is named '{name}', but the output \
                 document already owns that block name; the xref definition is not written",
                reference.name
            ),
        );
        return;
    }

    let mut record = BlockRecord::new(name.clone());
    record.handle = doc.allocate_handle();
    record.block_entity_handle = doc.allocate_handle();
    record.block_end_handle = doc.allocate_handle();
    record.flags.is_xref = true;
    record.flags.is_xref_overlay = reference.overlay;
    record.flags.is_xref_unloaded = reference.status == ExternalReferenceStatus::Unloaded;
    record.xref_path = reference.raw_path.clone();
    record.base_point = v3(metadata.base_point);
    doc.block_records.add_or_replace(record);

    acc.written_blocks.insert(
        block,
        WrittenBlock {
            name: name.clone(),
            visibility_applied: false,
        },
    );
    out.written.push(WrittenXref { block, name });
}

/// Record a named definition refusal for later `INSERT` references too.
fn refuse(acc: &mut ExportAccumulator, block: BlockId, code: &str, message: String) {
    acc.refused_blocks.insert(block, message.clone());
    acc.record_dropped_code(None, code, vec![message]);
}

/// Write `<xref>|<name>` dependent `LTYPE` rows for stored linetypes that
/// belong to a written xref. Returns the lower-cased names written this way so
/// the generic linetype pass does not overwrite them with an owner-less row.
pub(crate) fn write_dependent_linetypes(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    xrefs: &XrefDefinitions,
    report: &mut ExportReport,
) -> BTreeSet<String> {
    let mut claimed = BTreeSet::new();
    for linetype in database.linetypes() {
        let Some((xref, local)) = xrefs.owner_of(&linetype.name) else {
            continue;
        };
        if local.is_empty() {
            continue;
        }
        let mut entry = tables::linetype_entry(linetype);
        entry.name = local.to_string();
        match doc.add_xref_linetype(&xref.name, &entry) {
            Ok(_) => {
                claimed.insert(linetype.name.trim().to_ascii_lowercase());
            }
            Err(error) => {
                report.notes.push(ExportDiagnostic {
                    object: None,
                    code: "export.note.xref_linetype_not_dependent".into(),
                    outcome: ExportOutcome::Note,
                    message: format!(
                        "linetype '{}' names external reference '{}', but it could not be \
                         written as a dependent linetype row: {error}; it is written as an \
                         ordinary linetype",
                        linetype.name, xref.name
                    ),
                });
            }
        }
    }
    claimed
}

/// Write one xref-dependent layer through [`CadDocument::add_xref_layer`].
///
/// Returns `true` when the dependent row was written; `false` lets the generic
/// layer pass write the row (with the xref-dependent flag preserved).
pub(crate) fn write_dependent_layer(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    xrefs: &XrefDefinitions,
    layer: &Layer,
    attributes: &LayerAttributes,
    report: &mut ExportReport,
) -> bool {
    if !attributes.xref_dependent {
        return false;
    }
    let Some((xref, local)) = xrefs.owner_of(&layer.name) else {
        if xrefs.has_unwritten_owner(&layer.name) {
            report.notes.push(ExportDiagnostic {
                object: None,
                code: "export.note.xref_dependent_owner_not_written".into(),
                outcome: ExportOutcome::Note,
                message: format!(
                    "layer '{}' is xref-dependent on an external reference whose BLOCK_RECORD \
                     was not written; the row is written as an ordinary layer with the \
                     xref-dependent flag preserved",
                    layer.name
                ),
            });
        }
        return false;
    };
    if local.is_empty() || doc.block_records.get(&xref.name).is_none() {
        return false;
    }
    let line_type = resolve_dependent_linetype(
        doc,
        database,
        xref,
        &attributes.linetype,
        &layer.name,
        report,
    );
    let mut template = DxfLayer::new(local.to_string());
    tables::write_layer_attributes_with(&mut template, &layer.name, attributes, &line_type, report);
    match doc.add_xref_layer(&xref.name, local, &template) {
        Ok(_) => true,
        Err(error) => {
            report.notes.push(ExportDiagnostic {
                object: None,
                code: "export.note.xref_layer_not_dependent".into(),
                outcome: ExportOutcome::Note,
                message: format!(
                    "layer '{}' names external reference '{}', but it could not be written as a \
                     dependent layer row: {error}; it is written as an ordinary layer with the \
                     xref-dependent flag preserved",
                    layer.name, xref.name
                ),
            });
            false
        }
    }
}

/// Resolve the linetype an xref-dependent layer names against what the output
/// drawing will carry. A dependent `<xref>|<name>` row created earlier in the
/// table pass wins; a host linetype of the same plain name is valid too; an
/// unresolvable name is substituted with `Continuous` and reported once.
fn resolve_dependent_linetype(
    doc: &CadDocument,
    database: &DrawingDatabase,
    xref: &WrittenXref,
    stored: &str,
    layer_name: &str,
    report: &mut ExportReport,
) -> String {
    let name = stored.trim();
    if name.is_empty() || is_continuous_linetype(name) {
        return "Continuous".to_string();
    }
    let known_in_db = database
        .linetypes()
        .any(|linetype| linetype.name.trim().eq_ignore_ascii_case(name));
    let known_in_doc = doc.line_types.get(name).is_some();
    let dependent_in_doc = !name.contains('|')
        && doc
            .line_types
            .get(&format!("{}|{}", xref.name, name))
            .is_some();
    if known_in_db || known_in_doc || dependent_in_doc {
        return name.to_string();
    }
    report.notes.push(ExportDiagnostic {
        object: None,
        code: "export.layer_linetype_substituted".into(),
        outcome: ExportOutcome::Note,
        message: format!(
            "layer '{layer_name}' names linetype '{name}', which this drawing's linetype table \
             does not define; written as 'Continuous'"
        ),
    });
    "Continuous".to_string()
}
