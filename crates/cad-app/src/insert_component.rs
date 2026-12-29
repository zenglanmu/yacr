
impl Application {
    pub(crate) fn insert_component(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (name, insertion, rotation_deg, scale) =
            match &command.payload {
                CommandPayload::InsertComponent(component) => (
                    component.name.clone(),
                    component.insertion,
                    component.rotation_deg,
                    component.scale,
                ),
                CommandPayload::None => (
                    None,
                    cad_domain::Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    0.0,
                    1.0,
                ),
                _ => return Err(CadError::InvalidInput(
                    "INSERTCOMPONENT needs an InsertComponent { name, insertion, rotation_deg, \
                     scale } payload"
                        .into(),
                )),
            };
        if !(insertion.x.is_finite() && insertion.y.is_finite() && insertion.z.is_finite()) {
            return Err(CadError::InvalidInput(
                "insertcomponent.invalid: the insertion point must be finite".into(),
            ));
        }
        if !rotation_deg.is_finite() {
            return Err(CadError::InvalidInput(
                "insertcomponent.rotation: the component rotation must be finite".into(),
            ));
        }
        if !scale.is_finite() || scale <= 0.0 {
            return Err(CadError::InvalidInput(
                "insertcomponent.scale: the component scale must be finite and positive".into(),
            ));
        }
        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let block = match name.as_deref() {
            Some(name) => document.drawing.block_by_name(name),
            None => document.drawing.blocks().next(),
        }
        .ok_or_else(|| {
            CadError::InvalidInput(
                "insertcomponent.no_block: the document has no such component block".into(),
            )
        })?;
        let block_name = document
            .drawing
            .block_name(block.id)
            .filter(|name| !name.trim().is_empty())
            .ok_or_else(|| {
                CadError::InvalidInput(
                    "insertcomponent.unnamed_block: the component block has no name".into(),
                )
            })?
            .to_string();
        let inner = Command {
            schema_version: command.schema_version,
            id: CommandId::InsertBlock,
            document: command.document,
            viewport: command.viewport,
            payload: CommandPayload::InsertBlock {
                insertion,
                name: block_name,
                scale: [scale, scale, scale],
                rotation_deg,
            },
        };
        self.insert_block(session, &inner)
    }

