#![allow(unused_imports, unused_macros)]
use super::*;

/// The app's one named block (`Door`, id 7) with a single member line, plus
/// layer 0. `base` is the definition's stored base point — the point a block
/// reference (and block content) puts on its insertion point.
pub(crate) fn block_app_with(
    base: Point3,
    standard: Option<MLeaderStyle>,
) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(7),
        entities: vec![EntityId(100)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(7), "Door", base).unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(100),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(100),
        layer: LayerId(0),
        space: SpaceId::Block(BlockId(7)),
        // A member line that starts *at* the definition's origin, so the base
        // point offset is visible in the expanded geometry.
        geometry: SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(2.0, 0.0, 0.0),
        },
        draw_order: 0,
    })
    .unwrap();
    if let Some(standard) = standard {
        b.insert_mleader_style(standard).unwrap();
    }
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
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}
/// The common fixture: `Door` with a zero base point and the pinned `Standard`
/// style row.
pub(crate) fn block_app() -> (Application, SessionState) {
    block_app_with(p3(0.0, 0.0, 0.0), None)
}
/// [`block_app`] with a replacement `Standard` MLEADERSTYLE row.
pub(crate) fn block_app_with_style(standard: MLeaderStyle) -> (Application, SessionState) {
    block_app_with(p3(0.0, 0.0, 0.0), Some(standard))
}
pub(crate) fn request(content: Option<MLeaderContentSpec>, text: &str) -> CommandPayload {
    CommandPayload::MLeader {
        arrow: p3(0.0, 0.0, 0.0),
        landing: p3(10.0, 2.0, 0.0),
        bends: None,
        text: text.to_string(),
        style_name: None,
        dogleg_length: None,
        dogleg_angle: None,
        attachment: None,
        text_angle: None,
        path_type: None,
        content,
    }
}
pub(crate) fn the_leader(app: &Application) -> MultiLeaderGeometry {
    let document = &app.workspace.documents[&DocumentId(1)];
    document
        .drawing
        .model_space()
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::MultiLeader(leader) => Some(leader.as_ref().clone()),
            _ => None,
        })
        .expect("the multileader entity")
}
pub(crate) fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}
pub(crate) fn approx_point(a: Point3, b: Point3) -> bool {
    approx(a.x, b.x) && approx(a.y, b.y) && approx(a.z, b.z)
}
/// Export model space as DXF text.
pub(crate) fn export_bytes(app: &Application) -> Vec<u8> {
    export(&ExportRequest {
        database: &app.workspace.documents[&DocumentId(1)].drawing,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        acis_version: AcisVersion::default(),
        dxf_target: DxfTarget::default(),
        limits: ExportLimits::default(),
        units: None,
    })
    .expect("the drawing exports")
    .0
}
/// Export model space as DXF text and re-import it.
pub(crate) fn round_trip(app: &Application) -> MultiLeaderGeometry {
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
    assert!(
        !report
            .entries
            .iter()
            .any(|entry| entry.code == "export.converted.multileader_flattened"),
        "the leader is written as MULTILEADER: {:?}",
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
    imported
        .database
        .model_space()
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::MultiLeader(leader) => Some(leader.as_ref().clone()),
            _ => None,
        })
        .expect("the created leader re-imports as a MULTILEADER variant")
}
#[test]
pub(crate) fn content_block_creates_stores_and_draws_the_named_block() {
    let (mut app, mut session) = block_app();
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        request(Some(MLeaderContentSpec::Block("Door".into())), ""),
    )
    .expect("a known block creates block content");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert!(app.can_undo(&DocumentId(1)));
    assert!(
        outcome.diagnostics.iter().any(|row| {
            row.code == "mleader.content_block" && row.message.contains("entity 172 = 1")
        }),
        "{:?}",
        outcome.diagnostics
    );

    let leader = the_leader(&app);
    assert_eq!(leader.content().kind(), MLeaderContentKind::Block);
    let block = leader.block_content().expect("the block payload");
    assert_eq!(block.name, "Door");
    assert_eq!(block.block, Some(BlockId(7)));
    assert!(approx_point(block.location, p3(10.0, 2.0, 0.0)));
    assert_eq!(leader.text().string, "");
    // The entity content kind differs from the `Standard` row's MText default, so
    // the override bit names it.
    assert_ne!(leader.override_mask() & MASK_CONTENT_TYPE, 0);

    // The display draws the block instance at the content point.
    let insert = leader
        .display()
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Insert {
                block, transform, ..
            } => Some((*block, *transform)),
            _ => None,
        })
        .expect("the content block instance");
    assert_eq!(insert.0, BlockId(7));
    let placed = insert.1.apply_point(p3(0.0, 0.0, 0.0));
    assert!(approx_point(placed, p3(10.0, 2.0, 0.0)), "{placed:?}");
}
#[test]
pub(crate) fn content_block_round_trips_through_the_one_writer_and_reader() {
    let (mut app, mut session) = block_app();
    execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        request(Some(MLeaderContentSpec::Block("Door".into())), ""),
    )
    .expect("a known block creates block content");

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
    // One `CLASSES` entry (acadrust pre-registers the class) plus the entity
    // record: the leader really is a MULTILEADER, not a flattened compound.
    assert_eq!(
        text.lines()
            .filter(|line| line.trim() == "MULTILEADER")
            .count(),
        2,
        "a real MULTILEADER record is written"
    );
    assert!(
        text.lines().any(|line| line.trim() == "BLOCK_RECORD"),
        "the content block definition is written so the handle resolves"
    );
    assert!(
        !report
            .entries
            .iter()
            .any(|entry| entry.code == "export.converted.multileader_flattened"),
        "block content is written as MULTILEADER: {:?}",
        report.entries
    );
    // Entity `172 = 1`: the block kind.
    let mut lines = text.lines().map(str::trim);
    while let Some(line) = lines.next() {
        if line == "172" {
            let code = lines.next().unwrap_or_default();
            assert!(code == "0" || code == "1", "unexpected content code {code}");
        }
    }

    let reimported = round_trip(&app);
    assert_eq!(reimported.content().kind(), MLeaderContentKind::Block);
    let block = reimported.block_content().expect("the block payload");
    assert_eq!(block.name, "Door");
    assert!(approx_point(block.location, p3(10.0, 2.0, 0.0)));
    assert_eq!(block.rotation, 0.0);
    assert_eq!(block.scale.x, 1.0);
    assert!(block.block.is_some(), "the handle resolves to the block");
    assert!(
        reimported
            .display()
            .iter()
            .any(|child| matches!(child, SemanticGeometry::Insert { .. })),
        "the re-imported leader draws the block"
    );
}
#[test]
pub(crate) fn content_block_places_the_blocks_base_point_on_the_content_point() {
    // The definition's base point is (1.5, -0.75), not the origin: the content
    // point must receive *it*, exactly like an INSERT of the same block.
    let base = p3(1.5, -0.75, 0.0);
    let (mut app, mut session) = block_app_with(base, None);
    execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        request(Some(MLeaderContentSpec::Block("Door".into())), ""),
    )
    .expect("a named block creates block content");
    let leader = the_leader(&app);
    let block = leader.block_content().expect("the block payload");
    assert_eq!(block.base_point, Some(base), "the base point is stored");
    assert!(approx_point(block.location, p3(10.0, 2.0, 0.0)));

    // The child instance places the base point on the content point…
    let insert = leader
        .display()
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Insert {
                block, transform, ..
            } => Some((*block, *transform)),
            _ => None,
        })
        .expect("the content block instance");
    let placed = insert.1.apply_point(base);
    assert!(approx_point(placed, p3(10.0, 2.0, 0.0)), "{placed:?}");

    // …and the written file says the same: `BLOCK` group 10 is the base point and
    // `CONTEXT_DATA` group 15 the insertion point, so a reader subtracts the base
    // exactly as the display does.
    let (written_base, written_insertion) = written_block_placement(&export_bytes(&app), "Door");
    assert!(approx_point(written_base, base), "{written_base:?}");
    assert!(
        approx_point(written_insertion, p3(10.0, 2.0, 0.0)),
        "{written_insertion:?}"
    );

    // The reload resolves the same definition base point and draws there.
    let reimported = round_trip(&app);
    let block = reimported.block_content().expect("the re-imported payload");
    assert!(approx_point(block.base_point.expect("a base point"), base));
    let insert = reimported
        .display()
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Insert {
                block, transform, ..
            } => Some((*block, *transform)),
            _ => None,
        })
        .expect("the re-imported block instance");
    assert!(approx_point(insert.1.apply_point(base), p3(10.0, 2.0, 0.0)));
}
#[test]
pub(crate) fn a_zero_base_point_block_writes_the_same_groups_as_before() {
    // With a zero base point the compensation factor is the identity, so the
    // placement and every written group are the pre-fix ones: `T(location) · R · S`
    // and `BLOCK 10 = (0, 0, 0)` against `CONTEXT_DATA 15 = content point`.
    let (mut app, mut session) = block_app();
    execute(
        &mut app,
        &mut session,
        CommandId::MLeader,
        request(Some(MLeaderContentSpec::Block("Door".into())), ""),
    )
    .expect("a zero-base block creates block content");
    let leader = the_leader(&app);
    let block = leader.block_content().expect("the payload");
    assert_eq!(block.base_point, Some(p3(0.0, 0.0, 0.0)));
    let insert = leader
        .display()
        .iter()
        .find_map(|child| match child {
            SemanticGeometry::Insert {
                block, transform, ..
            } => Some((*block, *transform)),
            _ => None,
        })
        .expect("the content block instance");
    // The old formula, written out independently: T(10, 2) with unit rotation and
    // scale is a pure translation.
    let expected = Transform3::translation(p3(10.0, 2.0, 0.0));
    assert_eq!(
        insert.1, expected,
        "a zero base point is the identity factor"
    );

    let (written_base, written_insertion) = written_block_placement(&export_bytes(&app), "Door");
    assert!(
        approx_point(written_base, p3(0.0, 0.0, 0.0)),
        "{written_base:?}"
    );
    assert!(
        approx_point(written_insertion, p3(10.0, 2.0, 0.0)),
        "{written_insertion:?}"
    );
}
