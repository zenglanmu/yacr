
#[test]
fn hidden_or_unmapped_copy_layers_keep_the_existing_refusals() {
    // A hidden `VIEW_FRONT` layer: the layer table hides the copy even though
    // the front viewport still maps it.
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], model_lines());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let copy = copy_line_by_length(&app, "VIEW_FRONT", 100.0);
    execute_payload(
        &mut app,
        &mut session,
        CommandId::SetLayerProperty,
        CommandPayload::DashLayer(DashLayerOps::Off(vec!["VIEW_FRONT".into()])),
    )
    .expect("-LAYER OFF hides VIEW_FRONT");
    assert!(
        !drawing(&app)
            .layer(layer_id(&app, "VIEW_FRONT"))
            .unwrap()
            .visible
    );
    let before_revision = revision(&app);
    let before_entities = entity_count(&app);
    select(&mut session, copy);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("a hidden copy layer is not in view");
    assert!(
        format!("{error}").contains("drawsmartdim.not_in_view"),
        "{error}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), before_entities);

    // A manual `VIEW_CUSTOM` layer that no viewport shows.
    let mut entities = model_lines();
    let mut custom = line3(20, (0.0, 0.0, 0.0), (10.0, 0.0, 0.0));
    custom.layer = LayerId(1);
    entities.push(custom);
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true), (LayerId(1), "VIEW_CUSTOM", true)],
        entities,
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before_revision = revision(&app);
    let before_entities = entity_count(&app);
    select(&mut session, 20);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("an unmapped copy layer is not in view");
    assert!(
        format!("{error}").contains("drawsmartdim.not_in_view"),
        "{error}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), before_entities);
}

#[test]
fn paper_rows_keep_the_existing_refusals_and_two_copy_lines_are_dimensioned() {
    // A plain paper row is still not a model row.
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], model_lines());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let paper = drawing(&app)
        .entities()
        .find(|entity| matches!(entity.space, SpaceId::Paper(_)))
        .expect("title block paper row")
        .id
        .0;
    let before_revision = revision(&app);
    let before_entities = entity_count(&app);
    select(&mut session, paper);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("a paper row is not a model row");
    assert!(
        format!("{error}").contains("drawsmartdim.not_model"),
        "{error}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), before_entities);

    // Two selected copy lines on the same displayed `VIEW_FRONT` layer take
    // the angle/parallel path through that layer's viewport: the X copy is
    // horizontal and the Z copy is vertical in the front view, so the acute
    // angle is 90 degrees and the result is one arc plus the angle text.
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], model_lines());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let first = copy_line_by_length(&app, "VIEW_FRONT", 100.0);
    let second = copy_line_by_length(&app, "VIEW_FRONT", 20.0);
    let before_revision = revision(&app);
    let before_entities = entity_count(&app);
    select_many(&mut session, &[first, second]);
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("two copy lines on the same view layer take the angle path");
    assert_eq!(outcome.objects.len(), 2, "angle arc and angle text");
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(entity_count(&app), before_entities + 2);
    let texts = paper_texts(&app);
    assert!(
        texts.iter().any(|text| text == "90.00°"),
        "expected 90.00° in {texts:?}"
    );
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.smart_dimension");
    assert!(
        diagnostic.message.contains("measured angle 90.00 degrees"),
        "{}",
        diagnostic.message
    );
    assert_inside_viewport(&app, &session, &outcome, 1);
    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(entity_count(&app), before_entities);
}

fn box_body(id: u128) -> DbEntity {
    let mut mesh = Mesh::default();
    for x in [0.0, 100.0] {
        for y in [0.0, 60.0] {
            for z in [0.0, 40.0] {
                mesh.vertices.push(p3(x, y, z));
            }
        }
    }
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Unknown,
            exact: BodyExact::Unavailable {
                reason: "display-only section fixture".into(),
            },
            display: BodyDisplay {
                mesh,
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Approximate { error_bound: None },
                completeness: Completeness::Partial(vec!["display-only section fixture".into()]),
            },
        })),
        draw_order: id as i64,
    }
}

