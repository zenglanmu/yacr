#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn align_payload(mode: MLeaderAlignMode, spacing: Option<f64>) -> CommandPayload {
    CommandPayload::MLeaderAlign(Box::new(MLeaderAlignCommand {
        mode,
        spacing,
        columns: None,
    }))
}
pub(crate) fn column_payload(columns: usize, spacing: Option<f64>) -> CommandPayload {
    CommandPayload::MLeaderAlign(Box::new(MLeaderAlignCommand {
        mode: MLeaderAlignMode::Column,
        spacing,
        columns: Some(columns),
    }))
}
#[test]
pub(crate) fn mleaderalign_left_aligns_the_texts_and_keeps_the_arrows() {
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
            p3(20.0, 0.0, 0.0),
            p3(12.0, 0.0, 0.0),
            p3(19.0, 0.0, 0.0),
        ),
    ]);
    select(&mut session, &[1, 2]);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MLeaderAlign,
        align_payload(MLeaderAlignMode::Left, None),
    )
    .expect("MLEADERALIGN is admitted");
    // The leader already on the left column is not rewritten; only the one that
    // moved is staged (one transaction either way).
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mleaderalign.applied"));
    let entities = model_entities(&app);
    let first = leader_of(&entities[0]);
    let second = leader_of(&entities[1]);
    assert!(approx(first.text().location.x, 10.0));
    assert!(approx(first.text().location.y, 5.0));
    assert!(approx(second.text().location.x, 10.0));
    assert!(approx(second.text().location.y, 0.0));
    // The arrow (first leader vertex) is anchored; the rest followed the text.
    assert!(approx(first.lines()[0].points[0].x, 0.0));
    assert!(approx(second.lines()[0].points[0].x, 12.0));
    assert!(approx(second.lines()[0].points[1].x, 9.0));
}
#[test]
pub(crate) fn mleaderalign_centers_and_spaces_the_texts_top_to_bottom() {
    let (mut app, mut session) = app_with(vec![
        leader(
            1,
            "A",
            p3(10.0, 10.0, 0.0),
            p3(0.0, 10.0, 0.0),
            p3(9.0, 10.0, 0.0),
        ),
        leader(
            2,
            "B",
            p3(5.0, 2.0, 0.0),
            p3(0.0, 2.0, 0.0),
            p3(4.0, 2.0, 0.0),
        ),
    ]);
    select(&mut session, &[1, 2]);
    execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MLeaderAlign,
        align_payload(MLeaderAlignMode::Center, Some(4.0)),
    )
    .expect("MLEADERALIGN CENTER 4 is admitted");
    let entities = model_entities(&app);
    assert!(approx(leader_of(&entities[0]).text().location.x, 7.5));
    assert!(approx(leader_of(&entities[0]).text().location.y, 10.0));
    assert!(approx(leader_of(&entities[1]).text().location.x, 7.5));
    assert!(approx(leader_of(&entities[1]).text().location.y, 6.0));
}
#[test]
pub(crate) fn mleaderalign_refuses_a_single_leader_and_a_non_mleader_selection() {
    let (mut app, mut session) = app_with(vec![leader(
        1,
        "A",
        p3(10.0, 5.0, 0.0),
        p3(0.0, 5.0, 0.0),
        p3(9.0, 5.0, 0.0),
    )]);
    select(&mut session, &[1]);
    let error = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MLeaderAlign,
        align_payload(MLeaderAlignMode::Left, None),
    )
    .expect_err("one leader cannot be aligned");
    assert!(
        error.to_string().contains("mleaderalign.selection"),
        "{error}"
    );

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
    let error = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MLeaderAlign,
        align_payload(MLeaderAlignMode::Left, None),
    )
    .expect_err("a LINE is not a MULTILEADER");
    assert!(
        error.to_string().contains("mleaderalign.not_mleader"),
        "{error}"
    );
    assert_eq!(undo_depth(&app), 0);
}

