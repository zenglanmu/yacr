//! `DRAFTCHECK`: read-only draft analysis of one exact body.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn body(id: u128, exact: BodyExact) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Solid,
            exact,
            display: BodyDisplay {
                mesh: Mesh::default(),
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Analytic,
                completeness: Completeness::Complete,
            },
        })),
        id as i64,
    )
}

fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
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

fn select(session: &mut SessionState, id: u128) {
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DraftCheck,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

#[test]
fn draft_check_flags_the_four_side_faces_of_a_box_against_z() {
    let (mut app, mut session) = app_with(vec![body(
        10,
        BodyExact::Exact(Box::new(super::solids::unit_box())),
    )]);
    select(&mut session, 10);
    let outcome = run(
        &mut app,
        &mut session,
        CommandPayload::DraftCheck(DraftCheckInput {
            axis: "Z".into(),
            min_angle: 1.0,
        }),
    )
    .expect("DRAFTCHECK");
    assert!(outcome.changes.is_none());
    let faces: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "draftcheck.face")
        .collect();
    assert_eq!(faces.len(), 4, "the four side faces have 0 deg draft");
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "draftcheck.summary")
        .expect("summary");
    assert!(summary.message.contains("faces=6"), "{}", summary.message);
    assert!(summary.message.contains("planar=6"), "{}", summary.message);
    assert!(
        summary.message.contains("below_min=4"),
        "{}",
        summary.message
    );
}

#[test]
fn non_planar_faces_are_counted_and_marked_unsupported() {
    let (mut app, mut session) = app_with(vec![body(
        10,
        BodyExact::Exact(Box::new(super::solids::unsupported_surface_body())),
    )]);
    select(&mut session, 10);
    let outcome = run(
        &mut app,
        &mut session,
        CommandPayload::DraftCheck(DraftCheckInput {
            axis: "Z".into(),
            min_angle: 1.0,
        }),
    )
    .expect("DRAFTCHECK");
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "draftcheck.summary")
        .expect("summary");
    assert!(
        summary.message.contains("non_planar=1"),
        "{}",
        summary.message
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "draftcheck.unsupported"));
}

#[test]
fn draft_check_refuses_non_bodies_missing_breps_and_bad_angles() {
    let (mut app, mut session) = app_with(vec![
        ent(
            20,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(1.0, 0.0, 0.0),
            },
            20,
        ),
        body(
            10,
            BodyExact::Unavailable {
                reason: "test".into(),
            },
        ),
    ]);
    let error = run(
        &mut app,
        &mut session,
        CommandPayload::DraftCheck(DraftCheckInput {
            axis: "Z".into(),
            min_angle: 1.0,
        }),
    )
    .expect_err("no selection");
    assert!(
        format!("{error}").contains("draftcheck.selection"),
        "{error}"
    );
    select(&mut session, 20);
    let error = run(
        &mut app,
        &mut session,
        CommandPayload::DraftCheck(DraftCheckInput {
            axis: "Z".into(),
            min_angle: 1.0,
        }),
    )
    .expect_err("a LINE is not a body");
    assert!(
        format!("{error}").contains("draftcheck.not_body"),
        "{error}"
    );
    select(&mut session, 10);
    let error = run(
        &mut app,
        &mut session,
        CommandPayload::DraftCheck(DraftCheckInput {
            axis: "Z".into(),
            min_angle: 1.0,
        }),
    )
    .expect_err("no exact B-Rep");
    assert!(
        format!("{error}").contains("draftcheck.no_exact"),
        "{error}"
    );
    let error = run(
        &mut app,
        &mut session,
        CommandPayload::DraftCheck(DraftCheckInput {
            axis: "Z".into(),
            min_angle: 91.0,
        }),
    )
    .expect_err("out-of-range minimum");
    assert!(format!("{error}").contains("draftcheck.angle"), "{error}");
}
