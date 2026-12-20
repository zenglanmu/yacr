//! `PURGE` / `-PURGE`: remove unused named objects through the sanctioned delete
//! paths (split out of `app_utility` so that file stays inside the code-size
//! gate).
//!
//! Two forms share this handler:
//!
//! * the whole-category form (`PURGE`,
//!   `PURGE LAYER|BLOCK|STYLE|LINETYPE|DIMSTYLE|MLEADERSTYLE|MATERIAL|GROUP`)
//!   attempts every row of the targeted tables;
//! * the named form (`PURGE <KIND> <name>...`) targets only the queried rows;
//!   an unknown, ambiguous, in-use or undeletable name becomes a named
//!   per-object refusal that removes nothing, while the remaining names of the
//!   same invocation are still processed.
//!
//! Layer rows go through the ordinary `DELETELAYER` command path, so PURGE keeps
//! its documented non-undoable layer behaviour (it is out of scope for the
//! one-step layer lane). Block definitions, text styles, linetypes, dimension
//! styles and multileader styles go through the database's validated style/block
//! batches and are staged as **one batch / one transaction / one undo step** per
//! invocation, so undo restores every purged row and every purged block member.
//! Material rows live in the document material table, which has its own commit
//! lane: they are staged as their own one-transaction/one-undo-step write when
//! the invocation targets materials. Persisted groups (`tables/groups.json`)
//! use the group table's own commit lane: an **empty** group is unused and is
//! removed in its own one-transaction/one-undo-step batch, while a group that
//! still holds members is in use (`group.in_use`) and stays. Each in-use,
//! default or current object is a named per-object refusal that removes nothing.
//!
//! **Pending categories**: named layer states and multiline styles live in the
//! session-owned header blocks (`document.json` → `variables.layer_states` /
//! `variables.multiline_styles`), not in a drawing table with a validated delete
//! batch and history lane. Their "unused" rule cannot be confirmed (a layer
//! state is a deliberate snapshot rather than a reference, and the live session
//! store is the authority), so `PURGE` does not touch them and the Purge dialog
//! keeps them as explicit unmodelled rows.
//!
//! **Declared limits**: an unnamed block-definition row (import-only, not
//! addressable by name) is not a purge candidate; and a block freed only by
//! this same invocation deleting the block that referenced it stays until the
//! next `PURGE` (nested items are not modelled).

use super::*;

use crate::app_drawing::next_transaction_id;
use crate::app_utility::{document_drawing, purge_table_kinds, with_payload};
use cad_db::{DEFAULT_DIM_STYLE_NAME, DEFAULT_LAYER_NAME};
use cad_history::DrawingUndoRecord;

