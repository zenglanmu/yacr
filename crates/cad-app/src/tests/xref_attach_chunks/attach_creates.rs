
const XREF_DIR: &str = "/drawings";

/// Minimal AC1015 referenced drawing: one model-space LINE on layer 0.
fn referenced_line_dxf(length: &str) -> String {
    format!(
        "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
         0\nSECTION\n2\nTABLES\n0\nENDSEC\n\
         0\nSECTION\n2\nBLOCKS\n0\nENDSEC\n\
         0\nSECTION\n2\nENTITIES\n\
         0\nLINE\n5\n20\n100\nAcDbEntity\n8\n0\n100\nAcDbLine\n10\n0.0\n20\n0.0\n30\n0.0\n11\n{length}\n21\n0.0\n31\n0.0\n\
         0\nENDSEC\n0\nEOF\n"
    )
}

/// Minimal referenced drawing with a nested BLOCK and a block-space LINE plus
/// one model-space LINE: exercises the namespaced `$0$` block merge.
fn referenced_with_block_dxf() -> String {
    "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
     0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nBLOCK_RECORD\n5\n1\n100\nAcDbSymbolTable\n70\n2\n\
     0\nBLOCK_RECORD\n5\n1F\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\n*Model_Space\n70\n0\n\
     0\nBLOCK_RECORD\n5\n30\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\nNESTED\n70\n0\n\
     0\nENDTAB\n0\nENDSEC\n\
     0\nSECTION\n2\nBLOCKS\n\
     0\nBLOCK\n5\n31\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockBegin\n2\nNESTED\n70\n0\n10\n0.0\n20\n0.0\n30\n0.0\n3\nNESTED\n\
     0\nLINE\n5\n32\n100\nAcDbEntity\n8\n0\n100\nAcDbLine\n10\n0.0\n20\n0.0\n30\n0.0\n11\n2.0\n21\n0.0\n31\n0.0\n\
     0\nENDBLK\n5\n33\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockEnd\n0\nENDSEC\n\
     0\nSECTION\n2\nENTITIES\n\
     0\nINSERT\n5\n40\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockReference\n2\nNESTED\n10\n0.0\n20\n0.0\n30\n0.0\n\
     0\nLINE\n5\n41\n100\nAcDbEntity\n8\n0\n100\nAcDbLine\n10\n0.0\n20\n0.0\n30\n0.0\n11\n1.0\n21\n0.0\n31\n0.0\n\
     0\nENDSEC\n0\nEOF\n"
        .to_string()
}

/// Minimal referenced drawing whose model space is an xref block `LOOP`
/// pointing at `path`. Used to build nested cycles / depth chains.
fn referenced_with_xref_dxf(path: &str) -> String {
    format!(
        "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
         0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nBLOCK_RECORD\n5\n1\n100\nAcDbSymbolTable\n70\n1\n\
         0\nBLOCK_RECORD\n5\n1F\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\n*Model_Space\n70\n0\n\
         0\nBLOCK_RECORD\n5\n1B\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\nLOOP\n70\n0\n\
         0\nENDTAB\n0\nENDSEC\n\
         0\nSECTION\n2\nBLOCKS\n\
         0\nBLOCK\n5\n21\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockBegin\n2\nLOOP\n70\n4\n10\n0.0\n20\n0.0\n30\n0.0\n3\nLOOP\n1\n{path}\n\
         0\nENDBLK\n5\n22\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockEnd\n0\nENDSEC\n\
         0\nSECTION\n2\nENTITIES\n\
         0\nINSERT\n5\n20\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockReference\n2\nLOOP\n10\n0.0\n20\n0.0\n30\n0.0\n\
         0\nENDSEC\n0\nEOF\n"
    )
}

struct MemorySource {
    files: HashMap<PathBuf, Arc<[u8]>>,
}

impl MemorySource {
    fn new(files: &[(&str, String)]) -> Self {
        let mut map = HashMap::new();
        for (name, text) in files {
            map.insert(
                Path::new(XREF_DIR).join(*name),
                Arc::from(text.as_bytes().to_vec().into_boxed_slice()),
            );
        }
        Self { files: map }
    }
}

impl XrefFileSource for MemorySource {
    fn read(&self, path: &Path) -> Result<Option<Arc<[u8]>>, XrefSourceError> {
        self.files.get(path).cloned().map(Some).ok_or_else(|| {
            XrefSourceError::Missing(format!("missing in-memory xref: {}", path.display()))
        })
    }
}

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn db_of(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn line(id: u128, layer: u128, space: SpaceId, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(layer),
        space,
        geometry: SemanticGeometry::Line {
            start: xy(0.0, 0.0),
            end: xy(1.0, 0.0),
        },
        draw_order: order,
    }
}

fn layer(builder: &mut DrawingDatabaseBuilder, id: u128, name: &str, xref: bool, locked: bool) {
    builder
        .insert_layer(Layer {
            id: LayerId(id),
            name: name.into(),
            visible: true,
        })
        .unwrap();
    if xref || locked {
        let mut attributes = LayerAttributes::default();
        attributes.xref_dependent = xref;
        attributes.locked = locked;
        builder
            .set_layer_attributes(LayerId(id), attributes)
            .unwrap();
    }
}

