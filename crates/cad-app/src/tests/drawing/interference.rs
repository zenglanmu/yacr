//! `INTERFERENCECHECK`: bounded AABB screening of two bodies/meshes.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn cube(id: u128, min: f64, max: f64) -> DbEntity {
    let mut mesh = Mesh::default();
    for z in [min, max] {
        for y in [min, max] {
            for x in [min, max] {
                mesh.vertices.push(p3(x, y, z));
            }
        }
    }
    ent(id, SemanticGeometry::Mesh(mesh), id as i64)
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

fn select(session: &mut SessionState, ids: &[u128]) {
    let refs: Vec<SelectionRef> = ids
        .iter()
        .map(|id| SelectionRef {
            document: DocumentId(1),
            entity: EntityId(*id),
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect();
    session.selection.replace(refs);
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
            id: CommandId::InterferenceCheck,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

#[test]
fn disjoint_aabbs_are_reported_as_proof_of_no_interference() {
    let (mut app, mut session) = app_with(vec![cube(10, 0.0, 1.0), cube(20, 2.0, 3.0)]);
    select(&mut session, &[10, 20]);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("INTERFERENCECHECK");
    assert!(outcome.changes.is_none(), "the check writes nothing");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.none"));
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.candidate"));
}

#[test]
fn overlapping_aabbs_are_only_a_candidate() {
    let (mut app, mut session) = app_with(vec![cube(10, 0.0, 1.0), cube(20, 0.5, 1.5)]);
    select(&mut session, &[10, 20]);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("INTERFERENCECHECK");
    let candidate = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "interference.candidate")
        .expect("candidate");
    assert!(
        candidate
            .message
            .contains("exact boolean interference is NOT IMPLEMENTED"),
        "{}",
        candidate.message
    );
    assert!(
        candidate
            .message
            .contains("min=(0.500000, 0.500000, 0.500000)"),
        "{}",
        candidate.message
    );
}

#[test]
fn the_check_refuses_bad_selections_and_a_payload() {
    let (mut app, mut session) = app_with(vec![
        cube(10, 0.0, 1.0),
        cube(20, 2.0, 3.0),
        ent(
            30,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(1.0, 0.0, 0.0),
            },
            30,
        ),
    ]);
    let error = run(&mut app, &mut session, CommandPayload::None).expect_err("no selection");
    assert!(
        format!("{error}").contains("interference.selection"),
        "{error}"
    );
    select(&mut session, &[10]);
    let error = run(&mut app, &mut session, CommandPayload::None).expect_err("one entity");
    assert!(
        format!("{error}").contains("interference.selection"),
        "{error}"
    );
    // The selection set dedupes, so naming the same row twice arrives as one
    // reference and is refused by the arity rule.
    select(&mut session, &[10, 10]);
    let error = run(&mut app, &mut session, CommandPayload::None).expect_err("deduped selection");
    assert!(
        format!("{error}").contains("interference.selection"),
        "{error}"
    );
    select(&mut session, &[10, 30]);
    let error = run(&mut app, &mut session, CommandPayload::None).expect_err("a LINE is not solid");
    assert!(
        format!("{error}").contains("interference.not_solid"),
        "{error}"
    );
    select(&mut session, &[10, 20]);
    let error = run(&mut app, &mut session, CommandPayload::Points(vec![])).expect_err("payload");
    assert!(
        format!("{error}").contains("interference.invalid_payload"),
        "{error}"
    );
}