impl Application {
    /// `PURGE` / `-PURGE` / `PURGE <KIND> [<name>...]`: remove unused named
    /// objects through the sanctioned delete paths.
    ///
    /// Layer rows go through [`Self::layer_command_without_history`] with the
    /// ordinary `DELETELAYER` payload, so the active-layer fallback and override
    /// cleanup are the existing ones while PURGE keeps its documented
    /// non-undoable layer behaviour (it is out of scope for the one-step layer
    /// lane). Each non-default layer is reported as removed or refused (an in-use
    /// layer is refused by the database).
    ///
    /// Block definitions, text styles, linetypes, dimension styles and
    /// multileader styles are removed through the database's validated delete
    /// batches, staged as **one batch** so a single invocation is one transaction
    /// / **one undo step** (undo restores the rows and every purged block
    /// member). Material rows use the document material document's own write
    /// lane, one transaction / one undo step of their own; empty groups use the
    /// group table's own commit lane, one transaction / one undo step of their
    /// own. A row that is in use, a protected default or the session's current
    /// style is a named per-object refusal that removes nothing:
    ///
    /// | kind | refusal |
    /// | --- | --- |
    /// | block | `block.in_use` — an `INSERT` outside the definition |
    /// | style | `style.in_use` (entity / DIMSTYLE / MLEADERSTYLE), `style.standard_undeletable` or `style.current_undeletable` |
    /// | linetype | `linetype.in_use` (layer row / entity name) or `linetype.continuous_undeletable` |
    /// | dimstyle | `dimstyle.in_use` (dimension), `dimstyle.standard_undeletable` or `dimstyle.current_undeletable` |
    /// | mleaderstyle | `mleaderstyle.in_use` (multileader), `mleaderstyle.standard_undeletable` or `mleaderstyle.current_undeletable` |
    /// | material | `material.in_use` (entity or face assignment) |
    /// | group | `group.in_use` (the group still holds members) |
    ///
    /// The named form resolves each name against the drawing's own table with
    /// the same exact-then-unique case-insensitive rule `RENAME` uses, so an
    /// unknown (`<kind>.unknown`), ambiguous (`<kind>.ambiguous`) or empty
    /// (`<kind>.name_empty`) name is a stable refusal rather than a silent skip.
    /// Duplicate names in one line are applied once.
    pub(crate) fn purge(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (target, requested_names): (PurgeTarget, Option<&[String]>) = match &command.payload {
            CommandPayload::None => (PurgeTarget::All, None),
            CommandPayload::Purge(target) => (*target, None),
            CommandPayload::PurgeNamed(target, names) => {
                if matches!(*target, PurgeTarget::All) {
                    return Err(CadError::InvalidInput(
                        "PURGE named form needs LAYER, BLOCK, STYLE, LINETYPE, DIMSTYLE, \
                         MLEADERSTYLE, MATERIAL or GROUP"
                            .into(),
                    ));
                }
                if names.is_empty() {
                    return Err(CadError::InvalidInput(
                        "PURGE <KIND> <name>... needs at least one object name".into(),
                    ));
                }
                (*target, Some(names.as_slice()))
            }
            _ => {
                return Err(CadError::InvalidInput(
                    "PURGE takes no payload or one named kind".into(),
                ))
            }
        };
        let mut diagnostics = Vec::new();
        let mut changes: Option<Arc<ChangeSet>> = None;

        // 1. Layer rows: unchanged (the `DELETELAYER` path, no history).
        let mut layers_removed = 0usize;
        if matches!(target, PurgeTarget::All | PurgeTarget::Layer) {
            let drawing = document_drawing(self, command)?;
            let names: Vec<String> = match requested_names {
                Some(names) => unique_names(names),
                None => drawing
                    .layers()
                    .filter(|layer| layer.name != DEFAULT_LAYER_NAME)
                    .map(|layer| layer.name.clone())
                    .collect(),
            };
            for name in names {
                let inner = with_payload(
                    command,
                    CommandId::DeleteLayer,
                    CommandPayload::DeleteLayer {
                        layer: name.clone(),
                    },
                );
                match self.layer_command_without_history(session, &inner) {
                    Ok(outcome) => {
                        layers_removed += 1;
                        changes = merge_changes(changes, outcome.changes);
                        diagnostics.extend(outcome.diagnostics);
                        diagnostics.push(Diagnostic {
                            object: None,
                            code: "purge.layer_removed".into(),
                            message: format!("PURGE: removed unused layer '{name}'"),
                        });
                    }
                    Err(error) => diagnostics.push(Diagnostic {
                        object: None,
                        code: "purge.layer_refused".into(),
                        message: format!(
                            "PURGE: layer '{name}' was not removed: {}",
                            refusal_text(&error)
                        ),
                    }),
                }
            }
        }

        // 2. Block / style / linetype tables: one batch, one undo step.
        let kinds = purge_table_kinds(target);
        let mut tables_removed = 0usize;
        if !kinds.is_empty() {
            let (removed, table_changes, table_diagnostics) =
                self.purge_named_tables(session, command, &kinds, requested_names)?;
            tables_removed = removed;
            changes = merge_changes(changes, table_changes);
            diagnostics.extend(table_diagnostics);
        }

        // 3. Materials: the material table has its own commit lane, so this is
        // one transaction / one undo step of its own.
        let mut materials_removed = 0usize;
        if matches!(target, PurgeTarget::All | PurgeTarget::Material) {
            let (removed, material_changes, material_diagnostics) =
                self.purge_materials(command, requested_names)?;
            materials_removed = removed;
            changes = merge_changes(changes, material_changes);
            diagnostics.extend(material_diagnostics);
        }

        // 4. Empty groups: the group table has its own commit lane, so this is
        // one transaction / one undo step of its own.
        let mut groups_removed = 0usize;
        if matches!(target, PurgeTarget::All | PurgeTarget::Group) {
            let (removed, group_changes, group_diagnostics) =
                self.purge_groups(command, requested_names)?;
            groups_removed = removed;
            changes = merge_changes(changes, group_changes);
            diagnostics.extend(group_diagnostics);
        }

        let total_removed = layers_removed + tables_removed + materials_removed + groups_removed;
        diagnostics.push(Diagnostic {
            object: None,
            code: if total_removed == 0 {
                "purge.none".into()
            } else {
                "purge.summary".into()
            },
            message: format!(
                "PURGE: {layers_removed} unused layer row(s) removed (layer deletions are not \
                 undoable), {tables_removed} unused block/style/linetype/dimstyle/mleaderstyle \
                 row(s) removed in one undo step, {materials_removed} unused material row(s) \
                 removed in their own undo step, and {groups_removed} unused empty group row(s) \
                 removed in their own undo step"
            ),
        });
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    /// The block/style/linetype half of `PURGE`: one batch, one undo step.
    ///
    /// Eligibility is asked of the database (`ensure_*_deletable`) **before** the
    /// batch is built, so an in-use row becomes a named per-object diagnostic
    /// instead of aborting the whole invocation. The batch validators still run
    /// inside the write, so a stale eligibility answer refuses the whole write and
    /// changes nothing.
    fn purge_named_tables(
        &mut self,
        session: &SessionState,
        command: &Command,
        kinds: &[NamedObjectKind],
        requested_names: Option<&[String]>,
    ) -> CadResult<(usize, Option<Arc<ChangeSet>>, Vec<Diagnostic>)> {
        use cad_db::{
            BlockPatch, BlockRow, DimStylePatch, MLeaderStylePatch, StylePatch, StyleTableChanges,
        };

        let drawing = document_drawing(self, command)?.as_ref().clone();
        let mut diagnostics = Vec::new();
        let mut block_changes: Vec<(cad_domain::BlockId, Option<BlockRow>)> = Vec::new();
        let mut style_changes: Vec<(cad_domain::StyleId, Option<cad_db::Style>)> = Vec::new();
        let mut linetype_changes: Vec<(cad_domain::LinetypeId, Option<cad_db::LineType>)> =
            Vec::new();
        let mut dim_style_changes: Vec<(cad_domain::DimStyleId, Option<cad_db::DimStyle>)> =
            Vec::new();
        let mut mleader_style_changes: Vec<(
            cad_domain::MLeaderStyleId,
            Option<cad_db::MLeaderStyle>,
        )> = Vec::new();
        let mut entity_changes: Vec<(cad_domain::EntityId, Option<cad_db::DbEntity>)> = Vec::new();
        let mut block_patches = Vec::new();
        let mut style_patches = Vec::new();
        let mut linetype_patches = Vec::new();
        let mut dim_style_patches = Vec::new();
        let mut mleader_style_patches = Vec::new();
        let mut member_patches = Vec::new();
        let mut removed = 0usize;

        if kinds.contains(&NamedObjectKind::Block) {
            let all_named: Vec<(cad_domain::BlockId, String)> = drawing
                .block_metadata_entries()
                .map(|(id, metadata)| (id, metadata.name.clone()))
                .collect();
            let named = match requested_names {
                Some(names) => select_named_targets(
                    &all_named,
                    "block",
                    "block",
                    names,
                    "purge.block_refused",
                    &mut diagnostics,
                ),
                None => all_named,
            };
            let mut staged = std::collections::BTreeSet::new();
            for (id, name) in named {
                if !staged.insert(id) {
                    continue;
                }
                match drawing.ensure_block_deletable(id) {
                    Ok(()) => {
                        let Some(definition) = drawing.block(id).cloned() else {
                            continue;
                        };
                        for member in &definition.entities {
                            let Some(before) = drawing.entity(*member).cloned() else {
                                continue;
                            };
                            member_patches.push(cad_history::drawing_patch_deleted(
                                *member,
                                before,
                                drawing.entity_display_state(*member),
                            ));
                            entity_changes.push((*member, None));
                        }
                        block_patches.push(BlockPatch {
                            id,
                            before: Some(BlockRow {
                                definition,
                                metadata: drawing.block_metadata(id).cloned(),
                            }),
                            after: None,
                        });
                        block_changes.push((id, None));
                        removed += 1;
                        diagnostics.push(Diagnostic {
                            object: None,
                            code: "purge.block_removed".into(),
                            message: format!("PURGE: removed unused block definition '{name}'"),
                        });
                    }
                    Err(error) => diagnostics.push(Diagnostic {
                        object: None,
                        code: "purge.block_refused".into(),
                        message: format!(
                            "PURGE: block '{name}' was not removed: {}",
                            refusal_text(&error)
                        ),
                    }),
                }
            }
        }

        if kinds.contains(&NamedObjectKind::Style) {
            let all_styles: Vec<(cad_domain::StyleId, String)> = drawing
                .styles()
                .map(|row| (row.id, row.name.clone()))
                .collect();
            let styles = match requested_names {
                Some(names) => select_named_targets(
                    &all_styles,
                    "style",
                    "text style",
                    names,
                    "purge.style_refused",
                    &mut diagnostics,
                ),
                None => all_styles,
            };
            let mut staged = std::collections::BTreeSet::new();
            for (id, name) in styles {
                if !staged.insert(id) {
                    continue;
                }
                match ensure_text_style_deletable(&drawing, id, session.current_text_style_name()) {
                    Ok(()) => {
                        style_patches.push(StylePatch {
                            id,
                            before: drawing.style(id).cloned(),
                            after: None,
                            attributes: cad_db::StyleAttributesPatch {
                                before: drawing.style_attributes_ref(id).cloned(),
                                after: None,
                            },
                        });
                        style_changes.push((id, None));
                        removed += 1;
                        diagnostics.push(Diagnostic {
                            object: None,
                            code: "purge.style_removed".into(),
                            message: format!("PURGE: removed unused text style '{name}'"),
                        });
                    }
                    Err(error) => diagnostics.push(Diagnostic {
                        object: None,
                        code: "purge.style_refused".into(),
                        message: format!(
                            "PURGE: text style '{name}' was not removed: {}",
                            refusal_text(&error)
                        ),
                    }),
                }
            }
        }

        if kinds.contains(&NamedObjectKind::Linetype) {
            let all_linetypes: Vec<(cad_domain::LinetypeId, String)> = drawing
                .linetypes()
                .map(|row| (row.id, row.name.clone()))
                .collect();
            let linetypes = match requested_names {
                Some(names) => select_named_targets(
                    &all_linetypes,
                    "linetype",
                    "linetype",
                    names,
                    "purge.linetype_refused",
                    &mut diagnostics,
                ),
                None => all_linetypes,
            };
            let mut staged = std::collections::BTreeSet::new();
            for (id, name) in linetypes {
                if !staged.insert(id) {
                    continue;
                }
                match drawing.ensure_linetype_deletable(id) {
                    Ok(()) => {
                        linetype_patches.push(cad_history::linetype_patch(
                            id,
                            drawing.linetype(id).cloned(),
                            None,
                        ));
                        linetype_changes.push((id, None));
                        removed += 1;
                        diagnostics.push(Diagnostic {
                            object: None,
                            code: "purge.linetype_removed".into(),
                            message: format!("PURGE: removed unused linetype '{name}'"),
                        });
                    }
                    Err(error) => diagnostics.push(Diagnostic {
                        object: None,
                        code: "purge.linetype_refused".into(),
                        message: format!(
                            "PURGE: linetype '{name}' was not removed: {}",
                            refusal_text(&error)
                        ),
                    }),
                }
            }
        }

        if kinds.contains(&NamedObjectKind::DimStyle) {
            let all_dim_styles: Vec<(cad_domain::DimStyleId, String)> = drawing
                .dim_styles()
                .map(|row| (row.id, row.name.clone()))
                .collect();
            let dim_styles = match requested_names {
                Some(names) => select_named_targets(
                    &all_dim_styles,
                    "dimstyle",
                    "dimension style",
                    names,
                    "purge.dimstyle_refused",
                    &mut diagnostics,
                ),
                None => all_dim_styles,
            };
            let mut staged = std::collections::BTreeSet::new();
            for (id, name) in dim_styles {
                if !staged.insert(id) {
                    continue;
                }
                match ensure_dim_style_deletable(&drawing, id, session.current_dim_style_name()) {
                    Ok(()) => {
                        dim_style_patches.push(DimStylePatch {
                            id,
                            before: drawing.dim_style(id).cloned(),
                            after: None,
                        });
                        dim_style_changes.push((id, None));
                        removed += 1;
                        diagnostics.push(Diagnostic {
                            object: None,
                            code: "purge.dimstyle_removed".into(),
                            message: format!("PURGE: removed unused dimension style '{name}'"),
                        });
                    }
                    Err(error) => diagnostics.push(Diagnostic {
                        object: None,
                        code: "purge.dimstyle_refused".into(),
                        message: format!(
                            "PURGE: dimension style '{name}' was not removed: {}",
                            refusal_text(&error)
                        ),
                    }),
                }
            }
        }

        if kinds.contains(&NamedObjectKind::MLeaderStyle) {
            let all_mleader_styles: Vec<(cad_domain::MLeaderStyleId, String)> = drawing
                .mleader_styles()
                .map(|row| (row.id, row.name.clone()))
                .collect();
            let mleader_styles = match requested_names {
                Some(names) => select_named_targets(
                    &all_mleader_styles,
                    "mleaderstyle",
                    "multileader style",
                    names,
                    "purge.mleaderstyle_refused",
                    &mut diagnostics,
                ),
                None => all_mleader_styles,
            };
            let mut staged = std::collections::BTreeSet::new();
            for (id, name) in mleader_styles {
                if !staged.insert(id) {
                    continue;
                }
                match ensure_mleader_style_deletable(
                    &drawing,
                    id,
                    session.current_mleader_style_name(),
                ) {
                    Ok(()) => {
                        mleader_style_patches.push(MLeaderStylePatch {
                            id,
                            before: drawing.mleader_style(id).cloned(),
                            after: None,
                        });
                        mleader_style_changes.push((id, None));
                        removed += 1;
                        diagnostics.push(Diagnostic {
                            object: None,
                            code: "purge.mleaderstyle_removed".into(),
                            message: format!("PURGE: removed unused multileader style '{name}'"),
                        });
                    }
                    Err(error) => diagnostics.push(Diagnostic {
                        object: None,
                        code: "purge.mleaderstyle_refused".into(),
                        message: format!(
                            "PURGE: multileader style '{name}' was not removed: {}",
                            refusal_text(&error)
                        ),
                    }),
                }
            }
        }

        if block_changes.is_empty()
            && style_changes.is_empty()
            && linetype_changes.is_empty()
            && dim_style_changes.is_empty()
            && mleader_style_changes.is_empty()
        {
            diagnostics.push(Diagnostic {
                object: None,
                code: "purge.tables_none".into(),
                message: "PURGE: no unused block/style/linetype/dimstyle/mleaderstyle row could \
                          be removed"
                    .into(),
            });
            return Ok((0, None, diagnostics));
        }

        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_layouts_styles_and_linetypes(
                "purge named tables",
                transaction,
                &block_changes,
                entity_changes,
                &[],
                &[],
                &[],
                StyleTableChanges {
                    styles: &style_changes,
                    dim_styles: &dim_style_changes,
                    mleader_styles: &mleader_style_changes,
                    ..Default::default()
                },
                &linetype_changes,
            )?;
        self.publish_candidate_with_linetypes(
            command.document,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "purge named tables".into(),
                patches: member_patches,
                block_patches,
                layer_patches: Vec::new(),
                layout_patches: Vec::new(),
                style_patches,
                dim_style_patches,
                mleader_style_patches,
                merge_key: None,
            },
            linetype_patches,
        )?;
        Ok((removed, Some(Arc::new(change_set)), diagnostics))
    }

