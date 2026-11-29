#![allow(unused_imports, unused_macros)]
use super::*;

/// The number of export reports [`HostController::record_export_report`] keeps.
///
/// Repeated Save As calls must not grow the document without bound; the table is
/// a bounded recent history, so the oldest rows are dropped first.
pub const MAX_EXPORT_RECORDS: usize = 32;
impl HostController {
    /// The document's unit context plus its stored `UNITS` display settings.
    ///
    /// The unit context lives on the document slot and the display block on the
    /// database header, so the two are read together here and never re-derived.
    /// `None` without a document.
    pub fn document_units(&self) -> Option<(cad_domain::UnitContext, cad_db::UnitsDisplay)> {
        self.application
            .workspace
            .documents
            .get(&self.document_id)
            .map(|document| (document.units.clone(), *document.drawing.units_display()))
    }

    /// Encode the current document as a [`DocumentSnapshot`].
    ///
    /// The unit context, identity and resource keys come from the document slot
    /// (the database does not hold them); the database id and the identifier
    /// counters come from the database itself, so a header can never contradict
    /// the rows it describes.
    ///
    /// A missing document is an explicit failure: there is nothing to encode and
    /// an empty snapshot would be a fabricated document.
    pub fn snapshot_document(&self) -> CadResult<cad_db::DocumentSnapshot> {
        self.snapshot_document_at(None)
    }

