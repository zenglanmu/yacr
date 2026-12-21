#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn mleaderstyle_set_new_modify_delete_write_one_undo_each() {
    let (mut app, mut session) = style_app();
    let start = revision(&app);

    let outcome = mleader_command(
        &mut app,
        &mut session,
        StyleTableOp::Create {
            name: "Callout".into(),
            from: None,
        },
    )
    .expect("MLEADERSTYLE NEW");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|d| d.code == "mleaderstyle.created"));
    assert_eq!(revision(&app), Revision(start.0 + 1));
    assert_eq!(session.current_mleader_style_name(), "Callout");
    assert_eq!(undo_depth(&app), 1);

    mleader_command(
        &mut app,
        &mut session,
        StyleTableOp::Modify {
            name: "Callout".into(),
            assignments: vec![
                ("TEXT_HEIGHT".into(), "3.5".into()),
                ("PATH_TYPE".into(), "SPLINE".into()),
            ],
        },
    )
    .expect("MLEADERSTYLE MODIFY");
    let row = drawing(&app).mleader_style_by_name("Callout").unwrap();
    assert_eq!(row.text_height, 3.5);
    assert_eq!(row.path_type, cad_domain::MLeaderPathType::Spline);
    assert_eq!(undo_depth(&app), 2, "MODIFY is one undo step");

    // The new style became current; the Manager Delete guard and the host both
    // refuse to delete the session's current style.
    let before_current_delete = revision(&app);
    let error = mleader_command(
        &mut app,
        &mut session,
        StyleTableOp::Delete {
            name: "Callout".into(),
        },
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("mleaderstyle.current_undeletable"),
        "{error}"
    );
    assert_eq!(revision(&app), before_current_delete);
    assert_eq!(session.current_mleader_style_name(), "Callout");
    assert_eq!(undo_depth(&app), 2, "a refused delete writes no undo step");

    mleader_command(
        &mut app,
        &mut session,
        StyleTableOp::Set {
            name: "Standard".into(),
        },
    )
    .expect("MLEADERSTYLE SET");
    assert_eq!(session.current_mleader_style_name(), "Standard");
    assert_eq!(undo_depth(&app), 2, "SET is session state only");

    mleader_command(
        &mut app,
        &mut session,
        StyleTableOp::Delete {
            name: "Callout".into(),
        },
    )
    .expect("MLEADERSTYLE DELETE");
    assert!(drawing(&app).mleader_style_by_name("Callout").is_none());
    assert_eq!(undo_depth(&app), 3, "DELETE is one undo step");

    // Standard is still current here; its permanent protection is reported
    // before the current-style guard.
    let error = mleader_command(
        &mut app,
        &mut session,
        StyleTableOp::Delete {
            name: "Standard".into(),
        },
    )
    .unwrap_err();
    assert!(
        format!("{error}").contains("mleaderstyle.standard_undeletable"),
        "{error}"
    );
    assert_eq!(
        undo_depth(&app),
        3,
        "a refused Standard delete writes no undo step"
    );
}