fn block(builder: &mut DrawingDatabaseBuilder, id: u128, name: &str, members: &[u128]) {
    builder
        .insert_block(BlockDefinition {
            id: BlockId(id),
            entities: members.iter().map(|member| EntityId(*member)).collect(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(id), name, Point3::default())
        .unwrap();
}

fn publish(app: &mut Application, builder: DrawingDatabaseBuilder) {
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(builder.finish().expect("valid fixture"));
}

/// Host with only layer 0 (the session active layer) and no blocks/xrefs.
fn empty_host() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    publish(&mut app, builder);
    (app, session)
}

fn options(files: &[(&str, String)]) -> Option<Arc<crate::host::XrefOptions>> {
    options_with(files, |options| options)
}

fn options_with(
    files: &[(&str, String)],
    configure: impl FnOnce(crate::host::XrefOptions) -> crate::host::XrefOptions,
) -> Option<Arc<crate::host::XrefOptions>> {
    let source = Arc::new(MemorySource::new(files));
    let base = crate::host::XrefOptions::new(source as Arc<dyn XrefFileSource>, XREF_DIR);
    Some(Arc::new(configure(base)))
}

fn spec(name: &str, path: &str) -> XrefAttachSpec {
    XrefAttachSpec {
        name: name.to_string(),
        raw_path: path.to_string(),
        overlay: false,
        scale: [1.0, 1.0, 1.0],
        rotation_degrees: 0.0,
        insertion: [0.0, 0.0, 0.0],
        path_type: None,
    }
}
fn attach_with_options(
    app: &mut Application,
    session: &mut SessionState,
    spec: &XrefAttachSpec,
    options: Option<Arc<crate::host::XrefOptions>>,
    host_path: Option<&str>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::DashXRef),
            CommandPayload::XrefRuntime(XrefRuntimeCommand {
                action: XrefRuntimeAction::Attach(spec.clone()),
                options,
                host_path: host_path.map(PathBuf::from),
                default_path_type: XrefPathType::Relative,
            }),
        ),
    )
}
fn attach(
    app: &mut Application,
    session: &mut SessionState,
    spec: &XrefAttachSpec,
    files: &[(&str, String)],
    host_path: Option<&str>,
) -> CadResult<CommandOutcome> {
    attach_with_options(app, session, spec, options(files), host_path)
}
fn reload(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
    files: &[(&str, String)],
    host_path: Option<&str>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::DashXRef),
            CommandPayload::XrefRuntime(XrefRuntimeCommand {
                action: XrefRuntimeAction::Reload {
                    names: vec![name.to_string()],
                },
                options: options(files),
                host_path: host_path.map(PathBuf::from),
                default_path_type: XrefPathType::Relative,
            }),
        ),
    )
}

fn change_path(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
    new_path: &str,
    files: &[(&str, String)],
    host_path: Option<&str>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::DashXRef),
            CommandPayload::XrefRuntime(XrefRuntimeCommand {
                action: XrefRuntimeAction::Path {
                    name: name.to_string(),
                    new_path: new_path.to_string(),
                    path_type: None,
                },
                options: options(files),
                host_path: host_path.map(PathBuf::from),
                default_path_type: XrefPathType::Relative,
            }),
        ),
    )
}

fn unload(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::DashXRef),
            CommandPayload::XrefUnload(vec![name.to_string()]),
        ),
    )
}

fn detach(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::DashXRef),
            CommandPayload::XrefDetach(vec![name.to_string()]),
        ),
    )
}

fn snapshot_of(app: &Application) -> DocumentSnapshot {
    let document = &app.workspace.documents[&DocumentId(1)];
    document
        .drawing
        .snapshot(
            document.units.clone(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            document.drawing.revision(),
        )
        .expect("snapshot")
}

fn diagnostic<'a>(outcome: &'a CommandOutcome, code: &str) -> &'a cad_domain::Diagnostic {
    outcome
        .diagnostics
        .iter()
        .find(|entry| entry.code == code)
        .unwrap_or_else(|| panic!("missing diagnostic {code}: {:?}", outcome.diagnostics))
}

fn model_insert(drawing: &DrawingDatabase, block: BlockId) -> Option<&DbEntity> {
    drawing.entities().find(|entity| {
        entity.space == SpaceId::Model
            && matches!(
                &entity.geometry,
                SemanticGeometry::Insert { block: target, .. } if *target == block
            )
    })
}

fn insert_transform(drawing: &DrawingDatabase, block: BlockId) -> Transform3 {
    let placement = model_insert(drawing, block).expect("placement INSERT");
    match &placement.geometry {
        SemanticGeometry::Insert { transform, .. } => *transform,
        other => panic!("expected INSERT, got {other:?}"),
    }
}

