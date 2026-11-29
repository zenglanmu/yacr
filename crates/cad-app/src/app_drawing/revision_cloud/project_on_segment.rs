#![allow(unused_imports, unused_macros)]
use super::*;

/// Project `point` onto segment `a`–`b`, returning the projected point and its
/// distance from the input.
pub(crate) fn project_on_segment(a: Point3, b: Point3, point: Point3) -> (Point3, f64) {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let length_sq = dx * dx + dy * dy;
    let t = if length_sq > 0.0 {
        (((point.x - a.x) * dx + (point.y - a.y) * dy) / length_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let projected = Point3 {
        x: a.x + dx * t,
        y: a.y + dy * t,
        z: a.z + (b.z - a.z) * t,
    };
    (
        projected,
        (projected.x - point.x)
            .hypot(projected.y - point.y)
            .hypot(projected.z - point.z),
    )
}
/// Insert every `add` point into the path at its nearest segment.
pub(crate) fn insert_add_points(path: &mut Vec<Point3>, add_points: &[Point3]) {
    for add in add_points {
        if path.len() < 2 {
            path.push(*add);
            continue;
        }
        let segments = path.len();
        let mut best = (0usize, f64::INFINITY, *add);
        for index in 0..segments {
            let (projected, distance) =
                project_on_segment(path[index], path[(index + 1) % segments], *add);
            if distance < best.1 {
                best = (index, distance, projected);
            }
        }
        path.insert(best.0 + 1, best.2);
    }
    dedup_consecutive(path);
}
/// Open a closed cloud by omitting the segment whose chord midpoint is nearest
/// `erase_side`.
pub(crate) fn erase_nearest_segment(
    points: &[Point3],
    bulges: &[f64],
    erase_side: Point3,
) -> CadResult<SemanticGeometry> {
    let count = points.len();
    if count < 4 {
        return Err(invalid(
            "degenerate",
            "Modify needs at least four cloud vertices to erase one segment",
        ));
    }
    let mut best = (0usize, f64::INFINITY);
    for index in 0..count {
        let a = points[index];
        let b = points[(index + 1) % count];
        let mid = Point3 {
            x: (a.x + b.x) * 0.5,
            y: (a.y + b.y) * 0.5,
            z: (a.z + b.z) * 0.5,
        };
        let distance = (mid.x - erase_side.x)
            .hypot(mid.y - erase_side.y)
            .hypot(mid.z - erase_side.z);
        if distance < best.1 {
            best = (index, distance);
        }
    }
    let erased = best.0;
    let mut out_points = Vec::with_capacity(count);
    let mut out_bulges = Vec::with_capacity(count - 1);
    for step in 0..count {
        out_points.push(points[(erased + 1 + step) % count]);
        if step + 1 < count {
            out_bulges.push(bulges[(erased + 1 + step) % count]);
        }
    }
    // One bulge per vertex is the storage convention; the final entry is
    // unused for an open polyline (there is no closing segment).
    out_bulges.push(0.0);
    Ok(SemanticGeometry::Polyline {
        points: out_points,
        bulges: out_bulges,
        closed: false,
        width: 0.0,
    })
}
/// Replace one entity's geometry in one transaction / one undo step.
pub(crate) fn commit_updated_cloud(
    app: &mut Application,
    document_id: DocumentId,
    entity: DbEntity,
    geometry: SemanticGeometry,
    label: &str,
    message: String,
) -> CadResult<CommandOutcome> {
    let document = app
        .workspace
        .documents
        .get_mut(&document_id)
        .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
    let mut candidate = document.drawing.as_ref().clone();
    let entity_id = entity.id;
    let mut after = entity.clone();
    after.geometry = geometry;
    let transaction = next_transaction_id();
    let change_set = {
        let mut staged = candidate.begin_drawing_transaction(label, transaction)?;
        staged.update_entity(after)?;
        staged.commit()?
    };
    let stored = candidate
        .entity(entity_id)
        .cloned()
        .ok_or_else(|| CadError::Invariant(format!("{label}: the entity vanished after commit")))?;
    app.publish_candidate(
        document_id,
        candidate,
        DrawingUndoRecord {
            transaction: change_set.transaction,
            label: label.to_string(),
            patches: vec![drawing_patch(entity_id, Some(entity), Some(stored))],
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
        objects: vec![ObjectId(entity_id.0)],
        changes: Some(Arc::new(change_set)),
        diagnostics: vec![Diagnostic {
            object: Some(ObjectId(entity_id.0)),
            code: format!("{label}.applied"),
            message,
        }],
        measurement: None,
        point_report: None,
    })
}
