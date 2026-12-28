//! Shared LOFT geometry: closed profile rings to an exact planar-face B-rep.
//!
//! The `LOFT` command (`app_loft.rs`) and the applied-history rebuild
//! (`feature_rebuild.rs` through [`rebuild_loft_brep`]) both end up in
//! [`loft_geometry`], so a replayed loft base produces the same B-rep the
//! command created. Rings come from whole top-level profile entities only:
//! `app_loft` parses the command's selection refs and the history's `EntityId`
//! inputs through the same `loft_loops_from_entities` path (construction
//! entities skipped, deduplicated in input order, missing/non-model rows
//! refused with the same `loft.*` codes). Sub-element and block-member
//! selections are refused by the command before a row is recorded, so a history
//! row only ever names whole top-level profiles.
//!
//! The loft base itself needs **no** solid modeler: the B-rep and display mesh
//! are built here analytically. Downstream cut/shell rows still need the
//! injected modeler in `feature_rebuild.rs`, exactly like an extrude/revolve
//! base.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_follow_me::{
    add, check_planar, check_simple, dot, length, mul, normalize, profile_plane, sub,
};
use cad_db::DrawingDatabase;
use cad_domain::{
    BrepCurve, BrepData, BrepFace, BrepLoop, BrepPlacement, BrepShell, BrepSurface, EntityId, Mesh,
    Point3,
};

/// How close two normals must be to count as parallel.
const PARALLEL_TOLERANCE: f64 = 1e-6;
/// Relative tolerance for the side-quad coplanarity check.
const PLANAR_TOLERANCE: f64 = 1e-7;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

fn reframe(error: CadError) -> CadError {
    match error {
        CadError::InvalidInput(message) => {
            CadError::InvalidInput(message.replacen("followme.", "loft.", 1))
        }
        other => other,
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

/// One planar polygon ready for the loft.
struct Section {
    points: Vec<Point3>,
    normal: Point3,
    origin: Point3,
    /// Whether the section is a sampled circle/ellipse rather than a polygon.
    sampled: bool,
}

fn section(points: Vec<Point3>, sampled: bool) -> CadResult<Section> {
    if points.len() < 3 {
        return Err(invalid(
            "loft.profile_degenerate",
            "a profile has fewer than three vertices",
        ));
    }
    let (normal, origin) = profile_plane(&points).map_err(reframe)?;
    check_planar(&points, normal, origin).map_err(reframe)?;
    check_simple(&points).map_err(reframe)?;
    Ok(Section {
        points,
        normal,
        origin,
        sampled,
    })
}

fn plane_face(id: u32, cycle: &[Point3]) -> CadResult<BrepFace> {
    let origin = cycle[0];
    let u_dir = normalized(sub(cycle[1], origin))
        .ok_or_else(|| invalid("loft.degenerate", "a face edge has zero length"))?;
    let normal = normalized(cross(sub(cycle[1], origin), sub(cycle[2], origin)))
        .ok_or_else(|| invalid("loft.degenerate", "a face cycle is collinear or degenerate"))?;
    Ok(BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        },
        reversed: false,
        loops: vec![BrepLoop {
            edges: (0..cycle.len())
                .map(|index| BrepCurve::Line {
                    start: cycle[index],
                    end: cycle[(index + 1) % cycle.len()],
                })
                .collect(),
        }],
        tolerance: None,
        domain: None,
    })
}

/// Rotate `top` so its vertex `offset` lines up with `bottom[0]`.
fn rotated_ring(top: &[Point3], offset: usize) -> Vec<Point3> {
    (0..top.len())
        .map(|index| top[(index + offset) % top.len()])
        .collect()
}

/// The offset that minimises the squared distance between corresponding vertices.
fn best_offset(bottom: &[Point3], top: &[Point3]) -> usize {
    let mut best = 0usize;
    let mut best_cost = f64::INFINITY;
    for offset in 0..top.len() {
        let cost: f64 = (0..bottom.len())
            .map(|index| {
                let d = sub(bottom[index], top[(index + offset) % top.len()]);
                d.x * d.x + d.y * d.y + d.z * d.z
            })
            .sum();
        if cost < best_cost {
            best_cost = cost;
            best = offset;
        }
    }
    best
}

