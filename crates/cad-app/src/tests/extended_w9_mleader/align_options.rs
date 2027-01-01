//! R63 `MLEADERALIGN` options: the bounded `DISTRIBUTE` and `COLUMN` forms.
//!
//! `DISTRIBUTE [pitch]` spreads the selected annotation text X positions evenly
//! between the leftmost and rightmost existing text X (or at the typed pitch
//! from the leftmost one); `COLUMN <count> <pitch>` arranges them on a grid of
//! `count` columns at the typed pitch. Both keep each leader's arrowhead vertex
//! anchored and translate the rest of the annotation rigidly, stage every edit
//! in one transaction / one undo step, and are declared no-ops
//! (`mleaderalign.unchanged`, nothing written) when every text already sits at
//! its target. Every refusal is named and writes nothing.
#![allow(unused_imports, unused_macros)]
use super::*;

fn run(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}

fn align(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::MLeaderAlign),
        payload,
    )
}

fn entity_of(app: &Application, id: u128) -> DbEntity {
    model_entities(app)
        .into_iter()
        .find(|entity| entity.id.0 == id)
        .unwrap_or_else(|| panic!("leader {id} exists"))
}

fn text_is(app: &Application, id: u128, x: f64, y: f64) {
    let location = leader_of(&entity_of(app, id)).text().location;
    assert!(
        approx(location.x, x) && approx(location.y, y),
        "leader {id} text is ({}, {}), expected ({x}, {y})",
        location.x,
        location.y
    );
}

fn arrow_of(app: &Application, id: u128) -> Point3 {
    leader_of(&entity_of(app, id)).lines()[0].points[0]
}

fn points_of(app: &Application, id: u128) -> Vec<Point3> {
    leader_of(&entity_of(app, id)).lines()[0].points.clone()
}

fn landing_of(app: &Application, id: u128) -> Point3 {
    leader_of(&entity_of(app, id)).roots()[0].landing_point
}

fn assert_point(actual: Point3, x: f64, y: f64) {
    assert!(
        approx(actual.x, x) && approx(actual.y, y),
        "point is ({}, {}), expected ({x}, {y})",
        actual.x,
        actual.y
    );
}

fn distribute(
    app: &mut Application,
    session: &mut SessionState,
    spacing: Option<f64>,
) -> CadResult<CommandOutcome> {
    align(
        app,
        session,
        align_payload(MLeaderAlignMode::Distribute, spacing),
    )
}

#[test]
pub(crate) fn mleaderalign_distribute_spaces_the_text_x_between_the_extremes() {
    let (mut app, mut session) = app_with(vec![
        leader(
            1,
            "A",
            p3(10.0, 30.0, 0.0),
            p3(0.0, 30.0, 0.0),
            p3(9.0, 30.0, 0.0),
        ),
        leader(
            2,
            "B",
            p3(25.0, 20.0, 0.0),
            p3(18.0, 20.0, 0.0),
            p3(24.0, 20.0, 0.0),
        ),
        leader(
            3,
            "C",
            p3(50.0, 10.0, 0.0),
            p3(42.0, 10.0, 0.0),
            p3(49.0, 10.0, 0.0),
        ),
    ]);
    select(&mut session, &[1, 2, 3]);
    let before = revision(&app);
    let outcome =
        distribute(&mut app, &mut session, None).expect("MLEADERALIGN DISTRIBUTE is admitted");
    // Only the middle text moved: the extreme texts anchor the span (10..50 ->
    // 10, 30, 50).
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mleaderalign.applied"));
    text_is(&app, 1, 10.0, 30.0);
    text_is(&app, 2, 30.0, 20.0);
    text_is(&app, 3, 50.0, 10.0);
    // The arrow (first leader vertex) stays put; the rest of the annotation
    // translates with the text so the leader stays connected.
    assert_point(arrow_of(&app, 1), 0.0, 30.0);
    assert_point(arrow_of(&app, 2), 18.0, 20.0);
    assert_point(arrow_of(&app, 3), 42.0, 10.0);
    assert_point(points_of(&app, 2)[1], 29.0, 20.0);
    assert_point(landing_of(&app, 2), 30.0, 20.0);
    assert_point(points_of(&app, 1)[1], 9.0, 30.0);
    assert_point(points_of(&app, 3)[1], 49.0, 10.0);

    // One undo step returns every moved text; redo reapplies the distribution.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo is admitted");
    text_is(&app, 2, 25.0, 20.0);
    assert_point(arrow_of(&app, 2), 18.0, 20.0);
    assert_eq!(undo_depth(&app), 0);
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo is admitted");
    text_is(&app, 2, 30.0, 20.0);
    assert_eq!(undo_depth(&app), 1);
}

