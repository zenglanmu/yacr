
#[test]
fn midpoint_on_an_arc_round_trips_and_circle_is_dropped_by_name() {
    let database = database();
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Midpoint,
        entities: vec![6, 9],
        value: None,
        fixed: Vec::new(),
    }];
    let expected = canonical(supplied.clone());
    for format in [ExportFormat::DxfText, ExportFormat::Dwg] {
        let request = ExportRequest {
            database: &database,
            document_id: DocumentId(1),
            space: ExportSpace::Model,
            format,
            limits: ExportLimits::default(),
            units: None,
            acis_version: AcisVersion::V7_0,
            dxf_target: DxfTarget::R2018,
        };
        let (bytes, report) =
            export_with_constraints(&request, &supplied).expect("midpoint arc export");
        assert!(
            report
                .notes
                .iter()
                .any(|note| note.code == "export.constraint.exported"),
            "{:?}",
            report.notes
        );
        assert!(
            !report
                .notes
                .iter()
                .any(|note| note.code == "export.constraint.geometry_mismatch"),
            "{:?}",
            report.notes
        );
        let imported = import(bytes);
        assert_eq!(
            canonical(imported.constraint_rows),
            expected,
            "{:?}",
            imported.report.diagnostics
        );
    }

    // POINT + CIRCLE has no midpoint and is dropped by name.
    let request = ExportRequest {
        database: &database,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        limits: ExportLimits::default(),
        units: None,
        acis_version: AcisVersion::V7_0,
        dxf_target: DxfTarget::R2018,
    };
    let circle_row = vec![ConstraintRow {
        kind: ConstraintKind::Midpoint,
        entities: vec![6, 4],
        value: None,
        fixed: Vec::new(),
    }];
    let (_, report) =
        export_with_constraints(&request, &circle_row).expect("circle midpoint export is reported");
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.constraint.geometry_mismatch"),
        "{:?}",
        report.notes
    );
    assert!(!matches!(
        report.completeness,
        cad_domain::Completeness::Complete
    ));
}
