//! The BIM plan cut: clip above a horizontal plane and append its contour.
//!
//! This is the first slice of the floor-plan view (ADR-0118). It is **view
//! state**, not drawing data: the caller passes the active viewport's cut
//! elevation, the batch above the plane is removed by [`cad_scene::clip_delta`],
//! the cut contour is appended as one neutral-grey line batch so
//! the plan shows the wall/slab cut instead of a shaded top face.
//!
//! The contour comes from the **display tessellation already assembled for this
//! frame**; there is no second kernel evaluation and no document write. It is
//! therefore exact for the stored display mesh, not for a B-rep, and the
//! smooth-surface boundary is as accurate as the tessellator (the same honest
//! boundary `MAKE2D` declares). The line batch is display-only and cannot be
//! picked (entity id `0`).
use super::*;

use cad_db::{BimElement, BimValue};

/// The highest cut elevation a plan view may set, in world units.
///
/// A finite value is still required at the command; this bound keeps the clip
/// plane well inside the f64/f32 scene range.
pub const MAX_PLAN_CUT: f64 = 1.0e9;

/// The clip plane for a horizontal plan cut, or `None` for a non-finite value.
pub(crate) fn plan_cut_clip(cut: f64) -> Option<ClipPlane> {
    if !cut.is_finite() || cut.abs() > MAX_PLAN_CUT {
        return None;
    }
    ClipPlane::new(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: cut,
        },
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    )
}

/// Collect the triangle/plane intersections from one entity's unclipped delta.
///
/// The accumulation is caller-owned because the per-entity delta is clipped and
/// moved into the combined scene immediately after this call.
pub(crate) fn collect_cut_segments(delta: &SceneDelta, cut: f64, out: &mut Vec<(Point3, Point3)>) {
    let Some(axes) = crate::app_make2d::geom::ViewAxes::from_direction("TOP") else {
        return;
    };
    let cut_depth = axes.cut_depth(cut);
    for batch in &delta.added {
        if batch.topology != RenderTopology::Mesh || batch.indices.is_empty() {
            continue;
        }
        // Skip a batch entirely above/below the plane without building its
        // triangles; large models have many such batches.
        let mut min_z = f64::INFINITY;
        let mut max_z = f64::NEG_INFINITY;
        for vertex in &batch.vertices {
            let z = batch.local_origin.z + f64::from(vertex[2]);
            if z.is_finite() {
                min_z = min_z.min(z);
                max_z = max_z.max(z);
            }
        }
        if !(min_z.is_finite() && max_z.is_finite()) || max_z < cut - 1.0e-9 || min_z > cut + 1.0e-9
        {
            continue;
        }
        let point = |index: u32| -> Option<Point3> {
            let vertex = batch.vertices.get(index as usize)?;
            let point = Point3 {
                x: batch.local_origin.x + f64::from(vertex[0]),
                y: batch.local_origin.y + f64::from(vertex[1]),
                z: batch.local_origin.z + f64::from(vertex[2]),
            };
            (point.x.is_finite() && point.y.is_finite() && point.z.is_finite()).then_some(point)
        };
        let mut triangles = Vec::with_capacity(batch.indices.len());
        for triangle in &batch.indices {
            let (Some(a), Some(b), Some(c)) =
                (point(triangle[0]), point(triangle[1]), point(triangle[2]))
            else {
                continue;
            };
            triangles.push([a, b, c]);
        }
        out.extend(crate::app_make2d::geom::section_segments(
            &triangles, &axes, cut_depth, 1.0e-9,
        ));
    }
}

/// Append the collected cut contour to `delta` as neutral-grey line batches.
///
/// Batches are chunked so a large model cannot create one oversized vertex
/// buffer; the cut is display geometry, so the sources are entity `0`.
pub(crate) fn append_cut_batches(
    delta: &mut SceneDelta,
    segments: &[(Point3, Point3)],
    stamp: &TaskStamp,
) {
    const MAX_SEGMENTS_PER_BATCH: usize = 16_384;
    for chunk in segments.chunks(MAX_SEGMENTS_PER_BATCH) {
        let Some(origin) = chunk.first().map(|(start, _)| *start) else {
            continue;
        };
        let mut vertices = Vec::with_capacity(chunk.len() * 2);
        for (start, end) in chunk {
            for point in [start, end] {
                vertices.push([
                    (point.x - origin.x) as f32,
                    (point.y - origin.y) as f32,
                    (point.z - origin.z) as f32,
                ]);
            }
        }
        delta.added.push(RenderBatch {
            local_origin: origin,
            topology: RenderTopology::Lines,
            vertices,
            normals: Vec::new(),
            colors: Vec::new(),
            uvs: Vec::new(),
            texture: None,
            pbr: None,
            indices: Vec::new(),
            edges: Vec::new(),
            conics: Vec::new(),
            mirrored: false,
            alpha: 1.0,
            color: [0.5, 0.5, 0.5],
            color_unresolved: false,
            lineweight: 0.0,
            lineweight_unresolved: false,
            linetype: LinetypePattern::continuous(),
            linetype_unresolved: false,
            sources: vec![SelectionRef {
                document: stamp.document,
                // Cut lines are not pick targets; 0 is never an allocated id.
                entity: EntityId(0),
                instance: InstancePath::default(),
                sub_element: None,
            }],
            // Above the model, below selection highlight (900_000). A later
            // overlay (guides/highlight) still wins.
            draw_order: 899_000,
            text_glyph: false,
        });
    }
}

