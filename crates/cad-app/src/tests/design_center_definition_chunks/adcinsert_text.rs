
#[test]
fn adcinsert_text_style_copies_stored_attribute_rows_and_restores_them_with_undo() {
    let (mut app, mut session) = target_app();
    let attributes = StyleAttributes {
        font_name: Some("arial.ttf".into()),
        height: 2.5,
        width_factor: 0.8,
        oblique_angle: 15.0,
        vertical: true,
        annotative: true,
        ..Default::default()
    };
    let bundle = DesignCenterDefinitionBundle {
        kind: DesignCenterDefinitionKind::TextStyle,
        name: "NOTES".into(),
        layers: Vec::new(),
        linetypes: Vec::new(),
        text_styles: vec![DesignCenterTextStyleCopy {
            style: Style {
                id: StyleId(0),
                name: "NOTES".into(),
                resource_keys: vec!["arial.ttf".into()],
            },
            attributes: Some(attributes.clone()),
        }],
    };
    let drawing = db_of(&app).clone();
    let insert = command(
        CommandId::Extended(ExtendedCommandId::AdcInsert),
        payload("STYLE", "NOTES", false, None),
    );
    let outcome = crate::design_center_definition::merge_design_center_definition(
        &mut app,
        &insert,
        &drawing,
        &bundle,
        "/work/drawings/plan.dxf",
    )
    .expect("merge NOTES");
    assert!(has_diagnostic(&outcome, "adcinsert.summary"));

    let db = db_of(&app);
    let notes = db.style_by_name("NOTES").expect("NOTES copied");
    assert_eq!(notes.resource_keys, vec!["arial.ttf".to_string()]);
    assert_eq!(db.style_attributes_ref(notes.id), Some(&attributes));

    let snapshot = snapshot_of(&app);
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    let reopened_notes = reopened.style_by_name("NOTES").expect("NOTES persisted");
    assert_eq!(
        reopened.style_attributes_ref(reopened_notes.id),
        Some(&attributes)
    );

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert!(db_of(&app).style_by_name("NOTES").is_none());
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    let db = db_of(&app);
    let notes = db.style_by_name("NOTES").expect("NOTES restored by redo");
    assert_eq!(db.style_attributes_ref(notes.id), Some(&attributes));
}

#[test]
fn adcinsert_nonblock_refuses_same_name_definitions_without_writes() {
    // Layer: the default fixture already carries WALLS.
    let (mut app, mut session) = application_with_document();
    let before_revision = revision(&app);
    let error = run(&mut app, &mut session, "LAYER", "WALLS", false, source())
        .expect_err("existing layer name must refuse");
    let message = refusal_message(&error);
    assert!(message.starts_with("adcinsert.item_exists"), "{message}");
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
    assert!(!db_of(&app).linetypes().any(|row| row.name == "DASHED"));

    // Linetype.
    let (mut app, mut session) = target_app_with_linetype();
    let before_revision = revision(&app);
    let error = run(
        &mut app,
        &mut session,
        "LINETYPE",
        "dashed",
        false,
        source(),
    )
    .expect_err("existing linetype name must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.item_exists"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(
        db_of(&app)
            .linetypes()
            .find(|row| row.name == "DASHED")
            .unwrap()
            .pattern
            .elements,
        vec![2.0, -2.0],
        "the existing linetype is untouched"
    );

    // Text style.
    let (mut app, mut session) = target_app_with_style();
    let before_revision = revision(&app);
    let error = run(&mut app, &mut session, "STYLE", "Notes", false, source())
        .expect_err("existing text style name must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.item_exists"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0);
    assert_eq!(undo_depth(&app), 0);
    let notes = db_of(&app)
        .style_by_name("NOTES")
        .expect("existing style kept");
    assert_eq!(notes.resource_keys, vec!["old.shx".to_string()]);
}

#[test]
fn adcinsert_nonblock_refuses_a_missing_source_definition_without_writes() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    for (kind, name) in [
        ("LAYER", "MISSING"),
        ("LINETYPE", "MISSING"),
        ("STYLE", "MISSING"),
    ] {
        let error = run(&mut app, &mut session, kind, name, false, source())
            .expect_err("unknown source definition must refuse");
        let message = refusal_message(&error);
        assert!(
            message.starts_with("adcinsert.definition_missing"),
            "{message}"
        );
        assert_eq!(revision(&app).0, before_revision.0, "{kind}: zero writes");
        assert_eq!(undo_depth(&app), 0, "{kind}: no history");
    }
}