fn section_model() -> Vec<DbEntity> {
    vec![
        line3(1, (0.0, 0.0, 0.0), (100.0, 0.0, 0.0)),
        line3(2, (100.0, 0.0, 0.0), (100.0, 60.0, 0.0)),
        line3(3, (100.0, 60.0, 0.0), (0.0, 60.0, 0.0)),
        line3(4, (0.0, 60.0, 0.0), (0.0, 0.0, 0.0)),
        box_body(10),
    ]
}

#[test]
fn section_copy_line_uses_the_section_viewport() {
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], section_model());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    execute_payload(
        &mut app,
        &mut session,
        CommandId::SectionView,
        CommandPayload::SectionView(crate::SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: None,
            hatch_scale: None,
            view_scale: None,
            pattern: None,
        }),
    )
    .expect("SECTIONVIEW");
    let layer = layer_id_prefixed(&app, "SECTION_");
    let copy = copy_matching(&app, layer, |entity| match &entity.geometry {
        SemanticGeometry::Line { start, end } => {
            (start.x.abs() <= 1e-9
                && start.y.abs() <= 1e-9
                && (end.x - 100.0).abs() <= 1e-9
                && end.y.abs() <= 1e-9)
                || (end.x.abs() <= 1e-9
                    && end.y.abs() <= 1e-9
                    && (start.x - 100.0).abs() <= 1e-9
                    && start.y.abs() <= 1e-9)
        }
        _ => false,
    });
    assert_success(
        &mut app,
        &mut session,
        copy,
        4,
        "100.00",
        "measured 100.00",
        1,
    );
}

fn detail_model() -> Vec<DbEntity> {
    vec![
        line3(1, (0.0, 0.0, 0.0), (100.0, 0.0, 0.0)),
        line3(2, (100.0, 0.0, 0.0), (100.0, 60.0, 0.0)),
        line3(3, (100.0, 60.0, 0.0), (0.0, 60.0, 0.0)),
        line3(4, (0.0, 60.0, 0.0), (0.0, 0.0, 0.0)),
        line3(5, (70.0, 35.0, 0.0), (80.0, 35.0, 0.0)),
        line3(6, (80.0, 35.0, 0.0), (80.0, 45.0, 0.0)),
        line3(7, (80.0, 45.0, 0.0), (70.0, 45.0, 0.0)),
        line3(8, (70.0, 45.0, 0.0), (70.0, 35.0, 0.0)),
        line3(9, (0.0, 45.0, 0.0), (100.0, 45.0, 0.0)),
    ]
}

#[test]
fn detail_copy_line_uses_the_detail_viewport() {
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], detail_model());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    execute_payload(
        &mut app,
        &mut session,
        CommandId::DetailView,
        CommandPayload::DetailView(crate::DetailViewInput::Circle {
            center: [75.0, 40.0],
            radius: 18.0,
            scale: None,
        }),
    )
    .expect("DETAILVIEW");
    let layer = layer_id_prefixed(&app, "DETAIL_");
    let copy = copy_matching(&app, layer, |entity| match &entity.geometry {
        SemanticGeometry::Line { start, end } => {
            ((start.x - 70.0).abs() <= 1e-9
                && (start.y - 35.0).abs() <= 1e-9
                && (end.x - 80.0).abs() <= 1e-9
                && (end.y - 35.0).abs() <= 1e-9)
                || ((start.x - 80.0).abs() <= 1e-9
                    && (start.y - 35.0).abs() <= 1e-9
                    && (end.x - 70.0).abs() <= 1e-9
                    && (end.y - 35.0).abs() <= 1e-9)
        }
        _ => false,
    });
    assert_success(
        &mut app,
        &mut session,
        copy,
        4,
        "10.00",
        "measured 10.00",
        1,
    );
}