    /// Encode the current document, stamping one durable save instant.
    ///
    /// The save path calls this with the one clock read of the write: the bytes
    /// it encodes become the archive, and only after the write is durable does it
    /// call [`HostController::record_document_saved_at`] with the same instant.
    /// Nothing is mutated here, so a failed write leaves the live document's
    /// reported timestamps untouched.
    pub fn snapshot_document_at(
        &self,
        saved_at: Option<u64>,
    ) -> CadResult<cad_db::DocumentSnapshot> {
        let document = self
            .application
            .workspace
            .documents
            .get(&self.document_id)
            .ok_or_else(|| CadError::InvalidInput("no document is open".into()))?;
        let mut snapshot = document
            .drawing
            .snapshot_at(
                document.units.clone(),
                document.identity.clone(),
                document.resource_keys.clone(),
                document.drawing.revision(),
                saved_at,
            )
            // A marker, not prose: callers match on `ymodel.*` (D13).
            .map_err(|error| {
                CadError::Unsupported(format!("{}: {}", error.marker, error.detail))
            })?;
        // Host-owned metadata (ADR-0037 D11/D14): the database snapshot never
        // produces these rows, so the document slot supplies them here. An empty
        // vector is an empty table, not an absent one: the document really has
        // no report/source rows.
        snapshot
            .tables
            .set(cad_db::TableKind::Compat, document.compat.clone());
        snapshot
            .tables
            .set(cad_db::TableKind::Sources, document.sources.clone());
        // Vendor semantics are host-owned too (ADR-0030 D7), but unlike the two
        // report tables an **empty** table must not be written: the table is the
        // minor-12 tier, so a document with no vendor rows has to stay at the
        // minor its other features imply. `set` only when the document really
        // has rows.
        if !document.persistence.vendor_rows.is_empty() {
            snapshot.tables.set(
                cad_db::TableKind::Vendor,
                document.persistence.vendor_rows.clone(),
            );
        }
        // The session owns the 2D constraint graph; the archive stores it beside
        // the already-solved element rows (minor 33; axis/coordinate rows make it 34). No table row is invented
        // for an empty relation set.
        if !self.session.assembly_mates.is_empty() {
            let table = crate::assembly::mates_to_table(&self.session.assembly_mates)
                .map_err(CadError::Unsupported)?;
            snapshot
                .tables
                .set(cad_db::TableKind::Mates, table.to_json());
        }
        // Editable drawing BOM rows (minor 39): session metadata written beside
        // the already-rendered paper table.
        if !self.session.weldment_members.is_empty() {
            let rows: Vec<serde_json::Value> = self
                .session
                .weldment_members
                .iter()
                .filter(|member| document.drawing.entity(member.entity).is_some())
                .map(crate::WeldmentMember::to_json)
                .collect();
            if !rows.is_empty() {
                snapshot.tables.set(cad_db::TableKind::Weldment, rows);
            }
        }
        if !self.session.weldment_caps.is_empty() {
            let rows: Vec<serde_json::Value> = self
                .session
                .weldment_caps
                .iter()
                .filter(|cap| {
                    document.drawing.entity(cap.entity).is_some()
                        && document.drawing.entity(cap.member).is_some()
                })
                .map(crate::WeldmentEndCap::to_json)
                .collect();
            if !rows.is_empty() {
                snapshot
                    .tables
                    .set(cad_db::TableKind::WeldmentFeatures, rows);
            }
        }
        if !self.session.weldment_gussets.is_empty() {
            let rows: Vec<serde_json::Value> = self
                .session
                .weldment_gussets
                .iter()
                .filter(|gusset| {
                    document.drawing.entity(gusset.entity).is_some()
                        && document.drawing.entity(gusset.member_a).is_some()
                        && document.drawing.entity(gusset.member_b).is_some()
                })
                .map(crate::WeldmentGusset::to_json)
                .collect();
            if !rows.is_empty() {
                snapshot
                    .tables
                    .set(cad_db::TableKind::WeldmentGussets, rows);
            }
        }
        if !self.session.weld_symbols.is_empty() {
            snapshot.tables.set(
                cad_db::TableKind::WeldmentSymbols,
                self.session
                    .weld_symbols
                    .iter()
                    .filter(|symbol| document.drawing.entity(symbol.member).is_some())
                    .map(crate::WeldSymbol::to_json)
                    .collect(),
            );
        }
        if !self.session.weld_profiles.is_empty() {
            snapshot.tables.set(
                cad_db::TableKind::WeldmentProfiles,
                self.session
                    .weld_profiles
                    .iter()
                    .map(crate::WeldProfile::to_json)
                    .collect(),
            );
        }
        let cut_rows = crate::weldment_cut_rows(&self.session.weldment_members, &document.drawing);
        if !cut_rows.is_empty() {
            snapshot.tables.set(
                cad_db::TableKind::WeldmentCutList,
                cut_rows
                    .iter()
                    .map(crate::WeldmentCutRow::to_json)
                    .collect(),
            );
        }
        if !self.session.weldment_welds.is_empty() {
            let rows: Vec<serde_json::Value> = self
                .session
                .weldment_welds
                .iter()
                .filter(|weld| {
                    document.drawing.entity(weld.entity).is_some()
                        && document.drawing.entity(weld.member_a).is_some()
                        && document.drawing.entity(weld.member_b).is_some()
                })
                .map(crate::WeldmentWeld::to_json)
                .collect();
            if !rows.is_empty() {
                snapshot.tables.set(cad_db::TableKind::WeldmentWelds, rows);
            }
        }
        if !self.session.feature_rollback.is_empty() {
            snapshot.tables.set(
                cad_db::TableKind::FeatureRollback,
                self.session
                    .feature_rollback
                    .iter()
                    .map(crate::FeatureRollbackMark::to_json)
                    .collect(),
            );
        }
        if !self.session.bom_templates.is_empty() {
            snapshot.tables.set(
                cad_db::TableKind::BomTemplates,
                self.session
                    .bom_templates
                    .iter()
                    .map(crate::BomTemplatePreset::to_json)
                    .collect(),
            );
        }
        if !self.session.bom_derived.is_empty() {
            snapshot.tables.set(
                cad_db::TableKind::DrawingBomDerived,
                self.session
                    .bom_derived
                    .iter()
                    .map(crate::BomDerivedColumn::to_json)
                    .collect(),
            );
        }
        if !self.session.bom_columns.is_empty() {
            snapshot.tables.set(
                cad_db::TableKind::DrawingBomColumns,
                self.session
                    .bom_columns
                    .iter()
                    .map(crate::BomColumn::to_json)
                    .collect(),
            );
        }
        if !self.session.drawing_bom.is_empty() {
            snapshot.tables.set(
                cad_db::TableKind::DrawingBom,
                self.session
                    .drawing_bom
                    .iter()
                    .filter(|table| !table.rollup)
                    .flat_map(crate::DrawingBomTable::to_json)
                    .collect(),
            );
            let rollups: Vec<serde_json::Value> = self
                .session
                .drawing_bom
                .iter()
                .filter(|table| table.rollup)
                .map(crate::app_drawing_bom_rollup::rollup_to_json)
                .collect();
            if !rollups.is_empty() {
                snapshot.tables.set(cad_db::TableKind::BomRollup, rollups);
            }
            // A non-default column template is its own minor-40 row, so a
            // document that never formatted its BOM keeps the 39 tier.
            let templates: Vec<serde_json::Value> = self
                .session
                .drawing_bom
                .iter()
                .filter(|table| table.template != crate::BomTemplate::default())
                .map(|table| table.template.to_json(table.sheet))
                .collect();
            if !templates.is_empty() {
                snapshot
                    .tables
                    .set(cad_db::TableKind::DrawingBomTemplate, templates);
            }
        }
        // Applied part-feature history (minor 38): session metadata beside the
        // already-committed bodies. Rows whose target body is gone (an undone
        // feature) are filtered here, so a save never writes a dangling target.
        if !self.session.feature_history.is_empty() {
            let rows =
                crate::feature_history::to_json(&self.session.feature_history, &document.drawing);
            if !rows.is_empty() {
                snapshot.tables.set(cad_db::TableKind::FeatureHistory, rows);
            }
        }
        if !self.session.constraint_relations.is_empty() {
            let table = crate::constraint::relations_to_table(&self.session.constraint_relations)
                .map_err(CadError::Unsupported)?;
            snapshot
                .tables
                .set(cad_db::TableKind::Constraints, table.to_json());
        }
        Ok(snapshot)
    }
}
