#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_viewer_restore_with_a_different_soften_value_is_refused() {
    let (mut app, mut session) =
        super::super::soften::app_with(vec![super::super::soften::body(7)]);
    super::super::soften::select(&mut app, &mut session, &[7]);
    soften(&mut app, &mut session, 30.0).expect("soften 30");
    scene(&mut app, &mut session, SceneCommand::Save("Soft".into())).expect("save");
    soften(&mut app, &mut session, 45.0).expect("soften 45");
    let before = revision(&app);
    session.switch_mode(AppMode::Viewer).expect("Viewer");
    assert!(matches!(
        scene(&mut app, &mut session, SceneCommand::Restore("Soft".into())).unwrap_err(),
        CadError::PermissionDenied
    ));
    assert_eq!(soften_of(&app, EntityId(7)), Some(45.0));
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn a_scene_without_an_explicit_soften_clears_the_later_value() {
    let (mut app, mut session) =
        super::super::soften::app_with(vec![super::super::soften::body(7)]);
    super::super::soften::select(&mut app, &mut session, &[7]);
    scene(&mut app, &mut session, SceneCommand::Save("Plain".into())).expect("save");
    let saved = scenes(&app);
    let row = saved.resolve("Plain").expect("row");
    assert!(row.soften.is_none(), "no explicit value at save");
    assert_eq!(
        row.soften_cleared,
        Some(vec![EntityId(7)]),
        "the body is recorded for clearing"
    );
    soften(&mut app, &mut session, 45.0).expect("soften 45");
    let before = revision(&app);
    scene(
        &mut app,
        &mut session,
        SceneCommand::Restore("Plain".into()),
    )
    .expect("restore");
    assert_eq!(soften_of(&app, EntityId(7)), None, "restore clears it");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert_eq!(soften_of(&app, EntityId(7)), Some(45.0));
}
#[test]
pub(crate) fn a_scene_captures_and_restores_hidden_top_level_entities() {
    let (mut app, mut session) = application_with_bounds(point(0.0, 0.0), point(1.0, 1.0));
    let entity = EntityId(1);
    session.hidden_entities.insert(SelectionRef {
        document: DocumentId(1),
        entity,
        instance: InstancePath::default(),
        sub_element: None,
    });
    scene(&mut app, &mut session, SceneCommand::Save("Hidden".into())).expect("save");
    let saved = scenes(&app);
    assert_eq!(
        saved.resolve("Hidden").expect("row").hidden.as_deref(),
        Some([entity].as_slice())
    );

    // A nested-instance hide has no scene row form: it must survive the
    // top-level replacement rather than be silently cleared.
    let nested = SelectionRef {
        document: DocumentId(1),
        entity: EntityId(2),
        instance: InstancePath(vec![EntityId(1)]),
        sub_element: None,
    };
    session.hidden_entities.clear();
    session.hidden_entities.insert(nested.clone());
    let before = revision(&app);
    scene(
        &mut app,
        &mut session,
        SceneCommand::Restore("Hidden".into()),
    )
    .expect("restore");
    assert_eq!(revision(&app), before, "a hidden restore is session-only");
    assert!(session.hidden_entities.refs().iter().any(|reference| {
        reference.entity == entity
            && reference.instance.0.is_empty()
            && reference.sub_element.is_none()
    }));
    assert!(
        session.hidden_entities.contains(&nested),
        "a nested-instance hide is not representable and must be preserved"
    );
}
#[test]
pub(crate) fn an_empty_hidden_capture_clears_the_session_hidden_set_on_restore() {
    let (mut app, mut session) = application_with_bounds(point(0.0, 0.0), point(1.0, 1.0));
    scene(
        &mut app,
        &mut session,
        SceneCommand::Save("All visible".into()),
    )
    .expect("save");
    let entity = EntityId(1);
    session.hidden_entities.insert(SelectionRef {
        document: DocumentId(1),
        entity,
        instance: InstancePath::default(),
        sub_element: None,
    });
    scene(
        &mut app,
        &mut session,
        SceneCommand::Restore("All visible".into()),
    )
    .expect("restore");
    assert!(
        session.hidden_entities.is_empty(),
        "a saved empty capture is not the same as an old scene that never captured hidden state"
    );
}
