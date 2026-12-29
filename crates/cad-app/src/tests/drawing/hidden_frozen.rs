
#[test]
fn hidden_or_frozen_user_detail_layers_do_not_consume_letters() {
    // Layer-table `off` (hidden).
    let (mut app, mut session) = detail_app();
    make_drawing(&mut app, &mut session);
    let hidden = create_layer(&mut app, &mut session, "DETAIL_99");
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SetLayerProperty,
        CommandPayload::SetLayerProperty {
            layer: "DETAIL_99".into(),
            key: "off".into(),
            value: "true".into(),
        },
    );
    assert!(!outcome.diagnostics.is_empty());
    assert!(!current_drawing(&app).layer(hidden).expect("layer").visible);
    let first = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("first detail");
    assert!(first.diagnostics[0]
        .message
        .contains("boundary circle and A label"));
    assert_eq!(
        detail_labels(&current_drawing(&app), sheet_id(&app)),
        vec!["DETAIL A"]
    );

    // Layer-table `frozen`.
    let (mut app, mut session) = detail_app();
    make_drawing(&mut app, &mut session);
    let frozen = create_layer(&mut app, &mut session, "DETAIL_98");
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SetLayerProperty,
        CommandPayload::SetLayerProperty {
            layer: "DETAIL_98".into(),
            key: "frozen".into(),
            value: "true".into(),
        },
    );
    assert!(!outcome.diagnostics.is_empty());
    assert!(!current_drawing(&app).layer(frozen).expect("layer").visible);
    let first = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("first detail");
    assert!(first.diagnostics[0]
        .message
        .contains("boundary circle and A label"));
    assert_eq!(
        detail_labels(&current_drawing(&app), sheet_id(&app)),
        vec!["DETAIL A"]
    );

    // Frozen only in the base viewport: the new detail viewport freezes the
    // existing user layer too, so no viewport owns it.
    let (mut app, mut session) = detail_app();
    make_drawing(&mut app, &mut session);
    let viewport_frozen = create_layer(&mut app, &mut session, "DETAIL_97");
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::LayVpi,
        CommandPayload::Layout(Box::new(crate::LayoutPayload::FreezeViewportLayersIn {
            layers: vec!["DETAIL_97".into()],
            viewport: 0,
        })),
    );
    assert!(!outcome.diagnostics.is_empty());
    assert_eq!(
        current_drawing(&app)
            .layout(sheet_id(&app))
            .expect("sheet")
            .viewports[0]
            .layer_overrides
            .get(&viewport_frozen),
        Some(&true)
    );
    let first = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("first detail");
    assert!(first.diagnostics[0]
        .message
        .contains("boundary circle and A label"));
    assert_eq!(
        detail_labels(&current_drawing(&app), sheet_id(&app)),
        vec!["DETAIL A"]
    );

    // A user layer with an entity that exists before MAKEDRAWING is frozen by
    // every generated viewport and never counts.
    let mut builder = detail_builder();
    builder
        .insert_layer(Layer {
            id: LayerId(99),
            name: "DETAIL_99".into(),
            visible: true,
        })
        .unwrap();
    let mut user_entity = line_entity(50, (10.0, 10.0), (20.0, 10.0));
    user_entity.layer = LayerId(99);
    builder.insert_entity(user_entity).unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    make_drawing(&mut app, &mut session);
    let layout_id = sheet_id(&app);
    let drawing = current_drawing(&app);
    assert!(drawing.layer(LayerId(99)).expect("user layer").visible);
    assert_eq!(
        drawing.layout(layout_id).expect("sheet").viewports[0]
            .layer_overrides
            .get(&LayerId(99)),
        Some(&true),
        "the sheet base freezes the pre-existing DETAIL_ layer"
    );
    let first = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("first detail");
    assert!(first.diagnostics[0]
        .message
        .contains("boundary circle and A label"));
    let drawing = current_drawing(&app);
    assert_eq!(detail_labels(&drawing, layout_id), vec!["DETAIL A"]);
    assert_eq!(marker_labels(&drawing, layout_id), vec!["A"]);
    assert!(
        drawing
            .entities()
            .any(|entity| entity.layer == LayerId(99) && entity.id == EntityId(50)),
        "the user layer's geometry is untouched"
    );
}