/// A derived plan symbol for one **native** door/window, or `None`.
///
/// Revit draws a door/window plan symbol from the family's cut appearance; this
/// build has no family system, so native `DOOR`/`WINDOW` elements (the ones the
/// commands create) get one declared symbol derived from their `Opening Data` and
/// the host wall's stored baseline:
///
/// * the opening jambs across the wall thickness;
/// * a door leaf at 90° with a quarter-circle swing arc;
/// * a window as two lines across the opening.
///
/// The symbol is derived display geometry, not a document entity. Imported RVT
/// doors/windows carry no such native psets and are skipped (the contract is
/// explicit: they only get the geometric cut contour).
pub(crate) fn plan_symbol_batch(
    database: &DrawingDatabase,
    entity: &cad_db::DbEntity,
    cut: f64,
    stamp: &TaskStamp,
) -> Option<RenderBatch> {
    if entity.space != cad_domain::SpaceId::Model {
        return None;
    }
    let element = database.bim_elements().get(&entity.id)?;
    if element.source.connector != "native" {
        return None;
    }
    let category = element.category.as_deref()?;
    if !matches!(category, "door" | "window") {
        return None;
    }
    let width = number(element, "Opening Data", "Width")?;
    let height = number(element, "Opening Data", "Height")?;
    let sill = number(element, "Opening Data", "Sill")?;
    let offset = number(element, "Opening Data", "Offset")?;
    let host_id = element
        .pset_value("Opening Data", "HostId")
        .and_then(|value| match value {
            BimValue::Text(text) => text.parse::<u128>().ok(),
            _ => None,
        })?;
    let wall = database
        .bim_elements()
        .get(&cad_domain::EntityId(host_id))?;
    let start_x = number(wall, "Identity Data", "StartX")?;
    let start_y = number(wall, "Identity Data", "StartY")?;
    let end_x = number(wall, "Identity Data", "EndX")?;
    let end_y = number(wall, "Identity Data", "EndY")?;
    let thickness = number(wall, "Dimensions", "Thickness")?;
    let base = number(wall, "Dimensions", "BaseOffset").unwrap_or(0.0);
    if !(width.is_finite() && height.is_finite() && sill.is_finite() && offset.is_finite())
        || width <= 0.0
        || height <= 0.0
        || thickness <= 0.0
    {
        return None;
    }
    if cut < base + sill || cut > base + sill + height {
        return None;
    }
    let dx = end_x - start_x;
    let dy = end_y - start_y;
    let length = dx.hypot(dy);
    if !length.is_finite() || length <= 1e-9 || offset < 0.0 || offset > length {
        return None;
    }
    let d = Point3 {
        x: dx / length,
        y: dy / length,
        z: 0.0,
    };
    let n = Point3 {
        x: -d.y,
        y: d.x,
        z: 0.0,
    };
    let at = |along: f64, across: f64| Point3 {
        x: start_x + d.x * along + n.x * across,
        y: start_y + d.y * along + n.y * across,
        z: cut,
    };
    let half = width * 0.5;
    let left = at(offset - half, 0.0);
    let right = at(offset + half, 0.0);
    let mut vertices: Vec<[f32; 3]> = Vec::new();
    let mut segments: Vec<(Point3, Point3)> = Vec::new();
    let jamb = thickness * 0.5;
    for along in [offset - half, offset + half] {
        segments.push((at(along, -jamb), at(along, jamb)));
    }
    if category == "door" {
        let hinge = left;
        let closed = right;
        let open = at(offset - half, width);
        segments.push((hinge, open));
        // Eight chords approximate the quarter swing; this is a symbol, not the
        // family's exact arc geometry.
        let mut previous = closed;
        for step in 1..=8 {
            let angle = std::f64::consts::FRAC_PI_2 * f64::from(step) / 8.0;
            let point = Point3 {
                x: hinge.x + (d.x * angle.cos() + n.x * angle.sin()) * width,
                y: hinge.y + (d.y * angle.cos() + n.y * angle.sin()) * width,
                z: cut,
            };
            segments.push((previous, point));
            previous = point;
        }
    } else {
        for across in [-thickness / 6.0, thickness / 6.0] {
            segments.push((at(offset - half, across), at(offset + half, across)));
        }
    }
    let origin = segments.first()?.0;
    for (start, end) in &segments {
        for point in [start, end] {
            vertices.push([
                (point.x - origin.x) as f32,
                (point.y - origin.y) as f32,
                (point.z - origin.z) as f32,
            ]);
        }
    }
    Some(RenderBatch {
        local_origin: origin,
        topology: RenderTopology::Lines,
        vertices,
        normals: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
        indices: Vec::new(),
        edges: Vec::new(),
        conics: Vec::new(),
        mirrored: false,
        alpha: 1.0,
        color: [0.2, 0.4, 0.75],
        color_unresolved: false,
        lineweight: 0.0,
        lineweight_unresolved: false,
        linetype: LinetypePattern::continuous(),
        linetype_unresolved: false,
        sources: vec![SelectionRef {
            document: stamp.document,
            entity: entity.id,
            instance: InstancePath::default(),
            sub_element: None,
        }],
        draw_order: 899_010,
        text_glyph: false,
    })
}

fn number(element: &BimElement, set: &str, name: &str) -> Option<f64> {
    match element.pset_value(set, name)? {
        BimValue::Real { value, .. } => value.is_finite().then_some(*value),
        _ => None,
    }
}