/// Append one side band between two aligned section rings: each corresponding
/// edge pair becomes one planar quad, or two planar triangles when twisted.
#[allow(clippy::too_many_arguments)]
fn push_side_band(
    lower: &[Point3],
    upper: &[Point3],
    count: usize,
    faces: &mut Vec<BrepFace>,
    face_id: &mut u32,
    split_sides: &mut bool,
    scale: &mut f64,
) -> CadResult<()> {
    for index in 0..count {
        let next = (index + 1) % count;
        let quad = [lower[index], lower[next], upper[next], upper[index]];
        let normal = normalized(cross(sub(quad[1], quad[0]), sub(quad[2], quad[0])))
            .ok_or_else(|| invalid("loft.degenerate", "a side quad is degenerate"))?;
        let height = dot(sub(quad[3], quad[0]), normal).abs();
        *scale = (*scale).max(dot(sub(quad[1], quad[0]), sub(quad[1], quad[0])).sqrt());
        if height > PLANAR_TOLERANCE * (1.0 + *scale) {
            // A twisted band has no planar quad; split it into two planar
            // triangles and label the band as a faceted approximation.
            faces.push(plane_face(*face_id, &[quad[0], quad[1], quad[2]])?);
            *face_id += 1;
            faces.push(plane_face(*face_id, &[quad[0], quad[2], quad[3]])?);
            *face_id += 1;
            *split_sides = true;
        } else {
            faces.push(plane_face(*face_id, &quad)?);
            *face_id += 1;
        }
    }
    Ok(())
}

fn loft_solid(mut sections: Vec<Section>, closed: bool) -> CadResult<(BrepData, Mesh, bool, bool)> {
    if sections.len() < 2 {
        return Err(invalid(
            "loft.profile_count",
            "LOFT needs at least two closed profiles",
        ));
    }
    let up = sections[0].normal;
    let mut skewed = false;
    for section in &mut sections {
        let alignment = dot(up, section.normal);
        if alignment.abs() < 1.0 - PARALLEL_TOLERANCE {
            skewed = true;
        }
        if alignment < 0.0 {
            section.points.reverse();
            section.normal = Point3 {
                x: -section.normal.x,
                y: -section.normal.y,
                z: -section.normal.z,
            };
        }
    }
    let anchor = sections[0].origin;
    sections
        .sort_by(|a, b| dot(sub(a.origin, anchor), up).total_cmp(&dot(sub(b.origin, anchor), up)));
    for pair in sections.windows(2) {
        if dot(sub(pair[1].origin, pair[0].origin), up).abs() <= 1e-9 {
            return Err(invalid(
                "loft.section_order",
                "two sections project to the same station along the loft axis, so their order is                  ambiguous",
            ));
        }
    }
    let count = sections[0].points.len();
    if sections.iter().any(|section| section.points.len() != count) {
        return Err(invalid(
            "loft.vertex_count",
            "the profiles do not all have the same vertex count",
        ));
    }
    let first_points = sections[0].points.clone();
    for section in sections.iter_mut().skip(1) {
        let offset = best_offset(&first_points, &section.points);
        section.points = rotated_ring(&section.points, offset);
    }

    let mut split_sides = false;
    let mut scale: f64 = 0.0;
    // A closed loft joins the last ring back to the first and leaves out both
    // end caps, so every section ring is shared by two side bands.
    let band_count = if closed {
        sections.len()
    } else {
        sections.len() - 1
    };
    let mut faces = Vec::with_capacity(if closed {
        band_count * count
    } else {
        2 + band_count * count
    });
    let mut face_id = 0u32;
    if !closed {
        let mut bottom = sections[0].points.clone();
        bottom.reverse();
        faces.push(plane_face(0, &bottom)?);
        faces.push(plane_face(1, &sections[sections.len() - 1].points)?);
        face_id = 2;
    }
    for band in 0..band_count {
        let lower = &sections[band];
        let upper = &sections[(band + 1) % sections.len()];
        push_side_band(
            &lower.points,
            &upper.points,
            count,
            &mut faces,
            &mut face_id,
            &mut split_sides,
            &mut scale,
        )?;
    }

    let mut vertices = Vec::with_capacity(sections.len() * count);
    for section in &sections {
        vertices.extend(section.points.iter().copied());
    }
    let mut triangles =
        Vec::with_capacity(if closed { 0 } else { 2 * (count - 2) } + 2 * count * band_count);
    if !closed {
        for index in 1..count - 1 {
            triangles.push([0, (index + 1) as u32, index as u32]);
        }
        let top_base = ((sections.len() - 1) * count) as u32;
        for index in 1..count - 1 {
            triangles.push([
                top_base,
                top_base + index as u32,
                top_base + (index + 1) as u32,
            ]);
        }
    }
    for band in 0..band_count {
        let lower = (band * count) as u32;
        let upper = (((band + 1) % sections.len()) * count) as u32;
        for index in 0..count {
            let next = ((index + 1) % count) as u32;
            triangles.push([lower + index as u32, lower + next, upper + next]);
            triangles.push([lower + index as u32, upper + next, upper + index as u32]);
        }
    }
    let mesh = Mesh {
        vertices,
        triangles,
        ..Mesh::default()
    };
    Ok((
        BrepData {
            shells: vec![BrepShell { id: 0, faces }],
            placement: None,
            tolerance: None,
            kernel_record: None,
        },
        mesh,
        split_sides,
        skewed,
    ))
}

