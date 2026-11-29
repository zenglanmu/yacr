#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn txt2mtxt_keeps_a_first_source_wrap_width() {
    let mut source = text_entity(1, "wide", p3(0.0, 0.0, 0.0), 0.0, 0, "AcDbMText");
    if let SemanticGeometry::Text { wrap_width, .. } = &mut source.geometry {
        *wrap_width = Some(12.5);
    }
    let (mut app, mut session) = app_with(vec![source]);
    select(&mut session, &[1]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Txt2MText,
        CommandPayload::None,
    )
    .expect("a single source still becomes one MTEXT");
    let combined = entity(&app, outcome.objects[0].0).unwrap();
    let SemanticGeometry::Text { wrap_width, .. } = combined.geometry else {
        panic!("expected Text");
    };
    assert_eq!(wrap_width, Some(12.5));
}
#[test]
pub(crate) fn txt2mtxt_refuses_the_whole_selection_for_every_unsupported_target() {
    // Mixed Text + LINE.
    let (mut app, mut session) = app_with(vec![
        text_entity(1, "a", p3(0.0, 0.0, 0.0), 0.0, 0, "AcDbText"),
        line_entity(2, 1),
    ]);
    select(&mut session, &[1, 2]);
    let before_revision = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Txt2MText,
        CommandPayload::None,
    )
    .expect_err("a mixed selection is refused");
    assert_unsupported(error, "txt2mtxt.unsupported");
    assert_eq!(revision(&app), before_revision, "no revision bump");
    assert_eq!(undo_depth(&app), 0, "no transaction");
    assert!(entity(&app, 1).is_some() && entity(&app, 2).is_some());

    // A block-instance member / sub-element ref.
    let (mut app, mut session) = app_with(vec![text_entity(
        1,
        "a",
        p3(0.0, 0.0, 0.0),
        0.0,
        0,
        "AcDbText",
    )]);
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(1),
        instance: InstancePath(vec![EntityId(9)]),
        sub_element: None,
    }]);
    let before_revision = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Txt2MText,
        CommandPayload::None,
    )
    .expect_err("a block member is refused");
    assert_invalid(error, "txt2mtxt.not_addressable");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);

    // Empty selection.
    let (mut app, mut session) = app_with(vec![]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Txt2MText,
        CommandPayload::None,
    )
    .expect_err("an empty selection is refused");
    assert_invalid(error, "txt2mtxt.needs_selection");

    // Paper space is addressable but outside v1.
    let mut paper = text_entity(1, "p", p3(0.0, 0.0, 0.0), 0.0, 0, "AcDbText");
    paper.space = SpaceId::Paper(LayoutId(2));
    let (mut app, mut session) = app_with(vec![paper]);
    select(&mut session, &[1]);
    let before_revision = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Txt2MText,
        CommandPayload::None,
    )
    .expect_err("paper space is unsupported in v1");
    assert_unsupported(error, "txt2mtxt.unsupported");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn txt2mtxt_refuses_a_viewer_session() {
    let (mut app, mut viewer) = build(
        vec![text_entity(1, "a", p3(0.0, 0.0, 0.0), 0.0, 0, "AcDbText")],
        AppMode::Viewer,
    );
    let error = execute(
        &mut app,
        &mut viewer,
        CommandId::Txt2MText,
        CommandPayload::None,
    )
    .expect_err("Viewer cannot combine text");
    assert!(matches!(error, CadError::PermissionDenied));
}
