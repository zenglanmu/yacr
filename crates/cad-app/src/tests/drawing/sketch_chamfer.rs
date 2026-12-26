//! `SKETCHCHAMFER <distance> [<distance2>]` contract tests: 2D chamfer of one
//! corner of two model-space LINEs (shared endpoints and general extension
//! corners), its single transaction / undo step, the selection-order d1/d2
//! assignment and every named refusal.

use super::draw2_batch::{ent, entity, p3, ref_of, revision, select, undo, undo_depth};
use super::*;
use crate::SketchChamferInput;
use cad_domain::{InstancePath, SubElementId, Transform3};

fn build_with_layers(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "1")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let drawing = builder.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([3u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}

fn two_line_app(
    first: (Point3, Point3),
    second: (Point3, Point3),
    orders: (i64, i64),
) -> (Application, SessionState) {
    let (app, mut session) = build_with_layers(vec![
        ent(
            1,
            SemanticGeometry::Line {
                start: first.0,
                end: first.1,
            },
            orders.0,
        ),
        ent(
            2,
            SemanticGeometry::Line {
                start: second.0,
                end: second.1,
            },
            orders.1,
        ),
    ]);
    select(&mut session, &[1, 2]);
    (app, session)
}

fn right_angle_app() -> (Application, SessionState) {
    two_line_app(
        (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(10.0, 0.0, 0.0), p3(10.0, 10.0, 0.0)),
        (5, 7),
    )
}

pub(super) fn exec_sketch_chamfer(
    app: &mut Application,
    session: &mut SessionState,
    first: f64,
    second: f64,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::SketchChamfer,
            CommandPayload::SketchChamfer(SketchChamferInput { first, second }),
        ),
    )
}

fn assert_point(actual: Point3, expected: Point3) {
    assert!(
        (actual.x - expected.x).abs() < 1e-9
            && (actual.y - expected.y).abs() < 1e-9
            && (actual.z - expected.z).abs() < 1e-9,
        "expected {expected:?}, got {actual:?}"
    );
}

fn assert_line(app: &Application, id: u128, start: Point3, end: Point3) {
    match entity(app, id).geometry {
        SemanticGeometry::Line {
            start: actual_start,
            end: actual_end,
        } => {
            assert_point(actual_start, start);
            assert_point(actual_end, end);
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
}

pub(super) fn assert_refused(
    app: &mut Application,
    session: &mut SessionState,
    first: f64,
    second: f64,
    code: &str,
) {
    let before = revision(app);
    let depth = undo_depth(app);
    let count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let error = exec_sketch_chamfer(app, session, first, second).expect_err("must be refused");
    let text = error.to_string();
    assert!(text.contains(code), "expected {code}, got {text}");
    assert_eq!(
        revision(app),
        before,
        "a refusal must not bump the revision"
    );
    assert_eq!(undo_depth(app), depth, "a refusal must not record undo");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        count,
        "a refusal must not add or remove entities"
    );
}

#[test]
fn sketch_chamfer_cuts_a_right_angle_symmetrically_in_one_undo() {
    let (mut app, mut session) = right_angle_app();
    let before = revision(&app);
    let outcome = exec_sketch_chamfer(&mut app, &mut session, 2.0, 2.0).unwrap();
    let changes = outcome.changes.expect("change set");
    assert_eq!(changes.after.0, before.0 + 1, "one revision bump");
    assert_eq!(
        changes.changes.len(),
        3,
        "two line updates and one chamfer line insert"
    );
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(outcome.objects.len(), 3);
    assert_eq!(outcome.objects[0].0, 1);
    assert_eq!(outcome.objects[1].0, 2);
    assert_eq!(
        outcome.objects[2].0, 3,
        "the new chamfer line gets the next entity id"
    );
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "sketchchamfer.applied");
    assert!(
        outcome.diagnostics[0].message.contains("d1=2")
            && outcome.diagnostics[0].message.contains("d2=2"),
        "the applied diagnostic carries both distances: {}",
        outcome.diagnostics[0].message
    );

    assert_line(&app, 1, p3(0.0, 0.0, 0.0), p3(8.0, 0.0, 0.0));
    assert_line(&app, 2, p3(10.0, 2.0, 0.0), p3(10.0, 10.0, 0.0));
    let chamfer = entity(&app, 3);
    assert_eq!(chamfer.layer, LayerId(0));
    assert_eq!(chamfer.space, SpaceId::Model);
    assert_eq!(chamfer.draw_order, 8, "new max draw order + 1");
    assert_eq!(chamfer.object.type_key, "AcDbLine");
    assert_line(&app, 3, p3(8.0, 0.0, 0.0), p3(10.0, 2.0, 0.0));

    undo(&mut app, &mut session);
    assert_eq!(undo_depth(&app), 0);
    assert_line(&app, 1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    assert_line(&app, 2, p3(10.0, 0.0, 0.0), p3(10.0, 10.0, 0.0));
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(3))
            .is_none(),
        "one undo removes the chamfer line"
    );
}