    /// The material half of `PURGE`: one material-document write / one undo
    /// step of its own.
    ///
    /// Only rows with no whole-entity or face assignment are removed; a
    /// referenced material is a named per-object refusal. The write goes through
    /// the same validated `apply_material_document` path `PAINT`/`MATERIAL` use,
    /// so a stale eligibility answer refuses the whole write and changes
    /// nothing.
    fn purge_materials(
        &mut self,
        command: &Command,
        requested_names: Option<&[String]>,
    ) -> CadResult<(usize, Option<Arc<ChangeSet>>, Vec<Diagnostic>)> {
        let drawing = document_drawing(self, command)?.as_ref().clone();
        let mut diagnostics = Vec::new();
        let before = drawing.materials().clone();
        let all_materials: Vec<(cad_domain::material::MaterialSeq, String)> = before
            .materials()
            .iter()
            .map(|row| (row.seq, row.name.clone()))
            .collect();
        let materials = match requested_names {
            Some(names) => select_named_targets(
                &all_materials,
                "material",
                "material",
                names,
                "purge.material_refused",
                &mut diagnostics,
            ),
            None => all_materials,
        };
        let mut staged = std::collections::BTreeSet::new();
        let mut remove_seqs = Vec::new();
        let mut removed = 0usize;
        for (seq, name) in materials {
            if !staged.insert(seq) {
                continue;
            }
            match ensure_material_deletable(&drawing, seq) {
                Ok(()) => {
                    remove_seqs.push(seq);
                    removed += 1;
                    diagnostics.push(Diagnostic {
                        object: None,
                        code: "purge.material_removed".into(),
                        message: format!("PURGE: removed unused material '{name}'"),
                    });
                }
                Err(error) => diagnostics.push(Diagnostic {
                    object: None,
                    code: "purge.material_refused".into(),
                    message: format!(
                        "PURGE: material '{name}' was not removed: {}",
                        refusal_text(&error)
                    ),
                }),
            }
        }
        if remove_seqs.is_empty() {
            diagnostics.push(Diagnostic {
                object: None,
                code: "purge.materials_none".into(),
                message: "PURGE: no unused material row could be removed".into(),
            });
            return Ok((0, None, diagnostics));
        }
        let mut next = before.clone();
        for seq in remove_seqs {
            next.remove(seq);
        }
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let change_set =
            candidate.apply_material_document(next.clone(), transaction, "purge materials")?;
        let record =
            DrawingUndoRecord::entity_only(transaction, "purge materials".to_string(), Vec::new());
        self.history
            .entry(command.document)
            .or_default()
            .record_drawing_with_materials(
                record,
                vec![cad_db::MaterialPatch {
                    before,
                    after: next,
                }],
            )?;
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        document.drawing = Arc::new(candidate);
        Ok((removed, Some(Arc::new(change_set)), diagnostics))
    }

