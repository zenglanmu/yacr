#![allow(unused_imports, unused_macros)]
use super::*;

/// The opening face named by a selected sub-element, if any.
///
/// A face click arrives as a `sub_element` ref. The display mesh records which
/// source face every triangle came from, so the selected face's centroid is
/// compared with the box centre: the axis with the largest normalised offset is
/// the face, and its sign is the side. Winding is deliberately not used — the
/// centroid is independent of triangle orientation. Multiple selected faces are
/// refused rather than guessing one.
pub(crate) fn opening_face(
    refs: &[SelectionRef],
    entity: &DbEntity,
) -> CadResult<Option<FaceAxis>> {
    let mut selected: Vec<cad_domain::SubElementId> = Vec::new();
    for reference in refs {
        if reference.entity != entity.id {
            continue;
        }
        if let Some(sub) = reference.sub_element.clone() {
            if !selected.contains(&sub) {
                selected.push(sub);
            }
        }
    }
    let Some(face) = selected.first().cloned() else {
        return Ok(None);
    };
    if selected.len() > 1 {
        return Err(invalid(
            "shell.opening_multiple",
            format!(
                "SHELL removes one face at a time; {} faces are selected",
                selected.len()
            ),
        ));
    }
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return Err(invalid(
            "shell.opening_face_unknown",
            "the selected sub-element does not belong to a body",
        ));
    };
    let mesh = &body.display.mesh;
    let mut count = 0usize;
    let mut sum = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    for (index, triangle) in mesh.triangles.iter().enumerate() {
        if mesh
            .face_sources
            .get(index)
            .and_then(|source| source.as_ref())
            != Some(&face)
        {
            continue;
        }
        let a = mesh.vertices[triangle[0] as usize];
        let b = mesh.vertices[triangle[1] as usize];
        let c = mesh.vertices[triangle[2] as usize];
        sum.x += (a.x + b.x + c.x) / 3.0;
        sum.y += (a.y + b.y + c.y) / 3.0;
        sum.z += (a.z + b.z + c.z) / 3.0;
        count += 1;
    }
    if count == 0 {
        return Err(invalid(
            "shell.opening_face_unknown",
            "the selected sub-element has no display triangles for a face",
        ));
    }
    let centroid = Point3 {
        x: sum.x / count as f64,
        y: sum.y / count as f64,
        z: sum.z / count as f64,
    };
    let extents = axis_aligned_box(
        body.exact_brep()
            .ok_or_else(|| invalid("shell.not_exact", "the selected body has no exact B-rep"))?,
    )
    .ok_or_else(|| {
        invalid(
            "shell.requires_axis_aligned_box",
            "SHELL currently supports one axis-aligned exact box",
        )
    })?;
    let centre = Point3 {
        x: (extents.min.x + extents.max.x) * 0.5,
        y: (extents.min.y + extents.max.y) * 0.5,
        z: (extents.min.z + extents.max.z) * 0.5,
    };
    let half = [
        (extents.max.x - extents.min.x) * 0.5,
        (extents.max.y - extents.min.y) * 0.5,
        (extents.max.z - extents.min.z) * 0.5,
    ];
    let offsets = [
        centroid.x - centre.x,
        centroid.y - centre.y,
        centroid.z - centre.z,
    ];
    let axis = (0..3)
        .max_by(|a, b| {
            (offsets[*a].abs() / half[*a])
                .partial_cmp(&(offsets[*b].abs() / half[*b]))
                .expect("finite box extents")
        })
        .expect("three axes");
    if offsets[axis].abs() / half[axis] < 0.5 {
        return Err(invalid(
            "shell.opening_face_unknown",
            "the selected face is not one of the box's boundary faces",
        ));
    }
    Ok(Some(FaceAxis {
        axis,
        positive: offsets[axis] >= 0.0,
    }))
}
/// Build the cavity box for one opening face.
pub(crate) fn cavity_box(
    extents: BoxExtents,
    wall: f64,
    opening: FaceAxis,
) -> CadResult<PrimitiveSpec> {
    let mut low = [
        extents.min.x + wall,
        extents.min.y + wall,
        extents.min.z + wall,
    ];
    let mut high = [
        extents.max.x - wall,
        extents.max.y - wall,
        extents.max.z - wall,
    ];
    let axis = opening.axis;
    let extent = if axis == 0 {
        extents.max.x - extents.min.x
    } else if axis == 1 {
        extents.max.y - extents.min.y
    } else {
        extents.max.z - extents.min.z
    };
    if extent <= 2.0 * wall {
        return Err(invalid(
            "shell.wall_too_large",
            format!("a {wall} wall does not fit an extent of {extent}"),
        ));
    }
    if opening.positive {
        high[axis] = extents.max_component(axis) + wall;
    } else {
        low[axis] = extents.min_component(axis) - wall;
    }
    Ok(PrimitiveSpec::Box {
        origin: Point3 {
            x: low[0],
            y: low[1],
            z: low[2],
        },
        length: high[0] - low[0],
        width: high[1] - low[1],
        height: high[2] - low[2],
    })
}
pub(crate) fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
/// Rebuild one shell operation over an in-memory exact body.
///
/// This is the kernel half of `feature_rebuild`: it reuses exactly the same
/// box/cavity/subtract sequence as [`Application::shell_selected_box`], with the
/// opening face recorded on the history row (the default `+Z` top face for a
/// row/archive that carries no `opening`). A non-box body is refused by name
/// instead of approximated.
pub(crate) fn rebuild_shell_brep(
    modeler: &dyn cad_kernel_adapter::SolidModeler,
    stamp: TaskStamp,
    brep: &BrepData,
    wall: f64,
    opening: FaceAxis,
) -> CadResult<BrepData> {
    if !(wall.is_finite() && wall > 0.0) {
        return Err(invalid(
            "shell.wall_invalid",
            format!("the shell wall {wall} is not a positive finite length"),
        ));
    }
    let extents = axis_aligned_box(brep).ok_or_else(|| {
        invalid(
            "shell.requires_axis_aligned_box",
            "SHELL rebuild supports one axis-aligned exact box (six planar faces)",
        )
    })?;
    let cutter = cavity_box(extents, wall, opening)?;
    let primitive = execute_solid(
        modeler,
        &SolidRequest {
            stamp: stamp.clone(),
            operation: SolidOperation::Primitive { spec: cutter },
        },
        &|| false,
    )?;
    let cutter_brep = match primitive.outcome {
        SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
        SolidOutcome::Unsupported { reason } => {
            return Err(CadError::Unsupported(format!(
                "{}: {}",
                reason.code, reason.detail
            )))
        }
        SolidOutcome::Failed { diagnostics } => {
            return Err(CadError::Unsupported(format!(
                "solid.kernel_failed: {}",
                crate::app_drawing::solids::kernel_failure_message(&diagnostics)
            )))
        }
        SolidOutcome::Success(SolidProduct::Mass(_)) => {
            return Err(CadError::Invariant(
                "shell.unexpected_mass: the modeler answered a cavity with mass properties".into(),
            ))
        }
    };
    let boolean = execute_solid(
        modeler,
        &SolidRequest {
            stamp,
            operation: SolidOperation::Boolean {
                op: BooleanOp::Subtract,
                left: brep,
                right: &cutter_brep,
            },
        },
        &|| false,
    )?;
    match boolean.outcome {
        SolidOutcome::Success(SolidProduct::Body { brep, .. }) => Ok(brep),
        SolidOutcome::Unsupported { reason } => Err(CadError::Unsupported(format!(
            "{}: {}",
            reason.code, reason.detail
        ))),
        SolidOutcome::Failed { diagnostics } => Err(CadError::Unsupported(format!(
            "solid.kernel_failed: {}",
            crate::app_drawing::solids::kernel_failure_message(&diagnostics)
        ))),
        SolidOutcome::Success(SolidProduct::Mass(_)) => Err(CadError::Invariant(
            "shell.unexpected_mass: the modeler answered the subtract with mass properties".into(),
        )),
    }
}
