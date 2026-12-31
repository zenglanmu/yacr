#![allow(unused_imports, unused_macros)]
use std::sync::Arc;

use super::*;

/// The number of export reports [`HostController::record_export_report`] keeps.
///
/// Repeated Save As calls must not grow the document without bound; the table is
/// a bounded recent history, so the oldest rows are dropped first.
pub const MAX_EXPORT_RECORDS: usize = 32;

/// Everything one encode needs, captured on the owner thread and safe to move to
/// a worker.
///
/// The drawing `Arc` is the authoritative database; the host/session tables are
/// already built (they are row-level metadata, not geometry). `saved_at` is the
/// save path's one clock read or `None` for a recovery snapshot. Nothing here
/// mutates the document.
#[derive(Clone)]
pub struct SnapshotInput {
    drawing: Arc<cad_db::DrawingDatabase>,
    units: cad_domain::UnitContext,
    identity: cad_domain::DocumentIdentity,
    resource_keys: Vec<String>,
    revision: cad_domain::Revision,
    saved_at: Option<u64>,
    /// Live `document.json` scalars from the document slot. They override the
    /// database's import/snapshot seed so a slot-only switch is persisted.
    application_domain: Option<cad_domain::ApplicationDomain>,
    embed_resources: bool,
    /// Live session file-level settings (`SNAPUNIT`/`GRID`/.../`TEXTSTYLE`).
    /// They override the database header seed so a session switch is persisted.
    file_settings: cad_db::DocumentFileSettings,
    /// Live session named UCS table (definition order); overrides the header seed.
    named_ucs: Vec<cad_db::NamedUcsEntry>,
    /// Live session `MLSTYLE` table; overrides the header seed.
    multiline_styles: cad_db::DocumentMultilineStyles,
    /// Live session named layer-state store; overrides the header seed.
    layer_states: cad_db::DocumentLayerStates,
    /// Live session named page-setup library; overrides the header seed.
    page_setups: cad_db::DocumentPageSetups,
    tables: Vec<(cad_db::TableKind, Vec<serde_json::Value>)>,
}

impl SnapshotInput {
    /// Encode the captured document. Safe to run on a worker: it reads only the
    /// captured `Arc` and owned metadata.
    pub fn build(&self) -> CadResult<cad_db::DocumentSnapshot> {
        let mut snapshot = self
            .drawing
            .snapshot_at(
                self.units.clone(),
                self.identity.clone(),
                self.resource_keys.clone(),
                self.revision,
                self.saved_at,
            )
            // A marker, not prose: callers match on `ymodel.*` (D13).
            .map_err(|error| {
                CadError::Unsupported(format!("{}: {}", error.marker, error.detail))
            })?;
        // The database copy is only the import/archive seed; the live document
        // slot is the authority for these `document.json` scalars.
        snapshot.header.application_domain = self.application_domain;
        snapshot.header.embed_resources = self.embed_resources;
        // The session is the live owner of the file-level settings and the
        // named UCS table; the database copy is only the import/archive seed.
        snapshot
            .set_file_settings(&self.file_settings)
            .map_err(|error| {
                CadError::Unsupported(format!("{}: {}", error.marker, error.detail))
            })?;
        snapshot.set_named_ucs(&self.named_ucs).map_err(|error| {
            CadError::Unsupported(format!("{}: {}", error.marker, error.detail))
        })?;
        snapshot
            .set_multiline_styles(&self.multiline_styles)
            .map_err(|error| {
                CadError::Unsupported(format!("{}: {}", error.marker, error.detail))
            })?;
        snapshot
            .set_layer_states(&self.layer_states)
            .map_err(|error| {
                CadError::Unsupported(format!("{}: {}", error.marker, error.detail))
            })?;
        snapshot
            .set_page_setups(&self.page_setups)
            .map_err(|error| {
                CadError::Unsupported(format!("{}: {}", error.marker, error.detail))
            })?;
        for (kind, rows) in &self.tables {
            snapshot.tables.set(*kind, rows.clone());
        }
        Ok(snapshot)
    }

    /// The database revision this input was captured from.
    pub fn revision(&self) -> cad_domain::Revision {
        self.revision
    }