#[test]
pub(crate) fn mleaderalign_distribute_honours_a_typed_pitch_regardless_of_selection_order() {
    let (mut app, mut session) = app_with(vec![
        leader(
            1,
            "A",
            p3(10.0, 30.0, 0.0),
            p3(2.0, 30.0, 0.0),
            p3(9.0, 30.0, 0.0),
        ),
        leader(
            2,
            "B",
            p3(20.0, 20.0, 0.0),
            p3(14.0, 20.0, 0.0),
            p3(19.0, 20.0, 0.0),
        ),
        leader(
            3,
            "C",
            p3(35.0, 10.0, 0.0),
            p3(28.0, 10.0, 0.0),
            p3(34.0, 10.0, 0.0),
        ),
    ]);
    // The selection order is deliberately not left-to-right: DISTRIBUTE orders
    // by the existing text X, so the leftmost text anchors and rank follows X.
    select(&mut session, &[3, 1, 2]);
    let outcome = distribute(&mut app, &mut session, Some(7.0))
        .expect("MLEADERALIGN DISTRIBUTE 7 is admitted");
    assert_eq!(outcome.objects.len(), 2);
    text_is(&app, 1, 10.0, 30.0);
    text_is(&app, 2, 17.0, 20.0);
    text_is(&app, 3, 24.0, 10.0);
    // Y is kept; the arrow stays fixed and the annotation translates rigidly.
    assert_point(arrow_of(&app, 2), 14.0, 20.0);
    assert_point(points_of(&app, 2)[1], 16.0, 20.0);
    assert_point(landing_of(&app, 2), 17.0, 20.0);
    assert_point(arrow_of(&app, 3), 28.0, 10.0);
    assert_point(points_of(&app, 3)[1], 23.0, 10.0);
    assert_point(landing_of(&app, 3), 24.0, 10.0);
}

#[test]
pub(crate) fn mleaderalign_distribute_breaks_x_ties_by_selection_order() {
    let (mut app, mut session) = app_with(vec![
        leader(
            1,
            "A",
            p3(10.0, 30.0, 0.0),
            p3(0.0, 30.0, 0.0),
            p3(9.0, 30.0, 0.0),
        ),
        leader(
            2,
            "B",
            p3(10.0, 20.0, 0.0),
            p3(1.0, 20.0, 0.0),
            p3(9.0, 20.0, 0.0),
        ),
        leader(
            3,
            "C",
            p3(20.0, 10.0, 0.0),
            p3(12.0, 10.0, 0.0),
            p3(19.0, 10.0, 0.0),
        ),
    ]);
    // Leaders 2 and 1 both sit at X 10: the one selected first takes rank 0.
    select(&mut session, &[2, 1, 3]);
    distribute(&mut app, &mut session, Some(5.0)).expect("MLEADERALIGN DISTRIBUTE 5 is admitted");
    text_is(&app, 2, 10.0, 20.0);
    text_is(&app, 1, 15.0, 30.0);
    text_is(&app, 3, 20.0, 10.0);
}

