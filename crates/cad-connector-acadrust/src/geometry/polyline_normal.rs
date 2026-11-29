#![allow(unused_imports, unused_macros)]
use super::*;

/// A LWPOLYLINE/POLYLINE's OCS plane normal, defaulting a degenerate or absent
/// normal to world Z.
pub(crate) fn polyline_normal(normal: Point3) -> Point3 {
    if cad_geometry::length(normal) < 1e-24 {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }
    } else {
        cad_geometry::normalize(normal)
    }
}
/// Build the block-local shift that moves the block's insertion base point to
/// the local origin, so the INSERT's insertion point lands on it.
pub(crate) fn block_placement(base_point: Point3) -> Transform3 {
    Transform3::translation(Point3 {
        x: -base_point.x,
        y: -base_point.y,
        z: -base_point.z,
    })
}
/// OCS (extrusion-direction) to WCS transform, the AutoCAD arbitrary-axis one.
pub(crate) fn ocs_to_wcs_transform(normal: Point3) -> Transform3 {
    let (ax, ay, az) = arbitrary_axis(polyline_normal(normal));
    Transform3 {
        matrix: [
            [ax.x, ay.x, az.x, 0.0],
            [ax.y, ay.y, az.y, 0.0],
            [ax.z, ay.z, az.z, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    }
}
/// Build one INSERT array cell's placement matrix, including the block's base
/// point and rotation.
///
/// The block's base point and rotation are folded in first (the same order as
/// the stored `INSERT`): a block-space point *p* lands at
/// `insert(OCS · scale · R · (p - base))`. `offset_x`/`offset_y` are the cell's
/// pre-scale displacement, so the array spacing is not scaled by the INSERT's
/// own scale factors.
pub(crate) fn insert_array_transform(
    i: &acadrust::entities::Insert,
    base_point: Point3,
    offset_x: f64,
    offset_y: f64,
) -> Transform3 {
    let ocs = ocs_to_wcs_transform(p3(i.normal));
    let (s, c) = i.rotation.sin_cos();
    let scale = Transform3 {
        matrix: [
            [i.x_scale(), 0.0, 0.0, offset_x],
            [0.0, i.y_scale(), 0.0, offset_y],
            [0.0, 0.0, i.z_scale(), 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };
    let rotate = Transform3 {
        matrix: [
            [c, -s, 0.0, 0.0],
            [s, c, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };
    let translate = Transform3::translation(p3(i.insert_point));
    ocs.matrix_mul(&translate)
        .matrix_mul(&rotate)
        .matrix_mul(&scale)
        .matrix_mul(&block_placement(base_point))
}
/// Every block referenced by expanded geometry (one per array cell), so render
/// status nesting resolves through MINSERTs as well.
pub(crate) fn referenced_blocks(geometry: &SemanticGeometry) -> Vec<BlockId> {
    match geometry {
        SemanticGeometry::Insert { block, .. } => vec![*block],
        SemanticGeometry::Compound(children) => {
            children.iter().flat_map(referenced_blocks).collect()
        }
        // A dimension's display children may reference blocks (for example a
        // picture-block dimension), so register them (ADR 0017 A.8).
        SemanticGeometry::Dimension(dimension) => dimension
            .display()
            .iter()
            .flat_map(referenced_blocks)
            .collect(),
        // A hatch renders its derived display children, exactly like a compound
        // (ADR 0018 E).
        SemanticGeometry::Hatch(hatch) => {
            hatch.display().iter().flat_map(referenced_blocks).collect()
        }
        // A multileader is traversed like the compound it used to be
        // (ADR 0019 decision G).
        SemanticGeometry::MultiLeader(multileader) => multileader
            .display()
            .iter()
            .flat_map(referenced_blocks)
            .collect(),
        // A table's display is grid lines and cell text; it can never reference
        // a block, so this arm is explicitly empty.
        SemanticGeometry::Table(_) => Vec::new(),
        _ => Vec::new(),
    }
}
/// Expand a SOLID/TRACE into a mesh.
///
/// Unlike 3DFACE, a SOLID/TRACE stores its corners out of boundary order: the
/// visible quadrilateral runs first, second, fourth, third. The previous
/// importer emitted the stored order, which crossed the quad. Corners are also
/// lifted from the entity's OCS to WCS, so a tilted SOLID is not flattened onto
/// world XY (audit B31).
///
/// Returns `Partial` for the states this build cannot draw exactly: a
/// non-finite corner, or a thickness extrusion (a prism, not a flat fill) — the
/// flat face is still emitted.
pub(crate) fn solid_mesh_semantics(
    s: &acadrust::entities::Solid,
) -> (SemanticGeometry, Completeness) {
    let normal = polyline_normal(p3(s.normal));
    let finite = [
        s.first_corner,
        s.second_corner,
        s.third_corner,
        s.fourth_corner,
    ]
    .iter()
    .all(|v| is_finite_point(*v));
    if !finite {
        return (
            SemanticGeometry::Opaque {
                type_key: "AcDbTrace".into(),
                version: 1,
                payload: Vec::new(),
            },
            Completeness::Partial(vec!["SOLID/TRACE has a non-finite corner".into()]),
        );
    }
    let (ax, ay, az) = arbitrary_axis(normal);
    let w = |v: acadrust::types::Vector3| {
        cad_geometry::add(
            cad_geometry::add(cad_geometry::scale(ax, v.x), cad_geometry::scale(ay, v.y)),
            cad_geometry::scale(az, v.z),
        )
    };
    let first = w(s.first_corner);
    let second = w(s.second_corner);
    let third = w(s.third_corner);
    let fourth = w(s.fourth_corner);
    // Stored order is first, second, third, fourth; the visible boundary is
    // first, second, fourth, third.
    let boundary = [first, second, fourth, third];
    let mut completeness = Completeness::Complete;
    if s.thickness.abs() > 1e-12 {
        completeness = Completeness::Partial(vec![
            "thickness extrusion is not drawn (flat face only)".into(),
        ]);
    }
    (SemanticGeometry::Mesh(quad_mesh(boundary)), completeness)
}
pub(crate) fn dimension_transform(base: &DimensionBase) -> Transform3 {
    placement_transform(
        base.insertion_point,
        base.insertion_rotation,
        base.insertion_scale,
    )
}
/// Scale, then rotate about Z, then translate. Used by dimension blocks.
pub(crate) fn placement_transform(
    origin: acadrust::types::Vector3,
    rotation: f64,
    scale: acadrust::types::Vector3,
) -> Transform3 {
    let (s, c) = rotation.sin_cos();
    let mut m = [[0.0f64; 4]; 4];
    m[0][0] = c * scale.x;
    m[0][1] = -s * scale.y;
    m[1][0] = s * scale.x;
    m[1][1] = c * scale.y;
    m[2][2] = scale.z;
    m[3][3] = 1.0;
    m[0][3] = origin.x;
    m[1][3] = origin.y;
    m[2][3] = origin.z;
    Transform3 { matrix: m }
}