    /// The empty-group half of `PURGE`: one group-table batch / one undo step.
    ///
    /// Only a group with no members is unused; a group that still holds members
    /// is a named per-object refusal (`group.in_use`). The write goes through the
    /// same validated `apply_group_changes` / history path `GROUP DELETE` uses,
    /// so a stale group batch refuses the whole write and changes nothing.
    fn purge_groups(
        &mut self,
        command: &Command,
        requested_names: Option<&[String]>,
    ) -> CadResult<(usize, Option<Arc<ChangeSet>>, Vec<Diagnostic>)> {
        let drawing = document_drawing(self, command)?.as_ref().clone();
        let mut diagnostics = Vec::new();
        let all_groups: Vec<(cad_db::GroupSeq, String)> = drawing
            .groups()
            .map(|row| (row.seq, row.name.clone()))
            .collect();
        let groups = match requested_names {
            Some(names) => select_named_targets(
                &all_groups,
                "group",
                "group",
                names,
                "purge.group_refused",
                &mut diagnostics,
            ),
            None => all_groups,
        };
        let mut staged = std::collections::BTreeSet::new();
        let mut patches = Vec::new();
        let mut removed = 0usize;
        for (seq, name) in groups {
            if !staged.insert(seq) {
                continue;
            }
            let Some(row) = drawing.group(seq).cloned() else {
                continue;
            };
            if !row.members.is_empty() {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "purge.group_refused".into(),
                    message: format!(
                        "PURGE: group '{name}' was not removed: group.in_use: group '{}' ({}) \
                         still contains {} member(s); remove them first",
                        row.name,
                        row.seq.0,
                        row.members.len()
                    ),
                });
                continue;
            }
            patches.push(cad_db::GroupPatch {
                seq,
                before: Some(row),
                after: None,
            });
            removed += 1;
            diagnostics.push(Diagnostic {
                object: None,
                code: "purge.group_removed".into(),
                message: format!("PURGE: removed unused group '{name}'"),
            });
        }
        if patches.is_empty() {
            diagnostics.push(Diagnostic {
                object: None,
                code: "purge.groups_none".into(),
                message: "PURGE: no unused empty group row could be removed".into(),
            });
            return Ok((0, None, diagnostics));
        }
        let changes =
            self.commit_group_change(command.document, &drawing, "purge groups", patches)?;
        Ok((removed, Some(Arc::new(changes)), diagnostics))
    }
}