#[test]
fn user_layer_named_after_an_existing_layer_id_and_unused_in_viewports_does_not_count() {
    let (mut app, mut session) = detail_app();
    make_drawing(&mut app, &mut session);
    let first = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("first detail");
    assert!(first.diagnostics[0]
        .message
        .contains("boundary circle and A label"));
    let layout_id = sheet_id(&app);
    let detail_id = current_drawing(&app)
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer")
        .id;
    let mark_id = LayerId(detail_id.0 + 1);
    assert!(current_drawing(&app)
        .layers()
        .any(|layer| layer.id == mark_id && layer.name == format!("DETAILMARK_{}", mark_id.0)));

    // A user layer named after its own id, unfrozen by both existing
    // viewports: no single viewport owns it.
    let own = create_layer(&mut app, &mut session, "USER_TEMP");
    rename_layer(
        &mut app,
        &mut session,
        "USER_TEMP",
        &format!("DETAIL_{}", own.0),
    );
    // A second user layer named after the existing marker layer's id (an
    // existing layer id), also unfrozen by both viewports.
    let other = create_layer(&mut app, &mut session, "USER_TEMP2");
    rename_layer(
        &mut app,
        &mut session,
        "USER_TEMP2",
        &format!("DETAIL_{}", mark_id.0),
    );
    {
        let drawing = current_drawing(&app);
        let viewports = &drawing.layout(layout_id).expect("sheet").viewports;
        for layer_id in [own, other] {
            assert!(drawing.layer(layer_id).expect("user layer").visible);
            let visible_in = viewports
                .iter()
                .filter(|viewport| viewport.layer_overrides.get(&layer_id) != Some(&true))
                .count();
            assert_eq!(
                visible_in, 2,
                "the user layer is unfrozen in both existing viewports and targeted by none"
            );
        }
    }
    let second =
        detail_rect(&mut app, &mut session, 60.0, 30.0, 90.0, 50.0).expect("second detail");
    assert_eq!(second.diagnostics[0].code, "drawing.detail_created");
    assert!(
        second.diagnostics[0]
            .message
            .contains("boundary rectangle and B label"),
        "{}",
        second.diagnostics[0].message
    );
    let drawing = current_drawing(&app);
    assert_eq!(
        detail_labels(&drawing, layout_id),
        vec!["DETAIL A", "DETAIL B"]
    );
    assert_eq!(marker_labels(&drawing, layout_id), vec!["A", "B"]);
    for layer_id in [own, other] {
        assert!(drawing.layer(layer_id).expect("user layer").visible);
    }
}

#[test]
fn normal_detail_and_section_sequences_stay_a_b_with_user_layers_present() {
    let (mut app, mut session) = detail_app();
    make_drawing(&mut app, &mut session);
    create_layer(&mut app, &mut session, "DETAIL_99");
    let layout_id = sheet_id(&app);
    let first = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("detail A");
    assert!(first.diagnostics[0]
        .message
        .contains("boundary circle and A label"));
    let second = detail_rect(&mut app, &mut session, 60.0, 30.0, 90.0, 50.0).expect("detail B");
    assert!(second.diagnostics[0]
        .message
        .contains("boundary rectangle and B label"));
    assert_eq!(
        detail_labels(&current_drawing(&app), layout_id),
        vec!["DETAIL A", "DETAIL B"]
    );
    assert_eq!(
        marker_labels(&current_drawing(&app), layout_id),
        vec!["A", "B"]
    );

    let (mut app, mut session) = section_app();
    make_drawing(&mut app, &mut session);
    create_layer(&mut app, &mut session, "SECTION_99");
    let sheet_1 = layout_by_name(&app, "Sheet1");
    let first = cut_middle(&mut app, &mut session).expect("section A-A");
    assert_eq!(first.diagnostics[0].code, "drawing.section_created");
    assert!(
        first.diagnostics[0].message.contains("two A labels"),
        "a visible user SECTION_99 layer neither blocks the sheet nor shifts the letter: {}",
        first.diagnostics[0].message
    );
    assert_eq!(
        section_labels(&current_drawing(&app), sheet_1),
        vec!["SECTION A-A"]
    );
    execute(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    );
    let sheet_2 = layout_by_name(&app, "Sheet2");
    let user_section = create_layer(&mut app, &mut session, "USER_SECTION");
    rename_layer(
        &mut app,
        &mut session,
        "USER_SECTION",
        &format!("SECTION_{}", user_section.0),
    );
    let second = cut_middle(&mut app, &mut session).expect("section B-B");
    assert_eq!(second.diagnostics[0].code, "drawing.section_created");
    assert!(
        second.diagnostics[0].message.contains("two B labels"),
        "{}",
        second.diagnostics[0].message
    );
    let drawing = current_drawing(&app);
    assert_eq!(section_labels(&drawing, sheet_1), vec!["SECTION A-A"]);
    assert_eq!(section_labels(&drawing, sheet_2), vec!["SECTION B-B"]);
    assert_eq!(
        cutmark_labels(&drawing, sheet_1),
        vec![("A".into(), 6110), ("A".into(), 6111)]
    );
    assert_eq!(
        cutmark_labels(&drawing, sheet_2),
        vec![("B".into(), 6110), ("B".into(), 6111)]
    );
}

fn plain_viewport(overrides: BTreeMap<LayerId, bool>) -> PaperViewport {
    PaperViewport {
        clip: vec![
            point(0.0, 0.0),
            point(210.0, 0.0),
            point(210.0, 297.0),
            point(0.0, 297.0),
        ],
        model_to_paper: Transform3::identity(),
        completeness: Completeness::Complete,
        layer_overrides: overrides,
        frame: None,
        source_handle: None,
        locked: false,
        hide_plot: false,
        off: false,
    }
}

