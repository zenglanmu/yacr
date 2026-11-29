#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn angular_and_ordinate_refusals_are_explicit_and_change_nothing() {
    let (mut app, mut session) = angular_app();
    let before = revision(&app);
    let cases: Vec<(CommandId, CommandPayload, &str)> = vec![
        // A pick that is not a straight line.
        (
            CommandId::DimAngular,
            two_line_payload(LINE1_ID, ARC_ID, point(1.0, 1.0)),
            "straight-line",
        ),
        // Parallel/collinear lines have no vertex.
        (
            CommandId::DimAngular,
            two_line_payload(LINE1_ID, PARALLEL_ID, point(1.0, 1.0)),
            "non-parallel, non-collinear",
        ),
        // An off-plane line endpoint.
        (
            CommandId::DimAngular,
            two_line_payload(LINE1_ID, OFF_PLANE_ID, point(1.0, 1.0)),
            "+Z plane",
        ),
        // A location at the intersection cannot select a sector.
        (
            CommandId::DimAngular,
            two_line_payload(LINE1_ID, LINE2_ID, point(0.0, 0.0)),
            "intersection",
        ),
        // A non-finite location.
        (
            CommandId::DimAngular,
            two_line_payload(LINE1_ID, LINE2_ID, point(f64::NAN, 1.0)),
            "finite",
        ),
        // The three-point form refuses coincident side rays and a location at the
        // vertex.
        (
            CommandId::DimAngular,
            three_point_payload(
                point(0.0, 0.0),
                point(1.0, 0.0),
                point(2.0, 0.0),
                point(0.5, 1.0),
            ),
            "same ray",
        ),
        (
            CommandId::DimAngular,
            three_point_payload(
                point(0.0, 0.0),
                point(1.0, 0.0),
                point(0.0, 1.0),
                point(0.0, 0.0),
            ),
            "vertex",
        ),
        // A mismatched payload.
        (
            CommandId::DimAngular,
            CommandPayload::Points(vec![point(0.0, 0.0)]),
            "DimAngular",
        ),
        // DIMORDINATE: a zero-length leader, an off-plane pair, a non-finite
        // point and a mismatched payload.
        (
            CommandId::DimOrdinate,
            ordinate_payload(point(1.0, 1.0), point(1.0, 1.0), None),
            "distinct",
        ),
        (
            CommandId::DimOrdinate,
            ordinate_payload(point(1.0, 1.0), p3(1.0, 5.0, 3.0), None),
            "+Z plane",
        ),
        (
            CommandId::DimOrdinate,
            ordinate_payload(point(f64::NAN, 1.0), point(1.0, 5.0), None),
            "finite",
        ),
        (
            CommandId::DimOrdinate,
            CommandPayload::Points(vec![point(0.0, 0.0)]),
            "DimOrdinate",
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
pub(crate) fn angular_and_ordinate_are_work_only_and_refused_in_viewer_mode() {
    assert!(CommandId::DimAngular.requires_work_mode());
    assert!(CommandId::DimOrdinate.requires_work_mode());
    let (mut app, mut session) = angular_app();
    session.switch_mode(AppMode::Viewer).unwrap();
    let before = revision(&app);
    for (id, payload) in [
        (
            CommandId::DimAngular,
            two_line_payload(LINE1_ID, LINE2_ID, point(1.0, 1.0)),
        ),
        (
            CommandId::DimOrdinate,
            ordinate_payload(point(1.0, 1.0), point(1.0, 5.0), None),
        ),
    ] {
        let error = execute(&mut app, &mut session, id, payload).unwrap_err();
        assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    }
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn angular_and_ordinate_land_on_the_active_layer_in_one_transaction_and_one_undo() {
    for (id, payload) in [
        (
            CommandId::DimAngular,
            two_line_payload(LINE1_ID, LINE2_ID, point(2.0, 0.5)),
        ),
        (
            CommandId::DimOrdinate,
            ordinate_payload(point(3.0, 4.0), point(3.0, 9.0), None),
        ),
    ] {
        let (mut app, mut session) = angular_app();
        execute(
            &mut app,
            &mut session,
            CommandId::SetActiveLayer,
            CommandPayload::ActiveLayer(LayerId(3)),
        )
        .unwrap();
        let before = revision(&app);
        let out = execute(&mut app, &mut session, id, payload).unwrap();
        assert_eq!(out.objects.len(), 1, "{id:?}: one entity");
        let changes = out.changes.expect("change set");
        assert_eq!(changes.before, before);
        assert_eq!(changes.after.0, before.0 + 1, "{id:?}: one revision bump");
        assert_eq!(changes.changes.len(), 1, "{id:?}: one inserted entity");
        let entity = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(out.objects[0].0))
            .expect("the dimension entity");
        assert_eq!(entity.layer, LayerId(3), "{id:?}: active layer");
        assert_eq!(entity.object.type_key, "AcDbDimension");
        assert_eq!(
            app.history[&DocumentId(1)].undo_depth(),
            1,
            "{id:?}: one undo step"
        );
    }
}
#[test]
pub(crate) fn angular_and_ordinate_on_a_missing_layer_are_refused_by_the_shared_funnel() {
    let (mut app, mut session) = angular_app();
    execute(
        &mut app,
        &mut session,
        CommandId::SetActiveLayer,
        CommandPayload::ActiveLayer(LayerId(99)),
    )
    .unwrap();
    let before = revision(&app);
    for (id, payload) in [
        (
            CommandId::DimAngular,
            two_line_payload(LINE1_ID, LINE2_ID, point(2.0, 0.5)),
        ),
        (
            CommandId::DimOrdinate,
            ordinate_payload(point(3.0, 4.0), point(3.0, 9.0), None),
        ),
    ] {
        let error = execute(&mut app, &mut session, id, payload).unwrap_err();
        assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    }
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn angular_line_pick_from_another_document_is_refused() {
    let (mut app, mut session) = angular_app();
    let before = revision(&app);
    let mut second = ref_of(LINE2_ID);
    second.document = DocumentId(99);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimAngular,
        CommandPayload::DimAngular(Box::new(crate::AngularDimensionInput::TwoLine {
            first: ref_of(LINE1_ID),
            second,
            location: point(2.0, 0.5),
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
pub(crate) fn created_angular_and_ordinate_dimensions_round_trip_through_the_dxf_export() {
    let cases: Vec<(&str, CommandId, CommandPayload)> = vec![
        (
            "two-line",
            CommandId::DimAngular,
            two_line_payload(LINE1_ID, LINE2_ID, point(2.0, 0.5)),
        ),
        (
            "three-point",
            CommandId::DimAngular,
            three_point_payload(
                point(0.0, 0.0),
                point(10.0, 0.0),
                point(0.0, 10.0),
                point(1.0, 1.0),
            ),
        ),
        (
            "ordinate",
            CommandId::DimOrdinate,
            ordinate_payload(point(3.0, 4.0), point(3.0, 9.0), None),
        ),
    ];
    for (label, id, payload) in cases {
        let (mut app, mut session) = angular_app();
        execute(&mut app, &mut session, id, payload).unwrap();
        let stored = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let before = stored
            .entities()
            .filter_map(|entity| match &entity.geometry {
                SemanticGeometry::Dimension(dimension) => Some((**dimension).clone()),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(before.len(), 1, "{label}: one created dimension");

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
            "{label}: recorded as converted"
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
        assert_eq!(after.len(), 1, "{label}: survives as a Dimension");
        assert_eq!(after[0].kind(), before[0].kind(), "{label}: same kind");
        assert_eq!(
            after[0].definition().points,
            before[0].definition().points,
            "{label}: the definition points survive the round trip"
        );
        assert!(
            approx(after[0].measurement(), before[0].measurement()),
            "{label}: the measurement survives: {} vs {}",
            after[0].measurement(),
            before[0].measurement()
        );
    }
}
