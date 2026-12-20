//! `DATAEXTRACTION <path.csv>`: write the open document's top-level `INSERT`
//! wide table to a CSV file.
//!
//! The destination is a typed argument (this build has no file picker), exactly
//! like `ATTOUT`/`BOMEXPORT`/`BIMEXPORT`. The session owns the path grammar and
//! the CSV derivation; the host strategy owns the file
//! (`HostResources::write_named_file`), so a native carrier writes atomically
//! (temp file + rename) and a runtime without a filesystem answers the stable
//! `unsupported-runtime: data-extraction` marker instead of claiming a write.
//!
//! # The rows
//!
//! Every **top-level** `INSERT` of the open document is one data row: entities
//! in model space and in paper layouts, never block-definition members and
//! never nested members of another block reference. Rows are ordered by decimal
//! `EntityId`.
//!
//! The fixed columns reuse the `ATTOUT` data model (`block`, `entity`, `tag`,
//! `value`):
//!
//! * `EntityId` — the decimal stable in-drawing id (ATTOUT's `entity`; source
//!   handles are optional in the drawing and deliberately not part of the
//!   attribute-file model);
//! * `Block` — the referenced block's registered table name (ATTOUT's `block`);
//! * `Layer` — the `INSERT`'s own layer name.
//!
//! After them come one dynamic column per attribute tag found on any exported
//! `INSERT`, in first-seen order (rows by `EntityId`, then stored attribute
//! order). Tag identity is ASCII case-insensitive, matching ATTOUT's duplicate
//! rule; the first spelling seen is the header. A tag that occurs more than
//! once on the same `INSERT` is not dropped: its second and later occurrences
//! become `TAG#2`, `TAG#3`, … A row without a value for a column leaves the
//! cell empty. A block without a registered name and an unregistered layer
//! likewise leave their fixed cells empty; the export never invents a value.
//!
//! A document with no top-level `INSERT` writes the fixed header only (no
//! fabricated rows). The file is RFC 4180 (comma, CRLF after every record, a
//! field quoted only when it contains a comma/quote/CR/LF with inner quotes
//! doubled) and UTF-8 without a byte-order mark. The export is read-only: no
//! transaction, no revision bump, no undo entry; it never modifies the drawing.
//!
//! # Stable refusals
//!
//! * `dataextraction.path` — missing, malformed (unbalanced quote, control
//!   character) or not a `.csv` path;
//! * `dataextraction.no_document` — no drawing is open;
//! * `unsupported-runtime: data-extraction` — this host has no writable
//!   filesystem;
//! * `dataextraction.write_failed: <path>: <reason>` — the platform refused the
//!   write (nothing is written on failure).
//!
//! The destination is quote-aware: a path may be a single double-quoted token
//! (`"C:\My Folder\out.csv"`), unquoted with spaces, or a plain path. A bare
//! quote inside an unquoted path is refused rather than guessed.
//!
//! Pending outside this minimum: DXE/BLK/DFX templates, the extraction wizard,
//! non-block object extraction and an in-drawing table (only the CSV export is
//! real; `-DATAEXTRACTION` keeps its named refusal).

use std::collections::BTreeMap;
use std::path::Path;

use cad_app::{CommandId, ExtendedCommandId};
use cad_db::DrawingDatabase;
use cad_domain::{SemanticGeometry, SpaceId};
use cad_platform::NamedFileError;

use super::bom_export::push_record;
use super::diagnostics::cad_error_text;
use super::CadSession;

/// The fixed CSV columns, before the dynamic attribute-tag columns.
pub const DATA_EXTRACTION_FIXED_HEADER: [&str; 3] = ["EntityId", "Block", "Layer"];

/// Parse the path of `DATAEXTRACTION <path>`: quote-aware, must end in `.csv`.
///
/// The whole remainder is one path (spaces are legal). A single fully quoted
/// token is unquoted; an unbalanced quote or a bare quote inside an unquoted
/// path is refused. Control characters are refused because they cannot be part
/// of a usable filesystem path.
pub fn parse_data_extraction_argument(argument: &str) -> Option<String> {
    let trimmed = argument.trim();
    if trimmed.is_empty() {
        return None;
    }
    let path = if let Some(rest) = trimmed.strip_prefix('"') {
        let inner = rest.strip_suffix('"')?;
        if inner.is_empty() || inner.contains('"') {
            return None;
        }
        inner
    } else {
        if trimmed.contains('"') {
            return None;
        }
        trimmed
    };
    if path.chars().any(char::is_control) {
        return None;
    }
    let extension = Path::new(path).extension()?.to_str()?;
    extension
        .eq_ignore_ascii_case("csv")
        .then(|| path.to_string())
}

/// The stable refusal for an argument outside the `DATAEXTRACTION` grammar.
pub fn data_extraction_path_reason(text: &str) -> String {
    format!(
        "dataextraction.path: `{}` has no usable destination path; DATAEXTRACTION needs one \
         path ending in `.csv`",
        text.trim()
    )
}