    pub(crate) fn apply_mate(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let spec = match &command.payload {
            CommandPayload::Mate(spec) => *spec,
            CommandPayload::None => AssemblyMateSpec {
                kind: MateKind::Coincident,
                value: None,
            },
            _ => {
                return Err(CadError::InvalidInput(
                    "MATE needs an AssemblyMateSpec { kind, value } payload".into(),
                ))
            }
        };
        let kind = spec.kind;
        let value = match (kind, spec.value) {
            (MateKind::Distance, Some(value)) if value.is_finite() && value >= 0.0 => Some(value),
            (MateKind::Distance, _) => {
                return Err(CadError::InvalidInput(
                    "assembly.mate.invalid_value: a distance mate needs a finite, non-negative value"
                        .into(),
                ));
            }
            (MateKind::Angle, Some(value))
                if value.is_finite() && (0.0..=180.0).contains(&value) =>
            {
                Some(value)
            }
            (MateKind::Angle, _) => {
                return Err(CadError::InvalidInput(
                    "assembly.mate.invalid_value: an angle mate needs a finite value in [0, 180] degrees"
                        .into(),
                ));
            }
            (_, Some(_)) => {
                return Err(CadError::InvalidInput(
                    "assembly.mate.value: only distance and angle mates take a value".into(),
                ));
            }
            (_, None) => None,
        };
        let refs = session.selection.refs().to_vec();
        let mut selected: Vec<(cad_db::DbEntity, SelectionRef, Option<String>)> = Vec::new();
        {
            let document = self
                .workspace
                .documents
                .get(&command.document)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            for reference in refs {
                if reference.document != command.document {
                    return Err(CadError::InvalidInput(
                        "assembly.mate.foreign_document: a mate needs two elements of this document"
                            .into(),
                    ));
                }
                let key = reference
                    .sub_element
                    .as_ref()
                    .map(|sub| sub.source_key.clone());
                if selected
                    .iter()
                    .any(|(entity, _, existing)| entity.id == reference.entity && existing == &key)
                {
                    continue;
                }
                let entity = document
                    .drawing
                    .entity(reference.entity)
                    .ok_or_else(|| {
                        CadError::InvalidInput(format!(
                            "assembly.mate.missing: element {} does not exist",
                            reference.entity.0
                        ))
                    })?
                    .clone();
                if entity.space != SpaceId::Model {
                    return Err(CadError::InvalidInput(
                        "assembly.mate.not_component: MATE needs model-space components or body faces/edges"
                            .into(),
                    ));
                }
                match (&entity.geometry, &key) {
                    (SemanticGeometry::Insert { .. }, None) => {}
                    (SemanticGeometry::Body3d(_), Some(sub)) => {
                        if crate::assembly::canonical_sub_element(&entity, sub).is_none() {
                            return Err(CadError::InvalidInput(
                                "assembly.mate.unsupported_reference: the sub-element is not a planar face, a cylindrical, conical or spherical face (concentric accepts cylinders, cones and spheres; tangent accepts cylinders, cones, spheres and planes) or a linear mesh edge"
                                    .into(),
                            ));
                        }
                    }
                    (SemanticGeometry::Insert { .. }, Some(_)) => {
                        return Err(CadError::InvalidInput(
                            "assembly.mate.sub_element: a block component reference has no face/edge sub-element"
                                .into(),
                        ));
                    }
                    (SemanticGeometry::Body3d(_), None) => {
                        if kind == MateKind::Concentric {
                            return Err(CadError::InvalidInput(
                                "assembly.mate.concentric_reference: a concentric mate needs two cylindrical, conical or spherical face references"
                                    .into(),
                            ));
                        }
                        if kind == MateKind::Tangent {
                            return Err(CadError::InvalidInput(
                                "assembly.mate.tangent_reference: a tangent mate needs two cylindrical face references, a cylindrical face reference and a planar face reference, a conical face reference and a planar face reference, a conical face reference and a cylindrical face reference, a conical face reference and a spherical face reference, two conical face references, a spherical face reference and a planar face reference, a spherical face reference and a cylindrical face reference, or two spherical face references"
                                    .into(),
                            ));
                        }
                        if kind == MateKind::Symmetric {
                            return Err(CadError::InvalidInput(
                                "assembly.mate.symmetric_reference: a symmetric mate needs three sub-element references (two planar faces, two linear edge/axis references, or two spherical centre references, and one planar symmetry face), not a whole body"
                                    .into(),
                            ));
                        }
                        return Err(CadError::InvalidInput(
                            "assembly.mate.sub_element: select a face or edge of the body, not the whole body"
                                .into(),
                        ));
                    }
                    _ => {
                        return Err(CadError::InvalidInput(
                            "assembly.mate.not_component: MATE needs two INSERT components or two body faces/edges"
                                .into(),
                        ));
                    }
                }
                let key = match key {
                    Some(key) => Some(
                        crate::assembly::canonical_sub_element(&entity, &key).ok_or_else(|| {
                            CadError::InvalidInput(
                                "assembly.mate.unsupported_reference: the sub-element is not a planar face, a cylindrical, conical or spherical face (concentric accepts cylinders, cones and spheres; tangent accepts cylinders, cones, spheres and planes) or a linear mesh edge"
                                    .into(),
                            )
                        })?,
                    ),
                    None => None,
                };
                selected.push((entity, reference, key));
            }
        }
        let expected = if kind == MateKind::Symmetric { 3 } else { 2 };
        if selected.len() != expected {
            return Err(CadError::InvalidInput(if kind == MateKind::Symmetric {
                "assembly.mate.symmetric_reference: a symmetric mate needs exactly three references: two planar faces, two linear edge/axis references, or two spherical centre references to mirror and one planar symmetry face"
                    .into()
            } else {
                "assembly.mate.needs_two_components: select exactly two components, faces or edges"
                    .into()
            }));
        }
        let sub_mode = selected[0].2.is_some();
        if kind == MateKind::Symmetric && selected.iter().any(|(_, _, key)| key.is_none()) {
            return Err(CadError::InvalidInput(
                "assembly.mate.symmetric_reference: a symmetric mate needs three sub-element references, not whole components"
                    .into(),
            ));
        }
        if kind == MateKind::Tangent && (!sub_mode || selected[1].2.is_some() != sub_mode) {
            return Err(CadError::InvalidInput(
                "assembly.mate.tangent_reference: a tangent mate needs two cylindrical face references, a cylindrical face reference and a planar face reference, a conical face reference and a planar face reference, a conical face reference and a cylindrical face reference, a conical face reference and a spherical face reference, two conical face references, a spherical face reference and a planar face reference, a spherical face reference and a cylindrical face reference, or two spherical face references"
                    .into(),
            ));
        }
        if selected[1].2.is_some() != sub_mode {
            return Err(CadError::InvalidInput(
                "assembly.mate.reference_mix: select either two whole components or two faces/edges"
                    .into(),
            ));
        }
        if sub_mode && kind == MateKind::Lock {
            return Err(CadError::InvalidInput(
                "assembly.mate.lock_reference: a lock mate applies to whole components only".into(),
            ));
        }
        if sub_mode && kind == MateKind::LockRotation {
            return Err(CadError::InvalidInput(
                "assembly.mate.lockrotation_origin_only: a lock-rotation mate applies to whole components only"
                    .into(),
            ));
        }
        if kind == MateKind::Concentric && !sub_mode {
            return Err(CadError::InvalidInput(
                "assembly.mate.concentric_reference: a concentric mate needs two cylindrical, conical or spherical face references"
                    .into(),
            ));
        }
        let sub_elements: Vec<Option<String>> = if sub_mode {
            selected.iter().map(|(_, _, key)| key.clone()).collect()
        } else {
            Vec::new()
        };
        if sub_mode {
            let first_ref = selected[0]
                .2
                .as_deref()
                .and_then(|key| crate::assembly::resolve_mate_ref(&selected[0].0, key));
            let second_ref = selected[1]
                .2
                .as_deref()
                .and_then(|key| crate::assembly::resolve_mate_ref(&selected[1].0, key));
            let third_ref = selected.get(2).and_then(|(entity, _, key)| {
                key.as_deref()
                    .and_then(|key| crate::assembly::resolve_mate_ref(entity, key))
            });
            let first_axis = matches!(first_ref, Some(crate::assembly::MateRef::Axis { .. }));
            let second_axis = matches!(second_ref, Some(crate::assembly::MateRef::Axis { .. }));
            let first_center = matches!(first_ref, Some(crate::assembly::MateRef::Center { .. }));
            let second_center = matches!(second_ref, Some(crate::assembly::MateRef::Center { .. }));
            let first_face = matches!(first_ref, Some(crate::assembly::MateRef::Face { .. }));
            let second_face = matches!(second_ref, Some(crate::assembly::MateRef::Face { .. }));
            let face_face = first_face && second_face;
            let first_edge = matches!(first_ref, Some(crate::assembly::MateRef::Edge { .. }));
            let second_edge = matches!(second_ref, Some(crate::assembly::MateRef::Edge { .. }));
            let edge_pair = first_edge && second_edge;
            let face_center = (first_center && second_face)
                || (second_center && first_face)
                || (first_center && (second_center || second_axis || second_edge))
                || (second_center && (first_axis || first_edge));
            let face_line = (first_face && (second_axis || second_edge))
                || ((first_axis || first_edge) && second_face);
            let line_pair = (first_axis || first_edge) && (second_axis || second_edge);
            if kind == MateKind::Distance {
                let degenerate = (line_pair || face_line)
                    && first_ref.zip(second_ref).is_some_and(|(f, s)| {
                        sub_element_delta(kind, value, f, s, false).is_none()
                    });
                let valid = face_face || line_pair || face_center || face_line;
                if !valid || degenerate {
                    return Err(CadError::InvalidInput(
                        "assembly.mate.distance_reference: a distance mate needs two planar face references, two cylindrical/conical axis face references, two linear edge references or a cylindrical/conical axis reference and a linear edge reference (two cylindrical/conical axis or linear edge references in either order), a planar face reference and an axis parallel to it or a planar face reference and a linear edge reference parallel to it, a cylindrical/conical axis or a linear edge reference and a spherical centre reference, a planar face reference and a spherical centre reference or two spherical centre references with a unique separation direction when applied to sub-elements"
                            .into(),
                    ));
                }
            } else if kind == MateKind::Symmetric {
                let valid = matches!(third_ref, Some(crate::assembly::MateRef::Face { .. }))
                    && (face_face || line_pair || (first_center && second_center));
                if !valid {
                    return Err(CadError::InvalidInput(
                        "assembly.mate.symmetric_reference: a symmetric mate needs two planar faces, two linear edge/axis references, or two spherical centre references, and one planar symmetry face"
                            .into(),
                    ));
                }
                if selected[2].0.id == selected[1].0.id {
                    return Err(CadError::InvalidInput(
                        "assembly.mate.symmetric_reference: the symmetry plane must not belong to the moved second component"
                            .into(),
                    ));
                }
            } else if kind == MateKind::Concentric {
                if !((first_axis || first_center) && (second_axis || second_center)) {
                    return Err(CadError::InvalidInput(
                        "assembly.mate.concentric_reference: a concentric mate needs two cylindrical, conical or spherical face references"
                            .into(),
                    ));
                }
            } else if kind == MateKind::Tangent {
                if !crate::assembly::tangent_pair_supported(first_ref, second_ref) {
                    return Err(CadError::InvalidInput(
                        "assembly.mate.tangent_reference: a tangent mate needs two cylindrical face references, a cylindrical face reference and a planar face reference, a conical face reference and a planar face reference, a conical face reference and a cylindrical face reference, a conical face reference and a spherical face reference, two conical face references, a spherical face reference and a planar face reference, a spherical face reference and a cylindrical face reference, or two spherical face references"
                            .into(),
                    ));
                }
            } else if kind == MateKind::Parallel {
                crate::assembly::require_parallel_pair(first_ref, second_ref)?;
            } else if matches!(kind, MateKind::Angle | MateKind::Perpendicular) && line_pair {
            } else if kind == MateKind::Coincident && line_pair && (first_axis || second_axis) {
            } else {
                if first_axis || second_axis || first_center || second_center {
                    return Err(CadError::InvalidInput(
                        "assembly.mate.concentric_reference: an axis or spherical-centre face reference is only accepted by a concentric mate, by an angle, parallel or perpendicular mate when both references are linear (axis/edge), by a coincident mate when both references are linear (axis/edge), or by a tangent mate against a plane, another spherical face, a cylindrical face or a conical face"
                            .into(),
                    ));
                }
                let same_kind = face_face || edge_pair;
                if !same_kind {
                    return Err(CadError::InvalidInput(
                        "assembly.mate.reference_mix: a face mate needs two faces and an edge mate two edges"
                            .into(),
                    ));
                }
            }
        }
        let (first, _, _) = &selected[0];
        let (second, second_ref, _) = &selected[1];
        let value = if kind == MateKind::LockRotation {
            let Some(degrees) = crate::assembly::lock_rotation_angle(first, second) else {
                return Err(CadError::InvalidInput(
                    "assembly.mate.lockrotation_angle: the components have no rotation placement"
                        .into(),
                ));
            };
            Some(degrees)
        } else {
            value
        };
        let components: Vec<EntityId> = if kind == MateKind::Symmetric {
            selected.iter().map(|(entity, _, _)| entity.id).collect()
        } else {
            vec![first.id, second.id]
        };
        let already = has_mate(session, kind, value, &components, &sub_elements);
        let mut relations = session.assembly_mates.clone();
        if !already {
            relations.push(AssemblyMate {
                kind,
                components: components.clone(),
                value,
                sub_elements: sub_elements.clone(),
                flipped: false,
            });
        }
        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let updated = crate::assembly::solved_mate_entities(&document.drawing, &relations)?;
        let mut outcome = if updated.is_empty() {
            CommandOutcome::none()
        } else {
            let mut candidate = document.drawing.as_ref().clone();
            let transaction = crate::app_drawing::next_transaction_id();
            let mut patches = Vec::with_capacity(updated.len());
            let mut objects = Vec::with_capacity(updated.len());
            {
                let mut staged =
                    candidate.begin_drawing_transaction("assembly mate", transaction)?;
                for after in updated {
                    let before = document.drawing.entity(after.id).cloned().ok_or_else(|| {
                        CadError::Invariant(format!(
                            "assembly.mate: component {} vanished",
                            after.id.0
                        ))
                    })?;
                    staged.update_entity(after.clone())?;
                    patches.push(drawing_patch(after.id, Some(before), Some(after.clone())));
                    objects.push(ObjectId(after.id.0));
                }
                let change_set = staged.commit()?;
                self.publish_candidate(
                    command.document,
                    candidate,
                    DrawingUndoRecord::entity_only(transaction, "assembly mate", patches),
                )?;
                CommandOutcome {
                    objects,
                    changes: Some(Arc::new(change_set)),
                    diagnostics: Vec::new(),
                    measurement: None,
                    point_report: None,
                }
            }
        };
        session.assembly_mates = relations;
        let _ = second_ref;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: "assembly.mate.applied".into(),
            message: format!(
                "{} mate recorded between components {} and {} ({} session mate(s))",
                kind.token().to_ascii_uppercase(),
                first.id.0,
                second.id.0,
                session.assembly_mates.len()
            ),
        });
        Ok(outcome)
    }
}
