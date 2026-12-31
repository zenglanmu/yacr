#![allow(unused_imports, unused_macros)]
use super::*;

impl HostController {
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
        let loaded_view_rotations =
            match snapshot.tables.get(cad_db::TableKind::DrawingViewRotations) {
                Some(rows) => {
                    crate::app_drawing_view_rotations::rows_from_json(rows).map_err(|error| {
                        CadError::Unsupported(format!("drawing.view_rotation_row: {error}"))
                    })?
                }
                None => Vec::new(),
            };
        let loaded_view_records = match snapshot.tables.get(cad_db::TableKind::DrawingViewRecords) {
            Some(rows) => crate::app_drawing_viewbase::rows_from_json(rows).map_err(|error| {
                CadError::Unsupported(format!("viewbase.view_record_row: {error}"))
            })?,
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
        let loaded_revisions = match snapshot.tables.get(cad_db::TableKind::DrawingRevisions) {
            Some(rows) => {
                let mut revisions: Vec<crate::RevisionRow> = Vec::with_capacity(rows.len());
                let mut labels = std::collections::BTreeSet::new();
                for row in rows {
                    let revision =
                        crate::RevisionRow::from_json(row).map_err(CadError::Unsupported)?;
                    if !labels.insert(revision.label.clone()) {
                        return Err(CadError::Unsupported(format!(
                            "drawing.revision_duplicate: duplicate revision label {}",
                            revision.label
                        )));
                    }
                    revisions.push(revision);
                }
                if revisions.len() > crate::REVISION_ROW_CAP {
                    return Err(CadError::Unsupported(format!(
                        "drawing.revision.cap: {} revision rows exceed the budget",
                        revisions.len()
                    )));
                }
                revisions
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
            super::super::vendor_semantics::drop_orphan_rows(stored, &drawing);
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
        // The archive's header scalars become the live document slot values.
        persistence.header.application_domain = snapshot.header.application_domain;
        persistence.header.embed_resources = snapshot.header.embed_resources;
        persistence.header.revision_offset = 0;
        // The archive's file-level settings, named UCS table, `MLSTYLE` table
        // and named layer states are the baseline the live session is restored
        // to below; a document with no such block decodes to the documented
        // defaults.
        let loaded_file_settings = drawing.file_settings().clone();
        let loaded_named_ucs = drawing.named_ucs().to_vec();
        let loaded_multiline_styles = drawing.multiline_styles().clone();
        let loaded_layer_states = drawing.layer_states().clone();
        let loaded_page_setups = drawing.page_setups().clone();
        persistence.header.file_settings = loaded_file_settings.clone();
        persistence.header.named_ucs = loaded_named_ucs.clone();
        persistence.header.multiline_styles = loaded_multiline_styles.clone();
        persistence.header.layer_states = loaded_layer_states.clone();
        persistence.header.page_setups = loaded_page_setups.clone();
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
        for (layout, layer, rotation) in loaded_view_rotations {
            self.application
                .drawing_view_rotations
                .insert((self.document_id, layout, layer), rotation);
        }
        for (layout, layer, record) in loaded_view_records {
            self.application
                .drawing_view_records
                .insert((self.document_id, layout, layer), record);
        }
        self.session.constraint_relations = loaded_relations;
        self.session.assembly_mates = loaded_mates;
        self.session.drawing_bom = loaded_boms;
        self.session.bom_columns = loaded_columns;
        self.session.bom_derived = loaded_derived;
        self.session.bom_templates = loaded_templates;
        self.session.revisions = loaded_revisions;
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
        // Restore the file-level settings, named UCS table and `MLSTYLE` table
        // after the session was rebuilt for the new content identity. The
        // values were decoded and validated by the header codec; the restore
        // bypasses command authorization so opening works in either app mode.
        self.session.restore_file_settings(&loaded_file_settings);
        self.session.restore_named_ucs(loaded_named_ucs);
        self.session
            .restore_multiline_styles(&loaded_multiline_styles);
        self.session.restore_layer_states(&loaded_layer_states);
        self.session.restore_page_setups(&loaded_page_setups);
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
}