/// The human-readable message of a refusal, without the `CadError` Debug
/// wrapper: every `ensure_*`/`resolve_unique` refusal starts with its stable
/// `code:` prefix, which the diagnostic message preserves verbatim.
fn refusal_text(error: &CadError) -> String {
    match error {
        CadError::InvalidInput(message) | CadError::Unsupported(message) => message.clone(),
        other => format!("{other:?}"),
    }
}

/// Refuse a text-style delete that would drop the session's current style.
///
/// The database predicate (`ensure_style_deletable`) owns the `Standard` and
/// in-use rules; the current-style guard is the command layer's, because the
/// current text style lives in the session.
fn ensure_text_style_deletable(
    drawing: &cad_db::DrawingDatabase,
    id: cad_domain::StyleId,
    current: &str,
) -> CadResult<()> {
    drawing.ensure_style_deletable(id)?;
    let row = drawing.style(id).ok_or_else(|| {
        CadError::InvalidInput(format!(
            "style.unknown_id: this drawing has no text style with id {}",
            id.0
        ))
    })?;
    if current.trim().eq_ignore_ascii_case(row.name.trim()) {
        return Err(CadError::InvalidInput(format!(
            "style.current_undeletable: text style '{}' ({}) is the session's current text \
             style and cannot be deleted",
            row.name, id.0
        )));
    }
    Ok(())
}

