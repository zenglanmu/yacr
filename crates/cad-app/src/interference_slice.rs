// `SLICE`: cut one exact closed solid with a three-point plane into its two
// exact halves.
//
// The cutting plane is built from three captured/payload points (non-collinear
// and finite). Each half is obtained with the kernel's own operations — a large
// box covering one half-space is built in a local frame whose +Z is the plane
// normal, mapped into the world with a similarity transform, and intersected
// with the source B-rep. No approximation, mesh cap or synthetic geometry is
// invented.
//
// A plane that does not split the solid (no intersection, tangency, or a
// contact-only result with zero-volume halves) is refused by name before any
// drawing write. Both halves replace the source row in **one** transaction /
// one undo step; each new `AcDb3dSolid` keeps the source layer, space and
// display attributes (colour, linetype, lineweight, transparency).
use cad_db::DbObject;
use cad_domain::{EntityId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, Transform3};
use cad_history::{drawing_patch_deleted, DrawingPatch, DrawingUndoRecord};
use cad_kernel_adapter::{
    execute_solid, BooleanOp, PrimitiveSpec, SolidOperation, SolidOutcome, SolidProduct,
    SolidRequest,
};

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

fn normalized(v: Point3) -> Option<Point3> {
    let length = v.x.hypot(v.y).hypot(v.z);
    (length.is_finite() && length > 1e-12).then(|| Point3 {
        x: v.x / length,
        y: v.y / length,
        z: v.z / length,
    })
}

/// Run one kernel request and return the product body, mapping every answer to
/// a command refusal (the kernel's own `Unsupported` reason passes through).
fn kernel_body(
    response: cad_domain::CadResult<cad_kernel_adapter::SolidResult>,
) -> CadResult<cad_domain::BrepData> {
    let result = response?;
    match result.outcome {
        SolidOutcome::Success(SolidProduct::Body { brep, .. }) => Ok(brep),
        SolidOutcome::Success(SolidProduct::Mass(_)) => Err(CadError::Invariant(
            "slice.unexpected_mass: the modeler answered a body operation with mass \
             properties"
                .into(),
        )),
        SolidOutcome::Unsupported { reason } => Err(CadError::Unsupported(format!(
            "{}: {}",
            reason.code, reason.detail
        ))),
        SolidOutcome::Failed { diagnostics } => {
            let code = diagnostics
                .first()
                .map(|diagnostic| diagnostic.code.as_str())
                .unwrap_or("solid.kernel_failed");
            let detail = crate::app_drawing::solids::kernel_failure_message(&diagnostics);
            Err(CadError::Unsupported(format!(
                "slice.kernel_failed: {code}: {detail}"
            )))
        }
    }
}

/// The volume of one exact body, or a refusal when the kernel cannot measure it.
fn kernel_volume(
    modeler: &dyn cad_kernel_adapter::SolidModeler,
    stamp: &TaskStamp,
    brep: &cad_domain::BrepData,
) -> CadResult<(f64, Point3)> {
    let mass = execute_solid(
        modeler,
        &SolidRequest {
            stamp: stamp.clone(),
            operation: SolidOperation::MassProperties {
                brep,
                density: INTERSECTION_DENSITY,
            },
        },
        &|| false,
    )?;
    match mass.outcome {
        SolidOutcome::Success(SolidProduct::Mass(mass)) => Ok((mass.volume, mass.centroid)),
        SolidOutcome::Success(SolidProduct::Body { .. }) => Err(CadError::Invariant(
            "slice.mass_unexpected: the modeler answered mass properties with a body".into(),
        )),
        SolidOutcome::Unsupported { reason } => Err(CadError::Unsupported(format!(
            "{}: {}",
            reason.code, reason.detail
        ))),
        SolidOutcome::Failed { diagnostics } => Err(CadError::Unsupported(format!(
            "slice.mass_failed: {}",
            crate::app_drawing::solids::kernel_failure_message(&diagnostics)
        ))),
    }
}

