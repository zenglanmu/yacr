#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Dispatch one typed `XCLIP` command (Work-only).
    pub(crate) fn xclip_edit(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::XClip(payload) = &command.payload else {
            return Err(xclip_refusal(
                "xclip.payload",
                "XCLIP needs an XClip payload (`RECT <minx> <miny> <maxx> <maxy>`, \
                 `POLY <x1> <y1> <x2> <y2> <x3> <y3> …`, `ON`, `OFF`, `DELETE`, `INVERT` or `?`)",
            ));
        };
        match payload.as_ref() {
            XClipCommand::Report => self.xclip_report(session, command),
            request => self.xclip_write(session, command, request),
        }
    }

    /// `XCLIP ?`: report the selected INSERT's stored boundary (writes nothing).
    fn xclip_report(&self, session: &SessionState, command: &Command) -> CadResult<CommandOutcome> {
        let (_, _, before) = self.one_selected_insert(session, command, "XCLIP", "xclip")?;
        let SemanticGeometry::Insert { transform, .. } = &before.geometry else {
            unreachable!("one_selected_insert verified the geometry");
        };
        let attributes = self
            .drawing(command.document)?
            .entity_render_attributes(before.id);
        let object = Some(ObjectId(before.id.0));
        let message = match attributes.clip.as_ref() {
            None => format!(
                "XCLIP ?: INSERT {} has no stored clip boundary (it draws every block member)",
                before.id.0
            ),
            Some(clip) => {
                let kind = if clip.is_rect() {
                    format!(
                        "rect ({}, {})..({}, {}) block-local",
                        clip.vertices[0][0],
                        clip.vertices[0][1],
                        clip.vertices[1][0],
                        clip.vertices[1][1]
                    )
                } else {
                    format!("{}-point polygon block-local", clip.vertices.len())
                };
                let world = match block_clip_boundary(clip, transform) {
                    Ok(Some(region)) => xclip_region_note(&region),
                    Ok(None) => "not applied (XCLIP OFF)".to_string(),
                    Err(rejection) => xclip_rejection_note(rejection).to_string(),
                };
                format!(
                    "XCLIP ?: INSERT {} has a {kind} clip ({}, inside), {world}{}",
                    before.id.0,
                    if clip.visible { "ON" } else { "OFF" },
                    depth_note(clip)
                )
            }
        };
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object,
                code: "xclip.report".into(),
                message,
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// One boundary/switch write: one transaction, one undo step.
    fn xclip_write(
        &mut self,
        session: &SessionState,
        command: &Command,
        request: &XClipCommand,
    ) -> CadResult<CommandOutcome> {
        Self::validate_xclip_boundary(request)?;
        let (document_id, candidate, before) =
            self.one_selected_insert(session, command, "XCLIP", "xclip")?;
        self.write_block_clip(document_id, candidate, before, request)
    }

    /// The boundary-shape half of the pre-write validation: a malformed boundary
    /// is the same refusal with or without a selected INSERT, and it never opens
    /// a transaction.
    ///
    /// Shared with `CLIP`/`CLIPIT`, which resolve their own selection and then
    /// hand the mapped boundary to [`Self::write_block_clip`].
    pub(crate) fn validate_xclip_boundary(request: &XClipCommand) -> CadResult<()> {
        if let XClipCommand::Rect([minx, miny, maxx, maxy]) = request {
            if ![minx, miny, maxx, maxy]
                .iter()
                .all(|value| value.is_finite())
                || minx >= maxx
                || miny >= maxy
            {
                return Err(xclip_refusal(
                    "xclip.degenerate_rect",
                    format!(
                        "the block-local rectangle must be finite with minx < maxx and \
                         miny < maxy, got [{minx}, {miny}] .. [{maxx}, {maxy}]"
                    ),
                ));
            }
        }
        if let XClipCommand::ClipDepth([front, back]) = request {
            // The model's own rule (`cad_domain::validate_clip_depth`) is the one
            // the constructor applies, so a pair it would refuse is refused here
            // — before a transaction — with this command's code prefix.
            if let Err(reason) = cad_domain::validate_clip_depth(Some(*front), Some(*back)) {
                return Err(xclip_refusal(
                    "xclip.depth_range",
                    format!(
                        "XCLIP CLIPDEPTH needs two finite distances with front <= back: {reason}"
                    ),
                ));
            }
        }
        if let XClipCommand::Polygon(points) = request {
            // The representation layer owns the one "is this a usable ring" rule
            // (`validate_simple_polygon`), so a ring it would refuse is refused
            // here, before a transaction, with this command's code prefix. That
            // covers `<3` points, a repeated vertex, zero area and a
            // self-intersection; the block plane is z = 0, so coplanarity is not
            // in question.
            if let Err(refusal) = cad_representation::layout::validate_simple_polygon(points) {
                return Err(xclip_refusal(
                    xclip_polygon_refusal_code(refusal.code),
                    refusal.message,
                ));
            }
        }
        Ok(())
    }

    /// The validated write half of [`Self::xclip_write`]: one INSERT display row,
    /// one transaction / one undo step.
    ///
    /// Split out so `CLIP`/`CLIPIT` reuse the block-clip model (`BlockClip`, the
    /// display-transaction path and its undo patch) instead of a second one.
    pub(crate) fn write_block_clip(
        &mut self,
        document_id: DocumentId,
        mut candidate: cad_db::DrawingDatabase,
        before: DbEntity,
        request: &XClipCommand,
    ) -> CadResult<CommandOutcome> {
        let SemanticGeometry::Insert { transform, .. } = &before.geometry else {
            unreachable!("one_selected_insert verified the geometry");
        };
        xclip_plan_transform(transform)?;

        let current = candidate.entity_render_attributes(before.id).clip;
        let new_clip = match request {
            XClipCommand::Rect([minx, miny, maxx, maxy]) => {
                // A redefined ring keeps the reference's stored depth band: the
                // band is a property of the clip, not of the boundary, so cutting
                // a new ring must not silently drop a value the file carries
                // (`CLIPDEPTH OFF` is how it is cleared).
                let clip = BlockClip::new(vec![[*minx, *miny], [*maxx, *maxy]], true, true)
                    .with_depth(current_depth(&current).0, current_depth(&current).1)
                    .expect("a stored band is already validated");
                // The render path must accept the boundary, otherwise the
                // command would store a clip that never cuts. `block_clip_boundary`
                // is exactly the map the representation layer applies, so a
                // rotated/sheared rectangle passes (as the quad it is) and only a
                // boundary with no world-XY region is refused.
                match block_clip_boundary(&clip, transform) {
                    Ok(Some(_)) => Some(clip),
                    Ok(None) => unreachable!("a fresh ON/inside clip is always active"),
                    Err(rejection) => return Err(xclip_boundary_refusal(rejection)),
                }
            }
            XClipCommand::Polygon(points) => {
                let clip = BlockClip::new(points.clone(), true, true)
                    .with_depth(current_depth(&current).0, current_depth(&current).1)
                    .expect("a stored band is already validated");
                // Same rule as the rectangle: the mapped region must exist. The
                // pre-write validator already refused a ring with no interior, so
                // this only catches the reference's own transform.
                match block_clip_boundary(&clip, transform) {
                    Ok(Some(_)) => Some(clip),
                    Ok(None) => unreachable!("a fresh ON/inside clip is always active"),
                    Err(rejection) => return Err(xclip_boundary_refusal(rejection)),
                }
            }
            XClipCommand::On => match current.as_ref() {
                None => return Err(xclip_no_boundary(before.id.0, "ON")),
                Some(clip) => Some(BlockClip {
                    visible: true,
                    ..clip.clone()
                }),
            },
            XClipCommand::Off => match current.as_ref() {
                None => return Err(xclip_no_boundary(before.id.0, "OFF")),
                Some(clip) => Some(BlockClip {
                    visible: false,
                    ..clip.clone()
                }),
            },
            XClipCommand::ClipDepth([front, back]) => match current.as_ref() {
                None => return Err(xclip_no_boundary(before.id.0, "CLIPDEPTH")),
                // The shape was validated before the selection; the band is a
                // display attribute of the stored boundary, so it is one
                // `update_entity_display` stage like ON/OFF.
                Some(clip) => Some(BlockClip {
                    front_clip: Some(*front),
                    back_clip: Some(*back),
                    ..clip.clone()
                }),
            },
            XClipCommand::ClipDepthOff => match current.as_ref() {
                None => return Err(xclip_no_boundary(before.id.0, "CLIPDEPTH OFF")),
                Some(clip) => Some(BlockClip {
                    front_clip: None,
                    back_clip: None,
                    ..clip.clone()
                }),
            },
            XClipCommand::Delete => None,
            XClipCommand::Invert => {
                return Err(xclip_refusal(
                    "xclip.invert_not_renderable",
                    format!(
                        "XCLIP INVERT: an inverted clip region has no exact render path in this \
                         build, so entity {} was not modified (the boundary is not stored \
                         invisibly)",
                        before.id.0
                    ),
                ));
            }
            XClipCommand::Report => unreachable!("the report form is handled before the write"),
        };
        let object = Some(ObjectId(before.id.0));
        if new_clip == current {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object,
                    code: "xclip.unchanged".into(),
                    message: format!(
                        "XCLIP: INSERT {} already has this clip state; nothing was written",
                        before.id.0
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }

        let mut attributes = candidate.entity_render_attributes(before.id);
        attributes.clip = new_clip.clone();
        let label = if new_clip.is_some() {
            "xclip"
        } else {
            "xclip delete"
        };
        let transaction = next_transaction_id();
        let before_state = candidate.entity_display_state(before.id);
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction(label, transaction)?;
            staged.update_entity_display(before.id, attributes)?;
            staged.commit()?
        };
        let stored = candidate
            .entity(before.id)
            .cloned()
            .ok_or_else(|| CadError::Invariant("XCLIP: the INSERT vanished after commit".into()))?;
        let after_state = candidate.entity_display_state(before.id);
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: label.into(),
                patches: vec![DrawingPatch {
                    id: before.id,
                    before: Some(before.clone()),
                    after: Some(stored),
                    before_state: Some(before_state),
                    after_state: Some(after_state),
                }],
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;

        let mut diagnostics = Vec::new();
        let (code, message) = match &new_clip {
            Some(clip) if clip.is_rect() => (
                "xclip.applied",
                format!(
                    "XCLIP: INSERT {} has a block-local rectangular clip ({}, {})..({}, {}), {}; \
                     the representation layer maps its four corners at expansion time (an \
                     axis-aligned world rectangle keeps the half-plane clippers, any other angle \
                     is cut as the quad it really is), so it follows the reference through \
                     move/rotate/scale",
                    before.id.0,
                    clip.vertices[0][0],
                    clip.vertices[0][1],
                    clip.vertices[1][0],
                    clip.vertices[1][1],
                    if clip.visible { "ON" } else { "OFF" }
                ),
            ),
            Some(clip) => (
                "xclip.applied",
                format!(
                    "XCLIP: INSERT {} stored a {}-point block-local polygonal clip, {}; the \
                     representation layer clips the expanded members to that ring (concave \
                     boundaries included) at expansion time",
                    before.id.0,
                    clip.vertices.len(),
                    if clip.visible { "ON" } else { "OFF" }
                ),
            ),
            None => (
                "xclip.removed",
                format!(
                    "XCLIP DELETE: cleared the clip boundary on INSERT {}",
                    before.id.0
                ),
            ),
        };
        // `CLIPDEPTH` writes are the same display transaction as the boundary
        // forms, so the one diagnostic states the resulting depth band too.
        let message = match &new_clip {
            Some(clip) => format!("{message}{}", depth_note(clip)),
            None => message,
        };
        diagnostics.push(Diagnostic {
            object,
            code: code.into(),
            message,
        });
        Ok(CommandOutcome {
            objects: vec![ObjectId(before.id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    /// The one directly addressable, model-space selected `INSERT`, plus a
    /// mutable drawing candidate cloned from the document.
    ///
    /// Shared by the report and every write so the selection refusals
    /// (`<code>.no_selection` / `.multiple` / `.not_insert`) are worded and coded
    /// once. A block member (an INSERT reached through another INSERT, or one
    /// living in block space) is refused: its clip would belong to the block
    /// definition, not to a visible reference.
    fn one_selected_insert(
        &self,
        session: &SessionState,
        command: &Command,
        name: &str,
        code: &str,
    ) -> CadResult<(DocumentId, cad_db::DrawingDatabase, DbEntity)> {
        let references = session.selection.refs();
        let reference = match references {
            [] => {
                return Err(xclip_refusal(
                    format!("{code}.no_selection"),
                    format!("{name} needs exactly one selected INSERT; nothing is selected"),
                ));
            }
            [one] => one,
            many => {
                return Err(xclip_refusal(
                    format!("{code}.multiple"),
                    format!(
                        "{name} edits exactly one INSERT; {} entities are selected",
                        many.len()
                    ),
                ));
            }
        };
        if reference.document != command.document
            || !reference.instance.0.is_empty()
            || reference.sub_element.is_some()
        {
            return Err(xclip_refusal(
                format!("{code}.not_insert"),
                format!(
                    "entity {} is not a directly addressable INSERT in this document (a block \
                     member has no clip of its own)",
                    reference.entity.0
                ),
            ));
        }
        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let candidate = document.drawing.as_ref().clone();
        let before = candidate.entity(reference.entity).cloned().ok_or_else(|| {
            xclip_refusal(
                format!("{code}.not_insert"),
                format!(
                    "entity {} does not exist in this drawing",
                    reference.entity.0
                ),
            )
        })?;
        if before.space != SpaceId::Model {
            return Err(xclip_refusal(
                format!("{code}.not_insert"),
                format!(
                    "entity {} is a block member or paper-space reference, not a model-space \
                     INSERT",
                    before.id.0
                ),
            ));
        }
        if !matches!(before.geometry, SemanticGeometry::Insert { .. }) {
            return Err(xclip_refusal(
                format!("{code}.not_insert"),
                format!(
                    "entity {} is a {}, not an INSERT",
                    before.id.0,
                    class_name(&before.geometry)
                ),
            ));
        }
        Ok((document_id, candidate, before))
    }
}
