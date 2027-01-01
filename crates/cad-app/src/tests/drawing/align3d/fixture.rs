#![allow(unused_imports, unused_macros)]
//! Fixture and helpers shared by the 3DALIGN contract tests.

use super::*;

/// The 3D rigid point pairs used by most tests: a 90° rotation about X composed
/// with a 90° rotation about Z, plus the translation `(10, 20, 30)`.
///
/// The map is `(x, y, z) -> (10 − y, 20 − z, 30 + x)`: it is orthonormal with
/// determinant `+1` and genuinely 3D (the source triangle lies in the XY plane,
/// the destination triangle in the XZ plane).
pub(crate) fn sources() -> [Point3; 3] {
    [p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0), p3(0.0, 1.0, 0.0)]
}

pub(crate) fn dests() -> [Point3; 3] {
    [
        p3(10.0, 20.0, 30.0),
        p3(10.0, 20.0, 31.0),
        p3(9.0, 20.0, 30.0),
    ]
}

/// The expected image of a point under [`sources`] → [`dests`].
pub(crate) fn expected(point: Point3) -> Point3 {
    p3(10.0 - point.y, 20.0 - point.z, 30.0 + point.x)
}

/// The grouped six-point payload the host builds: three sources, then three
/// destinations.
pub(crate) fn align3d_payload(sources: [Point3; 3], dests: [Point3; 3]) -> CommandPayload {
    CommandPayload::Points(vec![
        sources[0], sources[1], sources[2], dests[0], dests[1], dests[2],
    ])
}

pub(crate) fn near(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9 && (a.z - b.z).abs() < 1e-9
}

pub(crate) fn body_row(id: u128, layer: u128, order: i64) -> DbEntity {
    let mut row = ent(
        id,
        SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Wire,
            exact: BodyExact::Unavailable {
                reason: "test wire body".into(),
            },
            display: BodyDisplay {
                mesh: Mesh::default(),
                edges: vec![vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0)]],
                tolerance: None,
                precision: Precision::Unknown,
                completeness: Completeness::Unverified,
            },
        })),
        order,
    );
    row.layer = LayerId(layer);
    row
}

/// The multi-kind fixture:
///
/// * layer 0 and layer 7 (`ALIGN3D`);
/// * block 0 with member line id 99;
/// * 1: LINE `(0,0,0)-(1,0,0)` on layer 0;
/// * 2: LINE `(0,0,0)-(0,1,0)` on layer 7;
/// * 3: CIRCLE centre `(1,1,0)`, normal +Z, radius 2 on layer 0;
/// * 4: ARC centre `(0,0,0)`, normal +Z, radius 1, start 0, sweep π/2 on layer 7;
/// * 5: INSERT block 0 at `(2,3,4)` on layer 0;
/// * 6: Wire Body3d with one edge `(0,0,0)-(0,0,1)` on layer 7;
/// * 7: LINE `(0,0,0)-(1,0,0)` in paper space (Layout 1) on layer 0.
pub(crate) fn align3d_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(7), "ALIGN3D")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "Sheet1".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: cad_domain::BlockId(0),
        entities: vec![EntityId(99)],
        dynamic_visibility: None,
    })
    .unwrap();
    // The block member entity (id 99) is the block definition's content.
    b.insert_entity(ent(
        99,
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(1.0, 0.0, 0.0),
        },
        0,
    ))
    .unwrap();
    b.insert_entity(ent(
        1,
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(1.0, 0.0, 0.0),
        },
        1,
    ))
    .unwrap();
    let mut line2 = ent(
        2,
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(0.0, 1.0, 0.0),
        },
        2,
    );
    line2.layer = LayerId(7);
    b.insert_entity(line2).unwrap();
    b.insert_entity(ent(
        3,
        SemanticGeometry::Circle {
            center: p3(1.0, 1.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            radius: 2.0,
        },
        3,
    ))
    .unwrap();
    let mut arc = ent(
        4,
        SemanticGeometry::Arc {
            center: p3(0.0, 0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            radius: 1.0,
            start: 0.0,
            sweep: std::f64::consts::FRAC_PI_2,
        },
        4,
    );
    arc.layer = LayerId(7);
    b.insert_entity(arc).unwrap();
    b.insert_entity(ent(
        5,
        SemanticGeometry::Insert {
            block: cad_domain::BlockId(0),
            transform: Transform3::translation(p3(2.0, 3.0, 4.0)),
            attributes: Vec::new(),
        },
        5,
    ))
    .unwrap();
    b.insert_entity(body_row(6, 7, 6)).unwrap();
    let mut paper = ent(
        7,
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(1.0, 0.0, 0.0),
        },
        7,
    );
    paper.space = SpaceId::Paper(LayoutId(1));
    b.insert_entity(paper).unwrap();

    (
        application_over(b.finish().unwrap()),
        SessionState::new(DocumentId(1), AppMode::Work),
    )
}