// ---------------------------------------------------------------------------
// RENAME
// ---------------------------------------------------------------------------
pub(crate) fn rename(
    app: &mut Application,
    session: &mut SessionState,
    kind: NamedObjectKind,
    old: &str,
    new: &str,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Rename,
        CommandPayload::Rename(RenameCommand {
            kind,
            old: old.into(),
            new: new.into(),
        }),
    )
}
#[test]
pub(crate) fn rename_covers_every_writable_kind_and_refuses_unknown_names() {
    let (mut app, mut session) = style_app();
    rename(
        &mut app,
        &mut session,
        NamedObjectKind::Style,
        "Note",
        "Callout",
    )
    .expect("RENAME STYLE");
    assert!(drawing(&app).style_by_name("Callout").is_some());

    rename(
        &mut app,
        &mut session,
        NamedObjectKind::DimStyle,
        "Fancy",
        "Detail",
    )
    .expect("RENAME DIMSTYLE");
    assert!(drawing(&app).dim_style_by_name("Detail").is_some());

    rename(
        &mut app,
        &mut session,
        NamedObjectKind::MLeaderStyle,
        "Standard",
        "Basic",
    )
    .expect("RENAME MLEADERSTYLE");
    assert_eq!(
        drawing(&app).mleader_style_by_name("Basic").unwrap().id,
        MLeaderStyleId(0)
    );

    rename(
        &mut app,
        &mut session,
        NamedObjectKind::Block,
        "PART",
        "COMPONENT",
    )
    .expect("RENAME BLOCK");
    assert!(drawing(&app).block_by_name("COMPONENT").is_some());

    let error = rename(&mut app, &mut session, NamedObjectKind::Style, "Nope", "X").unwrap_err();
    assert!(format!("{error}").contains("style.unknown"), "{error}");

    // LINETYPE is addressed by the same rule; this fixture has no linetype table,
    // so the unknown name is its own refusal (`rename_linetype_*` below pins the
    // real write).
    let error = rename(
        &mut app,
        &mut session,
        NamedObjectKind::Linetype,
        "Continuous",
        "Dashed",
    )
    .unwrap_err();
    assert!(format!("{error}").contains("linetype.unknown"), "{error}");
}
#[test]
pub(crate) fn rename_block_is_one_undo_step_and_undo_restores_the_name() {
    let (mut app, mut session) = style_app();
    let depth = undo_depth(&app);
    rename(
        &mut app,
        &mut session,
        NamedObjectKind::Block,
        "PART",
        "COMPONENT",
    )
    .expect("RENAME BLOCK");
    assert_eq!(undo_depth(&app), depth + 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app).block_by_name("PART").is_some());
    assert!(drawing(&app).block_by_name("COMPONENT").is_none());
}
#[test]
pub(crate) fn a_written_table_command_is_refused_in_viewer_mode() {
    let (mut app, mut session) = style_app();
    session.switch_mode(AppMode::Viewer).unwrap();
    let start = revision(&app);
    let error = style_command(
        &mut app,
        &mut session,
        StyleTableOp::Create {
            name: "Header".into(),
            from: None,
        },
    )
    .unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), start);

    // The read-only list stays Viewer-legal.
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TextStyle),
        CommandPayload::None,
    )
    .expect("STYLE report is Viewer-legal");
}

// ---------------------------------------------------------------------------
// RENAME LINETYPE
// ---------------------------------------------------------------------------
pub(crate) fn line_entity(id: u128, layer: LayerId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(4.0, 0.0),
        },
        draw_order: id as i64,
    }
}
/// Layers `0`/`WALLS`, linetypes `Continuous`(0) and `DASHED`(1), where `WALLS`
/// **and** entity 1 both name `DASHED`: the two stores a rename must retarget.
pub(crate) fn linetype_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder
        .insert_linetype(LineType {
            id: LinetypeId(0),
            name: "Continuous".into(),
            pattern: LinetypePattern::continuous(),
            complex: false,
        })
        .unwrap();
    let dashed_pattern = LinetypePattern::from_elements([0.5, -0.25]);
    builder
        .insert_linetype(LineType {
            id: LinetypeId(1),
            name: "DASHED".into(),
            pattern: dashed_pattern.clone(),
            complex: false,
        })
        .unwrap();
    let walls = LayerAttributes {
        linetype: "DASHED".into(),
        ..Default::default()
    };
    builder.set_layer_attributes(LayerId(3), walls).unwrap();
    builder.insert_entity(line_entity(1, LayerId(3))).unwrap();
    builder
        .set_entity_render_attributes(
            EntityId(1),
            EntityRenderAttributes {
                linetype: EntityLineType::Explicit {
                    name: "DASHED".into(),
                    pattern: dashed_pattern,
                    scale: 1.0,
                },
                ..Default::default()
            },
        )
        .unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(builder.finish().unwrap());
    (app, session)
}
/// Requirement: after **any** write, every stored linetype name resolves in the
/// row's table — the check a later save/export depends on.
pub(crate) fn linetype_references_resolve(drawing: &cad_db::DrawingDatabase) -> bool {
    let resolves = |name: &str| {
        drawing
            .linetypes()
            .any(|row| row.name.eq_ignore_ascii_case(name))
    };
    drawing
        .layers()
        .all(|layer| resolves(&drawing.layer_attributes(layer.id).linetype))
        && drawing.entities().all(|entity| {
            match &drawing.entity_render_attributes(entity.id).linetype {
                EntityLineType::Explicit { name, .. } => resolves(name),
                EntityLineType::ByBlock | EntityLineType::ByLayer => true,
            }
        })
}
#[test]
pub(crate) fn rename_linetype_moves_the_row_cascades_and_is_one_undo_step() {
    let (mut app, mut session) = linetype_app();
    assert!(
        linetype_references_resolve(drawing(&app)),
        "the fixture starts with every reference valid"
    );
    let depth = undo_depth(&app);
    let start = revision(&app);

    let outcome = rename(
        &mut app,
        &mut session,
        NamedObjectKind::Linetype,
        "DASHED",
        "DASHED-X",
    )
    .expect("RENAME LINETYPE");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "rename.linetype"),
        "{:?}",
        outcome.diagnostics
    );

    let after = drawing(&app);
    assert!(after.linetype(LinetypeId(1)).is_some());
    assert_eq!(after.linetype(LinetypeId(1)).unwrap().name, "DASHED-X");
    assert!(
        after.linetypes().all(|row| row.name != "DASHED"),
        "the old name no longer exists"
    );
    assert_eq!(after.layer_attributes(LayerId(3)).linetype, "DASHED-X");
    match &after.entity_render_attributes(EntityId(1)).linetype {
        EntityLineType::Explicit { name, .. } => assert_eq!(name, "DASHED-X"),
        other => panic!("the entity keeps its explicit linetype: {other:?}"),
    }
    assert!(
        linetype_references_resolve(after),
        "every reference still resolves after the cascade"
    );
    // The retargeted entity is announced as a representation rebuild, so the
    // renderer redraws it with the renamed linetype.
    let changes = outcome
        .changes
        .as_ref()
        .expect("the rename publishes a change set");
    let announced = changes
        .changes
        .iter()
        .find(|change| matches!(change, cad_db::ObjectChange::Update(object, _) if object.0 == 1))
        .expect("the retargeted entity is announced");
    match announced {
        cad_db::ObjectChange::Update(_, mask) => assert!(
            mask.invalidates_representation(),
            "the cascade must invalidate the entity's representation"
        ),
        other => panic!("expected an Update for the entity, got {other:?}"),
    }
    assert_eq!(revision(&app), Revision(start.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), depth + 1, "one undo step");

    // One undo restores the row and both cascaded references.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    let restored = drawing(&app);
    assert_eq!(restored.linetype(LinetypeId(1)).unwrap().name, "DASHED");
    assert_eq!(restored.layer_attributes(LayerId(3)).linetype, "DASHED");
    match &restored.entity_render_attributes(EntityId(1)).linetype {
        EntityLineType::Explicit { name, .. } => assert_eq!(name, "DASHED"),
        other => panic!("undo restores the explicit name: {other:?}"),
    }
    assert!(linetype_references_resolve(restored));

    // Redo re-applies the whole step.
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    let redone = drawing(&app);
    assert_eq!(redone.linetype(LinetypeId(1)).unwrap().name, "DASHED-X");
    assert_eq!(redone.layer_attributes(LayerId(3)).linetype, "DASHED-X");
    match &redone.entity_render_attributes(EntityId(1)).linetype {
        EntityLineType::Explicit { name, .. } => assert_eq!(name, "DASHED-X"),
        other => panic!("redo re-applies the explicit name: {other:?}"),
    }
    assert!(linetype_references_resolve(redone));
    assert_eq!(undo_depth(&app), depth + 1, "redo is still one step");
}

