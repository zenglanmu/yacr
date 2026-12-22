#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn rename_keeps_every_field_moves_nothing_and_undoes_as_one_step() {
    let (mut app, mut session) = application_with_document();
    session
        .view_extras
        .set_visual_style("WIREFRAME")
        .expect("a real style");
    scene(
        &mut app,
        &mut session,
        SceneCommand::Save("Old Name".into()),
    )
    .expect("save");
    scene(&mut app, &mut session, SceneCommand::Save("Other".into())).expect("save");
    let painted = scenes(&app);
    let old = painted
        .resolve("Old Name")
        .cloned()
        .expect("the row exists");

    // The rename must not restore the saved view or touch the session.
    move_camera(&mut app);
    session
        .view_extras
        .set_visual_style("SHADED")
        .expect("a real style");
    let eye = camera_eye(&app);
    let before = revision(&app);
    let depth = app.history[&DocumentId(1)].undo_depth();
    let outcome = scene(
        &mut app,
        &mut session,
        SceneCommand::Rename {
            from: "old name".into(),
            to: "New Name".into(),
        },
    )
    .expect("rename resolves the old row case-insensitively");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(
        app.history[&DocumentId(1)].undo_depth(),
        depth + 1,
        "one undo step"
    );
    assert_eq!(camera_eye(&app), eye, "rename never restores the camera");
    assert_eq!(
        session.view_extras.visual_style.name(),
        "SHADED",
        "rename never touches the style"
    );
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "scene.renamed"
            && diagnostic.message.contains("Old Name")
            && diagnostic.message.contains("New Name")
    }));
    let table = scenes(&app);
    assert!(table.resolve("Old Name").is_none());
    let renamed = table.resolve("new name").cloned().expect("the new row");
    let mut expected = old.clone();
    expected.view.name = "New Name".into();
    assert_eq!(renamed, expected, "every captured field is preserved");
    let names: Vec<&str> = table.scenes().map(|row| row.name()).collect();
    assert_eq!(names, ["New Name", "Other"], "the row keeps its position");

    scene(
        &mut app,
        &mut session,
        SceneCommand::Restore("New Name".into()),
    )
    .expect("the new name restores");
    let error = scene(
        &mut app,
        &mut session,
        SceneCommand::Restore("Old Name".into()),
    )
    .unwrap_err();
    assert!(refusal_text(error).starts_with("scene.unknown:"));

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert_eq!(scenes(&app), painted, "undo restores the exact old table");
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    assert!(scenes(&app).resolve("Old Name").is_none());
    assert_eq!(scenes(&app).resolve("New Name").unwrap().name(), "New Name");
}

#[test]
pub(crate) fn rename_refuses_bad_names_and_conflicts_without_a_write() {
    let (mut app, mut session) = application_with_document();
    scene(&mut app, &mut session, SceneCommand::Save("A".into())).expect("save");
    scene(&mut app, &mut session, SceneCommand::Save("B".into())).expect("save");
    let before = scenes(&app);
    let before_revision = revision(&app);
    let depth = app.history[&DocumentId(1)].undo_depth();

    for (from, to, marker) in [
        ("A", "B", "scene.duplicate_name"),
        ("A", " b ", "scene.duplicate_name"),
        ("missing", "C", "scene.unknown"),
        ("A", "bad\nname", "scene.invalid_view"),
        ("A", "", "scene.name_required"),
        ("", "C", "scene.name_required"),
    ] {
        let error = scene(
            &mut app,
            &mut session,
            SceneCommand::Rename {
                from: from.into(),
                to: to.into(),
            },
        )
        .unwrap_err();
        assert!(
            refusal_text(error).starts_with(marker),
            "{from:?} -> {to:?} should start with {marker}"
        );
    }
    assert_eq!(revision(&app), before_revision, "refusals write nothing");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), depth);
    assert_eq!(scenes(&app), before);

    let unchanged = scene(
        &mut app,
        &mut session,
        SceneCommand::Rename {
            from: "A".into(),
            to: "A".into(),
        },
    )
    .expect("the same name is a no-op");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), depth);
    assert!(unchanged
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "scene.unchanged"));
}

#[test]
pub(crate) fn rename_coexists_with_save_delete_and_viewer_refusal() {
    let (mut app, mut session) = application_with_document();
    scene(&mut app, &mut session, SceneCommand::Save("A".into())).expect("save");
    scene(&mut app, &mut session, SceneCommand::Save("Other".into())).expect("save");

    let renamed = scene(
        &mut app,
        &mut session,
        SceneCommand::Rename {
            from: "A".into(),
            to: "a".into(),
        },
    )
    .expect("a case-only rename is real");
    assert!(renamed
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "scene.renamed"));
    assert_eq!(scenes(&app).resolve("a").unwrap().name(), "a");

    scene(&mut app, &mut session, SceneCommand::Save("A".into())).expect("save A again");
    assert_eq!(
        scenes(&app).len(),
        2,
        "the case-insensitive save replaces the row"
    );
    assert_eq!(scenes(&app).resolve("a").unwrap().name(), "A");
    scene(&mut app, &mut session, SceneCommand::Delete("a".into())).expect("delete a");
    let names: Vec<String> = scenes(&app)
        .scenes()
        .map(|row| row.name().to_string())
        .collect();
    assert_eq!(names, ["Other"]);
    let listed = scene(&mut app, &mut session, SceneCommand::List).expect("list");
    assert!(listed
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "scene.list"
            && diagnostic.message.contains("Other")
            && diagnostic.message.contains("1 scene")));

    session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer is legal");
    assert!(matches!(
        scene(
            &mut app,
            &mut session,
            SceneCommand::Rename {
                from: "A".into(),
                to: "B".into(),
            },
        )
        .unwrap_err(),
        CadError::PermissionDenied
    ));
}
