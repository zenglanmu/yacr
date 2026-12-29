//! Shared fixtures and geometric assertions for the `DRAWVIEW` curve-copy
//! tests in `view_curves`.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};

pub(crate) fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

pub(crate) fn point3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

pub(crate) fn circle_geometry(
    center: (f64, f64, f64),
    normal: (f64, f64, f64),
    radius: f64,
) -> SemanticGeometry {
    SemanticGeometry::Circle {
        center: point3(center.0, center.1, center.2),
        normal: point3(normal.0, normal.1, normal.2),
        radius,
    }
}

pub(crate) fn arc_geometry(
    center: (f64, f64, f64),
    normal: (f64, f64, f64),
    radius: f64,
    start: f64,
    sweep: f64,
) -> SemanticGeometry {
    SemanticGeometry::Arc {
        center: point3(center.0, center.1, center.2),
        normal: point3(normal.0, normal.1, normal.2),
        radius,
        start,
        sweep,
    }
}

pub(crate) fn line_geometry(a: (f64, f64, f64), b: (f64, f64, f64)) -> SemanticGeometry {
    SemanticGeometry::Line {
        start: point3(a.0, a.1, a.2),
        end: point3(b.0, b.1, b.2),
    }
}

pub(crate) fn entity(id: u128, type_key: &str, geometry: SemanticGeometry, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order: order,
    }
}

pub(crate) fn sheet_app(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

pub(crate) fn run(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

pub(crate) fn make_sheet(app: &mut Application, session: &mut SessionState) {
    run(app, session, CommandId::MakeDrawing, CommandPayload::None).expect("MAKEDRAWING");
}

pub(crate) fn drawview(direction: &str) -> CommandPayload {
    CommandPayload::DrawingView(crate::DrawingViewInput {
        direction: direction.into(),
        scale: 1.0,
        rotate: None,
        hidden: false,
    })
}

pub(crate) fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

pub(crate) fn layer_entities(drawing: &cad_db::DrawingDatabase, name: &str) -> Vec<DbEntity> {
    let layer = drawing
        .layers()
        .find(|layer| layer.name == name)
        .unwrap_or_else(|| panic!("missing layer {name}"));
    let mut rows: Vec<DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == layer.id)
        .cloned()
        .collect();
    rows.sort_by_key(|entity| entity.id.0);
    rows
}

pub(crate) fn sorted_segment(geometry: &SemanticGeometry) -> ((f64, f64), (f64, f64)) {
    let SemanticGeometry::Line { start, end } = geometry else {
        panic!("expected LINE, got {geometry:?}");
    };
    let mut points = [(start.x, start.y), (end.x, end.y)];
    points.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .unwrap()
            .then(a.1.partial_cmp(&b.1).unwrap())
    });
    (points[0], points[1])
}

pub(crate) fn assert_segment(
    geometry: &SemanticGeometry,
    expected: ((f64, f64), (f64, f64)),
    what: &str,
) {
    let mut want = [expected.0, expected.1];
    want.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .unwrap()
            .then(a.1.partial_cmp(&b.1).unwrap())
    });
    let got = sorted_segment(geometry);
    assert!(
        close(got.0 .0, want[0].0)
            && close(got.0 .1, want[0].1)
            && close(got.1 .0, want[1].0)
            && close(got.1 .1, want[1].1),
        "{what}: got {got:?}, want {want:?}"
    );
}