/// The wide-table CSV and its real dimensions: `(csv, rows, columns)`.
///
/// Exposed inside the session crate so the pure derivation can be pinned
/// without a host write.
pub(super) fn data_extraction_csv(document: &DrawingDatabase) -> (String, usize, usize) {
    let mut entities: Vec<_> = document
        .entities()
        .filter(|entity| {
            !matches!(&entity.space, SpaceId::Block(_))
                && matches!(&entity.geometry, SemanticGeometry::Insert { .. })
        })
        .collect();
    entities.sort_by_key(|entity| entity.id.0);

    // (tag key, occurrence, header): occurrence 1 is the tag itself, later
    // occurrences are `TAG#n`. Order is first-seen across the sorted rows.
    let mut columns: Vec<(String, usize, String)> = Vec::new();
    let mut column_index: BTreeMap<(String, usize), usize> = BTreeMap::new();
    let mut first_spelling: BTreeMap<String, String> = BTreeMap::new();
    for entity in &entities {
        let SemanticGeometry::Insert { attributes, .. } = &entity.geometry else {
            continue;
        };
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for value in attributes {
            let key = value.tag.to_ascii_lowercase();
            let occurrence = seen.entry(key.clone()).or_insert(0);
            *occurrence += 1;
            let occurrence = *occurrence;
            if column_index.contains_key(&(key.clone(), occurrence)) {
                continue;
            }
            let spelling = first_spelling
                .entry(key.clone())
                .or_insert_with(|| value.tag.clone())
                .clone();
            let header = if occurrence == 1 {
                spelling
            } else {
                format!("{spelling}#{occurrence}")
            };
            let index = columns.len();
            columns.push((key.clone(), occurrence, header));
            column_index.insert((key, occurrence), index);
        }
    }

    let mut out = String::new();
    let mut header: Vec<String> = DATA_EXTRACTION_FIXED_HEADER
        .iter()
        .map(|field| field.to_string())
        .collect();
    header.extend(columns.iter().map(|(_, _, header)| header.clone()));
    push_record(&mut out, &header);

    for entity in &entities {
        let SemanticGeometry::Insert {
            block, attributes, ..
        } = &entity.geometry
        else {
            continue;
        };
        let block_name = document.block_name(*block).unwrap_or("");
        let layer_name = document
            .layer(entity.layer)
            .map(|layer| layer.name.as_str())
            .unwrap_or("");
        let mut fields: Vec<String> = vec![
            entity.id.0.to_string(),
            block_name.to_string(),
            layer_name.to_string(),
        ];
        let mut values = vec![String::new(); columns.len()];
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for value in attributes {
            let key = value.tag.to_ascii_lowercase();
            let occurrence = seen.entry(key.clone()).or_insert(0);
            *occurrence += 1;
            if let Some(index) = column_index.get(&(key, *occurrence)) {
                values[*index] = value.value.clone();
            }
        }
        fields.extend(values);
        push_record(&mut out, &fields);
    }

    (out, entities.len(), header.len())
}

impl CadSession {
    /// Apply one typed `DATAEXTRACTION <path.csv>` line.
    pub(super) fn data_extraction_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let Some(path) = parse_data_extraction_argument(argument) else {
            return self.refuse_argument(data_extraction_path_reason(text));
        };
        if let Err(error) = self
            .core
            .controller
            .borrow()
            .session
            .authorize(CommandId::Extended(ExtendedCommandId::DataExtraction))
        {
            return Err(cad_error_text(&error));
        }
        let table = {
            let controller = self.core.controller.borrow();
            match controller.drawing() {
                Some(document) => Ok(data_extraction_csv(&document)),
                None => Err(
                    "dataextraction.no_document: DATAEXTRACTION exports the open document's \
                     top-level INSERTs; no drawing is open"
                        .to_string(),
                ),
            }
        };
        let (csv, rows, columns) = match table {
            Ok(table) => table,
            Err(reason) => return self.refuse_argument(reason),
        };
        if let Err(error) = self
            .core
            .resources
            .write_named_file(Path::new(&path), csv.as_bytes())
        {
            return self.refuse_argument(data_extraction_write_reason(&path, &error));
        }
        self.core.record_command("DATAEXTRACTION");
        *self.error.borrow_mut() = None;
        let line = format!(
            "DATAEXTRACTION: wrote {} byte(s) of CSV ({rows} INSERT row(s), {columns} column(s)) \
             to {path}; the drawing was not modified",
            csv.len()
        );
        let _ = self.core.set_external_status(line);
        Ok(())
    }
}

fn data_extraction_write_reason(path: &str, error: &NamedFileError) -> String {
    match error {
        NamedFileError::Unavailable => {
            "unsupported-runtime: data-extraction (this carrier has no writable filesystem)"
                .to_string()
        }
        other => format!("dataextraction.write_failed: {path}: {other}"),
    }
}
