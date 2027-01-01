#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `MLEADERCOLLECT`: merge the selected MULTILEADERs into one.
    ///
    /// Refusals (named, nothing written): `mleadercollect.payload`,
    /// `mleadercollect.selection`, `mleadercollect.not_addressable`,
    /// `mleadercollect.target_missing`, `mleadercollect.space`,
    /// `mleadercollect.not_mleader`, `mleadercollect.content`,
    /// `mleadercollect.reserved`.
    ///
    /// A differing style, override mask or plane frame is **adopted** from the
    /// first selected leader, and whatever the DXF format can carry per line
    /// (path type `170`, arrowhead size `40` behind override word `93`) is kept
    /// on the line itself; the rest is named in `mleadercollect.style_adopted`
    /// / `mleadercollect.plane_adopted`. See [`CollectAdoption`].
    pub(crate) fn mleader_collect(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid(
                "mleadercollect",
                "payload",
                "MLEADERCOLLECT takes no payload; the current selection is the object input",
            ));
        }
        let leaders = self.resolve_selected_leaders(session, command, "mleadercollect")?;
        if leaders.len() < 2 {
            return Err(invalid(
                "mleadercollect",
                "selection",
                format!(
                    "MLEADERCOLLECT needs at least two selected MULTILEADERs, got {}",
                    leaders.len()
                ),
            ));
        }
        let base = &leaders[0].leader;
        for resolved in &leaders {
            let leader = &resolved.leader;
            if leader.content().kind() != MLeaderContentKind::Text
                || leader.text().string.trim().is_empty()
            {
                return Err(unsupported(
                    "mleadercollect",
                    "content",
                    format!(
                        "entity {} carries {} content, not text; collecting merges the annotation \
                         strings, so every source must be an MText leader",
                        resolved.entity.id.0,
                        leader.content().kind().token()
                    ),
                ));
            }
            if !reserved_is_empty(leader.reserved()) {
                return Err(unsupported(
                    "mleadercollect",
                    "reserved",
                    format!(
                        "entity {} carries unmodelled reserved data (breaks/background/columns); \
                         break pairs and columns are per-source records with no merge semantics, \
                         so collecting would drop them",
                        resolved.entity.id.0
                    ),
                ));
            }
        }

        let mut adoption = CollectAdoption::new(base);
        let mut carried_per_line = false;
        let mut roots = Vec::new();
        let mut lines = Vec::new();
        let mut strings = Vec::with_capacity(leaders.len());
        for (source_index, resolved) in leaders.iter().enumerate() {
            let leader = &resolved.leader;
            if source_index > 0 {
                adoption.note_style(leader, resolved.entity.id.0);
                adoption.note_plane(leader, resolved.entity.id.0);
            }
            let root_offset = roots.len();
            for root in leader.roots() {
                let mut root = root.clone();
                root.leader_index = roots.len() as i32;
                // Every collected leader line ends on the one annotation: the
                // root's landing point moves to the base text position, and the
                // derived dogleg is rebuilt from that root's own last vertex. A
                // multileader has exactly one annotation text, so leaving the
                // other roots' landings elsewhere would draw leader lines to
                // nothing. The root's own dogleg length/direction (LEADER `40` /
                // `11`) travel with the clone, so no root loses its dogleg.
                root.landing_point = base.text().location;
                roots.push(root);
            }
            for line in leader.lines() {
                // The per-line values this line actually draws with, resolved
                // the one way the display resolves them.
                let path = effective_line_path(leader, line);
                let arrowhead = effective_line_arrowhead(leader, line);
                let mut line = line.clone();
                line.root_index += root_offset;
                // DXF can carry both of these per line (170/40 behind override
                // word 93), so a difference from the base snapshot is preserved
                // instead of being adopted.
                if path != adoption.path {
                    line.path_type = path;
                    line.override_flags |= MLeaderLine::PATH_TYPE;
                    carried_per_line = true;
                }
                if !same_measure(arrowhead, adoption.arrowhead) {
                    if arrowhead.is_finite() {
                        line.arrowhead_size = arrowhead;
                        line.override_flags |= MLeaderLine::ARROWHEAD_SIZE;
                        carried_per_line = true;
                    } else {
                        // A non-finite source size cannot be written as an
                        // override; the merged line falls back to the base
                        // snapshot, and the report names it.
                        adoption.note_field(
                            "per-line arrowhead size (leader-line 40, non-finite source value)",
                            resolved.entity.id.0,
                        );
                    }
                }
                lines.push(line);
            }
            strings.push(leader.text().string.clone());
        }
        let base_text = base.text();
        let text = MLeaderText {
            string: strings.join("\\P"),
            ..base_text.clone()
        };
        let root_count = roots.len();
        let line_count = lines.len();
        let parts = MultiLeaderParts {
            style: base.style().clone(),
            style_name: base.style_name().to_string(),
            override_mask: base.override_mask(),
            content: MLeaderContent::Text,
            text,
            roots,
            lines,
            reserved: MLeaderReserved::default(),
            plane: base.plane(),
        };
        let collected = MultiLeaderGeometry::new(parts)?;
        let sources: Vec<DbEntity> = leaders
            .iter()
            .map(|resolved| resolved.entity.clone())
            .collect();
        let produced = vec![ProducedEntity {
            geometry: SemanticGeometry::MultiLeader(Box::new(collected)),
            layer: sources[0].layer,
            space: sources[0].space.clone(),
        }];
        let count = sources.len();
        let mut outcome = replace_entities(
            self,
            command,
            sources,
            produced,
            "mleadercollect",
            "mleadercollect.applied",
        )?;
        outcome.diagnostics.push(Diagnostic {
            object: outcome.objects.first().copied(),
            code: "mleadercollect.representation".into(),
            message: format!(
                "MLEADERCOLLECT: merged {count} MULTILEADERs into one annotation with {} roots \
                 and {} leader line(s); the text strings are joined with MTEXT's \\P paragraph \
                 break, every root landing is retargeted to the base text position and the \
                 first leader's style snapshot is kept",
                root_count, line_count
            ),
        });
        outcome
            .diagnostics
            .extend(adoption.report(carried_per_line));
        Ok(outcome)
    }

    /// Stage one `update_entity` per target in **one** transaction / one undo step.
    pub(crate) fn update_entities(
        &mut self,
        command: &Command,
        targets: Vec<(DbEntity, DbEntity)>,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate = document.drawing.as_ref().clone();
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction(label, transaction)?;
            for (_, after) in &targets {
                staged.update_entity(after.clone())?;
            }
            staged.commit()?
        };
        let mut patches = Vec::with_capacity(targets.len());
        let mut objects = Vec::with_capacity(targets.len());
        for (before, _) in &targets {
            let after = candidate.entity(before.id).cloned().ok_or_else(|| {
                CadError::Invariant(format!("{label}: an edited leader vanished after commit"))
            })?;
            patches.push(drawing_patch(before.id, Some(before.clone()), Some(after)));
            objects.push(ObjectId(before.id.0));
        }
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: label.to_string(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                layout_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: Vec::new(),
            measurement: None,
            point_report: None,
        })
    }
}
/// Resolve every selected ref as a model-space MULTILEADER.
impl Application {
    pub(crate) fn resolve_selected_leaders(
        &self,
        session: &SessionState,
        command: &Command,
        prefix: &str,
    ) -> CadResult<Vec<ResolvedLeader>> {
        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let drawing = document.drawing.as_ref();
        let references = session.selection.refs();
        let mut resolved = Vec::with_capacity(references.len());
        for reference in references {
            resolved.push(resolve_leader(drawing, command, reference, prefix)?);
        }
        Ok(resolved)
    }
}
/// Re-read one selected ref as a model-space MULTILEADER.
pub(crate) fn resolve_leader(
    drawing: &cad_db::DrawingDatabase,
    command: &Command,
    reference: &SelectionRef,
    prefix: &str,
) -> CadResult<ResolvedLeader> {
    if reference.document != command.document {
        return Err(invalid(
            prefix,
            "not_addressable",
            format!(
                "the ref for entity {} belongs to another document",
                reference.entity.0
            ),
        ));
    }
    if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
        return Err(unsupported(
            prefix,
            "not_addressable",
            format!(
                "entity {} is referenced through a block instance or a sub-element; pick the \
                 MULTILEADER entity itself",
                reference.entity.0
            ),
        ));
    }
    let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
        invalid(
            prefix,
            "target_missing",
            format!(
                "entity {} does not exist in this drawing",
                reference.entity.0
            ),
        )
    })?;
    if entity.space != SpaceId::Model {
        return Err(unsupported(
            prefix,
            "space",
            format!(
                "entity {} is not in model space; this edit is model-space only",
                reference.entity.0
            ),
        ));
    }
    let leader = match &entity.geometry {
        SemanticGeometry::MultiLeader(leader) => leader.as_ref().clone(),
        other => {
            return Err(unsupported(
                prefix,
                "not_mleader",
                format!(
                    "entity {} is a {} entity, not a MULTILEADER",
                    reference.entity.0,
                    class_name(other)
                ),
            ))
        }
    };
    Ok(ResolvedLeader { entity, leader })
}
/// Rebuild a leader with its annotation translated to `target`, keeping every
/// leader line's first (arrow) vertex fixed.
pub(crate) fn move_annotation(
    leader: &MultiLeaderGeometry,
    target: Point3,
) -> CadResult<MultiLeaderGeometry> {
    let current = leader.text().location;
    let delta = cad_geometry::sub(target, current);
    let mut parts = parts_of(leader);
    for root in &mut parts.roots {
        root.landing_point = cad_geometry::add(root.landing_point, delta);
    }
    for line in &mut parts.lines {
        for point in line.points.iter_mut().skip(1) {
            *point = cad_geometry::add(*point, delta);
        }
    }
    parts.text.location = target;
    MultiLeaderGeometry::new(parts)
}
/// Apply one typed action to one stored multileader definition.
///
/// `Ok(None)` is the declared **no-op**: the stored data already carries exactly
/// the requested state, so staging it would bump the revision and the undo stack
/// for nothing. Every refusal is an `Err` and leaves the leader untouched, so a
/// selection-wide edit stays all-or-nothing.
pub(crate) fn edit_leader_lines(
    leader: &MultiLeaderGeometry,
    action: &MLeaderEditAction,
) -> CadResult<Option<MultiLeaderGeometry>> {
    match action {
        MLeaderEditAction::Add { arrow } => add_leader_line(leader, *arrow).map(Some),
        MLeaderEditAction::Remove { line_index } => {
            remove_leader_line(leader, *line_index).map(Some)
        }
        MLeaderEditAction::AddVertex {
            line_index,
            vertex_index,
            vertex,
        } => add_leader_vertex(leader, *line_index, *vertex_index, *vertex),
        MLeaderEditAction::RemoveVertex {
            line_index,
            vertex_index,
        } => remove_leader_vertex(leader, *line_index, *vertex_index),
        MLeaderEditAction::SetPathType {
            line_index,
            path_type,
        } => set_line_path_type(leader, *line_index, *path_type),
        MLeaderEditAction::SetArrowheadSize { line_index, size } => {
            set_line_arrowhead_size(leader, *line_index, *size)
        }
        MLeaderEditAction::ClearOverride { line_index, field } => {
            clear_line_override(leader, *line_index, *field)
        }
        MLeaderEditAction::SetText { text } => set_leader_text(leader, text),
    }
}
