use super::*;

impl Application {
    /// Transform the selected entities in place (ROTATE/SCALE).
    ///
    /// `command_label` is the shell-style command name used in refusal messages
    /// (matching COPY's "COPY cannot transform …" style); `operation` is the
    /// PascalCase id used in reference-resolution errors.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn transform_selection(
        &mut self,
        command: &Command,
        refs: &[SelectionRef],
        transform: &Transform3,
        label: &str,
        code: &str,
        operation: &str,
        command_label: &str,
        action: &str,
    ) -> CadResult<CommandOutcome> {
        if refs.is_empty() {
            return Err(CadError::InvalidInput(format!(
                "{operation} needs at least one selected reference"
            )));
        }
        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate = document.drawing.as_ref().clone();
        let drawing = &mut candidate;

        let (before_states, diagnostics) =
            Self::resolve_selection(drawing, document_id, refs, code, operation, action, false)?;
        // Refuse the whole command if any selected geometry cannot be transformed
        // exactly, rather than dropping it from the transform. An unsupported kind
        // is relabelled with the operation context; a genuine `InvalidInput`
        // (e.g. a collapsing transform) keeps its original kind.
        for before in &before_states {
            transform_geometry(&before.geometry, transform).map_err(|error| match error {
                CadError::Unsupported(reason) => CadError::Unsupported(format!(
                    "{command_label} cannot transform {}: {reason}",
                    geometry_kind(&before.geometry)
                )),
                other => other,
            })?;
        }

        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction(label, transaction)?;
            for before in &before_states {
                staged.transform_entity(before.id, transform)?;
            }
            staged.commit()?
        };

        // Read each committed entity back so the undo patch's `after` is the exact
        // stored value for every geometry kind.
        let patches: Vec<DrawingPatch> = before_states
            .into_iter()
            .map(|before| {
                let after = drawing.entity(before.id).cloned().ok_or_else(|| {
                    CadError::Invariant(format!(
                        "transformed entity {} vanished after commit",
                        before.id.0
                    ))
                })?;
                Ok(drawing_patch(before.id, Some(before), Some(after)))
            })
            .collect::<CadResult<Vec<_>>>()?;
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: label.into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;

        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    /// Mirror the selected entities into fresh copies.
    ///
    /// `erase_source = false` is AutoCAD's default: the sources are kept and the
    /// mirrored copies are inserted with fresh ids. `erase_source = true` deletes
    /// the sources in the **same** transaction, so one undo step restores them.
    ///
    /// `mirrortext` is `MIRRTEXT`: `false` (the default) keeps a text run
    /// readable, `true` toggles the stored glyph-mirror bit and turns the
    /// baseline a half turn (the true reflection).
    ///
    /// A reflection is orientation-reversing, which the generic transform surface
    /// refuses for `Arc`/`Ellipse`/`Text`. MIRROR therefore reflects those kinds
    /// **explicitly** (`app_drawing::mirror_curves`): the plane normal is negated,
    /// the arc's start angle is re-derived and its sweep preserved, the ellipse's
    /// axis/parameter are reflected as-is, text keeps its position mirrored with a
    /// readable rotation, and a dimension's definition points are reflected with
    /// its display re-synthesized. Any kind this build cannot mirror honestly
    /// (`Shape`, `Opaque`, …) refuses the whole command, never a silent drop.
    pub(crate) fn mirror_selection_with_options(
        &mut self,
        command: &Command,
        refs: &[SelectionRef],
        transform: &Transform3,
        mirrortext: bool,
        erase_source: bool,
    ) -> CadResult<CommandOutcome> {
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "MirrorEntities needs at least one selected reference".into(),
            ));
        }
        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate = document.drawing.as_ref().clone();
        let drawing = &mut candidate;

        let (sources, mut diagnostics) = Self::resolve_selection(
            drawing,
            document_id,
            refs,
            "mirror",
            "MirrorEntities",
            "镜像",
            false,
        )?;
        // Refuse the whole command if any selected geometry cannot be mirrored,
        // never drop it.
        for source in &sources {
            mirror_geometry_with_options(&source.geometry, transform, mirrortext).map_err(
                |error| match error {
                    CadError::Unsupported(reason) => CadError::Unsupported(format!(
                        "MIRROR cannot mirror {}: {reason}",
                        geometry_kind(&source.geometry)
                    )),
                    other => other,
                },
            )?;
            // A per-entity display override cannot be carried by the current write
            // path; report the honest fallback instead of a silent change.
            if drawing.entity_render_attributes(source.id)
                != cad_db::EntityRenderAttributes::default()
            {
                diagnostics.push(Diagnostic {
                    object: Some(ObjectId(source.id.0)),
                    code: "drawing.mirror.style".into(),
                    message: format!(
                        "实体 {} 的按对象颜色/线型/线宽覆盖未复制，副本继承图层样式",
                        source.id.0
                    ),
                });
            }
        }

        let base_order = drawing
            .model_space()
            .iter()
            .map(|e| e.draw_order)
            .max()
            .map(|m| m.saturating_add(1))
            .unwrap_or(0);
        let mut copies: Vec<(EntityId, DbEntity)> = Vec::with_capacity(sources.len());
        let mut constructs: Vec<(EntityId, cad_domain::ConstructLine)> = Vec::new();
        for (index, source) in sources.iter().enumerate() {
            let new_id = drawing.allocate_entity_id();
            let geometry = mirror_geometry_with_options(&source.geometry, transform, mirrortext)?;
            if let Some(construct) = drawing.entity_construct_line(source.id) {
                constructs.push((new_id, construct.transformed(transform)?));
            }
            let copy = DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(new_id.0),
                    type_key: source.object.type_key.clone(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: new_id,
                layer: source.layer,
                space: source.space.clone(),
                geometry,
                draw_order: base_order + index as i64,
            };
            copies.push((new_id, copy));
        }
        // Capture the display state a source erase will prune, so undo restores it.
        let erased: Vec<(DbEntity, cad_db::EntityDisplayState)> = if erase_source {
            sources
                .iter()
                .map(|source| (source.clone(), drawing.entity_display_state(source.id)))
                .collect()
        } else {
            Vec::new()
        };

        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction("mirror entities", transaction)?;
            for (_, copy) in &copies {
                staged.insert_entity(copy.clone())?;
            }
            for (id, construct) in &constructs {
                let state = cad_db::EntityDisplayState {
                    construct_line: Some(construct.clone()),
                    ..Default::default()
                };
                staged.update_entity_display_state(*id, &state)?;
            }
            for (source, _) in &erased {
                staged.delete_entity(source.id)?;
            }
            staged.commit()?
        };
        let mut patches: Vec<DrawingPatch> = copies
            .iter()
            .map(|(id, copy)| drawing_patch(*id, None, Some(copy.clone())))
            .collect();
        for (source, state) in erased {
            patches.push(drawing_patch_deleted(source.id, source, state));
        }
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "mirror entities".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;

        Ok(CommandOutcome {
            objects: copies.iter().map(|(id, _)| ObjectId(id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    /// `MIRROR3D X|Y|Z`: reflect the current selection across the world plane
    /// `x = 0` / `y = 0` / `z = 0`, keeping the source (copy semantics).
    ///
    /// The reflection is delegated to [`Self::mirror_selection_with_options`] with
    /// `MIRRTEXT` on (the true reflection) and `erase_source = false`; that path
    /// already handles INSERTs, exact bodies, arcs, ellipses, dimensions and text,
    /// so the copies are inserted in one transaction / one undo step. A selection
    /// that cannot be reflected refuses the whole command (the source rows are
    /// untouched).
    pub(crate) fn mirror3d_selection(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Mirror3D(input) = &command.payload else {
            return Err(CadError::InvalidInput(
                "mirror3d.axis_required: MIRROR3D takes X, Y or Z".into(),
            ));
        };
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "mirror3d.selection: MIRROR3D reflects the current selection; select at least \
                 one object"
                    .into(),
            ));
        }
        let transform = Transform3::reflection_axis(input.plane);
        let mut outcome =
            self.mirror_selection_with_options(command, &refs, &transform, true, false)?;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: "mirror3d.applied".into(),
            message: format!(
                "MIRROR3D {}: reflected the selection across the world plane {} = 0",
                input.plane.token(),
                input.plane.token()
            ),
        });
        Ok(outcome)
    }

    /// `ROTATE3D X|Y|Z <deg>`: rotate the current selection in place about a
    /// world axis through a base point.
    ///
    /// The typed line uses the origin (`base = None`); an API caller may pass an
    /// explicit base. The rotation is a proper similarity, so arcs, ellipses,
    /// circles and exact bodies stay exact. One transaction / one undo step.
    pub(crate) fn rotate3d_selection(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Rotate3D(input) = &command.payload else {
            return Err(CadError::InvalidInput(
                "rotate3d.argument: ROTATE3D takes <X|Y|Z> <degrees>".into(),
            ));
        };
        if !input.degrees.is_finite() {
            return Err(CadError::InvalidInput(format!(
                "rotate3d.invalid_angle: ROTATE3D degrees must be finite, got {}",
                input.degrees
            )));
        }
        let base = input.base.unwrap_or_default();
        if !base.x.is_finite() || !base.y.is_finite() || !base.z.is_finite() {
            return Err(CadError::InvalidInput(
                "rotate3d.invalid_base: the ROTATE3D base point must be finite".into(),
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "rotate3d.selection: ROTATE3D rotates the current selection; select at least \
                 one object"
                    .into(),
            ));
        }
        let transform = Transform3::rotation_axis(input.axis, input.degrees.to_radians(), base);
        self.transform_selection(
            command,
            &refs,
            &transform,
            "rotate3d entities",
            "rotate3d",
            "Rotate3D",
            "ROTATE3D",
            "旋转",
        )
    }

    /// Resolve selection refs to the current entities, collapsing duplicates and
    /// reporting sub-element/instance refs exactly like MOVE/COPY.
    ///
    /// `code` is the diagnostic code stem (e.g. `rotate`), `operation` the English
    /// name used in errors, and `action` the verb used in the diagnostics.
    /// `read_only_capture` selects the capture wording for an instance ref, which
    /// affects no other instance (a transform, by contrast, edits the shared block
    /// definition).
    pub(crate) fn resolve_selection(
        drawing: &DrawingDatabase,
        document_id: DocumentId,
        refs: &[SelectionRef],
        code: &str,
        operation: &str,
        action: &str,
        read_only_capture: bool,
    ) -> CadResult<(Vec<DbEntity>, Vec<Diagnostic>)> {
        let mut seen: Vec<EntityId> = Vec::new();
        let mut before_states: Vec<DbEntity> = Vec::new();
        let mut diagnostics = Vec::new();
        for reference in refs {
            if reference.document != document_id {
                return Err(CadError::InvalidInput(format!(
                    "{operation} reference belongs to another document"
                )));
            }
            if seen.contains(&reference.entity) {
                continue;
            }
            seen.push(reference.entity);
            let before = drawing.entity(reference.entity).cloned().ok_or_else(|| {
                CadError::InvalidInput(format!("entity {} does not exist", reference.entity.0))
            })?;
            if reference.sub_element.is_some() {
                diagnostics.push(Diagnostic {
                    object: Some(ObjectId(reference.entity.0)),
                    code: format!("drawing.{code}.sub_element"),
                    message: format!(
                        "子图元 {} 按整实体{action}（子图元级编辑未支持）",
                        reference.entity.0
                    ),
                });
            }
            if !reference.instance.0.is_empty() {
                let message = if read_only_capture {
                    format!(
                        "实例路径引用的实体 {} 已按整实体捕获（只读，不影响实例）",
                        reference.entity.0
                    )
                } else {
                    format!(
                        "实例路径引用的实体 {} {action}其块定义，影响所有实例",
                        reference.entity.0
                    )
                };
                diagnostics.push(Diagnostic {
                    object: Some(ObjectId(reference.entity.0)),
                    code: format!("drawing.{code}.instance"),
                    message,
                });
            }
            before_states.push(before);
        }
        if before_states.is_empty() {
            return Err(CadError::InvalidInput(format!(
                "{operation} needs at least one selected reference"
            )));
        }
        Ok((before_states, diagnostics))
    }
}