#[test]
fn sketch_chamfer_uses_the_two_distances_in_selection_order() {
    let (mut app, mut session) = right_angle_app();
    exec_sketch_chamfer(&mut app, &mut session, 1.0, 3.0).unwrap();
    assert_line(&app, 1, p3(0.0, 0.0, 0.0), p3(9.0, 0.0, 0.0));
    assert_line(&app, 2, p3(10.0, 3.0, 0.0), p3(10.0, 10.0, 0.0));
    assert_line(&app, 3, p3(9.0, 0.0, 0.0), p3(10.0, 3.0, 0.0));

    // The selection order is the `session.selection.refs()` order: reversing it
    // swaps which line owns the first distance.
    let (mut app, mut session) = right_angle_app();
    select(&mut session, &[2, 1]);
    exec_sketch_chamfer(&mut app, &mut session, 1.0, 3.0).unwrap();
    assert_line(&app, 2, p3(10.0, 1.0, 0.0), p3(10.0, 10.0, 0.0));
    assert_line(&app, 1, p3(0.0, 0.0, 0.0), p3(7.0, 0.0, 0.0));
    assert_line(&app, 3, p3(10.0, 1.0, 0.0), p3(7.0, 0.0, 0.0));
}

#[test]
fn sketch_chamfer_trims_the_shared_endpoint_only_when_it_is_the_start() {
    // Both shared corners are at the start of the stored segment; the other
    // endpoints keep their order and coordinates.
    let (mut app, mut session) = two_line_app(
        (p3(10.0, 0.0, 0.0), p3(0.0, 0.0, 0.0)),
        (p3(10.0, 10.0, 0.0), p3(10.0, 0.0, 0.0)),
        (0, 1),
    );
    exec_sketch_chamfer(&mut app, &mut session, 2.0, 2.0).unwrap();
    assert_line(&app, 1, p3(8.0, 0.0, 0.0), p3(0.0, 0.0, 0.0));
    assert_line(&app, 2, p3(10.0, 10.0, 0.0), p3(10.0, 2.0, 0.0));
    assert_line(&app, 3, p3(8.0, 0.0, 0.0), p3(10.0, 2.0, 0.0));
}

