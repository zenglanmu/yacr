#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_created_multileader_refuses_scale_mirror_and_non_uniform_transforms() {
    let (mut app, mut session) = mleader_app(Vec::new(), None);
    execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload(p3(0.0, 0.0, 0.0), p3(10.0, 2.0, 0.0), "Note"),
    )
    .unwrap();
    let (_, leader) = the_leader(&app);
    let mut non_uniform = Transform3::identity();
    non_uniform.matrix[0][0] = 2.0;
    for transform in [
        Transform3::scale(2.0),
        non_uniform,
        // A mirror (negative determinant) is a reflection, not a rigid motion.
        Transform3::scale(-1.0),
    ] {
        let error = leader.transformed(&transform).unwrap_err();
        assert!(
            matches!(error, CadError::Unsupported(ref message) if message.contains("multileader")),
            "{error:?}"
        );
    }
    // A rigid motion still works (translation + rotation only).
    leader
        .transformed(&Transform3::translation(p3(1.0, 0.0, 0.0)))
        .expect("a translation is rigid");
}
#[test]
pub(crate) fn a_created_multileader_exports_as_a_real_multileader_and_reimports() {
    let (mut app, mut session) = mleader_app(Vec::new(), None);
    execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        payload(p3(0.0, 0.0, 0.0), p3(10.0, 2.0, 0.0), "round trip"),
    )
    .unwrap();

    let (bytes, report) = export(&ExportRequest {
        database: &app.workspace.documents[&DocumentId(1)].drawing,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        acis_version: AcisVersion::default(),
        dxf_target: DxfTarget::default(),
        limits: ExportLimits::default(),
        units: None,
    })
    .expect("the drawing exports");
    let text = std::str::from_utf8(&bytes).expect("ASCII DXF");
    assert!(
        text.lines().any(|line| line.trim() == "MULTILEADER"),
        "a real MULTILEADER record is written, not a flattened display"
    );
    assert!(
        text.lines().any(|line| line.trim() == "MLEADERSTYLE"),
        "the style record the entity references is written"
    );
    assert_eq!(report.counts.dropped, 0, "{:?}", report.entries);
    assert!(
        !report
            .entries
            .iter()
            .any(|entry| entry.code == "export.converted.multileader_flattened"),
        "a rigid model-space leader is written as MULTILEADER, not flattened: {:?}",
        report.entries
    );

    let request = ImportRequest {
        document: DocumentId(2),
        database: DatabaseId(2),
        bytes: Arc::from(bytes.into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    let imported = AcadrustImporter::new()
        .import(&request, &|| false)
        .expect("the exported drawing re-imports");
    let reimported = imported
        .database
        .model_space()
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::MultiLeader(leader) => Some(leader.as_ref()),
            _ => None,
        })
        .expect("the created leader re-imports as a MULTILEADER variant");
    assert_eq!(reimported.override_mask(), 0);
    assert_eq!(*reimported.content(), MLeaderContent::Text);
    assert_eq!(reimported.style_name(), "Standard");
    assert_eq!(reimported.roots().len(), 1);
    assert_eq!(reimported.lines().len(), 1);
    let root = &reimported.roots()[0];
    assert!(approx_point(root.landing_point, p3(10.0, 2.0, 0.0)));
    assert!(approx_point(
        root.dogleg_vector,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0
        }
    ));
    assert!(approx(root.dogleg_length, 0.36));
    let line = &reimported.lines()[0];
    assert_eq!(line.points.len(), 2);
    assert!(approx_point(line.points[0], p3(0.0, 0.0, 0.0)));
    assert!(approx_point(line.points[1], p3(9.64, 2.0, 0.0)));
    let text = reimported.text();
    assert_eq!(text.string, "round trip");
    assert!(approx_point(text.location, p3(10.0, 2.0, 0.0)));
    assert!(approx(text.height, 0.18));
    assert_eq!(text.attachment_point, 2);
    assert_eq!(text.left_attachment, 1);
    // The style snapshot survives the round trip (the written MLEADERSTYLE record
    // is the same resolved snapshot).
    assert!(approx(reimported.style().landing_distance, 0.36));
    assert!(approx(reimported.style().landing_gap, 0.09));
    assert!(approx(reimported.style().arrowhead_size, 0.18));
    assert!(approx(reimported.style().text_height, 0.18));
}
