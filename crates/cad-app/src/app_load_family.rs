//! `LOADFAMILY <path.rfa>` / `LOADFAMILYTYPE <path.rfa> <type-name>`: merge one
//! Revit family's `PartAtom` type rows into the open document's BIM definition
//! table (`tables/bim-definitions.json`).
//!
//! The session layer owns the typed path grammar, the `.rfa`/`.rft` extension
//! check, the host file read and the per-carrier `unsupported-runtime` refusal.
//! This module owns the RVT family parse (`cad-connector-rvt::read_family_bytes`,
//! only when the `formats-rvt` feature is linked) and the document write:
//!
//! * `LOADFAMILY` maps every named type; `LOADFAMILYTYPE` maps only the first
//!   type whose name exactly equals the trimmed type argument;
//! * the mapping is the same one the RVT importer uses
//!   (`cad_connector_rvt::RvtSemantics::from_family`): id
//!   `type:rvt-family:<family>:<type>` (with `#<index>` for a duplicate type
//!   name in one family), psets `Family` (`Name`, `Categories`, `OmniClass`,
//!   `Taxonomies`), `Revit Type Parameters` and `Revit Type Parameter
//!   Metadata`, `class = FamilyType`, category = the first non-empty category
//!   or taxonomy label/term, `BimSource { connector: "rvt", id:
//!   "<family>:<type>", document_id: None, native_id: None }` and
//!   `BimEvidence::Declared` (the PartAtom declares each value);
//! * an existing row with the same deterministic id is replaced when it
//!   differs (counted as `updated`) and skipped when it is already identical
//!   (counted as `skipped`); a missing id is inserted (`added`);
//! * no valid type row is `loadfamily.empty`; a missing requested type is
//!   `loadfamily.type_missing`; both refuse with zero writes/revision/undo;
//! * a successful write is one revision and one undo step bound to one
//!   `tables/bim-definitions.json` whole-table patch; an idempotent import
//!   (`added == 0 && updated == 0`) writes nothing, opens no transaction and
//!   records no history, and still reports `loadfamily.applied` with the
//!   skipped count.

use std::sync::Arc;

use cad_db::{BimDefinition, BimDefinitionKind, BimDefinitionsPatch};
use cad_history::DrawingUndoRecord;

use super::*;
use crate::app_drawing::next_transaction_id;

impl Application {
    /// Apply one `LOADFAMILY`/`LOADFAMILYTYPE` payload.
    pub(crate) fn load_family(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::LoadFamily(payload) = &command.payload else {
            return Err(CadError::InvalidInput(
                "loadfamily.payload: LOADFAMILY/LOADFAMILYTYPE need a LoadFamily payload".into(),
            ));
        };
        #[cfg(feature = "formats-rvt")]
        {
            return self.load_family_from_bytes(command.document, payload);
        }
        #[cfg(not(feature = "formats-rvt"))]
        {
            let _ = payload;
            Err(CadError::Unsupported(
                "unsupported-runtime: loadfamily (this build has no RVT family reader; \
                 LOADFAMILY/LOADFAMILYTYPE import nothing)"
                    .into(),
            ))
        }
    }
}

#[cfg(feature = "formats-rvt")]
impl Application {
    /// Parse the host-read bytes with the RVT family reader and apply the rows.
    fn load_family_from_bytes(
        &mut self,
        document_id: DocumentId,
        payload: &crate::LoadFamilyCommand,
    ) -> CadResult<CommandOutcome> {
        let limits = cad_connector_core::ImportLimits::default();
        let metadata = cad_connector_rvt::read_family_bytes(payload.bytes.clone(), &limits)
            .map_err(|error| match error {
                CadError::Cancelled => CadError::Cancelled,
                other => CadError::InvalidInput(format!("loadfamily.parse: {other}")),
            })?;
        self.apply_family_metadata(
            document_id,
            &metadata,
            payload.type_name.as_deref(),
            &payload.path,
        )
    }

