#![allow(unused_imports, unused_macros)]
use super::*;

/// The world-space points a built representation emits after conic expansion.
pub(crate) fn emitted_points(rep: &DisplayRepresentation) -> Vec<Point3> {
    let mut out = Vec::new();
    for fragment in &rep.fragments {
        match &fragment.primitive {
            DisplayPrimitive::Lines(pts) | DisplayPrimitive::LineSegments(pts) => {
                out.extend(pts.iter().copied());
            }
            _ => {}
        }
    }
    out
}
/// The analytic conics a built representation emits (slice B SDF path).
pub(crate) fn emitted_conics(rep: &DisplayRepresentation) -> Vec<ConicSegment> {
    rep.fragments
        .iter()
        .filter_map(|fragment| match &fragment.primitive {
            DisplayPrimitive::Conic(conic) => Some(**conic),
            _ => None,
        })
        .collect()
}
pub(crate) fn assert_points_close(actual: &[Point3], expected: &[Point3], tolerance: f64) {
    assert_eq!(
        actual.len(),
        expected.len(),
        "point count differs: {} vs {}",
        actual.len(),
        expected.len()
    );
    for (index, (a, b)) in actual.iter().zip(expected).enumerate() {
        let d = ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt();
        assert!(
            d <= tolerance,
            "point {index} differs by {d} (>{tolerance}): {a:?} vs {b:?}"
        );
    }
}
pub(crate) fn geometry_db(entity: DbEntity) -> cad_db::DrawingDatabase {
    let mut b = empty_db();
    b.insert_entity(entity).unwrap();
    b.finish().unwrap()
}
pub(crate) fn curve_entity(id: u128, type_key: &str, geometry: SemanticGeometry) -> DbEntity {
    let mut e = entity(id, geometry);
    e.object.type_key = type_key.into();
    e
}
pub(crate) fn circle_geometry(center: Point3, radius: f64) -> SemanticGeometry {
    SemanticGeometry::Circle {
        center,
        normal: p3(0.0, 0.0, 1.0),
        radius,
    }
}
pub(crate) fn arc_geometry(
    center: Point3,
    radius: f64,
    start: f64,
    sweep: f64,
) -> SemanticGeometry {
    SemanticGeometry::Arc {
        center,
        normal: p3(0.0, 0.0, 1.0),
        radius,
        start,
        sweep,
    }
}
pub(crate) fn insert_with_transform(
    id: u128,
    space: SpaceId,
    block: u128,
    transform: Transform3,
) -> DbEntity {
    let mut e = curve_entity(
        id,
        "AcDbBlockReference",
        SemanticGeometry::Insert {
            block: BlockId(block),
            transform,
            attributes: Vec::new(),
        },
    );
    e.space = space;
    e
}