/// The model→paper component pair of one authored `DRAWVIEW` direction.
pub(crate) fn projected(direction: &str, p: Point3) -> (f64, f64) {
    match direction {
        "TOP" => (p.x, p.y),
        "FRONT" => (p.x, p.z),
        "RIGHT" => (p.y, p.z),
        "LEFT" => (-p.y, p.z),
        "BACK" => (-p.x, p.z),
        "BOTTOM" => (p.x, -p.y),
        "ISO" => {
            let s2 = std::f64::consts::FRAC_1_SQRT_2;
            let s6 = 1.0 / 6.0_f64.sqrt();
            ((-p.x + p.y) * s2, (-p.x - p.y + 2.0 * p.z) * s6)
        }
        "DIMETRIC" => {
            let s2 = std::f64::consts::FRAC_1_SQRT_2;
            let t = 1.0 / (3.0 * 2.0_f64.sqrt());
            ((-p.x + p.y) * s2, (-p.x - p.y + 4.0 * p.z) * t)
        }
        "TRIMETRIC" => {
            let s29 = 29.0_f64.sqrt();
            let x = (-3.0 * p.x + 4.0 * p.y) / 5.0;
            let y = (-8.0 * p.x - 6.0 * p.y + 25.0 * p.z) / (5.0 * s29);
            (x, y)
        }
        other => panic!("unknown view direction {other}"),
    }
}

/// One point of a CIRCLE/ARC/ELLIPSE at parameter `t`, following the domain
/// conventions (`arbitrary_axis` for arcs/circles, `cross(normal, major)` for
/// the ellipse minor axis).
pub(crate) fn curve_point(geometry: &SemanticGeometry, t: f64) -> Point3 {
    match geometry {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        }
        | SemanticGeometry::Arc {
            center,
            normal,
            radius,
            ..
        } => {
            let (u, v, _) = cad_geometry::arbitrary_axis(*normal);
            let (cos, sin) = (t.cos(), t.sin());
            Point3 {
                x: center.x + radius * (u.x * cos + v.x * sin),
                y: center.y + radius * (u.y * cos + v.y * sin),
                z: center.z + radius * (u.z * cos + v.z * sin),
            }
        }
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            ..
        } => {
            let len = major_axis.x.hypot(major_axis.y).hypot(major_axis.z);
            let e1 = (major_axis.x / len, major_axis.y / len, major_axis.z / len);
            let nlen = normal.x.hypot(normal.y).hypot(normal.z);
            let n = (normal.x / nlen, normal.y / nlen, normal.z / nlen);
            let minor_unit = (
                n.1 * e1.2 - n.2 * e1.1,
                n.2 * e1.0 - n.0 * e1.2,
                n.0 * e1.1 - n.1 * e1.0,
            );
            let minor = len * ratio;
            let (cos, sin) = (t.cos(), t.sin());
            Point3 {
                x: center.x + major_axis.x * cos + minor_unit.0 * minor * sin,
                y: center.y + major_axis.y * cos + minor_unit.1 * minor * sin,
                z: center.z + major_axis.z * cos + minor_unit.2 * minor * sin,
            }
        }
        _ => panic!("no conic parameterisation for {geometry:?}"),
    }
}

pub(crate) fn arc_parameter_range(geometry: &SemanticGeometry) -> (f64, f64) {
    match geometry {
        SemanticGeometry::Arc { start, sweep, .. }
        | SemanticGeometry::Ellipse { start, sweep, .. } => (*start, *sweep),
        _ => panic!("expected an ARC/ELLIPSE arc, got {geometry:?}"),
    }
}

/// Every sampled fraction of the source arc parameter maps to the same
/// fraction of the copied arc parameter, so the endpoints, the direction and
/// the midpoint all project identically.
pub(crate) fn assert_arc_matches_projection(
    source: &SemanticGeometry,
    output: &SemanticGeometry,
    direction: &str,
    what: &str,
) {
    let (source_start, source_sweep) = arc_parameter_range(source);
    let (output_start, output_sweep) = arc_parameter_range(output);
    for fraction in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let src = curve_point(source, source_start + source_sweep * fraction);
        let out = curve_point(output, output_start + output_sweep * fraction);
        let (expected_x, expected_y) = projected(direction, src);
        assert!(
            close(out.x, expected_x) && close(out.y, expected_y) && out.z.abs() < 1e-12,
            "{what}: fraction {fraction}: output ({}, {}, {}) vs projected ({}, {})",
            out.x,
            out.y,
            out.z,
            expected_x,
            expected_y
        );
    }
}