#[test]
fn sketch_chamfer_handles_sixty_and_one_hundred_twenty_degree_corners() {
    let sqrt3 = 3.0_f64.sqrt();

    let theta = std::f64::consts::FRAC_PI_3;
    let b = p3(10.0 * theta.cos(), 10.0 * theta.sin(), 0.0);
    let (mut app, mut session) = two_line_app(
        (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(0.0, 0.0, 0.0), b),
        (0, 1),
    );
    exec_sketch_chamfer(&mut app, &mut session, 2.0, 2.0).unwrap();
    assert_line(&app, 1, p3(2.0, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    assert_line(&app, 2, p3(1.0, sqrt3, 0.0), b);
    assert_line(&app, 3, p3(2.0, 0.0, 0.0), p3(1.0, sqrt3, 0.0));

    let theta = 2.0 * std::f64::consts::PI / 3.0;
    let b = p3(10.0 * theta.cos(), 10.0 * theta.sin(), 0.0);
    let (mut app, mut session) = two_line_app(
        (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(0.0, 0.0, 0.0), b),
        (0, 1),
    );
    exec_sketch_chamfer(&mut app, &mut session, 2.0, 2.0).unwrap();
    assert_line(&app, 1, p3(2.0, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    assert_line(&app, 2, p3(-1.0, sqrt3, 0.0), b);
    assert_line(&app, 3, p3(2.0, 0.0, 0.0), p3(-1.0, sqrt3, 0.0));
}

#[test]
fn sketch_chamfer_refuses_a_bad_selection_without_writing() {
    let (mut app, mut session) = right_angle_app();
    select(&mut session, &[]);
    assert_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.selection");
    select(&mut session, &[1]);
    assert_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.selection");
    session
        .selection
        .replace(vec![ref_of(1), ref_of(2), ref_of(3)]);
    assert_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.selection");
    session.selection.replace(vec![ref_of(1), ref_of(1)]);
    assert_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.selection");
    let mut other_document = ref_of(1);
    other_document.document = DocumentId(2);
    session.selection.replace(vec![other_document, ref_of(2)]);
    assert_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.selection");
    session.selection.replace(vec![ref_of(1), ref_of(99)]);
    assert_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.selection");
}

#[test]
fn sketch_chamfer_refuses_non_line_geometry_with_the_selection_code() {
    let geometries = vec![
        SemanticGeometry::Circle {
            center: p3(5.0, 5.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            radius: 1.0,
        },
        SemanticGeometry::Arc {
            center: p3(5.0, 5.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            radius: 1.0,
            start: 0.0,
            sweep: 1.0,
        },
        SemanticGeometry::Point(p3(5.0, 5.0, 0.0)),
        SemanticGeometry::Polyline {
            points: vec![p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)],
            bulges: vec![0.0, 0.0],
            closed: false,
            width: 0.0,
        },
        SemanticGeometry::Insert {
            block: cad_domain::BlockId(0),
            transform: Transform3::translation(p3(0.0, 0.0, 0.0)),
            attributes: Vec::new(),
        },
    ];
    for (index, geometry) in geometries.into_iter().enumerate() {
        let (mut app, mut session) = build_with_layers(vec![
            ent(
                1,
                SemanticGeometry::Line {
                    start: p3(0.0, 0.0, 0.0),
                    end: p3(10.0, 0.0, 0.0),
                },
                0,
            ),
            ent(2, geometry, 1),
        ]);
        select(&mut session, &[1, 2]);
        let before = revision(&app);
        let error = exec_sketch_chamfer(&mut app, &mut session, 2.0, 2.0)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("sketchchamfer.selection"),
            "case {index}: expected sketchchamfer.selection, got {error}"
        );
        assert_eq!(revision(&app), before, "case {index}");
        assert_eq!(undo_depth(&app), 0, "case {index}");
    }
}

#[test]
fn sketch_chamfer_refuses_non_addressable_block_and_sub_element_refs() {
    let (mut app, mut session) = right_angle_app();
    let mut member = ref_of(1);
    member.instance = InstancePath(vec![EntityId(9)]);
    session.selection.replace(vec![member, ref_of(2)]);
    assert_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.selection");

    let mut sub = ref_of(1);
    sub.sub_element = Some(SubElementId {
        source_key: "edge".into(),
        topology_revision: Revision(0),
    });
    session.selection.replace(vec![sub, ref_of(2)]);
    assert_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.selection");
}

#[test]
fn sketch_chamfer_refuses_geometry_that_has_no_chamferable_corner() {
    // Parallel but distinct supporting lines: the infinite lines never meet.
    let (mut app, mut session) = two_line_app(
        (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(0.0, 5.0, 0.0), p3(10.0, 5.0, 0.0)),
        (0, 1),
    );
    assert_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.parallel");

    // Same direction from the shared corner.
    let (mut app, mut session) = two_line_app(
        (p3(10.0, 0.0, 0.0), p3(0.0, 0.0, 0.0)),
        (p3(10.0, 0.0, 0.0), p3(5.0, 0.0, 0.0)),
        (0, 1),
    );
    assert_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.collinear");

    // Opposite directions (π) from the shared corner.
    let (mut app, mut session) = two_line_app(
        (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(10.0, 0.0, 0.0), p3(20.0, 0.0, 0.0)),
        (0, 1),
    );
    assert_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.collinear");

    let (mut app, mut session) = two_line_app(
        (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(10.0, 0.0, 1.0), p3(10.0, 10.0, 1.0)),
        (0, 1),
    );
    assert_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.plane");

    let (mut app, mut session) = right_angle_app();
    for (first, second) in [
        (0.0, 2.0),
        (-3.0, 2.0),
        (f64::NAN, 2.0),
        (f64::INFINITY, 2.0),
        (f64::NEG_INFINITY, 2.0),
        (2.0, 0.0),
        (2.0, -3.0),
        (2.0, f64::NAN),
        (2.0, f64::INFINITY),
        (2.0, f64::NEG_INFINITY),
    ] {
        assert_refused(
            &mut app,
            &mut session,
            first,
            second,
            "sketchchamfer.distance",
        );
    }
    for (first, second) in [
        (10.0, 2.0),
        (2.0, 10.0),
        (10.0, 10.0),
        (11.0, 2.0),
        (2.0, 11.0),
    ] {
        assert_refused(
            &mut app,
            &mut session,
            first,
            second,
            "sketchchamfer.too_large",
        );
    }
}

#[test]
fn sketch_chamfer_refuses_mixed_layers_without_writing() {
    let mut second = ent(
        2,
        SemanticGeometry::Line {
            start: p3(10.0, 0.0, 0.0),
            end: p3(10.0, 10.0, 0.0),
        },
        1,
    );
    second.layer = LayerId(1);
    let (mut app, mut session) = build_with_layers(vec![
        ent(
            1,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(10.0, 0.0, 0.0),
            },
            0,
        ),
        second,
    ]);
    select(&mut session, &[1, 2]);
    assert_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.layer");
}

#[test]
fn sketch_chamfer_refuses_viewer_mode_without_writing() {
    let (mut app, mut session) = right_angle_app();
    session.switch_mode(AppMode::Viewer).unwrap();
    let before = revision(&app);
    let error = exec_sketch_chamfer(&mut app, &mut session, 2.0, 2.0).unwrap_err();
    assert!(
        matches!(error, CadError::PermissionDenied),
        "Viewer must be refused, got {error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
