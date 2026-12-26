//! `SKETCHFILLET <radius>` contract tests: 2D rounding of one corner of two
//! model-space LINEs (shared endpoints and general extension corners), its
//! single transaction / undo step and every named refusal.

use super::draw2_batch::{ent, entity, p3, ref_of, revision, select, undo, undo_depth};
use super::*;
use cad_domain::{InstancePath, SubElementId, Transform3};

pub(super) fn build_with_layers(entities: Vec<DbEntity>) -> (Application, SessionState) {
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

pub(super) fn two_line_app(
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

pub(super) fn exec_sketch_fillet(
    app: &mut Application,
    session: &mut SessionState,
    radius: f64,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::SketchFillet,
            CommandPayload::SketchFillet(radius),
        ),
    )
}

pub(super) fn assert_point(actual: Point3, expected: Point3) {
    assert!(
        (actual.x - expected.x).abs() < 1e-9
            && (actual.y - expected.y).abs() < 1e-9
            && (actual.z - expected.z).abs() < 1e-9,
        "expected {expected:?}, got {actual:?}"
    );
}

pub(super) fn assert_line(app: &Application, id: u128, start: Point3, end: Point3) {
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

pub(super) fn arc_of(app: &Application, id: u128) -> (Point3, Point3, f64, f64, f64) {
    match entity(app, id).geometry {
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => (center, normal, radius, start, sweep),
        other => panic!("expected an ARC, got {other:?}"),
    }
}

pub(super) fn assert_refused(
    app: &mut Application,
    session: &mut SessionState,
    radius: f64,
    code: &str,
) {
    let before = revision(app);
    let depth = undo_depth(app);
    let count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let error = exec_sketch_fillet(app, session, radius).expect_err("must be refused");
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
fn sketch_fillet_rounds_a_right_angle_in_one_undo() {
    let (mut app, mut session) = right_angle_app();
    let before = revision(&app);
    let outcome = exec_sketch_fillet(&mut app, &mut session, 2.0).unwrap();
    let changes = outcome.changes.expect("change set");
    assert_eq!(changes.after.0, before.0 + 1, "one revision bump");
    assert_eq!(
        changes.changes.len(),
        3,
        "two line updates and one arc insert"
    );
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(outcome.objects.len(), 3);
    assert_eq!(outcome.objects[0].0, 1);
    assert_eq!(outcome.objects[1].0, 2);
    assert_eq!(
        outcome.objects[2].0, 3,
        "the new arc gets the next entity id"
    );

    assert_line(&app, 1, p3(0.0, 0.0, 0.0), p3(8.0, 0.0, 0.0));
    assert_line(&app, 2, p3(10.0, 2.0, 0.0), p3(10.0, 10.0, 0.0));
    let arc = entity(&app, 3);
    assert_eq!(arc.layer, LayerId(0));
    assert_eq!(arc.space, SpaceId::Model);
    assert_eq!(arc.draw_order, 8, "new max draw order + 1");
    assert_eq!(arc.object.type_key, "AcDbArc");
    let (center, normal, radius, start, sweep) = arc_of(&app, 3);
    assert_point(center, p3(8.0, 2.0, 0.0));
    assert_point(normal, p3(0.0, 0.0, 1.0));
    assert!((radius - 2.0).abs() < 1e-9);
    assert!(
        (start + std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "{start}"
    );
    assert!(
        (sweep - std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "{sweep}"
    );

    undo(&mut app, &mut session);
    assert_eq!(undo_depth(&app), 0);
    assert_line(&app, 1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    assert_line(&app, 2, p3(10.0, 0.0, 0.0), p3(10.0, 10.0, 0.0));
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(3))
            .is_none(),
        "one undo removes the arc"
    );
}

#[test]
fn sketch_fillet_handles_a_sixty_degree_corner() {
    let theta = std::f64::consts::FRAC_PI_3;
    let b = p3(10.0 * theta.cos(), 10.0 * theta.sin(), 0.0);
    let (mut app, mut session) = two_line_app(
        (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(0.0, 0.0, 0.0), b),
        (0, 1),
    );
    let outcome = exec_sketch_fillet(&mut app, &mut session, 2.0).unwrap();
    let arc_id = outcome.objects[2].0;
    let sqrt3 = 3.0_f64.sqrt();
    assert_line(&app, 1, p3(2.0 * sqrt3, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    assert_line(&app, 2, p3(sqrt3, 3.0, 0.0), b);
    let (center, _normal, radius, start, sweep) = arc_of(&app, arc_id);
    assert_point(center, p3(2.0 * sqrt3, 2.0, 0.0));
    assert!((radius - 2.0).abs() < 1e-9);
    assert!(
        (start + std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "{start}"
    );
    assert!(
        (sweep + 2.0 * std::f64::consts::PI / 3.0).abs() < 1e-9,
        "{sweep}"
    );
}

#[test]
fn sketch_fillet_handles_a_one_hundred_twenty_degree_corner() {
    let theta = 2.0 * std::f64::consts::PI / 3.0;
    let b = p3(10.0 * theta.cos(), 10.0 * theta.sin(), 0.0);
    let (mut app, mut session) = two_line_app(
        (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(0.0, 0.0, 0.0), b),
        (0, 1),
    );
    let outcome = exec_sketch_fillet(&mut app, &mut session, 2.0).unwrap();
    let arc_id = outcome.objects[2].0;
    let sqrt3 = 3.0_f64.sqrt();
    assert_line(&app, 1, p3(2.0 / sqrt3, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    assert_line(&app, 2, p3(-1.0 / sqrt3, 1.0, 0.0), b);
    let (center, _normal, _radius, start, sweep) = arc_of(&app, arc_id);
    assert_point(center, p3(2.0 / sqrt3, 2.0, 0.0));
    assert!(
        (start + std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "{start}"
    );
    assert!((sweep + std::f64::consts::PI / 3.0).abs() < 1e-9, "{sweep}");
}

#[test]
fn sketch_fillet_refuses_a_bad_selection_without_writing() {
    let (mut app, mut session) = right_angle_app();
    select(&mut session, &[]);
    assert_refused(&mut app, &mut session, 2.0, "sketchfillet.selection");
    select(&mut session, &[1]);
    assert_refused(&mut app, &mut session, 2.0, "sketchfillet.selection");
    session
        .selection
        .replace(vec![ref_of(1), ref_of(2), ref_of(3)]);
    assert_refused(&mut app, &mut session, 2.0, "sketchfillet.selection");
    session.selection.replace(vec![ref_of(1), ref_of(1)]);
    assert_refused(&mut app, &mut session, 2.0, "sketchfillet.selection");
    let mut other_document = ref_of(1);
    other_document.document = DocumentId(2);
    session.selection.replace(vec![other_document, ref_of(2)]);
    assert_refused(&mut app, &mut session, 2.0, "sketchfillet.selection");
}

#[test]
fn sketch_fillet_refuses_non_line_geometry_with_the_selection_code() {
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
        let error = exec_sketch_fillet(&mut app, &mut session, 2.0)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("sketchfillet.selection"),
            "case {index}: expected sketchfillet.selection, got {error}"
        );
        assert_eq!(revision(&app), before, "case {index}");
        assert_eq!(undo_depth(&app), 0, "case {index}");
    }
}

#[test]
fn sketch_fillet_refuses_non_addressable_block_and_sub_element_refs() {
    let (mut app, mut session) = right_angle_app();
    let mut member = ref_of(1);
    member.instance = InstancePath(vec![EntityId(9)]);
    session.selection.replace(vec![member, ref_of(2)]);
    assert_refused(&mut app, &mut session, 2.0, "sketchfillet.selection");

    let mut sub = ref_of(1);
    sub.sub_element = Some(SubElementId {
        source_key: "edge".into(),
        topology_revision: Revision(0),
    });
    session.selection.replace(vec![sub, ref_of(2)]);
    assert_refused(&mut app, &mut session, 2.0, "sketchfillet.selection");
}

#[test]
fn sketch_fillet_refuses_geometry_that_has_no_roundable_corner() {
    // Parallel but distinct supporting lines: the infinite lines never meet.
    let (mut app, mut session) = two_line_app(
        (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(0.0, 5.0, 0.0), p3(10.0, 5.0, 0.0)),
        (0, 1),
    );
    assert_refused(&mut app, &mut session, 2.0, "sketchfillet.parallel");

    // Same direction from the shared corner.
    let (mut app, mut session) = two_line_app(
        (p3(10.0, 0.0, 0.0), p3(0.0, 0.0, 0.0)),
        (p3(10.0, 0.0, 0.0), p3(5.0, 0.0, 0.0)),
        (0, 1),
    );
    assert_refused(&mut app, &mut session, 2.0, "sketchfillet.collinear");

    // Opposite directions (π) from the shared corner.
    let (mut app, mut session) = two_line_app(
        (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(10.0, 0.0, 0.0), p3(20.0, 0.0, 0.0)),
        (0, 1),
    );
    assert_refused(&mut app, &mut session, 2.0, "sketchfillet.collinear");

    let (mut app, mut session) = two_line_app(
        (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(10.0, 0.0, 1.0), p3(10.0, 10.0, 1.0)),
        (0, 1),
    );
    assert_refused(&mut app, &mut session, 2.0, "sketchfillet.plane");

    let (mut app, mut session) = right_angle_app();
    for radius in [0.0, -3.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_refused(&mut app, &mut session, radius, "sketchfillet.radius");
    }
    for radius in [10.0, 11.0, 20.0] {
        assert_refused(&mut app, &mut session, radius, "sketchfillet.too_large");
    }
}

#[test]
fn sketch_fillet_refuses_mixed_layers_without_writing() {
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
    assert_refused(&mut app, &mut session, 2.0, "sketchfillet.layer");
}

#[test]
fn sketch_fillet_refuses_viewer_mode_without_writing() {
    let (mut app, mut session) = right_angle_app();
    session.switch_mode(AppMode::Viewer).unwrap();
    let before = revision(&app);
    let error = exec_sketch_fillet(&mut app, &mut session, 2.0).unwrap_err();
    assert!(
        matches!(error, CadError::PermissionDenied),
        "Viewer must be refused, got {error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