/// A whole circle's projected points all lie on the copied CIRCLE/ELLIPSE.
pub(crate) fn assert_circle_set_matches_projection(
    source: &SemanticGeometry,
    output: &SemanticGeometry,
    direction: &str,
    what: &str,
) {
    for step in 0..16 {
        let t = std::f64::consts::TAU * step as f64 / 16.0;
        let src = curve_point(source, t);
        let (px, py) = projected(direction, src);
        match output {
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => {
                assert!(
                    close(normal.x, 0.0) && close(normal.y, 0.0) && close(normal.z, 1.0),
                    "{what}: paper normal {normal:?}"
                );
                let distance = (px - center.x).hypot(py - center.y);
                assert!(
                    close(distance, *radius) && close(center.z, 0.0),
                    "{what}: step {step}: distance {distance} vs radius {radius} at {center:?}"
                );
            }
            SemanticGeometry::Ellipse {
                center,
                major_axis,
                ratio,
                ..
            } => {
                let len = major_axis.x.hypot(major_axis.y);
                let e1 = (major_axis.x / len, major_axis.y / len);
                let e2 = (-e1.1, e1.0);
                let dx = px - center.x;
                let dy = py - center.y;
                let u = dx * e1.0 + dy * e1.1;
                let v = dx * e2.0 + dy * e2.1;
                let on = (u / len).powi(2) + (v / (len * ratio)).powi(2);
                assert!(
                    close(on, 1.0),
                    "{what}: step {step}: point ({px}, {py}) conic value {on}"
                );
            }
            other => panic!("{what}: expected CIRCLE/ELLIPSE, got {other:?}"),
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn assert_ellipse(
    geometry: &SemanticGeometry,
    center: (f64, f64),
    major: (f64, f64),
    ratio: f64,
    start: f64,
    sweep: f64,
    what: &str,
) {
    let SemanticGeometry::Ellipse {
        center: c,
        normal,
        major_axis,
        ratio: r,
        start: s,
        sweep: w,
    } = geometry
    else {
        panic!("{what}: expected ELLIPSE, got {geometry:?}");
    };
    assert!(
        close(c.x, center.0) && close(c.y, center.1) && close(c.z, 0.0),
        "{what}: center {c:?}"
    );
    assert!(
        close(normal.x, 0.0) && close(normal.y, 0.0) && close(normal.z, 1.0),
        "{what}: normal {normal:?}"
    );
    assert!(
        close(major_axis.x, major.0) && close(major_axis.y, major.1) && close(major_axis.z, 0.0),
        "{what}: major_axis {major_axis:?}"
    );
    assert!(close(*r, ratio), "{what}: ratio {r} vs {ratio}");
    assert!(close(*s, start), "{what}: start {s} vs {start}");
    assert!(close(*w, sweep), "{what}: sweep {w} vs {sweep}");
}

pub(crate) fn paper_center(viewport: &cad_db::PaperViewport) -> (f64, f64) {
    let mut min = (f64::INFINITY, f64::INFINITY);
    let mut max = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for point in &viewport.clip {
        min.0 = min.0.min(point.x);
        min.1 = min.1.min(point.y);
        max.0 = max.0.max(point.x);
        max.1 = max.1.max(point.y);
    }
    ((min.0 + max.0) * 0.5, (min.1 + max.1) * 0.5)
}

pub(crate) fn assert_view_centered(
    viewport: &cad_db::PaperViewport,
    model_center: (f64, f64),
    what: &str,
) {
    let (paper_x, paper_y) = paper_center(viewport);
    let mapped = viewport
        .model_to_paper
        .apply_point(point3(paper_x, paper_y, 0.0));
    assert!(
        close(mapped.x, model_center.0) && close(mapped.y, model_center.1),
        "{what}: mapped ({}, {}) vs model center ({}, {})",
        mapped.x,
        mapped.y,
        model_center.0,
        model_center.1
    );
}