/// A drawing with `detail_count` generated `DETAIL_` copy layers and
/// `section_count` generated `SECTION_` copy layers, each owned by its own
/// appended viewport, plus same-prefix user layers (visible, hidden, and
/// own-id named) that no viewport targets.
fn letter_scope_drawing(detail_count: usize, section_count: usize) -> (DrawingDatabase, Layout) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let mut all_layers: Vec<LayerId> = Vec::new();
    let mut detail_copies: Vec<LayerId> = Vec::new();
    let mut section_copies: Vec<LayerId> = Vec::new();
    let mut next_id = 1u128;
    for _ in 0..detail_count {
        let copy = LayerId(next_id);
        builder
            .insert_layer(Layer {
                id: copy,
                name: format!("DETAIL_{}", copy.0),
                visible: true,
            })
            .unwrap();
        all_layers.push(copy);
        detail_copies.push(copy);
        next_id += 1;
        let mark = LayerId(next_id);
        builder
            .insert_layer(Layer {
                id: mark,
                name: format!("DETAILMARK_{}", mark.0),
                visible: true,
            })
            .unwrap();
        all_layers.push(mark);
        next_id += 1;
    }
    for _ in 0..section_count {
        let copy = LayerId(next_id);
        builder
            .insert_layer(Layer {
                id: copy,
                name: format!("SECTION_{}", copy.0),
                visible: true,
            })
            .unwrap();
        all_layers.push(copy);
        section_copies.push(copy);
        next_id += 1;
        let mark = LayerId(next_id);
        builder
            .insert_layer(Layer {
                id: mark,
                name: format!("CUTMARK_{}", mark.0),
                visible: true,
            })
            .unwrap();
        all_layers.push(mark);
        next_id += 1;
    }
    // User layers: two ordinary same-prefix layers (one hidden), and two
    // generated-looking own-id names that no viewport targets.
    for (id, name, visible) in [
        (500u128, "DETAIL_99", true),
        (501, "DETAIL_98", false),
        (502, "DETAIL_502", true),
        (503, "SECTION_99", true),
        (504, "SECTION_98", false),
        (505, "SECTION_505", true),
    ] {
        builder
            .insert_layer(Layer {
                id: LayerId(id),
                name: name.into(),
                visible,
            })
            .unwrap();
    }

    let mut viewports = Vec::new();
    // Base viewport: freezes every generated layer; user layers stay absent.
    let base: BTreeMap<LayerId, bool> = all_layers.iter().map(|layer| (*layer, true)).collect();
    viewports.push(plain_viewport(base));
    for copy in detail_copies.iter().chain(section_copies.iter()) {
        let mut overrides: BTreeMap<LayerId, bool> =
            all_layers.iter().map(|layer| (*layer, true)).collect();
        overrides.remove(copy);
        viewports.push(plain_viewport(overrides));
    }
    let layout = Layout {
        id: LayoutId(1),
        name: "Sheet1".into(),
        viewports,
    };
    builder.insert_layout(layout.clone()).unwrap();
    (builder.finish().expect("database"), layout)
}

#[test]
fn letter_limits_ignore_user_layers_and_still_refuse_at_26() {
    let (drawing, layout) = letter_scope_drawing(25, 25);
    let detail_letter = crate::app_drawing_view_letter_scope::next_detail_letter(&drawing, &layout)
        .expect("25 detail views leave Z");
    assert_eq!(detail_letter, 'Z');
    let section_letter = crate::app_drawing_view_letter_scope::next_section_letter(&drawing)
        .expect("25 sections leave Z");
    assert_eq!(section_letter, 'Z');

    let (drawing, layout) = letter_scope_drawing(26, 26);
    let detail_error = crate::app_drawing_view_letter_scope::next_detail_letter(&drawing, &layout)
        .expect_err("26 detail views exhaust A-Z");
    let detail_message = format!("{detail_error}");
    assert!(
        detail_message.contains("drawing.detail_letter"),
        "{detail_message}"
    );
    assert!(
        detail_message
            .contains("this sheet already has 26 detail labels; the detail letter limit is A-Z"),
        "{detail_message}"
    );
    let section_error = crate::app_drawing_view_letter_scope::next_section_letter(&drawing)
        .expect_err("26 sections exhaust A-Z");
    let section_message = format!("{section_error}");
    assert!(
        section_message.contains("drawing.section_letter"),
        "{section_message}"
    );
    assert!(
        section_message.contains(
            "this document already has 26 section labels; the section letter limit is A-Z"
        ),
        "{section_message}"
    );
}

fn host_with_builder(builder: DrawingDatabaseBuilder) -> HostController {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = std::sync::Arc::new(builder.finish().expect("database"));
    host
}

fn host_run(host: &mut HostController, id: CommandId, payload: CommandPayload) -> CommandOutcome {
    let document = host.document_id;
    let viewport = host.viewport_id;
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id,
                document,
                viewport,
                payload,
            },
        )
        .expect("command")
}

fn host_drawing(host: &HostController) -> DrawingDatabase {
    (*host.application.workspace.documents[&host.document_id].drawing).clone()
}
