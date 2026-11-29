#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn radial_and_center_refusals_are_explicit_and_change_nothing() {
    let (mut app, mut session) = radial_app(2.5);
    let before = revision(&app);
    let cases: Vec<(CommandId, CommandPayload, &str)> = vec![
        // A pick that is not an arc/circle.
        (
            CommandId::DimRadius,
            radial_payload(LINE_ID, point(1.0, 1.0)),
            "arc or circle",
        ),
        (
            CommandId::DimDiameter,
            radial_payload(LINE_ID, point(1.0, 1.0)),
            "arc or circle",
        ),
        (
            CommandId::DimCenter,
            CommandPayload::DimCenter(ref_of(LINE_ID)),
            "arc or circle",
        ),
        // An off-plane entity (normal has an X component).
        (
            CommandId::DimRadius,
            radial_payload(OFF_PLANE_ID, point(0.0, 26.0)),
            "XY plane",
        ),
        (
            CommandId::DimCenter,
            CommandPayload::DimCenter(ref_of(OFF_PLANE_ID)),
            "XY plane",
        ),
        // A location at the centre (no direction).
        (
            CommandId::DimRadius,
            radial_payload(CIRCLE_ID, point(0.0, 0.0)),
            "differ from the arc/circle centre",
        ),
        // An off-plane location.
        (
            CommandId::DimRadius,
            radial_payload(CIRCLE_ID, p3(0.0, 6.0, 5.0)),
            "plane",
        ),
        // A non-finite location.
        (
            CommandId::DimRadius,
            radial_payload(CIRCLE_ID, point(f64::NAN, 6.0)),
            "finite",
        ),
        // A mismatched payload.
        (
            CommandId::DimRadius,
            CommandPayload::Points(vec![point(0.0, 0.0)]),
            "DimRadial",
        ),
        (
            CommandId::DimCenter,
            CommandPayload::Points(vec![point(0.0, 0.0)]),
            "DimCenter",
        ),
    ];
    for (id, payload, needle) in cases {
        let error = execute(&mut app, &mut session, id, payload).unwrap_err();
        let text = format!("{error:?}");
        assert!(
            text.contains(needle),
            "{id:?}: expected {needle:?} in {text}"
        );
    }
    assert_eq!(revision(&app), before, "a refused command must not write");
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn radial_target_from_another_document_is_refused() {
    let (mut app, mut session) = radial_app(0.0);
    let before = revision(&app);
    let mut target = ref_of(CIRCLE_ID);
    target.document = DocumentId(99);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimRadius,
        CommandPayload::DimRadial(Box::new(crate::RadialDimensionCommand {
            target,
            location: point(0.0, 6.0),
        })),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("another document"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn radial_and_center_on_a_missing_layer_are_refused_by_the_shared_funnel() {
    let (mut app, mut session) = radial_app(2.5);
    let before = revision(&app);
    execute(
        &mut app,
        &mut session,
        CommandId::SetActiveLayer,
        CommandPayload::ActiveLayer(LayerId(99)),
    )
    .unwrap();
    let radial = execute(
        &mut app,
        &mut session,
        CommandId::DimRadius,
        radial_payload(CIRCLE_ID, point(0.0, 6.0)),
    )
    .unwrap_err();
    assert!(matches!(radial, CadError::InvalidInput(_)), "{radial:?}");
    let center = execute(
        &mut app,
        &mut session,
        CommandId::DimCenter,
        CommandPayload::DimCenter(ref_of(CIRCLE_ID)),
    )
    .unwrap_err();
    assert!(matches!(center, CadError::InvalidInput(_)), "{center:?}");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn radial_and_center_are_work_only_and_refused_in_viewer_mode() {
    assert!(CommandId::DimRadius.requires_work_mode());
    assert!(CommandId::DimDiameter.requires_work_mode());
    assert!(CommandId::DimCenter.requires_work_mode());
    let (mut app, mut session) = radial_app(2.5);
    session.switch_mode(AppMode::Viewer).unwrap();
    let before = revision(&app);
    for (id, payload) in [
        (
            CommandId::DimRadius,
            radial_payload(CIRCLE_ID, point(0.0, 6.0)),
        ),
        (
            CommandId::DimCenter,
            CommandPayload::DimCenter(ref_of(CIRCLE_ID)),
        ),
    ] {
        let error = execute(&mut app, &mut session, id, payload).unwrap_err();
        assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    }
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn radial_dimension_is_on_the_active_layer_in_one_transaction_and_one_undo_step() {
    let (mut app, mut session) = radial_app(0.0);
    execute(
        &mut app,
        &mut session,
        CommandId::SetActiveLayer,
        CommandPayload::ActiveLayer(LayerId(3)),
    )
    .unwrap();
    let before = revision(&app);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimDiameter,
        radial_payload(CIRCLE_ID, point(0.0, 6.0)),
    )
    .unwrap();
    assert_eq!(out.objects.len(), 1, "one entity for one dimension");
    let changes = out.changes.expect("change set");
    assert_eq!(changes.before, before);
    assert_eq!(changes.after.0, before.0 + 1, "exactly one revision bump");
    assert_eq!(changes.changes.len(), 1, "one entity");
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(out.objects[0].0))
        .expect("the dimension entity");
    assert_eq!(entity.layer, LayerId(3), "on the active layer");
    assert_eq!(entity.object.type_key, "AcDbDimension");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1, "one undo step");
}
#[test]
pub(crate) fn created_radial_dimensions_round_trip_through_the_dxf_export() {
    for (id, location, expected_kind, expected_measurement) in [
        (
            CommandId::DimRadius,
            point(0.0, 6.0),
            DimensionKind::Radius,
            5.0_f64,
        ),
        (
            CommandId::DimDiameter,
            point(6.0, 0.0),
            DimensionKind::Diameter,
            10.0,
        ),
    ] {
        let (mut app, mut session) = radial_app(0.0);
        execute(
            &mut app,
            &mut session,
            id,
            radial_payload(CIRCLE_ID, location),
        )
        .unwrap();
        let stored = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let before = stored
            .entities()
            .filter_map(|entity| match &entity.geometry {
                SemanticGeometry::Dimension(dimension) => Some((**dimension).clone()),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(before.len(), 1, "one created dimension");

        let (bytes, report) = export(&ExportRequest {
            database: &stored,
            document_id: DocumentId(1),
            space: ExportSpace::Model,
            format: ExportFormat::DxfText,
            acis_version: AcisVersion::default(),
            dxf_target: DxfTarget::default(),
            limits: ExportLimits::default(),
            units: Some(UnitContext::drawing_units()),
        })
        .expect("export succeeds");
        assert!(
            report.counts.converted >= 1,
            "the created dimension is recorded as converted"
        );

        let request = ImportRequest {
            document: DocumentId(1),
            database: DatabaseId(1),
            bytes: Arc::from(bytes.into_boxed_slice()),
            limits: ImportLimits::default(),
            generation: 0,
            xref: None,
        };
        let imported = AcadrustImporter::new()
            .import(&request, &|| false)
            .expect("re-import succeeds");
        let after = imported
            .database
            .entities()
            .filter_map(|entity| match &entity.geometry {
                SemanticGeometry::Dimension(dimension) => Some((**dimension).clone()),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(
            after.len(),
            1,
            "the created dimension survives as a Dimension"
        );
        assert_eq!(after[0].kind(), expected_kind);
        assert!(
            approx(after[0].measurement(), expected_measurement),
            "the measurement survives: {}",
            after[0].measurement()
        );
        assert_eq!(
            radial_points(&after[0]),
            radial_points(&before[0]),
            "the definition points survive the round trip"
        );
    }
}
