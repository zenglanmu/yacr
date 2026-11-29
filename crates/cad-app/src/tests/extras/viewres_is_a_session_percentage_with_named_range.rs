#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn viewres_is_a_session_percentage_with_named_range_refusals() {
    let (mut app, mut session) = application_with_document();
    let revision = drawing(&app).revision();
    execute(
        &mut app,
        &mut session,
        CommandId::ViewRes,
        CommandPayload::ViewRes(250),
    )
    .expect("VIEWRES is admitted");
    assert_eq!(session.view_extras.viewres_percent, 250);
    assert_eq!(drawing(&app).revision(), revision);
    assert!(!app.can_undo(&DocumentId(1)));
    for percent in [0, 1001] {
        let refused = execute(
            &mut app,
            &mut session,
            CommandId::ViewRes,
            CommandPayload::ViewRes(percent),
        );
        assert!(refused.is_err(), "VIEWRES {percent} is out of range");
    }
}
#[test]
pub(crate) fn wipeoutframe_command_writes_the_same_session_token_as_the_frames_option() {
    // The system-variable spelling and the `WIPEOUT Frames` option are one
    // token: the command stores exactly what the option stores, and nothing is
    // written to the drawing (no revision, no undo entry).
    let (mut app, mut session) = application_with_document();
    let revision = drawing(&app).revision();
    for (frames, value, label) in [
        (WipeoutFrames::Off, 0, "OFF"),
        (WipeoutFrames::DisplayNotPlot, 2, "DISPLAY-NOT-PLOT"),
        (WipeoutFrames::On, 1, "ON"),
    ] {
        let outcome = execute(
            &mut app,
            &mut session,
            CommandId::WipeoutFrame,
            CommandPayload::WipeoutFrame(frames),
        )
        .expect("WIPEOUTFRAME stores the session state");
        assert_eq!(session.drafting_extras.wipeout_frames(), frames);
        assert_eq!(
            session.drafting_extras.wipeout_frames().value(),
            value,
            "the stored numeric WIPEOUTFRAME value"
        );
        let diagnostic = outcome
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "wipeoutframe.value")
            .expect("a stable wipeoutframe.value diagnostic");
        assert!(diagnostic.message.contains(label), "{}", diagnostic.message);
        assert!(diagnostic.message.contains(&value.to_string()));
        assert_eq!(drawing(&app).revision(), revision, "no drawing write");
        assert!(!app.can_undo(&DocumentId(1)), "no undo entry");
    }

    // The payload-less form is the read-only report: it prints the live value
    // and changes nothing.
    session
        .drafting_extras
        .set_wipeout_frames(WipeoutFrames::DisplayNotPlot);
    let report = execute(
        &mut app,
        &mut session,
        CommandId::WipeoutFrame,
        CommandPayload::None,
    )
    .expect("the bare selector reports");
    assert_eq!(
        session.drafting_extras.wipeout_frames(),
        WipeoutFrames::DisplayNotPlot,
        "the report form never mutates the token"
    );
    assert!(report.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "wipeoutframe.value"
            && diagnostic.message.contains("= 2 (DISPLAY-NOT-PLOT)")
    }));

    // A payload that is not this command's own is refused, not treated as a
    // report, and the token survives the refusal.
    let refused = execute(
        &mut app,
        &mut session,
        CommandId::WipeoutFrame,
        CommandPayload::ViewRes(50),
    );
    let error = format!("{}", refused.expect_err("foreign payload is refused"));
    assert!(error.contains("wipeoutframe.invalid_payload"), "{error}");
    assert_eq!(
        session.drafting_extras.wipeout_frames(),
        WipeoutFrames::DisplayNotPlot
    );
}
#[test]
pub(crate) fn wipeoutframe_reads_the_same_token_through_setvar() {
    // `SETVAR WIPEOUTFRAME` is the read half of the same variable, so a change
    // made by the command is what the sysvar report prints.
    let (mut app, mut session) = application_with_document();
    session
        .drafting_extras
        .set_wipeout_frames(WipeoutFrames::Off);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SetVar,
        CommandPayload::SetVar("WIPEOUTFRAME".into()),
    )
    .expect("SETVAR WIPEOUTFRAME is modelled");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "setvar.value"
                && diagnostic.message.contains("= 0")),
        "{:?}",
        outcome.diagnostics
    );
}
#[test]
pub(crate) fn wipeoutframe_is_viewer_legal() {
    // Setting the frame display is session state only, so Viewer mode may do it
    // (the mask creation itself stays Work-only).
    assert!(!CommandId::WipeoutFrame.requires_work_mode());
    assert!(CommandId::Wipeout.requires_work_mode());
}
#[test]
pub(crate) fn linetype_lists_and_sets_the_selection_then_refuses_unknown_names() {
    let (mut app, mut session) = app_with(vec![ent(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        0,
    )]);
    let listed = execute(
        &mut app,
        &mut session,
        CommandId::Linetype,
        CommandPayload::Linetype(LinetypeCommand::List),
    )
    .expect("LINETYPE LIST is admitted");
    assert!(
        listed
            .diagnostics
            .iter()
            .any(|d| d.code == "linetype.list" && d.message.contains("DASHED")),
        "LIST reports the drawing's linetypes"
    );
    assert!(!app.can_undo(&DocumentId(1)));

    session.selection = SelectionSet::from_refs(vec![reference(1)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Linetype,
        CommandPayload::Linetype(LinetypeCommand::Set("DASHED".into())),
    )
    .expect("LINETYPE SET is admitted");
    let attributes = drawing(&app).entity_render_attributes(EntityId(1));
    match attributes.linetype {
        cad_db::EntityLineType::Explicit { ref name, .. } => assert_eq!(name, "DASHED"),
        other => panic!("expected an explicit linetype, got {other:?}"),
    }

    let unknown = execute(
        &mut app,
        &mut session,
        CommandId::Linetype,
        CommandPayload::Linetype(LinetypeCommand::Set("NOPE".into())),
    );
    let error = format!("{}", unknown.expect_err("unknown linetype is refused"));
    assert!(
        error.contains("property.unknown_linetype"),
        "the refusal must be named: {error}"
    );
}
#[test]
pub(crate) fn linetype_set_re_authorizes_work_mode_even_though_list_is_viewer_legal() {
    let (mut app, session) = app_with(vec![ent(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        0,
    )]);
    let mut viewer = SessionState::new(DocumentId(1), AppMode::Viewer);
    viewer.selection = SelectionSet::from_refs(vec![reference(1)]);
    let listed = execute(
        &mut app,
        &mut viewer,
        CommandId::Linetype,
        CommandPayload::Linetype(LinetypeCommand::List),
    );
    assert!(listed.is_ok(), "LIST is read-only and Viewer-legal");
    let refused = execute(
        &mut app,
        &mut viewer,
        CommandId::Linetype,
        CommandPayload::Linetype(LinetypeCommand::Set("DASHED".into())),
    );
    assert!(
        matches!(refused, Err(CadError::PermissionDenied)),
        "SET re-authorizes the work-only property write"
    );
    let _ = session;
}

// ------------------------------------------------- LINETYPE table writes ----
pub(crate) fn linetype_rows(app: &Application) -> Vec<(u128, String, Vec<f64>)> {
    let mut rows: Vec<(u128, String, Vec<f64>)> = drawing(app)
        .linetypes()
        .map(|row| (row.id.0, row.name.clone(), row.pattern.elements.clone()))
        .collect();
    rows.sort_by_key(|(id, _, _)| *id);
    rows
}
pub(crate) fn revision(app: &Application) -> Revision {
    drawing(app).revision()
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
#[test]
pub(crate) fn linetype_create_writes_the_typed_pattern_in_one_undo_step() {
    let (mut app, mut session) = app_with(Vec::new());
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Linetype,
        CommandPayload::Linetype(LinetypeCommand::Create {
            name: "CENTER".into(),
            description: None,
            pattern: vec![2.0, -0.5, 0.5, -0.5],
        }),
    )
    .expect("LINETYPE CREATE is admitted");
    assert_eq!(outcome.diagnostics[0].code, "linetype.created");
    assert_eq!(revision(&app).0, before_revision.0 + 1);
    assert_eq!(undo_depth(&app), before_depth + 1, "one undo step");

    let rows = linetype_rows(&app);
    assert_eq!(rows.len(), 3, "Continuous, DASHED and the created row");
    let (id, _name, elements) = rows
        .iter()
        .find(|(_, name, _)| name == "CENTER")
        .expect("the row exists");
    assert_eq!(*id, 2, "the created row takes max(id) + 1");
    assert_eq!(elements, &vec![2.0, -0.5, 0.5, -0.5]);
    assert_eq!(
        drawing(&app).linetype(LinetypeId(2)).unwrap().pattern.cycle,
        3.5,
        "the cycle is the sum of the absolute lengths"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert!(
        linetype_rows(&app)
            .iter()
            .all(|(_, name, _)| name != "CENTER"),
        "undo removes the row"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();
    assert!(linetype_rows(&app)
        .iter()
        .any(|(_, name, _)| name == "CENTER"));
}
#[test]
pub(crate) fn linetype_create_refuses_a_duplicate_name_and_writes_nothing() {
    let (mut app, mut session) = app_with(Vec::new());
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_rows = linetype_rows(&app);

    // ASCII case-insensitive, exactly like the rename uniqueness rule.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Linetype,
        CommandPayload::Linetype(LinetypeCommand::Create {
            name: "dashed".into(),
            description: None,
            pattern: vec![1.0],
        }),
    )
    .expect_err("DASHED already exists");
    assert!(error.to_string().contains("linetype.exists"), "{error}");

    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_depth);
    assert_eq!(linetype_rows(&app), before_rows);
}
#[test]
pub(crate) fn linetype_create_refuses_a_bad_pattern_and_the_default_name() {
    let (mut app, mut session) = app_with(Vec::new());
    let before_revision = revision(&app);
    let before_rows = linetype_rows(&app);

    for pattern in [Vec::new(), vec![0.0], vec![f64::NAN, 1.0], vec![-1.0, -2.0]] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Linetype,
            CommandPayload::Linetype(LinetypeCommand::Create {
                name: "BROKEN".into(),
                description: None,
                pattern: pattern.clone(),
            }),
        )
        .expect_err("the pattern is not renderable");
        assert!(
            error.to_string().contains("linetype.bad_pattern"),
            "{pattern:?} => {error}"
        );
    }

    let error = execute(
        &mut app,
        &mut session,
        CommandId::Linetype,
        CommandPayload::Linetype(LinetypeCommand::Create {
            name: "Continuous".into(),
            description: None,
            pattern: vec![1.0],
        }),
    )
    .expect_err("Continuous is the drawing default");
    assert!(
        error.to_string().contains("linetype.continuous_reserved"),
        "{error}"
    );

    assert_eq!(revision(&app), before_revision);
    assert_eq!(linetype_rows(&app), before_rows);
}
#[test]
pub(crate) fn linetype_create_refuses_a_description_the_row_cannot_store() {
    let (mut app, mut session) = app_with(Vec::new());
    let before_revision = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Linetype,
        CommandPayload::Linetype(LinetypeCommand::Create {
            name: "NOTED".into(),
            description: Some("dash dot".into()),
            pattern: vec![1.0, -0.5],
        }),
    )
    .expect_err("the row has no description column");
    assert!(
        error
            .to_string()
            .contains("linetype.description_not_modelled"),
        "{error}"
    );
    assert_eq!(revision(&app), before_revision);
    assert!(linetype_rows(&app)
        .iter()
        .all(|(_, name, _)| name != "NOTED"));

    // An empty description is the same as none.
    execute(
        &mut app,
        &mut session,
        CommandId::Linetype,
        CommandPayload::Linetype(LinetypeCommand::Create {
            name: "NOTED".into(),
            description: Some("  ".into()),
            pattern: vec![1.0, -0.5],
        }),
    )
    .expect("a blank description is not a value to lose");
}