/// Refuse a DIMSTYLE delete that would drop a protected default, the session's
/// current style or a referenced style, in that order (`Standard -> current ->
/// in-use`, matching the DIMSTYLE DELETE command path and the Manager UI).
///
/// The rules mirror `cad-db`'s `validate_dim_style_batch` delete checks
/// (`Standard` and a dimension snapshot naming the style); the current-style
/// guard is the command layer's, because the current style lives in the session.
fn ensure_dim_style_deletable(
    drawing: &cad_db::DrawingDatabase,
    id: cad_domain::DimStyleId,
    current: &str,
) -> CadResult<()> {
    let row = drawing.dim_style(id).ok_or_else(|| {
        CadError::InvalidInput(format!(
            "dimstyle.unknown_id: this drawing has no dimension style with id {}",
            id.0
        ))
    })?;
    if row.name == DEFAULT_DIM_STYLE_NAME {
        return Err(CadError::InvalidInput(format!(
            "dimstyle.standard_undeletable: dimension style '{DEFAULT_DIM_STYLE_NAME}' is the \
             style dimension creation resolves and cannot be deleted"
        )));
    }
    if current.trim().eq_ignore_ascii_case(row.name.trim()) {
        return Err(CadError::InvalidInput(format!(
            "dimstyle.current_undeletable: dimension style '{}' ({}) is the session's current \
             dimension style and cannot be deleted",
            row.name, id.0
        )));
    }
    let referencing = drawing
        .entities()
        .filter(|entity| match &entity.geometry {
            cad_domain::SemanticGeometry::Dimension(dimension) => {
                dimension.style_name().eq_ignore_ascii_case(row.name.trim())
            }
            _ => false,
        })
        .count();
    if referencing > 0 {
        return Err(CadError::InvalidInput(format!(
            "dimstyle.in_use: dimension style '{}' ({}) is still referenced by {referencing} \
             dimension(s); retarget or delete them first",
            row.name, id.0
        )));
    }
    Ok(())
}