// ---------------------------------------------------------------------------
// MLEADEREDIT
// ---------------------------------------------------------------------------
pub(crate) fn edit_payload(action: MLeaderEditAction) -> CommandPayload {
    CommandPayload::MLeaderEdit(Box::new(MLeaderEditCommand { action }))
}
#[test]
pub(crate) fn mleaderedit_adds_a_leader_line_at_the_typed_arrow() {
    let (mut app, mut session) = app_with(vec![leader(
        1,
        "A",
        p3(10.0, 5.0, 0.0),
        p3(0.0, 5.0, 0.0),
        p3(9.0, 5.0, 0.0),
    )]);
    select(&mut session, &[1]);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MLeaderEdit,
        edit_payload(MLeaderEditAction::Add {
            arrow: p3(0.0, 15.0, 0.0),
        }),
    )
    .expect("MLEADEREDIT ADD is admitted");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let entities = model_entities(&app);
    let leader = leader_of(&entities[0]);
    assert_eq!(leader.lines().len(), 2);
    let added = &leader.lines()[1];
    assert_eq!(added.root_index, 0);
    assert!(approx(added.points[0].y, 15.0));
    // The new line ends on the root's existing dogleg vertex.
    assert!(approx(added.points[1].x, 9.0));
    assert!(approx(added.points[1].y, 5.0));
}
#[test]
pub(crate) fn mleaderedit_removes_one_line_and_refuses_to_empty_a_root() {
    let (mut app, mut session) = app_with(vec![leader(
        1,
        "A",
        p3(10.0, 5.0, 0.0),
        p3(0.0, 5.0, 0.0),
        p3(9.0, 5.0, 0.0),
    )]);
    select(&mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MLeaderEdit,
        edit_payload(MLeaderEditAction::Add {
            arrow: p3(0.0, 15.0, 0.0),
        }),
    )
    .expect("add one line");
    let outcome = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MLeaderEdit,
        edit_payload(MLeaderEditAction::Remove { line_index: 1 }),
    )
    .expect("remove the added line");
    assert_eq!(outcome.objects.len(), 1);
    let entities = model_entities(&app);
    assert_eq!(leader_of(&entities[0]).lines().len(), 1);

    let error = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MLeaderEdit,
        edit_payload(MLeaderEditAction::Remove { line_index: 0 }),
    )
    .expect_err("the last line cannot be removed");
    assert!(
        error.to_string().contains("mleaderedit.last_line"),
        "{error}"
    );
}
/// A leader with two roots, one leader line each.
pub(crate) fn two_root_leader(id: u128) -> DbEntity {
    let mut entity = leader(
        id,
        "A",
        p3(10.0, 5.0, 0.0),
        p3(0.0, 5.0, 0.0),
        p3(9.0, 5.0, 0.0),
    );
    let SemanticGeometry::MultiLeader(existing) = &entity.geometry else {
        panic!("the fixture is a MULTILEADER");
    };
    let mut parts = MultiLeaderParts {
        style: existing.style().clone(),
        style_name: existing.style_name().to_string(),
        override_mask: existing.override_mask(),
        content: existing.content().clone(),
        text: existing.text().clone(),
        roots: existing.roots().to_vec(),
        lines: existing.lines().to_vec(),
        reserved: existing.reserved().clone(),
        plane: existing.plane(),
    };
    parts.roots.push(MLeaderRoot {
        leader_index: 1,
        landing_point: p3(30.0, -5.0, 0.0),
        dogleg_vector: p3(-1.0, 0.0, 0.0),
        dogleg_length: 1.0,
    });
    parts.lines.push(MLeaderLine {
        root_index: 1,
        index: 0,
        points: vec![p3(35.0, -5.0, 0.0), p3(31.0, -5.0, 0.0)],
        path_type: MLeaderPathType::StraightLineSegments,
        override_flags: 0,
        arrowhead_size: 0.5,
        arrowhead_handle: None,
    });
    let (geometry, _) = MultiLeaderGeometry::from_import(parts);
    entity.geometry = SemanticGeometry::MultiLeader(Box::new(geometry));
    entity
}
#[test]
pub(crate) fn mleaderedit_may_empty_a_root_but_never_the_leader() {
    let (mut app, mut session) = app_with(vec![two_root_leader(1)]);
    select(&mut session, &[1]);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MLeaderEdit,
        edit_payload(MLeaderEditAction::Remove { line_index: 0 }),
    )
    .expect("a root's last line may be removed while the leader keeps another");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");

    let entities = model_entities(&app);
    let kept = leader_of(&entities[0]);
    assert_eq!(kept.roots().len(), 2, "the emptied root keeps its record");
    assert_eq!(kept.lines().len(), 1);
    assert_eq!(kept.lines()[0].root_index, 1);
    // The emptied root keeps the landing point and dogleg length it had.
    assert!(approx(kept.roots()[0].landing_point.x, 10.0));
    assert!(approx(kept.roots()[0].dogleg_length, 1.0));

    // The multileader itself cannot be emptied: its last line is refused.
    let error = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MLeaderEdit,
        edit_payload(MLeaderEditAction::Remove { line_index: 0 }),
    )
    .expect_err("a MULTILEADER needs one leader line");
    assert!(
        error.to_string().contains("mleaderedit.last_line"),
        "{error}"
    );
    assert_eq!(
        revision(&app),
        Revision(before.0 + 1),
        "the refusal wrote nothing"
    );
}
// ---------------------------------------------------------------------------
// MLEADERCOLLECT
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn mleadercollect_merges_two_leaders_into_one_annotation() {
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
            p3(20.0, 0.0, 0.0),
            p3(12.0, 0.0, 0.0),
            p3(19.0, 0.0, 0.0),
        ),
    ]);
    select(&mut session, &[1, 2]);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MLeaderCollect,
        CommandPayload::None,
    )
    .expect("MLEADERCOLLECT is admitted");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    let entities = model_entities(&app);
    assert_eq!(entities.len(), 1, "the two sources are consumed");
    let leader = leader_of(&entities[0]);
    assert_eq!(leader.text().string, "A\\PB");
    assert_eq!(leader.roots().len(), 2);
    assert_eq!(leader.lines().len(), 2);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mleadercollect.representation"));
}
#[test]
pub(crate) fn mleadercollect_refuses_a_single_selection() {
    let (mut app, mut session) = app_with(vec![leader(
        1,
        "A",
        p3(10.0, 5.0, 0.0),
        p3(0.0, 5.0, 0.0),
        p3(9.0, 5.0, 0.0),
    )]);
    select(&mut session, &[1]);
    let error = execute(
        &mut app,
        &mut session,
        ExtendedCommandId::MLeaderCollect,
        CommandPayload::None,
    )
    .expect_err("one leader cannot be collected");
    assert!(
        error.to_string().contains("mleadercollect.selection"),
        "{error}"
    );
}

// ---------------------------------------------------------------------------
// TOLERANCE
// ---------------------------------------------------------------------------
pub(crate) fn tolerance_payload(origin: Point3, text: &str) -> CommandPayload {
    CommandPayload::Tolerance(Box::new(ToleranceCommand {
        origin,
        text: text.into(),
    }))
}
