//! Shared fixtures and geometric assertions for the `DRAWVIEW` exact `Body3d`
//! source tests in `view_body_edges` and `view_body_curves`.

use super::view_curves_helpers::*;
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabase};
use cad_domain::{EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId};

pub(crate) const BOX_X: f64 = 40.0;
pub(crate) const BOX_Y: f64 = 30.0;
pub(crate) const BOX_Z: f64 = 20.0;

/// Display mesh vertices of the 40×30×20 box: only needed so `MAKEDRAWING`
/// finds model bounds (projection bounds come from the projected copies).
pub(crate) fn box_display_mesh() -> Mesh {
    let mut mesh = Mesh::default();
    for x in [0.0, BOX_X] {
        for y in [0.0, BOX_Y] {
            for z in [0.0, BOX_Z] {
                mesh.vertices.push(point3(x, y, z));
            }
        }
    }
    mesh
}

pub(crate) fn line_curve(a: (f64, f64, f64), b: (f64, f64, f64)) -> BrepCurve {
    BrepCurve::Line {
        start: point3(a.0, a.1, a.2),
        end: point3(b.0, b.1, b.2),
    }
}

pub(crate) fn plane_face(
    origin: Point3,
    normal: Point3,
    u_dir: Point3,
    edges: Vec<BrepCurve>,
) -> BrepFace {
    BrepFace {
        id: 0,
        surface: BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        },
        reversed: false,
        loops: vec![BrepLoop { edges }],
        domain: None,
        tolerance: None,
    }
}

/// A closed 40×30×20 box B-rep: six quad faces, 24 loop edges, 12 shared
/// geometric edges (each shared by two faces with opposite traversal).
pub(crate) fn box_brep() -> BrepData {
    let x = BOX_X;
    let y = BOX_Y;
    let z = BOX_Z;
    let x_axis = point3(1.0, 0.0, 0.0);
    let y_axis = point3(0.0, 1.0, 0.0);
    let z_axis = point3(0.0, 0.0, 1.0);
    let faces = vec![
        // bottom z = 0
        plane_face(
            point3(0.0, 0.0, 0.0),
            point3(0.0, 0.0, -1.0),
            x_axis,
            vec![
                line_curve((0.0, 0.0, 0.0), (0.0, y, 0.0)),
                line_curve((0.0, y, 0.0), (x, y, 0.0)),
                line_curve((x, y, 0.0), (x, 0.0, 0.0)),
                line_curve((x, 0.0, 0.0), (0.0, 0.0, 0.0)),
            ],
        ),
        // top z = 20
        plane_face(
            point3(0.0, 0.0, z),
            z_axis,
            x_axis,
            vec![
                line_curve((0.0, 0.0, z), (x, 0.0, z)),
                line_curve((x, 0.0, z), (x, y, z)),
                line_curve((x, y, z), (0.0, y, z)),
                line_curve((0.0, y, z), (0.0, 0.0, z)),
            ],
        ),
        // front y = 0
        plane_face(
            point3(0.0, 0.0, 0.0),
            point3(0.0, -1.0, 0.0),
            x_axis,
            vec![
                line_curve((0.0, 0.0, 0.0), (x, 0.0, 0.0)),
                line_curve((x, 0.0, 0.0), (x, 0.0, z)),
                line_curve((x, 0.0, z), (0.0, 0.0, z)),
                line_curve((0.0, 0.0, z), (0.0, 0.0, 0.0)),
            ],
        ),
        // back y = 30
        plane_face(
            point3(0.0, y, 0.0),
            y_axis,
            x_axis,
            vec![
                line_curve((0.0, y, 0.0), (0.0, y, z)),
                line_curve((0.0, y, z), (x, y, z)),
                line_curve((x, y, z), (x, y, 0.0)),
                line_curve((x, y, 0.0), (0.0, y, 0.0)),
            ],
        ),
        // left x = 0
        plane_face(
            point3(0.0, 0.0, 0.0),
            point3(-1.0, 0.0, 0.0),
            y_axis,
            vec![
                line_curve((0.0, 0.0, 0.0), (0.0, 0.0, z)),
                line_curve((0.0, 0.0, z), (0.0, y, z)),
                line_curve((0.0, y, z), (0.0, y, 0.0)),
                line_curve((0.0, y, 0.0), (0.0, 0.0, 0.0)),
            ],
        ),
        // right x = 40
        plane_face(
            point3(x, 0.0, 0.0),
            x_axis,
            y_axis,
            vec![
                line_curve((x, 0.0, 0.0), (x, y, 0.0)),
                line_curve((x, y, 0.0), (x, y, z)),
                line_curve((x, y, z), (x, 0.0, z)),
                line_curve((x, 0.0, z), (x, 0.0, 0.0)),
            ],
        ),
    ];
    BrepData {
        shells: vec![BrepShell { id: 0, faces }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    }
}

pub(crate) fn single_face_brep(
    edges: Vec<BrepCurve>,
    placement: Option<BrepPlacement>,
) -> BrepData {
    BrepData {
        shells: vec![BrepShell {
            id: 0,
            faces: vec![plane_face(
                point3(0.0, 0.0, 0.0),
                point3(0.0, 0.0, 1.0),
                point3(1.0, 0.0, 0.0),
                edges,
            )],
        }],
        placement,
        tolerance: None,
        kernel_record: None,
    }
}

pub(crate) fn body_entity(
    id: u128,
    kind: BodyKind,
    exact: BodyExact,
    display_edges: Vec<Vec<Point3>>,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind,
            exact,
            display: BodyDisplay {
                mesh: box_display_mesh(),
                edges: display_edges,
                tolerance: None,
                precision: Precision::Approximate { error_bound: None },
                completeness: Completeness::Partial(vec!["exact body view fixture".into()]),
            },
        })),
        draw_order: id as i64,
    }
}

