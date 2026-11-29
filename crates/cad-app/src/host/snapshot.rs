//! Snapshot capture/install and the persistence-state accessors (ADR-0037 D1/D2/D12).
//!
//! `cad-db` owns the authoritative content and `cad-store-zip` owns the archive,
//! but neither may name the other (D1). The host is the only layer that holds
//! both a `Document` (units/identity/resource keys) and a database, so the two
//! conversions live here:
//!
//! * [`HostController::snapshot_document`] — database + document state → snapshot,
//!   for an archive write.
//! * [`HostController::install_snapshot`] — snapshot → a whole new authoritative
//!   document, for an archive read.
//!
//! Both keep the two revisions straight (D2): a snapshot carries
//! `manifest.saved_revision` as its revision, and the import baseline travels
//! separately in [`crate::PersistenceState::open_revision`].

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

    /// Install a decoded archive as the authoritative document.
    ///
    /// Mirrors [`HostController::publish_imported`] field by field, except there
    /// is no [`ImportReport`] to publish: the archive *is* the document, so its
    /// header supplies units/identity/resource keys and the name hint comes from
    /// the caller. Every teardown step of the import publish is repeated here —
    /// a missed `reset_for_new_content` leaves an undo record, a selection or a
    /// layer override pointing at the replaced drawing.
    ///
    /// The caller installs the persistence state: `saved_revision` from the
    /// manifest, `open_revision` from the manifest's import baseline (never
    /// derived from the snapshot revision), the document uuid and the foreign
    /// entry list.
    pub fn install_snapshot(
        &mut self,
        snapshot: &cad_db::DocumentSnapshot,
        mut persistence: crate::PersistenceState,
        name_hint: Option<String>,
    ) -> CadResult<()> {
        let mut drawing = DrawingDatabase::from_snapshot(snapshot).map_err(|error| {
            CadError::Unsupported(format!("{}: {}", error.marker, error.detail))
        })?;
        let loaded_mates = match snapshot.tables.get(cad_db::TableKind::Mates) {
            Some(rows) => {
                let table = cad_domain::assembly::MateTable::from_json(rows).map_err(|error| {
                    CadError::Unsupported(format!("assembly.mate.table: {error}"))
                })?;
                let mut mates = crate::assembly::mates_from_table(&table);
                crate::assembly::retain_valid_mates(&mut mates, &drawing);
                crate::assembly::apply_mates_to_database(&mut drawing, &mates)?;
                mates
            }
            None => Vec::new(),
        };
        // The constrained geometry is ordinary element rows; decode the relation
        // table and validate/re-solve it against the loaded drawing before the
        // session is rebuilt. A conflicting or orphaned graph refuses the open
        // instead of presenting an unsolvable document.
        let loaded_columns = match snapshot.tables.get(cad_db::TableKind::DrawingBomColumns) {
            Some(rows) => {
                let mut columns = Vec::with_capacity(rows.len());
                let mut keys = std::collections::BTreeSet::new();
                for row in rows {
                    let column = crate::BomColumn::from_json(row).map_err(|error| {
                        CadError::Unsupported(format!("drawing.bom_column: {error}"))
                    })?;
                    if !keys.insert(column.key.clone()) {
                        return Err(CadError::Unsupported(format!(
                            "drawing.bom_column: duplicate column {}",
                            column.key
                        )));
                    }
                    columns.push(column);
                }
                if columns.len() > crate::drawing_bom::BOM_COLUMN_CAP {
                    return Err(CadError::Unsupported(format!(
                        "drawing.bom_cap: {} extra columns exceed the budget",
                        columns.len()
                    )));
                }
                columns
            }
            None => Vec::new(),
        };
        let loaded_templates = match snapshot.tables.get(cad_db::TableKind::BomTemplates) {
            Some(rows) => {
                let mut presets = Vec::with_capacity(rows.len());
                let mut names = std::collections::BTreeSet::new();
                for row in rows {
                    let preset = crate::BomTemplatePreset::from_json(row).map_err(|error| {
                        CadError::Unsupported(format!("drawing.bom_template_row: {error}"))
                    })?;
                    if !names.insert(preset.name.clone()) {
                        return Err(CadError::Unsupported(format!(
                            "drawing.bom_template_name: duplicate template {}",
                            preset.name
                        )));
                    }
                    presets.push(preset);
                }
                presets
            }
            None => Vec::new(),
        };
        let loaded_derived = match snapshot.tables.get(cad_db::TableKind::DrawingBomDerived) {
            Some(rows) => {
                let mut derived = Vec::with_capacity(rows.len());
                let mut keys = std::collections::BTreeSet::new();
                for row in rows {
                    let column = crate::BomDerivedColumn::from_json(row).map_err(|error| {
                        CadError::Unsupported(format!("drawing.bom_derived_row: {error}"))
                    })?;
                    if !keys.insert(column.key.clone()) {
                        return Err(CadError::Unsupported(format!(
                            "drawing.bom_column_exists: duplicate derived column {}",
                            column.key
                        )));
                    }
                    if !loaded_columns
                        .iter()
                        .any(|extra| extra.key == column.source)
                    {
                        return Err(CadError::Unsupported(format!(
                            "drawing.bom_source: derived column {} names an undefined source {}",
                            column.key, column.source
                        )));
                    }
                    derived.push(column);
                }
                derived
            }
            None => Vec::new(),
        };
        let mut loaded_boms = match snapshot.tables.get(cad_db::TableKind::DrawingBom) {
            Some(rows) => crate::DrawingBomTable::from_json_all(rows)
                .map_err(|error| CadError::Unsupported(format!("drawing.bom_table: {error}")))?,
            None => Vec::new(),
        };
        for table in &loaded_boms {
            if drawing.layout(table.sheet).is_none() {
                return Err(CadError::Unsupported(format!(
                    "drawing.bom_table: rows name layout {} which does not exist",
                    table.sheet.0
                )));
            }
        }
        let template_rows = snapshot
            .tables
            .get(cad_db::TableKind::DrawingBomTemplate)
            .unwrap_or_default();
        for row in template_rows {
            let (sheet, template) = crate::BomTemplate::from_json(row)
                .map_err(|error| CadError::Unsupported(format!("drawing.bom_template: {error}")))?;
            let Some(index) = loaded_boms.iter().position(|table| table.sheet == sheet) else {
                return Err(CadError::Unsupported(format!(
                    "drawing.bom_template_sheet: template names sheet {} with no BOM rows",
                    sheet.0
                )));
            };
            let table = loaded_boms.remove(index);
            let table = table
                .with_template(template)
                .map_err(|error| CadError::Unsupported(format!("drawing.bom_template: {error}")))?;
            loaded_boms.insert(index, table);
        }
        let loaded_rollback_rows = snapshot
            .tables
            .get(cad_db::TableKind::FeatureRollback)
            .map(<[serde_json::Value]>::to_vec)
            .unwrap_or_default();
        for row in snapshot
            .tables
            .get(cad_db::TableKind::BomRollup)
            .unwrap_or_default()
        {
            let table = crate::app_drawing_bom_rollup::rollup_from_json(row).map_err(|error| {
                CadError::Unsupported(format!("drawing.bom_rollup_row: {error}"))
            })?;
            if drawing.layout(table.sheet).is_none() {
                return Err(CadError::Unsupported(format!(
                    "drawing.bom_rollup_row: layout {} does not exist",
                    table.sheet.0
                )));
            }
            loaded_boms.push(table);
        }
        let mut loaded_history = match snapshot.tables.get(cad_db::TableKind::FeatureHistory) {
            Some(rows) => crate::feature_history::from_json(rows).map_err(|error| {
                CadError::Unsupported(format!("feature_history.table: {error}"))
            })?,
            None => Vec::new(),
        };
        crate::feature_history::retain_existing(&mut loaded_history, &drawing);
        let loaded_relations = match snapshot.tables.get(cad_db::TableKind::Constraints) {
            Some(rows) => {
                let table = cad_domain::constraint::ConstraintTable::from_json(rows)
                    .map_err(|error| CadError::Unsupported(format!("constraint.table: {error}")))?;
                let relations = crate::constraint::relations_from_table(&table);
                crate::constraint::loaded_constraint_residual(&relations, &drawing)?;
                relations
            }
            None => Vec::new(),
        };
        // Host-owned vendor semantics travel with the archive (ADR-0030 D7).
        // The database hydration above ignores the table by construction; the
        // document slot is their runtime authority. Rows whose entity id is not
        // in the loaded drawing are stale (the entity was deleted before the
        // save); drop them here and name the count below instead of attaching
        // them to an unrelated entity.
        let stored = snapshot
            .tables
            .get(cad_db::TableKind::Vendor)
            .map(<[serde_json::Value]>::to_vec)
            .unwrap_or_default();
        let (vendor_rows, orphan_rows) =
            super::vendor_semantics::drop_orphan_rows(stored, &drawing);
        persistence.vendor_rows = vendor_rows;
        let semantics_pending = !persistence.vendor_rows.is_empty();
        persistence.vendor_semantics_pending = semantics_pending;
        let loaded_weldment = match snapshot.tables.get(cad_db::TableKind::Weldment) {
            Some(rows) => rows
                .iter()
                .map(crate::WeldmentMember::from_json)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| CadError::Unsupported(format!("weldment.row: {error}")))?
                .into_iter()
                .filter(|member| drawing.entity(member.entity).is_some())
                .collect(),
            None => Vec::new(),
        };
        let loaded_caps = match snapshot.tables.get(cad_db::TableKind::WeldmentFeatures) {
            Some(rows) => rows
                .iter()
                .map(crate::WeldmentEndCap::from_json)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| CadError::Unsupported(format!("weldment.row: {error}")))?
                .into_iter()
                .filter(|cap| {
                    drawing.entity(cap.entity).is_some() && drawing.entity(cap.member).is_some()
                })
                .collect(),
            None => Vec::new(),
        };
        let loaded_gussets = match snapshot.tables.get(cad_db::TableKind::WeldmentGussets) {
            Some(rows) => rows
                .iter()
                .map(crate::WeldmentGusset::from_json)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| CadError::Unsupported(format!("weldment.row: {error}")))?
                .into_iter()
                .filter(|gusset| {
                    drawing.entity(gusset.entity).is_some()
                        && drawing.entity(gusset.member_a).is_some()
                        && drawing.entity(gusset.member_b).is_some()
                })
                .collect(),
            None => Vec::new(),
        };
        let loaded_welds = match snapshot.tables.get(cad_db::TableKind::WeldmentWelds) {
            Some(rows) => rows
                .iter()
                .map(crate::WeldmentWeld::from_json)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| CadError::Unsupported(format!("weldment.row: {error}")))?
                .into_iter()
                .filter(|weld| {
                    drawing.entity(weld.entity).is_some()
                        && drawing.entity(weld.member_a).is_some()
                        && drawing.entity(weld.member_b).is_some()
                })
                .collect(),
            None => Vec::new(),
        };
        let loaded_profiles = match snapshot.tables.get(cad_db::TableKind::WeldmentProfiles) {
            Some(rows) => {
                let mut profiles = Vec::with_capacity(rows.len());
                let mut names = std::collections::BTreeSet::new();
                for row in rows {
                    let profile = crate::WeldProfile::from_json(row).map_err(|error| {
                        CadError::Unsupported(format!("weldment.profile_row: {error}"))
                    })?;
                    if !names.insert(profile.name.clone()) {
                        return Err(CadError::Unsupported(format!(
                            "weldment.profile_exists: duplicate profile {}",
                            profile.name
                        )));
                    }
                    profiles.push(profile);
                }
                profiles
            }
            None => Vec::new(),
        };
        let live_targets: Vec<EntityId> = {
            let mut targets: Vec<EntityId> = loaded_history
                .iter()
                .filter(|feature| drawing.entity(feature.target).is_some())
                .map(|feature| feature.target)
                .collect();
            targets.sort();
            targets.dedup();
            targets
        };
        let loaded_symbols = match snapshot.tables.get(cad_db::TableKind::WeldmentSymbols) {
            Some(rows) => rows
                .iter()
                .map(crate::WeldSymbol::from_json)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| CadError::Unsupported(format!("weldment.symbol_row: {error}")))?
                .into_iter()
                .filter(|symbol| loaded_welds.iter().any(|weld| weld.entity == symbol.member))
                .collect(),
            None => Vec::new(),
        };
        let label = name_hint.unwrap_or_else(|| self.document_name_hint.clone());
        let document = Document {
            id: self.document_id,
            drawing: Arc::new(drawing),
            identity: snapshot.header.identity.clone(),
            units: snapshot.header.units.clone(),
            resource_keys: snapshot.header.resource_keys.clone(),
            // Host-owned metadata travels with the archive (ADR-0037 D11/D14).
            // The database hydration above ignores these rows by construction.
            compat: snapshot
                .tables
                .get(cad_db::TableKind::Compat)
                .map(<[serde_json::Value]>::to_vec)
                .unwrap_or_default(),
            sources: snapshot
                .tables
                .get(cad_db::TableKind::Sources)
                .map(<[serde_json::Value]>::to_vec)
                .unwrap_or_default(),
            persistence,
        };
        self.application
            .workspace
            .documents
            .insert(self.document_id, document);

        // Rebuild everything bound to the previous content identity.
        self.reset_for_new_content();
        self.session.constraint_relations = loaded_relations;
        self.session.assembly_mates = loaded_mates;
        self.session.drawing_bom = loaded_boms;
        self.session.bom_columns = loaded_columns;
        self.session.bom_derived = loaded_derived;
        self.session.bom_templates = loaded_templates;
        let loaded_rollback = {
            let mut marks: Vec<crate::FeatureRollbackMark> = Vec::new();
            for row in &loaded_rollback_rows {
                let order = row
                    .get("order")
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|value| u32::try_from(value).ok())
                    .ok_or_else(|| {
                        CadError::Unsupported(
                            "feature.rollback_row: the row has no u32 order".into(),
                        )
                    })?;
                let target = match row.get("target").and_then(serde_json::Value::as_u64) {
                    Some(target) => EntityId(target as u128),
                    None => {
                        // A minor-42 single-row marker names no target: apply it to
                        // the only applied target when that is unambiguous.
                        let targets = &live_targets;
                        let [target] = targets.as_slice() else {
                            return Err(CadError::Unsupported(format!(
                                "feature.rollback_target: legacy marker is ambiguous across {} targets",
                                targets.len()
                            )));
                        };
                        *target
                    }
                };
                marks.push(crate::FeatureRollbackMark { target, order });
            }
            marks.sort_by_key(|mark| mark.order);
            marks
        };
        self.session.feature_history = loaded_history;
        self.session.feature_rollback = loaded_rollback;
        self.session.weldment_members = loaded_weldment;
        self.session.weldment_caps = loaded_caps;
        self.session.weldment_gussets = loaded_gussets;
        self.session.weldment_welds = loaded_welds;
        self.session.weld_profiles = loaded_profiles;
        self.session.weld_symbols = loaded_symbols;
        self.document_name_hint = label;
        // No connector ran: a `.ymodel` open has no import report and no vendor
        // records. A document with persisted semantics owes a `YANS` pass
        // (ADR-0030 D8); one without any row still stages `Some([])` so the next
        // tick clears the previous pass.
        self.last_import_report = None;
        self.last_vendor_records = Vec::new();
        self.vendor_records_pending = !semantics_pending;
        // Not a localized sentence: the host owns the user-facing status line and
        // reads `document_name_hint` for it (the crate must not hardcode one).
        self.last_status = if orphan_rows == 0 {
            format!("opened {}", self.document_name_hint)
        } else {
            format!(
                "opened {} (vendor.orphan_rows: {orphan_rows})",
                self.document_name_hint
            )
        };
        Ok(())
    }

    /// Replace the document's unit context (ADR-0037 D9).
    ///
    /// This is a **document-header** change, not scene geometry: the units live
    /// on the `Document` slot, so the database learns about it through
    /// [`cad_db::DrawingDatabase::note_document_header_change`] — one revision
    /// that dirties only `document.json`, exactly what the next save's header
    /// write needs. The session generation advances the same way a view/command
    /// outcome does, so a host republishes its snapshot instead of showing the
    /// previous units.
    ///
    /// Identical units are a **no-op**: no revision, no generation bump, no
    /// status. A caller that re-applies the configured units (for example after
    /// an open) must not manufacture an edit.
    pub fn set_units(&mut self, units: cad_domain::UnitContext) -> CadResult<()> {
        let changed = {
            let document = self
                .application
                .workspace
                .documents
                .get_mut(&self.document_id)
                .ok_or_else(|| CadError::InvalidInput("no document is open".into()))?;
            if document.units == units {
                return Ok(());
            }
            document.units = units;
            let drawing = Arc::make_mut(&mut document.drawing);
            drawing.note_document_header_change(
                crate::app_drawing::next_transaction_id(),
                "units changed",
            );
            true
        };
        if changed {
            self.session.generation = self.session.generation.saturating_add(1);
            // The document slot is the authority; this is the host's own status
            // line (not a catalog key), like `install_snapshot`'s "opened …".
            let unit_label = self
                .application
                .workspace
                .documents
                .get(&self.document_id)
                .map(|document| document.units.label().to_string())
                .unwrap_or_else(|| "drawing units".to_string());
            self.last_status = format!("units changed: display in {unit_label}");
        }
        Ok(())
    }

    /// The current document's persistence state, if a document is open.
    pub fn persistence(&self) -> Option<&crate::PersistenceState> {
        self.application
            .workspace
            .documents
            .get(&self.document_id)
            .map(|document| &document.persistence)
    }

    /// Accumulate one commit's [`cad_db::ChangeScope`] into this document's
    /// unsaved dirty set (ADR-0037 D8/D12 Phase 2).
    ///
    /// Merge is a union, so a commit reachable through both the outer outcome and
    /// a traced command may be noted twice without changing the answer. Hosts
    /// call this for publishes that bypass the wrappers below (the engine request
    /// funnel), so there is one accumulated set rather than per-path copies.
    pub fn note_change_scope(&mut self, scope: &cad_db::ChangeScope) {
        self.dirty_scope.merge(scope);
    }

    /// The dirty set accumulated since the last save/open/close.
    ///
    /// Read-only: the saver clones this as the `dirty` half of the archive write.
    /// It is empty right after a durable save, an open, a New or a Close.
    pub fn dirty_scope(&self) -> &cad_db::ChangeScope {
        &self.dirty_scope
    }

    /// Mark the host-owned report/vendor tables dirty after an import publish.
    ///
    /// `tables/compat.json`, `tables/sources.json` and `tables/vendor.json` are
    /// written from the `Document` slot, not from `cad-db`, so no database commit
    /// would otherwise name them. Called **after**
    /// [`HostController::reset_for_new_content`], which clears the accumulated
    /// scope because it described the replaced document.
    pub(super) fn mark_import_metadata_dirty(&mut self) {
        self.dirty_scope.table(cad_db::TableKind::Compat);
        self.dirty_scope.table(cad_db::TableKind::Sources);
        self.dirty_scope.table(cad_db::TableKind::Vendor);
    }

    /// Append one export report to the document's persisted compatibility table.
    ///
    /// Called by the Save As funnel **after** the exported file is durable
    /// (`crates/cad-host/src/save.rs`), so the report of the file just written
    /// travels with the document the next time its `.ymodel` archive is saved.
    /// It is metadata about a projection, not document content: a failure to
    /// record must never fail the save that already wrote its bytes.
    ///
    /// Only the newest [`MAX_EXPORT_RECORDS`] rows are retained: repeated exports
    /// would otherwise grow the document (and its archive) without bound. The
    /// oldest rows are dropped first, so the table stays a bounded recent history
    /// rather than an ever-growing log.
    ///
    /// Returns an explicit error when no document is open: silently dropping the
    /// record would claim the report was persisted.
    pub fn record_export_report(&mut self, report: &CompatReport) -> CadResult<()> {
        let record = report_json::compat_report_to_json(report);
        let document = self
            .application
            .workspace
            .documents
            .get_mut(&self.document_id)
            .ok_or_else(|| CadError::InvalidInput("no document is open".into()))?;
        document.compat.push(record);
        // Bounded **export** history: keep every import record (the document's
        // provenance) and only the newest `MAX_EXPORT_RECORDS` export rows.
        // `retain` walks front to back, so the oldest export rows go first.
        let is_export = |row: &serde_json::Value| {
            row.get("direction").and_then(serde_json::Value::as_str) == Some("export")
        };
        let export_rows = document.compat.iter().filter(|row| is_export(row)).count();
        let mut excess = export_rows.saturating_sub(MAX_EXPORT_RECORDS);
        if excess > 0 {
            document.compat.retain(|row| {
                if excess > 0 && is_export(row) {
                    excess -= 1;
                    false
                } else {
                    true
                }
            });
        }
        self.dirty_scope.table(cad_db::TableKind::Compat);
        Ok(())
    }

    /// Record that the document's file now holds `saved` (D12 step 5).
    ///
    /// Called only after the bytes are durably on disk. The import baseline
    /// (`open_revision`) is deliberately untouched: it never advances across
    /// saves, or the L0 passthrough predicate would become satisfiable again
    /// (D2).
    ///
    /// Clearing the accumulated dirty scope here — together with
    /// [`HostController::record_saved_archive`]'s retained bytes — is what makes
    /// "the file holds this and there is nothing outstanding" one atomic fact;
    /// a write failure must never reach this method (ADR-0037 D8/D12 Phase 2).
    pub fn mark_saved(
        &mut self,
        saved: Revision,
        document_uuid: Option<String>,
        foreign_entries: Vec<String>,
    ) {
        if let Some(document) = self
            .application
            .workspace
            .documents
            .get_mut(&self.document_id)
        {
            document.persistence.saved_revision = saved;
            document.persistence.document_uuid = document_uuid;
            document.persistence.foreign_entries = foreign_entries;
        }
        self.dirty_scope = cad_db::ChangeScope::default();
    }

    /// Record the save instant the durable write carried.
    ///
    /// Called only after the archive bytes are on disk, with the same instant
    /// the snapshot was encoded with, so the live `TIME`/`EDITTIME` report and
    /// the archive cannot disagree. Persistence metadata only: no revision, no
    /// `ChangeSet`, no undo step and no dirty scope.
    pub fn record_document_saved_at(&mut self, saved_at: u64) {
        if let Some(document) = self
            .application
            .workspace
            .documents
            .get_mut(&self.document_id)
        {
            Arc::make_mut(&mut document.drawing).record_document_saved_at(saved_at);
        }
    }

    /// Retain the bytes just committed to the document's own file.
    ///
    /// They become the base of the next save: its live entries are the ones a
    /// narrowed write keeps and its unknown entries are copied through. Never
    /// the save target — a Save As carries these bytes forward instead of
    /// adopting the destination file's contents (ADR-0037 D8/D11/D12 Phase 2).
    ///
    /// Called only after the same durable write as [`HostController::mark_saved`].
    pub fn record_saved_archive(&mut self, bytes: Arc<[u8]>) {
        if let Some(document) = self
            .application
            .workspace
            .documents
            .get_mut(&self.document_id)
        {
            document.persistence.archive_bytes = Some(bytes);
        }
    }

    /// Record the `sha256` of the bytes the document was last opened from or
    /// saved to, so the next in-place save can detect an external edit.
    pub fn set_source_sha256(&mut self, source_sha256: Option<String>) {
        if let Some(document) = self
            .application
            .workspace
            .documents
            .get_mut(&self.document_id)
        {
            document.persistence.source_sha256 = source_sha256;
        }
    }

    /// Whether the open document changed since its last save (D12).
    ///
    /// A closed document has no persistence state and is never dirty.
    pub fn is_dirty(&self) -> bool {
        let Some(document) = self.application.workspace.documents.get(&self.document_id) else {
            return false;
        };
        document.persistence.is_dirty(document.drawing.revision())
    }
}