#[test]
pub(crate) fn mleaderalign_distribute_is_a_no_op_when_already_even_and_refuses_bad_pitch() {
    let (mut app, mut session) = app_with(vec![
        leader(
            1,
            "A",
            p3(10.0, 30.0, 0.0),
            p3(0.0, 30.0, 0.0),
            p3(9.0, 30.0, 0.0),
        ),
        leader(
            2,
            "B",
            p3(20.0, 20.0, 0.0),
            p3(12.0, 20.0, 0.0),
            p3(19.0, 20.0, 0.0),
        ),
        leader(
            3,
            "C",
            p3(30.0, 10.0, 0.0),
            p3(22.0, 10.0, 0.0),
            p3(29.0, 10.0, 0.0),
        ),
    ]);
    select(&mut session, &[1, 2, 3]);
    let before = revision(&app);
    let outcome = distribute(&mut app, &mut session, None)
        .expect("an already even distribution is a declared no-op");
    assert!(outcome.objects.is_empty(), "no entity is staged");
    assert!(outcome.changes.is_none(), "no ChangeSet is produced");
    assert_eq!(revision(&app), before, "the no-op writes nothing");
    assert_eq!(undo_depth(&app), 0, "the no-op opens no transaction");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mleaderalign.unchanged"));
    for refused in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let error = distribute(&mut app, &mut session, Some(refused))
            .expect_err("a non-positive or non-finite pitch is refused");
        assert!(
            error.to_string().contains("mleaderalign.spacing"),
            "{refused}: {error}"
        );
        assert_eq!(revision(&app), before);
        assert_eq!(undo_depth(&app), 0);
    }
    // Two leaders without a pitch are already at their own extremes.
    let (mut app2, mut session2) = app_with(vec![
        leader(
            1,
            "A",
            p3(10.0, 30.0, 0.0),
            p3(0.0, 30.0, 0.0),
            p3(9.0, 30.0, 0.0),
        ),
        leader(
            2,
            "B",
            p3(50.0, 20.0, 0.0),
            p3(42.0, 20.0, 0.0),
            p3(49.0, 20.0, 0.0),
        ),
    ]);
    select(&mut session2, &[1, 2]);
    let before2 = revision(&app2);
    let outcome2 = distribute(&mut app2, &mut session2, None)
        .expect("two leaders are the two endpoints of the span");
    assert!(outcome2
        .diagnostics
        .iter()
        .any(|row| row.code == "mleaderalign.unchanged"));
    assert_eq!(revision(&app2), before2);
    assert_eq!(undo_depth(&app2), 0);
    // A typed pitch that is already satisfied is the same declared no-op.
    let (mut app3, mut session3) = app_with(vec![
        leader(
            1,
            "A",
            p3(10.0, 30.0, 0.0),
            p3(0.0, 30.0, 0.0),
            p3(9.0, 30.0, 0.0),
        ),
        leader(
            2,
            "B",
            p3(17.0, 20.0, 0.0),
            p3(12.0, 20.0, 0.0),
            p3(16.0, 20.0, 0.0),
        ),
        leader(
            3,
            "C",
            p3(24.0, 10.0, 0.0),
            p3(20.0, 10.0, 0.0),
            p3(23.0, 10.0, 0.0),
        ),
    ]);
    select(&mut session3, &[1, 2, 3]);
    let before3 = revision(&app3);
    let outcome3 = distribute(&mut app3, &mut session3, Some(7.0))
        .expect("an already spaced distribution is a declared no-op");
    assert!(outcome3
        .diagnostics
        .iter()
        .any(|row| row.code == "mleaderalign.unchanged"));
    assert_eq!(revision(&app3), before3);
    assert_eq!(undo_depth(&app3), 0);
}