#[test]
fn adcinsert_refuses_redefine_for_non_block_kinds_and_unsupported_kinds() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    for (kind, name) in [
        ("LAYER", "WALLS"),
        ("LINETYPE", "DASHED"),
        ("STYLE", "NOTES"),
    ] {
        let error = run(&mut app, &mut session, kind, name, true, None)
            .expect_err("non-block REDEFINE must refuse");
        let message = refusal_message(&error);
        assert!(
            message.starts_with("adcinsert.redefine_unsupported"),
            "{kind}: {message}"
        );
        assert_eq!(revision(&app).0, before_revision.0, "{kind}: zero writes");
        assert_eq!(undo_depth(&app), 0, "{kind}: no history");
    }

    let error = run(
        &mut app,
        &mut session,
        "DIMSTYLE",
        "Standard",
        false,
        source(),
    )
    .expect_err("DIMSTYLE stays unsupported");
    assert!(
        refusal_message(&error).starts_with("adcinsert.kind_unsupported"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0);
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn adcinsert_nonblock_without_file_source_refuses_by_name() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    let error = run(&mut app, &mut session, "LAYER", "WALLS", false, None)
        .expect_err("no file source must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.no-file-access"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn adcinsert_nonblock_source_errors_refuse_without_writes() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);

    struct Failing(&'static str);
    impl DesignCenterFileSource for Failing {
        fn read(
            &self,
            _path: &Path,
            _max_bytes: u64,
        ) -> Result<Option<Arc<[u8]>>, DesignCenterFileError> {
            match self.0 {
                "too_large" => Err(DesignCenterFileError::TooLarge {
                    size: 99,
                    limit: 16,
                }),
                "missing" => Err(DesignCenterFileError::Missing("no such file".into())),
                _ => Err(DesignCenterFileError::Unreadable(
                    "permission denied".into(),
                )),
            }
        }
    }

    for (case, code) in [
        ("too_large", "adcinsert.too_large"),
        ("missing", "adcinsert.path_missing"),
        ("unreadable", "adcinsert.unreadable"),
    ] {
        let source: Option<Arc<dyn DesignCenterFileSource>> = Some(Arc::new(Failing(case)));
        let error = run(&mut app, &mut session, "STYLE", "NOTES", false, source)
            .expect_err("failing source must refuse");
        assert!(refusal_message(&error).starts_with(code), "{case}: {error}");
        assert_eq!(revision(&app).0, before_revision.0, "{case}: zero writes");
        assert_eq!(undo_depth(&app), 0, "{case}: no history");
    }

    // Corrupt source bytes use the existing invalid-drawing code.
    let error = run(
        &mut app,
        &mut session,
        "LINETYPE",
        "DASHED",
        false,
        source_bytes(b"not a drawing at all".to_vec()),
    )
    .expect_err("invalid source bytes must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.invalid_drawing"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0);
    assert_eq!(undo_depth(&app), 0);

    // A non-drawing path is refused before any source read.
    let mut bad_path = payload("LAYER", "WALLS", false, None);
    if let CommandPayload::DesignCenterInsert(insert_payload) = &mut bad_path {
        insert_payload.path = "/work/notes.txt".to_string();
    }
    let error = app
        .execute(
            &mut session,
            command(CommandId::Extended(ExtendedCommandId::AdcInsert), bad_path),
        )
        .expect_err("non-drawing path must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.unsupported_format"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0);
    assert_eq!(undo_depth(&app), 0);
}