impl Application {
    /// `SLICE`: split the one selected exact closed solid by the payload's three
    /// plane points, replace it with both halves in one transaction/undo.
    pub(crate) fn slice_selected_solid(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let points = match &command.payload {
            CommandPayload::Points(points) => {
                if points.len() != 3 {
                    return Err(invalid(
                        "slice.plane",
                        format!(
                            "SLICE needs exactly three plane points, got {}",
                            points.len()
                        ),
                    ));
                }
                [points[0], points[1], points[2]]
            }
            _ => {
                return Err(invalid(
                    "slice.requires_plane",
                    "SLICE needs a three-point plane payload; start the SLICE capture \
                     (three picks) or send Points([p1, p2, p3])",
                ))
            }
        };
        for point in points {
            if !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() {
                return Err(invalid(
                    "slice.plane_degenerate",
                    "the cutting-plane points must be finite",
                ));
            }
        }
        let normal = normalized(cross(sub(points[1], points[0]), sub(points[2], points[0])))
            .ok_or_else(|| {
                invalid(
                    "slice.plane_degenerate",
                    "the three plane points are collinear or coincident; they do not define a \
                     unique plane",
                )
            })?;

        let references = session.selection.refs().to_vec();
        if references.len() != 1 {
            return Err(invalid(
                "slice.selection",
                format!(
                    "SLICE needs exactly one selected exact closed solid, got {}",
                    references.len()
                ),
            ));
        }
        let reference = &references[0];
        if reference.document != command.document {
            return Err(invalid(
                "slice.foreign_document",
                "the selected solid belongs to another document",
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(invalid(
                "slice.not_addressable",
                "SLICE reads a whole body row, never a block member or face/edge",
            ));
        }
        let drawing = self.drawing(command.document)?.clone();
        let entity = drawing.entity(reference.entity).ok_or_else(|| {
            invalid(
                "slice.missing",
                format!("entity {} does not exist any more", reference.entity.0),
            )
        })?;
        let source_id = entity.id;
        let SemanticGeometry::Body3d(body) = &entity.geometry else {
            return Err(invalid(
                "slice.not_body",
                format!("entity {} is not a 3D body", entity.id.0),
            ));
        };
        if body.kind != BodyKind::Solid {
            return Err(invalid(
                "slice.not_closed",
                format!(
                    "entity {} is {:?}, not a closed solid",
                    entity.id.0, body.kind
                ),
            ));
        }
        let source_brep = body.exact_brep().ok_or_else(|| {
            invalid(
                "slice.no_exact",
                format!("body {} has no exact closed B-Rep", entity.id.0),
            )
        })?;
        if source_brep.is_empty() {
            return Err(invalid(
                "slice.no_exact",
                format!("body {} has an empty exact B-Rep", entity.id.0),
            ));
        }
        let (min, max) = entity_bounds(entity).ok_or_else(|| {
            invalid(
                "slice.no_bounds",
                format!("body {} has no finite display box", entity.id.0),
            )
        })?;
        // Cover the whole body (and then some) with each half-space box. The
        // box extends from the plane to L on its side and +-L across the plane;
        // 2 * the farthest AABB corner from the plane point is a safe bound.
        let mut radius = 0.0f64;
        for corner in [min, max] {
            let distance = (corner.x - points[0].x)
                .hypot(corner.y - points[0].y)
                .hypot(corner.z - points[0].z);
            radius = radius.max(distance);
        }
        if !radius.is_finite() || radius <= 0.0 {
            return Err(invalid(
                "slice.no_bounds",
                "the selected body has a degenerate extent; no cutting box can cover it",
            ));
        }
        let extent = radius * 2.0 + 1.0;

        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "slice.kernel_busy: a solid boolean is running; wait for it to settle before \
                 slicing a solid"
                    .into(),
            ));
        }
        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        };
        let rotation = crate::assembly::rotation_between(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            normal,
        )
        .ok_or_else(|| {
            invalid(
                "slice.plane_degenerate",
                "the cutting-plane normal cannot be mapped from the box frame",
            )
        })?;
        let transform = Transform3::translation(points[0]).matrix_mul(&rotation);
        let stamp = TaskStamp::new(command.document, session.generation);

        // Build one half's body: local box -> world transform -> exact intersect.
        let half = |origin_z: f64| -> CadResult<(cad_domain::BrepData, f64, Point3)> {
            let local_box = kernel_body(execute_solid(
                modeler.as_ref(),
                &SolidRequest {
                    stamp: stamp.clone(),
                    operation: SolidOperation::Primitive {
                        spec: PrimitiveSpec::Box {
                            origin: Point3 {
                                x: -extent,
                                y: -extent,
                                z: origin_z,
                            },
                            length: extent * 2.0,
                            width: extent * 2.0,
                            height: extent,
                        },
                    },
                },
                &|| false,
            ))?;
            let world_box = kernel_body(execute_solid(
                modeler.as_ref(),
                &SolidRequest {
                    stamp: stamp.clone(),
                    operation: SolidOperation::Transform {
                        brep: &local_box,
                        transform: &transform,
                    },
                },
                &|| false,
            ))?;
            let intersected = execute_solid(
                modeler.as_ref(),
                &SolidRequest {
                    stamp: stamp.clone(),
                    operation: SolidOperation::Boolean {
                        op: BooleanOp::Intersect,
                        left: source_brep,
                        right: &world_box,
                    },
                },
                &|| false,
            )?;
            let brep = match intersected.outcome {
                SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
                SolidOutcome::Success(SolidProduct::Mass(_)) => {
                    return Err(CadError::Invariant(
                        "slice.unexpected_mass: the modeler answered an intersection with mass \
                         properties"
                            .into(),
                    ))
                }
                SolidOutcome::Unsupported { reason } => {
                    return Err(CadError::Unsupported(format!(
                        "{}: {}",
                        reason.code, reason.detail
                    )))
                }
                SolidOutcome::Failed { diagnostics } => {
                    // An empty intersection means this half of the plane does
                    // not cut any positive volume: reported below as "the plane
                    // does not split the solid", never as a zero-volume body.
                    let empty = diagnostics
                        .first()
                        .is_some_and(|diagnostic| diagnostic.code == KERNEL_EMPTY_RESULT);
                    if empty {
                        return Err(CadError::Unsupported(
                            "slice.plane_no_intersection: the cutting plane does not split the \
                             solid into two positive-volume halves (one side has no intersection)"
                                .into(),
                        ));
                    }
                    return Err(CadError::Unsupported(format!(
                        "slice.kernel_failed: {}",
                        crate::app_drawing::solids::kernel_failure_message(&diagnostics)
                    )));
                }
            };
            let (volume, centroid) = kernel_volume(modeler.as_ref(), &stamp, &brep)?;
            if !volume.is_finite() || volume <= VOLUME_TOLERANCE {
                return Err(CadError::Unsupported(
                    "slice.plane_no_intersection: the cutting plane does not split the solid \
                     into two positive-volume halves (one side encloses zero volume)"
                        .into(),
                ));
            }
            Ok((brep, volume, centroid))
        };
        let positive = half(0.0)?;
        let negative = half(-extent)?;
        drop(half);
        let halves = [positive, negative];

        // Convert both bodies and validate the shell shape before the transaction.
        let mut bodies = Vec::with_capacity(2);
        for (brep, volume, centroid) in halves {
            crate::app_drawing::solids::validate_boolean_result(&brep)?;
            let body =
                crate::app_drawing::solids::solid_body(brep, self.solid_tessellator.as_deref())?;
            bodies.push((body, volume, centroid));
        }

        let document_id = command.document;
        let mut candidate = drawing;
        let before = candidate.entity(source_id).cloned().ok_or_else(|| {
            invalid(
                "slice.missing",
                format!("entity {} vanished before the commit", source_id.0),
            )
        })?;
        let before_state = candidate.entity_display_state(source_id);
        let base_order = candidate
            .entities()
            .filter(|item| item.space == SpaceId::Model)
            .map(|item| item.draw_order)
            .max()
            .map(|order| order.saturating_add(1))
            .unwrap_or(0);
        // Build both new rows before the transaction borrows the candidate.
        let mut staged_rows: Vec<(DbEntity, EntityId, f64, Point3)> = Vec::with_capacity(2);
        let mut new_rows: Vec<(EntityId, f64, Point3)> = Vec::new();
        for (index, (body, volume, centroid)) in bodies.into_iter().enumerate() {
            let new_id = candidate.allocate_entity_id();
            let mut item = before.clone();
            item.object.id = ObjectId(new_id.0);
            item.object.type_key = crate::app_drawing::solids::SOLID_TYPE_KEY.to_string();
            item.object.revision = Revision(0);
            item.object.source_handle = None;
            item.id = new_id;
            item.geometry = SemanticGeometry::Body3d(Box::new(body));
            item.draw_order = base_order + index as i64;
            staged_rows.push((item, new_id, volume, centroid));
            new_rows.push((new_id, volume, centroid));
        }
        let transaction = crate::app_drawing::next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("slice solid", transaction)?;
            for (item, new_id, _, _) in &staged_rows {
                staged.insert_entity(item.clone())?;
                staged.update_entity_display_state(*new_id, &before_state)?;
            }
            staged.delete_entity(source_id)?;
            staged.commit()?
        };

        let mut patches: Vec<DrawingPatch> = vec![drawing_patch_deleted(
            source_id,
            before.clone(),
            before_state.clone(),
        )];
        let mut objects = Vec::with_capacity(2);
        let mut diagnostics: Vec<Diagnostic> = Vec::new();
        for (id, volume, centroid) in &new_rows {
            let stored = candidate.entity(*id).cloned().ok_or_else(|| {
                CadError::Invariant(format!("SLICE: entity {} vanished after commit", id.0))
            })?;
            let state = candidate.entity_display_state(*id);
            patches.push(DrawingPatch {
                id: *id,
                before: None,
                after: Some(stored),
                before_state: None,
                after_state: Some(state),
            });
            objects.push(ObjectId(id.0));
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "slice.applied".into(),
                message: format!(
                    "SLICE: created half {} (entity {}) volume={:.6} centroid={}; source entity \
                     {} was replaced",
                    objects.len(),
                    id.0,
                    volume,
                    crate::app_massprop::format_point(*centroid),
                    source_id.0
                ),
            });
        }
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "slice solid".into(),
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
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