pub(crate) fn exact_body_entity(id: u128, brep: BrepData) -> DbEntity {
    body_entity(
        id,
        BodyKind::Solid,
        BodyExact::Exact(Box::new(brep)),
        Vec::new(),
    )
}

pub(crate) fn box_body_entity(id: u128) -> DbEntity {
    exact_body_entity(id, box_brep())
}

pub(crate) fn body_of(entity: &DbEntity) -> &Body3d {
    match &entity.geometry {
        SemanticGeometry::Body3d(body) => body,
        other => panic!("expected a Body3d, got {other:?}"),
    }
}

pub(crate) fn sorted_segment3(geometry: &SemanticGeometry) -> ((f64, f64, f64), (f64, f64, f64)) {
    let SemanticGeometry::Line { start, end } = geometry else {
        panic!("expected LINE, got {geometry:?}");
    };
    let a = (start.x, start.y, start.z);
    let b = (end.x, end.y, end.z);
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

pub(crate) fn close3(a: (f64, f64, f64), b: (f64, f64, f64)) -> bool {
    close(a.0, b.0) && close(a.1, b.1) && close(a.2, b.2)
}

pub(crate) fn assert_has_segment3(
    rows: &[DbEntity],
    want: ((f64, f64, f64), (f64, f64, f64)),
    what: &str,
) {
    assert!(
        rows.iter()
            .any(|row| close3(sorted_segment3(&row.geometry).0, want.0)
                && close3(sorted_segment3(&row.geometry).1, want.1)),
        "{what}: missing segment {want:?}"
    );
}

pub(crate) fn segment_list(rows: &[DbEntity]) -> Vec<((f64, f64), (f64, f64))> {
    let mut out: Vec<((f64, f64), (f64, f64))> = rows
        .iter()
        .map(|row| sorted_segment(&row.geometry))
        .collect();
    out.sort_by(|left, right| left.partial_cmp(right).unwrap());
    out
}

pub(crate) fn sorted_expected(
    mut expected: Vec<((f64, f64), (f64, f64))>,
) -> Vec<((f64, f64), (f64, f64))> {
    expected.sort_by(|left, right| left.partial_cmp(right).unwrap());
    expected
}

/// One projected-view layer's rows without ids (same helper as
/// `view_source_filter`): `(type_key, draw_order, geometry)` sorted.
pub(crate) fn view_rows(drawing: &DrawingDatabase, layer_name: &str) -> Vec<(String, i64, String)> {
    let mut rows: Vec<(String, i64, String)> = layer_entities(drawing, layer_name)
        .into_iter()
        .map(|entity| {
            (
                entity.object.type_key.clone(),
                entity.draw_order,
                format!("{:?}", entity.geometry),
            )
        })
        .collect();
    rows.sort();
    rows
}

pub(crate) fn section_view(
    app: &mut Application,
    session: &mut SessionState,
    start: [f64; 2],
    end: [f64; 2],
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::SectionView,
        CommandPayload::SectionView(crate::SectionViewInput {
            start,
            end,
            hatch_angle_deg: None,
            hatch_scale: None,
            view_scale: None,
            pattern: None,
        }),
    )
}

pub(crate) fn new_sheet(app: &mut Application, session: &mut SessionState) {
    run(app, session, CommandId::NewSheet, CommandPayload::None).expect("NEWSHEET");
}
