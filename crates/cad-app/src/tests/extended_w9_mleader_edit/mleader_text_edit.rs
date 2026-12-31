//! `MLEADEREDIT TEXT <text…>` — the annotation-content edit of P1.
//!
//! The action writes the same stored string the `TEXTEDIT` MULTILEADER path
//! writes (one `MultiLeaderGeometry::with_text` owner, which rebuilds the
//! derived display), in one transaction / one undo step. Every refusal is named
//! and writes nothing: the revision and the undo depth are asserted unchanged.
#![allow(unused_imports, unused_macros)]
use super::*;

/// The display's annotation strings (the derived `Text` children).
pub(crate) fn leader_display_texts(leader: &MultiLeaderGeometry) -> Vec<String> {
    leader
        .display()
        .iter()
        .filter_map(|child| match child {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// Create one leader through the real `MLEADER` creation path and return its
/// entity id.
pub(crate) fn create_leader(
    app: &mut Application,
    session: &mut SessionState,
    text: &str,
    content: Option<MLeaderContentSpec>,
) -> u128 {
    let outcome = execute(
        app,
        session,
        CommandId::MLeader,
        CommandPayload::MLeader {
            arrow: p3(0.0, 0.0, 0.0),
            landing: p3(10.0, 2.0, 0.0),
            bends: None,
            text: text.into(),
            style_name: None,
            dogleg_length: None,
            dogleg_angle: None,
            attachment: None,
            text_angle: None,
            path_type: None,
            content,
        },
    )
    .expect("the creation path admits the leader");
    outcome.objects[0].0
}

#[test]
pub(crate) fn mleaderedit_text_replaces_the_annotation_and_rebuilds_the_display_in_one_undo_step() {
    let (mut app, mut session) = fixture_leader();
    select(&mut session, &[1]);
    let before = the_leader(&app);
    let rev = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MLeaderEdit),
        edit_payload(MLeaderEditAction::SetText {
            text: "Ground floor".into(),
        }),
    )
    .expect("TEXT is admitted");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(revision(&app), Revision(rev.0 + 1), "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mleaderedit.applied" && row.message.contains("TEXT")));

    let leader = the_leader(&app);
    assert_eq!(leader.text().string, "Ground floor");
    assert_eq!(
        leader_display_texts(&leader),
        vec!["Ground floor".to_string()],
        "the derived display is rebuilt from the new string"
    );
    // Only the string changed: everything else is carried over unchanged.
    assert_eq!(leader.override_mask(), before.override_mask());
    assert_eq!(leader.style(), before.style());
    assert_eq!(leader.style_name(), before.style_name());
    assert_eq!(leader.text().width, before.text().width);
    assert_eq!(leader.text().location, before.text().location);
    assert_eq!(leader.text().rotation, before.text().rotation);
    assert_eq!(leader.text().height, before.text().height);
    assert_eq!(
        leader.text().attachment_point,
        before.text().attachment_point
    );
    assert_eq!(leader.text().left_attachment, before.text().left_attachment);
    assert_eq!(leader.roots(), before.roots());
    assert_eq!(leader.lines(), before.lines());

    // Undo restores the string and the derived display in one step.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo is admitted");
    let undone = the_leader(&app);
    assert_eq!(undone.text().string, "A");
    assert_eq!(
        leader_display_texts(&undone),
        vec!["A".to_string()],
        "the display follows the undo too"
    );
}

#[test]
pub(crate) fn mleaderedit_text_converts_line_breaks_like_the_shared_text_policy() {
    let (mut app, mut session) = fixture_leader();
    select(&mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MLeaderEdit),
        edit_payload(MLeaderEditAction::SetText {
            text: "A\r\nB\rC\nD".into(),
        }),
    )
    .expect("a multiline draft is admitted");
    let leader = the_leader(&app);
    assert_eq!(leader.text().string, "A\\PB\\PC\\PD");
    assert_eq!(
        leader_display_texts(&leader),
        vec!["A\\PB\\PC\\PD".to_string()]
    );
}

#[test]
pub(crate) fn mleaderedit_text_refuses_an_empty_or_too_long_string_by_name() {
    let (mut app, mut session) = fixture_leader();
    select(&mut session, &[1]);
    let rev = revision(&app);
    for draft in ["", "   ", "\n"] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::MLeaderEdit),
            edit_payload(MLeaderEditAction::SetText { text: draft.into() }),
        )
        .expect_err("an empty annotation is refused");
        assert!(
            error.to_string().contains("mleaderedit.text"),
            "{draft:?}: {error}"
        );
        assert_eq!(revision(&app), rev, "{draft:?}: nothing written");
        assert_eq!(undo_depth(&app), 0, "{draft:?}: no transaction opened");
    }
    let too_long = "x".repeat(crate::MAX_TOOL_TEXT_CHARS + 1);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MLeaderEdit),
        edit_payload(MLeaderEditAction::SetText { text: too_long }),
    )
    .expect_err("an over-long annotation is refused");
    assert!(
        error.to_string().contains("mleaderedit.text_too_long"),
        "{error}"
    );
    assert_eq!(revision(&app), rev);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(the_leader(&app).text().string, "A");
}