// ---------------------------------------------------------------------------
// Extended minor-70 fields: MODIFY grammar, refusal and NEW copy
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn mleaderstyle_modify_writes_every_extended_field_and_refuses_bad_values() {
    let (mut app, mut session) = style_app();
    mleader_command(
        &mut app,
        &mut session,
        StyleTableOp::Create {
            name: "Fancy".into(),
            from: None,
        },
    )
    .expect("MLEADERSTYLE NEW");

    let extended: Vec<(String, String)> = vec![
        ("LEADER_COLOR".into(), "3".into()),
        ("LEADER_LINETYPE".into(), "BYLAYER".into()),
        ("LEADER_LINEWEIGHT".into(), "0.50".into()),
        ("ARROWHEAD_BLOCK".into(), "PART".into()),
        ("BREAK_SIZE".into(), "0.25".into()),
        ("MAX_LEADER_POINTS".into(), "4".into()),
        ("FIRST_SEGMENT_ANGLE".into(), "15".into()),
        ("SECOND_SEGMENT_ANGLE".into(), "30".into()),
        ("AUTO_LANDING".into(), "OFF".into()),
        ("ANNOTATIVE".into(), "ON".into()),
        ("SCALE_FACTOR".into(), "2".into()),
        ("DEFAULT_TEXT".into(), "A note".into()),
        ("TEXT_COLOR".into(), "#112233".into()),
        ("ALWAYS_LEFT_JUSTIFY".into(), "ON".into()),
        ("FRAME_TEXT".into(), "ON".into()),
        ("RIGHT_ATTACHMENT".into(), "2".into()),
        ("TOP_ATTACHMENT".into(), "9".into()),
        ("BOTTOM_ATTACHMENT".into(), "10".into()),
        ("BLOCK_NAME".into(), "PART".into()),
        ("BLOCK_CONNECTION".into(), "1".into()),
        ("BLOCK_COLOR".into(), "BYLAYER".into()),
        ("BLOCK_SCALE".into(), "0.5".into()),
    ];
    mleader_command(
        &mut app,
        &mut session,
        StyleTableOp::Modify {
            name: "Fancy".into(),
            assignments: extended,
        },
    )
    .expect("MLEADERSTYLE MODIFY extended");
    let row = drawing(&app)
        .mleader_style_by_name("Fancy")
        .unwrap()
        .clone();
    assert_eq!(row.leader_color.index, Some(3));
    assert_eq!(row.leader_linetype, "ByLayer");
    assert_eq!(row.leader_lineweight, "0.50");
    assert_eq!(row.arrowhead_block, "PART");
    assert!((row.break_size - 0.25).abs() < 1e-12);
    assert_eq!(row.max_leader_points, 4);
    assert!((row.first_segment_angle - 15.0).abs() < 1e-12);
    assert!((row.second_segment_angle - 30.0).abs() < 1e-12);
    assert!(!row.enable_landing);
    assert!(row.annotative);
    assert!((row.scale_factor - 2.0).abs() < 1e-12);
    assert_eq!(row.default_text, "A note");
    assert_eq!(row.text_color.true_color, Some(0x112233));
    assert!(row.text_always_left);
    assert!(row.text_frame);
    assert_eq!(row.right_attachment, 2);
    assert_eq!(row.top_attachment, 9);
    assert_eq!(row.bottom_attachment, 10);
    assert_eq!(row.block_name, "PART");
    assert_eq!(row.block_connection, 1);
    assert_eq!(row.block_color.index, Some(256));
    assert!((row.block_scale - 0.5).abs() < 1e-12);

    // Every refusal is named, writes nothing and adds no undo step.
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    for (field, value, code) in [
        ("BREAK_SIZE", "-1", "dimstyle.value_range"),
        ("MAX_LEADER_POINTS", "-1", "mleaderstyle.value_range"),
        ("SCALE_FACTOR", "0", "dimstyle.value_range"),
        ("BLOCK_SCALE", "0", "dimstyle.value_range"),
        ("RIGHT_ATTACHMENT", "11", "mleaderstyle.value_range"),
        ("TOP_ATTACHMENT", "2.5", "dimstyle.value_integer"),
        ("AUTO_LANDING", "MAYBE", "dimstyle.value_boolean"),
        ("LEADER_COLOR", "Red", "mleaderstyle.value_color"),
        ("TEXT_COLOR", "#12345", "mleaderstyle.value_color"),
        ("BLOCK_CONNECTION", "2", "mleaderstyle.value_range"),
        ("BLOCK_NAME", "MISSING", "mleaderstyle.unknown_block"),
        ("ARROWHEAD_BLOCK", "MISSING", "mleaderstyle.unknown_block"),
        (
            "LEADER_LINETYPE",
            "MISSING",
            "mleaderstyle.unknown_linetype",
        ),
        ("LEADER_LINEWEIGHT", "nope", "mleaderstyle.value_lineweight"),
    ] {
        let error = mleader_command(
            &mut app,
            &mut session,
            StyleTableOp::Modify {
                name: "Fancy".into(),
                assignments: vec![(field.into(), value.into())],
            },
        )
        .unwrap_err();
        let text = format!("{error}");
        assert!(text.contains(code), "{field}={value}: {text}");
        assert_eq!(revision(&app), before_revision, "{field}=\"{value}\" wrote");
        assert_eq!(
            undo_depth(&app),
            before_undo,
            "{field}=\"{value}\" added undo"
        );
    }

    // NEW copies every extended column from the base row.
    mleader_command(
        &mut app,
        &mut session,
        StyleTableOp::Create {
            name: "Copy".into(),
            from: Some("Fancy".into()),
        },
    )
    .expect("MLEADERSTYLE NEW from base");
    let copy = drawing(&app).mleader_style_by_name("Copy").unwrap();
    assert_eq!(copy.leader_color, row.leader_color);
    assert_eq!(copy.leader_linetype, row.leader_linetype);
    assert_eq!(copy.arrowhead_block, row.arrowhead_block);
    assert!((copy.break_size - row.break_size).abs() < 1e-12);
    assert_eq!(copy.max_leader_points, row.max_leader_points);
    assert_eq!(copy.enable_landing, row.enable_landing);
    assert_eq!(copy.annotative, row.annotative);
    assert_eq!(copy.default_text, row.default_text);
    assert_eq!(copy.text_color, row.text_color);
    assert_eq!(copy.bottom_attachment, row.bottom_attachment);
    assert_eq!(copy.block_name, row.block_name);
    assert_eq!(copy.block_color, row.block_color);
    assert!((copy.block_scale - row.block_scale).abs() < 1e-12);
}