/// A drawing with three LINE entities from the origin to the three world basis
/// vectors (ids 1..=3), so tests can read the linear part of the transform back
/// out as the three transformed basis directions.
pub(crate) fn basis_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (id, end, order) in [
        (1u128, p3(1.0, 0.0, 0.0), 0i64),
        (2, p3(0.0, 1.0, 0.0), 1),
        (3, p3(0.0, 0.0, 1.0), 2),
    ] {
        b.insert_entity(ent(
            id,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end,
            },
            order,
        ))
        .unwrap();
    }
    (
        application_over(b.finish().unwrap()),
        SessionState::new(DocumentId(1), AppMode::Work),
    )
}

/// Wrap a finished drawing in the single-document application fixture.
fn application_over(drawing: cad_db::DrawingDatabase) -> Application {
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        document_with(drawing, DocumentIdentity::Sha256([7u8; 32])),
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    app
}

pub(crate) fn select_ids(session: &mut SessionState, ids: &[u128]) {
    session
        .selection
        .replace(ids.iter().map(|id| ref_of(*id)).collect());
}

pub(crate) fn stored(app: &Application, id: u128) -> DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .cloned()
        .unwrap_or_else(|| panic!("entity {id} is missing"))
}

pub(crate) fn geometry(app: &Application, id: u128) -> SemanticGeometry {
    stored(app, id).geometry
}

pub(crate) fn line_of(app: &Application, id: u128) -> (Point3, Point3) {
    match geometry(app, id) {
        SemanticGeometry::Line { start, end } => (start, end),
        other => panic!("entity {id}: expected a LINE, got {other:?}"),
    }
}

pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

pub(crate) fn assert_invalid_code(error: CadError, code: &str) {
    match error {
        CadError::InvalidInput(message) => assert!(
            message.starts_with(code),
            "expected refusal starting with {code}, got {message}"
        ),
        other => panic!("expected InvalidInput {code}, got {other:?}"),
    }
}

/// The four points that turn a source `[p1, p2, p3]` into a destination triangle
/// with the same side lengths, rotated 180° about the shared first edge.
pub(crate) fn mirror_order_dests() -> [Point3; 3] {
    [p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0), p3(0.0, -1.0, 0.0)]
}

/// The arc start point reconstructed from the stored parameters, using the
/// same arbitrary-axis convention as the geometry engine's arc parameterisation.
pub(crate) fn arc_start_point(center: Point3, normal: Point3, radius: f64, start: f64) -> Point3 {
    let n = {
        let len = normal.x.hypot(normal.y).hypot(normal.z);
        p3(normal.x / len, normal.y / len, normal.z / len)
    };
    let raw = if n.x.abs() < 1.0 / 64.0 && n.y.abs() < 1.0 / 64.0 {
        p3(0.0, 1.0, 0.0).cross(n)
    } else {
        p3(0.0, 0.0, 1.0).cross(n)
    };
    let length = raw.x.hypot(raw.y).hypot(raw.z);
    let ax = if length < 1e-24 {
        p3(1.0, 0.0, 0.0)
    } else {
        p3(raw.x / length, raw.y / length, raw.z / length)
    };
    let ay_raw = n.cross(ax);
    let ay_len = ay_raw.x.hypot(ay_raw.y).hypot(ay_raw.z);
    let ay = p3(ay_raw.x / ay_len, ay_raw.y / ay_len, ay_raw.z / ay_len);
    p3(
        center.x + radius * (ax.x * start.cos() + ay.x * start.sin()),
        center.y + radius * (ax.y * start.cos() + ay.y * start.sin()),
        center.z + radius * (ax.z * start.cos() + ay.z * start.sin()),
    )
}

/// A tiny extension trait so the fixture can write `a.cross(b)` for directions.
trait Cross {
    fn cross(self, other: Point3) -> Point3;
}

impl Cross for Point3 {
    fn cross(self, other: Point3) -> Point3 {
        p3(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }
}
