//! Bounded assembly commands: component insert and component-origin/sub-element mates.
//! Components are ordinary block references (INSERTCOMPONENT reuses the block-table read and
//! INSERT path); MATE solves the selected pair in one transaction and records the session mate.

use crate::assembly::{has_mate, sub_element_delta, AssemblyMate, AssemblyMateSpec};
use crate::*;
use cad_domain::assembly::MateKind;
use cad_domain::{Point3, SelectionRef, SemanticGeometry, SpaceId, Transform3, WorldAxis};
use cad_history::{drawing_patch, DrawingUndoRecord};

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

impl Application {
    /// `REPLACECOMPONENT <name>`: retarget every selected component `INSERT` to
    /// the named block definition.
    ///
    /// The selection must be whole model-space `INSERT` components (repeated refs
    /// are deduplicated); a sub-element, a non-`INSERT`, a non-model-space entity
    /// or an empty selection is refused by name before anything is staged. Each
    /// changed reference keeps its id, layer, space, draw-order, object metadata,
    /// transform and attribute values — only the block id changes. One
    /// transaction / one `ChangeSet` / one entity-only undo step covers every
    /// changed row; a selection whose components already use the block writes
    /// nothing.
    pub(crate) fn replace_component(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let name = match &command.payload {
            CommandPayload::ReplaceComponent(input) => input.name.trim().to_string(),
            CommandPayload::None => String::new(),
            _ => {
                return Err(CadError::InvalidInput(
                    "REPLACECOMPONENT needs a ReplaceComponent { name } payload".into(),
                ))
            }
        };
        if name.is_empty() || name.len() > 128 || name.chars().any(char::is_control) {
            return Err(CadError::InvalidInput(
                "assembly.replace.name: the block name must be non-empty, at most 128 bytes and free of control characters"
                    .into(),
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "assembly.replace.selection: REPLACECOMPONENT needs at least one selected component"
                    .into(),
            ));
        }
        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let resolved_id = document
            .drawing
            .block_by_name(&name)
            .ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "assembly.replace.unknown_block: no block named `{name}`"
                ))
            })?
            .id;
        let stored_name = document
            .drawing
            .block_name(resolved_id)
            .filter(|stored| !stored.trim().is_empty())
            .ok_or_else(|| {
                CadError::InvalidInput(
                    "assembly.replace.unnamed_block: the resolved block has no name".into(),
                )
            })?
            .to_string();
        // Validate and deduplicate the selection before staging anything.
        let mut targets: Vec<EntityId> = Vec::new();
        for reference in &refs {
            if targets.contains(&reference.entity) {
                continue;
            }
            if reference.sub_element.is_some() {
                return Err(CadError::InvalidInput(
                    "assembly.replace.not_component: a component is a whole INSERT, not a face/edge sub-element"
                        .into(),
                ));
            }
            let entity = document.drawing.entity(reference.entity);
            let is_component = reference.document == command.document
                && entity.is_some_and(|entity| {
                    entity.space == SpaceId::Model
                        && matches!(entity.geometry, SemanticGeometry::Insert { .. })
                });
            if !is_component {
                return Err(CadError::InvalidInput(
                    "assembly.replace.not_component: select model-space INSERT components only"
                        .into(),
                ));
            }
            targets.push(reference.entity);
        }
        // Only references pointing at another block change; the rest are left
        // exactly as they are.
        let mut changed: Vec<(cad_db::DbEntity, cad_db::DbEntity)> = Vec::new();
        for id in &targets {
            let before = document
                .drawing
                .entity(*id)
                .cloned()
                .ok_or_else(|| CadError::Invariant(format!("component {} vanished", id.0)))?;
            let SemanticGeometry::Insert {
                block,
                transform,
                attributes,
            } = &before.geometry
            else {
                continue;
            };
            if *block == resolved_id {
                continue;
            }
            let after = cad_db::DbEntity {
                geometry: SemanticGeometry::Insert {
                    block: resolved_id,
                    transform: *transform,
                    attributes: attributes.clone(),
                },
                ..before.clone()
            };
            changed.push((before, after));
        }
        if changed.is_empty() {
            return Ok(crate::app_layout::paper_writes::unchanged_outcome(
                "assembly.replace.unchanged",
                format!("REPLACECOMPONENT: all selected components already use {stored_name}"),
            ));
        }
        let transaction = crate::app_drawing::next_transaction_id();
        let mut candidate = document.drawing.as_ref().clone();
        let change_set = {
            let mut staged =
                candidate.begin_drawing_transaction("replace component", transaction)?;
            for (_, after) in &changed {
                staged.update_entity(after.clone())?;
            }
            staged.commit()?
        };
        let mut patches = Vec::with_capacity(changed.len());
        let mut objects = Vec::with_capacity(changed.len());
        for (before, after) in &changed {
            patches.push(drawing_patch(
                after.id,
                Some(before.clone()),
                Some(after.clone()),
            ));
            objects.push(ObjectId(after.id.0));
        }
        self.publish_candidate(
            command.document,
            candidate,
            DrawingUndoRecord::entity_only(transaction, "replace component", patches),
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "assembly.replace.applied".into(),
                message: format!(
                    "REPLACECOMPONENT retargeted {} component(s) to block `{stored_name}`",
                    changed.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}

impl Application {
    /// `MATEFLIP`: flip the alignment of the last flippable session mate.
    ///
    /// Payload-free flips the last row; `CommandPayload::MateFlip(n)` flips 1-based mate `n`. The target row of `session.assembly_mates` must be an
    /// origin or face/edge/axis `PARALLEL`, a face/edge `COINCIDENT`, a
    /// cylindrical-or-conical-face `CONCENTRIC` (a `CONCENTRIC` that names a
    /// spherical face has no direction to reverse and is refused with
    /// `mateflip.unsupported_reference`), a `TANGENT` between a cylinder, a cone
    /// or a sphere and a plane, a cylinder and a cone (cylinder first), a cone and
    /// a sphere, two cylinders of different radii, or two spheres of different radii, an
    /// origin, face/edge or axis-pair `ANGLE`, origin, face/edge or axis-pair
    /// `PERPENDICULAR`, or an origin, face/face, axis/axis, edge/edge,
    /// planar-face/parallel-axis or planar-face/parallel-edge `DISTANCE`;
    /// origin `COINCIDENT`, `LOCK`, `LOCKROTATION` and `SYMMETRIC` are refused
    /// by kind token (`mateflip.unsupported_kind`). A `TANGENT` that has no flipped
    /// solution (a conical axis with no known half angle, a tangency point
    /// below the apex, a cone first and a cylinder second, a sphere and a cylinder,
    /// two equal-radius cylinders or spheres whose internal tangency is degenerate, or an unresolvable reference) is
    /// refused with `mateflip.tangent_unsupported`; an `ANGLE`/`PERPENDICULAR`/
    /// `DISTANCE` with no flipped solution (unresolvable references, a 0°/180°
    /// angle whose mirror is the same direction, or a zero distance with no
    /// side) is refused with `mateflip.unsupported_reference`. Those checks,
    /// and the spherical-face concentric check, run before anything is toggled
    /// and write nothing. A plane/cylinder, plane/cone, plane/sphere or cone/sphere
    /// tangent moves to the opposite side/family once (the steady-state solver
    /// keeps the side it is on); two cylinders (`r1 + r2`/`|r1 - r2|`), two
    /// spheres (centre line kept) or a cylinder-first cone/cylinder pair keep `flipped` as a
    /// steady choice (other side or other tangent plane). An
    /// angle/perpendicular mirror and a distance's opposite side are one-shot
    /// side moves (their mirror has no fixed point, so the solver keeps the stored side).
    /// The toggled `flipped` flag stays in the session mate table (the next
    /// save writes it); every mate is re-solved and the geometry change commits
    /// as one transaction / one undo step. Matching `MATE`/`DELMATE`, the
    /// session mate metadata is not part of the undo record: undo restores the
    /// geometry, not the mate list or its flag.
    pub(crate) fn flip_last_mate(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let total = session.assembly_mates.len();
        let requested = match &command.payload {
            CommandPayload::None => {
                if total == 0 {
                    return Err(CadError::InvalidInput(
                        "mateflip.no_mate: there is no session mate to flip".into(),
                    ));
                }
                None
            }
            CommandPayload::MateFlip(number) => {
                if *number == 0 || *number as usize > total {
                    return Err(CadError::InvalidInput(format!(
                        "mateflip.unknown_mate: MATEFLIP has no mate {number} (the session has {total} mate(s))"
                    )));
                }
                Some(*number)
            }
            _ => {
                return Err(CadError::InvalidInput(
                    "mateflip.invalid_payload: MATEFLIP takes no payload or one mate number".into(),
                ));
            }
        };
        let index = requested.map_or(total - 1, |number| number as usize - 1);
        let last = &session.assembly_mates[index];
        let flippable = matches!(
            (last.kind, last.sub_elements.len()),
            (MateKind::Parallel, _)
                | (MateKind::Coincident, 2)
                | (MateKind::Concentric, 2)
                | (MateKind::Tangent, 2)
                | (MateKind::Angle, _)
                | (MateKind::Perpendicular, _)
                | (MateKind::Distance, _)
        );
        if !flippable {
            return Err(CadError::InvalidInput(format!(
                "mateflip.unsupported_kind: {} has no flip alignment",
                last.kind.token()
            )));
        }
        let last_kind = last.kind;
        let last_components = last.components.clone();
        let last_keys = last.sub_elements.clone();
        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        // Validate a tangent flip before toggling the session flag: the result
        // must be a real flipped solution, otherwise the command writes nothing.
        let tangent_refs = if last_kind == MateKind::Tangent {
            let resolve = |component: Option<&EntityId>,
                           key: Option<&Option<String>>|
             -> Option<crate::assembly::MateRef> {
                let id = *component?;
                let key = key?.as_deref()?;
                document
                    .drawing
                    .entity(id)
                    .and_then(|entity| crate::assembly::resolve_mate_ref(entity, key))
            };
            let (Some(first_ref), Some(second_ref)) = (
                resolve(last_components.first(), last_keys.first()),
                resolve(last_components.get(1), last_keys.get(1)),
            ) else {
                return Err(CadError::InvalidInput(
                    "mateflip.tangent_unsupported: the last tangent mate has no resolvable axis/sphere/plane references"
                        .into(),
                ));
            };
            if crate::assembly::tangent_delta(first_ref, second_ref, true).is_none() {
                return Err(CadError::InvalidInput(
                    "mateflip.tangent_unsupported: a tangent flip needs a cylinder, a cone or a sphere and a plane, a cone and a cylinder, a cone and a sphere, two cones, two cylinders of different radii, or two spheres of different radii (a sphere and a cylinder has no other side)"
                        .into(),
                ));
            }
            Some((first_ref, second_ref, last_components.get(1).copied()))
        } else {
            None
        };
        // An angle/perpendicular mirror and a distance's opposite side are
        // one-shot moves: applying the flag again returns to the old side, so
        // the steady-state solver keeps the side the geometry is on. Validate
        // the real flipped placement before toggling the session flag; a
        // degenerate or unresolvable reference writes nothing.
        let side_flip = match last_kind {
            MateKind::Angle | MateKind::Perpendicular | MateKind::Distance => {
                let second_id = last_components.get(1).copied();
                let delta = last_components.first().copied().zip(second_id).and_then(
                    |(first_id, second_id)| {
                        let first = document.drawing.entity(first_id)?;
                        let second = document.drawing.entity(second_id)?;
                        crate::assembly::flipped_mate_delta(last, first, second)
                    },
                );
                let Some((delta, second_id)) = delta.zip(second_id) else {
                    return Err(CadError::InvalidInput(format!(
                        "mateflip.unsupported_reference: the last {} mate has no flipped solution",
                        last_kind.token()
                    )));
                };
                Some((delta, second_id))
            }
            _ => None,
        };
        // A concentric mate that names a spherical face (a `Center` reference)
        // has no flipped solution: a sphere centre is a point, not a direction,
        // so there is no axis reversal to apply. Validate before toggling the
        // session flag so a refused flip writes nothing.
        if last_kind == MateKind::Concentric {
            let names_center =
                |component: Option<&EntityId>, key: Option<&Option<String>>| -> bool {
                    let Some(id) = component.copied() else {
                        return false;
                    };
                    let Some(key) = key.and_then(|key| key.as_deref()) else {
                        return false;
                    };
                    document
                        .drawing
                        .entity(id)
                        .and_then(|entity| crate::assembly::resolve_mate_ref(entity, key))
                        .is_some_and(|reference| {
                            matches!(reference, crate::assembly::MateRef::Center { .. })
                        })
                };
            if names_center(last_components.first(), last_keys.first())
                || names_center(last_components.get(1), last_keys.get(1))
            {
                return Err(CadError::InvalidInput(
                    "mateflip.unsupported_reference: the last concentric mate has no flipped solution"
                        .into(),
                ));
            }
        }
        let mut relations = session.assembly_mates.clone();
        let last_index = index;
        relations[last_index].flipped = !relations[last_index].flipped;
        let flipped = relations[last_index].flipped;
        let kind = relations[last_index].kind;
        let first_id = relations[last_index]
            .components
            .first()
            .map(|id| id.0)
            .unwrap_or_default();
        let second_id = relations[last_index]
            .components
            .get(1)
            .map(|id| id.0)
            .unwrap_or_default();
        // A plane/cylinder, plane/cone or plane/sphere tangent has no fixed "flipped" side
        // of its own: the opposite-current target the flip uses is one-shot, so
        // apply it here and let the steady-state solver (which keeps the
        // current side for this pair) settle every other mate on the result.
        // Two cylinders, two spheres, cone/cone and cylinder-first cone/cylinder
        // use the flipped flag inside the solver (internal radius difference or other family).
        let original = &*document.drawing;
        let mut working = (*original).clone();
        let mut pre_moved: Vec<EntityId> = Vec::new();
        if let Some((delta, second_component)) = &side_flip {
            let entity = working.entity(*second_component).cloned().ok_or_else(|| {
                CadError::Invariant(format!(
                    "mateflip: component {} vanished",
                    second_component.0
                ))
            })?;
            let after = cad_db::DbEntity {
                geometry: cad_db::transform_geometry(&entity.geometry, delta)?,
                ..entity
            };
            let transaction = crate::app_drawing::next_transaction_id();
            let mut staged = working.begin_drawing_transaction("flip mate side", transaction)?;
            staged.update_entity(after)?;
            staged.commit()?;
            pre_moved.push(*second_component);
        }
        if let Some((first_ref, second_ref, Some(second_component))) = tangent_refs {
            if crate::assembly::tangent_is_plane_cylinder(first_ref, second_ref) {
                let delta = crate::assembly::tangent_delta(first_ref, second_ref, true)
                    .ok_or_else(|| {
                        CadError::InvalidInput(
                            "mateflip.tangent_unsupported: the tangent mate has no flipped solution"
                                .into(),
                        )
                    })?;
                let entity = working.entity(second_component).cloned().ok_or_else(|| {
                    CadError::Invariant(format!(
                        "mateflip: component {} vanished",
                        second_component.0
                    ))
                })?;
                let after = cad_db::DbEntity {
                    geometry: cad_db::transform_geometry(&entity.geometry, &delta)?,
                    ..entity
                };
                let transaction = crate::app_drawing::next_transaction_id();
                let mut staged =
                    working.begin_drawing_transaction("flip tangent side", transaction)?;
                staged.update_entity(after)?;
                staged.commit()?;
                pre_moved.push(second_component);
            }
        }
        let updated = crate::assembly::solved_mate_entities(&working, &relations)?;
        let mut finals: std::collections::HashMap<EntityId, cad_db::DbEntity> = updated
            .into_iter()
            .map(|entity| (entity.id, entity))
            .collect();
        for id in pre_moved {
            if let Some(entity) = working.entity(id) {
                finals.entry(id).or_insert_with(|| entity.clone());
            }
        }
        let mut changed: Vec<cad_db::DbEntity> = finals
            .into_values()
            .filter(|after| {
                original
                    .entity(after.id)
                    .is_some_and(|before| crate::assembly::insert_placement_differs(before, after))
            })
            .collect();
        changed.sort_by_key(|entity| entity.id.0);
        let mut outcome = if changed.is_empty() {
            CommandOutcome::none()
        } else {
            let mut candidate = (*original).clone();
            let transaction = crate::app_drawing::next_transaction_id();
            let mut patches = Vec::with_capacity(changed.len());
            let mut objects = Vec::with_capacity(changed.len());
            {
                let mut staged =
                    candidate.begin_drawing_transaction("flip mate alignment", transaction)?;
                for after in changed {
                    let before = original.entity(after.id).cloned().ok_or_else(|| {
                        CadError::Invariant(format!("mateflip: component {} vanished", after.id.0))
                    })?;
                    staged.update_entity(after.clone())?;
                    patches.push(drawing_patch(after.id, Some(before), Some(after.clone())));
                    objects.push(ObjectId(after.id.0));
                }
                let change_set = staged.commit()?;
                self.publish_candidate(
                    command.document,
                    candidate,
                    DrawingUndoRecord::entity_only(transaction, "flip mate alignment", patches),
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
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: "mateflip.applied".into(),
            message: match requested {
                Some(number) => format!(
                    "MATEFLIP set mate {number} of {total} ({} between components {} and {}) to flipped={} ({} session mate(s))",
                    kind.token(), first_id, second_id, flipped, session.assembly_mates.len()
                ),
                None => format!(
                    "MATEFLIP set the last mate ({} between components {} and {}) to flipped={} ({} session mate(s))",
                    kind.token(), first_id, second_id, flipped, session.assembly_mates.len()
                ),
            },
        });
        Ok(outcome)
    }

    /// `DELMATE`: drop every mate that names a selected component.
    ///
    /// Session metadata only: placements are not moved back, no revision or
    /// history entry is written, and the next save persists the shorter table.
    pub(crate) fn delete_mates(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(CadError::InvalidInput(
                "assembly.mate.delete_takes_no_argument: DELMATE uses the current selection".into(),
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "assembly.mate.selection_required: DELMATE needs selected components".into(),
            ));
        }
        let targets: Vec<EntityId> = refs.iter().map(|reference| reference.entity).collect();
        let before = session.assembly_mates.len();
        session.assembly_mates.retain(|mate| {
            !mate
                .components
                .iter()
                .any(|component| targets.contains(component))
        });
        let removed = before - session.assembly_mates.len();
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "assembly.mate.deleted".into(),
                message: format!(
                    "DELMATE removed {removed} mate(s); {} remain, saved with the document",
                    session.assembly_mates.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
