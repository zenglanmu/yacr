
#[test]
fn symmetric_lines_round_trip_through_dxf_and_dwg() {
    let database = database();
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Symmetric,
        entities: vec![1, 2, 3],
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
            export_with_constraints(&request, &supplied).expect("symmetric lines export");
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
            "{format:?}: {:?}",
            imported.report.diagnostics
        );
    }
}

#[test]
fn a_symmetric_with_two_lines_and_a_point_is_dropped_by_name() {
    let database = database();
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
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Symmetric,
        entities: vec![1, 2, 6],
        value: None,
        fixed: Vec::new(),
    }];
    let (_, report) =
        export_with_constraints(&request, &supplied).expect("symmetric export is reported");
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

#[test]
fn symmetric_radials_round_trip_through_dxf_and_dwg() {
    let database = database();
    let supplied = vec![
        ConstraintRow {
            kind: ConstraintKind::Symmetric,
            entities: vec![4, 5, 3],
            value: None,
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Symmetric,
            entities: vec![4, 9, 3],
            value: None,
            fixed: Vec::new(),
        },
        ConstraintRow {
            kind: ConstraintKind::Symmetric,
            entities: vec![9, 10, 3],
            value: None,
            fixed: Vec::new(),
        },
    ];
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
            export_with_constraints(&request, &supplied).expect("symmetric radials export");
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
            "{format:?}: {:?}",
            imported.report.diagnostics
        );
    }
}

#[test]
fn a_symmetric_with_a_circle_point_and_line_is_dropped_by_name() {
    let database = database();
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
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Symmetric,
        entities: vec![4, 6, 3],
        value: None,
        fixed: Vec::new(),
    }];
    let (_, report) =
        export_with_constraints(&request, &supplied).expect("symmetric export is reported");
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

#[test]
fn a_pierce_between_two_point_entities_is_dropped_by_name() {
    let database = database();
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
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Pierce,
        entities: vec![6, 7],
        value: None,
        fixed: Vec::new(),
    }];
    let (_, report) =
        export_with_constraints(&request, &supplied).expect("pierce export is reported");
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

#[test]
fn a_constraint_naming_a_missing_entity_is_named_and_skipped() {
    let database = database();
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
    let (_, report) = export_with_constraints(
        &request,
        &[ConstraintRow {
            kind: ConstraintKind::Horizontal,
            entities: vec![99],
            value: None,
            fixed: Vec::new(),
        }],
    )
    .expect("export");
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.constraint.entity_missing"),
        "{:?}",
        report.notes
    );
    assert!(!matches!(
        report.completeness,
        cad_domain::Completeness::Complete
    ));
}

#[test]
fn a_tangent_side_is_not_a_dxf_field_and_imports_without_a_side() {
    let database = database();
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
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Tangent,
        entities: vec![1, 4],
        value: Some(1.0),
        fixed: Vec::new(),
    }];
    let (bytes, report) =
        export_with_constraints(&request, &supplied).expect("tangent constraint export");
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
    let rows = canonical(imported.constraint_rows);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(rows[0].starts_with("tangent:"), "{rows:?}");
    assert!(
        rows[0].contains(":None:"),
        "the tangent side is not a DXF field: {rows:?}"
    );
}

#[test]
fn tangent_on_an_ellipse_round_trips_through_dxf_and_dwg() {
    let database = database();
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Tangent,
        entities: vec![1, 8],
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
            export_with_constraints(&request, &supplied).expect("tangent ellipse export");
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
        let rows = canonical(imported.constraint_rows);
        assert_eq!(rows, expected, "{:?}", imported.report.diagnostics);
    }
}

#[test]
fn a_tangent_ellipse_side_is_not_a_dxf_field_and_imports_without_a_side() {
    let database = database();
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
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Tangent,
        entities: vec![1, 8],
        value: Some(-1.0),
        fixed: Vec::new(),
    }];
    let (bytes, report) =
        export_with_constraints(&request, &supplied).expect("tangent ellipse side export");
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
    let rows = canonical(imported.constraint_rows);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(rows[0].starts_with("tangent:"), "{rows:?}");
    assert!(
        rows[0].contains(":None:"),
        "the tangent side is not a DXF field: {rows:?}"
    );
}

#[test]
fn a_tangent_with_an_ellipse_and_circle_is_dropped_by_name() {
    let database = database();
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
    let supplied = vec![ConstraintRow {
        kind: ConstraintKind::Tangent,
        entities: vec![8, 4],
        value: None,
        fixed: Vec::new(),
    }];
    let (_, report) =
        export_with_constraints(&request, &supplied).expect("tangent export is reported");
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
