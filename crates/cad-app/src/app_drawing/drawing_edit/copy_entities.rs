#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Clone every selected entity with a fresh id, translating its geometry.
    ///
    /// Mirrors [`Application::move_entities`] but inserts new entities instead of
    /// transforming the originals: layer and space are preserved per source
    /// entity, and any geometry that cannot be transformed refuses the whole
    /// command before a write (never dropping a selected entity silently). One
    /// transaction and one undo step cover every copy.
    pub(crate) fn copy_entities(&mut self, command: &Command) -> CadResult<CommandOutcome> {
        let CommandPayload::Copy { refs, delta } = &command.payload else {
            return Err(CadError::InvalidInput(
                "CopyEntities needs a Copy { refs, delta } payload".into(),
            ));
        };
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "CopyEntities needs at least one selected reference".into(),
            ));
        }
        if !is_finite_point(*delta) {
            return Err(CadError::InvalidInput(
                "CopyEntities delta must be finite".into(),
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

        let translation = Transform3::translation(*delta);
        let mut seen: Vec<EntityId> = Vec::new();
        let mut sources: Vec<DbEntity> = Vec::new();
        let mut diagnostics = Vec::new();
        for reference in refs {
            if reference.document != document_id {
                return Err(CadError::InvalidInput(
                    "CopyEntities reference belongs to another document".into(),
                ));
            }
            if seen.contains(&reference.entity) {
                continue;
            }
            seen.push(reference.entity);
            let source = drawing.entity(reference.entity).cloned().ok_or_else(|| {
                CadError::InvalidInput(format!("entity {} does not exist", reference.entity.0))
            })?;
            // Refuse the whole command if any selected geometry cannot be
            // transformed, rather than dropping that entity from the copy.
            transform_geometry(&source.geometry, &translation).map_err(|error| {
                CadError::Unsupported(format!(
                    "COPY cannot transform {}: {error}",
                    geometry_kind(&source.geometry)
                ))
            })?;
            // Mirror MOVE's contract: a sub-element/instance ref is accepted as a
            // whole-entity copy, reported rather than silently over-applied.
            if reference.sub_element.is_some() {
                diagnostics.push(Diagnostic {
                    object: Some(ObjectId(reference.entity.0)),
                    code: "drawing.copy.sub_element".into(),
                    message: format!(
                        "子图元 {} 按整实体复制（子图元级编辑未支持）",
                        reference.entity.0
                    ),
                });
            }
            if !reference.instance.0.is_empty() {
                diagnostics.push(Diagnostic {
                    object: Some(ObjectId(reference.entity.0)),
                    code: "drawing.copy.instance".into(),
                    message: format!(
                        "实例路径引用的实体 {} 复制其块定义，影响所有实例",
                        reference.entity.0
                    ),
                });
            }
            // A per-entity display override cannot be carried by the current
            // write path; report the honest fallback instead of a silent change.
            let attributes = drawing.entity_render_attributes(reference.entity);
            if attributes != cad_db::EntityRenderAttributes::default() {
                diagnostics.push(Diagnostic {
                    object: Some(ObjectId(reference.entity.0)),
                    code: "drawing.copy.style".into(),
                    message: format!(
                        "实体 {} 的按对象颜色/线型/线宽覆盖未复制，副本继承图层样式",
                        reference.entity.0
                    ),
                });
            }
            sources.push(source);
        }

        let base_order = drawing
            .model_space()
            .iter()
            .map(|e| e.draw_order)
            .max()
            .map(|m| m.saturating_add(1))
            .unwrap_or(0);
        let mut copies: Vec<(EntityId, DbEntity)> = Vec::with_capacity(sources.len());
        for (index, source) in sources.iter().enumerate() {
            let new_id = drawing.allocate_entity_id();
            let geometry = transform_geometry(&source.geometry, &translation)?;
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

        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction("copy entities", transaction)?;
            for (_, copy) in &copies {
                staged.insert_entity(copy.clone())?;
            }
            staged.commit()?
        };
        let patches: Vec<DrawingPatch> = copies
            .iter()
            .map(|(id, copy)| drawing_patch(*id, None, Some(copy.clone())))
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(change_set.transaction, "copy entities", patches),
        )?;

        Ok(CommandOutcome {
            objects: copies.iter().map(|(id, _)| ObjectId(id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    /// Rotate the current selection about `base` by `angle` radians (XY, +Z).
    ///
    /// The transform is a proper rotation (positive determinant), so circles,
    /// arcs and ellipses keep their exact representation. A geometry that cannot
    /// be transformed is refused for the whole command; one transaction and one
    /// undo step cover the selection.
    pub(crate) fn rotate_entities(&mut self, command: &Command) -> CadResult<CommandOutcome> {
        let CommandPayload::Rotate { refs, base, angle } = &command.payload else {
            return Err(CadError::InvalidInput(
                "RotateEntities needs a Rotate { refs, base, angle } payload".into(),
            ));
        };
        if !is_finite_point(*base) || !angle.is_finite() {
            return Err(CadError::InvalidInput(
                "RotateEntities base and angle must be finite".into(),
            ));
        }
        let transform = crate::draw_tool::rotation_transform(*base, *angle);
        self.transform_selection(
            command,
            refs,
            &transform,
            "rotate entities",
            "rotate",
            "RotateEntities",
            "ROTATE",
            "旋转",
        )
    }

    /// Scale the current selection uniformly about `base` by `factor`.
    ///
    /// A uniform scale is a positive-determinant similarity, so circles, arcs and
    /// ellipses stay exact. A non-positive or non-finite factor, or any geometry
    /// that cannot be transformed, refuses the whole command.
    ///
    /// Note: `transform_geometry` rejects a transform whose determinant is below
    /// `1e-12`; since a uniform scale has `det = factor³`, a legitimate but tiny
    /// factor (roughly below `1e-4`) is refused as a collapsing transform rather
    /// than applied. That is a deliberate guard against degenerate scaling, not a
    /// silent no-op.
    pub(crate) fn scale_entities(&mut self, command: &Command) -> CadResult<CommandOutcome> {
        let CommandPayload::Scale { refs, base, factor } = &command.payload else {
            return Err(CadError::InvalidInput(
                "ScaleEntities needs a Scale { refs, base, factor } payload".into(),
            ));
        };
        if !is_finite_point(*base) || !factor.is_finite() || *factor <= 0.0 {
            return Err(CadError::InvalidInput(
                "ScaleEntities factor must be positive and finite".into(),
            ));
        }
        let transform = crate::draw_tool::scale_transform(*base, *factor);
        self.transform_selection(
            command,
            refs,
            &transform,
            "scale entities",
            "scale",
            "ScaleEntities",
            "SCALE",
            "缩放",
        )
    }

    /// Mirror the current selection across the axis `axis_start`→`axis_end`
    /// (the bare payload form).
    ///
    /// This is exactly AutoCAD's default option set: **keep the originals**
    /// (`erase_source = false`) and **readable text** (`MIRRTEXT = 0`). It
    /// delegates to [`Self::mirror_entities_with_options`], the full option
    /// entry point, so the two can never disagree.
    pub(crate) fn mirror_entities(&mut self, command: &Command) -> CadResult<CommandOutcome> {
        let options = match &command.payload {
            CommandPayload::Mirror {
                refs,
                axis_start,
                axis_end,
            } => MirrorOptions {
                refs: refs.clone(),
                axis_start: *axis_start,
                axis_end: *axis_end,
                mirrortext: false,
                erase_source: false,
            },
            CommandPayload::MirrorOptions(options) => {
                return self.mirror_entities_with_options(command, options);
            }
            _ => {
                return Err(CadError::InvalidInput(
                    "MirrorEntities needs a Mirror { refs, axis_start, axis_end } or \
                     MirrorOptions payload"
                        .into(),
                ));
            }
        };
        self.mirror_entities_with_options(command, &options)
    }

    /// The full MIRROR option set: `MIRRTEXT` and `Erase source objects`.
    ///
    /// `MIRRTEXT = 0` (readable) is the default and the implemented behaviour:
    /// text/MTEXT positions mirror and the run stays readable (an ATTRIB value
    /// is block-local data, not a mirrored glyph, so it follows the same rule),
    /// and a
    /// mirrored block reference reflects its placement, so member glyphs
    /// (including constant-attribute text) are reversed with it **regardless** of
    /// `MIRRTEXT`; that is a global note, not a per-attribute rule. `MIRRTEXT = 1`
    /// writes the true reflection for top-level TEXT/MTEXT: the stored
    /// glyph-mirror bit toggles and the baseline turns a half turn.
    ///
    /// Dimensions are mirrored as a **documented choice**: definition points are
    /// reflected and the display is re-synthesized (Autodesk does not document
    /// MIRROR on dimensions); `MIRRTEXT = 1` also marks the synthesized
    /// measurement text with the glyph-mirror bit. `erase_source` deletes every source in the same
    /// transaction as the insert, so one undo step restores them.
    ///
    /// Wiring: [`CommandPayload::MirrorOptions`] routes here directly; the bare
    /// `Mirror` payload keeps the defaults above.
    pub(crate) fn mirror_entities_with_options(
        &mut self,
        command: &Command,
        options: &MirrorOptions,
    ) -> CadResult<CommandOutcome> {
        if !is_finite_point(options.axis_start) || !is_finite_point(options.axis_end) {
            return Err(CadError::InvalidInput(
                "MirrorEntities axis points must be finite".into(),
            ));
        }
        let transform = crate::draw_tool::mirror_transform(options.axis_start, options.axis_end)?;
        self.mirror_selection_with_options(
            command,
            &options.refs,
            &transform,
            options.mirrortext,
            options.erase_source,
        )
    }
}