    /// Merge one already-parsed family's type rows into the document.
    ///
    /// Exposed to the crate so the application contract tests can supply a
    /// synthetic [`cad_connector_rvt::FamilyMetadata`] without building a CFB
    /// container. The command path calls it after `read_family_bytes`.
    pub(crate) fn apply_family_metadata(
        &mut self,
        document_id: DocumentId,
        metadata: &cad_connector_rvt::FamilyMetadata,
        type_name: Option<&str>,
        path: &str,
    ) -> CadResult<CommandOutcome> {
        let mut selected = metadata.clone();
        let selector = if let Some(requested) = type_name {
            let requested = requested.trim();
            let Some(found) = metadata
                .types
                .iter()
                .find(|candidate| candidate.name.as_str() == requested)
                .cloned()
            else {
                return Err(CadError::InvalidInput(format!(
                    "loadfamily.type_missing: family `{}` has no type named `{requested}`",
                    metadata.name
                )));
            };
            selected.types = vec![found];
            "LOADFAMILYTYPE"
        } else {
            "LOADFAMILY"
        };
        if selected.types.is_empty() {
            return Err(CadError::InvalidInput(format!(
                "loadfamily.empty: family `{}` has no named type to load",
                metadata.name
            )));
        }
        let selected_count = selected.types.len();
        let semantics = cad_connector_rvt::RvtSemantics::from_family(&selected);
        let mapped: Vec<BimDefinition> = semantics
            .definitions()
            .iter()
            .filter(|row| row.kind() == BimDefinitionKind::Type)
            .cloned()
            .collect();
        if mapped.is_empty() {
            return Err(CadError::InvalidInput(format!(
                "loadfamily.empty: family `{}` produced no valid type row (every selected \
                 type name exceeded the BIM string budget or had no name)",
                metadata.name
            )));
        }
        let dropped = selected_count.saturating_sub(mapped.len());
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();
        let mut next = drawing.bim_definitions().clone();
        let mut added = 0usize;
        let mut updated = 0usize;
        let mut unchanged = 0usize;
        let mut type_names: Vec<String> = Vec::with_capacity(mapped.len());
        for row in mapped {
            let (id, name) = match &row {
                BimDefinition::Type { id, name, .. } => (id.clone(), name.clone()),
                _ => continue,
            };
            type_names.push(name);
            // Clone the existing row so the immutable lookup borrow ends
            // before the upsert arm mutates the table.
            let existing = next.get(&id).cloned();
            match existing {
                Some(existing) if existing == row => unchanged += 1,
                Some(_) => {
                    next.upsert(row)
                        .map_err(|error| CadError::InvalidInput(error.to_string()))?;
                    updated += 1;
                }
                None => {
                    next.upsert(row)
                        .map_err(|error| CadError::InvalidInput(error.to_string()))?;
                    added += 1;
                }
            }
        }
        let skipped = unchanged
            + dropped
            + if type_name.is_none() {
                metadata.skipped_unnamed_types
            } else {
                0
            };
        let type_list = if type_names.is_empty() {
            "(none)".to_string()
        } else {
            type_names.join(", ")
        };
        let applied_diagnostic = |suffix: &str| Diagnostic {
            object: None,
            code: "loadfamily.applied".into(),
            message: format!(
                "{selector}: family `{}` from {path}: {added} added, {updated} updated, \
                 {skipped} skipped{suffix}; types: [{type_list}]",
                metadata.name
            ),
        };
        if added == 0 && updated == 0 {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![applied_diagnostic(" (no document change)")],
                measurement: None,
                point_report: None,
            });
        }
        let transaction = next_transaction_id();
        let reason = format!("{selector} {}", metadata.name);
        let mut candidate = drawing.as_ref().clone();
        let change_set = candidate.apply_bim_definitions(next, transaction, &reason)?;
        let patch = BimDefinitionsPatch {
            before: drawing.bim_definitions().clone(),
            after: candidate.bim_definitions().clone(),
        };
        let record = DrawingUndoRecord::entity_only(transaction, reason, Vec::new());
        self.history
            .entry(document_id)
            .or_default()
            .record_drawing_with_bim_definitions(record, vec![patch])?;
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        document.drawing = Arc::new(candidate);
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![applied_diagnostic("")],
            measurement: None,
            point_report: None,
        })
    }
}