fn xy(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

fn assert_point_near(actual: Point3, expected: Point3) {
    let epsilon = 1e-9;
    assert!(
        (actual.x - expected.x).abs() < epsilon
            && (actual.y - expected.y).abs() < epsilon
            && (actual.z - expected.z).abs() < epsilon,
        "expected {expected:?}, got {actual:?}"
    );
}

#[test]
fn attach_creates_rows_members_and_placement_in_one_undo_step() {
    let (mut app, mut session) = empty_host();
    let before = revision(&app);
    assert_eq!(undo_depth(&app), 0);
    let outcome = attach(
        &mut app,
        &mut session,
        &spec("SITE", "site.dxf"),
        &[("site.dxf", referenced_line_dxf("5.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("attach succeeds");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(outcome.changes.is_some());
    assert!(diagnostic(&outcome, "xref.attached")
        .message
        .contains("attached 'SITE'"));
    assert!(diagnostic(&outcome, "xref.attach_scale_uniform")
        .message
        .contains("uniform factor applied to X/Y/Z"));
    assert!(diagnostic(&outcome, "xref.attach_base_point_default")
        .message
        .contains("base point is the origin"));
    assert!(diagnostic(&outcome, "xref.attach_summary")
        .message
        .contains("attached 1 external reference"));

    let drawing = db_of(&app);
    let row = drawing.external_reference("SITE").expect("new xref row");
    assert_eq!(row.raw_path, "site.dxf");
    assert_eq!(
        row.resolved_path.as_deref(),
        Some("/drawings/site.dxf"),
        "resolved path is the loader-approved normalized path"
    );
    assert!(!row.overlay, "default is a regular attachment");
    assert_eq!(row.depth, 0);
    assert_eq!(row.status, ExternalReferenceStatus::Loaded);
    assert_eq!(row.reason, None);
    let block_id = row.block.expect("provenance block");
    let metadata = drawing.block_metadata(block_id).expect("block metadata");
    assert_eq!(metadata.name, "SITE");
    assert_point_near(metadata.base_point, Point3::default());
    let block_row = drawing.block(block_id).expect("new xref block");
    assert_eq!(block_row.entities.len(), 1, "one merged member");
    let member_id = block_row.entities[0];
    let member = drawing.entity(member_id).expect("member row");
    assert_eq!(member.space, SpaceId::Block(block_id));
    let xref_layer = drawing
        .layer_id_by_name("SITE|0")
        .expect("xref-dependent layer created");
    assert_eq!(member.layer, xref_layer);
    assert!(drawing.layer_attributes(xref_layer).xref_dependent);

    // Placement INSERT: model space, active layer 0, identity placement.
    let placement = model_insert(drawing, block_id).expect("placement INSERT");
    let placement_id = placement.id;
    assert_eq!(placement.layer, LayerId(0), "session active layer");
    let transform = insert_transform(drawing, block_id);
    assert_point_near(transform.apply_point(xy(0.0, 0.0)), xy(0.0, 0.0));
    assert_point_near(transform.apply_point(xy(1.0, 2.0)), xy(1.0, 2.0));

    // One-step undo removes the row, block, namespaced layer, members and the
    // placement INSERT.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let drawing = db_of(&app);
    assert!(drawing.external_reference("SITE").is_none());
    assert!(drawing.block(block_id).is_none());
    assert!(drawing.layer_id_by_name("SITE|0").is_none());
    assert!(drawing.entity(placement_id).is_none());
    assert!(drawing.entity(member_id).is_none());
    assert_eq!(revision(&app), Revision(before.0 + 2));
    assert_eq!(undo_depth(&app), 0);
    assert!(!app.can_undo(&DocumentId(1)));

    // Redo restores the exact same rows in one step.
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    let drawing = db_of(&app);
    let row = drawing.external_reference("SITE").expect("row restored");
    assert_eq!(row.block, Some(block_id));
    assert_eq!(
        drawing.block(block_id).expect("block").entities,
        vec![member_id]
    );
    assert!(drawing.layer_id_by_name("SITE|0").is_some());
    assert_eq!(
        model_insert(drawing, block_id)
            .expect("placement restored")
            .id,
        placement_id
    );
    assert_eq!(revision(&app), Revision(before.0 + 3));

    // Reopen from a snapshot: the row, block membership, layer and placement
    // transform persist verbatim.
    let snapshot = snapshot_of(&app);
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    let reopened_row = reopened.external_reference("SITE").expect("row persisted");
    assert_eq!(reopened_row.status, ExternalReferenceStatus::Loaded);
    assert_eq!(reopened_row.block, Some(block_id));
    assert_eq!(
        reopened_row.resolved_path.as_deref(),
        Some("/drawings/site.dxf")
    );
    assert_eq!(
        reopened.block(block_id).expect("block persisted").entities,
        vec![member_id]
    );
    assert!(reopened.layer_id_by_name("SITE|0").is_some());
    let reopened_transform = insert_transform(&reopened, block_id);
    assert_point_near(reopened_transform.apply_point(xy(3.0, 4.0)), xy(3.0, 4.0));
}
