#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_target_already_on_its_row_is_a_noop_with_no_transaction() {
    // Build the two targets exactly at Auto rows 1 and 2 (spacing 5, base at
    // y −10) — the style DIMDLI 4 is deliberately different and must not be read.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(ent(
        BASE_ID,
        linear_entity(
            point(0.0, 0.0),
            point(10.0, 0.0),
            point(5.0, -10.0),
            0.0,
            4.0,
        ),
        0,
    ))
    .unwrap();
    b.insert_entity(ent(
        TARGET_A,
        linear_entity(
            point(20.0, 5.0),
            point(30.0, 5.0),
            point(5.0, -15.0),
            0.0,
            4.0,
        ),
        1,
    ))
    .unwrap();
    b.insert_entity(ent(
        TARGET_B,
        linear_entity(
            point(40.0, 0.0),
            point(50.0, 0.0),
            point(5.0, -20.0),
            0.0,
            4.0,
        ),
        2,
    ))
    .unwrap();
    let mut style = cad_db::DimStyle::standard_metric(DimStyleId(0));
    style.dim_line_increment = 4.0;
    b.insert_dim_style(style).unwrap();
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([7u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);

    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    select(&mut session, &[BASE_ID, TARGET_A, TARGET_B]);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimSpace,
        CommandPayload::None,
    )
    .unwrap();
    assert!(out.changes.is_none(), "no transaction");
    assert_eq!(out.diagnostics[0].code, "dimspace.unchanged");
    assert_eq!(revision(&app), before_revision, "no revision bump");
    assert_eq!(undo_depth(&app), before_undo, "no undo entry");
}
#[test]
pub(crate) fn refusals_are_named_and_change_nothing() {
    let (mut app, mut session) = default_app();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let cases: Vec<(Vec<u128>, &str)> = vec![
        (vec![BASE_ID], "dimspace.selection"),
        (vec![BASE_ID, RADIAL_ID], "dimspace.kind"),
        (vec![BASE_ID, LINE_ID], "dimspace.not_dimension"),
        (vec![BASE_ID, PAPER_ID], "dimspace.space"),
    ];
    for (ids, code) in cases {
        select(&mut session, &ids);
        let error = execute(
            &mut app,
            &mut session,
            CommandId::DimSpace,
            CommandPayload::None,
        )
        .unwrap_err();
        assert!(
            format!("{error:?}").contains(code),
            "{ids:?}: expected {code}, got {error:?}"
        );
        assert_eq!(revision(&app), before_revision, "{code} bumps no revision");
        assert_eq!(undo_depth(&app), before_undo, "{code} records no undo");
    }
    // A payload is refused by name: the selection is the whole input.
    select(&mut session, &[BASE_ID, TARGET_A]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimSpace,
        CommandPayload::Points(vec![point(0.0, 0.0)]),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("dimspace.payload"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before_revision);
}
#[test]
pub(crate) fn bad_explicit_spacing_and_an_undecidable_normal_are_refused() {
    // A negative explicit spacing is refused by name; 0 is the align form (see
    // `explicit_zero_aligns_every_target_on_the_base_dimension_line`).
    let (mut app, mut session) = default_app();
    select(&mut session, &[BASE_ID, TARGET_A]);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimSpace,
        CommandPayload::DimSpace(Some(-1.0)),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("dimspace.bad_spacing"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);

    // A base dimension line on its measured segment leaves the side undecidable.
    let (mut app, mut session) = space_app(4.0, point(5.0, 0.0), 2.5);
    select(&mut session, &[BASE_ID, TARGET_A]);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimSpace,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("dimspace.undecidable_normal"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn auto_uses_the_style_text_height_not_the_zero_measurement() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(ent(
        BASE_ID,
        linear_entity(
            point(5.0, 0.0),
            point(5.0, 0.0),
            point(5.0, -10.0),
            0.0,
            4.0,
        ),
        0,
    ))
    .unwrap();
    b.insert_entity(ent(
        TARGET_A,
        linear_entity(
            point(20.0, 5.0),
            point(30.0, 5.0),
            point(25.0, -3.0),
            0.0,
            4.0,
        ),
        1,
    ))
    .unwrap();
    let mut style = cad_db::DimStyle::standard_metric(DimStyleId(0));
    style.dim_line_increment = 4.0;
    b.insert_dim_style(style).unwrap();
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([7u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);

    let before = revision(&app);
    select(&mut session, &[BASE_ID, TARGET_A]);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimSpace,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(
        out.changes.as_ref().expect("a transaction").after.0,
        before.0 + 1
    );
    // Auto is 2 x 2.5 = 5 even though the base measures zero.
    assert_eq!(linear_points(&stored(&app, TARGET_A)).2, point(5.0, -15.0));
    assert_eq!(out.diagnostics[0].code, "dimspace.applied");
}
#[test]
pub(crate) fn explicit_zero_aligns_every_target_on_the_base_dimension_line() {
    let (mut app, mut session) = default_app();
    select(&mut session, &[BASE_ID, TARGET_A, TARGET_B]);
    let before_undo = undo_depth(&app);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimSpace,
        CommandPayload::DimSpace(Some(0.0)),
    )
    .unwrap();
    assert_eq!(out.objects.len(), 2);
    assert_eq!(linear_points(&stored(&app, TARGET_A)).2, point(5.0, -10.0));
    assert_eq!(linear_points(&stored(&app, TARGET_B)).2, point(5.0, -10.0));
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert!(
        out.diagnostics[0].message.contains("aligned"),
        "{}",
        out.diagnostics[0].message
    );
}
#[test]
pub(crate) fn auto_refuses_a_base_style_without_a_positive_text_height() {
    let (mut app, mut session) = space_app(4.0, point(5.0, -10.0), 0.0);
    select(&mut session, &[BASE_ID, TARGET_A]);
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimSpace,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("dimspace.style_height"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn angular_dimensions_are_spaced_concentrically() {
    const ANGULAR_BASE: u128 = 708;
    const ANGULAR_TARGET: u128 = 709;

    let angular = |id: u128, arc_point: Point3, order: i64| {
        ent_in_space(
            id,
            SemanticGeometry::Dimension(Box::new(synthesized(
                DimensionKind::Angular3Pt,
                DimensionPoints::Angular3Pt {
                    vertex: point(0.0, 0.0),
                    first: point(10.0, 0.0),
                    second: point(0.0, 10.0),
                    arc_point,
                },
                4.0,
            ))),
            order,
            SpaceId::Model,
        )
    };
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(angular(ANGULAR_BASE, point(3.5, 3.5), 0))
        .unwrap();
    b.insert_entity(angular(ANGULAR_TARGET, point(1.0, 1.0), 1))
        .unwrap();
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([7u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    select(&mut session, &[ANGULAR_BASE, ANGULAR_TARGET]);

    execute(
        &mut app,
        &mut session,
        CommandId::DimSpace,
        CommandPayload::DimSpace(Some(2.0)),
    )
    .unwrap();

    let base_radius = (3.5f64 * 3.5 + 3.5 * 3.5).sqrt();
    let stored = stored(&app, ANGULAR_TARGET);
    let DimensionPoints::Angular3Pt { arc_point, .. } = &stored.definition().points else {
        panic!("expected Angular3Pt points");
    };
    let radius = arc_point.x.hypot(arc_point.y);
    assert!(
        approx(radius, base_radius + 2.0),
        "target radius {radius} must be base {base_radius} + 2"
    );
    // The target's own radial direction is preserved.
    assert!(
        approx(arc_point.x, arc_point.y),
        "direction stays 45 degrees: {arc_point:?}"
    );
}
#[test]
pub(crate) fn dimspace_is_work_only_and_refused_in_viewer_mode() {
    assert!(CommandId::DimSpace.requires_work_mode());
    let (mut app, mut session) = default_app();
    select(&mut session, &[BASE_ID, TARGET_A]);
    session.switch_mode(AppMode::Viewer).unwrap();
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimSpace,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), before);
}