    /// The authoritative database allocation the input refers to.
    pub fn drawing(&self) -> &Arc<cad_db::DrawingDatabase> {
        &self.drawing
    }
}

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
        self.capture_snapshot_input(saved_at)?.build()
    }

    /// Capture the owner-thread half of a snapshot without encoding any geometry.
    ///
    /// The slow `DrawingDatabase::snapshot_at` runs in [`SnapshotInput::build`],
    /// so a caller (the recovery writer) can move the encode to a worker. The
    /// row tables built here are document/session metadata; a document with none
    /// of them is the common case.
    pub fn capture_snapshot_input(&self, saved_at: Option<u64>) -> CadResult<SnapshotInput> {
        let document = self
            .application
            .workspace
            .documents
            .get(&self.document_id)
            .ok_or_else(|| CadError::InvalidInput("no document is open".into()))?;
        Ok(SnapshotInput {
            drawing: Arc::clone(&document.drawing),
            units: document.units.clone(),
            identity: document.identity.clone(),
            resource_keys: document.resource_keys.clone(),
            revision: document.revision(),
            saved_at,
            application_domain: document.persistence.header.application_domain,
            embed_resources: document.persistence.header.embed_resources,
            file_settings: self.session.persisted_file_settings(),
            named_ucs: self.session.persisted_named_ucs(),
            multiline_styles: self.session.persisted_multiline_styles(),
            layer_states: self.session.persisted_layer_states(),
            page_setups: self.session.persisted_page_setups(),
            tables: self.snapshot_tables(document)?,
        })
    }

    /// Host-owned and session-owned tables carried beside the database snapshot.
    fn snapshot_tables(
        &self,
        document: &crate::Document,
    ) -> CadResult<Vec<(cad_db::TableKind, Vec<serde_json::Value>)>> {
        let mut tables: Vec<(cad_db::TableKind, Vec<serde_json::Value>)> = Vec::new();
        // Host-owned metadata (ADR-0037 D11/D14): the database snapshot never
        // produces these rows, so the document slot supplies them here. An empty
        // vector is an empty table, not an absent one: the document really has
        // no report/source rows.
        tables.push((cad_db::TableKind::Compat, document.compat.clone()));
        tables.push((cad_db::TableKind::Sources, document.sources.clone()));
        // Vendor semantics are host-owned too (ADR-0030 D7), but unlike the two
        // report tables an **empty** table must not be written: the table is the
        // minor-12 tier, so a document with no vendor rows has to stay at the
        // minor its other features imply. `set` only when the document really
        // has rows.
        if !document.persistence.vendor_rows.is_empty() {
            tables.push((
                cad_db::TableKind::Vendor,
                document.persistence.vendor_rows.clone(),
            ));
        }
        // The session owns the 2D constraint graph; the archive stores it beside
        // the already-solved element rows (minor 33; axis/coordinate rows make it 34). No table row is invented
        // for an empty relation set.
        if !self.session.assembly_mates.is_empty() {
            let table = crate::assembly::mates_to_table(&self.session.assembly_mates)
                .map_err(CadError::Unsupported)?;
            tables.push((cad_db::TableKind::Mates, table.to_json()));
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
                tables.push((cad_db::TableKind::Weldment, rows));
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
                tables.push((cad_db::TableKind::WeldmentFeatures, rows));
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
                tables.push((cad_db::TableKind::WeldmentGussets, rows));
            }
        }
        if !self.session.weld_symbols.is_empty() {
            tables.push((
                cad_db::TableKind::WeldmentSymbols,
                self.session
                    .weld_symbols
                    .iter()
                    .filter(|symbol| document.drawing.entity(symbol.member).is_some())
                    .map(crate::WeldSymbol::to_json)
                    .collect(),
            ));
        }
        if !self.session.weld_profiles.is_empty() {
            tables.push((
                cad_db::TableKind::WeldmentProfiles,
                self.session
                    .weld_profiles
                    .iter()
                    .map(crate::WeldProfile::to_json)
                    .collect(),
            ));
        }
        let cut_rows = crate::weldment_cut_rows(&self.session.weldment_members, &document.drawing);
        if !cut_rows.is_empty() {
            tables.push((
                cad_db::TableKind::WeldmentCutList,
                cut_rows
                    .iter()
                    .map(crate::WeldmentCutRow::to_json)
                    .collect(),
            ));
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
                tables.push((cad_db::TableKind::WeldmentWelds, rows));
            }
        }
        if !self.session.feature_rollback.is_empty() {
            tables.push((
                cad_db::TableKind::FeatureRollback,
                self.session
                    .feature_rollback
                    .iter()
                    .map(crate::FeatureRollbackMark::to_json)
                    .collect(),
            ));
        }
        if !self.session.bom_templates.is_empty() {
            tables.push((
                cad_db::TableKind::BomTemplates,
                self.session
                    .bom_templates
                    .iter()
                    .map(crate::BomTemplatePreset::to_json)
                    .collect(),
            ));
        }
        if !self.session.bom_derived.is_empty() {
            tables.push((
                cad_db::TableKind::DrawingBomDerived,
                self.session
                    .bom_derived
                    .iter()
                    .map(crate::BomDerivedColumn::to_json)
                    .collect(),
            ));
        }
        // Drawing revision rows (minor 80; date/approved details raise the tier
        // to 84): session metadata written only when the document actually holds
        // at least one row. The revision rows are the table rows; the inserted
        // paper table is ordinary sheet geometry and is not duplicated here.
        if !self.session.revisions.is_empty() {
            tables.push((
                cad_db::TableKind::DrawingRevisions,
                self.session
                    .revisions
                    .iter()
                    .map(crate::RevisionRow::to_json)
                    .collect(),
            ));
        }
        if !self.session.bom_columns.is_empty() {
            tables.push((
                cad_db::TableKind::DrawingBomColumns,
                self.session
                    .bom_columns
                    .iter()
                    .map(crate::BomColumn::to_json)
                    .collect(),
            ));
        }
        if !self.session.drawing_bom.is_empty() {
            tables.push((
                cad_db::TableKind::DrawingBom,
                self.session
                    .drawing_bom
                    .iter()
                    .filter(|table| !table.rollup)
                    .flat_map(crate::DrawingBomTable::to_json)
                    .collect(),
            ));
            let rollups: Vec<serde_json::Value> = self
                .session
                .drawing_bom
                .iter()
                .filter(|table| table.rollup)
                .map(crate::app_drawing_bom_rollup::rollup_to_json)
                .collect();
            if !rollups.is_empty() {
                tables.push((cad_db::TableKind::BomRollup, rollups));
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
                tables.push((cad_db::TableKind::DrawingBomTemplate, templates));
            }
        }
        // Applied part-feature history (minor 38): session metadata beside the
        // already-committed bodies. Rows whose target body is gone (an undone
        // feature) are filtered here, so a save never writes a dangling target.
        if !self.session.feature_history.is_empty() {
            let rows =
                crate::feature_history::to_json(&self.session.feature_history, &document.drawing);
            if !rows.is_empty() {
                tables.push((cad_db::TableKind::FeatureHistory, rows));
            }
        }
        if !self.session.constraint_relations.is_empty() {
            let table = crate::constraint::relations_to_table(&self.session.constraint_relations)
                .map_err(CadError::Unsupported)?;
            tables.push((cad_db::TableKind::Constraints, table.to_json()));
        }
        // Persisted DRAWVIEW ... ROTATE records (minor 99): host/session
        // metadata for the current document only, written only when at least
        // one rotated projected view exists.
        let rotation_rows =
            crate::app_drawing_view_rotations::rows_to_json(&self.application, document.id)
                .map_err(|error| {
                    CadError::Unsupported(format!("drawing.view_rotation_row: {error}"))
                })?;
        if !rotation_rows.is_empty() {
            tables.push((cad_db::TableKind::DrawingViewRotations, rotation_rows));
        }
        // Persisted model-document source-view records (minor 127):
        // host/session metadata for the current document only, written only
        // when at least one active VIEWBASE/VIEWPROJ record exists.
        let view_record_rows =
            crate::app_drawing_viewbase::rows_to_json(&self.application, document.id).map_err(
                |error| CadError::Unsupported(format!("viewbase.view_record_row: {error}")),
            )?;
        if !view_record_rows.is_empty() {
            tables.push((cad_db::TableKind::DrawingViewRecords, view_record_rows));
        }
        Ok(tables)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_send<T: Send>() {}

    #[test]
    fn snapshot_input_is_send_and_round_trips_the_same_bytes_as_the_inline_path() {
        assert_send::<SnapshotInput>();
        let controller =
            HostController::with_blank_document([800.0, 600.0]).expect("blank document");
        let input = controller.capture_snapshot_input(None).expect("capture");
        let built = input.build().expect("build");
        assert_eq!(
            built,
            controller.snapshot_document().expect("inline snapshot"),
            "capture -> build must equal the one-shot snapshot"
        );
    }

    #[test]
    fn the_document_slot_overrides_the_database_header_seed() {
        let mut controller =
            HostController::with_blank_document([800.0, 600.0]).expect("blank document");
        controller
            .set_application_domain("bim")
            .expect("domain write");
        controller
            .set_embed_resources(true)
            .expect("self-containment write");
        let snapshot = controller.snapshot_document().expect("snapshot");
        assert_eq!(
            snapshot.header.application_domain,
            Some(cad_domain::ApplicationDomain::Bim)
        );
        assert!(snapshot.header.embed_resources);
    }
}