#[test]
pub(crate) fn mleaderalign_distribute_refuses_overflowing_targets_without_writing() {
    let (mut app, mut session) = app_with(vec![
        leader(
            1,
            "A",
            p3(1.0, 30.0, 0.0),
            p3(0.0, 30.0, 0.0),
            p3(0.5, 30.0, 0.0),
        ),
        leader(
            2,
            "B",
            p3(2.0, 20.0, 0.0),
            p3(0.0, 20.0, 0.0),
            p3(1.0, 20.0, 0.0),
        ),
        leader(
            3,
            "C",
            p3(3.0, 10.0, 0.0),
            p3(0.0, 10.0, 0.0),
            p3(2.0, 10.0, 0.0),
        ),
    ]);
    select(&mut session, &[1, 2, 3]);
    let before = revision(&app);
    // rank 2 would need 2 * 1e308, which is not a finite f64.
    let error = distribute(&mut app, &mut session, Some(1e308))
        .expect_err("an overflowing distributed coordinate is refused");
    assert!(
        error.to_string().contains("mleaderalign.spacing"),
        "{error}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}

#[test]
pub(crate) fn mleaderalign_column_arranges_the_texts_on_a_grid() {
    let (mut app, mut session) = app_with(vec![
        leader(
            1,
            "A",
            p3(10.0, 30.0, 0.0),
            p3(0.0, 30.0, 0.0),
            p3(9.0, 30.0, 0.0),
        ),
        leader(
            2,
            "B",
            p3(20.0, 20.0, 0.0),
            p3(15.0, 20.0, 0.0),
            p3(19.0, 20.0, 0.0),
        ),
        leader(
            3,
            "C",
            p3(30.0, 10.0, 0.0),
            p3(25.0, 10.0, 0.0),
            p3(29.0, 10.0, 0.0),
        ),
        leader(
            4,
            "D",
            p3(40.0, 0.0, 0.0),
            p3(35.0, 0.0, 0.0),
            p3(39.0, 0.0, 0.0),
        ),
    ]);
    select(&mut session, &[1, 2, 3, 4]);
    let before = revision(&app);
    let outcome = align(&mut app, &mut session, column_payload(2, Some(15.0)))
        .expect("MLEADERALIGN COLUMN 2 15 is admitted");
    // Grid: anchor (min X 10, max Y 30), columns left-to-right, rows top-to-
    // bottom, so texts 1..4 land in the ranked cells:
    //   1 -> (10, 30) unchanged, 2 -> (25, 30), 3 -> (10, 15), 4 -> (25, 15).
    assert_eq!(outcome.objects.len(), 3);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mleaderalign.applied"));
    text_is(&app, 1, 10.0, 30.0);
    text_is(&app, 2, 25.0, 30.0);
    text_is(&app, 3, 10.0, 15.0);
    text_is(&app, 4, 25.0, 15.0);
    // Every arrowhead vertex stays on its original point; the dogleg vertex and
    // the root landing translate with the text, keeping the leader connected.
    assert_point(arrow_of(&app, 1), 0.0, 30.0);
    assert_point(arrow_of(&app, 2), 15.0, 20.0);
    assert_point(arrow_of(&app, 3), 25.0, 10.0);
    assert_point(arrow_of(&app, 4), 35.0, 0.0);
    assert_point(points_of(&app, 1)[1], 9.0, 30.0);
    assert_point(points_of(&app, 2)[1], 24.0, 30.0);
    assert_point(landing_of(&app, 2), 25.0, 30.0);
    assert_point(points_of(&app, 3)[1], 9.0, 15.0);
    assert_point(landing_of(&app, 3), 10.0, 15.0);
    assert_point(points_of(&app, 4)[1], 24.0, 15.0);
    assert_point(landing_of(&app, 4), 25.0, 15.0);

    // One undo step returns every moved text; redo reapplies the grid.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo is admitted");
    text_is(&app, 2, 20.0, 20.0);
    text_is(&app, 3, 30.0, 10.0);
    text_is(&app, 4, 40.0, 0.0);
    assert_point(arrow_of(&app, 2), 15.0, 20.0);
    assert_eq!(undo_depth(&app), 0);
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo is admitted");
    text_is(&app, 2, 25.0, 30.0);
    text_is(&app, 3, 10.0, 15.0);
    text_is(&app, 4, 25.0, 15.0);
    assert_eq!(undo_depth(&app), 1);
}

#[test]
pub(crate) fn mleaderalign_column_orders_by_text_y_and_breaks_ties_by_selection_order() {
    let (mut app, mut session) = app_with(vec![
        leader(
            1,
            "A",
            p3(50.0, 10.0, 0.0),
            p3(45.0, 10.0, 0.0),
            p3(49.0, 10.0, 0.0),
        ),
        leader(
            2,
            "B",
            p3(40.0, 20.0, 0.0),
            p3(32.0, 20.0, 0.0),
            p3(39.0, 20.0, 0.0),
        ),
        leader(
            3,
            "C",
            p3(30.0, 30.0, 0.0),
            p3(20.0, 30.0, 0.0),
            p3(29.0, 30.0, 0.0),
        ),
        leader(
            4,
            "D",
            p3(20.0, 20.0, 0.0),
            p3(10.0, 20.0, 0.0),
            p3(19.0, 20.0, 0.0),
        ),
    ]);
    // Leaders 4 and 2 tie at Y 20; 4 is selected before 2, so it takes the
    // earlier rank. The top-to-bottom order is 3 (Y 30), 4, 2, 1 (Y 10).
    select(&mut session, &[1, 4, 3, 2]);
    align(&mut app, &mut session, column_payload(2, Some(10.0)))
        .expect("MLEADERALIGN COLUMN 2 10 is admitted");
    // Anchor (min X 20, max Y 30):
    //   3 -> (20, 30), 4 -> (30, 30), 2 -> (20, 20), 1 -> (30, 20).
    text_is(&app, 3, 20.0, 30.0);
    text_is(&app, 4, 30.0, 30.0);
    text_is(&app, 2, 20.0, 20.0);
    text_is(&app, 1, 30.0, 20.0);
    // Arrows stay fixed while the annotation follows the grid.
    assert_point(arrow_of(&app, 3), 20.0, 30.0);
    assert_point(arrow_of(&app, 4), 10.0, 20.0);
    assert_point(arrow_of(&app, 2), 32.0, 20.0);
    assert_point(arrow_of(&app, 1), 45.0, 10.0);
}

#[test]
pub(crate) fn mleaderalign_column_count_one_and_count_equal_to_the_selection_bound_the_grid() {
    // `COLUMN <n> <pitch>` with count == n lays a single row: every leader gets
    // its own column, ranks left-to-right in top-to-bottom order.
    let (mut app, mut session) = app_with(vec![
        leader(
            1,
            "A",
            p3(5.0, 30.0, 0.0),
            p3(0.0, 30.0, 0.0),
            p3(4.0, 30.0, 0.0),
        ),
        leader(
            2,
            "B",
            p3(6.0, 20.0, 0.0),
            p3(1.0, 20.0, 0.0),
            p3(5.0, 20.0, 0.0),
        ),
        leader(
            3,
            "C",
            p3(7.0, 10.0, 0.0),
            p3(2.0, 10.0, 0.0),
            p3(6.0, 10.0, 0.0),
        ),
    ]);
    select(&mut session, &[1, 2, 3]);
    align(&mut app, &mut session, column_payload(3, Some(12.0)))
        .expect("MLEADERALIGN COLUMN 3 12 is admitted");
    text_is(&app, 1, 5.0, 30.0);
    text_is(&app, 2, 17.0, 30.0);
    text_is(&app, 3, 29.0, 30.0);
    assert_point(arrow_of(&app, 2), 1.0, 20.0);
    assert_point(arrow_of(&app, 3), 2.0, 10.0);

    // Count 1 lays a single column: the texts share the minimum X and step down
    // from the topmost Y by the pitch.
    let (mut app2, mut session2) = app_with(vec![
        leader(
            1,
            "A",
            p3(5.0, 30.0, 0.0),
            p3(0.0, 30.0, 0.0),
            p3(4.0, 30.0, 0.0),
        ),
        leader(
            2,
            "B",
            p3(6.0, 20.0, 0.0),
            p3(1.0, 20.0, 0.0),
            p3(5.0, 20.0, 0.0),
        ),
        leader(
            3,
            "C",
            p3(7.0, 10.0, 0.0),
            p3(2.0, 10.0, 0.0),
            p3(6.0, 10.0, 0.0),
        ),
    ]);
    select(&mut session2, &[1, 2, 3]);
    align(&mut app2, &mut session2, column_payload(1, Some(8.0)))
        .expect("MLEADERALIGN COLUMN 1 8 is admitted");
    text_is(&app2, 1, 5.0, 30.0);
    text_is(&app2, 2, 5.0, 22.0);
    text_is(&app2, 3, 5.0, 14.0);
}

#[test]
pub(crate) fn mleaderalign_column_is_a_no_op_when_the_grid_already_matches() {
    let (mut app, mut session) = app_with(vec![
        leader(
            1,
            "A",
            p3(10.0, 30.0, 0.0),
            p3(0.0, 30.0, 0.0),
            p3(9.0, 30.0, 0.0),
        ),
        leader(
            2,
            "B",
            p3(25.0, 30.0, 0.0),
            p3(18.0, 30.0, 0.0),
            p3(24.0, 30.0, 0.0),
        ),
        leader(
            3,
            "C",
            p3(10.0, 15.0, 0.0),
            p3(2.0, 15.0, 0.0),
            p3(9.0, 15.0, 0.0),
        ),
        leader(
            4,
            "D",
            p3(25.0, 15.0, 0.0),
            p3(18.0, 15.0, 0.0),
            p3(24.0, 15.0, 0.0),
        ),
    ]);
    select(&mut session, &[1, 2, 3, 4]);
    let before = revision(&app);
    let outcome = align(&mut app, &mut session, column_payload(2, Some(15.0)))
        .expect("an already matching grid is a declared no-op");
    assert!(outcome.objects.is_empty());
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mleaderalign.unchanged"));
}

#[test]
pub(crate) fn mleaderalign_column_refuses_bad_count_pitch_and_payload_shape() {
    let (mut app, mut session) = app_with(vec![
        leader(
            1,
            "A",
            p3(10.0, 30.0, 0.0),
            p3(0.0, 30.0, 0.0),
            p3(9.0, 30.0, 0.0),
        ),
        leader(
            2,
            "B",
            p3(20.0, 20.0, 0.0),
            p3(15.0, 20.0, 0.0),
            p3(19.0, 20.0, 0.0),
        ),
        leader(
            3,
            "C",
            p3(30.0, 10.0, 0.0),
            p3(25.0, 10.0, 0.0),
            p3(29.0, 10.0, 0.0),
        ),
        leader(
            4,
            "D",
            p3(40.0, 0.0, 0.0),
            p3(35.0, 0.0, 0.0),
            p3(39.0, 0.0, 0.0),
        ),
    ]);
    select(&mut session, &[1, 2, 3, 4]);
    let before = revision(&app);
    for (columns, spacing, code) in [
        (0usize, Some(15.0), "mleaderalign.column_count"),
        (5, Some(15.0), "mleaderalign.column_count"),
        (2, None, "mleaderalign.spacing"),
        (2, Some(0.0), "mleaderalign.spacing"),
        (2, Some(-15.0), "mleaderalign.spacing"),
        (2, Some(f64::NAN), "mleaderalign.spacing"),
        (2, Some(f64::INFINITY), "mleaderalign.spacing"),
    ] {
        let error = align(&mut app, &mut session, column_payload(columns, spacing))
            .expect_err("an unusable column count or pitch is refused");
        assert!(
            error.to_string().contains(code),
            "columns {columns}, spacing {spacing:?}: {error}"
        );
        assert_eq!(revision(&app), before, "the refusal writes nothing");
        assert_eq!(undo_depth(&app), 0, "and opens no transaction");
    }
    // COLUMN without a count, and a non-COLUMN mode carrying a count, are
    // payload-integrity refusals (never a silent default).
    let missing_count = CommandPayload::MLeaderAlign(Box::new(MLeaderAlignCommand {
        mode: MLeaderAlignMode::Column,
        spacing: Some(15.0),
        columns: None,
    }));
    let error = align(&mut app, &mut session, missing_count)
        .expect_err("COLUMN without a count is refused");
    assert!(
        error.to_string().contains("mleaderalign.column_count"),
        "{error}"
    );
    for mode in [
        MLeaderAlignMode::Left,
        MLeaderAlignMode::Right,
        MLeaderAlignMode::Center,
        MLeaderAlignMode::Distribute,
    ] {
        let stray_count = CommandPayload::MLeaderAlign(Box::new(MLeaderAlignCommand {
            mode,
            spacing: None,
            columns: Some(2),
        }));
        let error = align(&mut app, &mut session, stray_count)
            .expect_err("a column count outside COLUMN is refused");
        assert!(
            error.to_string().contains("mleaderalign.payload"),
            "{mode:?}: {error}"
        );
    }
    assert_eq!(revision(&app), before, "every refusal wrote nothing");
    assert_eq!(undo_depth(&app), 0);
}

#[test]
pub(crate) fn mleaderalign_options_reuse_the_selection_and_addressability_refusals() {
    // Fewer than two selected leaders: `selection`, for both new modes.
    let (mut app, mut session) = app_with(vec![leader(
        1,
        "A",
        p3(10.0, 5.0, 0.0),
        p3(0.0, 5.0, 0.0),
        p3(9.0, 5.0, 0.0),
    )]);
    // An empty selection is the same `selection` refusal.
    let before = revision(&app);
    let error = distribute(&mut app, &mut session, None).expect_err("no leader to distribute");
    assert!(
        error.to_string().contains("mleaderalign.selection"),
        "{error}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    select(&mut session, &[1]);
    let error = distribute(&mut app, &mut session, None).expect_err("one leader cannot distribute");
    assert!(
        error.to_string().contains("mleaderalign.selection"),
        "{error}"
    );
    let error = align(&mut app, &mut session, column_payload(1, Some(5.0)))
        .expect_err("one leader cannot form a column grid");
    assert!(
        error.to_string().contains("mleaderalign.selection"),
        "{error}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    // A non-MULTILEADER in the selection.
    let (mut app, mut session) = app_with(vec![
        leader(
            1,
            "A",
            p3(10.0, 5.0, 0.0),
            p3(0.0, 5.0, 0.0),
            p3(9.0, 5.0, 0.0),
        ),
        line(2, p3(0.0, 0.0, 0.0), p3(5.0, 0.0, 0.0)),
    ]);
    select(&mut session, &[1, 2]);
    let before = revision(&app);
    let error = distribute(&mut app, &mut session, None).expect_err("a LINE is not a MULTILEADER");
    assert!(
        error.to_string().contains("mleaderalign.not_mleader"),
        "{error}"
    );
    let error = align(&mut app, &mut session, column_payload(1, Some(5.0)))
        .expect_err("a LINE is not a MULTILEADER");
    assert!(
        error.to_string().contains("mleaderalign.not_mleader"),
        "{error}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    // A paper-space leader (model-space-only edit).
    let mut paper = leader(
        2,
        "B",
        p3(30.0, 5.0, 0.0),
        p3(22.0, 5.0, 0.0),
        p3(29.0, 5.0, 0.0),
    );
    paper.space = SpaceId::Paper(LayoutId(1));
    let (mut app, mut session) = app_with_paper_layout(vec![
        leader(
            1,
            "A",
            p3(10.0, 5.0, 0.0),
            p3(0.0, 5.0, 0.0),
            p3(9.0, 5.0, 0.0),
        ),
        paper,
    ]);
    select(&mut session, &[1, 2]);
    let before = revision(&app);
    let error = distribute(&mut app, &mut session, None).expect_err("paper space is refused");
    assert!(error.to_string().contains("mleaderalign.space"), "{error}");
    let error = align(&mut app, &mut session, column_payload(1, Some(5.0)))
        .expect_err("paper space is refused");
    assert!(error.to_string().contains("mleaderalign.space"), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    // A selection ref read through a block instance path (a block member).
    let (mut app, mut session) = app_with(vec![
        leader(
            1,
            "A",
            p3(10.0, 5.0, 0.0),
            p3(0.0, 5.0, 0.0),
            p3(9.0, 5.0, 0.0),
        ),
        leader(
            2,
            "B",
            p3(30.0, 5.0, 0.0),
            p3(22.0, 5.0, 0.0),
            p3(29.0, 5.0, 0.0),
        ),
    ]);
    session.selection = SelectionSet::from_refs([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(1),
        instance: InstancePath(vec![EntityId(2)]),
        sub_element: None,
    }]);
    let before = revision(&app);
    let error = distribute(&mut app, &mut session, None).expect_err("a block member is refused");
    assert!(
        error.to_string().contains("mleaderalign.not_addressable"),
        "{error}"
    );
    let error = align(&mut app, &mut session, column_payload(1, Some(5.0)))
        .expect_err("a block member is refused");
    assert!(
        error.to_string().contains("mleaderalign.not_addressable"),
        "{error}"
    );

    // A sub-element ref and a ref from another document are refused the same way.
    session.selection = SelectionSet::from_refs([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(1),
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: "face:0".into(),
            topology_revision: Revision(0),
        }),
    }]);
    let error = distribute(&mut app, &mut session, None).expect_err("a sub-element is refused");
    assert!(
        error.to_string().contains("mleaderalign.not_addressable"),
        "{error}"
    );
    session.selection = SelectionSet::from_refs([SelectionRef {
        document: DocumentId(2),
        entity: EntityId(1),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let error = distribute(&mut app, &mut session, None).expect_err("a foreign ref is refused");
    assert!(
        error.to_string().contains("mleaderalign.not_addressable"),
        "{error}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