/// The command/report facts around one lofted solid.
pub(crate) struct LoftGeometry {
    pub(crate) brep: BrepData,
    pub(crate) mesh: Mesh,
    pub(crate) split_sides: bool,
    pub(crate) skewed: bool,
    pub(crate) sampled: bool,
    pub(crate) vertex_count: usize,
    pub(crate) section_count: usize,
}

/// Build the loft solid from parsed profile rings.
///
/// This is the single geometry entry shared by the `LOFT` command and the
/// applied-history rebuild. It keeps the command's validation order: the
/// closed section-count rule first, then each ring's planar/simple section
/// check, then the vertex-count/order/side-band rules in [`loft_solid`].
pub(crate) fn loft_geometry(
    loops: Vec<(Vec<Point3>, bool)>,
    closed: bool,
) -> CadResult<LoftGeometry> {
    if closed && loops.len() < 3 {
        return Err(invalid(
            "loft.closed_sections",
            format!(
                "a closed loft needs at least three sections, got {}",
                loops.len()
            ),
        ));
    }
    let sections = loops
        .into_iter()
        .map(|(points, sampled)| section(points, sampled))
        .collect::<CadResult<Vec<_>>>()?;
    let vertex_count = sections[0].points.len();
    let section_count = sections.len();
    let sampled = sections.iter().any(|section| section.sampled);
    let (brep, mesh, split_sides, skewed) = loft_solid(sections, closed)?;
    Ok(LoftGeometry {
        brep,
        mesh,
        split_sides,
        skewed,
        sampled,
        vertex_count,
        section_count,
    })
}

/// Rebuild one applied LOFT base from its recorded whole-entity profile inputs.
///
/// `input_ids` are the row's inputs in selection order; duplicates are ignored
/// and construction entities are skipped by the shared parser, the same way the
/// command read its selection. The geometry is the same [`loft_geometry`] the
/// `LOFT` command uses (`closed` from the row's `loft_closed` flag). No solid
/// modeler is touched.
pub(crate) fn rebuild_loft_brep(
    drawing: &DrawingDatabase,
    input_ids: &[EntityId],
    closed: bool,
) -> CadResult<BrepData> {
    let loops = crate::app_loft::loft_loops_from_entities(drawing, input_ids)?;
    let geometry = loft_geometry(loops, closed)?;
    Ok(geometry.brep)
}
