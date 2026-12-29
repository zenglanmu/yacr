impl Application {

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
}