/// Refuse a MLEADERSTYLE delete that would drop a protected default, a
/// referenced style or the session's current style.
///
/// Mirrors `cad-db`'s `validate_mleader_style_batch` delete checks (`Standard`
/// and a multileader snapshot naming the style), plus the session current-style
/// guard.
fn ensure_mleader_style_deletable(
    drawing: &cad_db::DrawingDatabase,
    id: cad_domain::MLeaderStyleId,
    current: &str,
) -> CadResult<()> {
    let row = drawing.mleader_style(id).ok_or_else(|| {
        CadError::InvalidInput(format!(
            "mleaderstyle.unknown_id: this drawing has no multileader style with id {}",
            id.0
        ))
    })?;
    if row.name == DEFAULT_DIM_STYLE_NAME {
        return Err(CadError::InvalidInput(format!(
            "mleaderstyle.standard_undeletable: multileader style '{DEFAULT_DIM_STYLE_NAME}' is \
             the style MLEADER creation resolves and cannot be deleted"
        )));
    }
    let referencing = drawing
        .entities()
        .filter(|entity| match &entity.geometry {
            cad_domain::SemanticGeometry::MultiLeader(leader) => {
                leader.style_name().eq_ignore_ascii_case(row.name.trim())
            }
            _ => false,
        })
        .count();
    if referencing > 0 {
        return Err(CadError::InvalidInput(format!(
            "mleaderstyle.in_use: multileader style '{}' ({}) is still referenced by \
             {referencing} multileader(s); retarget or delete them first",
            row.name, id.0
        )));
    }
    if current.trim().eq_ignore_ascii_case(row.name.trim()) {
        return Err(CadError::InvalidInput(format!(
            "mleaderstyle.current_undeletable: multileader style '{}' ({}) is the session's \
             current multileader style and cannot be deleted",
            row.name, id.0
        )));
    }
    Ok(())
}

