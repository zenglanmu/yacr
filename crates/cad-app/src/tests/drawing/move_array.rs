//! `MOVE` array (`3x`/`3*`/`3/`): leave the original and create `count` spaced
//! copies in one transaction / one undo step.

use super::*;

fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

fn reference(id: EntityId) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: id,
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn line(app: &mut Application, session: &mut SessionState) -> EntityId {
    app.execute(
        session,
        command(
            CommandId::CreateLine,
            CommandPayload::Points(vec![p(0.0, 0.0), p(1.0, 0.0)]),
        ),
    )
    .expect("the line");
    let id = app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .last()
        .expect("the line row")
        .id;
    app.execute(
        session,
        command(
            CommandId::Select,
            CommandPayload::Selection(vec![reference(id)]),
        ),
    )
    .expect("select");
    id
}

fn starts(app: &Application) -> Vec<f64> {
    let mut xs: Vec<f64> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, .. } => Some(start.x),
            _ => None,
        })
        .collect();
    xs.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    xs
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    delta: Point3,
    count: u32,
    mode: u8,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::MoveArray,
            CommandPayload::MoveArray {
                refs: session.selection.refs().to_vec(),
                delta,
                count,
                mode,
            },
        ),
    )
}

#[test]
fn an_external_move_array_keeps_the_original_and_copies_at_each_step() {
    let (mut app, mut session) = application_with_document();
    line(&mut app, &mut session);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = run(&mut app, &mut session, p(2.0, 0.0), 3, 0).expect("external array");
    assert_eq!(outcome.objects.len(), 3, "three copies");
    assert_eq!(starts(&app), vec![0.0, 2.0, 4.0, 6.0]);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision().0,
        before.0 + 1,
        "one revision"
    );
    // One step for the line creation, one for the array.
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 2, "one undo step");
}

#[test]
fn an_internal_move_array_divides_the_span() {
    let (mut app, mut session) = application_with_document();
    line(&mut app, &mut session);
    run(&mut app, &mut session, p(3.0, 0.0), 3, 1).expect("internal array");
    assert_eq!(starts(&app), vec![0.0, 1.0, 2.0, 3.0]);
}

#[test]
fn a_move_array_refuses_a_zero_count_or_an_unknown_mode() {
    let (mut app, mut session) = application_with_document();
    line(&mut app, &mut session);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    for (count, mode) in [(0, 0), (1, 2), (1025, 0)] {
        let error = run(&mut app, &mut session, p(1.0, 0.0), count, mode).expect_err("refused");
        assert!(
            matches!(error, CadError::InvalidInput(ref text) if text.contains("MOVE array")),
            "{error:?}"
        );
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before,
        "refusals write nothing"
    );
    assert_eq!(starts(&app), vec![0.0]);
}
