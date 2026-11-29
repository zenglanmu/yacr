#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn the_whole_batch_is_one_transaction_and_one_undo_step() {
    let (mut app, mut session) = default_app();
    let rows = entity_count(&app);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimBaseline,
        payload(
            ref_of(BASE_ID),
            vec![point(20.0, 0.0), point(30.0, 0.0), point(45.0, 0.0)],
        ),
    )
    .unwrap();
    assert_eq!(out.objects.len(), 3);
    assert_eq!(entity_count(&app), rows + 3);
    assert_eq!(undo_depth(&app), 1, "one undo step for all three rows");
    // Every row is on the **active** layer.
    execute(
        &mut app,
        &mut session,
        CommandId::SetActiveLayer,
        CommandPayload::ActiveLayer(LayerId(3)),
    )
    .unwrap();
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimContinue,
        payload(ref_of(BASE_ID), vec![point(20.0, 0.0), point(30.0, 0.0)]),
    )
    .unwrap();
    for object in &out.objects {
        let entity = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(object.0))
            .expect("the chained dimension");
        assert_eq!(entity.layer, LayerId(3));
    }
    assert_eq!(undo_depth(&app), 2);

    // One undo removes every row of the first batch, not just the last.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(entity_count(&app), rows, "both batches are undone");
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn every_refusal_is_named_and_writes_nothing() {
    // A ref that carries an instance path (a block-instance member) and one that
    // carries a sub-element: neither is a directly addressable dimension.
    let mut instance_ref = ref_of(BASE_ID);
    instance_ref.instance = InstancePath(vec![EntityId(999)]);
    let mut sub_element_ref = ref_of(BASE_ID);
    sub_element_ref.sub_element = Some(SubElementId {
        source_key: "face".into(),
        topology_revision: Revision(0),
    });
    // A base from another document.
    let mut other_document = ref_of(BASE_ID);
    other_document.document = DocumentId(99);
    let mut off_plane = point(20.0, 0.0);
    off_plane.z = 3.0;

    let cases: Vec<(&str, CommandId, CommandPayload, &str)> = vec![
        (
            "non-dimension base",
            CommandId::DimBaseline,
            payload(ref_of(LINE_ID), vec![point(20.0, 0.0)]),
            "must be a linear dimension",
        ),
        (
            "aligned base",
            CommandId::DimBaseline,
            payload(ref_of(ALIGNED_ID), vec![point(20.0, 0.0)]),
            "an aligned dimension",
        ),
        (
            "radius base",
            CommandId::DimContinue,
            payload(ref_of(RADIAL_ID), vec![point(20.0, 0.0)]),
            "a radius dimension",
        ),
        (
            "ordinate base",
            CommandId::DimContinue,
            payload(ref_of(ORDINATE_ID), vec![point(20.0, 0.0)]),
            "an ordinate dimension",
        ),
        (
            "missing base",
            CommandId::DimBaseline,
            payload(ref_of(999), vec![point(20.0, 0.0)]),
            "does not exist",
        ),
        (
            "instance-path base",
            CommandId::DimBaseline,
            payload(instance_ref, vec![point(20.0, 0.0)]),
            "block-instance member",
        ),
        (
            "sub-element base",
            CommandId::DimContinue,
            payload(sub_element_ref, vec![point(20.0, 0.0)]),
            "sub-element",
        ),
        (
            "cross-document base",
            CommandId::DimBaseline,
            payload(other_document, vec![point(20.0, 0.0)]),
            "another document",
        ),
        (
            "zero points",
            CommandId::DimBaseline,
            payload(ref_of(BASE_ID), Vec::new()),
            "at least one picked point",
        ),
        (
            "non-finite point",
            CommandId::DimContinue,
            payload(ref_of(BASE_ID), vec![point(f64::NAN, 0.0)]),
            "must all be finite",
        ),
        (
            "off-plane point",
            CommandId::DimContinue,
            payload(ref_of(BASE_ID), vec![off_plane]),
            "+Z plane",
        ),
        (
            "degenerate baseline row",
            CommandId::DimBaseline,
            payload(ref_of(BASE_ID), vec![point(0.0, 0.0)]),
            "degenerate",
        ),
        (
            "non-advancing continue segment",
            CommandId::DimContinue,
            payload(ref_of(BASE_ID), vec![point(5.0, 0.0)]),
            "advance",
        ),
        (
            "zero-length continue segment",
            CommandId::DimContinue,
            payload(ref_of(BASE_ID), vec![point(10.0, 0.0)]),
            "advance",
        ),
    ];
    for (label, id, payload, reason) in cases {
        let (mut app, mut session) = default_app();
        let before = revision(&app);
        let error = execute(&mut app, &mut session, id, payload)
            .expect_err(&format!("{label} must be refused"));
        assert!(
            format!("{error:?}").contains(reason),
            "{label}: expected '{reason}' in {error:?}"
        );
        assert_eq!(revision(&app), before, "{label}: nothing written");
        assert_eq!(undo_depth(&app), 0, "{label}: no undo entry");
    }
}
#[test]
pub(crate) fn an_undecidable_stacking_side_is_refused_instead_of_guessed() {
    // The base's dimension line lies exactly on the measured segment, so the
    // dot product the ADR uses to pick the normal's sign is zero.
    let (mut app, mut session) = chain_app(3.75, point(5.0, 0.0));
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimBaseline,
        payload(ref_of(BASE_ID), vec![point(20.0, 0.0)]),
    )
    .unwrap_err();
    assert!(format!("{error:?}").contains("cannot decide"), "{error:?}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn a_missing_active_layer_and_viewer_mode_are_refused_by_name() {
    // Missing layer: the shared insert funnel refuses after every input was
    // resolved, and opens no transaction.
    let (mut app, mut session) = default_app();
    execute(
        &mut app,
        &mut session,
        CommandId::SetActiveLayer,
        CommandPayload::ActiveLayer(LayerId(99)),
    )
    .unwrap();
    let before = revision(&app);
    for id in [CommandId::DimBaseline, CommandId::DimContinue] {
        let error = execute(
            &mut app,
            &mut session,
            id,
            payload(ref_of(BASE_ID), vec![point(20.0, 0.0)]),
        )
        .unwrap_err();
        assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
        assert_eq!(revision(&app), before);
    }
    assert_eq!(undo_depth(&app), 0);

    // Viewer mode: Work-only, refused before anything is resolved.
    let (mut app, mut session) = default_app();
    session.switch_mode(AppMode::Viewer).unwrap();
    let before = revision(&app);
    for id in [CommandId::DimBaseline, CommandId::DimContinue] {
        let error = execute(
            &mut app,
            &mut session,
            id,
            payload(ref_of(BASE_ID), vec![point(20.0, 0.0)]),
        )
        .unwrap_err();
        assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
        assert_eq!(revision(&app), before);
    }
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn a_base_deleted_after_the_pick_is_refused_at_apply_time() {
    let (mut app, mut session) = default_app();
    // Erase the base between the pick and the Confirm: the command re-reads it,
    // so a stale pick can never retarget or silently create a thin-air base.
    session.selection = SelectionSet::from_refs(vec![ref_of(BASE_ID)]);
    execute(
        &mut app,
        &mut session,
        CommandId::EraseEntities,
        CommandPayload::None,
    )
    .unwrap();
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::DimBaseline,
        payload(ref_of(BASE_ID), vec![point(20.0, 0.0)]),
    )
    .unwrap_err();
    assert!(format!("{error:?}").contains("does not exist"), "{error:?}");
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn created_rows_round_trip_through_the_dxf_export() {
    let (mut app, mut session) = default_app();
    execute(
        &mut app,
        &mut session,
        CommandId::DimBaseline,
        payload(
            ref_of(BASE_ID),
            vec![point(20.0, 0.0), point(30.0, 0.0), point(45.0, 0.0)],
        ),
    )
    .unwrap();
    let stored_drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let before: Vec<DimensionGeometry> = stored_drawing
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Dimension(dimension) => Some((**dimension).clone()),
            _ => None,
        })
        .collect();
    // The fixture carries four dimensions and the command added three rows.
    assert_eq!(before.len(), 7);

    let (bytes, report) = export(&ExportRequest {
        database: &stored_drawing,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        acis_version: AcisVersion::default(),
        dxf_target: DxfTarget::default(),
        limits: ExportLimits::default(),
        units: Some(UnitContext::drawing_units()),
    })
    .expect("export succeeds");
    assert!(report.counts.converted >= 7, "every dimension is converted");

    let imported = AcadrustImporter::new()
        .import(
            &ImportRequest {
                document: DocumentId(1),
                database: DatabaseId(1),
                bytes: Arc::from(bytes.into_boxed_slice()),
                limits: ImportLimits::default(),
                generation: 0,
                xref: None,
            },
            &|| false,
        )
        .expect("re-import succeeds");
    let after: Vec<DimensionGeometry> = imported
        .database
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Dimension(dimension) => Some((**dimension).clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        after.len(),
        before.len(),
        "every dimension comes back as a real DIMENSION entity"
    );
    // The three created rows keep their kind, definition points and measurement.
    for row in before.iter().filter(|dimension| {
        matches!(dimension.kind(), DimensionKind::Linear { .. })
            && linear_points(dimension).2.y < -10.0
    }) {
        let found = after
            .iter()
            .find(|candidate| {
                candidate.kind() == row.kind()
                    && candidate.definition().points == row.definition().points
            })
            .unwrap_or_else(|| panic!("row {:?} did not survive", linear_points(row)));
        assert!(approx(found.measurement(), row.measurement()));
    }
    assert_eq!(
        before
            .iter()
            .filter(|dimension| linear_points_filtered(dimension))
            .count(),
        3,
        "the three created rows are stacked below the base"
    );
}
/// Whether a dimension's dimension line is one of the stacked rows (below the
/// fixture base line at `y = -10`).
pub(crate) fn linear_points_filtered(dimension: &DimensionGeometry) -> bool {
    match dimension.kind() {
        DimensionKind::Linear { .. } => {
            let (_, _, line) = linear_points(dimension);
            line.y < -10.0
        }
        _ => false,
    }
}