/// Refuse a material delete while any whole-entity or face paint names the row.
fn ensure_material_deletable(
    drawing: &cad_db::DrawingDatabase,
    seq: cad_domain::material::MaterialSeq,
) -> CadResult<()> {
    let materials = drawing.materials();
    let Some(row) = materials.get(seq) else {
        return Err(CadError::InvalidInput(format!(
            "material.unknown: this drawing has no material with sequence {}",
            seq.0
        )));
    };
    let entity_refs = materials
        .assignments()
        .values()
        .filter(|assigned| **assigned == seq)
        .count();
    let face_refs = materials
        .face_assignments()
        .values()
        .filter(|assigned| **assigned == seq)
        .count();
    if entity_refs + face_refs > 0 {
        return Err(CadError::InvalidInput(format!(
            "material.in_use: material '{}' ({}) is still painted on {entity_refs} object(s) \
             and {face_refs} face(s); unpaint them first",
            row.name, seq.0
        )));
    }
    Ok(())
}

/// Fold one more published change span into the command's outcome change set so
/// the host's dirty scope covers every table write of the invocation.
fn merge_changes(
    current: Option<Arc<ChangeSet>>,
    incoming: Option<Arc<ChangeSet>>,
) -> Option<Arc<ChangeSet>> {
    let Some(incoming) = incoming else {
        return current;
    };
    let Some(previous) = current else {
        return Some(incoming);
    };
    let mut merged = (*incoming).clone();
    merged.before = previous.before;
    let mut changes = previous.changes.clone();
    changes.append(&mut merged.changes);
    merged.changes = changes;
    merged.scope.merge(&previous.scope);
    Some(Arc::new(merged))
}

/// Deduplicate requested names by their trimmed spelling, preserving order.
fn unique_names(names: &[String]) -> Vec<String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut unique = Vec::new();
    for name in names {
        if seen.insert(name.trim().to_string()) {
            unique.push(name.clone());
        }
    }
    unique
}

/// Resolve requested names against one table's `(id, stored name)` rows.
///
/// Unresolved names become per-object refusal diagnostics (with the resolver's
/// stable `code:` prefix); resolved names keep the stored spelling and table
/// order of the request. Resolved ids are returned in request order.
fn select_named_targets<K: Copy + Eq + std::fmt::Debug>(
    rows: &[(K, String)],
    key: &str,
    label: &str,
    names: &[String],
    refusal_code: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<(K, String)> {
    let mut selected = Vec::new();
    for name in unique_names(names) {
        match super::resolve_unique(key, label, &name, rows.to_vec()) {
            Ok(id) => {
                if let Some((_, stored)) = rows.iter().find(|(row_id, _)| *row_id == id) {
                    selected.push((id, stored.clone()));
                }
            }
            Err(error) => diagnostics.push(Diagnostic {
                object: None,
                code: refusal_code.to_string(),
                message: format!(
                    "PURGE: {label} '{name}' was not removed: {}",
                    refusal_text(&error)
                ),
            }),
        }
    }
    selected
}
