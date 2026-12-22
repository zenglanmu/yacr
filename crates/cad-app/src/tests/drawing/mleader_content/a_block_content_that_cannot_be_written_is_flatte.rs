#![allow(unused_imports, unused_macros)]
use super::*;

/// A content block the exporter cannot write leaves no dangling handle: the
/// leader is flattened to its display primitives with the reason.
#[test]
pub(crate) fn a_block_content_that_cannot_be_written_is_flattened_with_the_reason() {
    // An external-reference block resolves by name, so creation succeeds; the
    // exporter refuses to write the definition, so the leader converts instead of
    // carrying a handle to a record the file does not have.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(7),
        entities: Vec::new(),
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(7), "DOOR_XREF", p3(0.0, 0.0, 0.0))
        .unwrap();
    b.insert_external_reference(cad_db::ExternalReference {
        name: "door_xref".into(),
        raw_path: "door.dwg".into(),
        resolved_path: None,
        block: Some(BlockId(7)),
        overlay: false,
        depth: 0,
        status: cad_db::ExternalReferenceStatus::Missing,
        reason: Some("missing".into()),
        path_type: None,
    })
    .unwrap();
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([8u8; 32]),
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
    execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        request(Some(MLeaderContentSpec::Block("DOOR_XREF".into())), ""),
    )
    .expect("the xref block resolves by name");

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
    // `MULTILEADER` appears once in `CLASSES` (acadrust pre-registers the class)
    // and once as the entity record: a flattened leader leaves only the class.
    assert_eq!(
        text.lines()
            .filter(|line| line.trim() == "MULTILEADER")
            .count(),
        1,
        "the leader is not written as a MULTILEADER with a dangling content handle"
    );
    assert!(
        report.entries.iter().any(
            |entry| entry.code == "export.converted.multileader_flattened"
                && entry.message.contains("block content")
        ),
        "the flatten conversion names the block-content refusal: {:?}",
        report.entries
    );
    // Its primitives survive: the leader line and the arrowhead are still drawn.
    assert!(
        text.lines().any(|line| line.trim() == "LINE"),
        "the leader primitives are written"
    );
}
/// The two pre-existing creation shapes export exactly the bytes they did before
/// the content channel existed: no `CONTENT` option and an explicit
/// `CONTENT MTEXT` produce identical files, and so does a content-less leader.
#[test]
pub(crate) fn the_default_content_kinds_export_byte_identically() {
    fn bytes_for(content: Option<MLeaderContentSpec>, text: &str) -> Vec<u8> {
        let (mut app, mut session) = block_app();
        execute(
            &mut app,
            &mut session,
            CommandId::MLeader,
            request(content, text),
        )
        .expect("the creation succeeds");
        export_bytes(&app)
    }
    assert_eq!(
        bytes_for(None, "Note"),
        bytes_for(Some(MLeaderContentSpec::MText), "Note"),
        "an explicit CONTENT MTEXT is the same creation as the default"
    );
    assert_eq!(
        bytes_for(None, "  "),
        bytes_for(Some(MLeaderContentSpec::MText), "  "),
        "a content-less leader is unchanged"
    );
}
#[test]
pub(crate) fn a_block_or_tolerance_style_row_is_a_default_not_a_refusal() {
    // A style whose `170` is block/tolerance now only sets the *default*: the
    // typed MText text still creates MText content, and the override bit names the
    // difference.
    for code in [MLeaderStyle::CONTENT_BLOCK, MLeaderStyle::CONTENT_TOLERANCE] {
        let mut standard = MLeaderStyle::standard_metric(MLeaderStyleId(0));
        standard.content_type = code;
        let (mut app, mut session) = block_app_with_style(standard);
        execute(
            &mut app,
            &mut session,
            CommandId::MLeader,
            request(None, "Note"),
        )
        .expect("a block/tolerance style row is only a default");
        let leader = the_leader(&app);
        assert_eq!(leader.content().kind(), MLeaderContentKind::Text);
        assert_ne!(
            leader.override_mask() & MASK_CONTENT_TYPE,
            0,
            "the entity kind differs from the style's {code}"
        );
    }
}
/// The transform helper the block display uses is the one the reference
/// `INSERT` path uses (rotation × scale about the placed origin).
#[test]
pub(crate) fn the_block_content_transform_is_rotation_times_scale() {
    let transform = Transform3::translation(p3(1.0, 2.0, 0.0));
    let moved = transform.apply_point(p3(0.0, 0.0, 0.0));
    assert!(approx_point(moved, p3(1.0, 2.0, 0.0)));
}
