#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn polyline_fillet_and_chamfer_refuse_a_bad_selection() {
    // Nothing selected.
    let (mut app, mut session) = l_polyline_app();
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::FilletPolyline,
        "fillet.polyline_selection",
        false,
    );
    // Two selected.
    let (mut app, mut session) = l_polyline_app();
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    select(&mut app, &mut session, &[1, 3]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::FilletPolyline,
        "fillet.polyline_selection",
        false,
    );
    // A payload is refused: the selection is the whole input.
    let (mut app, mut session) = l_polyline_app();
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    select(&mut app, &mut session, &[1]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::FilletPolyline,
        CommandPayload::Points(vec![point(0.0, 0.0)]),
    )
    .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("fillet.polyline_invalid_payload"),
        "{error}"
    );

    // Another document's ref, a block-instance member, a sub-element and a
    // missing entity.
    let (mut app, mut session) = l_polyline_app();
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    for (reference, unsupported) in [
        (
            SelectionRef {
                document: DocumentId(2),
                entity: EntityId(1),
                instance: InstancePath::default(),
                sub_element: None,
            },
            false,
        ),
        (
            SelectionRef {
                document: DocumentId(1),
                entity: EntityId(1),
                instance: InstancePath(vec![EntityId(1)]),
                sub_element: None,
            },
            true,
        ),
        (
            SelectionRef {
                document: DocumentId(1),
                entity: EntityId(1),
                instance: InstancePath::default(),
                sub_element: Some(SubElementId {
                    source_key: "edge:0".into(),
                    topology_revision: Revision(0),
                }),
            },
            true,
        ),
        (
            SelectionRef {
                document: DocumentId(1),
                entity: EntityId(99),
                instance: InstancePath::default(),
                sub_element: None,
            },
            false,
        ),
    ] {
        let expected = if reference.entity == EntityId(99) {
            "fillet.polyline_target_missing"
        } else {
            "fillet.polyline_not_addressable"
        };
        session.selection.replace(vec![reference]);
        assert_refused(
            &mut app,
            &mut session,
            CommandId::FilletPolyline,
            expected,
            unsupported,
        );
    }
}
/// Run a command that must be refused with **no** state change at all.
pub(crate) fn assert_refused(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    expected_code: &str,
    unsupported: bool,
) {
    let rev = revision(app);
    let depth = undo_depth(app);
    let before = stored_entity(app, 1);
    let error = execute(app, session, id, CommandPayload::None).unwrap_err();
    let text = error.to_string();
    assert!(text.contains(expected_code), "{text}");
    if unsupported {
        assert!(matches!(error, CadError::Unsupported(_)), "{error:?}");
    } else {
        assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    }
    assert_eq!(revision(app), rev, "a refused edit changes nothing");
    assert_eq!(
        undo_depth(app),
        depth,
        "a refused edit records no undo step"
    );
    let after = stored_entity(app, 1);
    assert_eq!(after.geometry, before.geometry);
    assert_eq!(after.object.revision, before.object.revision);
}
#[test]
pub(crate) fn a_rounded_polyline_round_trips_through_the_dxf_export() {
    let (mut app, mut session) = l_polyline_app();
    set_number(&mut session, ToolParameter::FilletRadius, 5.0);
    select(&mut app, &mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::FilletPolyline,
        CommandPayload::None,
    )
    .expect("FILLET POLYLINE runs");
    let (expected_points, expected_bulges, _) = stored_polyline(&app, 1);

    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let (bytes, report) = export(&ExportRequest {
        database: &drawing,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        acis_version: cad_connector_acadrust::export::AcisVersion::default(),
        dxf_target: cad_connector_acadrust::export::DxfTarget::default(),
        limits: ExportLimits::default(),
        units: Some(UnitContext::drawing_units()),
    })
    .expect("export succeeds");
    assert!(
        report.counts.exact >= 1,
        "the LWPOLYLINE is written exactly"
    );
    assert_eq!(report.counts.dropped, 0);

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
    let polylines: Vec<(Vec<Point3>, Vec<f64>)> = imported
        .database
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Polyline { points, bulges, .. } => {
                Some((points.clone(), bulges.clone()))
            }
            _ => None,
        })
        .collect();
    let matching: Vec<&(Vec<Point3>, Vec<f64>)> = polylines
        .iter()
        .filter(|(points, _)| points.len() == expected_points.len())
        .collect();
    let (points, bulges) = matching[0];
    assert_eq!(matching.len(), 1);
    assert_points(points, &expected_points);
    assert_eq!(bulges.len(), expected_bulges.len());
    for (a, b) in bulges.iter().zip(&expected_bulges) {
        assert!(
            (a - b).abs() < 1e-9,
            "a preserved bulge differs: {a} vs {b}"
        );
    }
}
