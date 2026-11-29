#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn linetype_delete_refuses_an_in_use_row_and_undo_restores_a_freed_one() {
    let (mut app, mut session) = app_with(Vec::new());
    // Layer 0 names DASHED nowhere yet; another row is free to delete.
    execute(
        &mut app,
        &mut session,
        CommandId::Linetype,
        CommandPayload::Linetype(LinetypeCommand::Create {
            name: "FREEROW".into(),
            description: None,
            pattern: vec![1.0, -0.5],
        }),
    )
    .unwrap();
    let created_id = linetype_rows(&app)
        .into_iter()
        .find(|(_, name, _)| name == "FREEROW")
        .map(|(id, _, _)| id)
        .unwrap();

    // Make DASHED referenced by the layer row, then DELETE must refuse by name.
    let mut attributes = drawing(&app).layer_attributes(LayerId(0));
    attributes.linetype = "DASHED".into();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new({
        let mut db = drawing(&app).clone();
        db.set_layer_attributes(LayerId(0), attributes, TransactionId(1), "fixture")
            .unwrap();
        db
    });
    let before_revision = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Linetype,
        CommandPayload::Linetype(LinetypeCommand::Delete {
            name: "DASHED".into(),
        }),
    )
    .expect_err("layer 0 names DASHED");
    let text = error.to_string();
    assert!(text.contains("linetype.in_use"), "{text}");
    assert!(text.contains("DASHED"), "{text}");
    assert_eq!(revision(&app), before_revision);

    // The drawing default is never deletable, even with no reference at all.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Linetype,
        CommandPayload::Linetype(LinetypeCommand::Delete {
            name: "Continuous".into(),
        }),
    )
    .expect_err("Continuous is the drawing default");
    assert!(
        error
            .to_string()
            .contains("linetype.continuous_undeletable"),
        "{error}"
    );

    // The free row deletes, and one undo step restores it.
    let depth = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Linetype,
        CommandPayload::Linetype(LinetypeCommand::Delete {
            name: "FREEROW".into(),
        }),
    )
    .expect("nothing references FREEROW");
    assert_eq!(outcome.diagnostics[0].code, "linetype.deleted");
    assert_eq!(undo_depth(&app), depth + 1);
    assert!(linetype_rows(&app)
        .iter()
        .all(|(id, _, _)| *id != created_id));
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let restored = linetype_rows(&app)
        .into_iter()
        .find(|(id, _, _)| *id == created_id)
        .expect("undo restores the row");
    assert_eq!(restored.1, "FREEROW");
    assert_eq!(restored.2, vec![1.0, -0.5]);
}
#[test]
pub(crate) fn linetype_table_writes_are_refused_in_viewer_mode_and_leave_no_history() {
    let (mut app, _work) = app_with(Vec::new());
    let mut viewer = SessionState::new(DocumentId(1), AppMode::Viewer);
    let before_rows = linetype_rows(&app);
    for payload in [
        LinetypeCommand::Create {
            name: "VIEWER".into(),
            description: None,
            pattern: vec![1.0],
        },
        LinetypeCommand::Delete {
            name: "DASHED".into(),
        },
    ] {
        let refused = execute(
            &mut app,
            &mut viewer,
            CommandId::Linetype,
            CommandPayload::Linetype(payload),
        );
        assert!(
            matches!(refused, Err(CadError::PermissionDenied)),
            "table writes are work-only"
        );
    }
    assert_eq!(linetype_rows(&app), before_rows);
    assert!(!app.can_undo(&DocumentId(1)));
}