#[test]
pub(crate) fn mleaderedit_text_no_ops_when_the_leader_already_stores_the_string() {
    let (mut app, mut session) = fixture_leader();
    select(&mut session, &[1]);
    let rev = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MLeaderEdit),
        edit_payload(MLeaderEditAction::SetText { text: "A".into() }),
    )
    .expect("the no-op report is admitted");
    assert!(outcome.changes.is_none(), "no transaction for a no-op");
    assert_eq!(revision(&app), rev);
    assert_eq!(undo_depth(&app), 0);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "mleaderedit.unchanged"));
}

#[test]
pub(crate) fn mleaderedit_text_refuses_non_text_content_by_name_and_writes_nothing() {
    let (mut app, mut session) = app_with(Vec::new());
    let content_less = create_leader(&mut app, &mut session, "", None);
    let tolerance = create_leader(
        &mut app,
        &mut session,
        "|0.05|A|B",
        Some(MLeaderContentSpec::Tolerance),
    );
    let rev = revision(&app);
    let depth = undo_depth(&app);
    for id in [content_less, tolerance] {
        select(&mut session, &[id]);
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::MLeaderEdit),
            edit_payload(MLeaderEditAction::SetText { text: "New".into() }),
        )
        .expect_err("non-text content is refused by name");
        assert!(error.to_string().contains("mleaderedit.content"), "{error}");
        assert_eq!(revision(&app), rev, "the refusal wrote nothing");
        assert_eq!(undo_depth(&app), depth, "and opened no transaction");
    }
    // The content-less leader keeps its empty string and the tolerance frame
    // keeps its own text: neither was rewritten.
    let leaders: Vec<MultiLeaderGeometry> = model_entities(&app)
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::MultiLeader(leader) => Some(leader.as_ref().clone()),
            _ => None,
        })
        .collect();
    assert_eq!(leaders.len(), 2);
    assert!(
        leaders
            .iter()
            .any(|leader| *leader.content() == MLeaderContent::None
                && leader.text().string.is_empty())
    );
    assert!(leaders
        .iter()
        .any(|leader| matches!(leader.content(), MLeaderContent::Tolerance(tolerance) if tolerance.text == "|0.05|A|B")));
}

#[test]
pub(crate) fn mleaderedit_text_is_all_or_nothing_across_the_selection() {
    let (mut app, mut session) = app_with(Vec::new());
    let text_leader = create_leader(&mut app, &mut session, "Old", None);
    let content_less = create_leader(&mut app, &mut session, "", None);
    select(&mut session, &[text_leader, content_less]);
    let rev = revision(&app);
    // The two fixture creations above already recorded one undo step each; a
    // refusal must not add another one.
    let undo_before = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MLeaderEdit),
        edit_payload(MLeaderEditAction::SetText { text: "New".into() }),
    )
    .expect_err("one non-text leader refuses the whole selection");
    assert!(error.to_string().contains("mleaderedit.content"), "{error}");
    assert_eq!(
        revision(&app),
        rev,
        "nothing was staged for any selected leader"
    );
    assert_eq!(
        undo_depth(&app),
        undo_before,
        "the refusal opened no transaction"
    );
    let leaders: Vec<MultiLeaderGeometry> = model_entities(&app)
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::MultiLeader(leader) => Some(leader.as_ref().clone()),
            _ => None,
        })
        .collect();
    assert!(leaders.iter().any(|leader| leader.text().string == "Old"));
    assert!(leaders.iter().all(|leader| leader.text().string != "New"));
}

#[test]
pub(crate) fn mleaderedit_text_refuses_a_viewer_session_and_an_empty_selection_without_writing() {
    // Viewer mode: the command needs Work mode, so it is refused before any
    // precheck or write.
    let (mut app, mut session) = fixture_leader();
    select(&mut session, &[1]);
    session.switch_mode(AppMode::Viewer).unwrap();
    let rev = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MLeaderEdit),
        edit_payload(MLeaderEditAction::SetText { text: "B".into() }),
    )
    .expect_err("a Viewer session cannot edit the leader");
    assert!(
        matches!(
            error,
            CadError::PermissionDenied | CadError::InvalidInput(_)
        ),
        "{error:?}"
    );
    assert_eq!(revision(&app), rev);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(the_leader(&app).text().string, "A");

    // No selection: the named `mleaderedit.selection` refusal.
    let (mut app, mut session) = fixture_leader();
    let rev = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MLeaderEdit),
        edit_payload(MLeaderEditAction::SetText { text: "B".into() }),
    )
    .expect_err("no selected leader");
    assert!(
        error.to_string().contains("mleaderedit.selection"),
        "{error}"
    );
    assert_eq!(revision(&app), rev);
    assert_eq!(undo_depth(&app), 0);
}
